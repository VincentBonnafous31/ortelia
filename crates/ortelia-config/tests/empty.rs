//! Tests of an `app.json` that declares no model, no class of root or no content of window
//! (specification `app-config`, "Déclaration qui demande un modèle" and "Déclaration qui demande
//! une racine").

mod common;

use common::{check_with, directory_model};
use ortelia_config::{CheckedContent, CheckedView, ConfigError, DeclarationKind};
use ortelia_model::metamodel::Model;
use serde_json::{Value, json};

/// The smallest `app.json`, with the keys of `keys` too.
fn app(keys: Value) -> Value {
    let mut app = json!({ "formatVersion": "0.72", "id": "essai", "name": "Essai", "presentations": {}, "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] }, "window": {} });
    for (key, value) in keys.as_object().expect("an object") {
        app[key] = value.clone();
    }
    app
}

/// A view of identifier `id`, whose widget is `widget`.
fn view(id: &str, widget: Value) -> Value {
    json!({ "_type_": "View", "id": id, "widget": widget })
}

fn file_source(id: &str, target: &str) -> Value {
    json!({ "_type_": "File", "id": id, "format": "json", "target": target })
}

/// The kinds and names of the errors `NoModel` (`model`), or `NoRoot`; each message cites the
/// name and the missing key.
fn missing(errors: &[ConfigError], model: bool) -> Vec<(DeclarationKind, &str)> {
    (errors.iter())
        .map(|error| {
            let (key, kind, name) = match error {
                ConfigError::NoModel { kind, name } if model => ("`model`", kind, name),
                ConfigError::NoRoot { kind, name } if !model => ("`model.root`", kind, name),
                other => panic!("{other}"),
            };
            let message = error.to_string();
            assert!(
                message.contains(key) && message.contains(&format!("`{name}`")),
                "{message}"
            );
            (*kind, name.as_str())
        })
        .collect()
}

/// Scenarios "Application vide" and "Fenêtre sans données": the actions that cite no class are
/// accepted too.
#[test]
fn application_without_model() {
    let checked = check_with(&app(json!({})), &Model::empty()).expect("check");
    assert_eq!(checked.warnings, []);
    assert_eq!(checked.root, None);
    assert_eq!(checked.window.content, None);
    assert!(checked.window.views().is_empty());

    let checked = check_with(
        &app(json!({
            "labels": { "languages": [ { "code": "fr" } ], "items": [
                { "_type_": "TextLabel", "key": "titre", "texts": [
                    { "lang": "fr", "text": "Essai" } ] },
                { "_type_": "TextLabel", "key": "menu-fichier", "texts": [
                    { "lang": "fr", "text": "Fichier" } ] } ] },
            "actions": { "items": [ { "_type_": "Quit", "id": "quitter" } ] },
            "window": { "title": "titre",
                "menu": [ { "_type_": "Menu", "label": "menu-fichier", "entries": [
                    { "_type_": "Item", "action": "quitter" } ] } ],
                "content": view("vide", json!({ "_type_": "Empty" })) } })),
        &Model::empty(),
    )
    .expect("check");
    assert_eq!(checked.warnings, []);
    assert!(matches!(
        &checked.window.content,
        Some(CheckedContent::View(CheckedView::Empty { .. }))
    ));
}

/// Scenario "Source et présentation sans modèle": these errors alone.
#[test]
fn source_and_presentation_without_model() {
    let app = app(json!({
        "sources": [ file_source("personnes", "/annuaire/personnes") ],
        "presentations": { "items": [ { "class": "Personne" } ] } }));
    let errors = check_with(&app, &Model::empty()).expect_err("errors");
    assert_eq!(
        missing(&errors, true),
        [
            (DeclarationKind::Source, "personnes"),
            (DeclarationKind::Presentation, "Personne"),
        ]
    );
}

/// Every other declaration that needs a model; what does not need one is not reported: a
/// deletion of any object, a form of any class, a table of the problems.
#[test]
fn declarations_that_need_a_model() {
    let app = app(json!({
        "choosers": [ { "_type_": "TreeChooser", "id": "classe", "source": "..", "result": "Objects",
            "selectable": [ { "class": "Class" } ] } ],
        "creators": [ { "id": "texte", "label": "l", "target": "/textes", "class": "Texte" } ],
        "actions": { "items": [
            { "_type_": "Create", "id": "creer", "label": "l", "owner": "A", "reference": "r" },
            { "_type_": "Delete", "id": "supprimer", "label": "l", "class": "A" },
            { "_type_": "Delete", "id": "supprimer-tout", "label": "l" } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "vertical",
            "children": [
                view("table", json!({ "_type_": "Table", "data": "/a" })),
                view("arbre", json!({ "_type_": "Tree", "data": "/" })),
                view("fiche", json!({ "_type_": "Form", "class": "A" })),
                view("toute-fiche", json!({ "_type_": "Form" })),
                view("problemes", json!({ "_type_": "Table", "document": "ortelia:problems",
                    "data": "/problems" })) ] } } }));
    let errors = check_with(&app, &Model::empty()).expect_err("errors");
    assert_eq!(
        missing(&errors, true),
        [
            (DeclarationKind::Chooser, "classe"),
            (DeclarationKind::Creator, "texte"),
            (DeclarationKind::Action, "creer"),
            (DeclarationKind::Action, "supprimer"),
            (DeclarationKind::View, "table"),
            (DeclarationKind::View, "arbre"),
            (DeclarationKind::View, "fiche"),
        ]
    );
}

/// The presentation of a named set: its error names the set.
#[test]
fn presentation_of_a_set_without_model() {
    let app = app(json!({ "presentationSets": [
        { "name": "compact", "presentations": [ { "class": "Personne" } ] } ] }));
    let errors = check_with(&app, &Model::empty()).expect_err("errors");
    let [ConfigError::InSet { set, error }] = &errors[..] else {
        panic!("{errors:?}")
    };
    assert_eq!(set, "compact");
    let error = std::slice::from_ref(&**error);
    assert_eq!(
        missing(error, true),
        [(DeclarationKind::Presentation, "Personne")]
    );
}

/// Scenarios "Table sans racine" and "Présentations sans racine".
#[test]
fn model_without_root() {
    let model = directory_model();
    let section = json!({ "file": "annuaire.model.json" });
    let checked = check_with(
        &app(
            json!({ "model": section, "presentations": { "items": [ { "class": "Personne" } ] } }),
        ),
        &model,
    )
    .expect("check");
    assert_eq!(checked.root, None);
    assert_eq!(checked.presentations().len(), 1);

    let table = json!({ "_type_": "Table", "data": "/annuaire/personnes" });
    let errors = check_with(
        &app(json!({ "model": section, "window": { "content": view("personnes", table) } })),
        &model,
    )
    .expect_err("errors");
    assert_eq!(
        missing(&errors, false),
        [(DeclarationKind::View, "personnes")]
    );
}

/// A source of chooser that is no path is wrong with or without root: it is not let through.
#[test]
fn invalid_chooser_source_without_root() {
    for source in ["annuaire", ""] {
        let app = app(json!({
            "model": { "file": "annuaire.model.json" },
            "choosers": [ { "_type_": "TreeChooser", "id": "c", "source": source, "result": "Objects",
                "selectable": [ { "class": "Personne" } ] } ] }));
        let errors = check_with(&app, &directory_model()).expect_err("errors");
        let expected = ConfigError::InvalidChooserSource {
            chooser: "c".into(),
            source: source.into(),
        };
        assert_eq!(errors, [expected]);
    }
}

/// A source, and a chooser whose source starts from the root, need one; a chooser that starts
/// from the object of the form does not, and the errors of the rest are still reported.
#[test]
fn declarations_that_need_a_root() {
    let chooser = |id: &str, source: &str| {
        json!({ "_type_": "TreeChooser", "id": id, "source": source, "result": "Objects",
            "selectable": [ { "class": "Personne" } ] })
    };
    let app = app(json!({
        "model": { "file": "annuaire.model.json" },
        "sources": [ file_source("personnes", "/annuaire/personnes") ],
        "choosers": [ chooser("racine", "/"), chooser("annuaire", "/annuaire"),
            chooser("objet", ".") ],
        "presentations": { "items": [ { "class": "Persone" } ] } }));
    let errors = check_with(&app, &directory_model()).expect_err("errors");
    let (last, needing) = errors.split_last().expect("errors");
    assert_eq!(
        missing(needing, false),
        [
            (DeclarationKind::Source, "personnes"),
            (DeclarationKind::Chooser, "racine"),
            (DeclarationKind::Chooser, "annuaire"),
        ]
    );
    let class = "Persone".to_owned();
    assert_eq!(*last, ConfigError::UnknownPresentationClass { class });
}
