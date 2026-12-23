//! The preview: in design mode, the application follows the models edited in the window of
//! design. After each change of them, it is rebuilt with the model of their analysis, its data
//! converted in memory ([`AppContext::rebuild`]).
//!
//! **The reference.** A conversion never starts from a converted document, which may lack the
//! values that its model did not accept, but from the *reference*: the data when the design mode
//! began, then those of the application after each change or writing of its data. A type changed
//! then put back gives the values again.
//!
//! **When.** [`AppState::refresh_preview`] ends each intent. Nothing is done twice for the same
//! revision of the models; while the main window is busy (a dialog, a form with unapplied
//! changes), the rebuild waits for the intent that frees it. With models in error, or that
//! `app.json` does not fit, the application stays as it is, and [`Stale`] says why.
//!
//! **The end.** Out of the design mode, the application goes back to the model of the file, by
//! the same conversion: the preview outlives the window of design until it is done.
//!
//! The file of the model and those of the data must agree: [`AppState::save_waits`] holds the
//! writing of data that follow a model not saved, and [`AppState::model_leaves_data`] tells the
//! window of design that the files of the data would not follow the model it writes.

use std::sync::Arc;

use ortelia_config::{ConfigError, SourceOp};
use ortelia_model::analysis::EditedModel;
use ortelia_model::convert::ObjectMap;
use ortelia_model::elements::{ElementMap, ModelElements};
use ortelia_model::message::ToUserMessage;
use ortelia_model::metamodel::file::ModelFile;
use ortelia_model::store::ObjectId;
use ortelia_service::app::{AppContext, Rebuilt, SourceStatus};
use ortelia_service::builtin::DESIGN_MODEL_SOURCE;

use crate::language::Initial;
use crate::layout::{ViewContent, WindowLayout};
use crate::texts::Message;
use crate::{AppState, DialogKind, OpenedApp};

/// The declarations of the models of an application: two states of the models that declare the
/// same thing have equal files, whatever their revisions.
pub(crate) type ModelFiles = Arc<[ModelFile]>;

/// Why the application does not follow the models edited.
#[derive(Debug)]
pub(crate) enum Stale {
    /// The models have this number of errors.
    Model(usize),
    /// `app.json` does not fit the models.
    App(Vec<ConfigError>),
}

/// A writing of the data held by a dialog of the preview: what goes on after its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveStep {
    /// Enregistrer (`SaveAll`).
    All { close_after: bool },
    /// An action Enregistrer or Enregistrer sous on a source.
    Action { op: SourceOp, source: usize },
    /// The answer Enregistrer of the dialog « Enregistrer les modifications ? ».
    First { op: SourceOp, source: usize },
}

/// The state of the preview.
#[derive(Debug)]
pub(crate) struct Preview {
    /// Where each conversion starts from; `None` while it is the application itself, so that no
    /// second document exists before the first conversion.
    reference: Option<Reference>,
    /// The objects of the editor that declare the elements of the model of the application.
    elements: Arc<ModelElements>,
    /// The declarations that the application follows; `None` if they are not known: the file
    /// had errors in the editor when the design mode began.
    files: Option<ModelFiles>,
    /// The model of the file; `None` if the file has errors.
    saved: Option<EditedModel>,
    /// The revisions of the editor when the model was last read from its file, and written.
    read_at: u64,
    saved_at: u64,
    /// The revision of the data after the last conversion: another one means that they changed.
    data_revision: u64,
    /// The revision of the editor last followed, or that could not be.
    tried: Option<u64>,
    /// How many values, objects and links of the reference the application does not have.
    lost: usize,
    /// When closing with the models given up: the application as it will be written, kept apart
    /// until the answer, since Annuler must change nothing.
    trial: Option<Box<(Rebuilt, EditedModel)>>,
}

/// The state that the conversions start from, and the object of the application for each of its
/// objects.
#[derive(Debug)]
struct Reference {
    context: AppContext,
    elements: Arc<ModelElements>,
    objects: ObjectMap,
}

impl Preview {
    /// `true` if the application follows the model of the file.
    fn follows_file(&self) -> bool {
        match (&self.files, &self.saved) {
            // Nothing followed nor saved since the file was opened with errors.
            (None, None) => true,
            (Some(followed), Some(saved)) => same_files(followed, &saved.files),
            _ => false,
        }
    }

    /// The data changed, or were written: the application is the reference again, and what it
    /// does not have is gone.
    fn advance(&mut self) {
        self.reference = None;
        self.lost = 0;
    }

