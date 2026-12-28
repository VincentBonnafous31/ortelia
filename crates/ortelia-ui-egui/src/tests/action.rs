//! Tests of the actions in the interface, without a screen (specification `actions`): the
//! toolbar of the table, the context menus of the table and the tree, the shortcuts, the dialog
//! of a deletion, and the directory end to end.

use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, HarnessBuilder, Node};
use ortelia_presentation::{AppState, Cell, Intent, LinkFate, TreeIntent, ViewRef};

use crate::tests::selection::form_value;
use crate::tests::{
    Recorder, WINDOW, cell, directory, directory_copy, dispatcher_of, lock_app_tests, recorder_of,
    take_intents,
};

const ADD: &str = "Ajouter une personne";
const DELETE: &str = "Supprimer";
/// The accessible names of the entries of a menu: egui adds the text of the shortcut.
const ADD_ENTRY: &str = "Ajouter une personne Ctrl+N";
const DELETE_ENTRY: &str = "Supprimer Suppr";

/// A harness of the window that dispatches its intents, as the executable.
fn driver(state: AppState) -> Harness<'static, Recorder> {
    let mut harness = dispatcher_of(HarnessBuilder::default().with_size(WINDOW), state);
    harness.run();
    harness
}

/// A harness of the window that records its intents without dispatching them.
fn recorder(state: AppState) -> Harness<'static, Recorder> {
    let mut harness = recorder_of(HarnessBuilder::default().with_size(WINDOW), state);
    harness.run();
    harness
}

/// The button `label` of the window: one only (the toolbar, or a dialog without toolbar
/// button of the same name).
fn button<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> Node<'h> {
    harness.get_by_role_and_label(Role::Button, label)
}

/// The buttons `label` of the window, in the order of the accessibility tree.
fn buttons<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> Vec<Node<'h>> {
    harness
        .get_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::Button)
        .collect()
}

fn is_enabled(node: &Node<'_>) -> bool {
    !node.accesskit_node().is_disabled()
}

/// The row `label` of the tree.
fn tree_row<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> Node<'h> {
    harness.get_by_role(Role::Tree).get_by_label(label)
}

/// Whether the entry `label` of a menu is shown.
fn has_entry(harness: &Harness<'_, Recorder>, label: &str) -> bool {
    harness.query_by_label(label).is_some()
}

/// A click on the node that `node` finds.
fn click(
    harness: &mut Harness<'static, Recorder>,
    node: impl for<'h> FnOnce(&'h Harness<'static, Recorder>) -> Node<'h>,
) {
    node(harness).click();
    harness.run();
}

/// A right click on the node that `node` finds; the menu opens at the next frame.
fn right_click(
    harness: &mut Harness<'static, Recorder>,
    node: impl for<'h> FnOnce(&'h Harness<'static, Recorder>) -> Node<'h>,
) {
    node(harness).click_secondary();
    harness.run();
    harness.run();
}

fn press(harness: &mut Harness<'_, Recorder>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
    harness.run();
}

/// The names (first column) of the persons of the table, in their order.
fn table_names(state: &AppState) -> Vec<String> {
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("the table of the persons")
    };
    (0..table.row_count())
        .map(|row| match table.cell(row, 0).value {
            Cell::Text(name) => name,
            _ => String::new(),
        })
        .collect()
}

/// The names of the persons selected in the table, in their order.
fn selected(state: &AppState) -> Vec<String> {
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("the table of the persons")
    };
    (0..table.row_count())
        .filter(|&row| table.is_selected(row))
        .map(|row| match table.cell(row, 0).value {
            Cell::Text(name) => name,
            _ => String::new(),
        })
        .collect()
}

/// Scenarios "Bandeau de l'annuaire" and "Bouton actif après une sélection".
#[test]
fn toolbar_of_the_directory() {
    let mut harness = driver(directory());
    assert!(is_enabled(&button(&harness, ADD)));
    assert!(!is_enabled(&button(&harness, DELETE)));
    click(&mut harness, |h| cell(h, "Dupont"));
    assert!(is_enabled(&button(&harness, DELETE)));
}

/// Scenario "Bouton du bandeau".
#[test]
fn toolbar_button() {
    let mut harness = recorder(directory());
    take_intents(&mut harness);
    click(&mut harness, |h| button(h, ADD));
    assert_eq!(
        take_intents(&mut harness),
        [Intent::action("personnes", "ajouter-personne")]
    );
}

