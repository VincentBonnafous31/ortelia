//! The actions on a source: Nouveau, Ouvrir, Recharger, Enregistrer and Enregistrer sous, the
//! requests of a file that some of them make, and the saving of all the sources modified.
//!
//! An action on a source acts on the source it names, or, cited by a widget without one, on
//! the source deduced from the selection of the widget ([`source_of`]). Whether it applies
//! depends on the state of the source only ([`applies`]). The execution is a part of
//! [`AppState`], written here: an operation that would give up the changes of a source asks
//! first whether to save them; a file to open or to write is asked of the interface by a
//! [`FileRequest`], whose answer comes back as [`Intent::FileChosen`].

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use ortelia_config::{CheckedActionKind, ExportFormat, SourceFormat, SourceOp};
use ortelia_model::document::Target;
use ortelia_model::store::ObjectId;
use ortelia_service::app::{AppContext, SaveError, SourceError, SourceStatus};
use ortelia_service::builtin::{DESIGN_MODEL_SOURCE, is_builtin};
use ortelia_service::images::import_image;
use ortelia_service::model_import::ImportError;

use crate::chooser::{Answer, FileField, Opener};
use crate::form::next_number;
use crate::format::Conventions;
use crate::labels::LabelLookup;
use crate::layout::ViewContent;
use crate::model_import::file_name;
use crate::preview::SaveStep;
use crate::selection::Selected;
use crate::state::{DialogKind, OpenedApp};
use crate::texts::{Catalog, ImportText, Message, TextLanguage};
use crate::{AppState, Intent, configuration};

/// The path of `file` as an object writes it: from `folder`, that of the file of its source, if
/// the file is in it, else absolute.
pub(crate) fn written_path(file: &Path, folder: &Path) -> String {
    let real = |path: &Path| path.canonicalize().ok();
    // The file of a source given alone: nothing is written before it, and any path would
    // begin with it.
    let folder = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    let inside = (file.strip_prefix(folder).map(Path::to_owned).ok())
        .or_else(|| Some(real(file)?.strip_prefix(real(folder)?).ok()?.to_owned()));
    match inside {
        Some(path) => {
            let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
            parts.join("/")
        }
        None => file.to_string_lossy().into_owned(),
    }
}

/// Whether the dialog of the system opens a file or chooses where to write one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    Open,
    Save,
}

/// A file asked of the user by the dialog of the system: the interface opens the dialog once
/// per request, and gives its answer by [`Intent::FileChosen`] with the same `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRequest {
    /// Different for each request, of any window, and increasing: an answer to an older request
    /// is ignored.
    pub id: u64,
    pub mode: FileMode,
    /// The files shown; `None` for all.
    pub filter: Option<FileFilter>,
    /// The folder where the dialog starts: that of the file of the source, else that of the
    /// application.
    pub folder: PathBuf,
    /// The name proposed, to write a file.
    pub file_name: Option<String>,
}

/// The files that the dialog of the system shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFilter {
    /// Its name, in the current language: `Fichiers JSON`.
    pub name: String,
    /// The extension of the files, without the dot: `json`.
    pub extension: String,
}

/// What waits for the answer of a file request.
#[derive(Debug)]
pub(crate) enum Pending {
    /// « Importer un fichier… » of the dialog of images open.
    Image,
    /// « Choisir… » of the configuration of a view: the file of its data.
    ViewFile { view: ObjectId },
    /// The button of a field that cites a file chooser: the file whose path it gets, from
    /// `folder`.
    FieldFile { opener: Opener, folder: PathBuf },
    /// The action `ImportModel`: the file that a new package of `model` will describe.
    ImportModel { model: ObjectId },
    /// An export: the file where what the table `view` shows is written.
    Export { view: String, format: ExportFormat },
    /// Ouvrir: the file read into the source.
    Open { source: usize },
    /// Enregistrer sous, or Enregistrer for a source without location: the file where the source
    /// is written; then the operation `then`, if the writing succeeded (the answer Enregistrer
    /// of the dialog « Enregistrer les modifications ? »).
    SaveAs {
        source: usize,
        then: Option<SourceOp>,
    },
    /// Enregistrer (`SaveAll`): the sources without location still to write, the first one
    /// being asked; the window closes after them if `close_after` and every writing succeeded.
    SaveAll {
        queue: VecDeque<usize>,
        close_after: bool,
    },
}

