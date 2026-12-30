//! The lists whose objects are not deleted one by one: those that a presentation declares with
//! `removable: false`. The one place of this rule, for the action `Delete` and for the forms.

use std::collections::HashSet;

use ortelia_config::{CheckedApp, SetId};
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};

/// These lists, in a set of presentations: the class of the object that holds the list, and its
/// reference. Most applications have none.
#[derive(Debug, Default)]
pub(crate) struct KeptLists(HashSet<(ClassId, RefId)>);

impl KeptLists {
    pub(crate) fn new(app: &CheckedApp, model: &Model, set: SetId) -> KeptLists {
        let lists = (model.classes().iter())
            .flat_map(|class| class.references().iter().map(|r| (class.id(), r.id())))
            .filter(|&(class, reference)| !app.is_removable(model, set, class, reference));
        KeptLists(lists.collect())
    }

    /// `true` if the objects that `reference` of `holder` contains are not deleted one by one.
    pub(crate) fn has(&self, store: &Store, holder: ObjectId, reference: RefId) -> bool {
        !self.0.is_empty() && self.0.contains(&(store.class_of(holder), reference))
    }

    /// `true` if `obj` is in such a list.
    pub(crate) fn holds(&self, store: &Store, obj: ObjectId) -> bool {
        // Asked for each object selected, at each frame: nothing is read without such a list.
        !self.0.is_empty()
            && (store.container(obj))
                .is_some_and(|(holder, reference)| self.has(store, holder, reference))
    }
}