    /// Finds by their names the objects of `model` that declare the elements of the application
    /// and of the reference, if they are not known: the file had errors when the editor read it.
    fn name_elements(&mut self, app: &AppContext, model: &EditedModel) {
        let name = |context: &AppContext, elements: &mut Arc<ModelElements>| {
            if elements.is_empty() {
                let edited = (&*model.model, &*model.elements);
                *elements = Arc::new(ModelElements::by_names(context.model(), edited));
            }
        };
        name(app, &mut self.elements);
        if let Some(reference) = &mut self.reference {
            name(&reference.context, &mut reference.elements);
        }
    }

    /// The application `app` converted to `model`, from the reference: nothing changes.
    fn converted_to(
        &self,
        app: &AppContext,
        model: &EditedModel,
    ) -> Result<Rebuilt, Vec<ConfigError>> {
        let (from, elements) = match &self.reference {
            Some(reference) => (&reference.context, &reference.elements),
            None => (app, &self.elements),
        };
        let map = ElementMap::new((from.model(), elements), (&model.model, &model.elements));
        // Above the revision of the application: whoever remembers one sees a new document.
        from.rebuild(&model.model, &map, app.document().revision() + 1)
    }

    /// The models were read again from their files, as `read` (`None` with errors): the objects
    /// of the editor are new, and the elements designate them from now on.
    fn read_again(&mut self, read: Option<EditedModel>) {
        if let (Some(saved), Some(read)) = (&self.saved, &read) {
            let translated = |elements: &ModelElements| {
                Arc::new(elements.read_again(
                    (&saved.model, &saved.elements),
                    (&read.model, &read.elements),
                ))
            };
            self.elements = translated(&self.elements);
            if let Some(reference) = &mut self.reference {
                reference.elements = translated(&reference.elements);
            }
        } else {
            // With errors, nothing to translate by. The former objects are forgotten, never
            // kept: a new editor gives their identifiers to other elements. The names alone
            // will tell the elements, at the next conversion (`name_elements`).
            self.elements = Arc::default();
            if let Some(reference) = &mut self.reference {
                reference.elements = Arc::default();
            }
        }
        self.saved = read;
    }
}

/// Compared by address first: an `Arc` is often the same one.
fn same_files(a: &ModelFiles, b: &ModelFiles) -> bool {
    Arc::ptr_eq(a, b) || a == b
}

/// The index of the source of the editor that holds the model edited.
fn model_source(editor: &OpenedApp) -> Option<usize> {
    let mut sources = editor.context.sources().iter();
    sources.position(|source| source.id == DESIGN_MODEL_SOURCE)
}

impl OpenedApp {
    /// `true` if the model edited has unsaved changes; the configuration does not count.
    pub(crate) fn is_model_modified(&self) -> bool {
        model_source(self).is_some_and(|index| self.modified[index])
    }
}

/// The revisions of the editor when its model was last read, and last written. 0 if it could not
/// be read.
fn model_times(editor: &OpenedApp) -> (u64, u64) {
    model_source(editor)
        .map(|index| &editor.context.sources()[index])
        .map_or((0, 0), |source| match source.status {
            SourceStatus::Loaded {
                integrated_at,
                saved_at,
                ..
            } => (integrated_at, saved_at),
            SourceStatus::Failed(_) => (0, 0),
        })
}

impl AppState {
    /// The text of the status bar that says that the preview does not follow the models, in
    /// either window; `None` if it does, and out of the design mode. A click on it is
    /// [`crate::Intent::ShowPreview`].
    pub fn preview_stale(&self) -> Option<&str> {
        self.stale
            .is_some()
            .then_some(self.texts.preview_stale.as_str())
    }

    /// The number of values absent from the preview, as the status bar of the main window shows
    /// it; `None` without any.
    pub fn preview_lost(&self) -> Option<&str> {
        self.lost_text.as_deref()
    }

    /// The application of design, when it opened.
    fn editor(&self) -> Option<&OpenedApp> {
        self.design.as_ref()?.state.app.as_ref()
    }

