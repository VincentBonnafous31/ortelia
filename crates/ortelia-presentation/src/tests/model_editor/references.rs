//! The references that follow a renaming or a deletion, on a copy of `test-data`.

use super::*;

/// The time of the last change of the file `file`.
fn modified_at(file: &Path) -> std::time::SystemTime {
    std::fs::metadata(file)
        .and_then(|m| m.modified())
        .expect("metadata")
}

/// Scenarios "Classe `Personne` renommée", "Classe renommée" (`object-references`), "Libellé
/// suivi après un renommage", and "Jamais écrite" (`read-only-sources`).
#[test]
fn class_renamed() {
    let dir = test_data_copy();
    let base_types = dir.path().join("model-editor/base-types.json");
    let before = modified_at(&base_types);
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    unfold(&mut state, "Classe : Annuaire");
    assert!(
        labels(&state)
            .iter()
            .any(|l| l == "Référence personnes : Individu")
    );
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let personnes = reference_in(&model_file(&dir), "Annuaire", "personnes");
    assert_eq!(personnes["type"], "Individu");
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    assert_eq!(modified_at(&base_types), before);
}

/// Scenario "Énuméré renommé".
#[test]
fn enum_renamed() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(
        &mut state,
        "Énuméré : SituationFamiliale",
        "Type",
        "Situation",
    );
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let situation = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "situation")
        .expect("situation");
    assert_eq!(situation["type"], "Situation");
}

/// Scenarios "Classe désignée supprimée", "Enregistrée telle quelle" and "Référence non résolue
/// montrée" (`object-references`).
#[test]
fn designated_class_deleted() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    assert!(!labels(&state).iter().any(|l| l == "Classe : Personne"));
    unfold(&mut state, "Classe : Annuaire");
    assert!(
        labels(&state)
            .iter()
            .any(|l| l == "Référence personnes : Personne")
    );
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let personnes = reference_in(&model_file(&dir), "Annuaire", "personnes");
    assert_eq!(personnes["type"], "Personne");
}

/// Scenarios "Référence non résolue" (`form-view`) and "Référence non résolue remplacée": after
/// the deletion of `Personne`, the list of the type of `personnes` shows its identifier first.
#[test]
fn unresolved_reference_replaced() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let value = list_value(&state, "Type");
    assert_eq!(
        (value.text.as_str(), value.icon),
        ("Personne (introuvable)", None)
    );
    assert_eq!(
        list_entries(&state, "Type"),
        [
            "Personne (introuvable)",
            "Classe : Racine",
            "Classe : Annuaire"
        ]
    );
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(list_value(&state, "Type").text, "Personne (not found)");
    state.dispatch(Intent::SetLanguage("fr".into()));
    state.prepare();
    choose(&mut state, "Type", "Classe : Annuaire");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(link_value(&state, "Type"), "Annuaire");
}

/// Scenarios "Type d'un attribut enregistré" and "Source modifiée par le changement d'un lien":
/// only the model file is written, with the new type, and it compiles.
#[test]
fn attribute_type_saved() {
    let dir = test_data_copy();
    let base_types = dir.path().join("model-editor/base-types.json");
    let before = modified_at(&base_types);
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    choose(&mut state, "Type", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let context = &state.app.as_ref().expect("app").context;
    assert_eq!(context.modified_sources(), [0]);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let taille = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "taille")
        .expect("taille");
    assert_eq!(taille["type"], "Int");
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    assert_eq!(modified_at(&base_types), before);
}

/// Scenario "Ouverture sans modification".
#[test]
fn opening_without_modification() {
    let state = open_editor();
    assert!(!state.is_modified());
    assert!(!state.window().title.starts_with('*'));
}
