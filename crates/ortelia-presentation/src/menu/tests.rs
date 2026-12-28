//! Tests of the menus (specification `menus`) on variants of the directory: a menu bar declared,
//! submenus, actions of the window and their shortcuts. Those of the default menu bar are with
//! the saving (`tests::saving`) and the languages (`tests::language`); those of the model editor
//! with its tests (`tests::model_editor`).

use ortelia_config::ShortcutKey;
use serde_json::json;

use crate::test_support::{
    add_label, directory_edited, entry_intent, open_dir, outline, widget_of,
};
use crate::{AppState, Intent};

/// The directory with the actions `actions` added and the menu bar `menu` (none if null), the
/// labels `keys` of its menus added in both languages, each key as its text.
fn with_menu(actions: serde_json::Value, menu: serde_json::Value, keys: &[&str]) -> AppState {
    let dir = directory_edited(|app| {
        let list = app["actions"]["items"].as_array_mut().expect("actions");
        list.extend(actions.as_array().expect("actions").iter().cloned());
        if !menu.is_null() {
            app["window"]["menu"] = menu;
        }
        for lang in ["fr", "en"] {
            for key in keys {
                add_label(app, lang, key, key);
            }
        }
    });
    let state = open_dir(&dir);
    // The folder is only read at the opening.
    drop(dir);
    state
}

fn item(action: &str) -> serde_json::Value {
    json!({ "_type_": "Item", "action": action })
}

fn menu(label: &str, entries: serde_json::Value) -> serde_json::Value {
    json!({ "_type_": "Menu", "label": label, "entries": entries })
}

/// Scenario "Trois niveaux".
#[test]
fn three_levels() {
    let state = with_menu(
        json!([{ "_type_": "Quit", "id": "quitter" }]),
        json!([menu(
            "A",
            json!([menu("B", json!([menu("C", json!([item("quitter")]))]))])
        )]),
        &["A", "B", "C"],
    );
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    let bar = state.menu_bar().expect("menu");
    assert_eq!(outline(&bar), ["A", "  B", "    C", "      Quitter"]);
    assert_eq!(entry_intent(&bar, "Quitter"), Intent::RequestClose);
}

/// Scenarios "Barre sans langues" (`ui-language`) and "Action Quitter sans libellé"
/// (`ui-texts`).
#[test]
fn menu_bar_without_languages() {
    let mut state = with_menu(
        json!([{ "_type_": "Quit", "id": "quitter" }]),
        json!([menu("A", json!([item("quitter")]))]),
        &["A"],
    );
    let bar = state.menu_bar().expect("menu");
    assert_eq!(outline(&bar), ["A", "  Quitter"]);
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(outline(&state.menu_bar().expect("menu")), ["A", "  Quit"]);
}

/// Scenarios "Raccourci de Quitter" and "Action citée nulle part": the shortcut of an action of
/// the window acts only if an entry cites it.
#[test]
fn shortcuts_of_the_window() {
    let quit = json!([{ "_type_": "Quit", "id": "quitter", "shortcut": "Ctrl+Q" }]);
    let state = with_menu(
        quit.clone(),
        json!([menu("A", json!([item("quitter")]))]),
        &["A"],
    );
    let shortcuts = state.window_shortcuts(false);
    assert_eq!(shortcuts.len(), 1);
    let shortcut = shortcuts[0].shortcut;
    assert!(shortcut.ctrl && !shortcut.shift && !shortcut.alt);
    assert_eq!(shortcut.key, ShortcutKey::Letter('Q'));
    assert_eq!(shortcuts[0].intent, Intent::RequestClose);

    let state = with_menu(quit, serde_json::Value::Null, &[]);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    // The Ctrl+S of the default menu bar does not apply without modification; its Ctrl+Shift+D
    // does.
    let shortcuts = state.window_shortcuts(false);
    assert_eq!(shortcuts.len(), 1);
    assert_eq!(shortcuts[0].intent, Intent::ToggleDesign);
    assert!(shortcuts[0].shortcut.ctrl && shortcuts[0].shortcut.shift);
}

/// Scenario "Bouton déroulant" (presentation): a menu of the toolbar is a node with its entries,
/// greyed out when none applies.
#[test]
fn drop_down_button() {
    let dir = directory_edited(|app| {
        widget_of(app, "personnes")["toolbar"] = json!([
            menu("Plus", json!([item("ajouter-personne")])),
            menu("C", json!([item("supprimer-personne")])),
        ]);
        for lang in ["fr", "en"] {
            add_label(app, lang, "Plus", "Plus");
            add_label(app, lang, "C", "C");
        }
    });
    let state = open_dir(&dir);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    let toolbar = state.toolbar("personnes");
    assert_eq!(
        outline(&toolbar),
        [
            "Plus",
            "  Ajouter une personne (Ctrl+N)",
            "C [off]",
            "  Supprimer (Suppr) [off]"
        ]
    );
    assert_eq!(
        entry_intent(&toolbar, "Ajouter une personne"),
        Intent::action("personnes", "ajouter-personne")
    );
}

/// While the user types in a text field, only the shortcuts of the window with Ctrl or Alt act:
/// F4 goes to the field, Ctrl+Q does not.
#[test]
fn shortcuts_of_the_window_while_typing() {
    let state = with_menu(
        json!([{ "_type_": "Quit", "id": "quitter", "shortcut": "F4" },
               { "_type_": "SaveAll", "id": "enregistrer", "shortcut": "Ctrl+Q" }]),
        json!([menu("A", json!([item("quitter"), item("enregistrer")]))]),
        &["A"],
    );
    let intents = |typing| -> Vec<Intent> {
        state
            .window_shortcuts(typing)
            .into_iter()
            .map(|s| s.intent)
            .collect()
    };
    // `SaveAll` does not apply without modification.
    assert_eq!(intents(false), [Intent::RequestClose]);
    assert_eq!(intents(true), []);
}