/// The source of an action without source cited by a widget, deduced from the selection: the
/// source whose branch holds each object selected; else, for a single object selected, the only
/// source whose target is a reference of this object. `None` if no source, or several, fit.
///
/// Called at each frame for the toolbar: the objects that share their container (those of the
/// list of a table) are walked up once.
pub(crate) fn source_of(selected: Selected<'_>, context: &AppContext) -> Option<usize> {
    let store = context.document().store();
    let sources = context.sources();
    let mut alive = selected
        .iter()
        .filter(|&obj| store.is_alive(obj))
        .peekable();
    let first = alive.next()?;
    let single = alive.peek().is_none();
    let found = context.branch_source(first);
    // The place (container and reference) last walked up, and the source it gave.
    let mut last = (store.container(first), found);
    for obj in alive {
        let place = store.container(obj);
        let source = if place.is_some() && place == last.0 {
            last.1
        } else {
            let source = context.branch_source(obj);
            last = (place, source);
            source
        };
        if source != found {
            return None;
        }
    }
    if found.is_some() || !single {
        return found;
    }
    // A single object outside any branch: the source of one of its references.
    let mut held = sources.iter().enumerate().filter(
        |(_, source)| matches!(source.target, Target::Reference { parent, .. } if parent == first),
    );
    match (held.next(), held.next()) {
        (Some((index, _)), None) => Some(index),
        _ => None,
    }
}

/// What the state of the sources in the document does not say.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SourceFlags<'a> {
    /// The flag of modification of each source.
    pub(crate) modified: &'a [bool],
    /// `true` while the application follows a model not saved, in design mode: the files follow
    /// that of its file, and cannot be read with it.
    pub(crate) reads_blocked: bool,
}

/// Whether the operation `op` applies to the source of index `index`, with the flags `flags`:
/// Nouveau and Enregistrer sous not to a source in read-only mode, Enregistrer sous not to a
/// source that failed, Recharger only to a source whose file exists, Enregistrer only to a
/// modified source, Ouvrir always; Nouveau, Ouvrir and Recharger not to a source whose holder
/// object was deleted; Ouvrir and Recharger not while the readings are blocked.
pub(crate) fn applies(
    op: SourceOp,
    index: usize,
    context: &AppContext,
    flags: SourceFlags<'_>,
) -> bool {
    let source = &context.sources()[index];
    match op {
        // The object that holds the branch was deleted: nothing can be put back in it.
        SourceOp::New | SourceOp::Open | SourceOp::Reload if !context.holder_alive(index) => false,
        SourceOp::Open | SourceOp::Reload if flags.reads_blocked => false,
        SourceOp::New => !source.read_only,
        SourceOp::SaveAs => !source.read_only && !matches!(source.status, SourceStatus::Failed(_)),
        SourceOp::Reload => source.location.is_some() && !source.to_create,
        SourceOp::Save => flags.modified[index],
        SourceOp::Open => true,
    }
}

/// The objects that hold the branch of a modified source, one per source at most: the root for
/// the root, the object of a single reference, the parent of a list. The tree marks them.
pub(crate) fn modified_holders(context: &AppContext, modified: &[bool]) -> Vec<ObjectId> {
    let document = context.document();
    let store = document.store();
    context
        .sources()
        .iter()
        .zip(modified)
        .filter(|&(_, &modified)| modified)
        .filter_map(|(source, _)| match source.target {
            Target::Root => Some(document.root()),
            Target::Reference { parent, .. } if !store.is_alive(parent) => None,
            Target::Reference { parent, reference } => {
                if store.model().reference(reference).is_many() {
                    Some(parent)
                } else {
                    store.children(parent, reference).first().copied()
                }
            }
        })
        .collect()
}

