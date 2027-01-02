//! The builder: the only API through which a reader creates data, for every reader, present and
//! future (JSON, XML, reading plugins that know the model).
//!
//! It fills a new [`Fragment`] for a branch of a given [`Shape`]: the objects of the branch, its
//! *heads*, then their descendants. The reader calls it in file order, like a SAX
//! `ContentHandler`: beginning of an object, values of its attributes, end of the object. A
//! stack of frames gives the context, and the path of an error, which is only computed when
//! there is an error.
//!
//! The builder does not stop at the first error: it records it, ignores the value or the object
//! refused, and goes on, so that a single load reports every error of a file (the first
//! [`MAX_REPORTED`] of them, and their total). An object without a value for a required
//! attribute is kept: the validation reports it ([`crate::validation`]). [`Builder::finish`]
//! then gives the fragment, or the errors.
//!
//! A value given as text is converted according to the type of its attribute ([`set_text`]), by
//! [`parse_written`], the only reading of the values of a data file.
//!
//! [`set_text`]: Builder::set_text

use std::fmt;
use std::sync::Arc;

use crate::fragment::{Fragment, Shape};
use crate::message::{ToUserMessage, UserMessage, io_message};
use crate::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use crate::store::{ObjectId, Position, Store, StoreError};
use crate::value::{Value, parse_written};

/// How many errors a load keeps. The others are only counted.
pub const MAX_REPORTED: usize = 100;

/// How many characters of an offending value an error keeps.
const MAX_VALUE_CHARS: usize = 40;

/// Where the builder is in the tree being built.
#[derive(Debug)]
enum Frame {
    /// The bottom of the stack, always there: the heads of the fragment. `count`: heads begun so
    /// far, refused ones included.
    Heads {
        count: usize,
    },
    Object {
        id: ObjectId,
        class: ClassId,
    },
    /// `count`: objects begun so far in this reference, refused ones included, so that a path
    /// gives the position in the file.
    Reference {
        reference: RefId,
        count: usize,
    },
    /// The list of values of an attribute of the object below. `count`: values given so far,
    /// refused ones included.
    Values {
        attr: AttrId,
        count: usize,
    },
}

/// The first [`MAX_REPORTED`] errors, and how many there were.
#[derive(Debug)]
struct Reported {
    kept: Vec<LoadError>,
    total: usize,
}

impl Reported {
    fn new() -> Reported {
        Reported {
            kept: Vec::new(),
            total: 0,
        }
    }

    /// Counts an error, and says whether to keep it: fewer than [`MAX_REPORTED`] are kept so far.
    /// The caller builds the item only then, so that past the cap a systematic error in a large
    /// file costs no allocation.
    fn count(&mut self) -> bool {
        self.total += 1;
        self.kept.len() < MAX_REPORTED
    }
}

/// Fills a new fragment, in file order.
#[derive(Debug)]
pub struct Builder {
    store: Store,
    shape: Shape,
    /// The path of the branch in the document, which starts the path of every error.
    base: DataPath,
    heads: Vec<ObjectId>,
    stack: Vec<Frame>,
    /// The codes of the list of values being read, kept from one list to the next so that a list
    /// costs no allocation but its own.
    codes: Vec<u64>,
    errors: Reported,
}

impl Builder {
    /// A builder that fills a new, empty fragment for a branch of shape `shape`, at path `base`
    /// in the document (`/annuaire/personnes`, or the empty path for the root).
    pub fn new(model: Arc<Model>, shape: Shape, base: DataPath) -> Builder {
        Builder {
            store: Store::new(model),
            shape,
            base,
            heads: Vec::new(),
            stack: vec![Frame::Heads { count: 0 }],
            codes: Vec::new(),
            errors: Reported::new(),
        }
    }

    pub fn model(&self) -> &Model {
        self.store.model()
    }

    /// The shape of the branch being read.
    pub fn shape(&self) -> Shape {
        self.shape
    }

    /// Begins an object of the branch itself, of class `class`: the class of the shape or one of
    /// its subclasses, and concrete. A single shape holds one object at most.
    ///
    /// Returns `false` if the object is refused: the error is recorded, and the reader must skip
    /// the content of the object, without calling [`end_object`](Builder::end_object).
    ///
    /// # Panics
    /// If an object or a reference is begun and not ended.
    pub fn begin_head(&mut self, class: ClassId) -> bool {
        assert!(
            matches!(self.stack.last(), Some(Frame::Heads { .. })),
            "a head is begun inside an object"
        );
        let count = self.count_object();
        if !self.shape.many && count > 1 {
            let reference = self.branch_name();
            self.report(LoadErrorKind::ReferenceAlreadySet { reference });
            return false;
        }
        match self.store.create_head(class, self.shape.class) {
            Ok(id) => {
                self.heads.push(id);
                self.stack.push(Frame::Object { id, class });
                true
            }
            Err(error) => {
                self.report_store_error(error);
                false
            }
        }
    }

