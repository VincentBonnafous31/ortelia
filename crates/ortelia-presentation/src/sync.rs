//! What the configuration keeps in line with the model edited, in the window of design: the
//! labels (`label_sync`) and the default presentations (`presentation_sync`).
//!
//! While the model is edited, both follow in the transaction of the gesture ([`Followed`]). For
//! what exists already, an action opens a dialog that shows the gaps between the model and one of
//! them ([`Gaps`]), and closes them in one transaction. This module holds the dialog; what a gap
//! is, and how it is closed, belong to each of them.

use ortelia_model::document::Edit;
use ortelia_model::metamodel::{ClassId, RefId};
use ortelia_model::naming::fits;
use ortelia_model::store::{Designations, LinkRef, ObjectId, Store, StoreError};
use ortelia_service::app::AppContext;

use crate::form::next_number;
use crate::label_sync::{self, LabelTree, NewLabel};
use crate::presentation_sync::{self, NewPresentation, PresentationTree};
use crate::renames::{FollowedPath, Renaming};
use crate::state::OpenedApp;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::tree::ancestors;
use crate::{AppState, Intent, UiTexts};

// --- With the edition of the model ---

/// What follows the name given to an object, in the same transaction.
#[derive(Debug, Default)]
pub(crate) struct Followed {
    /// The texts to write: paths, texts of labels, templates.
    pub(crate) paths: Vec<FollowedPath>,
    /// The label to create, for the first name of an element.
    label: Option<NewLabel>,
    /// The presentation to create, for the first name of a class.
    presentation: Option<NewPresentation>,
}

impl Followed {
    /// What follows `renaming`, read in the document before it is applied: the paths `paths`,
    /// and what the labels and the presentations of the configuration make of it.
    pub(crate) fn new(
        context: &AppContext,
        renaming: &Renaming,
        mut paths: Vec<FollowedPath>,
    ) -> Followed {
        let label = label_sync::follow(context, renaming, &mut paths);
        Followed {
            paths,
            label,
            presentation: presentation_sync::follow(context, renaming),
        }
    }

    /// Creates the label and the presentation found, in the transaction of the name.
    pub(crate) fn create(&self, edit: &mut Edit<'_>) {
        if let Some(label) = &self.label
            && let Err(error) = label.create(edit)
        {
            tracing::warn!(%error, "the label of a new element was not created");
        }
        if let Some(presentation) = &self.presentation
            && let Err(error) = presentation.create(edit)
        {
            tracing::warn!(%error, "the presentation of a new class was not created");
        }
    }
}

/// What a deletion takes with the elements of the model that it removes.
#[derive(Debug, Clone, Default)]
pub(crate) struct Companions {
    pub(crate) labels: Vec<ObjectId>,
    pub(crate) presentations: Vec<ObjectId>,
}