/// The lines of the errors of a source that could not be read from `file`, in `language`: one
/// per error kept, then the number of the others.
pub(crate) fn error_lines(
    catalog: &Catalog,
    language: TextLanguage,
    source: &str,
    error: &SourceError,
    file: &Path,
) -> Vec<String> {
    let text = |message: Message<'_>| catalog.text(language, &message);
    let mut lines: Vec<String> = error
        .user_messages(file)
        .iter()
        .map(|m| {
            let detail = catalog.user_text(language, m);
            text(Message::SourceLine {
                source,
                detail: &detail,
            })
        })
        .collect();
    if let SourceError::Data(failure) = error
        && failure.error_count > failure.errors.len()
    {
        lines.push(text(Message::MoreErrors {
            source,
            count: failure.error_count - failure.errors.len(),
        }));
    }
    lines
}

/// A file that could not be read, and why.
#[derive(Debug)]
pub(crate) enum OpenFailure {
    /// By Ouvrir or Recharger, into the source of index `source`.
    Source {
        source: usize,
        file: PathBuf,
        error: SourceError,
    },
    /// To create a model from it.
    Model { file: PathBuf, error: ImportError },
}

/// The extension of the files of `format`, without the dot.
fn extension(format: SourceFormat) -> &'static str {
    match format {
        SourceFormat::Json => "json",
    }
}

impl AppState {
    /// The file request that waits for its answer, if any: the interface opens the dialog of
    /// the system once for it. While it waits, no action nor dialog acts, as over a dialog.
    pub fn file_request(&self) -> Option<&FileRequest> {
        self.waiting.as_ref().map(|(request, _)| request)
    }

    /// Runs the action of the window `action` ([`Intent::WindowAction`]): an action on the
    /// source it names. Nothing over a dialog, or if it does not apply.
    pub(crate) fn run_window_action(&mut self, action: &str) {
        if self.dialog_shown() {
            return;
        }
        let Some(app) = &self.app else {
            return;
        };
        let Some(action) = app.actions.iter().find(|a| a.def.id == action) else {
            return;
        };
        if let CheckedActionKind::Source {
            op,
            source: Some(source),
        } = action.def.kind
            && applies(op, source, &app.context, app.source_flags())
        {
            self.run_source_action(op, source);
        }
    }

    /// Runs the operation `op` on the source of index `source`, which applies: Nouveau, Ouvrir
    /// and Recharger ask first whether to save a modified source.
    pub(crate) fn run_source_action(&mut self, op: SourceOp, source: usize) {
        if matches!(op, SourceOp::Save | SourceOp::SaveAs)
            && self.save_waits(SaveStep::Action { op, source })
        {
            return;
        }
        let Some(app) = &self.app else {
            return;
        };
        let has_location = app.context.sources()[source].location.is_some();
        match op {
            SourceOp::New | SourceOp::Open | SourceOp::Reload if app.modified[source] => {
                self.dialog = Some(DialogKind::SaveSourceFirst { source, op });
                self.dialog_lines = self.dialog_text();
            }
            SourceOp::New | SourceOp::Open | SourceOp::Reload => self.replace_source(op, source),
            SourceOp::Save if has_location => self.write_then(source, None, None),
            SourceOp::Save | SourceOp::SaveAs => self.request_file(
                FileMode::Save,
                source,
                Pending::SaveAs { source, then: None },
            ),
        }
    }

    /// The answer Enregistrer of the dialog « Enregistrer les modifications ? »: the source is
    /// saved, at its location or in the file asked, then the operation that waited is done if
    /// the writing succeeded.
    pub(crate) fn save_source_first(&mut self) {
        let Some(DialogKind::SaveSourceFirst { source, op }) = self.dialog else {
            return;
        };
        self.close_source_dialog();
        self.save_first(op, source);
    }

