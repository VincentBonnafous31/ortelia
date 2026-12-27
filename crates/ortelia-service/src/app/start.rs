//! Applications without a file, or whose files have errors: the application of a folder without
//! `app.json`, and the files given to the application of design to begin or to repair one
//! (design D264, D265 and D268 of the new application).

use std::fs;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::{APP_FORMAT_VERSION, AppFile};
use ortelia_model::document::Document;
use ortelia_model::metamodel::{MODEL_FORMAT_VERSION, Model};
use serde::Deserialize;
use tracing::info;

use super::{AppContext, SourceStatus, root_model_file};
use crate::fs::real_path;

/// The name of an application whose folder has none: the root of a disk.
const UNNAMED: &str = "application";

/// A file that the application of design edits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesignFile {
    /// Read at the opening; missing, it is an error: a file that disappeared never becomes an
    /// empty one.
    Existing(PathBuf),
    /// Created by the first saving. Until then the source holds `content`, the text of the file
    /// to be, or a new object with its default values.
    ToCreate {
        path: PathBuf,
        content: Option<String>,
    },
}

/// The files that the application of design edits together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignFiles {
    pub model: DesignFile,
    pub configuration: DesignFile,
}

impl AppContext {
    /// The application of `app_file`, a file that does not exist yet, or cannot be opened: named
    /// after its folder, of the only language `language`, without model nor content. No file is
    /// read nor written. `new`: the file does not exist, and the design mode may create it.
    pub fn empty(app_file: &Path, language: &str, new: bool) -> AppContext {
        let folder = app_file.parent().unwrap_or(Path::new("")).to_owned();
        let file = AppFile::parse(&start_text(&folder, language, None))
            .expect("the configuration of a new application is valid");
        let model = Arc::new(Model::empty());
        let app = (file.check(&model)).expect("a configuration without content is valid");
        info!(folder = %folder.display(), new, "empty application opened");
        AppContext {
            file: Arc::new(file),
            app_file: app_file.to_owned(),
            app,
            icons: Vec::new().into(),
            document: Document::without_root(Arc::clone(&model)),
            model,
            folder,
            new,
            model_reads: Vec::new().into(),
            sources: Vec::new(),
            model_imports: Vec::new(),
            import_links: None,
            missing_files: Vec::new(),
        }
    }

    /// The files that the design mode edits; `None` if the root model is built into Ortelia,
    /// which cannot be edited. A model that `app.json` does not declare is to be created, under
    /// the name of the folder, unless it exists. The files of a new application are to be
    /// created as long as they do not exist.
    pub fn design_files(&self) -> Option<DesignFiles> {
        // Once `app.json` is written, a model that it cites was too.
        let to_create = self.new && !self.app_file.exists();
        let configuration = if to_create {
            let language = self.app.languages.first().map_or("en", String::as_str);
            DesignFile::ToCreate {
                path: self.app_file.clone(),
                content: Some(start_text(
                    &self.folder,
                    language,
                    Some(&model_name(&self.folder)),
                )),
            }
        } else {
            DesignFile::Existing(self.app_file.clone())
        };
        let cited = self.file.model.as_ref().map(|model| model.file.as_str());
        Some(DesignFiles {
            model: model_to_edit(&self.folder, cited, to_create)?,
            configuration,
        })
    }

    /// `true` if the design mode can edit the application: see [`Self::design_files`].
    pub fn can_design(&self) -> bool {
        self.file.model.is_none() || self.model_file().is_some()
    }
}

/// What tells whether a file can be repaired. The rest is skipped as it is read: the file may be
/// any one given on the command line, of hundreds of megabytes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Header {
    format_version: String,
    model: Option<CitedModel>,
}

#[derive(Deserialize)]
struct CitedModel {
    file: Option<String>,
}

impl Header {
    /// The header of `file`, if it is JSON of the version `version`.
    fn read(file: &Path, version: &str) -> Option<Header> {
        let reader = BufReader::new(fs::File::open(file).ok()?);
        let header: Header = serde_json::from_reader(reader).ok()?;
        (header.format_version == version).then_some(header)
    }
}

/// The files of the application of `app_file`, which does not open, if the application of design
/// can show them, with their errors: both are read as its data, and are of the versions of
/// Ortelia. Tried on the files themselves: the error of the opening does not tell a missing key,
/// which can be repaired, from an unknown one.
pub fn repairable_files(app_file: &Path) -> Option<DesignFiles> {
    let app = Header::read(app_file, APP_FORMAT_VERSION)?;
    let folder = app_file.parent().unwrap_or(Path::new(""));
    let cited = app.model.and_then(|model| model.file);
    let model = model_to_edit(folder, cited.as_deref(), false)?;
    if let DesignFile::Existing(file) = &model {
        Header::read(file, MODEL_FORMAT_VERSION)?;
    }
    let files = DesignFiles {
        model,
        configuration: DesignFile::Existing(app_file.to_owned()),
    };
    let context =
        AppContext::open_design_files(files.model.clone(), Some(files.configuration.clone()))
            .ok()?;
    (context.sources().iter())
        .all(|source| matches!(source.status, SourceStatus::Loaded { .. }))
        .then_some(files)
}

/// The `app.json` `app_file` as it is on the disk. With errors, only its sources are kept, if they
/// can be read; `None` if they cannot.
pub fn declared_on_disk(app_file: &Path) -> Option<AppFile> {
    let text = fs::read_to_string(app_file).ok()?;
    if let Ok(file) = AppFile::parse(&text) {
        return Some(file);
    }
    let found: serde_json::Value = serde_json::from_str(&text).ok()?;
    let folder = app_file.parent().unwrap_or(Path::new(""));
    let mut app: serde_json::Value = serde_json::from_str(&start_text(folder, "en", None)).ok()?;
    if let Some(sources) = found.get("sources") {
        app["sources"] = sources.clone();
    }
    AppFile::parse(&app.to_string()).ok()
}

/// The file of the root model `cited` by an `app.json` of `folder`, or the one to create if
/// none is; `None` for a model built into Ortelia. `new`: a file cited may not exist yet.
fn model_to_edit(folder: &Path, cited: Option<&str>, new: bool) -> Option<DesignFile> {
    let path = match cited {
        Some(file) => root_model_file(folder, file)?,
        None => folder.join(model_name(folder)),
    };
    Some(if (cited.is_some() && !new) || path.exists() {
        DesignFile::Existing(path)
    } else {
        DesignFile::ToCreate {
            path,
            content: None,
        }
    })
}

/// The name of the file of the model of an application that does not name it.
fn model_name(folder: &Path) -> String {
    format!("{}.model.json", folder_name(folder))
}

/// The name of `folder`, resolved: `.` has none.
fn folder_name(folder: &Path) -> String {
    let folder = if folder.as_os_str().is_empty() {
        Path::new(".")
    } else {
        folder
    };
    match real_path(folder).file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => UNNAMED.to_owned(),
    }
}

/// The `app.json` of an application that begins in `folder`: what the format requires, and
/// `model`, the file of its model.
fn start_text(folder: &Path, language: &str, model: Option<&str>) -> String {
    let name = folder_name(folder);
    let mut app = serde_json::json!({
        "formatVersion": APP_FORMAT_VERSION,
        "id": name,
        "name": name,
        "labels": { "languages": [ { "code": language } ] },
        "icons": {},
        "actions": {},
        "presentations": {},
        "window": {},
    });
    if let Some(file) = model {
        app["model"] = serde_json::json!({ "file": file });
    }
    app.to_string()
}
