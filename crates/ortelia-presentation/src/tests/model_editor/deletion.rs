//! The deletion of an object that others designate.

use super::*;

/// The revision of the document of `state`.
fn editor_revision(state: &AppState) -> u64 {
    state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision()
}

/// The lines and the texts of the buttons of the dialog shown.
fn dialog_texts(state: &AppState) -> (Vec<String>, Vec<String>) {
    let dialog = state.dialog().expect("dialog");
    (
        dialog.lines.to_vec(),
        dialog.buttons.iter().map(|b| b.text.to_owned()).collect(),
    )
}

/// Scenarios "Classe utilisée" (`actions`), "Classe utilisée en français" (both of `ui-texts`)
/// and "Annuler".
#[test]
fn designated_class_dialog() {
    let mut state = open_editor();
    let before = editor_revision(&state);
    ask_deletion(&mut state, "Classe : Personne");
    assert_eq!(state.dialog().expect("dialog").title, "Supprimer");
    let (lines, buttons) = dialog_texts(&state);
    assert_eq!(
        lines,
        [
            "Supprimer « Classe : Personne » et tout son contenu ?",
            "Références qui désignent les objets supprimés :",
            "« Référence personnes : Personne » (Type)",
        ]
    );
    assert_eq!(
        buttons,
        [
            "Supprimer et vider les références",
            "Supprimer et garder les identifiants",
            "Annuler",
        ]
    );
    let intents: Vec<Intent> = state
        .dialog()
        .expect("dialog")
        .buttons
        .iter()
        .map(|b| b.intent.clone())
        .collect();
    assert_eq!(
        intents,
        [
            Intent::ConfirmDelete(LinkFate::Clear),
            Intent::ConfirmDelete(LinkFate::Keep),
            Intent::CloseDialog,
        ]
    );
    state.dispatch(Intent::CloseDialog);
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert!(labels(&state).iter().any(|l| l == "Classe : Personne"));
    unfold(&mut state, "Classe : Annuaire");
    assert!(
        labels(&state)
            .iter()
            .any(|l| l == "Référence personnes : Personne")
    );
    assert_eq!(editor_revision(&state), before);
}

/// Scenarios "Classe utilisée en anglais" and "Énuméré utilisé en anglais" (`ui-texts`).
#[test]
fn designated_enum_dialog_in_english() {
    let mut state = open_editor();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    ask_deletion(&mut state, "Enum: SituationFamiliale");
    assert_eq!(state.dialog().expect("dialog").title, "Delete");
    let (lines, buttons) = dialog_texts(&state);
    assert_eq!(
        lines,
        [
            "Delete \"Enum: SituationFamiliale\" and all its content?",
            "References to the deleted objects:",
            "\"Attribute situation: SituationFamiliale\" (Type)",
        ]
    );
    assert_eq!(
        buttons,
        [
            "Delete and clear references",
            "Delete and keep identifiers",
            "Cancel"
        ]
    );
}

/// Scenarios "Références portées par des objets supprimés" and "Plusieurs objets supprimés".
#[test]
fn referrers_deleted_with_their_targets() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Package : annuaire");
    let (lines, buttons) = dialog_texts(&state);
    assert_eq!(
        lines,
        ["Supprimer « Package : annuaire » et tout son contenu ?"]
    );
    assert_eq!(buttons, ["Supprimer", "Annuler"]);
    state.dispatch(Intent::CloseDialog);
    state.prepare();

    select(&mut state, "Classe : Annuaire");
    let personne = row(&state, "Classe : Personne");
    tree_intent(
        &mut state,
        TreeIntent::ClickRow {
            row: personne,
            toggle: true,
            range: false,
        },
    );
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "supprimer".into(),
    });
    state.prepare();
    let (lines, _) = dialog_texts(&state);
    assert_eq!(
        lines,
        [
            "Supprimer les 2 objets sélectionnés et tout leur contenu ?",
            "Références qui désignent les objets supprimés :",
            "« Référence annuaire : Annuaire » (Type)",
        ]
    );
}

/// Scenarios "Une seule transaction", "Référence simple vidée", "Classe désignée supprimée en
/// vidant les références" (`object-references`) and "Classe `Personne` supprimée en vidant les
/// références" (`model-editor`).
#[test]
fn designated_class_deleted_clearing() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    let before = editor_revision(&state);
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Clear));
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert_eq!(editor_revision(&state), before + 1);
    assert!(!labels(&state).iter().any(|l| l == "Classe : Personne"));
    unfold(&mut state, "Classe : Annuaire");
    let reference = labels(&state)
        .into_iter()
        .find(|l| l.starts_with("Référence personnes"))
        .expect("reference personnes");
    assert!(!reference.contains("Personne"), "{reference}");
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let classes = model["packages"][0]["classes"].as_array().expect("classes");
    assert!(!classes.iter().any(|c| c["name"] == "Personne"));
    let personnes = reference_in(&model_file(&dir), "Annuaire", "personnes");
    assert!(personnes.get("type").is_none(), "{personnes}");
}

/// Scenario "Énuméré supprimé en gardant les identifiants" (`model-editor`).
#[test]
fn designated_enum_deleted_keeping() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    ask_deletion(&mut state, "Énuméré : SituationFamiliale");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    state.dispatch(Intent::Save);
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert!(model["packages"][0].get("enums").is_none_or(|enums| {
        enums
            .as_array()
            .expect("enums")
            .iter()
            .all(|e| e["name"] != "SituationFamiliale")
    }));
    let situation = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "situation")
        .expect("situation");
    assert_eq!(situation["type"], "SituationFamiliale");
}