/// Scenarios "Clic droit dans l'arbre" and "Menu de l'annuaire dans l'arbre": the menu is that
/// of the selection the right click gives, from its first frame, the intents not dispatched.
#[test]
fn right_click_in_the_tree() {
    let mut harness = recorder(directory());
    take_intents(&mut harness);
    right_click(&mut harness, |h| tree_row(h, "Annuaire"));
    let intents = take_intents(&mut harness);
    assert!(
        intents.contains(&Intent::tree("arbre", TreeIntent::ContextClick { row: 1 })),
        "{intents:?}"
    );
    assert!(has_entry(&harness, ADD_ENTRY));
    assert!(!has_entry(&harness, DELETE_ENTRY));
}

/// Scenarios "Menu d'une personne dans l'arbre" and "Pas de menu sur la racine".
#[test]
fn menus_of_the_tree() {
    let mut harness = driver(directory());
    right_click(&mut harness, |h| tree_row(h, "Dupont"));
    assert!(has_entry(&harness, DELETE_ENTRY));
    assert!(!has_entry(&harness, ADD_ENTRY));
    press(&mut harness, Modifiers::NONE, Key::Escape);

    let mut harness = driver(directory());
    right_click(&mut harness, |h| tree_row(h, "Racine"));
    assert!(!has_entry(&harness, ADD_ENTRY));
    assert!(!has_entry(&harness, DELETE_ENTRY));
}

/// Scenario "Ligne non sélectionnée".
#[test]
fn right_click_on_a_row_not_selected() {
    let mut harness = driver(directory());
    click(&mut harness, |h| cell(h, "Dupont"));
    right_click(&mut harness, |h| cell(h, "Martin"));
    assert_eq!(selected(&harness.state().state), ["Martin"]);
    assert_eq!(form_value(&harness, "Nom"), "Martin");
    assert!(has_entry(&harness, DELETE_ENTRY));
}

/// Scenario "Ligne d'une sélection multiple".
#[test]
fn right_click_on_a_row_selected() {
    let mut harness = driver(directory());
    click(&mut harness, |h| cell(h, "Dupont"));
    harness.event(egui::Event::ModifiersChanged(Modifiers::COMMAND));
    harness.run();
    click(&mut harness, |h| cell(h, "Martin"));
    harness.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    harness.run();
    right_click(&mut harness, |h| cell(h, "Martin"));
    let mut names = selected(&harness.state().state);
    names.sort();
    assert_eq!(names, ["Dupont", "Martin"]);
    assert!(has_entry(&harness, DELETE_ENTRY));
}

/// Scenario "Menu de la table en français"; an entry chosen asks its action, which opens the
/// dialog.
#[test]
fn menu_of_the_table() {
    let mut harness = driver(directory());
    right_click(&mut harness, |h| cell(h, "Dupont"));
    assert!(has_entry(&harness, ADD_ENTRY));
    assert!(has_entry(&harness, DELETE_ENTRY));
    click(&mut harness, |h| h.get_by_label(DELETE_ENTRY));
    harness.run();
    assert!(harness.state().state.dialog().is_some());
    assert!(!has_entry(&harness, DELETE_ENTRY));
}

/// Scenario "Suppr dans la table".
#[test]
fn delete_key_in_the_table() {
    let mut harness = driver(directory());
    click(&mut harness, |h| cell(h, "Dupont"));
    press(&mut harness, Modifiers::NONE, Key::Delete);
    let dialog = harness.state().state.dialog().expect("dialog");
    assert_eq!(dialog.lines, ["Supprimer « Dupont » ?"]);
}

/// Scenario "Suppr dans un champ du formulaire".
#[test]
fn delete_key_in_a_field() {
    let mut harness = driver(directory());
    click(&mut harness, |h| cell(h, "Dupont"));
    click(&mut harness, |h| {
        h.get_by_role(Role::Form)
            .get_by_role_and_label(Role::TextInput, "Nom")
    });
    press(&mut harness, Modifiers::NONE, Key::Delete);
    assert_eq!(harness.state().state.dialog(), None);
}

