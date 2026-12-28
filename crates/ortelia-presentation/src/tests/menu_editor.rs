//! Tests of the editor of the menus (specification `menu-editor`), in the window of design of a
//! copy of the directory.

use ortelia_model::validation::{Problem, Severity};
use serde_json::json;

use crate::chooser::tests::store;
use crate::form::FormIntent;
use crate::test_support::{form, show_tab};
use crate::tests::config_paths::{
    At, apply, design, directory, follow, link, no_problem, select_view,
};
use crate::tests::content::{revision, run};
use crate::tests::creator::create_text;
use crate::tests::design_config::{
    add_element, drop_element, element_buttons, elements, press_element, select_element,
};
use crate::tests::label_editor::{both_windows, click_problem, saved};
use crate::tests::model_editor::{FORM, form_intent, problems, select, type_and_leave};
use crate::{AppState, Intent};

const TOOLBAR: &str = "Bandeau";
const MENU: &str = "Menu contextuel";

fn show_menu(state: &mut AppState, view: &str, tab: &str) {
    select_view(state, view);
    show_tab(state, FORM, tab);
}

/// The button of the default bar: its intent, if it is active.
fn default_bar(state: &AppState) -> Option<Intent> {
    element_buttons(state).menu_bar.expect("the button").intent
}

/// Selects the window and writes the default bar.
fn write_default_bar(state: &mut AppState) {
    select(state, "Fenêtre");
    let intent = default_bar(state).expect("active");
    run(state, intent);
}

/// The identifiers of the actions of the configuration, each with its class and its shortcut.
fn actions(state: &AppState) -> Vec<String> {
    let store = store(state);
    let base = store.model().class_id("Action").expect("Action");
    let shortcut = store.model().class(base).attribute("shortcut");
    (store.descendants(store.root().expect("root")).into_iter())
        .filter(|&obj| store.model().is_subclass_of(store.class_of(obj), base))
        .map(|obj| {
            let class = store.model().class(store.class_of(obj)).name();
            let id = store.identifier_of(obj).unwrap_or_default();
            match store.get(obj, shortcut.expect("shortcut")) {
                ortelia_model::value::Value::Str(text) => format!("{class} {id} {text}"),
                _ => format!("{class} {id}"),
            }
        })
        .collect()
}

/// The menu bar of the main window, in each language.
fn main_bar(state: &mut AppState) -> Vec<String> {
    ["en", "fr"]
        .map(|language| {
            state.dispatch(Intent::SetLanguage(language.into()));
            state.prepare();
            format!("{:#?}", state.menu_bar().expect("a bar"))
        })
        .into()
}

/// Scenario "Barre déclarée": and an icon for each kind of entry.
#[test]
fn declared_bar() {
    let (_dir, mut state) = both_windows(|app| {
        app["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .push(json!({ "_type_": "Quit", "id": "quitter" }));
        let text = json!({ "_type_": "TextLabel", "key": "menu-fichier", "texts": [
            { "lang": "fr", "text": "Fichier" }, { "lang": "en", "text": "File" } ] });
        let labels = app["labels"]["items"].as_array_mut();
        labels.expect("labels").push(text);
        app["window"]["menu"] = json!([ { "_type_": "Menu", "label": "menu-fichier", "entries": [
            { "_type_": "Languages" }, { "_type_": "MenuSeparator" },
            { "_type_": "Item", "action": "quitter" } ] } ]);
    });
    let editor = design(&mut state);
    select(editor, "Fenêtre");
    assert_eq!(
        elements(editor),
        [
            "Menu : menu-fichier",
            "  Choix de la langue",
            "  Séparateur de menu",
            "  Entrée : quitter",
        ]
    );
    let shown = form(editor, FORM);
    let cell = crate::tests::config_paths::content(editor, "menu");
    let mut tree = shown.content_tree(&cell);
    for row in 0..tree.len() {
        assert!(tree.node(row).expect("a node").icon.is_some(), "row {row}");
    }
    // Scenario "Barre déjà déclarée".
    assert_eq!(default_bar(editor), None);
}

/// Scenario "Bandeau de la table": and the menus of the tree.
#[test]
fn menus_of_the_views() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    let both = ["Entrée : ajouter-personne", "Entrée : supprimer-personne"];
    select_view(editor, "personnes");
    for (view, tab) in [("personnes", TOOLBAR), ("personnes", MENU), ("arbre", MENU)] {
        select(editor, &format!("Vue : {view}"));
        show_tab(editor, FORM, tab);
        assert_eq!(elements(editor), both, "{view} {tab}");
        // Only the bar of the window can be written by Ortelia.
        assert!(element_buttons(editor).menu_bar.is_none());
    }
}