    /// Begins the children of a containment reference of the current object.
    ///
    /// A reference begun a second time (a key repeated in a JSON object) appends to its
    /// children: the positions of the paths continue after them.
    ///
    /// # Panics
    /// If the current frame is not an object.
    pub fn begin_reference(&mut self, reference: RefId) {
        let Some(Frame::Object { id, .. }) = self.stack.last() else {
            panic!("no current object");
        };
        let count = self.store.children(*id, reference).len();
        self.stack.push(Frame::Reference { reference, count });
    }

    /// Begins an object of class `class`, at the end of the current reference.
    ///
    /// Returns `false` if the object is refused, as [`begin_head`](Builder::begin_head) does.
    ///
    /// # Panics
    /// If the current frame is not a reference.
    pub fn begin_object(&mut self, class: ClassId) -> bool {
        let reference = self.current_reference();
        self.count_object();
        let parent = self.parent_object();
        match self
            .store
            .create_child(parent, reference, Position::End, class)
        {
            Ok(id) => {
                self.stack.push(Frame::Object { id, class });
                true
            }
            Err(error) => {
                self.report_store_error(error);
                false
            }
        }
    }

    /// Records that the next object of the current reference, or the next head, cannot be
    /// created, with an error found by the reader, such as an unknown class name. The object
    /// still counts in its list, so that the following paths keep the positions of the file.
    pub fn fail_object(&mut self, kind: LoadErrorKind) {
        self.count_object();
        self.report(kind);
    }

    /// Ends the current object.
    ///
    /// # Panics
    /// If the current frame is not an object.
    pub fn end_object(&mut self) {
        assert!(
            matches!(self.stack.last(), Some(Frame::Object { .. })),
            "no current object"
        );
        self.stack.pop();
    }

    /// Ends the current reference.
    pub fn end_reference(&mut self) {
        assert!(
            matches!(self.stack.pop(), Some(Frame::Reference { .. })),
            "no current reference"
        );
    }

    /// The class of the current object, which lets a reader resolve its keys.
    ///
    /// # Panics
    /// If the current frame is not an object.
    pub fn current_class(&self) -> ClassId {
        match self.stack.last() {
            Some(Frame::Object { class, .. }) => *class,
            _ => panic!("no current object"),
        }
    }

    /// The declared type of the current reference.
    ///
    /// # Panics
    /// If the current frame is not a reference.
    pub fn current_reference(&self) -> RefId {
        match self.stack.last() {
            Some(Frame::Reference { reference, .. }) => *reference,
            _ => panic!("no current reference"),
        }
    }

    /// Begins the list of values of an attribute of the current object that has several: each
    /// `set_*` method then adds one, until [`end_values`](Builder::end_values).
    ///
    /// Returns `false` if the list is refused, which is recorded: the attribute has a single value,
    /// or the list is in another one. It is then not begun: do not call `end_values`.
    pub fn begin_values(&mut self, attr: AttrId) -> bool {
        if self.is_in_values() || !self.model().attribute(attr).is_many() {
            self.report_wrong_type(attr, None);
            return false;
        }
        self.codes.clear();
        self.stack.push(Frame::Values { attr, count: 0 });
        true
    }

    /// `true` if the current frame is a list of values.
    fn is_in_values(&self) -> bool {
        matches!(self.stack.last(), Some(Frame::Values { .. }))
    }

    /// Ends the current list of values, which replaces the one that the attribute may have (a key
    /// repeated in a JSON object). An empty list leaves the attribute without a value.
    ///
    /// # Panics
    /// If the current frame is not a list of values.
    pub fn end_values(&mut self) {
        let Some(Frame::Values { attr, .. }) = self.stack.pop() else {
            panic!("no current list of values");
        };
        let Some(Frame::Object { id, .. }) = self.stack.last() else {
            panic!("no current object");
        };
        let codes = self.codes.iter().copied().collect();
        self.store.set_codes(*id, attr, codes);
    }

