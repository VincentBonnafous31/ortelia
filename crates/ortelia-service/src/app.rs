//! Opening an application: its `app.json`, its model, its document, and the sources that fill
//! the branches of the document.
//!
//! [`AppContext::open`] reads and checks `app.json` and the model, reads the files of the icons
//! (see [`crate::icons`]), creates the document with its root and the skeleton of its branches
//! (the intermediate objects of the targets), then reads each source and integrates it into its
//! branch. A source that fails does not prevent the opening: its state gives its error, and its
//! branch stays as the skeleton made it.
//!
//! The sources are read one after the other, in the calling thread. The day they are read in the
//! background, reading (in another thread: a `Fragment` is `Send`) and integrating (in the main
//! thread, in the order of `app.json`) will be split.

use std::fmt;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedSource, ConfigError, ConfigWarning, Located, TargetPath,
};
use ortelia_model::analysis::ImportLinks;
use ortelia_model::builder::{LoadErrorKind, LoadFailure};
use ortelia_model::document::{Change, Document, IntegrateError, Target};
use ortelia_model::message::{ToUserMessage, UserMessage, file_line, io_message};
use ortelia_model::metamodel::{ImportGraph, Model, ModelLoadError, ReadError, ReadFile, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Position, Store};
use tracing::{info, warn};

pub use model_imports::{ImportedEntry, ModelImportsState};
use rebuild::SourceHistory;
pub use rebuild::{Configuration, RebuildError, Rebuilt};
pub use start::{DesignFile, DesignFiles, declared_on_disk, repairable_files};

use crate::builtin;
use crate::fs::{create_with, same_file, write_atomically};
use crate::icons::{IconError, LoadedIcon, load_icons};
use crate::json::{read_json, write_json};

/// An open application.
#[derive(Debug)]
pub struct AppContext {
    /// `app.json` as read, checked again when the model changes ([`AppContext::rebuild`]).
    file: Arc<AppFile>,
    /// Where it was read, to be edited in design mode.
    app_file: PathBuf,
    app: CheckedApp,
    /// The icons, in the order of `app.icons`: an `IconId` is an index here.
    icons: Arc<[LoadedIcon]>,
    document: Document,
    /// The model of the document, shared: the readers of the sources build their fragments
    /// with it.
    model: Arc<Model>,
    /// The folder of `app.json`, from which the files of the sources are resolved.
    folder: PathBuf,
    /// The application began in a folder without `app.json` (see [`AppContext::empty`]).
    new: bool,
    /// The model files read at the opening, to know whether they changed since.
    model_reads: Arc<[ModelRead]>,
    sources: Vec<SourceState>,
    /// The sources of the imported models, in the order of `app.json`.
    model_imports: Vec<ModelImportsState>,
    /// The links of all the sources of the imported models, joined; `None` without one.
    import_links: Option<ImportLinks>,
    /// The files given for the sources at the opening (by the session state) that no longer
    /// existed: their source was read from its `file` instead.
    missing_files: Vec<SourceLocation>,
}

/// The reading of a model file at the opening: what was asked to the reader, and a hash of the
/// text it gave.
#[derive(Debug)]
struct ModelRead {
    importer: Option<String>,
    import: String,
    text: u64,
}

fn text_hash(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

/// A file to read a source from at the opening, in place of its `file`: its location when the
/// application was last closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    /// The identifier of the source.
    pub source: String,
    pub file: PathBuf,
}

/// A source of the application, and its state: where it is, whether it was read.
#[derive(Debug, Clone)]
pub struct SourceState {
    pub id: String,
    /// The current location: the file read at the opening or by [`AppContext::load_source_from`],
    /// or written by [`AppContext::save_source_as`]. `None` for a source that started empty, or
    /// was emptied, and was never saved since. A source that failed keeps the file it could not
    /// read.
    pub location: Option<PathBuf>,
    /// The `file` of `app.json`, resolved from its folder; `None` without one.
    pub default_file: Option<PathBuf>,
    /// The file at `location` never existed: the design mode began the source empty, and its
    /// first writing creates the file, never replacing one that appeared meanwhile.
    pub to_create: bool,
    /// The branch of the document that the source fills.
    pub target: Target,
    /// Declared `"readOnly": true`: never written, never modified.
    pub read_only: bool,
    pub status: SourceStatus,
}

#[derive(Debug, Clone)]
pub enum SourceStatus {
    /// The source was read and integrated, or emptied, at revision `integrated_at` of the
    /// document.
    Loaded {
        integrated_at: u64,
        /// The revision at which its branch was last written to its file, or read from it:
        /// the branch is modified if a later transaction touches it.
        saved_at: u64,
        /// `true` if the object that holds the branch was alive at that revision. When it dies
        /// afterwards (deleted with the branch), the source is modified: its file still holds
        /// the objects, and must be emptied.
        holder_alive: bool,
        /// The names that the links of the branch write, in the order of the branch, as at
        /// `saved_at` (see [`crate::app`]): a transaction that touches the names of the document
        /// may change them without changing the branch. Empty in a model without non-containment
        /// references.
        link_names: Vec<String>,
        /// What the conversions of the data to another model did to it.
        history: SourceHistory,
    },
    Failed(SourceError),
}

impl SourceStatus {
    /// Read and integrated, or emptied, at `revision`: not modified.
    fn loaded(revision: u64, holder_alive: bool) -> SourceStatus {
        SourceStatus::Loaded {
            integrated_at: revision,
            saved_at: revision,
            holder_alive,
            link_names: Vec::new(),
            history: SourceHistory::default(),
        }
    }
}

/// Why a source could not be loaded.
#[derive(Debug, Clone)]
pub enum SourceError {
    /// The file could not be opened: the kind of the error, and the text of the system.
    Io {
        file: PathBuf,
        kind: io::ErrorKind,
        message: String,
    },
    /// The data of the file were refused.
    Data(LoadFailure),
    /// The fragment read does not fit its branch. Cannot happen for a source checked against
    /// the model; kept rather than a panic.
    Integrate(IntegrateError),
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceError::Io { file, message, .. } => write!(f, "{}: {message}", file.display()),
            SourceError::Data(failure) => write!(f, "{failure}"),
            SourceError::Integrate(error) => write!(f, "{error}"),
        }
    }
}