    /// Writes the source of index `source`, then does the operation `op` that waited. In the
    /// window of design, every modified source is written: the configuration names elements of the
    /// model, and one written without the other could prevent the opening.
    pub(crate) fn save_first(&mut self, op: SourceOp, source: usize) {
        if self.save_waits(SaveStep::First { op, source }) {
            return;
        }
        let Some(app) = &self.app else {
            return;
        };
        if app.context.sources()[source].location.is_none() {
            self.request_file(
                FileMode::Save,
                source,
                Pending::SaveAs {
                    source,
                    then: Some(op),
                },
            );
            return;
        }
        if self.is_design {
            self.save_all(false);
            // Else the dialog of the failed writing is shown.
            if !self.is_modified() {
                self.replace_source(op, source);
            }
            return;
        }
        self.write_then(source, None, Some(op));
    }

    /// Writes the source of index `source` at its location, or into `path`, which becomes its
    /// location; then, if the writing succeeded, the operation `then` (Nouveau, Ouvrir or
    /// Recharger), else the dialog of the failed writing.
    fn write_then(&mut self, source: usize, path: Option<&Path>, then: Option<SourceOp>) {
        self.save_errors.clear();
        let error = match path {
            None => self.save_one(source),
            Some(path) => self.save_as(source, path),
        };
        match (error, then) {
            (Some(error), _) => {
                self.save_errors.push(error);
                self.end_saving(false);
            }
            (None, Some(op)) => self.replace_source(op, source),
            (None, None) => self.end_saving(false),
        }
    }

    /// The answer Ne pas enregistrer of the dialog « Enregistrer les modifications ? »: the
    /// operation that waited is done, its changes given up.
    pub(crate) fn discard_source_changes(&mut self) {
        let Some(DialogKind::SaveSourceFirst { source, op }) = self.dialog else {
            return;
        };
        self.close_source_dialog();
        self.replace_source(op, source);
    }

    fn close_source_dialog(&mut self) {
        self.dialog = None;
        self.dialog_lines.clear();
    }

    /// Nouveau, Ouvrir or Recharger on the source of index `source`, without question.
    fn replace_source(&mut self, op: SourceOp, source: usize) {
        let Some(app) = &mut self.app else {
            return;
        };
        match op {
            SourceOp::New => {
                app.context.reset_source(source);
                self.source_replaced(source);
            }
            SourceOp::Open => {
                self.request_file(FileMode::Open, source, Pending::Open { source });
            }
            SourceOp::Reload => {
                let file = app.context.sources()[source].location.clone();
                let result = app.context.reload_source(source);
                self.source_read(source, file, result);
            }
            SourceOp::Save | SourceOp::SaveAs => {}
        }
    }

    /// After Ouvrir or Recharger: the source replaced, or the dialog of the failure.
    fn source_read(
        &mut self,
        source: usize,
        file: Option<PathBuf>,
        result: Result<usize, SourceError>,
    ) {
        match result {
            Ok(_) => self.source_replaced(source),
            Err(error) => {
                if let Some(file) = file {
                    self.show_open_failure(OpenFailure::Source {
                        source,
                        file,
                        error,
                    });
                }
            }
        }
    }

    /// Opens the dialog « Ouverture du fichier impossible ».
    pub(crate) fn show_open_failure(&mut self, failure: OpenFailure) {
        self.open_failure = Some(failure);
        self.dialog = Some(DialogKind::SourceOpenFailed);
        self.dialog_lines = self.dialog_text();
    }

    /// The branch of the source of index `source` was replaced: it is no longer modified, its images
    /// are read again too, the trees unfold their first levels again, and the widgets give up the
    /// objects removed now rather than at the next frame (the selection of a table or a tree, and
    /// with it the object of a form and its copy).
    fn source_replaced(&mut self, source: usize) {
        if let Some(app) = &mut self.app {
            app.modified[source] = false;
            app.images.read_all_again();
            for view in app.layout.views_mut() {
                if let ViewContent::Tree(tree) = &mut view.content {
                    tree.branch_replaced();
                }
            }
        }
        self.modification_changed();
        self.prepare();
    }