    /// Begins the preview, the design mode just entered: the application follows the model of
    /// the file. One that still waited to go back to the file goes on with the new editor.
    pub(crate) fn start_preview(&mut self) {
        let (Some(app), Some(editor)) = (&self.app, self.editor()) else {
            return;
        };
        let read = editor.validation.edited_model().ok().cloned();
        let (read_at, saved_at) = model_times(editor);
        let preview = match self.preview.take() {
            Some(mut preview) => {
                preview.read_again(read);
                preview.tried = None;
                Preview {
                    read_at,
                    saved_at,
                    ..*preview
                }
            }
            None => Preview {
                reference: None,
                elements: Arc::new(read.as_ref().map_or_else(Default::default, |read| {
                    ModelElements::by_names(app.context.model(), (&read.model, &read.elements))
                })),
                // Known from a former design mode, else those of the file, if it did not change
                // since the application was opened on it.
                files: self.followed_files.clone().or_else(|| {
                    (read.as_ref())
                        .filter(|_| !app.context.model_files_changed())
                        .map(|read| Arc::clone(&read.files))
                }),
                saved: read,
                read_at,
                saved_at,
                data_revision: app.context.document().revision(),
                tried: None,
                lost: 0,
                trial: None,
            },
        };
        self.preview = Some(Box::new(preview));
    }

    /// Takes note of what changed since the last intent: the data, the reading and the writing
    /// of the model. Before anything that compares the application to the file.
    pub(crate) fn sync_preview(&mut self) {
        let editor = self.design.as_ref().and_then(|d| d.state.app.as_ref());
        let (Some(app), Some(preview)) = (&self.app, &mut self.preview) else {
            return;
        };
        let revision = app.context.document().revision();
        if preview.data_revision != revision {
            preview.data_revision = revision;
            preview.advance();
        }
        if let Some(editor) = editor {
            let (read_at, saved_at) = model_times(editor);
            if read_at != preview.read_at {
                preview.read_again(editor.validation.edited_model().ok().cloned());
            } else if saved_at != preview.saved_at {
                preview.saved = editor.validation.edited_model().ok().cloned();
            }
            (preview.read_at, preview.saved_at) = (read_at, saved_at);
        }
    }

    /// The data were written: their files no longer have what the preview does not.
    pub(crate) fn data_written(&mut self) {
        if let Some(preview) = &mut self.preview {
            preview.advance();
        }
    }

    /// `true` while a rebuild would take something from the user in the main window.
    fn preview_waits(&self) -> bool {
        self.dialog_shown()
            || self.app.as_ref().is_some_and(|app| {
                let store = app.context.document().store();
                app.layout.views().into_iter().any(|view| {
                    matches!(&view.content, ViewContent::Form(form) if form.read(store).modified())
                })
            })
    }

    /// Makes the application follow the models edited, or, out of the design mode, the model of
    /// the file, if it does not yet and if nothing prevents it: at the end of each intent.
    pub(crate) fn refresh_preview(&mut self) {
        self.sync_preview();
        if self.preview.is_some() && !self.quit_requested {
            self.follow_models();
        }
        // What the status bar and the actions read.
        let blocked = self.data_behind_model();
        if let Some(app) = &mut self.app {
            app.reads_blocked = blocked;
        }
        self.render_lost();
    }

    fn follow_models(&mut self) {
        if self.design.is_some() {
            self.follow_editor();
        } else if !self.preview_waits() {
            self.follow_file();
        }
    }

    /// In design mode: follows the models of the editor, once per revision of its document.
    fn follow_editor(&mut self) {
        let (Some(editor), Some(preview)) = (self.editor(), &self.preview) else {
            return;
        };
        let revision = editor.context.document().revision();
        if preview.tried == Some(revision) || self.preview_waits() {
            return;
        }
        let target = editor.validation.edited_model().cloned();
        let stale = match target {
            Ok(model) => self.follow(&model).err().map(Stale::App),
            Err(errors) => Some(Stale::Model(errors)),
        };
        if let Some(preview) = &mut self.preview {
            preview.tried = Some(revision);
        }
        self.set_stale(stale.map(Arc::new));
    }

    /// Out of the design mode: goes back to the model of the file, and ends the preview.
    fn follow_file(&mut self) {
        let saved = self.preview.as_ref().and_then(|p| p.saved.clone());
        let followed =
            !self.data_behind_model() || saved.is_some_and(|model| self.follow(&model).is_ok());
        self.end_preview(!followed);
    }

    /// Makes the application follow `model`; the errors of `app.json` if it does not fit it,
    /// the application unchanged.
    fn follow(&mut self, model: &EditedModel) -> Result<(), Vec<ConfigError>> {
        let (Some(app), Some(preview)) = (&self.app, &mut self.preview) else {
            return Ok(());
        };
        if (preview.files.as_ref()).is_some_and(|files| same_files(files, &model.files)) {
            // A change undone. The same elements, but maybe declared by other objects. Their
            // identifiers may differ in the two models: only the names tell them.
            preview.elements = Arc::new(ModelElements::by_names(
                app.context.model(),
                (&model.model, &model.elements),
            ));
            return Ok(());
        }
        preview.name_elements(&app.context, model);
        let rebuilt = preview.converted_to(&app.context, model)?;
        self.install(rebuilt, model);
        Ok(())
    }