impl SourceError {
    /// The messages for the user, one per line: one per error of the data kept, else one. The
    /// lines beyond the errors kept (`LoadFailure::error_count`) are counted by the caller.
    /// `file` is the file of the source: an error of the system met while reading it is given
    /// with it, as when the file cannot be opened.
    pub fn user_messages(&self, file: &Path) -> Vec<UserMessage> {
        match self {
            SourceError::Io {
                file,
                kind,
                message,
            } => vec![file_line(file, io_message(*kind, message))],
            SourceError::Data(failure) => failure
                .errors
                .iter()
                .map(|error| match &error.kind {
                    LoadErrorKind::Io { .. } => file_line(file, error.user_message()),
                    _ => error.user_message(),
                })
                .collect(),
            SourceError::Integrate(error) => vec![error.user_message()],
        }
    }
}

/// Why a source or an export could not be written. The file is then unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveError {
    pub file: PathBuf,
    pub cause: SaveCause,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveCause {
    /// An error of the system on the file or on the temporary file beside it.
    System {
        kind: io::ErrorKind,
        /// The text of the system, for the log and for the kinds without a message of their own.
        message: String,
    },
    /// The file of an export is one of the application.
    OwnFile,
}

impl SaveCause {
    pub(crate) fn of(error: &io::Error) -> SaveCause {
        SaveCause::System {
            kind: error.kind(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cause = match &self.cause {
            SaveCause::System { message, .. } => message,
            SaveCause::OwnFile => "a file of the application",
        };
        write!(f, "{}: {cause}", self.file.display())
    }
}

impl std::error::Error for SaveError {}

impl ToUserMessage for SaveError {
    /// For an error of the system, the same messages as while reading a source.
    fn user_message(&self) -> UserMessage {
        let cause = match &self.cause {
            SaveCause::System { kind, message } => io_message(*kind, message),
            SaveCause::OwnFile => UserMessage::new("service-export-own-file"),
        };
        file_line(&self.file, cause)
    }
}

/// An error that prevents an application from opening. Each one names the file in cause.
#[derive(Debug)]
pub enum OpenError {
    /// `app.json` or a model file could not be read: the kind of the error, and the text of
    /// the system.
    Io {
        file: PathBuf,
        kind: io::ErrorKind,
        message: String,
    },
    /// `app.json` is malformed, or does not fit its model.
    App {
        file: PathBuf,
        errors: Vec<ConfigError>,
    },
    /// Model files are malformed, or the model does not compile: every error, each naming its
    /// file.
    Model(Vec<ModelLoadError>),
    /// Icons could not be read, or are not valid SVG files; one error per icon.
    Icons(Vec<IconError>),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Io { file, message, .. } => write!(f, "{}: {message}", file.display()),
            OpenError::App { file, errors } => {
                write!(f, "{}: ", file.display())?;
                write_joined(f, errors)
            }
            OpenError::Model(errors) => write_joined(f, errors),
            OpenError::Icons(errors) => write_joined(f, errors),
        }
    }
}

/// Writes `items` separated by `; `.
fn write_joined(f: &mut fmt::Formatter<'_>, items: &[impl fmt::Display]) -> fmt::Result {
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            f.write_str("; ")?;
        }
        write!(f, "{item}")?;
    }
    Ok(())
}

impl OpenError {
    /// The messages for the user, one per line: one per error of `app.json`, else one. The
    /// lines of the log are the same, in English, by `Display` (see `lines`).
    pub fn user_messages(&self) -> Vec<UserMessage> {
        match self {
            OpenError::Io {
                file,
                kind,
                message,
            } => vec![file_line(file, io_message(*kind, message))],
            OpenError::App { file, errors } => errors
                .iter()
                .map(|error| file_line(file, error.user_message()))
                .collect(),
            // Each error of a model names its file.
            OpenError::Model(errors) => errors.iter().map(ToUserMessage::user_message).collect(),
            OpenError::Icons(errors) => errors.iter().map(ToUserMessage::user_message).collect(),
        }
    }

    /// The lines of the error in English, for the log and the error output: one per error of
    /// `app.json`, of the model or of the icons, else one.
    pub fn lines(&self) -> Vec<String> {
        match self {
            OpenError::App { file, errors } => errors
                .iter()
                .map(|error| format!("{}: {error}", file.display()))
                .collect(),
            OpenError::Model(errors) => errors.iter().map(ToString::to_string).collect(),
            OpenError::Icons(errors) => errors.iter().map(ToString::to_string).collect(),
            other => vec![other.to_string()],
        }
    }
}

impl std::error::Error for OpenError {}

impl AppContext {
    /// Opens the application of `app.json` at `path`, each source read from its `file`.
    pub fn open(path: &Path) -> Result<AppContext, OpenError> {
        AppContext::open_with(path, &[])
    }

    /// Opens the application of design built into Ortelia (`ortelia:design/app.json`, the model
    /// editor) on the model file `model` and on the `app.json` `configuration`, if given: its
    /// sources `modele` and `application`, which have no `file`, are read from there, and saved
    /// there. A file given that does not exist is an error.
    pub fn open_design(
        model: &Path,
        configuration: Option<&Path>,
    ) -> Result<AppContext, OpenError> {
        let existing = |file: &Path| DesignFile::Existing(file.to_owned());
        AppContext::open_design_files(existing(model), configuration.map(existing))
    }

    /// Opens the application of design as [`Self::open_design`] does, on files of which some may
    /// be to create.
    pub fn open_design_files(
        model: DesignFile,
        configuration: Option<DesignFile>,
    ) -> Result<AppContext, OpenError> {
        let mut locations = Vec::new();
        let mut to_create = Vec::new();
        let files = [
            (builtin::DESIGN_MODEL_SOURCE, Some(model)),
            (builtin::DESIGN_APP_SOURCE, configuration.clone()),
        ];
        for (source, file) in files {
            match file {
                Some(DesignFile::Existing(file)) => locations.push(SourceLocation {
                    source: source.to_owned(),
                    file,
                }),
                Some(DesignFile::ToCreate { path, content }) => {
                    to_create.push((source, path, content));
                }
                None => {}
            }
        }
        // Without configuration, its source is left out: no empty application to fill.
        let left_out = configuration
            .is_none()
            .then_some(builtin::DESIGN_APP_SOURCE);
        let mut context = AppContext::open_files(&builtin::design_app(), &locations, left_out)?;
        // Without its file, a source would start empty, without location to write to.
        if let Some(missing) = context.missing_files().first() {
            let error = std::io::Error::from(std::io::ErrorKind::NotFound);
            return Err(io_error(missing.file.clone(), &error));
        }
        for (source, path, content) in to_create {
            context.start_source(source, path, content.as_deref());
        }
        Ok(context)
    }

