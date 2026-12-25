//! The creators of `app.json` (design D285): a dialog, cited by the descriptions of properties
//! (`creator` of a `features` entry), that creates an object of a class at the end of a list of
//! the document, which the field that opened it then designates.

use ortelia_model::metamodel::{AttrType, ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use crate::app::{ConfigError, CreatorDef};
use crate::check::{PathError, find_class, follow};
use crate::declared::Declared;
use crate::location::Errors;
use crate::sets::{SetId, SetNames};

/// A creator: an index in [`CheckedApp::creators`](crate::CheckedApp::creators), wrapped like a
/// [`SetId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CreatorId(pub(crate) usize);

impl CreatorId {
    pub fn index(self) -> usize {
        self.0
    }
}

/// A creator, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedCreator {
    pub id: String,
    /// The key of the title of its dialog, which names its button too.
    pub label: String,
    /// The set of presentations of the form of its dialog.
    pub set: SetId,
    /// The list that receives the objects created: single containment references from the root,
    /// then a containment list. Never empty.
    pub target: Vec<RefId>,
    /// The class of the objects created: concrete, with an identifier.
    pub class: ClassId,
}

impl CheckedCreator {
    /// The references from the root to the object that holds the list, and the list.
    pub fn list(&self) -> (&[RefId], RefId) {
        let (&list, holder) = self.target.split_last().expect("never empty");
        (holder, list)
    }
}

/// Checks the creators: each identifier once, a declared set, a list of the document, and a
/// concrete class of its objects that has an identifier. Every error is reported; a creator with
/// an error is left out. `root`: the class of the root, if correct.
pub(crate) fn check_creators(
    defs: &[CreatorDef],
    model: &Model,
    root: Option<ClassId>,
    sets: &SetNames,
    errors: &mut Errors<'_>,
) -> Declared<CheckedCreator> {
    let mut creators = Declared::new();
    for (index, def) in defs.iter().enumerate() {
        let id = || def.id.clone();
        let earlier = defs[..index].iter().filter(|d| d.id == def.id).count();
        let errors = &mut errors.at(&format!("creators[{index}]"));
        // Reported once, at the second declaration; the first one stands.
        if earlier == 1 {
            errors.push("id", ConfigError::DuplicateCreator { creator: id() });
        }
        if earlier > 0 {
            continue;
        }
        let error_count = errors.len();
        let set = sets.resolve(
            def.presentations.as_deref(),
            "presentations",
            errors,
            || ConfigError::UnknownCreatorSet {
                creator: id(),
                set: def.presentations.clone().unwrap_or_default(),
            },
        );
        let target = check_target(def, model, root, errors);
        let class = check_class(def, model, target.as_deref(), errors);
        let checked = match (target, class) {
            (Some(target), Some(class)) if errors.len() == error_count => Some(CheckedCreator {
                id: id(),
                label: def.label.clone(),
                set,
                target,
                class,
            }),
            _ => None,
        };
        creators.add(id(), checked);
    }
    creators
}

/// Checks the list of a creator, as the data of a table: `None` after an error, or without root
/// to check it against (reported elsewhere, see [`ConfigError::NoRoot`]).
fn check_target(
    def: &CreatorDef,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> Option<Vec<RefId>> {
    let not_a_list = || ConfigError::InvalidCreatorTarget {
        creator: def.id.clone(),
        target: def.target.clone(),
    };
    // The holder of the list is not created by the dialog: an abstract type can be traversed.
    let error = match follow(model, root?, &def.target, true) {
        Ok(refs) => {
            let last = *refs.last().expect("at least one segment");
            if model.reference(last).is_many() {
                return Some(refs);
            }
            not_a_list()
        }
        Err(PathError::Invalid | PathError::ListTraversed { .. }) => not_a_list(),
        Err(PathError::UnknownSegment { segment, class }) => ConfigError::UnknownCreatorSegment {
            creator: def.id.clone(),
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

/// Checks the class of a creator: concrete, with an identifier, and accepted by the list
/// `target`, if it is correct.
fn check_class(
    def: &CreatorDef,
    model: &Model,
    target: Option<&[RefId]>,
    errors: &mut Errors<'_>,
) -> Option<ClassId> {
    let creator = || def.id.clone();
    let class_name = || def.class.clone();
    let unknown = || ConfigError::UnknownCreatorClass {
        creator: creator(),
        class: class_name(),
    };
    let class = find_class(model, &def.class, "class", errors, unknown)?;
    let accepted = target.and_then(<[RefId]>::last).is_none_or(|&list| {
        let list = model.reference(list);
        model.is_subclass_of(class, list.target())
    });
    let error = if !accepted {
        ConfigError::CreatorClassNotInList {
            creator: creator(),
            class: class_name(),
            target: def.target.clone(),
        }
    } else if model.class(class).is_abstract() {
        ConfigError::AbstractCreatorClass {
            creator: creator(),
            class: class_name(),
        }
    } else if model.class(class).identifier().is_none() {
        ConfigError::CreatorClassWithoutIdentifier {
            creator: creator(),
            class: class_name(),
        }
    } else {
        return Some(class);
    };
    errors.push("class", error);
    None
}

/// `true` if `creator` can describe the property `feature`: an attribute of type text, which
/// gets the identifier of the object created, or a single non-containment reference whose target
/// class is that of the creator or one of its super classes.
pub(crate) fn fits(creator: &CheckedCreator, model: &Model, feature: Feature) -> bool {
    match feature {
        Feature::Attribute(attr) => model.attribute(attr).attr_type() == AttrType::String,
        Feature::Reference(reference) => {
            let reference = model.reference(reference);
            !reference.is_containment()
                && !reference.is_many()
                && model.is_subclass_of(creator.class, reference.target())
        }
    }
}