    /// Replaces the application by `rebuilt`, which follows `model`: its views are built as at
    /// the opening, then take the state of the former ones. Its former context becomes the
    /// reference, if it was it.
    fn install(&mut self, rebuilt: Rebuilt, model: &EditedModel) {
        let Rebuilt {
            context,
            objects,
            lost,
        } = rebuilt;
        let session = self.session();
        let (Some(old), Some(mut preview)) = (self.app.take(), self.preview.take()) else {
            return;
        };
        let initial = Initial {
            language: old.language,
            chosen: old.chosen_language.is_some(),
        };
        preview.data_revision = context.document().revision();
        preview.lost = lost;
        self.app = Some(OpenedApp::new(context, initial, &self.catalog));
        if let Some(session) = &session {
            self.restore_views(session);
        }

        // From an object of the former application to the new one.
        let between =
            (preview.reference.as_ref()).map(|reference| reference.objects.to_other(&objects));
        let image = |obj| between.as_ref().unwrap_or(&objects).get(obj);
        if let Some(app) = &mut self.app {
            carry_views(&mut app.layout, &old.layout, &image);
            // The interface compares the number of the last opening to the one it remembers.
            app.chooser_openings = old.chooser_openings;
        }
        match &mut preview.reference {
            Some(reference) => {
                reference.objects = objects;
                // A whole document: freed before the views are prepared.
                drop(old.context);
            }
            None => {
                preview.reference = Some(Reference {
                    context: old.context,
                    elements: preview.elements,
                    objects,
                });
            }
        }
        preview.elements = Arc::clone(&model.elements);
        preview.files = Some(Arc::clone(&model.files));
        self.preview = Some(preview);
        self.refresh_texts();
        // The indexes of the tables and the rows of the trees, then the forms.
        self.prepare();
        self.refresh_modified();
        self.refresh_title();
    }

    /// The design mode is left, and the application follows the model of the file, or cannot
    /// (`left_behind`): what it follows is kept, to be compared at the next design mode.
    fn end_preview(&mut self, left_behind: bool) {
        if let Some(preview) = self.preview.take() {
            self.followed_files = preview.files;
        }
        self.set_stale(None);
        if self.left_behind != left_behind {
            self.left_behind = left_behind;
            self.refresh_texts();
        }
    }

    /// Keeps why the preview does not follow the models, in both windows.
    fn set_stale(&mut self, stale: Option<Arc<Stale>>) {
        if let Some(session) = &mut self.design {
            session.state.stale.clone_from(&stale);
            session.state.render_stale();
        }
        self.stale = stale;
        self.render_stale();
    }

    /// Renders in the language of the texts the lines of the dialog of the preview.
    pub(crate) fn render_stale(&mut self) {
        let (catalog, language) = (&self.catalog, self.text_language);
        self.stale_lines = match self.stale.as_deref() {
            None => Vec::new(),
            Some(&Stale::Model(count)) => {
                vec![catalog.text(language, &Message::PreviewModelErrors { count })]
            }
            Some(Stale::App(errors)) => (errors.iter())
                .map(|error| catalog.user_text(language, &error.user_message()))
                .collect(),
        };
    }

    /// Renders in the language of the texts the number of values absent from the preview.
    pub(crate) fn render_lost(&mut self) {
        let count = self.preview.as_ref().map_or(0, |preview| preview.lost);
        self.lost_text = (count > 0).then(|| {
            self.catalog
                .text(self.text_language, &Message::PreviewLost { count })
        });
    }

    // --- Saving ---

    /// Holds the writing `step` of the data, by a dialog, while they follow a model that its file
    /// does not have: `true` if it waits for the answer, or cannot be done.
    pub(crate) fn save_waits(&mut self, step: SaveStep) -> bool {
        self.sync_preview();
        let Some(preview) = &self.preview else {
            return false;
        };
        if preview.follows_file() {
            return false;
        }
        let revision = (self.editor()).map(|editor| editor.context.document().revision());
        let kind = if revision.is_none() || preview.tried != revision {
            // The rebuild waits for the form: the data will follow another model after it.
            DialogKind::FormFirst
        } else if self.stale.is_some() {
            DialogKind::ModelToFix
        } else {
            DialogKind::SaveModelWithData
        };
        self.pending_save = (kind == DialogKind::SaveModelWithData).then_some(step);
        self.dialog = Some(kind);
        true
    }

