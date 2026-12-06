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
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::{AppFile, CheckedApp, CheckedSource, ConfigError, ConfigWarning};
use ortelia_model::builder::{
    Diagnostic, DiagnosticKind, LoadErrorKind, LoadFailure, MAX_REPORTED, PathSegment,
};
use ortelia_model::document::{Change, Document, IntegrateError, Target};
use ortelia_model::message::{ToUserMessage, UserMessage, file_line, io_message};
use ortelia_model::metamodel::{Model, ModelLoadError, NamedModelFile, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Position, Store, UnresolvedKind};
use tracing::{info, warn};

use crate::fs::write_atomically;
use crate::icons::{IconError, LoadedIcon, load_icons};
use crate::json::{read_json, write_json};

/// An open application.
#[derive(Debug)]
pub struct AppContext {
    app: CheckedApp,
    /// The icons, in the order of `app.icons`: an `IconId` is an index here.
    icons: Vec<LoadedIcon>,
    document: Document,
    sources: Vec<SourceState>,
}

/// A source of the application, and what became of it at the opening.
#[derive(Debug)]
pub struct SourceState {
    pub id: String,
    /// The data file, resolved from the folder of `app.json`.
    pub file: PathBuf,
    /// The branch of the document that the source fills.
    pub target: Target,
    /// Declared `"readOnly": true`: never written, never modified.
    pub read_only: bool,
    pub status: SourceStatus,
}

#[derive(Debug)]
pub enum SourceStatus {
    /// The source was read and integrated, at revision `integrated_at` of the document.
    Loaded {
        integrated_at: u64,
        /// The revision at which its branch was last written to its file, or read from it:
        /// the branch is modified if a later transaction touches it.
        saved_at: u64,
        /// `true` if the object that holds the branch was alive at that revision. When it dies
        /// afterwards (deleted with the branch), the source is modified: its file still holds
        /// the objects, and must be emptied.
        holder_alive: bool,
        /// The first diagnostics, and their total.
        diagnostics: Vec<Diagnostic>,
        diagnostic_count: usize,
    },
    Failed(SourceError),
}

/// Why a source could not be loaded.
#[derive(Debug)]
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

/// Why a source could not be written: an error of the system on its file or on the temporary
/// file beside it. The file of the source is then unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveError {
    pub file: PathBuf,
    pub kind: io::ErrorKind,
    /// The text of the system, for the log and for the kinds without a message of their own.
    pub message: String,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file.display(), self.message)
    }
}

impl std::error::Error for SaveError {}

impl ToUserMessage for SaveError {
    /// The same messages as an error of the system met while reading a source.
    fn user_message(&self) -> UserMessage {
        file_line(&self.file, io_message(self.kind, &self.message))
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
    /// A model file is malformed, or the model does not compile; the error names the file.
    Model(ModelLoadError),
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
            OpenError::Model(error) => write!(f, "{error}"),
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
            // The error of a model names its file.
            OpenError::Model(error) => vec![error.user_message()],
            OpenError::Icons(errors) => errors.iter().map(ToUserMessage::user_message).collect(),
        }
    }

    /// The lines of the error in English, for the log and the error output: one per error of
    /// `app.json`, else one.
    pub fn lines(&self) -> Vec<String> {
        match self {
            OpenError::App { file, errors } => errors
                .iter()
                .map(|error| format!("{}: {error}", file.display()))
                .collect(),
            OpenError::Icons(errors) => errors.iter().map(ToString::to_string).collect(),
            other => vec![other.to_string()],
        }
    }
}

impl std::error::Error for OpenError {}

