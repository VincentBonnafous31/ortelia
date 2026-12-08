//! The metamodel: what the data of an application look like, known only at run time.
//!
//! A model is read from one or more model files ([`file`]), then compiled ([`Model::load`], which
//! names the file in cause in its errors, or [`Model::compile`]) into a form made for fast
//! access:
//! - every class, attribute and reference gets a small identifier, resolved once from its name;
//! - every attribute and reference gets a fixed position in its class, the same in all
//!   subclasses (inherited features come first), so a store can find a value without looking
//!   anything up by name;
//! - a subclass test takes constant time (single inheritance, see [`Model::is_subclass_of`]).

mod compile;
pub mod file;

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use crate::condition::{CheckedCondition, ConditionError};
use crate::json_error::{JsonError, declared_format_version};
use crate::message::{ToUserMessage, UserMessage};
use crate::validation::Feature;
use crate::value::OwnedValue;
use file::Severity;

pub use file::ModelFile;

/// Identifier of a class in a compiled [`Model`].
///
/// A *newtype*: a `u16` wrapped in its own type, so that a class identifier cannot be mixed up
/// with another small integer, as two C `typedef`s could be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassId(u16);

impl ClassId {
    /// Position of the class in [`Model::classes`].
    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// Identifier of an enum in a compiled [`Model`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnumId(u16);

/// Identifier of an attribute: the class that declares it, and its position in the layout of
/// that class and of all its subclasses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttrId {
    owner: ClassId,
    index: u16,
}

impl AttrId {
    /// The class that declares the attribute.
    pub fn owner(self) -> ClassId {
        self.owner
    }

    /// Position of the attribute among the attributes of any class that has it.
    pub fn index(self) -> usize {
        usize::from(self.index)
    }

    /// An identifier for the samples of the messages (feature `test-support`).
    #[cfg(feature = "test-support")]
    pub fn sample() -> AttrId {
        AttrId {
            owner: ClassId(0),
            index: 0,
        }
    }
}

/// Identifier of a reference, containment or not, like [`AttrId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RefId {
    owner: ClassId,
    index: u16,
}

impl RefId {
    /// The class that declares the reference.
    pub fn owner(self) -> ClassId {
        self.owner
    }

    /// Position of the reference among the references of any class that has it.
    pub fn index(self) -> usize {
        usize::from(self.index)
    }
}

/// How the value of an attribute is stored. A data type is reduced to its base type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrType {
    String,
    /// Signed 64-bit integer.
    Int,
    /// 64-bit float.
    Float,
    Boolean,
    /// Civil date, without time or time zone.
    Date,
    /// UTC instant, to the microsecond.
    DateTime,
    Enum(EnumId),
}

/// The names of the base types, available in every model without declaration.
pub const BASE_TYPES: [(&str, AttrType); 6] = [
    ("String", AttrType::String),
    ("Int", AttrType::Int),
    ("Float", AttrType::Float),
    ("Boolean", AttrType::Boolean),
    ("Date", AttrType::Date),
    ("DateTime", AttrType::DateTime),
];

/// The limits that a data type puts on the values of an attribute: those of the data type of the
/// attribute and of every data type it derives from, merged at compilation.
///
/// Shared by `Arc` between the attributes of a same data type (a `std::shared_ptr<const Facets>`).
#[derive(Debug, Clone, Default)]
pub struct Facets {
    /// Every pattern of the chain, compiled once: a text must contain a match of each.
    patterns: Vec<regex::Regex>,
    /// The strictest bounds of the chain.
    min: Option<f64>,
    max: Option<f64>,
    min_length: Option<i64>,
    max_length: Option<i64>,
}

impl Facets {
    /// The patterns, as written in the model, from the data type of the attribute down to its
    /// base type.
    pub fn patterns(&self) -> impl Iterator<Item = &regex::Regex> {
        self.patterns.iter()
    }

    pub fn min(&self) -> Option<f64> {
        self.min
    }

    pub fn max(&self) -> Option<f64> {
        self.max
    }

    /// The smallest number of characters (not bytes) of a text.
    pub fn min_length(&self) -> Option<i64> {
        self.min_length
    }

    /// The largest number of characters (not bytes) of a text.
    pub fn max_length(&self) -> Option<i64> {
        self.max_length
    }

    /// `true` if the data types of the chain declare no facet at all.
    fn is_empty(&self) -> bool {
        self.patterns.is_empty()
            && self.min.is_none()
            && self.max.is_none()
            && self.min_length.is_none()
            && self.max_length.is_none()
    }
}