    /// Sets an attribute of the current object from a text, converted according to its type:
    /// a number for `Int` and `Float`, `true` or `false` for `Boolean`, an ISO 8601 date for
    /// `Date`, an RFC 3339 instant with an offset for `DateTime`, the text of a literal for an enum.
    ///
    /// A text that cannot be converted is ignored, with an error, as is a single value for an
    /// attribute that has several. The same goes for the other `set_*` methods, which add a value
    /// to the current list of values, if there is one.
    pub fn set_text(&mut self, attr: AttrId, text: &str) {
        let attr_type = self.model().attribute(attr).attr_type();
        // The store refuses an instant finer than the microsecond rather than truncating it,
        // which would lose information.
        match parse_written(self.model(), attr_type, text) {
            Some(value) => self.set(attr, value, || text.to_owned()),
            None => self.report_wrong_type(attr, Some(text)),
        }
    }

    /// Sets an attribute from an integer: accepted for an `Int` and for a `Float`.
    pub fn set_int(&mut self, attr: AttrId, value: i64) {
        match self.model().attribute(attr).attr_type() {
            AttrType::Int => self.set(attr, Value::Int(value), || value.to_string()),
            AttrType::Float => self.set(attr, Value::Float(value as f64), || value.to_string()),
            _ => self.report_wrong_type(attr, Some(&value.to_string())),
        }
    }

    /// Sets an attribute from a float: accepted for a `Float` only (the store checks the type).
    pub fn set_float(&mut self, attr: AttrId, value: f64) {
        self.set(attr, Value::Float(value), || value.to_string());
    }

    /// Sets an attribute from a boolean: accepted for a `Boolean` only (the store checks the
    /// type).
    pub fn set_bool(&mut self, attr: AttrId, value: bool) {
        self.set(attr, Value::Bool(value), || value.to_string());
    }

    /// Records the identifier of the target of a non-containment reference of the current
    /// object: the single reference takes it, a list adds it at its end. The reference stays
    /// unresolved until the document resolves its links ([`Document::resolve_links`]).
    ///
    /// [`Document::resolve_links`]: crate::document::Document::resolve_links
    ///
    /// # Panics
    /// If the current frame is not an object, or the reference contains its objects.
    pub fn add_link(&mut self, reference: RefId, identifier: &str) {
        let Some(Frame::Object { id, .. }) = self.stack.last() else {
            panic!("no current object");
        };
        self.store.add_unresolved(*id, reference, identifier);
    }

    /// Records that the value of a non-containment reference of the current object has another
    /// kind than `expected` (a text, or an array of texts): its path ends with the reference,
    /// and the position in the array for an element (`position`).
    pub fn report_wrong_link(
        &mut self,
        reference: RefId,
        expected: Structure,
        position: Option<usize>,
    ) {
        if self.errors.count() {
            let mut path = self.path();
            let name = self.model().reference(reference).name().to_owned();
            path.0.push(PathSegment::Name(name));
            if let Some(position) = position {
                path.0.push(PathSegment::Index(position));
            }
            self.errors.kept.push(LoadError {
                path,
                kind: LoadErrorKind::WrongStructure { expected },
                value: None,
            });
        }
    }

    /// A null value: the attribute stays unset. It is refused among the values of a list: leaving
    /// it out would shift the following ones without a word.
    pub fn set_null(&mut self, attr: AttrId) {
        self.set(attr, Value::Unset, || "null".to_owned());
    }

    /// Records an error at the current position: the current object, or the current reference.
    /// For an error found by the reader, such as an unknown key.
    pub fn report(&mut self, kind: LoadErrorKind) {
        if self.errors.count() {
            let error = LoadError {
                path: self.path(),
                kind,
                value: None,
            };
            self.errors.kept.push(error);
        }
    }

    /// Records an error of type for an attribute of the current object, whose name ends the
    /// path, or for the current value of a list, whose rank ends it. `value` is the offending value
    /// as the file gives it, shortened to 40 characters; the reader gives `None` for a value it
    /// cannot show, such as an object.
    pub fn report_wrong_type(&mut self, attr: AttrId, value: Option<&str>) {
        if self.errors.count() {
            let element = self.is_in_values();
            let attribute = self.model().attribute(attr);
            let kind = if attribute.is_many() && !element {
                LoadErrorKind::WrongStructure {
                    expected: Structure::ArrayOfValues,
                }
            } else {
                LoadErrorKind::WrongValueType {
                    attribute: attribute.name().to_owned(),
                    expected: self.model().type_name(attribute.attr_type()).to_owned(),
                }
            };
            let mut path = self.path();
            if !element {
                path.0.push(PathSegment::Name(attribute.name().to_owned()));
            }
            self.errors.kept.push(LoadError {
                path,
                kind,
                value: value.map(shorten),
            });
        }
        self.next_value();
    }

