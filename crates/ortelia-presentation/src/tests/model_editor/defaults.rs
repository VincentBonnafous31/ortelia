//! The default values set at the creation (specification `default-values`).

use super::*;

/// The references of the class `class` in the model file `file`, as JSON.
fn references_in(file: &Path, class: &str) -> Vec<serde_json::Value> {
    features_in(file, class, "references")
}

/// Scenario "Attribut créé dans l'éditeur".
#[test]
fn attribute_created_with_defaults() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvel-attribut");
    assert_eq!(value(&state, "Borne inférieure"), text("0"));
    assert_eq!(value(&state, "Borne supérieure"), text("1"));
    assert_eq!(value(&state, "Identifiant"), FieldValue::Check(Some(false)));
    assert_eq!(value(&state, "Nom"), text(""));
    assert_eq!(link_value(&state, "Type"), "");
    // The box of `unique` is hidden.
    let unique = attr(&state, "Attribute", "unique");
    let store = chooser_tests::store(&state);
    assert_eq!(
        store.get(shown(&state), unique),
        ortelia_model::value::Value::Bool(false)
    );
}

/// Scenario "Contrainte créée dans l'éditeur".
#[test]
fn constraint_created_with_defaults() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    assert_eq!(
        value(&state, "Sévérité"),
        FieldValue::Choice {
            selected: Some(0),
            text: "Erreur".to_owned()
        }
    );
}

/// Scenario "Référence créée ordonnée".
#[test]
fn reference_created_ordered() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvelle-reference");
    assert_eq!(value(&state, "Ordonnée"), FieldValue::Check(Some(true)));
}

/// A class created is not abstract.
#[test]
fn class_created_with_defaults() {
    let mut state = open_editor();
    create_in(&mut state, "Package : annuaire", "nouvelle-classe");
    assert_eq!(value(&state, "Abstraite"), FieldValue::Check(Some(false)));
}

/// Scenario "Valeurs écrites dans le fichier du modèle".
#[test]
fn reference_created_saved_with_defaults() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    create_in(&mut state, "Classe : Personne", "nouvelle-reference");
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let references = references_in(&model_file(&dir), "Personne");
    assert_eq!(
        references.last(),
        Some(&serde_json::json!({
            "lowerBound": 0,
            "upperBound": 1,
            "containment": true,
            "ordered": true
        }))
    );
}