    /// Makes `path`, which does not exist, the file to create of the source `id`, whose branch
    /// takes the object that `content` describes; without it, it stays as it is.
    fn start_source(&mut self, id: &str, path: PathBuf, content: Option<&str>) {
        let index = (self.sources.iter().position(|source| source.id == id))
            .expect("a source of the application of design");
        let target = self.sources[index].target;
        if let Some(content) = content {
            let checked = &self.app.sources[index];
            integrate(
                &mut self.document,
                &self.model,
                content.as_bytes(),
                checked,
                target,
            )
            .expect("the content written by Ortelia is valid");
        }
        self.source_filled(index, Some(path), true);
    }

    /// Takes note that the branch of the source of index `index` was just filled or emptied:
    /// loaded, not modified, at `location`, a file still `to_create` or not.
    fn source_filled(&mut self, index: usize, location: Option<PathBuf>, to_create: bool) {
        let holder_alive = holder_is_alive(self.document.store(), self.sources[index].target);
        let source = &mut self.sources[index];
        source.location = location;
        source.to_create = to_create;
        source.status = SourceStatus::loaded(self.document.revision(), holder_alive);
        // Before the names are recorded: the links resolve to the models imported.
        self.refresh_model_imports();
        self.record_link_names(index);
    }

    /// `true` if the source of index `index` can be written: a single reference without object has
    /// no form in a file.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn has_content_to_write(&self, index: usize) -> bool {
        match self.sources[index].target {
            Target::Root => true,
            target @ Target::Reference { reference, .. } => {
                self.model.reference(reference).is_many()
                    || !branch_heads(self.document.store(), target).is_empty()
            }
        }
    }

    /// Makes `path` the file to create of the source of index `index`, whose own file does not
    /// exist yet.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source, or if its file is not to create.
    pub fn rename_file_to_create(&mut self, index: usize, path: PathBuf) {
        let source = &mut self.sources[index];
        assert!(source.to_create, "the file of the source exists");
        source.location = Some(path);
    }

    /// Opens the application of `app.json` at `path`, as [`Self::open`] does, but reads each
    /// source named in `locations` from the file given there. If that file does not exist, the
    /// source is read from its `file` (or starts empty without one), and the file is given by
    /// [`Self::missing_files`]. A name that is not a source is ignored.
    pub fn open_with(path: &Path, locations: &[SourceLocation]) -> Result<AppContext, OpenError> {
        AppContext::open_files(path, locations, None)
    }

    /// [`Self::open_with`], the source `left_out` left without object if it has no file, where an
    /// empty source starts with the object of its reference.
    fn open_files(
        path: &Path,
        locations: &[SourceLocation],
        left_out: Option<&str>,
    ) -> Result<AppContext, OpenError> {
        let app_error = |errors| OpenError::App {
            file: path.to_owned(),
            errors,
        };
        let file = AppFile::parse(&read_text(path)?).map_err(|e| app_error(vec![e]))?;
        // The root model file is relative to the folder of `app.json`, each import to the folder
        // of the file that imports it; a reserved name (`ortelia:metamodel`) designates a model
        // built into Ortelia, not a file.
        let folder = path.parent().unwrap_or(Path::new(""));
        // A root file that cannot be read is an error of the system on its path, like that of
        // `app.json`: the reader keeps it aside; the errors of the imports are those of the model.
        let mut root_error = None;
        let mut model_reads = Vec::new();
        let mut read = |importer: Option<&str>, import: &str| {
            let read = read_model_file(folder, importer, import).map_err(|(file, error)| {
                if importer.is_none() {
                    root_error = Some(io_error(file, &error));
                }
                read_error(&error)
            })?;
            model_reads.push(ModelRead {
                importer: importer.map(str::to_owned),
                import: import.to_owned(),
                text: text_hash(&read.text),
            });
            Ok(read)
        };
        let loaded = match &file.model {
            Some(section) => Model::load_from(&section.file, &mut read),
            None => Ok(Model::empty()),
        };
        if let Some(error) = root_error {
            return Err(error);
        }
        let model = Arc::new(loaded.map_err(OpenError::Model)?);
        let app = file.check(&model).map_err(app_error)?;
        for warning in &app.warnings {
            // Names of the configuration (those of the labels), never data of the user.
            warn!(file = %path.display(), "configuration: {warning}");
        }
        let icons = load_icons(folder, &app.icons).map_err(OpenError::Icons)?;

        let mut document = match app.root {
            Some(root) => {
                Document::new(model.clone(), root).expect("the root was checked to be concrete")
            }
            None => Document::without_root(model.clone()),
        };
        // The references are resolved once every source is read: a source read first would
        // resolve to its own objects an identifier that a later source also carries.
        document.set_resolve_on_edit(false);
        let targets = (app.sources.iter().map(|source| &source.target))
            .chain(app.model_imports.iter().map(|source| &source.target))
            .map(|target| (target, None));
        let mut targets = create_skeleton(&mut document, targets);
        let import_targets = targets.split_off(app.sources.len());
        let mut missing_files = Vec::new();
        let sources: Vec<SourceState> = app
            .sources
            .iter()
            .zip(targets)
            .map(|(source, target)| {
                let default_file = source.file.as_ref().map(|file| folder.join(file));
                let given = locations.iter().find(|l| l.source == source.id);
                let file = match given {
                    Some(given) if given.file.exists() => Some(given.file.clone()),
                    Some(given) => {
                        // A path and an identifier, never data of the user.
                        warn!(
                            source = %source.id,
                            file = %given.file.display(),
                            "source file kept by the session no longer exists"
                        );
                        missing_files.push(given.clone());
                        default_file.clone()
                    }
                    None => default_file.clone(),
                };
                let left_out = left_out == Some(source.id.as_str());
                load_source(
                    &mut document,
                    &model,
                    source,
                    target,
                    file,
                    default_file,
                    left_out,
                )
            })
            .collect();
        let model_imports = (app.model_imports.iter())
            .zip(import_targets)
            .map(|(checked, target)| ModelImportsState::new(checked, target))
            .collect();
        let mut context = AppContext {
            file: Arc::new(file),
            app_file: path.to_owned(),
            app,
            icons: icons.into(),
            document,
            model,
            folder: folder.to_owned(),
            new: false,
            model_reads: model_reads.into(),
            sources,
            model_imports,
            import_links: None,
            missing_files,
        };
        // Once the sources read from a file are read: the models that they import.
        context.refresh_model_imports();
        context.document.set_resolve_on_edit(true);
        // Counted, never cited: the identifiers are values of the data.
        let unresolved = context.document.resolve_links();
        info!(
            app = %context.app.id,
            sources = context.app.sources.len(),
            icons = context.icons.len(),
            unresolved,
            "application opened"
        );
        // Once every link is resolved: the names they write.
        for index in 0..context.sources.len() {
            context.record_link_names(index);
        }
        Ok(context)
    }

    /// The application, as checked against its model.
    pub fn app(&self) -> &CheckedApp {
        &self.app
    }

    /// The icons, read from their files when the application opened, in the order of
    /// `icons`: the [`IconId`](ortelia_config::IconId) of a presentation is an index here.
    pub fn icons(&self) -> &[LoadedIcon] {
        &self.icons
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn document_mut(&mut self) -> &mut Document {
        &mut self.document
    }

    /// The `app.json` of the application, which the design mode edits.
    pub fn app_file(&self) -> &Path {
        &self.app_file
    }

    /// The folder of `app.json`.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The file of the root model of the application, which the design mode edits; `None` for a
    /// model built into Ortelia (`ortelia:metamodel`, or a file of the application of design).
    pub fn model_file(&self) -> Option<PathBuf> {
        root_model_file(&self.folder, &self.file.model.as_ref()?.file)
    }

    /// `true` if a model file no longer holds the text read at the opening, or cannot be read:
    /// changed outside Ortelia, or written by the window of design.
    pub fn model_files_changed(&self) -> bool {
        self.model_reads.iter().any(|read| {
            read_model_file(&self.folder, read.importer.as_deref(), &read.import)
                .map_or(true, |now| text_hash(&now.text) != read.text)
        })
    }

    /// `true` if `path` is a file that the application reads: its `app.json`, a file of its model or
    /// of those that a source loads, the file of a source, the one declared included.
    pub(crate) fn is_own_file(&self, path: &Path) -> bool {
        let model = self.model_paths();
        let sources = (self.sources.iter())
            .flat_map(|source| [&source.location, &source.default_file])
            .flatten();
        let imported = (self.model_imports.iter()).flat_map(|state| &state.entries);
        (std::iter::once(&self.app_file).chain(sources).chain(&model))
            .map(PathBuf::as_path)
            .chain(imported.map(|entry| Path::new(&entry.key)))
            .any(|own| same_file(path, own))
    }

    /// The files that its model imports now, from file to file, that of the model included: read
    /// again, for the design mode may have changed them since the opening.
    fn model_paths(&self) -> Vec<PathBuf> {
        let Some(section) = &self.file.model else {
            return Vec::new();
        };
        let mut paths = Vec::new();
        let mut read = |importer: Option<&str>, import: &str| {
            paths.push(model_path(&self.folder, importer, import));
            read_model_file(&self.folder, importer, import).map_err(|(_, error)| read_error(&error))
        };
        ImportGraph::walk(None, &[Some(&section.file)], &mut read);
        paths
    }

    /// The sources, in the order of `app.json`.
    pub fn sources(&self) -> &[SourceState] {
        &self.sources
    }

    /// The files given for the sources at the opening that did not exist (see
    /// [`Self::open_with`]): their source was read from its `file`, or started empty without
    /// one.
    pub fn missing_files(&self) -> &[SourceLocation] {
        &self.missing_files
    }

    /// The folder of the file of the source that holds `obj`, from which the paths written in
    /// `obj` start: that of the nearest source, when a source fills a branch inside that of
    /// another. `None` outside the branch of any source, for a source without file, and for a
    /// model imported.
    pub fn folder_of(&self, obj: ObjectId) -> Option<&Path> {
        self.folder_in(self.branch_of(obj))
    }

    /// The same for the objects of the branch `target`, even empty.
    pub fn folder_in(&self, target: Target) -> Option<&Path> {
        let imported = |target| (self.model_imports.iter()).any(|state| state.target == target);
        let source = (self.branches(target))
            .take_while(|&target| !imported(target))
            .find_map(|target| self.source_of(target))?;
        self.sources[source].location.as_deref()?.parent()
    }

    /// The branch `target`, then those that hold it, up to the root.
    fn branches(&self, target: Target) -> impl Iterator<Item = Target> + '_ {
        std::iter::successors(Some(target), |&target| match target {
            Target::Reference { parent, .. } => Some(self.branch_of(parent)),
            Target::Root => None,
        })
    }

    /// The index of the source that fills the branch `target`.
    fn source_of(&self, target: Target) -> Option<usize> {
        (self.sources.iter()).position(|source| source.target == target)
    }

    /// The branch that holds `obj` directly.
    fn branch_of(&self, obj: ObjectId) -> Target {
        match self.document.store().container(obj) {
            Some((parent, reference)) => Target::Reference { parent, reference },
            None => Target::Root,
        }
    }

    /// `true` if `obj` is in the branch of a source in read-only mode: it cannot be changed,
    /// nor deleted, nor receive a new object.
    pub fn is_read_only(&self, obj: ObjectId) -> bool {
        let store = self.document.store();
        self.read_only_targets()
            .any(|target| in_branch(store, obj, target))
    }

    /// The branches whose objects cannot be changed: those of the sources in read-only mode,
    /// and those of the imported models.
    fn read_only_targets(&self) -> impl Iterator<Item = Target> + '_ {
        let files = (self.sources.iter())
            .filter(|source| source.read_only)
            .map(|source| source.target);
        files.chain(self.model_imports.iter().map(|state| state.target))
    }

    /// `true` if an object can be created in `reference` of `parent`: neither is in, nor is, the
    /// branch of a source in read-only mode.
    pub fn can_create_in(&self, parent: ObjectId, reference: RefId) -> bool {
        !self.is_read_only(parent)
            && !self
                .read_only_targets()
                .any(|target| target == Target::Reference { parent, reference })
    }

    /// `true` if `obj` can be deleted, as far as the sources go: it is not in the branch of a
    /// source in read-only mode, does not hold such a branch, and is not the object of a source
    /// whose branch is a single reference (the source would be left without its object). The
    /// root is not refused here. Cheap: the toolbar asks it for each object selected, at each
    /// frame; without a source in read-only mode, only the container of `obj` is read.
    pub fn can_delete(&self, obj: ObjectId) -> bool {
        !self.is_single_source_head(obj) && !self.is_read_only(obj) && !self.holds_read_only(obj)
    }

    /// `true` if `obj` holds the branch of a source in read-only mode: it is the parent of the
    /// branch, or one of its ancestors. Deleting it would delete the branch.
    fn holds_read_only(&self, obj: ObjectId) -> bool {
        let store = self.document.store();
        self.read_only_targets().any(|target| match target {
            Target::Reference { parent, .. } => parent == obj || in_subtree(store, parent, obj),
            Target::Root => false,
        })
    }

    /// Whether the object that holds the branch of the source of index `index` is alive: always
    /// for the root. A branch emptied by the deletion of its holder cannot be filled again.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn holder_alive(&self, index: usize) -> bool {
        holder_is_alive(self.document.store(), self.sources[index].target)
    }

    /// The index of the source whose branch holds `obj`: the first target met walking up its
    /// containers, else the source at the root. The cost is the depth of `obj` times the
    /// number of sources.
    pub fn branch_source(&self, obj: ObjectId) -> Option<usize> {
        (self.branches(self.branch_of(obj))).find_map(|target| self.source_of(target))
    }

    /// `true` if `obj` is the object of a source whose branch is a single reference: deleting
    /// it would leave the source without its object.
    fn is_single_source_head(&self, obj: ObjectId) -> bool {
        let store = self.document.store();
        let Some((container, held_by)) = store.container(obj) else {
            return false;
        };
        !store.model().reference(held_by).is_many()
            && self.sources.iter().any(|source| {
                source.target
                    == Target::Reference {
                        parent: container,
                        reference: held_by,
                    }
            })
    }

    /// The warnings of the check of `app.json`: odd but harmless, like a label whose
    /// element the model does not have.
    pub fn warnings(&self) -> &[Located<ConfigWarning>] {
        &self.app.warnings
    }

    /// The indexes of the loaded sources whose branch changed since it was read or last
    /// written, in the order of `app.json`. A source that failed is never one of them: its file
    /// was not read, and writing it would replace it.
    ///
    /// The cost is that of the transactions since the last write of each source, each change
    /// tested by going up the containers of its object (the depth of the model); a change of
    /// identifier walks, in addition, the other branches for the links to its object (only in a
    /// model with non-containment references, where the identifiers are changed by hand).
    pub fn modified_sources(&self) -> Vec<usize> {
        (0..self.sources.len())
            .filter(|&index| self.is_source_modified(index))
            .collect()
    }

    /// Whether the source of index `index` is loaded, not in read-only mode, and its branch
    /// changed since it was read, emptied or last written: see [`Self::modified_sources`].
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn is_source_modified(&self, index: usize) -> bool {
        self.is_source_modified_since(index, 0)
    }

    /// Whether the source of index `index` is modified, as [`Self::is_source_modified`], knowing
    /// that it was not at revision `checked`: see [`Self::is_source_edited_since`].
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn is_source_modified_since(&self, index: usize, checked: u64) -> bool {
        self.is_source_rewritten(index) || self.is_source_edited_since(index, checked)
    }

    /// Whether the user modified the source of index `index`, the changes that the conversions
    /// of the data to another model made apart, knowing that it was not at revision
    /// `checked`: only the transactions after `checked` are tested. (A later resolution can
    /// only spare a change, never make it touch the branch: an older transaction found not to
    /// touch it still does not.) The presentation calls it at each revision for the sources not
    /// yet modified, at the cost of the new transactions only.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn is_source_edited_since(&self, index: usize, checked: u64) -> bool {
        let store = self.document.store();
        let source = &self.sources[index];
        !source.read_only
            && match source.status {
                SourceStatus::Loaded {
                    saved_at,
                    holder_alive,
                    ref link_names,
                    ref history,
                    ..
                } => {
                    let transactions = self.document.changes_since(saved_at.max(checked));
                    history.edited
                        || (holder_alive && !holder_is_alive(store, source.target))
                        || transactions.iter().enumerate().any(|(index, transaction)| {
                            // The links made by the resolutions of this transaction and of the
                            // later ones: their files hold the identifier of their target
                            // already, which a renaming in this transaction gave it.
                            let resolved_since = |holder: ObjectId, target: ObjectId| {
                                transactions[index..]
                                    .iter()
                                    .any(|t| t.resolved.contains(&(holder, target)))
                            };
                            transaction.changes.iter().any(|change| {
                                touches(store, change, source.target, &resolved_since)
                            })
                        })
                        // A homonym created or deleted, a container renamed: the links of the
                        // branch may write other names, the branch unchanged. Found again only
                        // after a transaction that touches the names.
                        || (store.model().has_links()
                            && transactions
                                .iter()
                                .any(|t| t.changes.iter().any(|c| touches_names(store, c)))
                            && branch_link_names(store, source.target)
                                != *link_names)
                }
                SourceStatus::Failed(_) => false,
            }
    }

    /// Writes the source of index `index` to its location, through a temporary file renamed
    /// afterwards, and returns the number of objects written. Its branch is then saved at the
    /// current revision. Its data are written as they are, valid or not: the validation goes on
    /// reporting their problems. On failure, the file is unchanged and the source stays
    /// modified. A source in read-only mode is never written: nothing happens, and 0 is
    /// returned.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source, or if the source has no location: the caller writes
    /// such a source by [`Self::save_source_as`].
    pub fn save(&mut self, index: usize) -> Result<usize, SaveError> {
        if self.sources[index].read_only {
            // Never written: its file stays as it was read.
            return Ok(0);
        }
        let path = self.sources[index]
            .location
            .clone()
            .expect("a source saved in place has a location");
        self.save_at(index, path, "source saved")
    }

    /// Writes the source of index `index` to `path`, as [`Self::save`] does, and makes `path`
    /// its location. On failure, nothing changes: its file, its location and its state stay.
    /// A source in read-only mode is never written: nothing happens, and 0 is returned.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn save_source_as(&mut self, index: usize, path: &Path) -> Result<usize, SaveError> {
        if self.sources[index].read_only {
            return Ok(0);
        }
        self.save_at(index, path.to_owned(), "source saved as")
    }

    /// Writes the source of index `index` to `path`, then makes `path` its location and saves
    /// its branch at the current revision; `event` is the message of the log.
    fn save_at(&mut self, index: usize, path: PathBuf, event: &str) -> Result<usize, SaveError> {
        let id = &self.sources[index].id;
        // The first writing of a file to create: one that appeared meanwhile is not replaced.
        let create = self.sources[index].to_create
            && self.sources[index].location.as_deref() == Some(path.as_path());
        let written = if create {
            create_with(&path, || self.write_source(index, &path))
        } else {
            self.write_source(index, &path)
        };
        let count = match written {
            Ok(count) => count,
            Err(error) => {
                // The `Display` of an error of the system: never a value of the data.
                warn!(source = %id, file = %path.display(), "source not saved: {error}");
                return Err(SaveError {
                    file: path,
                    cause: SaveCause::of(&error),
                });
            }
        };
        info!(source = %id, file = %path.display(), objects = count, "{event}");
        let revision = self.document.revision();
        let alive = holder_is_alive(self.document.store(), self.sources[index].target);
        let source = &mut self.sources[index];
        source.location = Some(path);
        source.to_create = false;
        if let SourceStatus::Loaded {
            saved_at,
            holder_alive,
            history,
            ..
        } = &mut source.status
        {
            *saved_at = revision;
            *holder_alive = alive;
            // Its file now has the form of the current model.
            *history = SourceHistory::default();
        }
        self.record_link_names(index);
        // A new location: the imports of a model are relative to its file. Once the names
        // written are recorded: a model loaded now may make the file need writing again.
        self.refresh_model_imports();
        Ok(count)
    }

    /// Records the names that the links of the branch of the source of index `index` write
    /// now: at the reading, the emptying or the writing of the source. Nothing in a model
    /// without non-containment references, or for a source in read-only mode, never modified.
    fn record_link_names(&mut self, index: usize) {
        let store = self.document.store();
        let source = &self.sources[index];
        if !store.model().has_links() || source.read_only {
            return;
        }
        let names = branch_link_names(store, source.target);
        if let SourceStatus::Loaded { link_names, .. } = &mut self.sources[index].status {
            *link_names = names;
        }
    }

    /// Empties the branch of the source of index `index`, in one transaction (see
    /// [`Edit::reset`](ortelia_model::document::Edit::reset): a list is left empty, a single
    /// reference or the root get a new object with its default values). The source then has no
    /// location, is loaded, and is not modified.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    /// If the object that holds its branch was deleted (the caller checks it first): a branch
    /// emptied by the deletion of its holder cannot be filled again.
    pub fn reset_source(&mut self, index: usize) {
        let target = self.sources[index].target;
        self.document.edit().reset(target);
        info!(source = %self.sources[index].id, "source emptied");
        self.source_filled(index, None, false);
    }

    /// Reads the file `path` into the branch of the source of index `index`: the file is read
    /// apart, then, if the reading succeeds, replaces the content of the branch in one
    /// transaction, and becomes the location of the source, loaded and not modified. Returns the
    /// number of objects read. On failure, nothing changes: neither the branch, nor the location,
    /// nor the state of the source.
    ///
    /// The references of the other branches to the old objects become unresolved, then are
    /// resolved again at the end of the transaction, to the new objects of the same identifiers.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    /// If the object that holds its branch was deleted (the caller checks it first): a branch
    /// emptied by the deletion of its holder cannot be filled again.
    pub fn load_source_from(&mut self, index: usize, path: &Path) -> Result<usize, SourceError> {
        let target = self.sources[index].target;
        let checked = &self.app.sources[index];
        let id = &self.sources[index].id;
        match read_and_integrate(&mut self.document, &self.model, path, checked, target) {
            Ok((objects, _)) => {
                info!(source = %id, file = %path.display(), objects, "source opened");
                self.source_filled(index, Some(path.to_owned()), false);
                Ok(objects)
            }
            Err(error) => {
                // The `Display` form of the errors, which never holds a value of the data.
                warn!(source = %id, file = %path.display(), "source not opened: {error}");
                Err(error)
            }
        }
    }

    /// Reads again the location of the source of index `index`, as [`Self::load_source_from`]
    /// does.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source, or if the source has no location.
    /// If the object that holds its branch was deleted (the caller checks it first): a branch
    /// emptied by the deletion of its holder cannot be filled again.
    pub fn reload_source(&mut self, index: usize) -> Result<usize, SourceError> {
        let path = self.sources[index]
            .location
            .clone()
            .expect("a source reloaded has a location");
        self.load_source_from(index, &path)
    }

    /// Writes the branch of the source of index `index` to the file `path`, as [`Self::save`]
    /// does, and returns the number of objects written; nothing else changes (the measures write
    /// into a temporary folder). The objects of the branch: the root, or the children of the
    /// reference of the target, or none when the object that holds this reference was deleted.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn write_source(&self, index: usize, path: &Path) -> io::Result<usize> {
        let shape = self.app.sources[index].target.shape;
        let store = self.document.store();
        let root = [self.document.root()];
        let objects: &[ObjectId] = match self.sources[index].target {
            Target::Root => &root,
            Target::Reference { parent, reference } if store.is_alive(parent) => {
                store.children(parent, reference)
            }
            // Deleted with the object that holds it: the branch is empty.
            Target::Reference { .. } => &[],
        };
        let mut count = 0;
        write_atomically(path, |writer| {
            count = write_json(writer, store, shape, objects)?;
            Ok(())
        })?;
        Ok(count)
    }
}

