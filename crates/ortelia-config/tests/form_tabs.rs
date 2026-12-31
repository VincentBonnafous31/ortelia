//! Tests of the tabs of a form and of the form of a content (specification `app-config`): their
//! keys, their check against the model, and the place of their errors.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedContentWidget, CheckedElement, ConfigError, ContentRefusal, Shown,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

/// The directory, and a `Noeud` that contains another one.
const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [
        { "name": "annuaire", "type": "Annuaire" },
        { "name": "noeud", "type": "Noeud" },
        { "name": "forme", "type": "Forme" } ] },
    { "name": "Annuaire", "references": [
        { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
    { "name": "Personne", "attributes": [
        { "name": "nom", "type": "String" }, { "name": "prenom", "type": "String" },
        { "name": "notes", "type": "String" }, { "name": "contact", "type": "Boolean" } ] },
    { "name": "Noeud", "attributes": [ { "name": "nom", "type": "String" } ],
      "references": [ { "name": "suivant", "type": "Noeud" } ] },
    { "name": "Forme", "abstract": true } ] } ] }"#;

/// An application whose only presentation is the form of `class`, of elements `elements`.
fn app(class: &str, elements: Value) -> Value {
    json!({ "formatVersion": "0.67", "id": "a", "name": "A", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "un", "texts": [ { "lang": "fr", "text": "Un" } ] } ] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "presentations": { "items": [ { "class": class, "form": { "elements": elements } } ] },
        "window": {} })
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    let model = Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile");
    AppFile::parse(&app.to_string())
        .unwrap_or_else(|e| panic!("{e}"))
        .check(&Arc::new(model))
}

/// The elements of the form of `class`, checked.
fn elements(class: &str, elements: Value) -> Vec<CheckedElement> {
    let model = Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile");
    let checked = check(&app(class, elements)).unwrap_or_else(|e| panic!("{e:?}"));
    let presentation = &checked.presentations()[&model.class_id(class).expect(class)];
    presentation.form.clone().expect("form").elements
}

fn field(path: &str) -> Value {
    json!({ "_type_": "Field", "path": path })
}

fn tabs(tabs: Value) -> Value {
    json!({ "_type_": "Tabs", "tabs": tabs })
}

fn content_form(path: &str) -> Value {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentForm" } })
}

/// Scenario "Deux onglets", the grid of a tab being the default one.
#[test]
fn two_tabs() {
    let declared = tabs(json!([
        { "label": "un", "elements": [ field("nom") ] },
        { "label": "deux", "columns": [ { "grow": 1 } ] }
    ]));
    let elements = elements("Personne", json!([declared]));
    let [
        CheckedElement::Tabs {
            tabs,
            cell,
            visible,
        },
    ] = elements.as_slice()
    else {
        panic!("{elements:?}")
    };
    assert_eq!(
        (cell.span, cell.new_row),
        (2, false),
        "the whole row by default"
    );
    assert!(visible.is_none());
    let labels: Vec<&str> = tabs.iter().map(|tab| tab.label.as_str()).collect();
    assert_eq!(labels, ["un", "deux"]);
    assert_eq!(tabs[0].grid.grow, [0.0, 1.0]);
    assert!(matches!(
        tabs[0].grid.elements.as_slice(),
        [CheckedElement::Field(field)] if matches!(field.shown, Shown::Attribute(_))
    ));
    assert_eq!(tabs[1].grid.grow, [1.0]);
    assert!(tabs[1].grid.elements.is_empty());
}

/// Scenario "Aucun onglet".
#[test]
fn tabs_without_tab() {
    let errors = check(&app("Personne", json!([tabs(json!([]))]))).expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::NoTab {
            class: "Personne".into(),
            location: "form.elements[0]".into()
        }]
    );
    assert!(errors[0].to_string().contains("`tabs`"));
}

/// Scenario "Onglet sans titre".
#[test]
fn tab_without_title() {
    let app = app("Personne", json!([tabs(json!([ { "elements": [] } ]))]));
    let error = AppFile::parse(&app.to_string()).expect_err("no title");
    assert!(error.to_string().contains("label"), "{error}");
}

/// Scenario "Erreur dans un onglet": in the message, and as a place in the file.
#[test]
fn error_in_a_tab() {
    let declared = tabs(json!([
        { "label": "un", "elements": [ field("nom"), field("notes"), field("prenon") ] }
    ]));
    let app = app("Personne", json!([field("prenom"), declared]));
    let errors = check(&app).expect_err("refused");
    let location = "form.elements[1].tabs[0].elements[2]";
    assert_eq!(
        errors,
        [ConfigError::UnknownField {
            class: "Personne".into(),
            location: location.into(),
            path: "prenon".into()
        }]
    );
    let model = Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile");
    let file = AppFile::parse(&app.to_string()).expect("parse");
    let located = file.check_located(&Arc::new(model)).expect_err("refused");
    assert_eq!(
        located[0].at.to_string(),
        format!("presentations.items[0].{location}.path")
    );
}

/// Scenario "Attribut montré dans deux onglets", the title without text being reported as that of
/// a group.
#[test]
fn attribute_in_two_tabs() {
    let declared = tabs(json!([
        { "label": "un", "elements": [ field("nom") ] },
        { "label": "un", "elements": [ field("nom") ] }
    ]));
    assert!(check(&app("Personne", json!([declared]))).is_ok());
}

/// Requirement "Condition de visibilité d'un élément de formulaire", for tabs in a tab.
#[test]
fn condition_of_tabs() {
    let inner = json!({ "_type_": "Tabs", "tabs": [ { "label": "un" } ],
        "visible": { "_type_": "Compare", "path": "contact", "op": "EQ", "value": "true" } });
    let elements = elements(
        "Personne",
        json!([tabs(json!([ { "label": "un", "elements": [ inner ] } ]))]),
    );
    let grids = elements[0].grids();
    assert!(matches!(
        grids[0].elements.as_slice(),
        [CheckedElement::Tabs {
            visible: Some(_),
            ..
        }]
    ));
}

/// Scenario "Référence simple", and "Classe qui se contient".
#[test]
fn form_of_a_single_content() {
    for (class, path) in [("Racine", "annuaire"), ("Noeud", "suivant")] {
        let elements = elements(class, json!([content_form(path)]));
        assert!(
            matches!(elements.as_slice(), [CheckedElement::Content(content)]
                if content.widget == (CheckedContentWidget::Form { prefill: false })),
            "{elements:?}"
        );
    }
}

/// Scenario "Liste", and a reference that no concrete class suits.
#[test]
fn contents_that_have_no_form() {
    for (class, path, reason) in [
        ("Annuaire", "personnes", ContentRefusal::List),
        ("Racine", "forme", ContentRefusal::NoClass),
    ] {
        let errors = check(&app(class, json!([content_form(path)]))).expect_err("refused");
        assert_eq!(
            errors,
            [ConfigError::ContentTarget {
                class: class.into(),
                location: "form.elements[0]".into(),
                path: path.into(),
                widget: "ContentForm",
                reason
            }]
        );
    }
}

/// Scenario "Formulaire pour un attribut".
#[test]
fn form_of_an_attribute() {
    let errors = check(&app("Personne", json!([content_form("nom")]))).expect_err("refused");
    let message = errors[0].to_string();
    assert!(
        message.contains("`nom`") && message.contains("`ContentForm`"),
        "{message}"
    );
}