/// Scenario "Action qui ne s'applique pas"; Ctrl+N on the directory adds a person.
#[test]
fn ctrl_n_in_the_tree() {
    let mut harness = driver(directory());
    click(&mut harness, |h| tree_row(h, "Racine"));
    press(&mut harness, Modifiers::COMMAND, Key::N);
    assert!(!harness.state().state.is_modified());
    click(&mut harness, |h| tree_row(h, "Annuaire"));
    press(&mut harness, Modifiers::COMMAND, Key::N);
    assert!(harness.state().state.is_modified());
    assert_eq!(table_names(&harness.state().state).len(), 11);
}

/// Scenario "Échap".
#[test]
fn escape_closes_the_dialog() {
    let mut harness = driver(directory());
    click(&mut harness, |h| cell(h, "Dupont"));
    press(&mut harness, Modifiers::NONE, Key::Delete);
    assert!(harness.state().state.dialog().is_some());
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(harness.state().state.dialog(), None);
    assert!(table_names(&harness.state().state).contains(&"Dupont".to_owned()));
}

/// Supprimer chosen in the dialog: `Dupont` is gone from the table and the tree.
#[test]
fn deletion_from_the_dialog() {
    let mut harness = driver(directory());
    click(&mut harness, |h| cell(h, "Dupont"));
    click(&mut harness, |h| button(h, DELETE));
    // The button of the dialog, drawn over the window after the toolbar.
    let mut found = buttons(&harness, DELETE);
    assert_eq!(found.len(), 2);
    found.pop().expect("button of the dialog").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().state.dialog(), None);
    assert!(harness.query_by_label("Dupont").is_none());
    assert!(
        harness
            .get_by_role(Role::Tree)
            .query_by_label("Dupont")
            .is_none()
    );
    assert_eq!(selected(&harness.state().state), ["Durand"]);
}

/// Scenario "Ajout renseigné puis enregistré", on a copy of the directory.
#[test]
fn person_added_then_saved() {
    let dir = directory_copy();
    let mut harness = driver(AppState::open(&dir.path().join("app.json")));
    click(&mut harness, |h| button(h, ADD));
    harness.run();
    click(&mut harness, |h| {
        h.get_by_role(Role::Form)
            .get_by_role_and_label(Role::TextInput, "Nom")
    });
    for c in "Zola".chars() {
        harness
            .get_by_role(Role::Form)
            .get_by_role_and_label(Role::TextInput, "Nom")
            .type_text(&c.to_string());
        harness.run();
    }
    click(&mut harness, |h| button(h, "Appliquer"));
    harness.run();
    assert!(harness.state().state.window().title.starts_with('*'));
    press(&mut harness, Modifiers::COMMAND, Key::S);
    let state = &harness.state().state;
    assert!(
        !state.window().title.starts_with('*'),
        "{}",
        state.window().title
    );
    drop(harness);

    let mut again = AppState::open(&dir.path().join("app.json"));
    again.prepare();
    let names = table_names(&again);
    assert_eq!(names.len(), 11);
    assert!(names.contains(&"Zola".to_owned()), "{names:?}");
}

/// Scenarios "Bouton Supprimer et vider les références" and "Bouton Supprimer et garder les
/// identifiants": in the model editor, the dialog of the deletion of `Personne`, opened from
/// the context menu of the tree; each of the two buttons that delete gives its answer.
#[test]
fn answers_of_the_dialog_of_a_designated_object() {
    let mut harness = driver(crate::tests::model_editor());
    click(&mut harness, |h| tree_row(h, "Classe : Personne"));
    right_click(&mut harness, |h| tree_row(h, "Classe : Personne"));
    click(&mut harness, |h| h.get_by_label(DELETE));
    harness.run();
    assert!(harness.state().state.dialog().is_some());
    // From now on, the intents are recorded only: the dialog stays for the second button.
    harness.state_mut().dispatch = false;
    take_intents(&mut harness);
    for (label, fate) in [
        ("Supprimer et vider les références", LinkFate::Clear),
        ("Supprimer et garder les identifiants", LinkFate::Keep),
    ] {
        click(&mut harness, |h| button(h, label));
        assert_eq!(take_intents(&mut harness), [Intent::ConfirmDelete(fate)]);
    }
}

// --- Menus (specification `menus`) ---

