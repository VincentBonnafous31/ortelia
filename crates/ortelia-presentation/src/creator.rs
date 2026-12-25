//! The creation dialog (specification `object-creator`, design D287 to D290): opened by the
//! button of a field whose property cites a creator, it shows the fields of a new object;
//! « Créer » adds this object to the list of the creator, in a transaction of its own, then
//! chooses it in the field, as the user would.

use std::iter;

use ortelia_config::{CheckedApp, CreatorId};
use ortelia_model::metamodel::{Model, RefId};
use ortelia_model::store::ObjectId;
use ortelia_service::app::AppContext;

use crate::chooser::Opener;
use crate::form::{
    CreationField, CreatorEntry, FormIntent, FormProblemSet, FormRef, FormView, next_number,
};
use crate::labels::LabelLookup;
use crate::{Intent, UiTexts, object_at_path};

/// An interaction with the creation dialog; those with its fields are intents of a form
/// ([`Intent::Form`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreatorIntent {
    /// « Créer ».
    Create,
    /// « Annuler », or Escape.
    Cancel,
}

/// The creation dialog open.
#[derive(Debug)]
pub(crate) struct CreatorState {
    pub(crate) creator: CreatorId,
    pub(crate) opener: Opener,
    pub(crate) form: FormView,
    /// The number of this opening, never given before.
    opening: u64,
    /// `true` once something was typed in the dialog: its problems are then shown.
    touched: bool,
}

impl CreatorState {
    pub(crate) fn new(creator: CreatorId, opener: Opener, form: FormView) -> CreatorState {
        CreatorState {
            creator,
            opener,
            form,
            opening: next_number(),
            touched: false,
        }
    }

    /// Notes that `intent` is about to be applied to the form.
    pub(crate) fn touch(&mut self, intent: &FormIntent) {
        self.touched |= intent.is_typing();
    }
}

/// The titles of the creators in the language of `lookup`, without their lists yet (see
/// [`refresh_entries`]). The labels of their dialogs are looked up too: a missing one is reported
/// when the application opens or changes language, and not at the first dialog.
pub(crate) fn entries(
    app: &CheckedApp,
    model: &Model,
    lookup: &mut LabelLookup<'_>,
) -> Vec<CreatorEntry> {
    (app.creators.iter())
        .map(|creator| {
            FormView::of_creator(app, creator, model, lookup);
            CreatorEntry {
                title: lookup.key(&creator.label),
                holders: Vec::new(),
            }
        })
        .collect()
}

/// Finds the contents that hold the list of each creator.
pub(crate) fn refresh_entries(entries: &mut [CreatorEntry], context: &AppContext) {
    for (entry, creator) in entries.iter_mut().zip(&context.app().creators) {
        entry.holders = list_holders(context, creator.list());
    }
}

/// The contents that hold the list `list`, the references from the root to its holder, then the
/// list: from this list up to the root, each one an object and one of its containment references.
/// None if no object can be added to it: it does not exist, is full, or is in a source in
/// read-only mode.
pub(crate) fn list_holders(
    context: &AppContext,
    (holder, list): (&[RefId], RefId),
) -> Vec<(ObjectId, RefId)> {
    let store = context.document().store();
    let parent = object_at_path(store, holder)
        .filter(|&obj| context.can_create_in(obj, list) && !store.is_full(obj, list));
    let held = parent.map(|parent| (parent, list));
    iter::successors(held, |&(obj, _)| store.container(obj)).collect()
}

/// The creation dialog, as the interface reads it.
#[derive(Clone, Copy)]
pub struct CreatorRef<'a> {
    pub(crate) state: &'a CreatorState,
    pub(crate) form: FormRef<'a>,
    pub(crate) title: &'a str,
    pub(crate) texts: &'a UiTexts,
}

impl<'a> CreatorRef<'a> {
    /// The label of the creator.
    pub fn title(&self) -> &'a str {
        self.title
    }

    /// The number of this opening: the first field takes the focus when it changes.
    pub fn opening(&self) -> u64 {
        self.state.opening
    }

    /// The fields of the new object, from top to bottom.
    pub fn fields(&self) -> Vec<CreationField<'a>> {
        self.form.creation_fields()
    }

    /// The problems of the new object, validated once; none before the first typing: a dialog
    /// just opened reports nothing.
    pub fn problems(&self) -> FormProblemSet<'a> {
        if self.state.touched {
            self.form.problem_set()
        } else {
            self.form.no_problem_set()
        }
    }

    /// `true` if « Créer » is active: the new object has no error.
    pub fn can_create(&self) -> bool {
        self.state.form.can_create()
    }

    /// The texts of the buttons « Créer » and « Annuler ».
    pub fn create_text(&self) -> &'a str {
        &self.texts.creator_create
    }

    pub fn cancel_text(&self) -> &'a str {
        &self.texts.chooser_cancel
    }

    /// The intent of `intent` of the dialog.
    pub fn intent(&self, intent: CreatorIntent) -> Intent {
        Intent::Creator(intent)
    }
}