/// `Regex` has no `PartialEq`: two facets compare their patterns by their text.
impl PartialEq for Facets {
    fn eq(&self, other: &Facets) -> bool {
        self.patterns.len() == other.patterns.len()
            && self
                .patterns
                .iter()
                .zip(&other.patterns)
                .all(|(a, b)| a.as_str() == b.as_str())
            && self.min == other.min
            && self.max == other.max
            && self.min_length == other.min_length
            && self.max_length == other.max_length
    }
}

/// An attribute of a compiled class.
#[derive(Debug, Clone)]
pub struct Attribute {
    name: String,
    id: AttrId,
    attr_type: AttrType,
    required: bool,
    unit: Option<String>,
    identifier: bool,
    /// `None` for an attribute of a base type or of an enum, or of data types without facet.
    facets: Option<Arc<Facets>>,
}

impl Attribute {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> AttrId {
        self.id
    }

    pub fn attr_type(&self) -> AttrType {
        self.attr_type
    }

    /// `true` if the attribute must have a value (`lowerBound` 1).
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// The unit of the values (`m`, `kg`…), if the model declares one.
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }

    /// `true` for the identifier attribute of its class (`identifier` in the model file).
    pub fn is_identifier(&self) -> bool {
        self.identifier
    }

    /// The facets of the data type of the attribute and of the data types it derives from;
    /// `None` for a base type, an enum, or data types that declare no facet.
    pub fn facets(&self) -> Option<&Facets> {
        self.facets.as_deref()
    }
}

/// A reference of a compiled class: a containment reference, or a non-containment one, which
/// designates objects of its target class by their identifier.
#[derive(Debug, Clone)]
pub struct Reference {
    name: String,
    id: RefId,
    target: ClassId,
    many: bool,
    /// The largest number of children; `None` when unbounded.
    upper_bound: Option<usize>,
    /// The smallest number of elements, as the model file declares it.
    lower_bound: usize,
    containment: bool,
}

impl Reference {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> RefId {
        self.id
    }

    /// The declared type of the children.
    pub fn target(&self) -> ClassId {
        self.target
    }

    /// `true` for a list, `false` for a single reference (zero or one child).
    pub fn is_many(&self) -> bool {
        self.many
    }

    /// The largest number of children the reference holds: 1 for a single reference, the
    /// declared `upperBound` for a list, `None` for an unbounded list.
    pub fn upper_bound(&self) -> Option<usize> {
        self.upper_bound
    }

    /// `true` if the model file declares a lower bound of 1 or more.
    pub fn is_required(&self) -> bool {
        self.lower_bound >= 1
    }

    /// The smallest number of elements the reference must hold (`lowerBound`, 0 by default).
    pub fn lower_bound(&self) -> usize {
        self.lower_bound
    }

    /// `true` if the reference contains its objects (the default); `false` if it designates
    /// them, by the value of the identifier attribute of their class.
    pub fn is_containment(&self) -> bool {
        self.containment
    }
}

/// A compiled class, with its full layout: inherited attributes and references first.
#[derive(Debug, Clone)]
pub struct Class {
    name: String,
    id: ClassId,
    is_abstract: bool,
    /// The chain of ancestors, from the root class down to this class (included). The JVMs call
    /// this the *display* of a class: `display[depth(A)] == A` tells whether this class is an A.
    display: Vec<ClassId>,
    has_subclasses: bool,
    attributes: Vec<Attribute>,
    references: Vec<Reference>,
    /// The required attributes, inherited ones included, computed once at compilation.
    required_attributes: Vec<AttrId>,
    /// The identifier attribute, declared or inherited, if any.
    identifier: Option<AttrId>,
}

impl Class {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> ClassId {
        self.id
    }

    pub fn is_abstract(&self) -> bool {
        self.is_abstract
    }

    /// The super class, if any.
    pub fn super_class(&self) -> Option<ClassId> {
        self.ancestors().next()
    }

