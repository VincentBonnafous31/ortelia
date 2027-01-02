//! The list of the document that receives the objects a dialog creates, and their class: shared
//! by the creators and the image choosers, which both add an object at the end of a containment
//! list for the field that opened them.

use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use crate::check::{Crossing, PathError, find_class, follow};
use crate::error::{ConfigError, DeclarationKind};
use crate::location::Errors;

/// The references from the root to the object that holds the list `target`, and the list.
pub(crate) fn split_list(target: &[RefId]) -> (&[RefId], RefId) {
    let (&list, holder) = target.split_last().expect("never empty");
    (holder, list)
}

/// `true` if the property `feature` can designate an object of `class`, or hold a text that
/// stands for it: an attribute of type text, or a single non-containment reference to the class
/// or to one of its super classes.
pub(crate) fn designates(model: &Model, feature: Feature, class: ClassId) -> bool {
    match feature {
        Feature::Attribute(attr) => is_single_text(model, attr),
        Feature::Reference(reference) => {
            let reference = model.reference(reference);
            !reference.is_containment()
                && !reference.is_many()
                && model.is_subclass_of(class, reference.target())
        }
    }
}

/// `true` if `attr` can hold the path of a file: a single text, but not an identifier, which
/// refuses the point of a file name.
pub(crate) fn holds_path(model: &Model, attr: AttrId) -> bool {
    is_single_text(model, attr) && !model.attribute(attr).is_identifier()
}

/// `true` if `attr` has a single value, of type text.
pub(crate) fn is_single_text(model: &Model, attr: AttrId) -> bool {
    model.attribute(attr).single_type() == Some(AttrType::String)
}

/// `true` if `attr` is a single boolean, which a check box shows: it has no text.
pub(crate) fn is_check_box(model: &Model, attr: AttrId) -> bool {
    model.attribute(attr).single_type() == Some(AttrType::Boolean)
}

/// The error of `attr` read as a single value, if it has several; else `other`.
pub(crate) fn not_single(model: &Model, attr: Option<AttrId>, other: ConfigError) -> ConfigError {
    match attr {
        Some(attr) if model.attribute(attr).is_many() => ConfigError::SeveralValues {
            class: model.class(attr.owner()).name().to_owned(),
            path: model.attribute(attr).name().to_owned(),
        },
        _ => other,
    }
}

/// A declaration that adds objects to a list, as `app.json` gives it.
#[derive(Clone, Copy)]
pub(crate) struct ObjectList<'a> {
    /// The kind of the declaration and its identifier, cited by the errors.
    pub(crate) kind: DeclarationKind,
    pub(crate) id: &'a str,
    /// The list, `/r1/…/rn` from the root (key `target`).
    pub(crate) target: &'a str,
    /// The class of the objects added (key `class`).
    pub(crate) class: &'a str,
}

impl ObjectList<'_> {
    /// The list and the class, checked; `None` for one with an error. Both are checked, so that
    /// every error is reported. `root`: the class of the root, if correct.
    pub(crate) fn check(
        &self,
        model: &Model,
        root: Option<ClassId>,
        errors: &mut Errors<'_>,
    ) -> (Option<Vec<RefId>>, Option<ClassId>) {
        let target = self.check_target(model, root, errors);
        let class = self.check_class(model, target.as_deref(), errors);
        (target, class)
    }

    /// Checks the list, as the data of a table: `None` after an error, or without root to check
    /// it against (reported elsewhere, see [`ConfigError::NoRoot`]).
    fn check_target(
        &self,
        model: &Model,
        root: Option<ClassId>,
        errors: &mut Errors<'_>,
    ) -> Option<Vec<RefId>> {
        let (kind, name) = (self.kind, || self.id.to_owned());
        let not_a_list = || ConfigError::InvalidListTarget {
            kind,
            name: name(),
            target: self.target.to_owned(),
        };
        // The holder of the list is not created by the dialog: an abstract type can be traversed.
        let error = match follow(model, root?, self.target, Crossing::Single) {
            Ok(refs) => {
                let last = *refs.last().expect("at least one segment");
                if model.reference(last).is_many() {
                    return Some(refs);
                }
                not_a_list()
            }
            Err(PathError::Invalid | PathError::ListTraversed { .. }) => not_a_list(),
            Err(PathError::UnknownSegment { segment, class }) => ConfigError::UnknownListSegment {
                kind,
                name: name(),
                segment,
                class,
            },
            Err(PathError::AbstractTraversed { .. }) => unreachable!("abstract types are allowed"),
            Err(PathError::NotContainment { segment, class }) => ConfigError::NotContainment {
                class,
                reference: segment,
            },
        };
        errors.push("target", error);
        None
    }

    /// Checks the class: concrete, with an identifier, and accepted by the list `target`, if it
    /// is correct.
    fn check_class(
        &self,
        model: &Model,
        target: Option<&[RefId]>,
        errors: &mut Errors<'_>,
    ) -> Option<ClassId> {
        let (kind, name) = (self.kind, || self.id.to_owned());
        let class_name = || self.class.to_owned();
        let unknown = || ConfigError::UnknownListClass {
            kind,
            name: name(),
            class: class_name(),
        };
        let class = find_class(model, self.class, "class", errors, unknown)?;
        let accepted = target.and_then(<[RefId]>::last).is_none_or(|&list| {
            let list = model.reference(list);
            model.is_subclass_of(class, list.target())
        });
        let error = if !accepted {
            ConfigError::ClassNotInList {
                kind,
                name: name(),
                class: class_name(),
                target: self.target.to_owned(),
            }
        } else if model.class(class).is_abstract() {
            ConfigError::AbstractListClass {
                kind,
                name: name(),
                class: class_name(),
            }
        } else if model.class(class).identifier().is_none() {
            ConfigError::ListClassWithoutIdentifier {
                kind,
                name: name(),
                class: class_name(),
            }
        } else {
            return Some(class);
        };
        errors.push("class", error);
        None
    }
}
