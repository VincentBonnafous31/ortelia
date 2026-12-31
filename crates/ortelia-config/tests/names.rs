//! Tests of the qualified names in `app.json` (specification `qualified-names`, requirement
//! "Noms de la configuration"): a model whose packages `annuaire` and `rh` each declare a class
//! `Personne`. The names of the labels are in `labels.rs`.

use ortelia_config::{AppFile, CheckedApp, ConfigError};
use ortelia_model::metamodel::{Model, ModelFile};

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [
    { "name": "annuaire", "classes": [
        { "name": "Racine", "references": [
            { "name": "personnes", "type": "annuaire.Personne", "upperBound": -1 },
            { "name": "salaries", "type": "rh.Personne", "upperBound": -1 } ] },
        { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] } ] },
    { "name": "rh", "classes": [
        { "name": "Personne", "attributes": [
            { "name": "nom", "type": "String" }, { "name": "matricule", "type": "String" } ] } ] } ] }"#;

fn model() -> Model {
    Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile")
}

/// An application of [`MODEL`] with the given presentations.
fn app(presentations: &str) -> AppFile {
    let text = format!(
        r#"{{ "formatVersion": "0.64", "id": "a", "name": "A", "icons": {{}}, "styles": {{}}, "actions": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
             "model": {{ "file": "m.model.json", "root": "Racine" }},
             "sources": [
               {{ "_type_": "File", "id": "s", "format": "json", "file": "s.json", "target": "/" }} ],
             "presentations": {{ "items": {presentations} }},
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Table", "data": "/salaries" }} }} }} }}"#
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

fn check(presentations: &str) -> Result<CheckedApp, Vec<ConfigError>> {
    app(presentations).check(&model())
}

/// Scenario "Présentation d'une classe qualifiée".
#[test]
fn presentation_of_a_qualified_class() {
    let model = model();
    let checked = app(r#"[ { "class": "rh.Personne" } ]"#)
        .check(&model)
        .expect("check");
    let rh = model.find_class("rh.Personne").expect("rh.Personne");
    let presentations: Vec<_> = checked.presentations().keys().copied().collect();
    assert_eq!(presentations, [rh]);
}

/// Scenario "Classe ambiguë dans la configuration".
#[test]
fn ambiguous_class_in_the_configuration() {
    let errors = check(r#"[ { "class": "Personne" } ]"#).expect_err("ambiguous");
    let expected = ConfigError::AmbiguousClass {
        class: "Personne".into(),
        candidates: vec!["annuaire.Personne".into(), "rh.Personne".into()],
    };
    assert_eq!(errors, [expected]);
    let message = errors[0].to_string();
    for part in ["`Personne`", "`annuaire.Personne`", "`rh.Personne`"] {
        assert!(message.contains(part), "{message}");
    }
}