/// Scenario "Premier champ d'un objet créé": the name of the person added takes the focus, once.
#[test]
fn first_field_of_an_object_created() {
    let _lock = lock_app_tests();
    let mut harness = driver(directory());
    let focused =
        |harness: &Harness<'_, Recorder>| (name_focused(harness), form_value(harness, "Nom"));
    // Scenario "Personne sélectionnée".
    click(&mut harness, |h| cell(h, "Dupont"));
    harness.run();
    assert_eq!(focused(&harness), (false, "Dupont".to_owned()));
    click(&mut harness, |h| button(h, ADD));
    harness.run();
    assert_eq!(focused(&harness), (true, String::new()));
    harness.event(egui::Event::Text("Martin".to_owned()));
    harness.run();
    assert_eq!(focused(&harness), (true, "Martin".to_owned()));
}

/// `true` if the field `Nom` of the form has the focus.
fn name_focused(harness: &Harness<'_, Recorder>) -> bool {
    let form = harness.get_by_role(Role::Form);
    form.get_by_role_and_label(Role::TextInput, "Nom")
        .is_focused()
}

/// Scenario "Vue formulaire sans classe": the form is drawn for the first time with the object
/// created.
#[test]
fn first_field_in_a_view_without_class() {
    let _lock = lock_app_tests();
    let mut app: serde_json::Value =
        serde_json::from_str(&crate::tests::test_file("annuaire/app.json")).expect("JSON");
    let form = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
    assert!(
        form.as_object_mut()
            .expect("a widget")
            .remove("class")
            .is_some()
    );
    let persons = crate::tests::test_file("annuaire/personnes.json");
    let mut harness = driver(crate::tests::directory_with(&app.to_string(), &persons));
    assert!(harness.query_by_role(Role::Form).is_none());
    click(&mut harness, |h| button(h, ADD));
    harness.run();
    assert!(name_focused(&harness));
}

/// Scenario "Création avec une copie modifiée": the focus comes once the dialog is answered.
#[test]
fn first_field_after_the_dialog() {
    use ortelia_presentation::{FormIntent, Resolution};
    let _lock = lock_app_tests();
    let mut state = crate::tests::show(directory(), "Dupont");
    let typed = crate::tests::field_intent(&state, "Prénom", |form, field| {
        form.type_intent(field, "Anne".into())
    });
    state.dispatch(typed);
    let mut harness = driver(state);
    let intent = Intent::action("personnes", "ajouter-personne");
    harness.state_mut().state.dispatch(intent);
    harness.run();
    assert!(harness.state().state.dialog().is_some());
    let answer = Intent::form("proprietes", FormIntent::Resolve(Resolution::Discard));
    harness.state_mut().state.dispatch(answer);
    harness.run();
    assert!(name_focused(&harness));
}

/// Puts the entries of the context menu of the tree of `app`, the application of design, in a
/// submenu.
fn put_in_submenu(app: &mut serde_json::Value) {
    let tree = &mut app["window"]["content"]["children"][0]["children"][0]["widget"];
    let entries = tree["contextMenu"].take();
    tree["contextMenu"] = serde_json::json!([
        { "_type_": "Menu", "label": "menu-affichage", "entries": entries } ]);
}

/// Scenario "Entrée d'un sous-menu contextuel": in a model editor whose context menu has a submenu,
/// a right click on the class `Personne`, then the submenu, then « Nouvel attribut ».
#[test]
fn entry_of_a_context_submenu() {
    let (_dir, state) = crate::tests::model_editor_edited(|app| {
        put_in_submenu(app);
    });
    let mut harness = recorder(state);
    right_click(&mut harness, |h| tree_row(h, "Classe : Personne"));
    take_intents(&mut harness);
    assert!(!has_entry(&harness, "Nouvel attribut"));
    // The menu of this name in the bar is above.
    click(&mut harness, |h| {
        (h.get_all_by_label("Affichage"))
            .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .expect("the submenu")
    });
    assert!(has_entry(&harness, "Nouvel attribut"));
    click(&mut harness, |h| h.get_by_label("Nouvel attribut"));
    assert_eq!(
        take_intents(&mut harness),
        [Intent::action("arbre", "nouvel-attribut")]
    );
    harness.run();
    assert!(!has_entry(&harness, "Nouvel attribut"), "menu closed");
}