/// Scenario "Sous-menu ajouté au bandeau".
#[test]
fn submenu_of_a_toolbar() {
    let (dir, mut state) = directory();
    let editor = design(&mut state);
    show_menu(editor, "personnes", TOOLBAR);
    add_element(editor, "Menu");
    create_text(editor, At::Shown, "Libellé", "menu-plus");
    drop_element(
        editor,
        "Entrée : supprimer-personne",
        "Menu : menu-plus",
        0.5,
        0,
    );
    assert_eq!(
        elements(editor),
        [
            "Entrée : ajouter-personne",
            "Menu : menu-plus",
            "  Entrée : supprimer-personne*",
        ]
    );
    apply(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let toolbar = format!("{:?}", state.toolbar("personnes"));
    assert!(toolbar.contains("Menu { label: \"Essai\""), "{toolbar}");
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let table = &saved(&dir)["window"]["content"]["children"][1]["children"][0]["widget"];
    assert_eq!(
        table["toolbar"],
        json!([ { "_type_": "Item", "action": "ajouter-personne" },
            { "_type_": "Menu", "label": "menu-plus", "entries": [
                { "_type_": "Item", "action": "supprimer-personne" } ] } ])
    );
}

/// Scenario "Problème d'une entrée montré".
#[test]
fn problem_of_an_entry_shown() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_menu(editor, "personnes", MENU);
    add_element(editor, "Entrée d'action");
    apply(editor);
    assert!(!problems(editor).is_empty());
    select(editor, "Fenêtre");
    click_problem(editor);
    let shown = elements(editor);
    assert_eq!(shown.len(), 3, "{shown:?}");
    assert!(shown[2].ends_with('*'), "{shown:?}");
}

/// Scenarios "Barre de l'annuaire" and "Barre inchangée".
#[test]
fn default_bar_written() {
    let (dir, mut state) = directory();
    let before = main_bar(&mut state);
    let editor = design(&mut state);
    let former = revision(editor);
    write_default_bar(editor);
    assert_ne!(revision(editor), former);
    assert!(!form(editor, FORM).modified());
    no_problem(editor);
    assert_eq!(
        elements(editor),
        [
            "Menu : menu-fichier",
            "  Entrée : enregistrer",
            "  Entrée : quitter",
            "Menu : menu-affichage",
            "  Entrée : mode-design",
            "  Menu : menu-langue",
            "    Choix de la langue",
        ]
    );
    assert_eq!(
        actions(editor)[2..],
        [
            "SaveAll enregistrer Ctrl+S",
            "Quit quitter",
            "ToggleDesign mode-design Ctrl+Shift+D",
        ]
    );
    assert_eq!(default_bar(editor), None);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(main_bar(&mut state), before);

    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let app = saved(&dir);
    let labels = app["labels"]["items"].as_array().expect("labels");
    let text = |key: &str| labels.iter().find(|label| label["key"] == key).expect(key);
    for (key, fr, en) in [
        ("menu-fichier", "Fichier", "File"),
        ("menu-affichage", "Affichage", "View"),
        ("menu-langue", "Langue", "Language"),
    ] {
        let texts = json!([ { "lang": "fr", "text": fr }, { "lang": "en", "text": en } ]);
        assert_eq!(text(key)["texts"], texts);
    }
    let opened = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(opened.open_errors().is_empty() && opened.warnings.is_empty());
}