impl Companions {
    /// The labels and the default presentations among `referrers`, the objects that designate
    /// what is about to be deleted, with their references.
    pub(crate) fn of(context: &AppContext, referrers: &[(ObjectId, RefId)]) -> Companions {
        Companions {
            labels: label_sync::deleted_with(context, referrers),
            presentations: presentation_sync::deleted_with(context, referrers),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.labels.is_empty() && self.presentations.is_empty()
    }

    pub(crate) fn objects(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.labels.iter().chain(&self.presentations).copied()
    }
}

// --- What both read in the document ---

/// `true` if the single reference `reference` of `obj` designates `element`, or waits for it: it
/// cites `full_name`, the full name that `element` has or will have, and is resolved with the
/// transaction.
pub(crate) fn designates_or_awaits(
    store: &Store,
    obj: ObjectId,
    reference: RefId,
    element: ObjectId,
    full_name: &str,
) -> bool {
    match store.link(obj, reference) {
        Some(LinkRef::Object(target)) => target == element,
        Some(LinkRef::Unresolved(name)) => fits(full_name, name),
        None => false,
    }
}

/// The object that the single reference `reference` of `obj` designates.
pub(crate) fn target(store: &Store, obj: ObjectId, reference: RefId) -> Option<ObjectId> {
    match store.link(obj, reference) {
        Some(LinkRef::Object(target)) => Some(target),
        Some(LinkRef::Unresolved(_)) | None => None,
    }
}

/// `true` if the single reference `reference` of `obj` cites a name that several objects have;
/// `names`: those of the document.
pub(crate) fn is_ambiguous(
    store: &Store,
    names: &Designations,
    obj: ObjectId,
    reference: RefId,
) -> bool {
    match store.link(obj, reference) {
        Some(LinkRef::Unresolved(name)) => {
            let class = store.model().reference(reference).target();
            !names.candidates(class, name).is_empty()
        }
        _ => false,
    }
}

/// `true` if `obj` is in a model read from a reserved name: a built-in model, whose elements
/// need neither label nor presentation.
fn is_builtin(context: &AppContext, obj: ObjectId) -> bool {
    let store = context.document().store();
    context
        .import_links()
        .is_some_and(|links| ancestors(store, obj).any(|obj| links.builtin.contains_key(&obj)))
}

// --- The dialog ---

/// What a dialog brings in line with the model edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncSubject {
    Labels,
    /// The default presentations.
    Presentations,
}

/// A group of gaps, with its checkbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncGroup {
    /// The elements without label, or the classes without presentation: to create.
    Missing,
    /// The labels or the presentations that designate nothing, or that repeat another one: to
    /// delete.
    Stray,
    /// The texts that nothing cites, or the presentations whose class name is ambiguous: to delete
    /// only if the user asks for it.
    Doubtful,
}

impl SyncGroup {
    const ALL: [SyncGroup; 3] = [SyncGroup::Missing, SyncGroup::Stray, SyncGroup::Doubtful];
}

/// An interaction with the dialog of a synchronization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncIntent {
    /// A click on the checkbox of a group.
    Toggle(SyncGroup),
    /// « Synchroniser ».
    Apply,
    /// « Annuler », « Fermer », or Escape.
    Cancel,
}

/// A line of a group: the element that lacks something, or the object to delete, and its name.
#[derive(Debug)]
pub(crate) struct Gap {
    pub(crate) object: ObjectId,
    pub(crate) line: String,
}

/// The gaps with the model edited, each group in the order of the document.
#[derive(Debug, Default)]
pub(crate) struct Gaps {
    groups: [Vec<Gap>; 3],
}

/// A gap for each of `objects` that lacks something, but those of a built-in model; `class`: the
/// target class of the reference that would designate them, for their names.
pub(crate) fn missing(
    context: &AppContext,
    class: ClassId,
    objects: impl Iterator<Item = ObjectId>,
) -> Vec<Gap> {
    let names = context.document().store().designations();
    objects
        .filter(|&object| !is_builtin(context, object))
        .filter_map(|object| {
            let line = names.written(class, object)?.into_owned();
            Some(Gap { object, line })
        })
        .collect()
}