    /// `true` if the files of the data would not follow the model that the window of design is
    /// about to write: it asks whether to write them too. Not while the preview does not follow
    /// the models, which the status bar already says.
    pub(crate) fn model_leaves_data(&self) -> bool {
        let (Some(app), Some(preview), Some(editor)) = (&self.app, &self.preview, self.editor())
        else {
            return false;
        };
        editor.is_model_modified()
            && self.stale.is_none()
            && !self.dialog_shown()
            && preview.tried == Some(editor.context.document().revision())
            && (0..app.modified.len()).any(|index| app.context.is_source_rewritten(index))
    }

    /// The answer « Enregistrer le modèle et les données » of the main window: the model first,
    /// then what waited, if the model could be written.
    pub(crate) fn save_model_then_data(&mut self) {
        if self.dialog != Some(DialogKind::SaveModelWithData) {
            return;
        }
        self.dialog = None;
        let step = self.pending_save.take();
        if !self.save_model() {
            return;
        }
        // The window of design may have changed the models under the dialog.
        self.refresh_preview();
        match step {
            Some(SaveStep::All { close_after }) => self.save_all(close_after),
            Some(SaveStep::Action { op, source }) => self.run_source_action(op, source),
            Some(SaveStep::First { op, source }) => self.save_first(op, source),
            None => {}
        }
    }

    // --- Closing ---

    /// `true` while the application does not follow the model of the file: the files of the data
    /// may not either, which only a conversion tells.
    pub(crate) fn data_behind_model(&self) -> bool {
        (self.preview.as_ref()).is_some_and(|preview| !preview.follows_file())
    }

    /// When the window is asked to close: `true` if the data have unsaved changes, those that
    /// only come from models given up set aside. The application as it will be written is kept
    /// apart until the answer.
    pub(crate) fn data_modified_at_close(&mut self) -> bool {
        self.sync_preview();
        // Even if no source is modified: the conversion to a model already written may wait for a
        // form.
        let trial = match (&self.app, &self.preview) {
            (Some(app), Some(preview)) if !preview.follows_file() => (preview.saved.as_ref())
                .and_then(|model| {
                    let rebuilt = preview.converted_to(&app.context, model).ok()?;
                    Some((rebuilt, model.clone()))
                }),
            _ => None,
        };
        // Without a model that `app.json` fits, the data are those of the application.
        let Some((rebuilt, model)) = trial else {
            return self.is_modified();
        };
        let modified = !rebuilt.context.modified_sources().is_empty();
        if let Some(preview) = &mut self.preview {
            preview.trial = modified.then(|| Box::new((rebuilt, model)));
        }
        modified
    }

    /// Before the data are written at the closing: they take the form of the model of the file.
    pub(crate) fn install_trial(&mut self) {
        let trial = self.preview.as_mut().and_then(|p| p.trial.take());
        if let Some(trial) = trial {
            let (rebuilt, model) = *trial;
            self.install(rebuilt, &model);
            // If the window stays open after all (a failed writing), the models are followed
            // again.
            if let Some(preview) = &mut self.preview {
                preview.tried = None;
            }
        }
    }

    /// After each intent: the closing given up leaves both windows as they were.
    pub(crate) fn drop_trial(&mut self) {
        if self.dialog != Some(DialogKind::UnsavedChanges)
            && let Some(preview) = &mut self.preview
        {
            preview.trial = None;
        }
    }
}

/// Gives the views of `layout` what the session state does not keep: the selection, the nodes
/// unfolded and the object shown of the views of `old`, replaced by their `image`.
fn carry_views(
    layout: &mut WindowLayout,
    old: &WindowLayout,
    image: &dyn Fn(ObjectId) -> Option<ObjectId>,
) {
    for view in layout.views_mut() {
        let Some(old) = old.view(view.id()) else {
            continue;
        };
        match (&mut view.content, &old.content) {
            (ViewContent::Table(table), ViewContent::Table(old)) => table.carry(old, image),
            (ViewContent::Tree(tree), ViewContent::Tree(old)) => tree.carry(old, image),
            (ViewContent::Form(form), ViewContent::Form(old)) => form.carry(old, image),
            // The same `app.json`: the same widgets.
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