/// `true` if the object that holds the branch `target` is alive: always for the root.
fn holder_is_alive(store: &Store, target: Target) -> bool {
    match target {
        Target::Root => true,
        Target::Reference { parent, .. } => store.is_alive(parent),
    }
}

/// `true` if `change` touches the branch `target`: an object of the branch changed, created or
/// deleted, or the branch replaced (itself, or with what holds it).
fn touches(
    store: &Store,
    change: &Change,
    target: Target,
    resolved_since: &dyn Fn(ObjectId, ObjectId) -> bool,
) -> bool {
    match *change {
        Change::Set { obj, attr, .. } => {
            // A new identifier changes the files that designate the object by it (none without a
            // non-containment reference in the model: the branches are not walked).
            let identifier =
                store.model().has_links() && store.model().attribute(attr).is_identifier();
            if store.is_alive(obj) {
                // A link made by a resolution since holds the new identifier already.
                in_branch(store, obj, target)
                    || (identifier
                        && branch_has_link(store, target, |holder, link| {
                            link == LinkRef::Object(obj) && !resolved_since(holder, obj)
                        }))
            } else {
                // An object dead since: its deletion, recorded with its parent, alive, counts
                // instead. But its links became unresolved references that keep its new
                // identifier, which the files of their branches do not have yet: any branch with
                // an unresolved reference counts (written again, at worst, with the same text).
                identifier
                    && branch_has_link(store, target, |_, link| {
                        matches!(link, LinkRef::Unresolved(_))
                    })
            }
        }
        // No identifier changes: only the branch of the object. An object dead since counts by
        // its deletion, as for `Set`.
        Change::Linked { obj, .. }
        | Change::Unlinked { obj, .. }
        | Change::LinkAdded { obj, .. } => store.is_alive(obj) && in_branch(store, obj, target),
        Change::Created {
            parent, reference, ..
        }
        | Change::Deleted {
            parent, reference, ..
        }
        | Change::Appended {
            parent, reference, ..
        } => holds(store, parent, reference, target),
        // The branch that the object left, and the one where it is.
        Change::Moved { from, to, .. } => [from, to]
            .iter()
            .any(|place| holds(store, place.parent, place.reference, target)),
        Change::Replaced {
            target: replaced, ..
        } => match replaced {
            // The whole document replaced: every branch with it.
            Target::Root => true,
            Target::Reference { parent, reference } => holds(store, parent, reference, target),
        },
    }
}

