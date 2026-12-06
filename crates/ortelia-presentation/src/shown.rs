//! The text of a value shown (specification `object-references`): an attribute formatted as in
//! a cell, or the targets of a non-containment reference, by their identifiers. One function
//! for the cells of a table (their sort and filter included), the labels and templates of the
//! objects, and the fields of a form.

use ortelia_model::metamodel::{AttrId, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use crate::format::{ValueFormat, one_line};

/// The separator of the identifiers of a list of references: common to both languages, like the
/// separators of the lists of technical names (identifiers are names, not sentences).
pub(crate) const LINK_SEPARATOR: &str = ", ";

/// A value shown, ready to be rendered.
#[derive(Debug, Clone)]
pub(crate) enum ShownFormat {
    /// An attribute, with the format of its texts.
    Attribute { attr: AttrId, format: ValueFormat },
    /// A non-containment reference.
    Link(RefId),
}

impl ShownFormat {
    /// The text of the value of `obj`, on one line; `None` if it has no value (an attribute
    /// unset, a reference empty).
    pub(crate) fn text(&self, store: &Store, obj: ObjectId) -> Option<String> {
        match self {
            ShownFormat::Attribute { attr, format } => match store.get(obj, *attr) {
                Value::Unset => None,
                value => Some(format.text(value, false)),
            },
            ShownFormat::Link(reference) => link_text(store, obj, *reference),
        }
    }
}

/// The text of a non-containment reference of `obj`: the current identifier of each target, or
/// the identifier kept by an unresolved reference, joined by `, `, on one line; `None` if it is empty.
pub(crate) fn link_text(store: &Store, obj: ObjectId, reference: RefId) -> Option<String> {
    let identifiers = store.link_identifiers(obj, reference);
    (!identifiers.is_empty()).then(|| one_line(&identifiers.join(LINK_SEPARATOR)))
}
