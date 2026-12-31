//! Tests of the opening of an application without model, or whose model has no declared root
//! (specification `app-context`, "Ouverture sans modèle ou sans racine").

use std::sync::Arc;

use ortelia_model::elements::{ElementMap, ModelElements};
use ortelia_model::validation::validate;

use super::*;

/// The smallest `app.json`, with `keys` before its window (`"model": { … },`).
pub(super) fn app(keys: &str) -> String {
    format!(
        r#"{{ "formatVersion": "0.69", "id": "essai", "name": "Essai", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "actions": {{}},
             "labels": {{ "languages": [ {{ "code": "fr" }} ] }}, {keys} "window": {{}} }}"#
    )
}

/// The application has no object, no source, no problem and nothing to save.
fn assert_empty(context: &AppContext) {
    let document = context.document();
    assert_eq!(document.store().root(), None);
    assert_eq!(document.revision(), 0);
    assert!(context.sources().is_empty());
    assert!(context.warnings().is_empty(), "{:?}", context.warnings());
    assert!(validate(document.store()).is_empty());
    assert_eq!(context.modified_sources().len(), 0);
}

/// Scenario "Application vide".
#[test]
fn empty_application() {
    let _lock = lock();
    let dir = folder(&[("app.json", &app(""))]);
    let context = open(&dir);
    assert_empty(&context);
    assert_eq!(context.model().classes().len(), 0);
    assert_eq!(context.model_file(), None);
}

/// Scenario "Modèle sans racine"; rebuilt with the same model, as the preview does, it stays
/// without object, at the revision asked.
#[test]
fn model_without_root() {
    let _lock = lock();
    let dir = folder(&[
        (
            "app.json",
            &app(r#""model": { "file": "annuaire.model.json" },"#),
        ),
        (
            "annuaire.model.json",
            &test_file("annuaire/annuaire.model.json"),
        ),
    ]);
    let context = open(&dir);
    assert_empty(&context);
    assert!(context.model().class_id("Personne").is_some());
    assert!(context.model_file().is_some());

    let model = Arc::clone(context.model());
    let none = ModelElements::default();
    let map = ElementMap::new((&model, &none), (&model, &none));
    let rebuilt = context
        .rebuild(&context.configuration(), &[], &[], &model, &map, 3)
        .expect("rebuild");
    assert_eq!(rebuilt.lost, 0);
    let document = rebuilt.context.document();
    assert_eq!((document.store().root(), document.revision()), (None, 3));
}

/// Scenario "Modèle sans racine qui ne compile pas".
#[test]
fn model_without_root_that_does_not_compile() {
    let _lock = lock();
    let dir = folder(&[
        ("app.json", &app(r#""model": { "file": "m.model.json" },"#)),
        (
            "m.model.json",
            r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
                { "name": "Personne", "attributes": [ { "name": "nom", "type": "Texte" } ] } ] } ] }"#,
        ),
    ]);
    let message = open_error(&dir).to_string();
    for part in ["m.model.json", "Personne", "nom", "Texte"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}