/// `true` if `change` may change the full name of an object that a non-containment reference
/// can designate, or make a name ambiguous: a new identifier, an object created or deleted, a
/// branch replaced. A superset of the changes that touch the names, cheap to test.
fn touches_names(store: &Store, change: &Change) -> bool {
    match *change {
        Change::Set { attr, .. } => store.model().attribute(attr).is_identifier(),
        Change::Created { .. }
        | Change::Deleted { .. }
        | Change::Replaced { .. }
        | Change::Appended { .. }
        | Change::Moved { .. } => true,
        Change::Linked { .. } | Change::Unlinked { .. } | Change::LinkAdded { .. } => false,
    }
}

/// The objects of the branch `target`: the root, or the children of the reference of the
/// target (none when the object that holds it was deleted).
fn branch_heads(store: &Store, target: Target) -> Vec<ObjectId> {
    match target {
        Target::Root => store.root().into_iter().collect(),
        Target::Reference { parent, reference } if store.is_alive(parent) => {
            store.children(parent, reference).to_vec()
        }
        Target::Reference { .. } => Vec::new(),
    }
}

/// The non-containment references of the objects of the branch `target`, with their holders:
/// in the order of the branch (a depth-first walk), then of the references of each object.
fn branch_references(store: &Store, target: Target) -> impl Iterator<Item = (ObjectId, RefId)> {
    let model = store.model();
    branch_heads(store, target)
        .into_iter()
        .flat_map(|head| store.descendants(head))
        .flat_map(move |holder| {
            model
                .class(store.class_of(holder))
                .references()
                .iter()
                .filter(|reference| !reference.is_containment())
                .map(move |reference| (holder, reference.id()))
        })
}