    /// The filled fragment, or, if there was at least one error, the errors. The fragment is
    /// then dropped.
    pub fn finish(self) -> Result<Loaded, LoadFailure> {
        if self.errors.total == 0 {
            Ok(Loaded {
                fragment: Fragment::new(self.store, self.heads, self.shape),
            })
        } else {
            Err(LoadFailure {
                errors: self.errors.kept,
                error_count: self.errors.total,
            })
        }
    }

    /// Goes to the next value of the current list, if there is one.
    fn next_value(&mut self) {
        if let Some(Frame::Values { count, .. }) = self.stack.last_mut() {
            *count += 1;
        }
    }

    /// Sets an attribute of the current object, or adds a value to the current list. `shown` gives
    /// the offending value as a text; it is only called if the store refuses the value (a closure,
    /// like a lambda in C++ or Java, so that nothing is formatted when all goes well).
    fn set(&mut self, attr: AttrId, value: Value<'_>, shown: impl FnOnce() -> String) {
        let set = match self.stack.last() {
            Some(Frame::Object { id, .. }) => self.store.set(*id, attr, value),
            Some(Frame::Values { .. }) => {
                let code = self.store.encode_element(attr, value);
                code.map(|code| self.codes.push(code))
            }
            _ => panic!("no current object"),
        };
        match set {
            Ok(()) => self.next_value(),
            Err(StoreError::WrongValueType { .. }) => self.report_wrong_type(attr, Some(&shown())),
            Err(other) => self.report_store_error(other),
        }
    }

    /// Counts one more object in the current reference, or one more head, and returns the new
    /// count.
    fn count_object(&mut self) -> usize {
        match self.stack.last_mut() {
            Some(Frame::Reference { count, .. } | Frame::Heads { count }) => {
                *count += 1;
                *count
            }
            _ => panic!("no current reference"),
        }
    }

    /// The object that holds the current reference.
    fn parent_object(&self) -> ObjectId {
        match self.stack.iter().rev().nth(1) {
            Some(Frame::Object { id, .. }) => *id,
            _ => panic!("reference without an object"),
        }
    }

    /// The name of the branch, for an error on a second head: the last reference of the base
    /// path, or `/` for the root.
    fn branch_name(&self) -> String {
        let last_name = self.base.0.iter().rev().find_map(|segment| match segment {
            PathSegment::Name(name) => Some(name.clone()),
            PathSegment::Index(_) => None,
        });
        last_name.unwrap_or_else(|| "/".to_owned())
    }

    fn report_store_error(&mut self, error: StoreError) {
        let kind = match error {
            StoreError::AbstractClass { class } => LoadErrorKind::AbstractClass { class },
            StoreError::NonConformingClass { class, expected } => {
                LoadErrorKind::NonConformingClass { class, expected }
            }
            StoreError::ReferenceAlreadySet { reference } => {
                LoadErrorKind::ReferenceAlreadySet { reference }
            }
            // `set` reports a wrong type itself, with the attribute in the path; the builder
            // creates no root, always appends, deletes nothing and sets no link to an object:
            // these cannot reach here.
            StoreError::WrongValueType { .. }
            | StoreError::RootAlreadyExists
            | StoreError::PositionOutOfRange { .. }
            | StoreError::RootNotDeletable
            | StoreError::DeadTarget { .. } => {
                unreachable!("builder misuse of the store: {error}")
            }
        };
        self.report(kind);
    }

    /// The path of the current position, from the root of the document: the base path, then
    /// reference names and positions in lists.
    fn path(&self) -> DataPath {
        let model = self.model();
        let mut segments = self.base.0.clone();
        for frame in &self.stack {
            match frame {
                Frame::Heads { count } if self.shape.many && *count > 0 => {
                    segments.push(PathSegment::Index(*count - 1));
                }
                Frame::Reference { reference, count } => {
                    let compiled = model.reference(*reference);
                    segments.push(PathSegment::Name(compiled.name().to_owned()));
                    if compiled.is_many() && *count > 0 {
                        segments.push(PathSegment::Index(*count - 1));
                    }
                }
                Frame::Values { attr, count } => {
                    let attribute = model.attribute(*attr);
                    segments.push(PathSegment::Name(attribute.name().to_owned()));
                    segments.push(PathSegment::Index(*count));
                }
                _ => {}
            }
        }
        DataPath(segments)
    }
}

