//! Tests of the module `typing`.

use ortelia_model::metamodel::Model;

use super::Conditions;

/// Scenario "Classe homonyme d'une application": a class `Compare` of an application that
/// does not cite `ortelia:metamodel` types nothing.
#[test]
fn homonym_class_of_an_application() {
    let text = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
            { "name": "Compare", "attributes": [
                { "name": "path", "type": "String" },
                { "name": "op", "type": "String" },
                { "name": "value", "type": "String" } ] },
            { "name": "In", "attributes": [ { "name": "path", "type": "String" } ] },
            { "name": "InValue", "attributes": [ { "name": "value", "type": "String" } ] },
            { "name": "CompareAttributes", "attributes": [
                { "name": "path", "type": "String" },
                { "name": "op", "type": "String" } ] } ] } ] }"#;
    let model = Model::load_texts("a.model.json", &[("a.model.json", text)]).expect("model");
    assert!(Conditions::of(&model).is_none());
    let metamodel = Model::load_texts("ortelia:metamodel", &[]).expect("metamodel");
    assert!(Conditions::of(&metamodel).is_some());
}
