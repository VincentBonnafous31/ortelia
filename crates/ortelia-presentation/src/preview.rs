//! The preview: in design mode, the application follows the models and the configuration edited
//! in the window of design, together. After each change of the models, it is rebuilt with the
//! model of their analysis, its data converted in memory ([`AppContext::rebuild`]). After a
//! change of the configuration alone, its document stays ([`AppContext::reconfigure`]), and only
//! its views are built again; unless the sources change, which are then read.
//!
//! **The reference.** A conversion never starts from a converted document, which may lack the
//! values that its model did not accept, but from the *reference*: the data when the design mode
//! began, then those of the application after each change or writing of its data. A type changed
//! then put back gives the values again.
//!
//! **When.** [`AppState::refresh_preview`] ends each intent. Nothing is done twice for the same
//! revision of the models; while the main window is busy (a dialog, a form with unapplied
//! changes), the rebuild waits for the intent that frees it. With models or a configuration in
//! error, or a source to save before it is read again, the application stays as it is, and
//! [`Stale`] says why.
//!
//! **The settings of the user.** The views built again take what the user set (widths, sort,
//! shares…), but for the values whose declaration changed ([`session::merge`]).
//!
//! **The end.** Out of the design mode, the application goes back to the model and the
//! configuration of the files, by the same means: the preview outlives the window of design until
//! it is done.
//!
//! The file of the model and those of the data must agree: [`AppState::save_waits`] holds the
//! writing of data that follow a model not saved, and [`AppState::model_leaves_data`] tells the
//! window of design that the files of the data would not follow the model it writes.

use std::sync::Arc;

use ortelia_config::{AppFile, FileSourceDef, SourceDef, SourceOp};
use ortelia_model::analysis::EditedModel;
use ortelia_model::convert::ObjectMap;
use ortelia_model::elements::{ElementMap, ModelElements};
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::file::ModelFile;
use ortelia_model::store::{ObjectId, Store};
use ortelia_service::app::{
    AppContext, Configuration, RebuildError, Rebuilt, SourceLocation, SourceStatus,
    declared_on_disk,
};
use ortelia_service::builtin::{DESIGN_APP_SOURCE, DESIGN_MODEL_SOURCE};
use ortelia_service::icons::LoadedIcon;

use crate::configuration::{self, ConfigurationState, source_times};
use crate::images::ImageFiles;
use crate::labels::LabelLookup;
use crate::language::{self, Initial};
use crate::layout::{ViewContent, WindowLayout};
use crate::session::{self, SessionFile};
use crate::state::{
    DialogKind, OpenedApp, bounded_window_size, chosen_locations, declared_state, source_sessions,
};
use crate::texts::{Message, TextLanguage};
use crate::units::{self, UnitChoices};
use crate::{AppState, WindowResize, broker, problems};

/// The declarations of the models of an application: two states of the models that declare the
/// same thing have equal files, whatever their revisions.
pub(crate) type ModelFiles = Arc<[ModelFile]>;

/// Why the application does not follow the models and the configuration edited.
#[derive(Debug)]
pub(crate) enum Stale {
    /// The models have this number of errors.
    Model(usize),
    /// An application would not open with the configuration, for these reasons.
    App(Vec<UserMessage>),
    /// These sources would be read again or removed, but have unsaved changes.
    Sources(Vec<String>),
}