/// Closes `gaps` in one transaction: `create` makes what an element lacks, and the objects in
/// excess are deleted.
pub(crate) fn close(
    context: &mut AppContext,
    gaps: &ChosenGaps,
    create: impl Fn(&mut Edit<'_>, ObjectId) -> Result<(), StoreError>,
) {
    let mut edit = context.document_mut().edit();
    let result = (gaps.missing.iter())
        .try_for_each(|&element| create(&mut edit, element))
        .and_then(|()| edit.delete_many(&gaps.excess));
    drop(edit);
    match result {
        Ok(()) => tracing::info!(
            created = gaps.missing.len(),
            deleted = gaps.excess.len(),
            "configuration synchronized with the model"
        ),
        Err(error) => tracing::error!(%error, "configuration not synchronized with the model"),
    }
}

impl Gaps {
    pub(crate) fn new(missing: Vec<Gap>, stray: Vec<Gap>, doubtful: Vec<Gap>) -> Gaps {
        Gaps {
            groups: [missing, stray, doubtful],
        }
    }

    fn of(&self, group: SyncGroup) -> &[Gap] {
        &self.groups[group as usize]
    }
}

/// The gaps to close, those of the groups checked.
pub(crate) struct ChosenGaps {
    /// The elements that lack something.
    pub(crate) missing: Vec<ObjectId>,
    /// The objects to delete.
    pub(crate) excess: Vec<ObjectId>,
}

/// The dialog open: its gaps, and the groups checked.
#[derive(Debug)]
pub(crate) struct SyncState {
    subject: SyncSubject,
    /// The number of this opening, never given before.
    opening: u64,
    gaps: Gaps,
    checked: [bool; 3],
}

impl SyncState {
    fn new(subject: SyncSubject, gaps: Gaps) -> SyncState {
        // A text that nothing cites may be waiting for its use, and a presentation of an ambiguous
        // name has its sections: not deleted by default.
        let checked =
            SyncGroup::ALL.map(|group| group != SyncGroup::Doubtful && !gaps.of(group).is_empty());
        SyncState {
            subject,
            opening: next_number(),
            gaps,
            checked,
        }
    }

    fn can_apply(&self) -> bool {
        self.checked.contains(&true)
    }

    /// The gaps of the groups checked. Nothing changes the document under the dialog; an object
    /// gone would be left aside.
    fn chosen(&self, store: &Store) -> ChosenGaps {
        let objects = |groups: &[SyncGroup]| {
            (groups.iter())
                .filter(|&&group| self.checked[group as usize])
                .flat_map(|&group| self.gaps.of(group))
                .map(|gap| gap.object)
                .filter(|&obj| store.is_alive(obj))
                .collect()
        };
        ChosenGaps {
            missing: objects(&[SyncGroup::Missing]),
            excess: objects(&[SyncGroup::Stray, SyncGroup::Doubtful]),
        }
    }
}

/// `true` if the action that synchronizes `subject` applies: in the window of design, where it can
/// be created, with models that compile, and no form whose changes wait (its draft would be given
/// up).
pub(crate) fn applies(subject: SyncSubject, app: &OpenedApp) -> bool {
    let creatable = match subject {
        SyncSubject::Labels => LabelTree::creatable(&app.context).is_some(),
        SyncSubject::Presentations => PresentationTree::creatable(&app.context).is_some(),
    };
    creatable && app.validation.edited_model().is_ok() && !app.form_modified()
}

impl AppState {
    /// Opens the dialog that synchronizes `subject` ([`Intent::OpenSync`]): nothing over another
    /// dialog, or if the action does not apply.
    pub(crate) fn open_sync(&mut self, subject: SyncSubject) {
        if self.dialog_shown() {
            return;
        }
        let Some(app) = self.app.as_mut().filter(|app| applies(subject, app)) else {
            return;
        };
        if let Ok(model) = app.validation.edited_model() {
            let gaps = match subject {
                SyncSubject::Labels => label_sync::gaps(&app.context, model),
                SyncSubject::Presentations => presentation_sync::gaps(&app.context, model),
            };
            app.sync = Some(SyncState::new(subject, gaps));
        }
    }

    pub(crate) fn apply_sync(&mut self, intent: SyncIntent) {
        let Some(app) = &mut self.app else {
            return;
        };
        let Some(state) = &mut app.sync else {
            return;
        };
        match intent {
            SyncIntent::Toggle(group) => {
                if !state.gaps.of(group).is_empty() {
                    let checked = &mut state.checked[group as usize];
                    *checked = !*checked;
                }
            }
            SyncIntent::Apply => {
                if state.can_apply()
                    && let Some(state) = app.sync.take()
                {
                    let gaps = state.chosen(app.context.document().store());
                    match state.subject {
                        SyncSubject::Labels => label_sync::synchronize(&mut app.context, &gaps),
                        SyncSubject::Presentations => {
                            presentation_sync::synchronize(&mut app.context, &gaps);
                        }
                    }
                }
            }
            SyncIntent::Cancel => app.sync = None,
        }
    }

    /// The dialog of the synchronization open, as the interface reads it; `None` without one, or
    /// under a dialog of the application (see [`AppState::chooser`]).
    pub fn sync(&self) -> Option<SyncRef<'_>> {
        if self.dialog.is_some() {
            return None;
        }
        Some(SyncRef {
            state: self.app.as_ref()?.sync.as_ref()?,
            texts: &self.texts,
            catalog: &self.catalog,
            language: self.text_language,
        })
    }
}

