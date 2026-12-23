//! The configuration edited in the window of design: the `app.json` that the document holds as
//! an object `Application` of the model `ortelia:app`, checked at each revision as the opening of
//! an application checks it.
//!
//! What is checked is the text that would be saved, read by the reader of `app.json`: the check
//! never says anything that the next opening would not. An error comes with its place in the file
//! ([`Location`]); [`follow`] leads from there to the object and the property that the tree and
//! the forms show, since the model `ortelia:app` names its features as the keys of the file.

use std::collections::HashMap;

use ortelia_config::{AppFile, ConfigError, Location};
use ortelia_model::fragment::Shape;
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_model::metamodel::{BuiltinModel, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Feature, Problem, ProblemKind, Severity};
use ortelia_service::app::AppContext;
use ortelia_service::builtin::{DESIGN_APP_SOURCE, DESIGN_MODEL_SOURCE};
use ortelia_service::fs::same_file;
use ortelia_service::json::write_json;

/// What the check says of the configuration edited.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ConfigurationState {
    /// No configuration, or models in error: nothing to check it against.
    #[default]
    Unchecked,
    /// An application would open with it, maybe with warnings.
    Valid,
    /// It cannot be read, or has errors: an application would not open with it.
    Refused,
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

/// Checks the configuration `application` against `model`, the models edited; without them (they
/// have errors), only its reading. `incomplete`: the validation already found a required value
/// missing in it, which explains why it cannot be read.
pub(crate) fn check(
    context: &AppContext,
    application: ObjectId,
    model: Option<&Model>,
    incomplete: bool,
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
            checked.state = ConfigurationState::Valid;
            for warning in &app.warnings {
                let place = follow(store, application, &warning.at);
                let message = warning.what.user_message();
                add(&mut checked, place, Severity::Warning, message);
            }
        }
        Err(errors) => {
            checked.state = ConfigurationState::Refused;
            for error in &errors {
                let place = follow(store, application, &error.at);
                let message = error.what.user_message();
                add(&mut checked, place, Severity::Error, message);
            }
        }
    }
    if let Some(section) = &file.model
        && !is_model_edited(context, &section.file)
    {
        checked.state = ConfigurationState::Refused;
        let at = Location::of("model", "file");
        let error = ConfigError::OtherModelFile {
            file: section.file.clone(),
        };
        let place = follow(store, application, &at);
        add(&mut checked, place, Severity::Error, error.user_message());
    }
    checked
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