    /// The ancestors, nearest first (the super class, then its super class...).
    pub fn ancestors(&self) -> impl Iterator<Item = ClassId> + '_ {
        self.display[..self.depth()].iter().rev().copied()
    }

    /// Number of ancestors: 0 for a class without super class.
    pub fn depth(&self) -> usize {
        self.display.len() - 1
    }

    /// `true` if at least one class inherits from this one.
    pub fn has_subclasses(&self) -> bool {
        self.has_subclasses
    }

    /// All the attributes, inherited ones first, in the order of their positions.
    pub fn attributes(&self) -> &[Attribute] {
        &self.attributes
    }

    /// All the references, containment or not, inherited ones first, in the order of their
    /// positions.
    pub fn references(&self) -> &[Reference] {
        &self.references
    }

    /// The required attributes, declared or inherited, in the order of their positions. Empty
    /// for most classes, so that checking them costs nothing.
    pub fn required_attributes(&self) -> &[AttrId] {
        &self.required_attributes
    }

    /// The identifier attribute, declared or inherited: the value by which a non-containment
    /// reference designates an object of the class.
    pub fn identifier(&self) -> Option<AttrId> {
        self.identifier
    }

    /// Finds an attribute, declared or inherited, by its name. Call it once, not on every access.
    pub fn attribute(&self, name: &str) -> Option<AttrId> {
        // A linear search: classes have few attributes, and comparing a few short strings is
        // as fast as hashing one.
        self.attributes
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.id)
    }

    /// Finds a reference, containment or not, declared or inherited, by its name.
    pub fn reference(&self, name: &str) -> Option<RefId> {
        self.references
            .iter()
            .find(|r| r.name == name)
            .map(|r| r.id)
    }

    /// Finds an attribute, else a reference, declared or inherited, by its name.
    pub fn feature(&self, name: &str) -> Option<Feature> {
        self.attribute(name)
            .map(Feature::Attribute)
            .or_else(|| self.reference(name).map(Feature::Reference))
    }
}

/// A compiled enum.
#[derive(Debug, Clone)]
pub struct EnumType {
    name: String,
    literals: Vec<String>,
}

impl EnumType {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The literals, in their declaration order.
    pub fn literals(&self) -> &[String] {
        &self.literals
    }

    /// Finds the index of a literal by its name.
    pub fn literal(&self, name: &str) -> Option<u32> {
        // Enums are short: a linear search is enough.
        let index = self.literals.iter().position(|l| l == name)?;
        u32::try_from(index).ok()
    }
}

/// A constraint of a class, checked against it at compilation: what its objects, and those of
/// its subclasses, must respect.
#[derive(Debug, Clone)]
pub struct Constraint {
    name: String,
    /// The class that declares the constraint.
    class: ClassId,
    severity: Severity,
    message: Option<String>,
    feature: Option<Feature>,
    condition: CheckedCondition,
    /// `true` if the condition contains a `Unique`, which reads the neighbours of the object:
    /// the working copy of a form alone cannot tell it.
    global: bool,
}

impl Constraint {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The class that declares the constraint.
    pub fn class(&self) -> ClassId {
        self.class
    }

    /// The severity declared, `Error` when the file gives none.
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// The key of the label that gives the message, if the file gives one.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// The feature whose field shows the problem; `None`: the object as a whole.
    pub fn feature(&self) -> Option<Feature> {
        self.feature
    }

    pub fn condition(&self) -> &CheckedCondition {
        &self.condition
    }

    /// `true` if the condition reads the neighbours of the object (a `Unique`).
    pub fn is_global(&self) -> bool {
        self.global
    }
}

/// A compiled model. Immutable once compiled: it is shared with `Arc<Model>`.
#[derive(Debug, Clone)]
pub struct Model {
    classes: Vec<Class>,
    enums: Vec<EnumType>,
    class_by_name: HashMap<String, ClassId>,
    /// The constraints of all the classes, in the order of the classes, then of their
    /// declaration.
    constraints: Vec<Constraint>,
    /// Indexed by [`ClassId`]: the indices in `constraints` of those that apply to the class,
    /// those of its super classes first (from the root of the hierarchy down), like a table of
    /// virtual methods prepared once per class.
    constraints_of: Vec<Vec<usize>>,
    /// Indexed by [`ClassId`]: `true` for a class whose objects a non-containment reference may
    /// designate (its target class or a subclass of it).
    designable: Vec<bool>,
    /// `true` if a class has a non-containment reference.
    has_links: bool,
    /// The default values, by attribute. A table rather than a field of [`Attribute`]: an
    /// inherited attribute is copied into the layout of each subclass, with the same identifier,
    /// so one entry serves them all (like a `HashMap<Integer, Object>` in Java).
    defaults: HashMap<AttrId, OwnedValue>,
}

impl Model {
    /// Reads and compiles the model described by one or more model files, each with its name.
    /// An error names the file in cause: the file being read, or the one that declares the
    /// class, enum or data type in cause.
    pub fn load(files: &[NamedModelFile]) -> Result<Model, ModelLoadError> {
        let mut parsed = Vec::with_capacity(files.len());
        for file in files {
            let located = |kind| ModelLoadError {
                file: Some(file.name.clone()),
                kind,
            };
            // The version first: a file of another format is refused for its version. A file
            // whose version cannot be read fails the reading below.
            if let Some(found) = declared_format_version(&file.text)
                && found != MODEL_FORMAT_VERSION
            {
                return Err(located(ModelLoadErrorKind::Version { found }));
            }
            let model_file = ModelFile::parse(&file.text).map_err(|error| {
                located(ModelLoadErrorKind::Syntax(JsonError::from_serde(&error)))
            })?;
            parsed.push(model_file);
        }
        compile::compile(&parsed).map_err(|located| ModelLoadError {
            file: located.file.map(|index| files[index].name.clone()),
            kind: ModelLoadErrorKind::Compile(located.error),
        })
    }