/// The dialog of a synchronization, as the interface reads it.
#[derive(Clone, Copy)]
pub struct SyncRef<'a> {
    state: &'a SyncState,
    texts: &'a UiTexts,
    catalog: &'a Catalog,
    language: TextLanguage,
}

/// A group that has gaps, as the interface draws it.
#[derive(Debug)]
pub struct SyncGroupRef<'a> {
    pub group: SyncGroup,
    /// The text of its checkbox, with the number of its lines.
    pub text: String,
    pub checked: bool,
    pub lines: Vec<&'a str>,
}

impl<'a> SyncRef<'a> {
    pub fn title(&self) -> &'a str {
        match self.state.subject {
            SyncSubject::Labels => &self.texts.title_sync_labels,
            SyncSubject::Presentations => &self.texts.title_sync_presentations,
        }
    }

    /// The number of this opening: the lines start again from the top when it changes.
    pub fn opening(&self) -> u64 {
        self.state.opening
    }

    /// The groups that have gaps, in their order.
    pub fn groups(&self) -> Vec<SyncGroupRef<'a>> {
        (SyncGroup::ALL.into_iter())
            .filter(|&group| !self.state.gaps.of(group).is_empty())
            .map(|group| {
                let gaps = self.state.gaps.of(group);
                let count = gaps.len();
                let message = match (self.state.subject, group) {
                    (SyncSubject::Labels, SyncGroup::Missing) => {
                        Message::SyncLabelsMissing { count }
                    }
                    (SyncSubject::Labels, SyncGroup::Stray) => Message::SyncLabelsStray { count },
                    (SyncSubject::Presentations, SyncGroup::Missing) => {
                        Message::SyncPresentationsMissing { count }
                    }
                    (SyncSubject::Presentations, SyncGroup::Stray) => {
                        Message::SyncPresentationsStray { count }
                    }
                    (SyncSubject::Labels, SyncGroup::Doubtful) => {
                        Message::SyncLabelsUnused { count }
                    }
                    (SyncSubject::Presentations, SyncGroup::Doubtful) => {
                        Message::SyncPresentationsAmbiguous { count }
                    }
                };
                SyncGroupRef {
                    group,
                    text: self.catalog.text(self.language, &message),
                    checked: self.state.checked[group as usize],
                    lines: gaps.iter().map(|gap| gap.line.as_str()).collect(),
                }
            })
            .collect()
    }

    /// The text of a dialog without gap: all is up to date, and it only closes.
    pub fn up_to_date(&self) -> Option<&'a str> {
        let text = match self.state.subject {
            SyncSubject::Labels => &self.texts.sync_labels_up_to_date,
            SyncSubject::Presentations => &self.texts.sync_presentations_up_to_date,
        };
        (self.state.gaps.groups.iter().all(Vec::is_empty)).then_some(text)
    }

    /// `true` if « Synchroniser » is active: a group is checked.
    pub fn can_apply(&self) -> bool {
        self.state.can_apply()
    }

    pub fn apply_text(&self) -> &'a str {
        &self.texts.sync_apply
    }

    /// The text of the button that changes nothing: « Annuler », or « Fermer » without gap.
    pub fn cancel_text(&self) -> &'a str {
        if self.up_to_date().is_some() {
            &self.texts.button_close
        } else {
            &self.texts.button_cancel
        }
    }

    /// The intent of `intent` of the dialog.
    pub fn intent(&self, intent: SyncIntent) -> Intent {
        Intent::Sync(intent)
    }
}