/// The first [`MAX_VALUE_CHARS`] characters of a text, followed by `…` if it is longer.
/// Characters, not bytes, so that a UTF-8 character is never cut.
pub(crate) fn shorten(text: &str) -> String {
    let mut chars = text.chars();
    let mut short: String = chars.by_ref().take(MAX_VALUE_CHARS).collect();
    if chars.next().is_some() {
        short.push('…');
    }
    short
}

/// A load that succeeded: the fragment.
#[derive(Debug)]
pub struct Loaded {
    pub fragment: Fragment,
}

/// A load refused: its errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadFailure {
    /// The first [`MAX_REPORTED`] errors, in file order.
    pub errors: Vec<LoadError>,
    pub error_count: usize,
}

/// The form for the log: the first error and the number of the others, without any value.
impl fmt::Display for LoadFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.errors.first() {
            Some(first) if self.error_count > 1 => {
                write!(f, "{first} (and {} more errors)", self.error_count - 1)
            }
            Some(first) => write!(f, "{first}"),
            None => f.write_str("load refused"),
        }
    }
}

impl std::error::Error for LoadFailure {}

/// One step of a [`DataPath`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathSegment {
    /// The name of a reference or of an attribute.
    Name(String),
    /// A position in a list.
    Index(usize),
}

/// The path of a datum in the model, from the root object: reference names and positions in
/// lists. Displayed as `/stations/0/equipements/1/mesures/2/valeur`; the root is `/`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DataPath(pub Vec<PathSegment>);

impl fmt::Display for DataPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str("/");
        }
        for segment in &self.0 {
            match segment {
                PathSegment::Name(name) => write!(f, "/{name}")?,
                PathSegment::Index(index) => write!(f, "/{index}")?,
            }
        }
        Ok(())
    }
}

/// An error that refuses a load.
///
/// Two forms: `Display` for the log, which never shows a text taken from the data file (user
/// data must not reach the log): neither the offending value, nor an unknown key or class name;
/// and [`user_message`](LoadError::user_message) for the user, which shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub path: DataPath,
    pub kind: LoadErrorKind,
    /// The offending value of an error of type, shortened to 40 characters followed by `…`.
    pub value: Option<String>,
}

/// The message for the user, with what the file gives: the offending value, the unknown key or
/// the unknown class name, shortened to 40 characters (parameter `found`). `Display`, for the
/// log, never gives them.
impl ToUserMessage for LoadError {
    fn user_message(&self) -> UserMessage {
        // An error of the system has no path: the file is given by the source.
        if let LoadErrorKind::Io { .. } = self.kind {
            return self.kind.user_message();
        }
        let found = match (&self.kind, &self.value) {
            (_, Some(value)) => Some(value.clone()),
            (LoadErrorKind::UnknownKey { key: text }, None)
            | (LoadErrorKind::UnknownClass { name: text }, None)
            | (LoadErrorKind::AmbiguousClass { name: text, .. }, None) => Some(shorten(text)),
            _ => None,
        };
        let id = if found.is_some() {
            "data-located-found"
        } else {
            "data-located"
        };
        let message = UserMessage::new(id)
            .text("path", &self.path)
            .message("detail", self.kind.user_message());
        match found {
            Some(found) => message.text("found", found),
            None => message,
        }
    }
}

impl ToUserMessage for LoadErrorKind {
    fn user_message(&self) -> UserMessage {
        match self {
            // The key and the class name are given by `found`, with the path.
            LoadErrorKind::UnknownKey { .. } => UserMessage::new("data-unknown-key"),
            LoadErrorKind::WrongValueType {
                attribute,
                expected,
            } => UserMessage::new("data-wrong-value-type")
                .text("attribute", attribute)
                .text("expected", expected),
            LoadErrorKind::UnknownClass { .. } => UserMessage::new("data-unknown-class"),
            LoadErrorKind::AmbiguousClass { candidates, .. } => {
                UserMessage::new("data-ambiguous-class").list("candidates", candidates)
            }
            LoadErrorKind::AbstractClass { class } => {
                UserMessage::new("data-abstract-class").text("class", class)
            }
            LoadErrorKind::NonConformingClass { class, expected } => {
                UserMessage::new("data-non-conforming-class")
                    .text("class", class)
                    .text("expected", expected)
            }
            LoadErrorKind::ReferenceAlreadySet { reference } => {
                UserMessage::new("data-reference-already-set").text("reference", reference)
            }
            LoadErrorKind::Syntax { line, column } => UserMessage::new("data-syntax")
                .count("line", *line)
                .count("column", *column),
            LoadErrorKind::WrongStructure { expected } => UserMessage::new(match expected {
                Structure::ArrayOfObjects => "data-expected-array-of-objects",
                Structure::Object => "data-expected-object",
                Structure::ClassName => "data-expected-class-name",
                Structure::Text => "data-expected-text",
                Structure::ArrayOfTexts => "data-expected-array-of-texts",
                Structure::ArrayOfValues => "data-expected-array-of-values",
            }),
            LoadErrorKind::Io { kind, message } => io_message(*kind, message),
        }
    }
}