    /// Compiles the model described by one or more model files already read, without checking
    /// their version. For tests and tools; an application reads its model with [`Model::load`].
    pub fn compile(files: &[ModelFile]) -> Result<Model, ModelError> {
        compile::compile(files).map_err(|located| located.error)
    }

    /// `true` if some class has a non-containment reference: otherwise, nothing has to be
    /// resolved, and no deletion has links to update.
    pub fn has_links(&self) -> bool {
        self.has_links
    }

    /// `true` if a non-containment reference may designate an object of `class`.
    pub fn is_designable(&self, class: ClassId) -> bool {
        self.designable[class.index()]
    }

    /// Finds a class by its name.
    pub fn class_id(&self, name: &str) -> Option<ClassId> {
        self.class_by_name.get(name).copied()
    }

    pub fn class(&self, id: ClassId) -> &Class {
        &self.classes[id.index()]
    }

    pub fn classes(&self) -> &[Class] {
        &self.classes
    }

    /// Every constraint of the model, in the order of the classes, then of their declaration.
    pub fn constraints(&self) -> &[Constraint] {
        &self.constraints
    }

    /// The constraints that apply to the objects of `class`: those of its super classes first,
    /// from the root of the hierarchy down, then its own, each in the order of its declaration.
    pub fn constraints_of(&self, class: ClassId) -> impl Iterator<Item = &Constraint> + '_ {
        self.constraints_of[class.index()]
            .iter()
            .map(|&index| &self.constraints[index])
    }

    /// The default value of an attribute, read and checked with the model: the value given to it
    /// when the user creates an object. `None` if the attribute declares none.
    pub fn default_value(&self, attr: AttrId) -> Option<&OwnedValue> {
        self.defaults.get(&attr)
    }

    /// The default values of the attributes of `class`, inherited ones first, in the order of
    /// [`Class::attributes`].
    pub fn defaults_of(&self, class: ClassId) -> impl Iterator<Item = (AttrId, &OwnedValue)> + '_ {
        self.classes[class.index()]
            .attributes()
            .iter()
            .filter_map(|attribute| {
                let id = attribute.id();
                self.defaults.get(&id).map(|value| (id, value))
            })
    }

    pub fn enum_type(&self, id: EnumId) -> &EnumType {
        &self.enums[usize::from(id.0)]
    }

    /// Finds an enum by its name. A linear search: for checks done once, at the opening.
    pub fn enum_id(&self, name: &str) -> Option<EnumId> {
        let index = self.enums.iter().position(|e| e.name == name)?;
        Some(EnumId(u16::try_from(index).ok()?))
    }

    pub fn attribute(&self, id: AttrId) -> &Attribute {
        // The declaring class has the attribute at its position, like all its subclasses.
        &self.class(id.owner).attributes[id.index()]
    }

    pub fn reference(&self, id: RefId) -> &Reference {
        &self.class(id.owner).references[id.index()]
    }

    /// `true` if `class` is `ancestor` or one of its subclasses, in constant time.
    ///
    /// In single inheritance, the ancestor of `class` at the depth of `ancestor` is unique: it is
    /// the JVM subtype test for primary super classes.
    pub fn is_subclass_of(&self, class: ClassId, ancestor: ClassId) -> bool {
        let depth = self.class(ancestor).depth();
        self.class(class).display.get(depth) == Some(&ancestor)
    }

    /// The name of a type, for messages: a base type name or the name of the enum.
    pub fn type_name(&self, attr_type: AttrType) -> &str {
        match attr_type {
            AttrType::Enum(id) => self.enum_type(id).name(),
            base => BASE_TYPES
                .iter()
                .find(|(_, t)| *t == base)
                .map(|(name, _)| *name)
                .unwrap_or("?"),
        }
    }
}

/// The version of the model file format that this code reads.
pub const MODEL_FORMAT_VERSION: &str = "0.4";

/// The text of a model file, with the name that errors give it (usually its path).
#[derive(Debug, Clone)]
pub struct NamedModelFile {
    pub name: String,
    pub text: String,
}

/// An error that prevents a model from loading, with the file in cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelLoadError {
    /// `None` for an error about the whole model ([`ModelError::TooLarge`]).
    pub file: Option<String>,
    pub kind: ModelLoadErrorKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelLoadErrorKind {
    /// The file is not valid JSON, or does not follow the format (unknown key, missing key,
    /// value of the wrong type).
    Syntax(JsonError),
    /// The file declares another version of the format than [`MODEL_FORMAT_VERSION`].
    Version { found: String },
    /// The model does not compile.
    Compile(ModelError),
}

