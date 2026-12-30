//! The context menus of the tree and the menu bar.

use super::*;

/// Scenarios "Menu d'une classe" (`model-editor`) and "Classe dans l'éditeur" (`menus`): the
/// creations, a separator, then the deletion.
#[test]
fn menu_of_a_class() {
    let mut state = open_editor();
    unfold(&mut state, "Package : annuaire");
    assert_eq!(
        menu(&state, "Classe : Personne"),
        [
            "Nouvel attribut",
            "Nouvelle référence",
            "Nouvelle contrainte",
            "---",
            "Supprimer"
        ]
    );
    assert_eq!(
        menu(&state, "Package : annuaire"),
        [
            "Nouveau package",
            "Nouvelle classe",
            "Nouvel énuméré",
            "Nouveau type de donnée",
            "---",
            "Supprimer"
        ]
    );
}

/// Scenarios "Menu de la racine", "Menu du modèle" and "Modèle de l'éditeur" (`actions`), "Pas
/// de menu sur un type de base", "Suppression d'un type de base" and "Suppression de l'objet qui
/// tient la branche" (`read-only-sources`).
#[test]
fn menus_of_the_workspace() {
    let mut state = open_editor();
    assert!(menu(&state, "Espace de travail").is_empty());
    assert_eq!(
        menu(&state, "Modèle"),
        [
            "Nouvel import",
            "Nouveau package",
            "Nouveau package depuis un fichier JSON ou JSON Schema…"
        ]
    );
    assert!(menu(&state, "Types de base").is_empty());
    assert!(menu(&state, "Type de base : String").is_empty());
    // The same for the selection, which the shortcuts use.
    for label in ["Modèle", "Types de base", "Type de base : String"] {
        select(&mut state, label);
        state.dispatch(Intent::Action {
            view: TREE.into(),
            action: "supprimer".into(),
        });
        state.prepare();
        assert!(state.dialog().is_none(), "{label}");
    }
}

/// Scenarios "Barre de l'éditeur de modèles", "Séparateur du menu Fichier de l'éditeur"
/// (`menus`), "Langues placées par l'éditeur" (`ui-language`) and "Entrées actives à
/// l'ouverture" (`model-editor`).
#[test]
fn menu_bar_of_the_editor() {
    let state = open_editor();
    let bar = state.menu_bar().expect("menu");
    assert_eq!(
        outline(&bar),
        [
            "Fichier",
            "  Recharger le modèle",
            "  Recharger la configuration [off]",
            "  ---",
            "  Enregistrer (Ctrl+S) [off]",
            "  ---",
            "  Quitter",
            "Affichage",
            "  Mode design (Ctrl+Maj+D) [x]",
            "  Langue",
            "    Français *",
            "    English",
        ]
    );
    assert_eq!(entry_intent(&bar, "Enregistrer"), Intent::Save);
    assert_eq!(entry_intent(&bar, "Mode design"), Intent::ToggleDesign);
    assert_eq!(
        entry_intent(&bar, "English"),
        Intent::SetLanguage("en".to_owned())
    );
}

/// Scenarios "Barre en anglais" (`model-editor`) and "Libellé d'un menu" (`labels`).
#[test]
fn menu_bar_in_english() {
    let mut state = open_editor();
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[..10],
        [
            "File",
            "  Reload the model",
            "  Reload the configuration [off]",
            "  ---",
            "  Save (Ctrl+S) [off]",
            "  ---",
            "  Quit",
            "View",
            "  Design mode (Ctrl+Shift+D) [x]",
            "  Language"
        ]
    );
}

/// Scenario "Libellé d'un menu manquant" (`labels`).
#[test]
fn missing_label_of_a_menu() {
    let dir = test_data_copy();
    let path = edit_editor(&dir, |app| {
        crate::test_support::remove_labels(app, "fr", &["menu-fichier"]);
    });
    let state = open_editor_at(&path);
    let missing = &state.app.as_ref().expect("app").missing_labels;
    assert_eq!(missing, &["menu-fichier"]);
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[0],
        "#menu-fichier#"
    );
}

/// Scenario "Littéral dans l'éditeur": the deletion alone, without submenu nor separator.
#[test]
fn menu_of_a_literal() {
    let mut state = open_editor();
    unfold(&mut state, "Énuméré : SituationFamiliale");
    assert_eq!(menu(&state, "CELIBATAIRE"), ["Supprimer"]);
}

/// Scenario "Action d'un sous-menu" (`actions`): the shortcut of an action placed in a submenu
/// of the context menu of the tree.
#[test]
fn shortcut_of_an_action_of_a_submenu() {
    let dir = test_data_copy();
    let path = edit_editor(&dir, |app| {
        let actions = app["actions"]["items"].as_array_mut().expect("actions");
        let action = actions
            .iter_mut()
            .find(|a| a["id"] == "nouvel-attribut")
            .expect("nouvel-attribut");
        action["shortcut"] = "Ctrl+Shift+A".into();
        let menu =
            &mut app["window"]["content"]["children"][0]["children"][0]["widget"]["contextMenu"];
        *menu = serde_json::json!([{ "_type_": "Menu", "label": "menu-affichage", "entries": menu.take() }]);
    });
    let mut state = open_editor_at(&path);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    let shortcuts = state.shortcuts(TREE);
    let shortcut = shortcuts
        .iter()
        .find(|s| s.action == "nouvel-attribut")
        .expect("shortcut of nouvel-attribut");
    assert!(shortcut.shortcut.ctrl && shortcut.shortcut.shift);
    let before = attributes_in(&model_file(&dir), "Personne").len();
    select(&mut state, "Classe : Personne");
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "nouvel-attribut".into(),
    });
    state.prepare();
    state.dispatch(Intent::Save);
    assert_eq!(
        attributes_in(&model_file(&dir), "Personne").len(),
        before + 1
    );
}