/// What went wrong while loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadErrorKind {
    /// A key is neither `_type_` nor the name of an attribute or a reference of the class.
    UnknownKey { key: String },
    /// A value cannot be converted to the type of its attribute.
    WrongValueType { attribute: String, expected: String },
    /// `_type_` names no class of the model.
    UnknownClass { name: String },
    /// `_type_` is a name that fits several classes of the model (see [`crate::naming`]):
    /// `candidates`, their full names, sorted.
    AmbiguousClass {
        name: String,
        candidates: Vec<String>,
    },
    /// The class of an object is abstract.
    AbstractClass { class: String },
    /// The class of an object is neither the declared type nor one of its subclasses.
    NonConformingClass { class: String, expected: String },
    /// A single reference holds more than one object.
    ReferenceAlreadySet { reference: String },
    /// The file is not well-formed, or has an unexpected structure.
    Syntax { line: usize, column: usize },
    /// The file holds a value of another kind than expected: an object where an array was
    /// expected, for example.
    WrongStructure { expected: Structure },
    /// The file could not be read: the kind of the error, and the text of the system.
    Io {
        kind: std::io::ErrorKind,
        message: String,
    },
}

/// The form for the log, without the offending value.
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.path)?;
        match &self.kind {
            // A key and a class name come from the file: they may be data (a dictionary used
            // by mistake), so only the message for the user shows them.
            LoadErrorKind::UnknownKey { .. } => f.write_str("unknown key"),
            LoadErrorKind::WrongValueType {
                attribute,
                expected,
            } => {
                write!(
                    f,
                    "attribute `{attribute}` expects a value of type `{expected}`"
                )
            }
            LoadErrorKind::UnknownClass { .. } => f.write_str("unknown class name in `_type_`"),
            // The name read is a value of the file: not in the log; the candidates are names of
            // the model.
            LoadErrorKind::AmbiguousClass { candidates, .. } => write!(
                f,
                "ambiguous class name in `_type_`: it fits {}",
                crate::metamodel::quoted_list(candidates)
            ),
            LoadErrorKind::AbstractClass { class } => write!(f, "class `{class}` is abstract"),
            LoadErrorKind::NonConformingClass { class, expected } => {
                write!(f, "class `{class}` is not a `{expected}`")
            }
            LoadErrorKind::ReferenceAlreadySet { reference } => {
                write!(
                    f,
                    "single reference `{reference}` holds more than one object"
                )
            }
            LoadErrorKind::WrongStructure { expected } => write!(f, "expected {expected}"),
            LoadErrorKind::Syntax { line, column } => {
                write!(f, "invalid JSON at line {line}, column {column}")
            }
            LoadErrorKind::Io { message, .. } => write!(f, "read error: {message}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// What a data file was expected to hold at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Structure {
    /// An array of objects: the value of a list (a branch or a reference with many objects).
    ArrayOfObjects,
    /// An object: the value of a single branch or reference, or an element of a list.
    Object,
    /// The name of a class: the value of `_type_`.
    ClassName,
    /// A text: the identifier of the target of a single non-containment reference.
    Text,
    /// An array of texts: the identifiers of the targets of a list of non-containment
    /// references.
    ArrayOfTexts,
    /// An array of values: those of an attribute that has several.
    ArrayOfValues,
}

impl fmt::Display for Structure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Structure::ArrayOfObjects => "an array of objects",
            Structure::Object => "an object",
            Structure::ClassName => "a class name",
            Structure::Text => "a text",
            Structure::ArrayOfTexts => "an array of texts",
            Structure::ArrayOfValues => "an array of values",
        })
    }
}