impl fmt::Display for ModelLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}: ")?;
        }
        match &self.kind {
            ModelLoadErrorKind::Syntax(error) => write!(f, "{error}"),
            ModelLoadErrorKind::Version { found } => write!(
                f,
                "unsupported formatVersion `{found}` (expected `{MODEL_FORMAT_VERSION}`)"
            ),
            ModelLoadErrorKind::Compile(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ModelLoadError {}

impl ToUserMessage for ModelLoadError {
    fn user_message(&self) -> UserMessage {
        let detail = match &self.kind {
            ModelLoadErrorKind::Syntax(error) => error.user_message(),
            ModelLoadErrorKind::Version { found } => UserMessage::new("model-version")
                .text("found", found)
                .text("expected", MODEL_FORMAT_VERSION),
            ModelLoadErrorKind::Compile(error) => error.user_message(),
        };
        match &self.file {
            Some(file) => UserMessage::new("model-file")
                .text("file", file)
                .message("detail", detail),
            None => detail,
        }
    }
}

/// An error that prevents a model from compiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// Two classes have the same name.
    DuplicateClass { name: String },
    /// Two enums or data types have the same name, or one has the name of a base type.
    DuplicateType { name: String },
    /// A super class is not in the model.
    UnknownSuperClass { class: String, super_class: String },
    /// A class inherits from itself, directly or not. `classes` lists the cycle.
    InheritanceCycle { classes: Vec<String> },
    /// The type of an attribute, or of a reference, is not in the model.
    UnknownType {
        type_name: String,
        class: String,
        feature: String,
    },
    /// The base types of a data type form a cycle.
    DataTypeCycle { name: String },
    /// A class declares an attribute or a reference whose name it already has, declared in
    /// `declared_in` (the class itself or one of its ancestors).
    DuplicateFeature {
        name: String,
        class: String,
        declared_in: String,
    },
    /// An attribute has an upper bound other than 1.
    MultiValuedAttribute { class: String, attribute: String },
    /// The default value of an attribute cannot be read as a value of its type, cannot be kept
    /// by a store (a non-finite number, an instant finer than the microsecond), or breaks a facet
    /// of its data type. `type_name` is the type as the file writes it.
    // `Box<str>` rather than `String` for the last two (16 bytes instead of 24, without the
    // capacity): with four `String`s, the error would be too large to return cheaply (Clippy's
    // `result_large_err`).
    InvalidDefaultValue {
        class: String,
        attribute: String,
        value: Box<str>,
        type_name: Box<str>,
    },
    /// The bounds of an attribute or of a reference are inconsistent: a lower bound other than
    /// 0 or 1 for an attribute, a negative lower bound, an upper bound of 0 or below -1, or a
    /// lower bound above a limited upper bound.
    InvalidBounds {
        class: String,
        feature: String,
        lower: i32,
        upper: i32,
    },
    /// An enum declares the same literal twice.
    DuplicateLiteral { enum_name: String, literal: String },
    /// A class has two identifier attributes, declared or inherited.
    DuplicateIdentifier {
        class: String,
        first: String,
        second: String,
    },
    /// The target class of a non-containment reference has no identifier attribute.
    TargetWithoutIdentifier {
        class: String,
        reference: String,
        target: String,
    },
    /// The identifier attribute of the target class of a non-containment reference is not
    /// stored as a text.
    IdentifierNotText {
        // `Class.reference`, in one text: four texts would make the error too large to return
        // by value (clippy `result_large_err`).
        reference: String,
        target: String,
        attribute: String,
    },
    /// More classes, enums, attributes or references than the identifiers can number.
    TooLarge { what: &'static str },
    /// The pattern of a data type is not a valid regular expression.
    InvalidPattern { data_type: String, pattern: String },
    /// The condition of a constraint does not check against its class. Boxed: the error of the
    /// condition would make the error too large to return by value (clippy `result_large_err`).
    Constraint {
        class: String,
        constraint: String,
        error: Box<ConditionError>,
    },
    /// The `feature` of a constraint is neither an attribute nor a reference of its class.
    ConstraintFeature {
        class: String,
        constraint: String,
        feature: String,
    },
    /// Two constraints that apply to a class, its own or inherited, have the same name.
    DuplicateConstraint { class: String, constraint: String },
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelError::DuplicateClass { name } => write!(f, "class `{name}` is declared twice"),
            ModelError::DuplicateType { name } => write!(f, "type `{name}` is declared twice"),
            ModelError::UnknownSuperClass { class, super_class } => {
                write!(f, "class `{class}`: unknown super class `{super_class}`")
            }
            ModelError::InheritanceCycle { classes } => {
                write!(f, "inheritance cycle: {}", classes.join(" -> "))
            }
            ModelError::UnknownType {
                type_name,
                class,
                feature,
            } => {
                write!(f, "`{class}.{feature}`: unknown type `{type_name}`")
            }
            ModelError::DataTypeCycle { name } => {
                write!(f, "data type `{name}`: its base types form a cycle")
            }
            ModelError::DuplicateFeature {
                name,
                class,
                declared_in,
            } => write!(
                f,
                "class `{class}`: `{name}` is already declared in class `{declared_in}`"
            ),
            ModelError::MultiValuedAttribute { class, attribute } => write!(
                f,
                "`{class}.{attribute}`: multi-valued attributes are not supported yet"
            ),
            // The default value is a text of the model, not a value of the user's data.
            ModelError::InvalidDefaultValue {
                class,
                attribute,
                value,
                type_name,
            } => write!(
                f,
                "`{class}.{attribute}`: default value `{value}` is not a value of type `{type_name}`"
            ),
            ModelError::InvalidBounds {
                class,
                feature,
                lower,
                upper,
            } => write!(
                f,
                "`{class}.{feature}`: invalid bounds (lowerBound {lower}, upperBound {upper})"
            ),
            ModelError::DuplicateLiteral { enum_name, literal } => {
                write!(
                    f,
                    "enum `{enum_name}`: literal `{literal}` is declared twice"
                )
            }
            ModelError::DuplicateIdentifier {
                class,
                first,
                second,
            } => write!(
                f,
                "class `{class}`: two identifier attributes, `{first}` and `{second}`"
            ),
            ModelError::TargetWithoutIdentifier {
                class,
                reference,
                target,
            } => write!(
                f,
                "`{class}.{reference}`: target class `{target}` has no identifier attribute"
            ),
            ModelError::IdentifierNotText {
                reference,
                target,
                attribute,
            } => write!(
                f,
                "`{reference}`: identifier `{target}.{attribute}` is not a text"
            ),
            ModelError::TooLarge { what } => write!(f, "too many {what} in the model"),
            ModelError::InvalidPattern { data_type, pattern } => write!(
                f,
                "data type `{data_type}`: `{pattern}` is not a valid regular expression"
            ),
            ModelError::Constraint {
                class,
                constraint,
                error,
            } => write!(f, "class `{class}`: constraint `{constraint}`: {error}"),
            ModelError::ConstraintFeature {
                class,
                constraint,
                feature,
            } => write!(
                f,
                "class `{class}`: constraint `{constraint}`: `{feature}` is neither an attribute                  nor a reference of the class"
            ),
            ModelError::DuplicateConstraint { class, constraint } => write!(
                f,
                "class `{class}`: two constraints are named `{constraint}`"
            ),
        }
    }
}

