//! Tests of the key `rowPer` of a widget `ContentTable` and of the key `prefill` of the
//! widgets `ContentForm` and `ContentTree` (specification `app-config`).

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedContentWidget, CheckedElement, ConfigError, Prefill, RowPerFault,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

/// A page of notes, each about a theme: a list without order, one with an order, one of three at
/// most, and one of several classes.
const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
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
    let app = json!({ "formatVersion": "0.67", "id": "a", "name": "A", "icons": {}, "styles": {}, "actions": {},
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

/// Scenarios "Valeur inconnue", "Valeur d'un autre widget" and "Autre contenu". The sections of a
/// presentation and the menu bar are accepted: the application of design declares them (scenarios
/// "Section d'une présentation" and "Barre de menus").
#[test]
fn prefill_refused() {
    let (presentation, menu_bar) = (Prefill::Presentation, Prefill::MenuBar);
    for (path, widget, expected, other) in [
        ("page", "ContentForm", presentation, menu_bar),
        ("themes", "ContentTree", menu_bar, presentation),
    ] {
        let refused = |prefill: &str| {
            let widget = json!({ "_type_": widget, "prefill": prefill });
            check("Racine", path, widget).expect_err("refused")
        };
        for name in ["ortelia:autre", other.name()] {
            let errors = refused(name);
            assert_eq!(
                errors,
                [ConfigError::UnknownPrefill {
                    class: "Racine".into(),
                    location: "form.elements[0]".into(),
                    path: path.into(),
                    prefill: name.into(),
                    expected,
                }]
            );
            let message = errors[0].to_string();
            assert!(
                message.contains(name) && message.contains(expected.name()),
                "{message}"
            );
        }
        let errors = refused(expected.name());
        assert_eq!(
            errors,
            [ConfigError::PrefillTarget {
                class: "Racine".into(),
                location: "form.elements[0]".into(),
                path: path.into(),
                prefill: expected,
            }]
        );
        assert!(errors[0].to_string().contains(path), "{}", errors[0]);
    }
}
