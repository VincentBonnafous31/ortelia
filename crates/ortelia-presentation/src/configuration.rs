//! The configuration edited in the window of design: the `app.json` that the document holds as
//! an object `Application` of the model `ortelia:app`, checked at each revision as the opening of
//! an application checks it.
//!
//! What is checked is the text that would be saved, read by the reader of `app.json`: the check
//! never says anything that the next opening would not. An error comes with its place in the file
//! ([`Location`]); [`follow`] leads from there to the object and the property that the tree and
//! the forms show, since the model `ortelia:app` names its features as the keys of the file.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ortelia_config::{AppFile, ConfigError, IconDef, Location};
use ortelia_model::fragment::Shape;
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::{BuiltinModel, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Feature, Problem, ProblemKind, Severity};
use ortelia_model::value::Value;
use ortelia_service::app::{AppContext, Configuration, SourceStatus, root_model_file};
use ortelia_service::builtin::{DESIGN_APP_SOURCE, DESIGN_MODEL_SOURCE};
use ortelia_service::fs::same_file;
use ortelia_service::icons::{IconError, LoadedIcon, load_icon};
use ortelia_service::json::write_json;

/// What the check says of the configuration edited.
#[derive(Debug, Clone, Default)]
pub(crate) enum ConfigurationState {
    /// No configuration, or models in error: nothing to check it against.
    #[default]
    Unchecked,
    /// An application would open with it, maybe with warnings: what was checked, which the
    /// preview follows.
    Valid(Configuration),
    /// It cannot be read, or has errors: an application would not open with it. The problems of
    /// its branch say why.
    Refused,
}

/// The files of the icons already read, by their path as the configuration writes it: a change
/// that touches no icon reads no file. A failure is not kept: the file is looked for again at
/// the next revision.
#[derive(Debug, Default)]
pub(crate) struct IconCache {
    /// The revision at which the configuration was read from its file: read again, it forgets
    /// the icons, which may have changed too.
    read_at: Option<u64>,
    bytes: HashMap<String, Arc<[u8]>>,
}

impl IconCache {
    /// The icon `icon`, its file relative to `folder`.
    fn load(&mut self, folder: &Path, icon: &IconDef) -> Result<LoadedIcon, IconError> {
        if let Some(bytes) = self.bytes.get(&icon.file) {
            return Ok(LoadedIcon {
                id: icon.id.clone(),
                bytes: Arc::clone(bytes),
            });
        }
        let loaded = load_icon(folder, icon)?;
        let bytes = Arc::clone(&loaded.bytes);
        self.bytes.insert(icon.file.clone(), bytes);
        Ok(loaded)
    }
}

/// The result of a check: the problems by object, in the order of the file.
#[derive(Debug, Default)]
pub(crate) struct Checked {
    pub state: ConfigurationState,
    pub problems: HashMap<ObjectId, Vec<Problem>>,
}

/// The configuration that the document of `store` holds: the object of the class `Application`
/// of `ortelia:app` that its root contains. `None` in any other application than that of design.
pub(crate) fn application(store: &Store) -> Option<ObjectId> {
    let class = store
        .model()
        .builtin_class(BuiltinModel::App, "Application")?;
    let root = store.root()?;
    let references = store.model().class(store.class_of(root)).references();
    (references.iter())
        .filter(|reference| reference.is_containment() && reference.target() == class)
        .find_map(|reference| store.children(root, reference.id()).first().copied())
}

/// The model file that the configuration edited names, from the folder of its `app.json`; `None`
/// without configuration, or if it names no file.
pub(crate) fn cited_model(context: &AppContext) -> Option<PathBuf> {
    let store = context.document().store();
    let named = follow(store, application(store)?, &Location::of("model", "file"));
    let (section, Some(Feature::Attribute(file))) = named else {
        return None;
    };
    let Value::Str(file) = store.get(section, file) else {
        return None;
    };
    if file.is_empty() {
        return None;
    }
    let source = (context.sources().iter()).find(|source| source.id == DESIGN_APP_SOURCE)?;
    root_model_file(source.location.as_deref()?.parent()?, file)
}