/// The names that the links of the branch `target` write, in order: what its file holds of
/// them.
fn branch_link_names(store: &Store, target: Target) -> Vec<String> {
    branch_references(store, target)
        .flat_map(|(holder, reference)| store.link_names(holder, reference))
        .map(|name| name.into_owned())
        .collect()
}

/// `true` if the reference `reference` of `parent` is the branch `target` or lies within it.
fn holds(store: &Store, parent: ObjectId, reference: RefId, target: Target) -> bool {
    target == Target::Reference { parent, reference }
        || (store.is_alive(parent) && in_branch(store, parent, target))
}

/// `true` if an object of the branch `target` has a link for which `wanted` is true: walks the
/// whole branch, so only called for a change of identifier.
fn branch_has_link(
    store: &Store,
    target: Target,
    wanted: impl Fn(ObjectId, LinkRef<'_>) -> bool,
) -> bool {
    branch_references(store, target).any(|(holder, reference)| {
        store
            .links(holder, reference)
            .into_iter()
            .any(|link| wanted(holder, link))
    })
}

/// `true` if `obj` is a descendant of `ancestor`, `ancestor` excluded.
fn in_subtree(store: &Store, obj: ObjectId, ancestor: ObjectId) -> bool {
    let mut current = obj;
    while let Some((container, _)) = store.container(current) {
        if container == ancestor {
            return true;
        }
        current = container;
    }
    false
}

/// `true` if `obj` is in the branch `target`: going up its containers reaches it.
fn in_branch(store: &Store, obj: ObjectId, target: Target) -> bool {
    let Target::Reference { parent, reference } = target else {
        // The branch of the root holds every object.
        return true;
    };
    let mut current = obj;
    while let Some((container, held_by)) = store.container(current) {
        if container == parent && held_by == reference {
            return true;
        }
        current = container;
    }
    false
}

/// The path of the model file that `importer` imports as `import` (see [`read_model_file`]).
fn model_path(folder: &Path, importer: Option<&str>, import: &str) -> PathBuf {
    let base = match importer {
        Some(importer) => Path::new(importer).parent().unwrap_or(Path::new("")),
        None => folder,
    };
    base.join(import)
}

/// Reads the model file that `importer` (the name of a file read before, the path as the user
/// wrote it; `None` for the root, cited by `app.json` in `folder`) imports as `import`. Its key is its
/// canonical path, so that two paths to the same file designate it once; its name is the path
/// joined, as the user wrote it. A failure gives the path tried and the error of the system.
fn read_model_file(
    folder: &Path,
    importer: Option<&str>,
    import: &str,
) -> Result<ReadFile, (PathBuf, std::io::Error)> {
    let path = model_path(folder, importer, import);
    let key = model_file_key(&path).map_err(|error| (path.clone(), error))?;
    let text = builtin::read_to_string(&path).map_err(|error| (path.clone(), error))?;
    Ok(ReadFile {
        key,
        name: path.display().to_string(),
        text,
    })
}

/// The key of the model file `path`, which identifies it among the files the imports reach:
/// its canonical path. A file reached by two paths has one key. A built-in file (`ortelia:design/…`)
/// has its reserved name, with `/` between its segments.
fn model_file_key(path: &Path) -> std::io::Result<String> {
    if builtin::is_builtin(path) {
        builtin::read(path)?;
        return Ok(path.to_string_lossy().replace('\\', "/"));
    }
    Ok(std::fs::canonicalize(path)?.to_string_lossy().into_owned())
}

/// The file of the root model `file` of an application whose `app.json` is in `folder`; `None`
/// for a reserved name or a file built into Ortelia.
pub fn root_model_file(folder: &Path, file: &str) -> Option<PathBuf> {
    let path = folder.join(file);
    (!file.starts_with(ortelia_model::metamodel::builtin::PREFIX) && !builtin::is_builtin(&path))
        .then_some(path)
}

/// The failure of the reader of the model files for the error of the system `error`.
fn read_error(error: &std::io::Error) -> ReadError {
    match error.kind() {
        std::io::ErrorKind::NotFound => ReadError::NotFound,
        kind => ReadError::Unreadable {
            kind,
            message: error.to_string(),
        },
    }
}

fn read_text(path: &Path) -> Result<String, OpenError> {
    builtin::read_to_string(path).map_err(|error| io_error(path.to_owned(), &error))
}

/// The error of the system `error` on the file `file`.
fn io_error(file: PathBuf, error: &std::io::Error) -> OpenError {
    OpenError::Io {
        file,
        kind: error.kind(),
        message: error.to_string(),
    }
}

/// Creates, in one transaction, the intermediate objects of `targets` that do not exist yet,
/// each of the declared type of its reference, and returns the branch of each target. Two
/// targets that share a beginning (`/a/b` and `/a/c`) share its objects. A target given with
/// the identifier of a deleted holder gets no object: that identifier holds its branch.
fn create_skeleton<'t>(
    document: &mut Document,
    targets: impl Iterator<Item = (&'t TargetPath, Option<ObjectId>)>,
) -> Vec<Target> {
    let mut edit = document.edit();
    targets
        .map(|(target, deleted)| {
            let Some((&last, intermediates)) = target.refs.split_last() else {
                return Target::Root;
            };
            if let Some(parent) = deleted {
                return Target::Reference {
                    parent,
                    reference: last,
                };
            }
            let mut parent: ObjectId = edit.root();
            for &reference in intermediates {
                // A single reference (checked): its child, if already created for another
                // target, or a new one.
                parent = match edit.store().children(parent, reference).first() {
                    Some(&child) => child,
                    None => {
                        let class = edit.store().model().reference(reference).target();
                        edit.create_child(parent, reference, Position::End, class)
                            .expect("an intermediate class was checked to be concrete")
                    }
                };
            }
            Target::Reference {
                parent,
                reference: last,
            }
        })
        .collect()
    // `edit` is dropped here: the skeleton is recorded as one transaction.
}

/// Reads a source from `file` and integrates it into its branch, in one transaction; without a
/// file, empties its branch (see [`AppContext::reset_source`]).
fn load_source(
    document: &mut Document,
    model: &Arc<Model>,
    source: &CheckedSource,
    target: Target,
    file: Option<PathBuf>,
    default_file: Option<PathBuf>,
    left_out: bool,
) -> SourceState {
    let status = match &file {
        None if left_out => SourceStatus::loaded(document.revision(), true),
        None => {
            document.edit().reset(target);
            info!(source = %source.id, "source started empty");
            SourceStatus::loaded(document.revision(), true)
        }
        Some(file) => match read_and_integrate(document, model, file, source, target) {
            Ok((objects, integrated_at)) => {
                info!(
                    source = %source.id,
                    file = %file.display(),
                    objects,
                    "source loaded"
                );
                SourceStatus::loaded(integrated_at, true)
            }
            Err(error) => {
                // The `Display` form of the errors, which never holds a value of the data.
                let errors = match &error {
                    SourceError::Data(failure) => failure.error_count,
                    _ => 1,
                };
                warn!(
                    source = %source.id,
                    file = %file.display(),
                    errors,
                    "source failed: {error}"
                );
                SourceStatus::Failed(error)
            }
        },
    };
    SourceState {
        id: source.id.clone(),
        location: file,
        default_file,
        to_create: false,
        target,
        read_only: source.read_only,
        status,
    }
}

/// What a source loaded gives: its number of objects, and the revision of its integration.
type Integrated = (usize, u64);

fn read_and_integrate(
    document: &mut Document,
    model: &Arc<Model>,
    file: &Path,
    source: &CheckedSource,
    target: Target,
) -> Result<Integrated, SourceError> {
    let reader = builtin::open(file).map_err(|error| SourceError::Io {
        file: file.to_owned(),
        kind: error.kind(),
        message: error.to_string(),
    })?;
    integrate(document, model, reader, source, target)
}

/// Reads the data of the source `source` from `reader`, and integrates them into its branch.
fn integrate(
    document: &mut Document,
    model: &Arc<Model>,
    reader: impl Read,
    source: &CheckedSource,
    target: Target,
) -> Result<Integrated, SourceError> {
    let base = source.target.data_path(model);
    let loaded =
        read_json(reader, model.clone(), source.target.shape, base).map_err(SourceError::Data)?;
    let objects = loaded.fragment.object_count();
    document
        .edit()
        .replace(target, loaded.fragment)
        .map_err(SourceError::Integrate)?;
    Ok((objects, document.revision()))
}

mod model_imports;
mod rebuild;
mod start;

#[cfg(test)]
pub(crate) mod tests;
