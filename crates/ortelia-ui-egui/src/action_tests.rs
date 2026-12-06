//! Tests of the actions in the interface, without a screen (specification `actions`): the
//! toolbar of the table, the context menus of the table and the tree, the shortcuts, the dialog
//! of a deletion, and the directory end to end.

use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, HarnessBuilder, Node};
use ortelia_presentation::{AppState, Cell, Intent, LinkFate, TreeIntent, ViewRef};

use crate::selection_tests::form_value;
use crate::tests::{
    Recorder, WINDOW, cell, directory, directory_copy, dispatcher_of, recorder_of, take_intents,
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
        .map(|row| match table.cell(row, 0) {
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
        .map(|row| match table.cell(row, 0) {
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
