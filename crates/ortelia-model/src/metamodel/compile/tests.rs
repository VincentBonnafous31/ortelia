//! Tests of the compilation of the model files. The helpers here serve every module.

use super::*;
use crate::metamodel::{Attribute, NameError};
use crate::validation::Feature;
mod classes;
mod constraints;
mod coordinates;
mod defaults;
mod links;
mod test_data;
mod tolerant;
mod types;
mod unit_from;

fn test_file(path: &str) -> ModelFile {
    let full = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"));
    ModelFile::parse(&text).expect("parse")
}

/// Builds a model file from the JSON text of its single package.
fn package(json: &str) -> ModelFile {
    ModelFile::parse(&format!(
        r#"{{ "formatVersion": "0.14", "packages": [ {json} ] }}"#
    ))
    .expect("parse")
}

/// The result of a compilation that gives one error at most: that error.
fn single(result: Result<Model, Vec<ModelError>>) -> Result<Model, ModelError> {
    result.map_err(|mut errors| {
        assert_eq!(errors.len(), 1, "{errors:?}");
        errors.remove(0)
    })
}

fn compile_one(json: &str) -> Result<Model, ModelError> {
    single(Model::compile(&[package(json)]))
}

fn names(class: &Class) -> Vec<&str> {
    class.attributes().iter().map(Attribute::name).collect()
}

/// A package with a class `Personne` whose attributes are given, and the enum
/// `SituationFamiliale` declared after it (the default values are read once it is known).
fn person(attributes: &str) -> Result<Model, ModelError> {
    compile_one(&format!(
        r#"{{ "name": "p",
                "classes": [ {{ "name": "Personne", "attributes": [ {attributes} ] }},
                             {{ "name": "Employe", "superClass": "Personne" }} ],
                "dataTypes": [ {{ "name": "Code", "baseType": "String", "maxLength": 3 }},
                               {{ "name": "Note", "baseType": "Int", "min": 0, "max": 20 }} ],
                "enums": [ {{ "name": "SituationFamiliale", "literals": [
                    {{ "name": "CELIBATAIRE" }}, {{ "name": "MARIE" }} ] }} ] }}"#
    ))
}

/// The errors of a compilation, without their sites.
fn errors_of(compiled: &Compiled) -> Vec<&ModelError> {
    compiled.errors.iter().map(|error| &error.error).collect()
}