impl From<RebuildError> for Stale {
    fn from(error: RebuildError) -> Stale {
        match error {
            RebuildError::Config(errors) => {
                Stale::App(errors.iter().map(ToUserMessage::user_message).collect())
            }
            RebuildError::ModifiedSources(names) => Stale::Sources(names),
        }
    }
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
    /// The configuration of the file, as the check says it; the one followed is that of the
    /// context of the application.
    saved_configuration: ConfigurationState,
    /// The revisions of the editor when the model was last read from its file, and written.
    model_times: (u64, u64),
    /// The same revisions for the configuration.
    configuration_times: (u64, u64),
    /// The last configuration of the file whose sources all had their files, or an error for a
    /// missing one; `None` if it could not be read. A source that it does not declare may have no
    /// file yet, which saving will create.
    declared: Option<Arc<AppFile>>,
    /// Where the user has the sources of a configuration of the file, which is given with them:
    /// kept while the configuration followed has others.
    locations: Option<(Arc<AppFile>, Vec<SourceLocation>)>,
    /// The revision of the data after the last conversion: another one means that they changed.
    data_revision: u64,
    /// The validation of the editor last followed, or that could not be: its number, which changes
    /// with the document and with the files of the images.
    tried: Option<u64>,
    /// The changes of the images of the editor that `saved_configuration` has (see
    /// [`ImageFiles::changes`]).
    image_changes: u64,
    /// Out of the design mode, sources to save prevent from going back to the files: not tried
    /// again until the data change or are written.
    held: bool,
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
    /// `true` if the application `app` follows the model and the configuration of the files. A
    /// configuration that could not be checked was not followed either.
    fn follows_files(&self, app: &AppContext) -> bool {
        self.follows_model()
            && match &self.saved_configuration {
                ConfigurationState::Valid(saved) => app.configuration() == *saved,
                ConfigurationState::Refused => false,
                ConfigurationState::Unchecked => true,
            }
    }

