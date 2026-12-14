//! Tests of the qualified names in `app.json` (specification `qualified-names`, requirement
//! "Noms de la configuration", and `labels`, "Forme des clés" and "Clé ambiguë"): a model whose
//! packages `annuaire` and `rh` each declare a class `Personne`.

use ortelia_config::{AppFile, CheckedApp, ConfigError, ConfigWarning};
use ortelia_model::metamodel::{Model, ModelFile};

const MODEL: &str = r#"{ "formatVersion": "0.8", "packages": [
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

/// An application of [`MODEL`] with the given presentations and labels.
fn app(presentations: &str, labels: &str) -> AppFile {
    let text = format!(
        r#"{{ "formatVersion": "0.24", "id": "a", "name": "A", "languages": ["fr"],
             "model": {{ "file": "m.model.json", "root": "Racine" }},
             "sources": [
               {{ "_type_": "File", "id": "s", "format": "json", "file": "s.json", "target": "/" }} ],
             "presentations": {presentations},
             "labels": [ {{ "lang": "fr", "entries": {labels} }} ],
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Table", "data": "/salaries" }} }} }} }}"#
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

fn check(presentations: &str, labels: &str) -> Result<CheckedApp, Vec<ConfigError>> {
    app(presentations, labels).check(&model())
}

/// Scenario "Présentation d'une classe qualifiée".
#[test]
fn presentation_of_a_qualified_class() {
    let model = model();
    let checked = app(r#"[ { "class": "rh.Personne" } ]"#, "[]")
        .check(&model)
        .expect("check");
    let rh = model.find_class("rh.Personne").expect("rh.Personne");
    let presentations: Vec<_> = checked.presentations().keys().copied().collect();
    assert_eq!(presentations, [rh]);
}

/// Scenario "Classe ambiguë dans la configuration".
#[test]
fn ambiguous_class_in_the_configuration() {
    let errors = check(r#"[ { "class": "Personne" } ]"#, "[]").expect_err("ambiguous");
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

/// Scenario "Clé qualifiée" (`labels`): the keys of the class `rh.Personne` and of its attribute
/// name nothing ambiguous, and give no warning.
#[test]
fn qualified_label_keys() {
    let checked = check(
        "[]",
        r#"[ { "key": "rh.Personne", "text": "Salarié" },
             { "key": "rh.Personne.nom", "text": "Nom du salarié" },
             { "key": "annuaire.Personne.nom", "text": "Nom" } ]"#,
    )
    .expect("check");
    assert_eq!(checked.warnings, []);
    assert_eq!(checked.labels.text("fr", "rh.Personne"), Some("Salarié"));
}

/// Scenario "Clé d'une classe homonyme" (`labels`, "Clé ambiguë"): a warning, the application
/// opens.
#[test]
fn ambiguous_label_key() {
    let checked = check(
        "[]",
        r#"[ { "key": "Personne.nom", "text": "Nom" }, { "key": "Personne", "text": "P" } ]"#,
    )
    .expect("check");
    let candidates = vec!["annuaire.Personne".to_owned(), "rh.Personne".to_owned()];
    assert_eq!(
        checked.warnings,
        [
            ConfigWarning::AmbiguousLabelKey {
                lang: "fr".into(),
                key: "Personne.nom".into(),
                candidates: candidates.clone(),
            },
            ConfigWarning::AmbiguousLabelKey {
                lang: "fr".into(),
                key: "Personne".into(),
                candidates,
            },
        ]
    );
    let message = checked.warnings[0].to_string();
    for part in ["Personne.nom", "fr", "annuaire.Personne", "rh.Personne"] {
        assert!(message.contains(part), "{message}");
    }
}
