//! Helpers shared by the integration tests (a `tests/common/mod.rs` module is not a test crate of
//! its own).

// Each test crate includes this module and uses only part of it.
#![allow(dead_code)]

use std::sync::Arc;

use ortelia_config::{AppFile, CheckedApp, ConfigError};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::Value;

/// The text of a file of `test-data/`.
pub fn test_file(path: &str) -> String {
    let path = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The model of a single file, of text `text`.
pub fn compile(text: &str) -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

/// The compiled model of the directory application.
pub fn directory_model() -> Arc<Model> {
    compile(&test_file("annuaire/annuaire.model.json"))
}

/// Reads `app`, an `app.json`, and checks it against `model`.
pub fn check_with(app: &Value, model: &Model) -> Result<CheckedApp, Vec<ConfigError>> {
    AppFile::parse(&app.to_string())
        .unwrap_or_else(|e| panic!("{e}"))
        .check(model)
}

/// The single error of a check; its message cites each of `cited`.
pub fn single_error(checked: Result<CheckedApp, Vec<ConfigError>>, cited: &[&str]) -> ConfigError {
    let errors = checked.expect_err("errors");
    let [error] = &errors[..] else {
        panic!("one error: {errors:?}")
    };
    let message = error.to_string();
    for part in cited {
        assert!(message.contains(part), "{part}: {message}");
    }
    error.clone()
}
