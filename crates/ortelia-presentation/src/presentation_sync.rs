//! The default presentations kept in line with the classes of the model edited, in the window of
//! design (specification `presentation-sync`): one per class, maybe without any section.
//!
//! A presentation is created with the first name of its class, or with the import of a model, and
//! deleted with it. It follows a renaming by itself, since it designates its class. For what
//! exists already, the action `SyncPresentations` opens a dialog (see `sync`). A named set is not
//! concerned: it holds only the classes that it overrides.

use std::collections::HashSet;

use ortelia_model::analysis::EditedModel;
use ortelia_model::document::Edit;
use ortelia_model::elements::Element;
use ortelia_model::metamodel::{BuiltinModel, ClassId, RefId};
use ortelia_model::store::{ObjectId, Position, Store, StoreError};
use ortelia_service::app::AppContext;

use crate::prefill::default_set;
use crate::renames::Renaming;
use crate::shown::link_text;
use crate::sync::{
    self, ChosenGaps, Gap, Gaps, designates_or_awaits, is_ambiguous, missing, target,
};

/// The object `presentations` of the configuration edited, and the features of a presentation.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PresentationTree {
    presentations: ObjectId,
    items: RefId,
    presentation: ClassId,
    class: RefId,
}

impl PresentationTree {
    /// `None` without configuration, or if it has no object `presentations`.
    fn of(store: &Store) -> Option<PresentationTree> {
        let (presentations, items) = default_set(store)?;
        let model = store.model();
        let presentation = model.builtin_class(BuiltinModel::App, "Presentation")?;
        Some(PresentationTree {
            presentations,
            items,
            presentation,
            class: model.class(presentation).reference("class")?,
        })
    }

    /// The default presentations of the configuration, if one can be created: `None` without
    /// configuration, or in a source in read-only mode.
    pub(crate) fn creatable(context: &AppContext) -> Option<PresentationTree> {
        PresentationTree::of(context.document().store())
            .filter(|tree| context.can_create_in(tree.presentations, tree.items))
    }

    fn items(self, store: &Store) -> &[ObjectId] {
        store.children(self.presentations, self.items)
    }

    /// `true` if `obj` is a class of a model.
    fn is_class(self, store: &Store, obj: ObjectId) -> bool {
        let model = store.model();
        model.is_subclass_of(store.class_of(obj), model.reference(self.class).target())
    }

    /// `true` if a presentation designates the class `obj`, of full name `full_name`, or waits for
    /// it.
    fn has(self, store: &Store, obj: ObjectId, full_name: &str) -> bool {
        (self.items(store).iter())
            .any(|&item| designates_or_awaits(store, item, self.class, obj, full_name))
    }

    /// Creates the presentation of `class`, without section.
    fn create(self, edit: &mut Edit<'_>, class: ObjectId) -> Result<(), StoreError> {
        let created = edit.create_child(
            self.presentations,
            self.items,
            Position::End,
            self.presentation,
        )?;
        edit.set_link(created, self.class, Some(class))
    }

    /// Creates the presentation of each class that `top` contains, unless one waits for it.
    pub(crate) fn create_under(self, edit: &mut Edit<'_>, top: ObjectId) -> Result<(), StoreError> {
        let store = edit.store();
        let classes: Vec<ObjectId> = (store.descendants(top).into_iter())
            .filter(|&obj| self.is_class(store, obj))
            .filter(|&obj| !self.has(store, obj, &store.full_name(obj).unwrap_or_default()))
            .collect();
        (classes.into_iter()).try_for_each(|class| self.create(edit, class))
    }
}

// --- With the edition of the model ---

/// The presentation to create, for the first name of a class.
#[derive(Debug)]
pub(crate) struct NewPresentation {
    tree: PresentationTree,
    class: ObjectId,
}

impl NewPresentation {
    /// Creates it, in the transaction of the name.
    pub(crate) fn create(&self, edit: &mut Edit<'_>) -> Result<(), StoreError> {
        self.tree.create(edit, self.class)
    }
}

/// The presentation to create with `renaming`, read in the document before it is applied: that of
/// a class that gets its first name.
pub(crate) fn follow(context: &AppContext, renaming: &Renaming) -> Option<NewPresentation> {
    let store = context.document().store();
    let tree = PresentationTree::creatable(context)?;
    let class = renaming.object;
    let is_first = store.identifier_of(class).is_none_or(str::is_empty);
    let creates = is_first
        && !renaming.name.is_empty()
        && tree.is_class(store, class)
        && !tree.has(store, class, &renaming.full_name(store));
    creates.then_some(NewPresentation { tree, class })
}

/// Those of `referrers`, objects and their references to objects about to be deleted, that are
/// the default presentations of these objects: deleted with them.
pub(crate) fn deleted_with(context: &AppContext, referrers: &[(ObjectId, RefId)]) -> Vec<ObjectId> {
    let store = context.document().store();
    let Some(tree) = PresentationTree::of(store) else {
        return Vec::new();
    };
    if context.is_read_only(tree.presentations) {
        return Vec::new();
    }
    let place = Some((tree.presentations, tree.items));
    (referrers.iter())
        .filter(|&&(obj, reference)| reference == tree.class && store.container(obj) == place)
        .map(|&(obj, _)| obj)
        .collect()
}

// --- The synchronization ---

/// The gaps between the default presentations of the document of `context` and the classes of its
/// models, `model`.
pub(crate) fn gaps(context: &AppContext, model: &EditedModel) -> Gaps {
    let store = context.document().store();
    let Some(tree) = PresentationTree::of(store) else {
        return Gaps::default();
    };
    let names = store.designations();
    let mut presented: HashSet<ObjectId> = HashSet::new();
    let mut stray = Vec::new();
    let mut ambiguous = Vec::new();
    for &item in tree.items(store) {
        let kept = target(store, item, tree.class).is_some_and(|class| presented.insert(class));
        if kept {
            continue;
        }
        let gap = Gap {
            object: item,
            line: link_text(store, item, tree.class).unwrap_or_default(),
        };
        // Apart: its class exists, and its sections may be wanted.
        match is_ambiguous(store, names, item, tree.class) {
            true => ambiguous.push(gap),
            false => stray.push(gap),
        }
    }
    let target_class = store.model().reference(tree.class).target();
    let lacking = (model.model.classes().iter())
        .filter_map(|class| model.elements.get(Element::Class(class.id())))
        .filter(|object| !presented.contains(object));
    let missing = missing(context, target_class, lacking);
    Gaps::new(missing, stray, ambiguous)
}

/// Creates the presentations missing and deletes those in excess, of the groups checked, in one
/// transaction.
pub(crate) fn synchronize(context: &mut AppContext, gaps: &ChosenGaps) {
    let Some(tree) = PresentationTree::creatable(context) else {
        return;
    };
    sync::close(context, gaps, |edit, class| tree.create(edit, class));
}

#[cfg(test)]
mod tests;
