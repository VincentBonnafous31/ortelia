//! The menu entries of the configuration edited, an application of the model `ortelia:app`, whose
//! action goes away (specifications `action-editor` and `view-configuration`, designs D397 and
//! D422): the entry goes away with it, then the menus left empty and the separators left alone.
//!
//! In another application, even one that has a class `Item` of its own, nothing is concerned.

use std::collections::HashSet;

use ortelia_model::document::Edit;
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{BuiltinModel, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store, StoreError};

use crate::tree;

/// The entries of the actions that an Apply removes.
#[derive(Debug, Default)]
pub(crate) struct LostEntries {
    actions: HashSet<ObjectId>,
    /// The lists of entries that cite one of them, at any depth: their holder, a widget or the
    /// window, and the reference.
    lists: Vec<(ObjectId, RefId)>,
}

impl LostEntries {
    /// The entries that designate nothing any more once `drafts` replace the contents of `shown`:
    /// those of the actions that they no longer hold, unless a new action takes the identifier,
    /// which the entries then designate. An action renamed so has its own entries: with those of
    /// the action that goes away, a list could cite it twice.
    pub(crate) fn of(store: &Store, shown: ObjectId, drafts: &[(RefId, Draft)]) -> LostEntries {
        let model = store.model();
        let class = |name: &str| model.builtin_class(BuiltinModel::App, name);
        let (Some(action), Some(item), Some(menu)) =
            (class("Action"), class("Item"), class("Menu"))
        else {
            return LostEntries::default();
        };
        let mut lost: Vec<ObjectId> = Vec::new();
        for (list, draft) in drafts {
            if !model.is_subclass_of(model.reference(*list).target(), action) {
                continue;
            }
            let kept: HashSet<&str> = (draft.heads().iter())
                .filter(|&&obj| draft.original_of(obj).is_none())
                .filter_map(|&obj| draft.store().identifier_of(obj))
                .collect();
            lost.extend(store.children(shown, *list).iter().copied().filter(|&obj| {
                draft.copy_of(obj).is_none()
                    && store.identifier_of(obj).is_none_or(|id| !kept.contains(id))
            }));
        }
        if lost.is_empty() {
            return LostEntries::default();
        }
        let mut lists = Vec::new();
        for &(entry, _) in &store.referrers(&lost).found {
            if store.class_of(entry) != item {
                continue;
            }
            let place = (tree::ancestors(store, entry))
                .filter_map(|obj| store.container(obj))
                .find(|&(holder, _)| store.class_of(holder) != menu);
            if let Some(place) = place
                && !lists.contains(&place)
            {
                lists.push(place);
            }
        }
        LostEntries {
            actions: lost.into_iter().collect(),
            lists,
        }
    }

    /// Removes them.
    pub(crate) fn remove(&self, edit: &mut Edit<'_>) -> Result<(), StoreError> {
        for &(holder, list) in &self.lists {
            remove_entries(edit, holder, list, &|_, action| {
                self.actions.contains(&action)
            })?;
        }
        Ok(())
    }
}

/// Takes away from the entries `list` of `holder` those of the actions that `is_lost` accepts, then
/// the menus left empty, then the separators left alone. `true` if nothing is left.
pub(crate) fn remove_entries(
    edit: &mut Edit<'_>,
    holder: ObjectId,
    list: RefId,
    is_lost: &dyn Fn(&Store, ObjectId) -> bool,
) -> Result<bool, StoreError> {
    let mut separators_only = true;
    let mut removed = false;
    for entry in edit.store().children(holder, list).to_vec() {
        let store = edit.store();
        let class = store.model().class(store.class_of(entry));
        let reference = |name| {
            class
                .reference(name)
                .expect("a reference of an entry of ortelia:app")
        };
        let goes = match class.name() {
            "Item" => match store.link(entry, reference("action")) {
                Some(LinkRef::Object(action)) => is_lost(store, action),
                _ => false,
            },
            "Menu" => {
                let entries = reference("entries");
                remove_entries(edit, entry, entries, is_lost)?
            }
            "MenuSeparator" => continue,
            _ => false,
        };
        if goes {
            edit.delete(entry)?;
            removed = true;
        } else {
            separators_only = false;
        }
    }
    if removed && separators_only {
        let left = edit.store().children(holder, list).to_vec();
        edit.delete_many(&left)?;
    }
    Ok(removed && separators_only)
}
