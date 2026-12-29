//! What a presentation shows of an object: the value of an attribute, or the targets of a
//! non-containment reference, designated by the same paths (a label, a template, a column, a
//! field). The conditions resolve theirs in ortelia-model (`condition::Target`).

use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};
use ortelia_model::validation::Feature;

/// A value shown by a presentation, resolved against a class: a sum type, like a `std::variant`
/// in C++, which a `match` must handle entirely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shown {
    /// An attribute of the class, inherited ones included.
    Attribute(AttrId),
    /// A non-containment reference of the class, single or multiple: shown by the identifiers
    /// of its targets.
    Link(RefId),
}

impl Shown {
    /// All that `class` can show: its attributes, inherited ones first, then its non-containment
    /// references.
    pub fn all_of(model: &Model, class: ClassId) -> impl Iterator<Item = Shown> {
        let class = model.class(class);
        let links = class.references().iter();
        let links = links.filter(|reference| !reference.is_containment());
        (class
            .attributes()
            .iter()
            .map(|attr| Shown::Attribute(attr.id())))
        .chain(links.map(|reference| Shown::Link(reference.id())))
    }

    /// The attribute, if it is one.
    pub fn attribute(self) -> Option<AttrId> {
        match self {
            Shown::Attribute(attr) => Some(attr),
            Shown::Link(_) => None,
        }
    }

    /// The property, among all those of a class.
    pub fn feature(self) -> Feature {
        match self {
            Shown::Attribute(attr) => Feature::Attribute(attr),
            Shown::Link(reference) => Feature::Reference(reference),
        }
    }

    /// The name of the attribute or of the reference.
    pub fn name(self, model: &Model) -> &str {
        self.feature().name(model)
    }
}

/// The attribute `path` of `class`, else its non-containment reference `path`; `None` if the
/// class has neither (a containment reference is not shown).
pub(crate) fn resolve_shown(model: &Model, class: ClassId, path: &str) -> Option<Shown> {
    let class = model.class(class);
    if let Some(attr) = class.attribute(path) {
        return Some(Shown::Attribute(attr));
    }
    class
        .reference(path)
        .filter(|&reference| !model.reference(reference).is_containment())
        .map(Shown::Link)
}
