//! Helpers shared by the integration tests (a `tests/common/mod.rs` module is not a test
//! crate of its own).

// Each test crate includes this module and uses only part of it.
#![allow(dead_code)]

pub mod schema;

use std::sync::Arc;

use ortelia_model::metamodel::{AttrId, ClassId, Model, ModelFile, RefId};

/// The compiled test model of the weather network.
pub fn network_model() -> Arc<Model> {
    test_data_model("reseau-meteo/reseau.model.json")
}

/// The compiled model of the directory application.
pub fn directory_model() -> Arc<Model> {
    test_data_model("annuaire/annuaire.model.json")
}

/// The compiled metamodel, described with itself.
pub fn metamodel_model() -> Arc<Model> {
    test_data_model("../crates/ortelia-model/builtin/metamodel.model.json")
}

fn test_data_model(path: &str) -> Arc<Model> {
    Arc::new(Model::compile(&[test_model_file(path)]).expect("compile"))
}

/// A model file of `test-data/`, read but not compiled.
pub fn test_model_file(path: &str) -> ModelFile {
    ModelFile::parse(&repository_file(&format!("test-data/{path}"))).expect("parse")
}

/// The text of a file of the repository, from its path relative to the repository.
pub fn repository_file(path: &str) -> String {
    let full = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

/// Names resolved once, as the code that uses a store does.
pub struct Names {
    pub model: Arc<Model>,
}

impl Names {
    pub fn new(model: &Arc<Model>) -> Names {
        Names {
            model: model.clone(),
        }
    }

    pub fn class(&self, name: &str) -> ClassId {
        self.model
            .class_id(name)
            .unwrap_or_else(|| panic!("class {name}"))
    }

    pub fn attr(&self, class: &str, name: &str) -> AttrId {
        self.model
            .class(self.class(class))
            .attribute(name)
            .unwrap_or_else(|| panic!("{class}.{name}"))
    }

    pub fn reference(&self, class: &str, name: &str) -> RefId {
        self.model
            .class(self.class(class))
            .reference(name)
            .unwrap_or_else(|| panic!("{class}.{name}"))
    }
}