/// Scenarios "Action déjà déclarée" and "Identifiant déjà pris".
#[test]
fn actions_of_the_default_bar() {
    let (_dir, mut state) = both_windows(|app| {
        // The action, not its label, of key `action-supprimer-personne`.
        let text = (app.to_string()).replace("\"supprimer-personne\"", "\"mode-design\"");
        *app = serde_json::from_str(&text).expect("JSON");
        let items = app["actions"]["items"].as_array_mut();
        (items.expect("actions")).push(json!({ "_type_": "Quit", "id": "fermer" }));
    });
    let editor = design(&mut state);
    write_default_bar(editor);
    no_problem(editor);
    assert_eq!(
        actions(editor)[1..],
        [
            "Delete mode-design Delete",
            "Quit fermer",
            "SaveAll enregistrer Ctrl+S",
            "ToggleDesign mode-design-2 Ctrl+Shift+D",
        ]
    );
    let shown = elements(editor);
    assert_eq!(
        (shown[2].as_str(), shown[4].as_str()),
        ("  Entrée : fermer", "  Entrée : mode-design-2")
    );
}

/// Scenarios "Raccourci par défaut gardé" and "Autre raccourci déclaré": the one of the default
/// shortcut is taken, whatever its rank.
#[test]
fn shortcuts_of_the_actions_cited() {
    let save = |id: &str, shortcut: Option<&str>| {
        let mut action = json!({ "_type_": "SaveAll", "id": id });
        if let Some(shortcut) = shortcut {
            action["shortcut"] = json!(shortcut);
        }
        action
    };
    for (declared, cited, expected) in [
        (vec![save("a", None)], "a", vec!["SaveAll a Ctrl+S"]),
        (vec![save("a", Some("F4"))], "a", vec!["SaveAll a F4"]),
        (
            vec![save("a", None), save("b", Some("Ctrl+S"))],
            "b",
            vec!["SaveAll a", "SaveAll b Ctrl+S"],
        ),
    ] {
        let (_dir, mut state) = both_windows(|app| {
            let items = app["actions"]["items"].as_array_mut();
            items.expect("actions").extend(declared);
        });
        let editor = design(&mut state);
        write_default_bar(editor);
        no_problem(editor);
        assert_eq!(elements(editor)[1], format!("  Entrée : {cited}"));
        assert_eq!(actions(editor)[2..2 + expected.len()], expected);
    }
}

/// Scenario "Modifications non appliquées": and an intent that comes too late does nothing.
#[test]
fn default_bar_waits_for_the_form() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, "Fenêtre");
    let window = store(editor).model().class_id("Window").expect("Window");
    let width = (store(editor).model().class(window).attribute("width")).expect("width");
    for (typed, after) in [("900", FormIntent::Apply), ("800", FormIntent::Cancel)] {
        type_and_leave(editor, width, typed);
        assert_eq!(default_bar(editor), None);
        let before = revision(editor);
        run(editor, Intent::WriteMenuBar);
        assert_eq!(revision(editor), before);
        form_intent(editor, after);
        assert!(default_bar(editor).is_some());
    }
}

/// Scenario "Entrée glissée dans un autre menu", from the default bar: the criterion of the
/// change.
#[test]
fn entry_dropped_in_another_menu() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    write_default_bar(editor);
    select_element(editor, "Menu : menu-affichage");
    add_element(editor, "Menu");
    create_text(editor, At::Shown, "Libellé", "menu-personnes");
    add_element(editor, "Entrée d'action");
    link(editor, At::Shown, "Action", "Action : quitter");
    let entry = elements(editor).iter().position(|line| line.ends_with('*'));
    assert_eq!(
        elements(editor)[entry.expect("selected")].trim(),
        "Entrée : quitter*"
    );
    press_element(editor, |buttons| buttons.remove.clone());
    drop_element(editor, "Entrée : quitter", "Menu : menu-personnes", 0.5, 0);
    apply(editor);
    // The text just created has none in English yet.
    let found = problems(editor);
    let info = |p: &Problem| p.severity == Severity::Info;
    assert!(found.iter().all(info), "{found:?}");
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let bar = state.menu_bar().expect("a bar");
    let shown = format!("{bar:?}");
    let place = |text: &str| {
        shown
            .find(text)
            .unwrap_or_else(|| panic!("{text}: {shown}"))
    };
    assert!(place("\"Essai\"") < place("\"Quitter\""), "{shown}");
}