    /// Asks the interface for a file, for the source of index `source`; `pending` waits for the
    /// answer.
    fn request_file(&mut self, mode: FileMode, source: usize, pending: Pending) {
        let Some(app) = &self.app else {
            return;
        };
        let context = &app.context;
        let checked = &context.app().sources[source];
        let state = &context.sources()[source];
        let extension = extension(checked.format);
        let known = state.location.as_deref().or(state.default_file.as_deref());
        let folder = known
            .and_then(Path::parent)
            .unwrap_or(context.folder())
            .to_owned();
        let file_name = match mode {
            FileMode::Open => None,
            FileMode::Save => Some(
                known
                    .and_then(Path::file_name)
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| format!("{}.{extension}", checked.id)),
            ),
        };
        let request = FileRequest {
            id: next_number(),
            mode,
            filter: Some(self.filter_of(extension)),
            folder,
            file_name,
        };
        self.waiting = Some((request, pending));
    }

    /// Asks the interface for an image to import into the folder of the dialog of images open:
    /// from the folder of the last one imported, else from that of the source of the images.
    pub(crate) fn request_image(&mut self) {
        let dialog = (self.app.as_ref()).and_then(|app| app.image_chooser.as_ref());
        let Some(dialog) = dialog else {
            return;
        };
        let folder = (self.import_folder.clone()).unwrap_or_else(|| dialog.base.clone());
        let filter = FileFilter {
            name: self.catalog.text(self.text_language, &Message::SvgFiles),
            extension: "svg".to_owned(),
        };
        self.request_file_to_open(Some(filter), folder, Pending::Image);
    }

    /// Asks the interface for the file of the data of a view, from `folder`, else from that of
    /// the application.
    pub(crate) fn request_view_file(&mut self, view: ObjectId, folder: Option<PathBuf>) {
        let Some(app) = &self.app else {
            return;
        };
        let folder = folder.unwrap_or_else(|| app.context.folder().to_owned());
        self.request_json_file(folder, Pending::ViewFile { view });
    }

    /// Asks the interface for the file that a new package of `model` will describe, from the
    /// folder of the application edited.
    pub(crate) fn request_model_file(&mut self, model: ObjectId) {
        let Some(app) = &self.app else {
            return;
        };
        let folder = configuration::configuration_folder(&app.context).to_owned();
        self.request_json_file(folder, Pending::ImportModel { model });
    }

    /// Asks the interface for the file of the export of the table `view`: from the folder of the
    /// last export, else from that of the application.
    pub(crate) fn request_export_file(&mut self, view: &str, format: ExportFormat) {
        let Some(app) = &self.app else {
            return;
        };
        let folder =
            (self.export_folder.clone()).unwrap_or_else(|| app.context.folder().to_owned());
        let extension = format.extension();
        let request = FileRequest {
            id: next_number(),
            mode: FileMode::Save,
            filter: Some(self.filter_of(extension)),
            folder,
            file_name: Some(format!("{view}.{extension}")),
        };
        let view = view.to_owned();
        self.waiting = Some((request, Pending::Export { view, format }));
    }

    /// Writes into `path` what the table `view` shows now, or opens the dialog of the failed
    /// writing.
    fn export_table(&mut self, view: &str, format: ExportFormat, path: &Path) {
        // The document may have changed since the last frame.
        self.prepare();
        let Some(OpenedApp {
            context,
            layout,
            language,
            ..
        }) = &mut self.app
        else {
            return;
        };
        let Some(ViewContent::Table(table)) = layout.view_mut(view).map(|view| &mut view.content)
        else {
            return;
        };
        let booleans = [&self.texts.value_true, &self.texts.value_false].map(String::as_str);
        let conventions = Conventions::of(language);
        let result = context.export(path, |writer| {
            table.export(context.document(), format, conventions, booleans, writer)
        });
        self.save_errors.clear();
        match result {
            Ok(()) => self.export_folder = path.parent().map(Path::to_owned),
            Err(error) => self.save_errors.push(error),
        }
        self.end_saving(false);
    }

    /// Asks the interface for the file of `field`, whose button `opener` designates: from the
    /// folder of the file that the field names, if it exists, else from that of its source.
    pub(crate) fn request_field_file(&mut self, opener: Opener, field: FileField) {
        let Some(app) = &self.app else {
            return;
        };
        let chooser = app.context.app().file_chooser(field.chooser);
        let filter = (chooser.extension.as_deref()).map(|extension| self.filter_of(extension));
        // An empty text would name the folder itself, and start above it.
        let named = (!field.current.is_empty()).then(|| field.folder.join(&field.current));
        let start = (named.as_deref().and_then(Path::parent)).filter(|folder| folder.is_dir());
        let start = start.unwrap_or(&field.folder).to_owned();
        let pending = Pending::FieldFile {
            opener,
            folder: field.folder,
        };
        self.request_file_to_open(filter, start, pending);
    }

    /// The filter of the files of extension `extension`, named in the current language.
    fn filter_of(&self, extension: &str) -> FileFilter {
        let shown = extension.to_uppercase();
        let message = Message::FilesOf { extension: &shown };
        FileFilter {
            name: self.catalog.text(self.text_language, &message),
            extension: extension.to_owned(),
        }
    }

    /// Asks for a JSON file to open, from `folder`; `pending` waits for the answer.
    fn request_json_file(&mut self, folder: PathBuf, pending: Pending) {
        self.request_file_to_open(Some(self.filter_of("json")), folder, pending);
    }

    fn request_file_to_open(
        &mut self,
        filter: Option<FileFilter>,
        folder: PathBuf,
        pending: Pending,
    ) {
        let request = FileRequest {
            id: next_number(),
            mode: FileMode::Open,
            filter,
            folder,
            file_name: None,
        };
        self.waiting = Some((request, pending));
    }

    /// Copies the image `path` into the folder of the dialog of images open, and selects it.
    fn import(&mut self, path: &Path) {
        let Some(app) = &mut self.app else {
            return;
        };
        let Some(dialog) = &mut app.image_chooser else {
            return;
        };
        let result = import_image(path, &dialog.folder);
        if result.is_ok() {
            self.import_folder = path.parent().map(Path::to_owned);
            // The new file may be one that an object designated already.
            app.images.retry_failures();
        }
        dialog.imported(&app.context, path, result);
    }

    /// The answer of the dialog of the system ([`Intent::FileChosen`]): `None` for a dialog
    /// cancelled. Ignored without request waiting, or for another request.
    pub(crate) fn file_chosen(&mut self, id: u64, path: Option<PathBuf>) {
        if self
            .waiting
            .as_ref()
            .is_none_or(|(request, _)| request.id != id)
        {
            // A request of the window of design.
            if let Some(session) = &mut self.design {
                session.state.dispatch(Intent::FileChosen { id, path });
            }
            return;
        }
        let Some((_, pending)) = self.waiting.take() else {
            return;
        };
        let Some(path) = path else {
            // Cancelled: nothing more is asked; the errors of a Save already met are shown.
            if let Pending::SaveAll { .. } = pending {
                self.end_saving(false);
            }
            return;
        };
        let Some(app) = &mut self.app else {
            return;
        };
        match pending {
            Pending::Image => self.import(&path),
            Pending::ViewFile { view } => self.view_file_chosen(view, path),
            Pending::FieldFile { opener, folder } => {
                self.answer_field(&opener, Answer::Path(written_path(&path, &folder)));
            }
            Pending::ImportModel { model } => self.model_file_chosen(model, path),
            Pending::Export { view, format } => self.export_table(&view, format, &path),
            Pending::Open { source } => {
                let result = app.context.load_source_from(source, &path);
                self.source_read(source, Some(path), result);
            }
            Pending::SaveAs { source, then } => self.write_then(source, Some(&path), then),
            Pending::SaveAll {
                mut queue,
                close_after,
            } => {
                if let Some(source) = queue.pop_front()
                    && let Some(error) = self.save_as(source, &path)
                {
                    self.save_errors.push(error);
                }
                self.next_in_queue(queue, close_after);
            }
        }
    }

    /// Enregistrer (`SaveAll`): writes each source to write that has a location, in the order
    /// of `sources`, even after a failure; then asks a file for each modified source without
    /// location, one after the other. The errors open the dialog of the failed writing, once
    /// every writing is done or the requests stopped, and the window stays open; otherwise, the
    /// window closes if `close_after`.
    pub(crate) fn save_all(&mut self, close_after: bool) {
        // Without change, nothing is written: no question.
        if self.is_modified() && self.save_waits(SaveStep::All { close_after }) {
            return;
        }
        let Some(app) = &self.app else {
            return;
        };
        self.save_errors.clear();
        let (placed, unplaced): (Vec<usize>, Vec<usize>) = (0..app.modified.len())
            .filter(|&index| app.is_to_write(index))
            .partition(|&index| app.context.sources()[index].location.is_some());
        for index in placed {
            if let Some(error) = self.save_one(index) {
                self.save_errors.push(error);
            }
        }
        self.next_in_queue(unplaced.into(), close_after);
    }

    /// Asks the file of the first source of `queue`, or ends the saving if it is empty.
    fn next_in_queue(&mut self, queue: VecDeque<usize>, close_after: bool) {
        match queue.front() {
            Some(&source) => self.request_file(
                FileMode::Save,
                source,
                Pending::SaveAll { queue, close_after },
            ),
            None => self.end_saving(close_after),
        }
    }

    /// Creates the files of the sources that the design mode declared, once `app.json` declares
    /// them too: it would not open without a warning otherwise. With what they hold now: there was
    /// no file, so nothing is lost. Tried once: then Enregistrer writes those that could not be.
    pub(crate) fn create_data_files(&mut self) {
        let Some(app) = &self.app else {
            return;
        };
        let to_create: Vec<usize> = (0..app.modified.len())
            .filter(|&index| app.context.sources()[index].to_create)
            .collect();
        if to_create.is_empty() {
            self.note_declared();
            return;
        }
        if self.is_design || app.creation_tried || self.dialog.is_some() || !self.is_settled() {
            return;
        }
        self.save_errors.clear();
        for index in to_create {
            // A single object that does not exist yet: no question, it has to be created first.
            let writes = (self.app.as_ref()).is_some_and(|a| a.context.has_content_to_write(index));
            if writes && let Some(error) = self.save_one(index) {
                self.save_errors.push(error);
            }
        }
        if let Some(app) = &mut self.app {
            app.creation_tried = true;
        }
        if !self.save_errors.is_empty() {
            // The window stays open to show them.
            self.quit_requested = false;
        }
        self.end_saving(false);
    }

    /// Writes the source of index `source` at its location; its error, if any.
    fn save_one(&mut self, source: usize) -> Option<SaveError> {
        let app = self.app.as_mut()?;
        let result = app.context.save(source);
        self.source_saved(source, result)
    }

    /// Writes the source of index `source` into `path`, which becomes its location; its error,
    /// if any.
    fn save_as(&mut self, source: usize, path: &Path) -> Option<SaveError> {
        let app = self.app.as_mut()?;
        let result = app.context.save_source_as(source, path);
        self.source_saved(source, result)
    }

    fn source_saved(
        &mut self,
        source: usize,
        result: Result<usize, SaveError>,
    ) -> Option<SaveError> {
        let error = result.err();
        if error.is_none()
            && let Some(app) = &mut self.app
        {
            app.modified[source] = false;
            self.modification_changed();
            self.data_written();
        }
        error
    }

    /// The end of a saving: the dialog of its errors, if any; else the closing of the window if
    /// `close_after`.
    fn end_saving(&mut self, close_after: bool) {
        if self.save_errors.is_empty() {
            self.quit_requested |= close_after;
        } else {
            self.refresh_texts();
            self.dialog = Some(DialogKind::SaveFailed);
        }
    }

    /// Gives up the file request that waits, and what waited for it: a closing of the window
    /// asked meanwhile. Its answer, which comes after, is ignored.
    pub(crate) fn abandon_file_request(&mut self) {
        self.waiting = None;
    }

    /// The name of the source of index `source` in the current language: its label, `#key#`
    /// if missing (reported at the opening), else its identifier.
    fn source_name(&self, source: usize) -> String {
        let Some(app) = &self.app else {
            return String::new();
        };
        let checked = app.context.app();
        let def = &checked.sources[source];
        match &def.label {
            Some(key) => LabelLookup::quiet(
                &checked.labels,
                app.context.document().model(),
                &app.language,
            )
            .key(key),
            None => def.id.clone(),
        }
    }

    /// The lines of the dialog « Enregistrer les modifications ? », « Ouverture du fichier
    /// impossible » or of the deletion of a view, if one is shown, in the language of the texts: at its opening and at each
    /// change of language.
    pub(crate) fn dialog_text(&self) -> Vec<String> {
        let (catalog, language) = (&self.catalog, self.text_language);
        match self.dialog {
            Some(DialogKind::SaveSourceFirst { source, .. }) => {
                let name = self.source_name(source);
                vec![catalog.text(language, &Message::SaveSourceFirstText { source: &name })]
            }
            Some(DialogKind::SourceOpenFailed) => {
                let (Some(failure), Some(app)) = (&self.open_failure, &self.app) else {
                    return Vec::new();
                };
                match failure {
                    OpenFailure::Source {
                        source,
                        file,
                        error,
                    } => {
                        let id = &app.context.sources()[*source].id;
                        error_lines(catalog, language, id, error, file)
                    }
                    OpenFailure::Model { file, error } => (error.user_messages(file).iter())
                        .map(|message| {
                            let detail = catalog.user_text(language, message);
                            let text = ImportText::Failure {
                                file: &file_name(file),
                                detail: &detail,
                            };
                            catalog.text(language, &Message::Import(text))
                        })
                        .collect(),
                }
            }
            Some(DialogKind::RemoveView) => self.removal_text(),
            _ => Vec::new(),
        }
    }
}

