//! The creators of `app.json`: a dialog, cited by the descriptions of properties (`creator` of a
//! `features` entry), that creates an object of a class at the end of a list of the document,
//! which the field that opened it then designates.

use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use crate::app::CreatorDef;
use crate::declared::Declared;
use crate::error::{ConfigError, DeclarationKind};
use crate::location::Errors;
use crate::object_list::{ObjectList, designates, split_list};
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
        split_list(&self.target)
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
        let list = ObjectList {
            kind: DeclarationKind::Creator,
            id: &def.id,
            target: &def.target,
            class: &def.class,
        };
        let checked = match list.check(model, root, errors) {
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

/// `true` if `creator` can describe the property `feature`: an attribute of type text, which
/// gets the identifier of the object created, or a single non-containment reference whose target
/// class is that of the creator or one of its super classes.
pub(crate) fn fits(creator: &CheckedCreator, model: &Model, feature: Feature) -> bool {
    designates(model, feature, creator.class)
}