    /// `true` if the application follows the model of the file, whatever its configuration: the
    /// files of the data only depend on the model.
    fn follows_model(&self) -> bool {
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

    /// The configuration of the file has the images that its files have now, read again by the
    /// application of design `editor`.
    fn sync_images(&mut self, editor: &OpenedApp) {
        let changes = editor.images.changes();
        if self.image_changes == changes {
            return;
        }
        self.image_changes = changes;
        if let ConfigurationState::Valid(saved) = &mut self.saved_configuration {
            configuration::update_icons(saved, &editor.context, &editor.images);
        }
    }

    /// The sources that held the preview back changed, or were written: it may be followed.
    fn release_sources(&mut self, stale: Option<&Stale>) {
        self.held = false;
        if matches!(stale, Some(Stale::Sources(_))) {
            self.tried = None;
        }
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

    /// The application `app` converted to `model` and `configuration`, from the reference:
    /// nothing changes.
    fn converted_to(
        &self,
        app: &AppContext,
        model: &EditedModel,
        configuration: &Configuration,
    ) -> Result<Rebuilt, RebuildError> {
        let (from, elements) = match &self.reference {
            Some(reference) => (&reference.context, &reference.elements),
            None => (app, &self.elements),
        };
        let map = ElementMap::new((from.model(), elements), (&model.model, &model.elements));
        // Above the revision of the application: whoever remembers one sees a new document.
        let revision = app.document().revision() + 1;
        let locations = match &self.locations_of_file(app) {
            Some((file, locations)) => (configuration.file.sources.iter())
                .filter_map(|source| location_in(source, file, locations))
                .collect(),
            None => Vec::new(),
        };
        let may_create = self.sources_to_create(&configuration.file);
        from.rebuild(
            configuration,
            &locations,
            &may_create,
            &model.model,
            &map,
            revision,
        )
    }

    /// The sources of `file` that no configuration of the file declared, by their identifiers:
    /// another file, or another branch.
    fn sources_to_create(&self, file: &AppFile) -> Vec<String> {
        let Some(declared) = &self.declared else {
            return Vec::new();
        };
        let known = |source: &FileSourceDef| {
            (declared.sources.iter().filter_map(SourceDef::as_file))
                .any(|old| old.file == source.file && old.target == source.target)
        };
        (file.sources.iter().filter_map(SourceDef::as_file))
            .filter(|source| !known(source))
            .map(|source| source.id.clone())
            .collect()
    }

    /// Where the user has the sources of the configuration of the file: as in `app` for those
    /// that it follows, as remembered for the others.
    fn locations_of_file(&self, app: &AppContext) -> Option<(Arc<AppFile>, Vec<SourceLocation>)> {
        let ConfigurationState::Valid(saved) = &self.saved_configuration else {
            return self.locations.clone();
        };
        let (followed, current) = (app.configuration().file, chosen_locations(app));
        let locations = (saved.file.sources.iter())
            .filter_map(|source| {
                if same_source(source, &followed).is_some() {
                    return location_in(source, &followed, &current);
                }
                let (file, locations) = self.locations.as_ref()?;
                location_in(source, file, locations)
            })
            .collect();
        Some((Arc::clone(&saved.file), locations))
    }

    /// The application `app` converted to `model` alone: its sources to save cannot change yet.
    /// With its own configuration, else, if `model` no longer fits it, with `wanted` and the
    /// sources of `app`. `None` if neither fits.
    fn converted_keeping_sources(
        &self,
        app: &AppContext,
        model: &EditedModel,
        wanted: &Configuration,
    ) -> Option<Rebuilt> {
        let followed = app.configuration();
        let mut file = AppFile::clone(&wanted.file);
        file.sources.clone_from(&followed.file.sources);
        let mixed = Configuration {
            file: Arc::new(file),
            icons: Arc::clone(&wanted.icons),
        };
        let mut candidates = [followed, mixed].into_iter();
        candidates.find_map(|candidate| self.converted_to(app, model, &candidate).ok())
    }

    /// The configuration of the file; that of `app` when it is not known.
    fn configuration_of_file(&self, app: &AppContext) -> Configuration {
        match &self.saved_configuration {
            ConfigurationState::Valid(saved) => saved.clone(),
            _ => app.configuration(),
        }
    }

    /// Takes note of the configuration of the file, from the application of design `editor`: when
    /// it was just read or written, or when it can at last be checked and was not modified.
    fn sync_configuration(&mut self, app: &AppContext, editor: &OpenedApp) {
        let times = source_times(&editor.context, DESIGN_APP_SOURCE);
        let current = editor.validation.configuration();
        let known = matches!(self.saved_configuration, ConfigurationState::Valid(_));
        let checked_at_last = !known
            && matches!(current, ConfigurationState::Valid(_))
            && !editor.is_source_modified(DESIGN_APP_SOURCE);
        if times != self.configuration_times || checked_at_last {
            // Read, and not written: what it declares now has its files.
            if times.0 != self.configuration_times.0 {
                self.declared = declared_on_disk(app.app_file()).map(Arc::new);
            }
            self.locations = self.locations_of_file(app);
            self.saved_configuration = current.clone();
            self.configuration_times = times;
        }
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

/// The source of `file` that reads the same file into the same branch as `source`: that of the
/// same identifier first, since it may only have been renamed.
fn same_source<'a>(source: &SourceDef, file: &'a AppFile) -> Option<&'a FileSourceDef> {
    let source = source.as_file()?;
    let same = |other: &&FileSourceDef| {
        (
            &source.file,
            source.format,
            &source.target,
            source.read_only,
        ) == (&other.file, other.format, &other.target, other.read_only)
    };
    let candidates = || {
        file.sources
            .iter()
            .filter_map(SourceDef::as_file)
            .filter(same)
    };
    (candidates().find(|other| other.id == source.id)).or_else(|| candidates().next())
}

/// The location of `source` in `locations`, those of the sources of `file`.
fn location_in(
    source: &SourceDef,
    file: &AppFile,
    locations: &[SourceLocation],
) -> Option<SourceLocation> {
    let same = same_source(source, file)?;
    let location = locations.iter().find(|l| l.source == same.id)?;
    Some(SourceLocation {
        source: source.id().to_owned(),
        file: location.file.clone(),
    })
}

impl OpenedApp {
    /// `true` if the model edited has unsaved changes; the configuration does not count.
    pub(crate) fn is_model_modified(&self) -> bool {
        self.is_source_modified(DESIGN_MODEL_SOURCE)
    }

    /// `true` if the model edited has unsaved changes, or its file is still to create.
    pub(crate) fn is_model_to_write(&self) -> bool {
        (self.context.sources().iter().enumerate())
            .any(|(index, source)| source.id == DESIGN_MODEL_SOURCE && self.is_to_write(index))
    }

    /// `true` if the source `id` has unsaved changes.
    fn is_source_modified(&self, id: &str) -> bool {
        (self.context.sources().iter().zip(&self.modified))
            .any(|(source, &modified)| modified && source.id == id)
    }

    /// The application apart from its context, once its views are to be built again.
    fn into_former(self) -> (AppContext, Former) {
        let former = Former {
            wanted: self.wanted,
            units: self.units,
            language: self.language,
            icons: self.icons,
            images: self.images,
            layout: self.layout,
            declared: self.declared,
            is_repaired: false,
        };
        (self.context, former)
    }
}

/// What the views built again take from the former ones.
struct Former {
    wanted: Initial,
    /// The units chosen.
    units: UnitChoices,
    /// The current language.
    language: String,
    icons: Arc<[LoadedIcon]>,
    /// Kept: the interface has registered their images.
    images: ImageFiles,
    layout: WindowLayout,
    declared: SessionFile,
    /// The application had errors: none of it was shown.
    is_repaired: bool,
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
        let model_times = source_times(&editor.context, DESIGN_MODEL_SOURCE);
        let saved_configuration = editor.validation.configuration().clone();
        let configuration_times = source_times(&editor.context, DESIGN_APP_SOURCE);
        let image_changes = editor.images.changes();
        let followed = app.context.configuration().file;
        // Read again: it may have changed since the opening, or not have opened at all.
        let app_file = app.context.app_file();
        let declared = if app_file.exists() {
            declared_on_disk(app_file).map(Arc::new)
        } else {
            Some(Arc::clone(&followed))
        };
        let locations = (self.repair.as_ref().zip(declared.as_ref()))
            .map(|(repair, file)| (Arc::clone(file), repair.locations.clone()));
        let preview = match self.preview.take() {
            Some(mut preview) => {
                preview.read_again(read);
                preview.tried = None;
                Preview {
                    saved_configuration,
                    model_times,
                    configuration_times,
                    image_changes,
                    held: false,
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
                        // Without `model`, the application was not opened on that file.
                        .filter(|_| followed.model.is_some())
                        .filter(|_| !app.context.model_files_changed())
                        .map(|read| Arc::clone(&read.files))
                }),
                saved: read,
                saved_configuration,
                model_times,
                configuration_times,
                declared,
                locations,
                data_revision: app.context.document().revision(),
                tried: None,
                image_changes,
                held: false,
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
            preview.release_sources(self.stale.as_deref());
        }
        if let Some(editor) = editor {
            let times = source_times(&editor.context, DESIGN_MODEL_SOURCE);
            if times.0 != preview.model_times.0 {
                preview.read_again(editor.validation.edited_model().ok().cloned());
            } else if times.1 != preview.model_times.1 {
                preview.saved = editor.validation.edited_model().ok().cloned();
            }
            preview.model_times = times;
            preview.sync_configuration(&app.context, editor);
            preview.sync_images(editor);
        }
    }

    /// Looks again at the files of the images already read, in both windows: those that another
    /// program changed are drawn anew ([`crate::Intent::RefreshImages`]).
    pub(crate) fn refresh_images(&mut self) {
        if let Some(app) = &mut self.app {
            app.refresh_images();
        }
        if let Some(session) = &mut self.design {
            session.state.refresh_images();
            // The check of the configuration, which the preview follows.
            session.state.refresh_validation();
        }
    }

    /// The data were written: their files no longer have what the preview does not.
    pub(crate) fn data_written(&mut self) {
        if let Some(preview) = &mut self.preview {
            preview.advance();
            preview.release_sources(self.stale.as_deref());
        }
    }

    /// `true` while a rebuild would take something from the user in the main window.
    pub(crate) fn preview_waits(&self) -> bool {
        self.dialog_shown() || self.form_modified()
    }

    /// `true` if a form of the main window has changes to apply.
    fn form_modified(&self) -> bool {
        self.app.as_ref().is_some_and(OpenedApp::form_modified)
    }

    /// Makes the application follow what is edited, or, out of the design mode, the files, if
    /// it does not yet and if nothing prevents it: at the end of each intent.
    pub(crate) fn refresh_preview(&mut self) {
        self.sync_preview();
        // When the window closes, only if the data just saved held the preview back: the file of a
        // source that the saved configuration declares may be still to create.
        let held_back = matches!(self.stale.as_deref(), Some(Stale::Sources(_)));
        let released = held_back && !self.is_modified();
        if self.preview.is_some() && (!self.quit_requested || released) {
            self.follow_models();
        }
        // What the status bar and the actions read.
        let blocked = self.data_behind_model();
        if let Some(app) = &mut self.app {
            app.reads_blocked = blocked;
        }
        self.render_lost();
        self.create_data_files();
    }

    /// `true` if the application follows a configuration that its file holds.
    pub(crate) fn is_settled(&self) -> bool {
        let Some(app) = &self.app else {
            return false;
        };
        match self.editor() {
            Some(editor) => {
                !editor.has_to_write()
                    && (self.preview.as_ref()).is_some_and(|p| p.follows_files(&app.context))
            }
            None => self.preview.is_none() && !self.left_behind,
        }
    }

    /// The configuration followed is that of the file, and the files of its sources are created:
    /// one that disappears from now on is an error, not a file to create.
    pub(crate) fn note_declared(&mut self) {
        let (Some(app), Some(preview)) = (&self.app, &self.preview) else {
            return;
        };
        let file = app.context.configuration().file;
        let known = (preview.declared.as_ref()).is_some_and(|known| Arc::ptr_eq(known, &file));
        if !known
            && self.is_settled()
            && let Some(preview) = &mut self.preview
        {
            preview.declared = Some(file);
        }
    }

    fn follow_models(&mut self) {
        if self.design.is_some() {
            self.follow_editor();
        } else if !self.preview_waits() {
            self.follow_file();
        }
    }

    /// In design mode: follows the models and the configuration of the editor, once per validation
    /// of its document.
    fn follow_editor(&mut self) {
        let (Some(app), Some(editor), Some(preview)) = (&self.app, self.editor(), &self.preview)
        else {
            return;
        };
        let validation = editor.validation.validations;
        if preview.tried == Some(validation) || self.preview_waits() {
            return;
        }
        let store = editor.context.document().store();
        let model = (editor.validation.edited_model().cloned()).map_err(Stale::Model);
        let target = model.and_then(|model| match editor.validation.configuration() {
            ConfigurationState::Valid(configuration) => Ok((model, configuration.clone())),
            // An application of design without configuration: that of the application stays.
            ConfigurationState::Unchecked => Ok((model, app.context.configuration())),
            ConfigurationState::Refused => {
                Err(Stale::App(editor.validation.configuration_errors(store)))
            }
        });
        let followed = target.and_then(|(model, configuration)| {
            self.follow(&model, &configuration).map_err(Stale::from)
        });
        let stale = followed.err();
        if let Some(preview) = &mut self.preview {
            preview.tried = Some(validation);
        }
        self.set_stale(stale.map(Arc::new));
    }

    /// Out of the design mode: goes back to the files, and ends the preview. While a source has
    /// changes that would be lost, the preview goes on and says it: the application goes back
    /// once the data are saved.
    fn follow_file(&mut self) {
        let (Some(app), Some(preview)) = (&self.app, &self.preview) else {
            return;
        };
        if preview.held {
            return;
        }
        let mut followed = preview.follows_files(&app.context);
        if !followed && !matches!(preview.saved_configuration, ConfigurationState::Refused) {
            let configuration = preview.configuration_of_file(&app.context);
            if let Some(model) = preview.saved.clone() {
                match self.follow(&model, &configuration) {
                    Ok(()) => followed = true,
                    Err(RebuildError::ModifiedSources(names)) => {
                        self.set_stale(Some(Arc::new(Stale::Sources(names))));
                        if let Some(preview) = &mut self.preview {
                            preview.held = true;
                        }
                        return;
                    }
                    Err(RebuildError::Config(_)) => {}
                }
            }
        }
        self.end_preview(!followed);
    }

    /// While sources to save hold the preview back, makes the application follow the model alone
    /// (the one edited, or, out of the design mode, that of the file) with the sources it has:
    /// their files are written in the form of that model. Nothing if a form has changes to
    /// apply, or if no configuration fits.
    pub(crate) fn follow_model_alone(&mut self) {
        self.sync_preview();
        let (Some(app), Some(preview)) = (&self.app, &self.preview) else {
            return;
        };
        let held = matches!(self.stale.as_deref(), Some(Stale::Sources(_)));
        if !held || self.form_modified() {
            return;
        }
        let (model, configuration) = match self.editor() {
            Some(editor) if preview.tried == Some(editor.validation.validations) => (
                editor.validation.edited_model().ok(),
                editor.validation.configuration(),
            ),
            Some(_) => return,
            None => (preview.saved.as_ref(), &preview.saved_configuration),
        };
        let (Some(model), ConfigurationState::Valid(wanted)) = (model, configuration) else {
            return;
        };
        if (preview.files.as_ref()).is_some_and(|files| same_files(files, &model.files)) {
            return;
        }
        let model = model.clone();
        if let Some(rebuilt) = preview.converted_keeping_sources(&app.context, &model, wanted) {
            self.install(rebuilt, &model);
        }
    }

    /// `true` if the application follows the model edited, even if the preview is held back by
    /// the configuration alone.
    fn follows_edited_model(&self) -> bool {
        let followed = self.preview.as_ref().and_then(|p| p.files.as_ref());
        let edited = (self.editor()).and_then(|editor| editor.validation.edited_model().ok());
        (edited.zip(followed)).is_some_and(|(edited, followed)| same_files(&edited.files, followed))
    }

    /// Makes the application follow `model` and `configuration`; after an error, the
    /// application is unchanged.
    fn follow(
        &mut self,
        model: &EditedModel,
        configuration: &Configuration,
    ) -> Result<(), RebuildError> {
        let (Some(app), Some(preview)) = (&mut self.app, &mut self.preview) else {
            return Ok(());
        };
        preview.locations = preview.locations_of_file(&app.context);
        if (preview.files.as_ref()).is_some_and(|files| same_files(files, &model.files)) {
            // A change undone. The same elements, but maybe declared by other objects. Their
            // identifiers may differ in the two models: only the names tell them.
            preview.elements = Arc::new(ModelElements::by_names(
                app.context.model(),
                (&model.model, &model.elements),
            ));
            if app.context.configuration() == *configuration {
                return Ok(());
            }
            let kept = (app.context.reconfigure(configuration)).map_err(RebuildError::Config)?;
            if kept {
                let user = self.session();
                if let Some(app) = self.app.take() {
                    let (context, former) = app.into_former();
                    self.show_again(context, former, user, &Some);
                    self.after_rebuild();
                }
                return Ok(());
            }
        }
        preview.name_elements(&app.context, model);
        let rebuilt = preview.converted_to(&app.context, model, configuration)?;
        self.install(rebuilt, model);
        Ok(())
    }

    /// Opens the application of `context` in place of the one whose views were `former`, taken
    /// away: its views are built as at the opening, then take the settings `user` that the
    /// configuration did not change, and the state of the former views, by the `image` of their
    /// objects.
    fn show_again(
        &mut self,
        context: AppContext,
        former: Former,
        user: Option<SessionFile>,
        image: &dyn Fn(ObjectId) -> Option<ObjectId>,
    ) {
        self.generation += 1;
        if *context.icons() != *former.icons {
            self.icons_generation += 1;
        }
        let languages = &context.app().languages;
        let mut initial = former.wanted.clone();
        if !languages.contains(&initial.language) {
            initial = language::initial(languages, None, &[]);
        }
        let language = initial.language.clone();
        let declared = units::declared(context.app());
        let units = (former.units).follow(&former.declared.units, &declared);
        let mut app = OpenedApp::new(context, initial, units, &self.catalog);
        app.images = former.images;
        // Even if the configuration does not have it: it may come back.
        app.wanted = former.wanted;
        let settings = user.map(|user| {
            let window = user.window.clone();
            let settings = session::merge(user, &former.declared, &app.declared);
            (window, settings)
        });
        self.app = Some(app);
        if let Some((window, settings)) = settings {
            self.restore_views(&settings);
            if settings.window != window
                && let Some((width, height)) =
                    (settings.window).and_then(|window| Some((window.width?, window.height?)))
            {
                self.resize_window((width, height));
            }
        }
        if let Some(app) = &mut self.app {
            let store = app.context.document().store();
            carry_views(&mut app.layout, &former.layout, store, image);
            app.layout.follow_renamed_stacks(&former.layout);
            // Only a window added in design mode opens by itself: neither those of an application
            // repaired, nor one that comes back from the file.
            let opens_new = self.design.is_some() && !former.is_repaired;
            app.layout.carry_windows(&former.layout, opens_new);
            broker::deliver_starts(&mut app.layout, &app.broker, store);
            for view in app.layout.views_mut() {
                if let ViewContent::Table(table) = &mut view.content {
                    table.set_generation(self.generation);
                }
            }
        }
        if language != former.language {
            self.text_language = TextLanguage::of(&language);
            self.design_follows_language(&language);
        }
    }

    /// Asks the main window to take `size`, within the bounds of a window.
    fn resize_window(&mut self, (width, height): (f32, f32)) {
        if !(width.is_finite() && height.is_finite()) {
            return;
        }
        let (width, height) = (bounded_window_size(width), bounded_window_size(height));
        self.reported_size = Some((width, height));
        self.window_resize = Some(WindowResize {
            number: self.window_resize.map_or(0, |resize| resize.number) + 1,
            width,
            height,
        });
    }

    /// Brings up to date what depends on the application, just built again.
    fn after_rebuild(&mut self) {
        self.refresh_texts();
        // The indexes of the tables and the rows of the trees, then the forms.
        self.prepare();
        self.refresh_modified();
        self.refresh_title();
    }

    /// Replaces the application by `rebuilt`, which follows `model`. Its former context becomes
    /// the reference, if it was it; but the new one is the reference if its sources changed,
    /// unless it lacks something of the former.
    fn install(&mut self, rebuilt: Rebuilt, model: &EditedModel) {
        let Rebuilt {
            context,
            objects,
            lost,
            sources_changed,
        } = rebuilt;
        let user = self.session();
        let (Some(old), Some(mut preview)) = (self.app.take(), self.preview.take()) else {
            return;
        };
        let (old, mut former) = old.into_former();
        // The application repaired is shown for the first time: as at its opening.
        let repair = self.repair.take();
        if let Some(repair) = &repair {
            let chosen = repair.chosen_language();
            let languages = &context.app().languages;
            former.wanted = language::initial(languages, chosen, &self.system_languages);
            former.units = repair.chosen_units();
            former.is_repaired = true;
            // Nothing was shown: no declaration changed since the choices.
            former.declared.units = units::declared(context.app());
        }
        // A file that fails now, and did not: said as at the opening.
        let failures = |context: &AppContext| -> Vec<std::path::PathBuf> {
            (context.sources().iter())
                .filter(|source| matches!(source.status, SourceStatus::Failed(_)))
                .filter_map(|source| source.location.clone())
                .collect()
        };
        let known = failures(&old);
        let failed = failures(&context).iter().any(|file| !known.contains(file));
        preview.data_revision = context.document().revision();
        preview.lost = lost;

        // From an object of the former application to the new one.
        let between =
            (preview.reference.as_ref()).map(|reference| reference.objects.to_other(&objects));
        let image = |obj| between.as_ref().unwrap_or(&objects).get(obj);
        self.show_again(context, former, user, &image);
        if let Some(repair) = repair {
            if let Some(saved) = &repair.saved {
                self.restore_views(saved);
                if let Some(size) = (saved.window.as_ref()).and_then(|w| w.width.zip(w.height)) {
                    self.resize_window(size);
                }
            }
            self.session_file = repair.session_file;
        }
        match &mut preview.reference {
            _ if sources_changed && lost == 0 => {
                preview.reference = None;
                drop(old);
            }
            Some(reference) => {
                reference.objects = objects;
                // A whole document: freed before the views are prepared.
                drop(old);
            }
            None => {
                preview.reference = Some(Reference {
                    context: old,
                    elements: preview.elements,
                    objects,
                });
            }
        }
        preview.elements = Arc::clone(&model.elements);
        preview.files = Some(Arc::clone(&model.files));
        self.preview = Some(preview);
        self.after_rebuild();
        if failed && self.dialog.is_none() {
            self.dialog = Some(DialogKind::SourcesFailed);
        }
    }

    /// The design mode is left, and the application follows the files, or cannot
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
                .map(|error| catalog.user_text(language, error))
                .collect(),
            Some(Stale::Sources(names)) => (names.iter())
                .map(|source| catalog.text(language, &Message::PreviewSourceModified { source }))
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
        self.follow_model_alone();
        let Some(preview) = &self.preview else {
            return false;
        };
        if preview.follows_model() {
            return false;
        }
        let validation = (self.editor()).map(|editor| editor.validation.validations);
        if validation.is_none() && !self.form_modified() {
            // Out of the design mode, sources to save that no model of the file fits: saved as
            // they are, rather than never.
            return false;
        }
        let kind = if validation.is_none() || preview.tried != validation {
            // The rebuild waits for the form: the data will follow another model after it.
            DialogKind::FormFirst
        } else if self.stale.is_some() && !self.follows_edited_model() {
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
    /// the models, which the status bar already says; but held back by the configuration alone,
    /// it does.
    pub(crate) fn model_leaves_data(&self) -> bool {
        let (Some(app), Some(preview), Some(editor)) = (&self.app, &self.preview, self.editor())
        else {
            return false;
        };
        editor.is_model_modified()
            && (self.stale.is_none() || self.follows_edited_model())
            && !self.dialog_shown()
            && preview.tried == Some(editor.validation.validations)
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
        (self.preview.as_ref()).is_some_and(|preview| !preview.follows_model())
    }

    /// The session state to write when the window closes: `state`, that of the application, as
    /// it would be with the configuration of the file, if the one followed was given up.
    pub(crate) fn with_saved_declarations(&self, mut state: SessionFile) -> SessionFile {
        let (Some(app), Some(preview)) = (&self.app, &self.preview) else {
            return state;
        };
        let configuration = preview.configuration_of_file(&app.context);
        if configuration == app.context.configuration() {
            return state;
        }
        if let Some((_, locations)) = preview.locations_of_file(&app.context) {
            state.sources = source_sessions(locations);
        }
        let model = (preview.saved.as_ref()).map_or(app.context.model(), |saved| &saved.model);
        let Ok(checked) = configuration.file.check(model) else {
            return state;
        };
        let mut lookup = LabelLookup::new(&checked.labels, model, &app.language);
        let labels = problems::labels(&self.catalog, self.text_language, &app.language);
        let layout = WindowLayout::build(&checked, model, &mut lookup, &labels);
        let saved = declared_state(&checked, model, &layout);
        session::merge(state, &app.declared, &saved)
    }

    /// When the window is asked to close: `true` if the data have unsaved changes, those that
    /// only come from models given up set aside. The application as it will be written is kept
    /// apart until the answer.
    pub(crate) fn data_modified_at_close(&mut self) -> bool {
        self.sync_preview();
        // Even if no source is modified: the conversion to a model already written may wait for a
        // form.
        let trial = match (&self.app, &self.preview) {
            (Some(app), Some(preview)) if !preview.follows_model() => (preview.saved.as_ref())
                .and_then(|model| {
                    let wanted = preview.configuration_of_file(&app.context);
                    let rebuilt = match preview.converted_to(&app.context, model, &wanted) {
                        // The sources of the configuration given up, written before the closing.
                        Err(RebuildError::ModifiedSources(_)) => {
                            preview.converted_keeping_sources(&app.context, model, &wanted)
                        }
                        result => result.ok(),
                    };
                    Some((rebuilt?, model.clone()))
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
    store: &Store,
    image: &dyn Fn(ObjectId) -> Option<ObjectId>,
) {
    for view in layout.views_mut() {
        let Some(old) = old.view(view.id()) else {
            continue;
        };
        match (&mut view.content, &old.content) {
            (ViewContent::Table(table), ViewContent::Table(old)) => table.carry(old, store, image),
            (ViewContent::Tree(tree), ViewContent::Tree(old)) => tree.carry(old, store, image),
            (ViewContent::Form(form), ViewContent::Form(old)) => form.carry(old, store, image),
            (ViewContent::Chart(chart), ViewContent::Chart(old)) => chart.carry(old, store, image),
            // Another widget under the same identifier: another view.
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