/// Scenario "Bouton déroulant": the menu `Plus` of the toolbar opens its entry, whose click asks
/// the action.
#[test]
fn drop_down_button() {
    let mut app: serde_json::Value =
        serde_json::from_str(&crate::tests::test_file("annuaire/app.json")).expect("JSON");
    let table = &mut app["window"]["content"]["children"][1]["children"][0]["widget"];
    assert_eq!(table["_type_"], "Table");
    table["toolbar"] = serde_json::json!([{ "_type_": "Menu", "label": "plus", "entries": [
        { "_type_": "Item", "action": "ajouter-personne" } ] }]);
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    labels.push(
        serde_json::json!({ "_type_": "TextLabel", "key": "plus", "texts": [
        { "lang": "fr", "text": "Plus" }, { "lang": "en", "text": "More" } ] }),
    );
    let state = crate::tests::directory_with(
        &app.to_string(),
        &crate::tests::test_file("annuaire/personnes.json"),
    );
    assert_eq!(state.status_bar(), None);
    let mut harness = recorder(state);
    take_intents(&mut harness);
    assert!(!has_entry(&harness, ADD_ENTRY));
    click(&mut harness, |h| button(h, "Plus"));
    assert!(has_entry(&harness, ADD_ENTRY));
    click(&mut harness, |h| h.get_by_label(ADD_ENTRY));
    assert_eq!(
        take_intents(&mut harness),
        [Intent::action("personnes", "ajouter-personne")]
    );
}

/// Scenario "Action d'un sous-menu", end to end: the shortcut Ctrl+Shift+A of `nouvel-attribut`,
/// placed in a submenu of the tree, adds an attribute to the class selected in the tree.
#[test]
fn shortcut_of_an_action_of_a_submenu() {
    let (_dir, state) = crate::tests::model_editor_edited(|app| {
        let actions = app["actions"]["items"].as_array_mut().expect("actions");
        let action = actions
            .iter_mut()
            .find(|a| a["id"] == "nouvel-attribut")
            .expect("nouvel-attribut");
        action["shortcut"] = "Ctrl+Shift+A".into();
        put_in_submenu(app);
    });
    assert_eq!(state.status_bar(), None);
    let mut harness = driver(state);
    click(&mut harness, |h| tree_row(h, "Classe : Personne"));
    assert!(!harness.state().state.is_modified());
    press(&mut harness, Modifiers::COMMAND | Modifiers::SHIFT, Key::A);
    assert!(harness.state().state.is_modified());
}

/// The directory with the action `Quit` of shortcut `shortcut`, cited by the context menu of the
/// table.
fn with_quit(shortcut: &str) -> AppState {
    let mut app: serde_json::Value =
        serde_json::from_str(&crate::tests::test_file("annuaire/app.json")).expect("JSON");
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(serde_json::json!({ "_type_": "Quit", "id": "quitter", "shortcut": shortcut }));
    let table = &mut app["window"]["content"]["children"][1]["children"][0]["widget"];
    assert_eq!(table["_type_"], "Table");
    table["contextMenu"]
        .as_array_mut()
        .expect("context menu")
        .push(serde_json::json!({ "_type_": "Item", "action": "quitter" }));
    let state = crate::tests::directory_with(
        &app.to_string(),
        &crate::tests::test_file("annuaire/personnes.json"),
    );
    assert_eq!(state.status_bar(), None);
    state
}

/// A shortcut of the window with Shift, Ctrl+Shift+N, is not taken by the Ctrl+N of the table
/// that has the focus, which ignores the Shift in excess.
#[test]
fn window_shortcut_before_the_view() {
    let mut harness = recorder(with_quit("Ctrl+Shift+N"));
    click(&mut harness, |h| cell(h, "Dupont"));
    take_intents(&mut harness);
    press(&mut harness, Modifiers::COMMAND | Modifiers::SHIFT, Key::N);
    assert_eq!(take_intents(&mut harness), [Intent::RequestClose]);
    press(&mut harness, Modifiers::COMMAND, Key::N);
    assert_eq!(
        take_intents(&mut harness),
        [Intent::action("personnes", "ajouter-personne")]
    );
}

/// A shortcut of the window without Ctrl nor Alt, F4, acts outside a text field, and is left to
/// a text field that has the focus.
#[test]
fn window_shortcut_without_ctrl_in_a_field() {
    // `Dupont` shown before the harness, which only records the intents: the field is enabled.
    let mut harness = recorder(crate::tests::show(with_quit("F4"), "Dupont"));
    take_intents(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::F4);
    assert_eq!(take_intents(&mut harness), [Intent::RequestClose]);
    click(&mut harness, |h| {
        h.get_by_role(Role::Form)
            .get_by_role_and_label(Role::TextInput, "Nom")
    });
    take_intents(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::F4);
    assert_eq!(take_intents(&mut harness), []);
}