impl AppContext {
    /// Opens the application of `app.json` at `path`.
    pub fn open(path: &Path) -> Result<AppContext, OpenError> {
        let app_error = |errors| OpenError::App {
            file: path.to_owned(),
            errors,
        };
        let app = AppFile::parse(&read_text(path)?).map_err(|e| app_error(vec![e]))?;
        // The files of `app.json` are relative to its folder.
        let folder = path.parent().unwrap_or(Path::new(""));
        let files = app
            .model
            .files
            .iter()
            .map(|file| {
                let path = folder.join(file);
                Ok(NamedModelFile {
                    text: read_text(&path)?,
                    name: path.display().to_string(),
                })
            })
            .collect::<Result<Vec<_>, OpenError>>()?;
        let model = Arc::new(Model::load(&files).map_err(OpenError::Model)?);
        let app = app.check(&model).map_err(app_error)?;
        for warning in &app.warnings {
            // Names of the configuration (label keys), never data of the user.
            warn!(file = %path.display(), "configuration: {warning}");
        }
        let icons = load_icons(folder, &app.icons).map_err(OpenError::Icons)?;

        let mut document =
            Document::new(model.clone(), app.root).expect("the root was checked to be concrete");
        let targets = create_skeleton(&mut document, &app);
        let mut sources: Vec<SourceState> = app
            .sources
            .iter()
            .zip(targets)
            .map(|(source, target)| load_source(&mut document, &model, folder, source, target))
            .collect();
        resolve_links(&mut document, &mut sources);
        info!(
            app = %app.id,
            sources = app.sources.len(),
            icons = icons.len(),
            "application opened"
        );
        Ok(AppContext {
            app,
            icons,
            document,
            sources,
        })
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

    /// The sources, in the order of `app.json`.
    pub fn sources(&self) -> &[SourceState] {
        &self.sources
    }

    /// `true` if `obj` is in the branch of a source in read-only mode: it cannot be changed,
    /// nor deleted, nor receive a new object.
    pub fn is_read_only(&self, obj: ObjectId) -> bool {
        let store = self.document.store();
        self.sources
            .iter()
            .any(|source| source.read_only && in_branch(store, obj, source.target))
    }

    /// `true` if an object can be created in `reference` of `parent`: neither is in, nor is, the
    /// branch of a source in read-only mode.
    pub fn can_create_in(&self, parent: ObjectId, reference: RefId) -> bool {
        !self.is_read_only(parent)
            && !self.sources.iter().any(|source| {
                source.read_only && source.target == Target::Reference { parent, reference }
            })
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
        self.sources.iter().any(|source| match source.target {
            Target::Reference { parent, .. } if source.read_only => {
                parent == obj || in_subtree(store, parent, obj)
            }
            _ => false,
        })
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

    /// The warnings of the check of `app.json`: odd but harmless, like a label key that names
    /// nothing of the model.
    pub fn warnings(&self) -> &[ConfigWarning] {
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
        let store = self.document.store();
        self.sources
            .iter()
            .enumerate()
            .filter(|(_, source)| !source.read_only)
            .filter(|(_, source)| match source.status {
                SourceStatus::Loaded {
                    saved_at,
                    holder_alive,
                    ..
                } => {
                    (holder_alive && !holder_is_alive(store, source.target))
                        || self
                            .document
                            .changes_since(saved_at)
                            .iter()
                            .flat_map(|transaction| &transaction.changes)
                            .any(|change| touches(store, change, source.target))
                }
                SourceStatus::Failed(_) => false,
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// Writes the source of index `index` to its file, through a temporary file renamed
    /// afterwards, and returns the number of objects written. Its branch is then saved at the
    /// current revision. Its diagnostics stay: missing required attributes, still missing in the
    /// file written. On failure, the file is unchanged and the source stays modified. A source in
    /// read-only mode is never written: nothing happens, and 0 is returned.
    ///
    /// # Panics
    ///
    /// If `index` is not that of a source.
    pub fn save(&mut self, index: usize) -> Result<usize, SaveError> {
        let source = &self.sources[index];
        if source.read_only {
            // Never written: its file stays as it was read.
            return Ok(0);
        }
        let result = self.write_source(index, &source.file);
        let count = match result {
            Ok(count) => count,
            Err(error) => {
                // The `Display` of an error of the system: never a value of the data.
                warn!(
                    source = %source.id,
                    file = %source.file.display(),
                    "source not saved: {error}"
                );
                return Err(SaveError {
                    file: source.file.clone(),
                    kind: error.kind(),
                    message: error.to_string(),
                });
            }
        };
        info!(
            source = %source.id,
            file = %source.file.display(),
            objects = count,
            "source saved"
        );
        let revision = self.document.revision();
        let alive = holder_is_alive(self.document.store(), self.sources[index].target);
        if let SourceStatus::Loaded {
            saved_at,
            holder_alive,
            ..
        } = &mut self.sources[index].status
        {
            *saved_at = revision;
            *holder_alive = alive;
        }
        Ok(count)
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
fn touches(store: &Store, change: &Change, target: Target) -> bool {
    match *change {
        Change::Set { obj, attr, .. } => {
            // A new identifier changes the files that designate the object by it (none without a
            // non-containment reference in the model: the branches are not walked).
            let identifier =
                store.model().has_links() && store.model().attribute(attr).is_identifier();
            if store.is_alive(obj) {
                in_branch(store, obj, target)
                    || (identifier && branch_has_link(store, target, |l| l == LinkRef::Object(obj)))
            } else {
                // An object dead since: its deletion, recorded with its parent, alive, counts
                // instead. But its links became unresolved references that keep its new
                // identifier, which the files of their branches do not have yet: any branch with
                // an unresolved reference counts (written again, at worst, with the same text).
                identifier
                    && branch_has_link(store, target, |l| matches!(l, LinkRef::Unresolved(_)))
            }
        }
        // No identifier changes: only the branch of the object. An object dead since counts by
        // its deletion, as for `Set`.
        Change::Linked { obj, .. } | Change::Unlinked { obj, .. } => {
            store.is_alive(obj) && in_branch(store, obj, target)
        }
        Change::Created {
            parent, reference, ..
        }
        | Change::Deleted {
            parent, reference, ..
        } => holds(store, parent, reference, target),
        Change::Replaced {
            target: replaced, ..
        } => match replaced {
            // The whole document replaced: every branch with it.
            Target::Root => true,
            Target::Reference { parent, reference } => holds(store, parent, reference, target),
        },
    }
}

/// `true` if the reference `reference` of `parent` is the branch `target` or lies within it.
fn holds(store: &Store, parent: ObjectId, reference: RefId, target: Target) -> bool {
    target == Target::Reference { parent, reference }
        || (store.is_alive(parent) && in_branch(store, parent, target))
}

/// Resolves the non-containment references of the document, once every source is read, and
/// files each one left unresolved among the diagnostics of the source that holds it: the source
/// whose branch holds the object, a branch of a reference rather than the root.
fn resolve_links(document: &mut Document, sources: &mut [SourceState]) {
    let unresolved = document.resolve_links();
    if unresolved.is_empty() {
        return;
    }
    let store = document.store();
    let model = store.model();
    let mut counts = vec![0usize; sources.len()];
    for link in unresolved {
        let holder = sources
            .iter()
            .enumerate()
            .filter(|(_, source)| matches!(source.status, SourceStatus::Loaded { .. }))
            .filter(|(_, source)| in_branch(store, link.obj, source.target))
            .max_by_key(|(_, source)| matches!(source.target, Target::Reference { .. }))
            .map(|(index, _)| index);
        let Some(index) = holder else { continue };
        let SourceStatus::Loaded {
            diagnostics,
            diagnostic_count,
            ..
        } = &mut sources[index].status
        else {
            continue;
        };
        // The path only for the diagnostics kept: it scans the lists of the containers.
        if diagnostics.len() < MAX_REPORTED {
            let reference = model.reference(link.reference);
            let mut path = store.data_path(link.obj);
            path.0.push(PathSegment::Name(reference.name().to_owned()));
            if reference.is_many() {
                path.0.push(PathSegment::Index(link.position));
            }
            let target = model.class(reference.target()).name().to_owned();
            let identifier = link.identifier;
            let kind = match link.kind {
                UnresolvedKind::NotFound => {
                    DiagnosticKind::UnresolvedReference { target, identifier }
                }
                UnresolvedKind::Ambiguous => {
                    DiagnosticKind::AmbiguousReference { target, identifier }
                }
            };
            diagnostics.push(Diagnostic { path, kind });
        }
        *diagnostic_count += 1;
        counts[index] += 1;
    }
    for (source, count) in sources.iter().zip(counts) {
        if count > 0 {
            // A count, never the identifiers: they are values of the data.
            info!(source = %source.id, unresolved = count, "references not resolved");
        }
    }
}

/// `true` if an object of the branch `target` has a link for which `wanted` is true: walks the
/// whole branch, so only called for a change of identifier.
fn branch_has_link(store: &Store, target: Target, wanted: impl Fn(LinkRef<'_>) -> bool) -> bool {
    let heads: Vec<ObjectId> = match target {
        Target::Root => store.root().into_iter().collect(),
        Target::Reference { parent, reference } => store.children(parent, reference).to_vec(),
    };
    let model = store.model();
    heads
        .into_iter()
        .flat_map(|head| store.descendants(head))
        .any(|holder| {
            model
                .class(store.class_of(holder))
                .references()
                .iter()
                .filter(|reference| !reference.is_containment())
                .any(|reference| store.links(holder, reference.id()).into_iter().any(&wanted))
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

fn read_text(path: &Path) -> Result<String, OpenError> {
    std::fs::read_to_string(path).map_err(|error| OpenError::Io {
        file: path.to_owned(),
        kind: error.kind(),
        message: error.to_string(),
    })
}

/// Creates, in one transaction, the intermediate objects of the targets, each of the declared
/// type of its reference, and returns the branch of each source. Two targets that share a
/// beginning (`/a/b` and `/a/c`) share its objects.
fn create_skeleton(document: &mut Document, app: &CheckedApp) -> Vec<Target> {
    let mut edit = document.edit();
    let root = edit.root();
    app.sources
        .iter()
        .map(|source| {
            let Some((&last, intermediates)) = source.target.refs.split_last() else {
                return Target::Root;
            };
            let mut parent: ObjectId = root;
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

/// Reads a source and integrates it into its branch, in one transaction.
fn load_source(
    document: &mut Document,
    model: &Arc<Model>,
    folder: &Path,
    source: &CheckedSource,
    target: Target,
) -> SourceState {
    let file = folder.join(&source.file);
    let status = match read_and_integrate(document, model, &file, source, target) {
        Ok((objects, integrated_at, diagnostics, diagnostic_count)) => {
            info!(
                source = %source.id,
                file = %file.display(),
                objects,
                diagnostics = diagnostic_count,
                "source loaded"
            );
            SourceStatus::Loaded {
                integrated_at,
                saved_at: integrated_at,
                holder_alive: true,
                diagnostics,
                diagnostic_count,
            }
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
    };
    SourceState {
        id: source.id.clone(),
        file,
        target,
        read_only: source.read_only,
        status,
    }
}

/// What a source loaded gives: its number of objects, the revision of its integration, and its
/// diagnostics with their total.
type Integrated = (usize, u64, Vec<Diagnostic>, usize);

fn read_and_integrate(
    document: &mut Document,
    model: &Arc<Model>,
    file: &Path,
    source: &CheckedSource,
    target: Target,
) -> Result<Integrated, SourceError> {
    let reader = File::open(file).map_err(|error| SourceError::Io {
        file: file.to_owned(),
        kind: error.kind(),
        message: error.to_string(),
    })?;
    let base = source.target.data_path(model);
    let loaded =
        read_json(reader, model.clone(), source.target.shape, base).map_err(SourceError::Data)?;
    let objects = loaded.fragment.object_count();
    document
        .edit()
        .replace(target, loaded.fragment)
        .map_err(SourceError::Integrate)?;
    Ok((
        objects,
        document.revision(),
        loaded.diagnostics,
        loaded.diagnostic_count,
    ))
}

#[cfg(test)]
mod tests;
