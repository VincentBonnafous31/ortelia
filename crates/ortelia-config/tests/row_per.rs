//! Tests of the key `rowPer` of a widget `ContentTable` and of the key `prefill` of a widget
//! `ContentForm` (specification `app-config`).

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedContentWidget, CheckedElement, ConfigError, RowPerFault,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

/// A page of notes, each about a theme: a list without order, one with an order, one of three at
/// most, and one of several classes.
const MODEL: &str = r#"{ "formatVersion": "0.9", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [
        { "name": "page", "type": "Page" },
        { "name": "themes", "type": "Theme", "upperBound": -1 } ] },
    { "name": "Theme", "attributes": [
        { "name": "nom", "type": "String", "identifier": true } ] },
    { "name": "Page", "references": [
        { "name": "notes", "type": "Note", "upperBound": -1, "ordered": false },
        { "name": "suite", "type": "Note", "upperBound": -1 },
        { "name": "trois", "type": "Note", "upperBound": 3, "ordered": false },
        { "name": "melange", "type": "Bloc", "upperBound": -1, "ordered": false } ] },
    { "name": "Bloc", "abstract": true },
    { "name": "Titre", "superClass": "Bloc", "attributes": [
        { "name": "texte", "type": "String" } ] },
    { "name": "Note", "superClass": "Bloc", "attributes": [
        { "name": "texte", "type": "String" } ], "references": [
        { "name": "cible", "type": "Theme", "containment": false },
        { "name": "voisins", "type": "Theme", "containment": false, "upperBound": -1 },
        { "name": "detail", "type": "Theme" } ] } ] } ] }"#;

/// Checks an application whose class `class` has a form of one field, `path`, of widget `widget`.
fn check(class: &str, path: &str, widget: Value) -> Result<CheckedApp, Vec<ConfigError>> {
    let app = json!({ "formatVersion": "0.42", "id": "a", "name": "A", "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "presentations": { "items": [ { "class": class, "form": { "elements": [
            { "_type_": "Field", "path": path, "widget": widget } ] } } ] },
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Form" } } } });
    let model = Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile");
    AppFile::parse(&app.to_string())
        .unwrap_or_else(|e| panic!("{e}"))
        .check(&Arc::new(model))
}

fn row_per(path: &str, reference: &str) -> Result<CheckedApp, Vec<ConfigError>> {
    let widget = json!({ "_type_": "ContentTable", "rowPer": reference });
    check("Page", path, widget)
}

/// Scenario "Référence simple".
#[test]
fn row_per_single_reference() {
    let checked = row_per("notes", "cible").expect("accepted");
    let form = checked.presentations().values().next().expect("one");
    let elements = &form.form.as_ref().expect("form").elements;
    assert!(
        matches!(&elements[..], [CheckedElement::Content(content)]
            if matches!(content.widget, CheckedContentWidget::Table { row_per: Some(_), .. })),
        "{elements:?}"
    );
}

/// Scenarios "Nom inconnu" and "Liste ordonnée", an attribute, a list, a contained object, a
/// list with a bound and one of several classes.
#[test]
fn row_per_refused() {
    let reference = |name: &str| RowPerFault::Reference {
        reference: format!("Note.{name}"),
    };
    for (path, name, fault) in [
        ("notes", "cibles", reference("cibles")),
        ("notes", "texte", reference("texte")),
        ("notes", "voisins", reference("voisins")),
        ("notes", "detail", reference("detail")),
        ("suite", "cible", RowPerFault::Ordered),
        ("trois", "cible", RowPerFault::Bounded),
        ("melange", "cible", RowPerFault::NotOneClass),
    ] {
        let errors = row_per(path, name).expect_err("refused");
        assert_eq!(
            errors,
            [ConfigError::ContentRowPer {
                class: "Page".into(),
                location: "form.elements[0]".into(),
                path: path.into(),
                fault
            }]
        );
        let message = errors[0].to_string();
        assert!(message.contains(path), "{message}");
    }
}

/// Scenarios "Valeur inconnue" and "Autre contenu". The sections of a presentation are accepted:
/// the application of design declares them (scenario "Section d'une présentation").
#[test]
fn prefill_refused() {
    let form = |prefill: &str| json!({ "_type_": "ContentForm", "prefill": prefill });
    assert_eq!(
        check("Racine", "page", form("ortelia:autre")).expect_err("refused"),
        [ConfigError::UnknownPrefill {
            class: "Racine".into(),
            location: "form.elements[0]".into(),
            path: "page".into(),
            prefill: "ortelia:autre".into(),
        }]
    );
    let errors = check("Racine", "page", form("ortelia:presentation")).expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::PrefillTarget {
            class: "Racine".into(),
            location: "form.elements[0]".into(),
            path: "page".into(),
        }]
    );
    assert!(errors[0].to_string().contains("`page`"), "{}", errors[0]);
}