/// Checks the configuration `application` against `model`, the models edited; without them (they
/// have errors), only its reading. `incomplete`: the validation already found a required value
/// missing in it, which explains why it cannot be read. `icons`: the files already read.
pub(crate) fn check(
    context: &AppContext,
    application: ObjectId,
    model: Option<&Model>,
    incomplete: bool,
    icons: &mut IconCache,
) -> Checked {
    let store = context.document().store();
    let mut checked = Checked::default();
    let mut text = Vec::new();
    let shape = Shape::root(store.class_of(application));
    if write_json(&mut text, store, shape, &[application]).is_err() {
        // It cannot be saved either, which the saving says.
        return checked;
    }
    // Written by serde_json: always UTF-8.
    let file = match AppFile::parse(&String::from_utf8_lossy(&text)) {
        Ok(file) => file,
        Err(error) => {
            checked.state = ConfigurationState::Refused;
            if !incomplete {
                let place = (application, None);
                add(&mut checked, place, Severity::Error, error.user_message());
            }
            return checked;
        }
    };
    let Some(model) = model else {
        return checked;
    };
    match file.check_located(model) {
        Ok(app) => {
            for warning in &app.warnings {
                let place = follow(store, application, &warning.at);
                let message = warning.what.user_message();
                add(&mut checked, place, Severity::Warning, message);
            }
        }
        Err(errors) => {
            for error in &errors {
                let place = follow(store, application, &error.at);
                refuse(&mut checked, place, error.what.user_message());
            }
        }
    }
    if let Some(section) = &file.model
        && !is_model_edited(context, &section.file)
    {
        let at = Location::of("model", "file");
        let error = ConfigError::OtherModelFile {
            file: section.file.clone(),
        };
        let place = follow(store, application, &at);
        refuse(&mut checked, place, error.user_message());
    }
    let source = (context.sources().iter()).find(|source| source.id == DESIGN_APP_SOURCE);
    let folder = (source.and_then(|source| source.location.as_deref()?.parent()))
        .unwrap_or(context.folder());
    let read_at = Some(source_times(context, DESIGN_APP_SOURCE).0);
    if icons.read_at != read_at {
        icons.read_at = read_at;
        icons.bytes.clear();
    }
    let mut loaded = Vec::with_capacity(file.icons.len());
    for (index, icon) in file.icons.iter().enumerate() {
        match icons.load(folder, icon) {
            Ok(icon) => loaded.push(icon),
            Err(error) => {
                let at = Location::of(&format!("icons[{index}]"), "file");
                let place = follow(store, application, &at);
                refuse(&mut checked, place, error.user_message());
            }
        }
    }
    if !matches!(checked.state, ConfigurationState::Refused) {
        checked.state = ConfigurationState::Valid(Configuration {
            file: Arc::new(file),
            icons: loaded.into(),
        });
    }
    checked
}

/// The revisions at which the source `id` of the application of design was last read, and last
/// written; 0 if it could not be read.
pub(crate) fn source_times(context: &AppContext, id: &str) -> (u64, u64) {
    let source = context.sources().iter().find(|source| source.id == id);
    match source.map(|source| &source.status) {
        Some(&SourceStatus::Loaded {
            integrated_at,
            saved_at,
            ..
        }) => (integrated_at, saved_at),
        _ => (0, 0),
    }
}

/// Adds an error that would prevent the opening.
fn refuse(checked: &mut Checked, place: (ObjectId, Option<Feature>), message: UserMessage) {
    checked.state = ConfigurationState::Refused;
    add(checked, place, Severity::Error, message);
}

fn add(
    checked: &mut Checked,
    (object, feature): (ObjectId, Option<Feature>),
    severity: Severity,
    message: UserMessage,
) {
    let problems = checked.problems.entry(object).or_default();
    problems.push(Problem {
        object,
        feature,
        position: 0,
        severity,
        kind: ProblemKind::Configuration(message),
    });
}

/// The object and the property at `at` in the configuration `application`: as far as the
/// document goes, so that a problem is always on an object that exists.
fn follow(store: &Store, application: ObjectId, at: &Location) -> (ObjectId, Option<Feature>) {
    let mut object = application;
    let feature = |object: ObjectId, key: &str| {
        let class = store.model().class(store.class_of(object));
        class.feature(key)
    };
    for step in &at.steps {
        let reached = feature(object, &step.key);
        let child = match reached {
            Some(Feature::Reference(reference))
                if store.model().reference(reference).is_containment() =>
            {
                let children = store.children(object, reference);
                children.get(step.index.unwrap_or(0)).copied()
            }
            _ => None,
        };
        match child {
            Some(child) => object = child,
            None => return (object, reached),
        }
    }
    let feature = at.key.as_deref().and_then(|key| feature(object, key));
    (object, feature)
}

/// Whether `file`, relative to the folder of the configuration, is the model edited beside it.
fn is_model_edited(context: &AppContext, file: &str) -> bool {
    let location = |id: &str| {
        let mut sources = context.sources().iter();
        sources.find(|s| s.id == id)?.location.as_deref()
    };
    let (Some(app), Some(model)) = (location(DESIGN_APP_SOURCE), location(DESIGN_MODEL_SOURCE))
    else {
        // A configuration or a model never saved: no file to compare.
        return true;
    };
    same_file(&app.with_file_name(file), model)
}

#[cfg(test)]
mod tests;