impl std::error::Error for ModelError {}

impl ToUserMessage for ModelError {
    fn user_message(&self) -> UserMessage {
        match self {
            ModelError::DuplicateClass { name } => {
                UserMessage::new("model-duplicate-class").text("name", name)
            }
            ModelError::DuplicateType { name } => {
                UserMessage::new("model-duplicate-type").text("name", name)
            }
            ModelError::UnknownSuperClass { class, super_class } => {
                UserMessage::new("model-unknown-super-class")
                    .text("class", class)
                    .text("super_class", super_class)
            }
            ModelError::InheritanceCycle { classes } => {
                UserMessage::new("model-inheritance-cycle").text("classes", classes.join(" -> "))
            }
            ModelError::UnknownType {
                type_name,
                class,
                feature,
            } => UserMessage::new("model-unknown-type")
                .text("type_name", type_name)
                .text("class", class)
                .text("feature", feature),
            ModelError::DataTypeCycle { name } => {
                UserMessage::new("model-data-type-cycle").text("name", name)
            }
            ModelError::DuplicateFeature {
                name,
                class,
                declared_in,
            } => UserMessage::new("model-duplicate-feature")
                .text("name", name)
                .text("class", class)
                .text("declared_in", declared_in),
            ModelError::MultiValuedAttribute { class, attribute } => {
                UserMessage::new("model-multi-valued-attribute")
                    .text("class", class)
                    .text("attribute", attribute)
            }
            ModelError::InvalidDefaultValue {
                class,
                attribute,
                value,
                type_name,
            } => UserMessage::new("model-invalid-default-value")
                .text("class", class)
                .text("attribute", attribute)
                .text("value", value)
                .text("type_name", type_name),
            // The bounds may be negative: texts rather than counts.
            ModelError::InvalidBounds {
                class,
                feature,
                lower,
                upper,
            } => UserMessage::new("model-invalid-bounds")
                .text("class", class)
                .text("feature", feature)
                .text("lower", lower)
                .text("upper", upper),
            ModelError::DuplicateLiteral { enum_name, literal } => {
                UserMessage::new("model-duplicate-literal")
                    .text("enum_name", enum_name)
                    .text("literal", literal)
            }
            ModelError::DuplicateIdentifier {
                class,
                first,
                second,
            } => UserMessage::new("model-duplicate-identifier")
                .text("class", class)
                .text("first", first)
                .text("second", second),
            ModelError::TargetWithoutIdentifier {
                class,
                reference,
                target,
            } => UserMessage::new("model-target-without-identifier")
                .text("class", class)
                .text("reference", reference)
                .text("target", target),
            ModelError::IdentifierNotText {
                reference,
                target,
                attribute,
            } => UserMessage::new("model-identifier-not-text")
                .text("reference", reference)
                .text("target", target)
                .text("attribute", attribute),
            // `what` is `classes`, `enums`, `attributes` or `references`: the catalogs select
            // their word on it.
            ModelError::TooLarge { what } => UserMessage::new("model-too-large").text("what", what),
            ModelError::InvalidPattern { data_type, pattern } => {
                UserMessage::new("model-invalid-pattern")
                    .text("data_type", data_type)
                    .text("pattern", pattern)
            }
            ModelError::Constraint {
                class,
                constraint,
                error,
            } => UserMessage::new("model-constraint")
                .text("class", class)
                .text("constraint", constraint)
                .text("location", &error.location)
                .message("detail", error.kind.user_message()),
            ModelError::ConstraintFeature {
                class,
                constraint,
                feature,
            } => UserMessage::new("model-constraint-feature")
                .text("class", class)
                .text("constraint", constraint)
                .text("feature", feature),
            ModelError::DuplicateConstraint { class, constraint } => {
                UserMessage::new("model-duplicate-constraint")
                    .text("class", class)
                    .text("constraint", constraint)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_error::JsonErrorKind;

    fn named(name: &str, text: &str) -> NamedModelFile {
        NamedModelFile {
            name: name.to_owned(),
            text: text.to_owned(),
        }
    }

    const FIRST: &str = r#"{ "formatVersion": "0.4", "packages": [ { "name": "a", "classes": [
        { "name": "Base", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;

    /// Scenario "Erreur de syntaxe".
    #[test]
    fn syntax_error_names_the_second_file() {
        let second = "{ \"formatVersion\": \"0.4\", \"packages\": [\n  { \"name\": \"b\", \"classes\": [ { \"name\": \"X\"";
        let error = Model::load(&[named("a.model.json", FIRST), named("b.model.json", second)])
            .expect_err("truncated");
        assert_eq!(error.file.as_deref(), Some("b.model.json"));
        let ModelLoadErrorKind::Syntax(JsonError { line, column, .. }) = &error.kind else {
            panic!("{error}");
        };
        assert_eq!(*line, 2);
        assert!(*column > 0);
        let message = error.to_string();
        assert!(
            message.starts_with("b.model.json: line 2, column "),
            "{message}"
        );
    }

    /// Scenario "Type inconnu dans le second fichier".
    #[test]
    fn compile_error_names_the_file_of_the_class() {
        let second = r#"{ "formatVersion": "0.4", "packages": [ { "name": "b", "classes": [
            { "name": "Station", "superClass": "Base",
              "attributes": [ { "name": "altitude", "type": "Entier" } ] } ] } ] }"#;
        let error = Model::load(&[named("a.model.json", FIRST), named("b.model.json", second)])
            .expect_err("unknown type");
        assert_eq!(error.file.as_deref(), Some("b.model.json"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::UnknownType {
                type_name: "Entier".into(),
                class: "Station".into(),
                feature: "altitude".into()
            })
        );
        let message = error.to_string();
        for part in ["b.model.json", "Station", "altitude", "Entier"] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }

    /// A duplicate is reported in the file of its second declaration, a duplicate literal in the
    /// file of its enum, a cycle of data types in the file of a data type.
    #[test]
    fn other_errors_name_their_file() {
        let duplicate = r#"{ "formatVersion": "0.4", "packages": [ { "name": "b", "classes": [
            { "name": "Base" } ] } ] }"#;
        let error = Model::load(&[named("a", FIRST), named("b", duplicate)]).expect_err("dup");
        assert_eq!(error.file.as_deref(), Some("b"));
        let literal = r#"{ "formatVersion": "0.4", "packages": [ { "name": "b", "enums": [
            { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ] } ] }"#;
        let error = Model::load(&[named("a", FIRST), named("b", literal)]).expect_err("literal");
        assert_eq!(error.file.as_deref(), Some("b"));
        let cycle = r#"{ "formatVersion": "0.4", "packages": [ { "name": "b", "dataTypes": [
            { "name": "X", "baseType": "Y" }, { "name": "Y", "baseType": "X" } ] } ] }"#;
        let user = r#"{ "formatVersion": "0.4", "packages": [ { "name": "c", "classes": [
            { "name": "C", "attributes": [ { "name": "x", "type": "X" } ] } ] } ] }"#;
        let error = Model::load(&[named("a", FIRST), named("b", cycle), named("c", user)])
            .expect_err("cycle");
        assert_eq!(error.file.as_deref(), Some("b"));
        // A data type that only leads to a cycle declared in another file: the error names a
        // type of the cycle, in its file.
        let lead = r#"{ "formatVersion": "0.4", "packages": [ { "name": "d", "dataTypes": [
            { "name": "W", "baseType": "X" } ] } ] }"#;
        let user = user.replace(r#""type": "X""#, r#""type": "W""#);
        let error = Model::load(&[named("d", lead), named("b", cycle), named("c", &user)])
            .expect_err("cycle");
        assert_eq!(error.file.as_deref(), Some("b"));
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Compile(ModelError::DataTypeCycle { name: "X".into() })
        );
        // An invalid pattern, in the file of its data type, even unused.
        let pattern = r#"{ "formatVersion": "0.4", "packages": [ { "name": "e", "dataTypes": [
            { "name": "Code", "baseType": "String", "pattern": "[A-Z" } ] } ] }"#;
        let error = Model::load(&[named("a", FIRST), named("e", pattern)]).expect_err("pattern");
        assert_eq!(error.file.as_deref(), Some("e"));
        assert!(error.to_string().contains("Code"), "{error}");
    }

    /// Scenario "Version inconnue".
    #[test]
    fn unknown_version_is_refused() {
        let text = FIRST.replace("\"0.4\"", "\"0.3\"");
        let error = Model::load(&[named("a.model.json", &text)]).expect_err("version");
        assert_eq!(
            error,
            ModelLoadError {
                file: Some("a.model.json".into()),
                kind: ModelLoadErrorKind::Version {
                    found: "0.3".into()
                }
            }
        );
        let message = error.to_string();
        for part in ["a.model.json", "0.4", "0.3"] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }

    /// A real file of format 0.1 (`$schema`, literals as texts) is refused for its version, not
    /// for a key or a form that format 0.1 allowed.
    #[test]
    fn file_of_format_0_1_is_refused_for_its_version() {
        let text = r#"{ "$schema": "../../schemas/model.schema.json", "formatVersion": "0.1",
            "packages": [ { "name": "p", "enums": [
                { "name": "E", "baseType": "String", "literals": ["A", "B"] } ] } ] }"#;
        let error = Model::load(&[named("a.model.json", text)]).expect_err("0.1");
        assert_eq!(
            error.kind,
            ModelLoadErrorKind::Version {
                found: "0.1".into()
            }
        );
    }

    /// Scenario "Clé `$schema` refusée".
    #[test]
    fn schema_key_is_refused() {
        let with_schema =
            FIRST.replacen('{', r#"{ "$schema": "../../schemas/model.schema.json","#, 1);
        let error = Model::load(&[named("a", &with_schema)]).expect_err("$schema");
        let ModelLoadErrorKind::Syntax(JsonError { kind, .. }) = &error.kind else {
            panic!("{error}");
        };
        assert!(
            matches!(kind, JsonErrorKind::UnknownKey { key, .. } if key == "$schema"),
            "{kind:?}"
        );
    }

    /// Scenario "Littéral écrit comme un texte": the form of format 0.1 is refused, with the
    /// position of the literal.
    #[test]
    fn literal_written_as_a_text_is_refused() {
        let text = r#"{ "formatVersion": "0.4", "packages": [ { "name": "p", "enums": [
            { "name": "Qualite", "literals": ["BONNE", "DOUTEUSE"] } ] } ] }"#;
        let error = Model::load(&[named("a", text)]).expect_err("literal as a text");
        let ModelLoadErrorKind::Syntax(JsonError {
            line, column, kind, ..
        }) = &error.kind
        else {
            panic!("{error}");
        };
        assert_eq!((*line, *column > 0), (2, true));
        // serde describes the object expected by the name of its struct.
        assert_eq!(
            *kind,
            JsonErrorKind::WrongType {
                found: r#"string "BONNE""#.into(),
                expected: "struct LiteralDef".into()
            }
        );
    }
}