/// `true` if both paths name one file, which may not exist: under Windows, the case of the
/// letters does not count.
pub(crate) fn same_name(a: &Path, b: &Path) -> bool {
    if !cfg!(windows) {
        return a == b;
    }
    let lower = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    lower(a) == lower(b)
}

impl OpenedApp {
    /// `true` while a source has unsaved changes.
    pub(crate) fn is_modified(&self) -> bool {
        self.modified.iter().any(|&m| m)
    }

    /// `true` if Enregistrer writes the source of index `index`: it has unsaved changes; or its
    /// file is still to create, once its creation failed, or in the application of design, for
    /// the model once the configuration names it.
    pub(crate) fn is_to_write(&self, index: usize) -> bool {
        let source = &self.context.sources()[index];
        self.modified[index]
            || (source.to_create && self.creation_tried)
            || (source.to_create
                && is_builtin(self.context.app_file())
                && (source.id != DESIGN_MODEL_SOURCE
                    || configuration::cited_model(&self.context) == source.location))
    }

    /// `true` if Enregistrer has something to write.
    pub(crate) fn has_to_write(&self) -> bool {
        (0..self.modified.len()).any(|index| self.is_to_write(index))
    }

    pub(crate) fn source_flags(&self) -> SourceFlags<'_> {
        SourceFlags {
            modified: &self.modified,
            reads_blocked: self.reads_blocked,
        }
    }
}

impl Intent {
    /// The action of the window `action`: an entry of the menu bar, a shortcut.
    pub fn window_action(action: &str) -> Intent {
        Intent::WindowAction {
            action: action.to_owned(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
