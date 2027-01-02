//! The JSON writer: writes the objects of a branch as a data file, with the identity mapping,
//! in a form the reader reads back to the same objects.
//!
//! It is the reverse of the reader's chain of `DeserializeSeed`s: small structures that borrow
//! the store implement `serde::Serialize`, and serde_json calls them as it writes, like a
//! `JsonGenerator` driven by a walk of the tree in Java. No `serde_json::Value` is built: the
//! file is never in memory as a whole.
//!
//! Form of the file:
//! - indented by two spaces, one key per line, UTF-8 without escaping of non-ASCII characters;
//! - `_type_` first when the declared class of the reference has subclasses (the reader then
//!   creates the object at once with its class);
//! - then the attributes, then the containment references, in the order of the class (inherited
//!   ones first);
//! - an attribute without value, an empty single reference and an empty list are left out.

use std::cell::Cell;
use std::io::{self, Write};

use ortelia_model::fragment::Shape;
use ortelia_model::metamodel::{AttrType, ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;
use serde::ser::{Error as _, Serialize, SerializeMap, SerializeSeq, Serializer};
use serde_json::ser::PrettyFormatter;

use super::TYPE_KEY;

/// Writes `objects`, the content of a branch of shape `shape`, to `writer`: an array for a
/// list, the object for a single reference or the root. `writer` should be buffered: the
/// serializer writes many small pieces.
///
/// Fails, with [`io::ErrorKind::InvalidData`], rather than write what the reader would refuse:
/// a single reference without child, a number that is not finite, a literal out of its
/// enumeration. The file is then left as it was (see [`crate::fs::write_atomically`]).
pub fn write_json(
    writer: impl Write,
    store: &Store,
    shape: Shape,
    objects: &[ObjectId],
) -> io::Result<usize> {
    let mut serializer =
        serde_json::Serializer::with_formatter(writer, PrettyFormatter::with_indent(b"  "));
    // A counter shared by the structures of the walk: `serialize` takes `&self`, so it is a
    // `Cell`, a value changed through a shared reference (like a `mutable` member in C++).
    let count = Cell::new(0);
    let content = Content {
        store,
        declared: shape.class,
        many: shape.many,
        objects,
        count: &count,
    };
    content.serialize(&mut serializer)?;
    // A text file ends with a newline: the editors and git expect it.
    serializer.into_inner().write_all(b"\n")?;
    Ok(count.get())
}

/// The content of a reference: an array of objects for a list, the object for a single
/// reference.
struct Content<'a> {
    store: &'a Store,
    /// The declared type of the reference: `_type_` is written if it has subclasses.
    declared: ClassId,
    many: bool,
    objects: &'a [ObjectId],
    count: &'a Cell<usize>,
}

impl Serialize for Content<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let object = |obj| ObjectRef {
            store: self.store,
            declared: self.declared,
            obj,
            count: self.count,
        };
        if self.many {
            let mut seq = serializer.serialize_seq(Some(self.objects.len()))?;
            for &obj in self.objects {
                seq.serialize_element(&object(obj))?;
            }
            seq.end()
        } else {
            match self.objects.first() {
                Some(&obj) => object(obj).serialize(serializer),
                None => Err(S::Error::custom("a single reference without object")),
            }
        }
    }
}

/// An object, with its keys in the order of its class.
struct ObjectRef<'a> {
    store: &'a Store,
    declared: ClassId,
    obj: ObjectId,
    count: &'a Cell<usize>,
}

impl Serialize for ObjectRef<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.count.set(self.count.get() + 1);
        let model = self.store.model();
        let class = model.class(self.store.class_of(self.obj));
        // The number of keys is not counted beforehand: the absent values are skipped.
        let mut map = serializer.serialize_map(None)?;
        if model.class(self.declared).has_subclasses() {
            // The name of the class among the classes of the model, qualified for a homonym.
            map.serialize_entry(TYPE_KEY, &model.class_name(class.id()))?;
        }
        for attribute in class.attributes() {
            let value = self.store.get(self.obj, attribute.id());
            if value != Value::Unset {
                let value = ValueRef {
                    model,
                    attr_type: attribute.attr_type(),
                    value,
                };
                map.serialize_entry(attribute.name(), &value)?;
            }
        }
        for reference in class.references() {
            if !reference.is_containment() {
                // A link by the written name of its target, as the reader takes it back.
                let identifiers = self.store.link_names(self.obj, reference.id());
                match (reference.is_many(), identifiers.as_slice()) {
                    (_, []) => {}
                    (false, [identifier, ..]) => {
                        map.serialize_entry(reference.name(), identifier)?
                    }
                    (true, _) => map.serialize_entry(reference.name(), &identifiers)?,
                }
                continue;
            }
            let children = self.store.children(self.obj, reference.id());
            if !children.is_empty() {
                let content = Content {
                    store: self.store,
                    declared: reference.target(),
                    many: reference.is_many(),
                    objects: children,
                    count: self.count,
                };
                map.serialize_entry(reference.name(), &content)?;
            }
        }
        map.end()
    }
}

/// A value, in the form the reader accepts: an array for the values of an attribute that has
/// several.
pub(crate) struct ValueRef<'a> {
    pub(crate) model: &'a Model,
    pub(crate) attr_type: AttrType,
    pub(crate) value: Value<'a>,
}

impl Serialize for ValueRef<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.value {
            Value::Unset => serializer.serialize_unit(),
            Value::Int(i) => serializer.serialize_i64(i),
            // serde_json writes the shortest text that gives back the same `f64` (algorithm
            // ryu). It would write `null` for a value that is not finite, which JSON cannot hold.
            Value::Float(x) if x.is_finite() => serializer.serialize_f64(x),
            Value::Float(_) => Err(S::Error::custom("a number that is not finite")),
            Value::Bool(b) => serializer.serialize_bool(b),
            Value::Str(text) => serializer.serialize_str(text),
            Value::Enum(index) => match self.attr_type {
                AttrType::Enum(id) => {
                    match self.model.enum_type(id).text(index) {
                        Some(text) => serializer.serialize_str(text),
                        // Cannot happen for a value set through the store, which checks it.
                        None => Err(S::Error::custom("a literal out of its enumeration")),
                    }
                }
                _ => Err(S::Error::custom(
                    "a literal of an attribute that is not an enumeration",
                )),
            },
            // `YYYY-MM-DD`, by the `Display` of jiff.
            Value::Date(date) => serializer.collect_str(&date),
            // RFC 3339 in UTC (`Z`), with a fraction of second only if there is one.
            Value::DateTime(instant) => serializer.collect_str(&instant),
            Value::List(values) => {
                serializer.collect_seq(values.iter().map(|value| ValueRef { value, ..*self }))
            }
        }
    }
}
