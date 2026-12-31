//! Tests of the actions (specification `actions`, and the deltas of `labels`, `form-editing`
//! and `ui-texts`): when they apply, the toolbar, the context menu, the creation, the deletion
//! and its dialog, the selection after them, the texts of the shortcuts.

use serde_json::json;

use super::*;
use crate::test_support::{
    annuaire, click, click_with, column_of, declare_prepared_filters, directory_copy,
    directory_edited, form, open_dir, open_directory, outline, presentation_of, remove_labels,
    row_of, selected_names, send_to_table,
};
use crate::tree::tests::{labels as tree_labels, row as tree_row, tree, tree_intent};
use crate::{AttrId, FilterIntent, FormIntent, MainContent, TableIntent, TreeIntent, ViewRef};
use ortelia_model::document::Document;

const TABLE: &str = "personnes";
const TREE: &str = "arbre";
const FORM: &str = "proprietes";
const ADD: &str = "ajouter-personne";
const DELETE: &str = "supprimer-personne";

fn document(state: &AppState) -> &Document {
    state.app.as_ref().expect("app").context.document()
}

fn revision(state: &AppState) -> u64 {
    document(state).revision()
}

/// Runs the action `action` of the view `view`, then prepares the next frame.
fn act(state: &mut AppState, view: &str, action: &str) {
    state.dispatch(Intent::action(view, action));
    state.prepare();
}

fn dispatch(state: &mut AppState, intent: Intent) {
    state.dispatch(intent);
    state.prepare();
}

/// The name of `obj`, or an empty text without one.
fn name(state: &AppState, obj: ObjectId) -> String {
    let store = document(state).store();
    let attr = store
        .model()
        .class(store.class_of(obj))
        .attribute("nom")
        .expect("nom");
    match store.get(obj, attr) {
        ortelia_model::value::Value::Str(text) => text.to_owned(),
        _ => String::new(),
    }
}

/// The persons of the directory, in the order of the list.
fn persons(state: &AppState) -> Vec<ObjectId> {
    let document = document(state);
    let store = document.store();
    // From the root: `annuaire()` of the test support finds it through `Dupont`, maybe deleted.
    let root = document.root();
    let annuaire = store
        .model()
        .class(store.class_of(root))
        .reference("annuaire")
        .expect("annuaire");
    let Some(&directory) = store.children(root, annuaire).first() else {
        return Vec::new();
    };
    let reference = store
        .model()
        .class(store.class_of(directory))
        .reference("personnes")
        .expect("personnes");
    store.children(directory, reference).to_vec()
}

/// The names of the persons of the directory, in the order of the list; empty for a new one.
fn names(state: &AppState) -> Vec<String> {
    persons(state).into_iter().map(|p| name(state, p)).collect()
}

/// The person created last: the one without name.
fn new_person(state: &AppState) -> ObjectId {
    persons(state)
        .into_iter()
        .find(|&p| name(state, p).is_empty())
        .expect("a new person")
}

fn table(state: &AppState) -> crate::TableRef<'_> {
    match state.view(TABLE) {
        Some(ViewRef::Table(table)) => table,
        _ => panic!("no table"),
    }
}

fn tree_selected(state: &AppState) -> Vec<String> {
    let tree = tree(state);
    (0..tree.row_count())
        .filter(|&row| tree.is_selected(row))
        .map(|row| tree.label(row))
        .collect()
}

/// A click on the row `label` of the tree, with Ctrl if `toggle`.
fn click_tree(state: &mut AppState, label: &str, toggle: bool) {
    let row = tree_row(state, label);
    tree_intent(
        state,
        TreeIntent::ClickRow {
            row,
            toggle,
            range: false,
        },
    );
}

/// The object the form shows, by its name.
fn shown(state: &AppState) -> Option<String> {
    form(state, FORM).object().map(|obj| name(state, obj))
}

/// The labels of the entries of actions, submenus included, and whether each one is enabled.
fn entries(nodes: &[MenuNode<'_>]) -> Vec<(String, bool)> {
    let mut items = Vec::new();
    for node in nodes {
        match node {
            MenuNode::Item { label, enabled, .. } => items.push(((*label).to_owned(), *enabled)),
            MenuNode::Menu { entries: inner, .. } => items.extend(entries(inner)),
            MenuNode::Separator | MenuNode::Choice { .. } => {}
        }
    }
    items
}

/// Whether the action `action` applies in the view `view`, as its button or its menu entry says.
fn applies(state: &AppState, view: &str, action: &str) -> bool {
    let items = if view == TABLE {
        state.toolbar(view)
    } else {
        state.context_menu(view, None)
    };
    let intent = Intent::action(view, action);
    items
        .iter()
        .any(|node| matches!(node, MenuNode::Item { intent: i, enabled: true, .. } if *i == intent))
}

/// Sorts the table by `nom` alone, ascending.
fn sort_by_name(state: &mut AppState) {
    // The initial sort is `nom` then `prenom`: a click on `nom` sorts on it alone, descending
    // since it was ascending; a second click on another column, then on `nom`, gives it alone.
    dispatch(
        state,
        Intent::table(
            TABLE,
            TableIntent::SortBy {
                column: 1,
                add: false,
            },
        ),
    );
    dispatch(
        state,
        Intent::table(
            TABLE,
            TableIntent::SortBy {
                column: 0,
                add: false,
            },
        ),
    );
}

/// The attribute `name` of `Personne`.
fn attr(state: &AppState, name: &str) -> AttrId {
    let model = document(state).model();
    let personne = model.class_id("Personne").expect("Personne");
    model.class(personne).attribute(name).expect(name)
}

/// The first name of the person shown becomes `text` in the copy of the form, without Apply.
fn type_first_name(state: &mut AppState, text: &str) {
    let prenom = attr(state, "prenom");
    dispatch(
        state,
        Intent::form(
            FORM,
            FormIntent::Type {
                attr: prenom,
                text: text.to_owned(),
                format: None,
            },
        ),
    );
    dispatch(
        state,
        Intent::form(FORM, FormIntent::Commit { attr: prenom }),
    );
}

/// The first name of `obj` in the document.
fn first_name(state: &AppState, obj: ObjectId) -> String {
    match document(state).store().get(obj, attr(state, "prenom")) {
        ortelia_model::value::Value::Str(text) => text.to_owned(),
        other => panic!("{other:?}"),
    }
}

/// The directory with an action added, cited by the context menu of the tree.
fn with_tree_action(action: serde_json::Value) -> AppState {
    let dir = directory_edited(|app| {
        let id = action["id"].clone();
        app["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .push(action);
        app["window"]["content"]["children"][0]["widget"]["contextMenu"] =
            json!([{ "_type_": "Item", "action": id }]);
    });
    let state = open_dir(&dir);
    // The folder is only read at the opening.
    drop(dir);
    state
}

// --- When an action applies ---

/// Scenario "Table de l'annuaire": with or without selection.
#[test]
fn creation_applies_in_the_table() {
    let mut state = open_directory();
    assert!(applies(&state, TABLE, ADD));
    click(&mut state, TABLE, "Dupont");
    assert!(applies(&state, TABLE, ADD));
}

/// Scenario "Annuaire absent".
#[test]
fn creation_without_directory() {
    let mut state = open_directory();
    let directory = annuaire(&state);
    let app = state.app.as_mut().expect("app");
    app.context
        .document_mut()
        .edit()
        .delete(directory)
        .expect("delete");
    state.prepare();
    assert!(!applies(&state, TABLE, ADD));
    assert_eq!(
        entries(&state.toolbar(TABLE))[0],
        ("Ajouter une personne".to_owned(), false)
    );
}

/// Scenarios "Annuaire sélectionné", "Autre classe" and "Plusieurs objets".
#[test]
fn creation_applies_in_the_tree() {
    let mut state = open_directory();
    click_tree(&mut state, "Annuaire", false);
    assert!(applies(&state, TREE, ADD));
    click_tree(&mut state, "Racine", false);
    assert!(!applies(&state, TREE, ADD));
    click_tree(&mut state, "Annuaire", false);
    click_tree(&mut state, "Dupont", true);
    assert!(!applies(&state, TREE, ADD));
}

/// Scenario "Référence simple remplie".
#[test]
fn single_reference_full() {
    let mut state = with_tree_action(json!({ "_type_": "Create", "id": "a", "label": "a",
        "owner": "Racine", "reference": "annuaire", "class": "Annuaire" }));
    click_tree(&mut state, "Racine", false);
    assert!(!applies(&state, TREE, "a"));
}

/// Scenarios "Personnes sélectionnées", "Classe différente" and "Sélection vide".
#[test]
fn deletion_applies() {
    let mut state = open_directory();
    assert!(!applies(&state, TABLE, DELETE));
    click(&mut state, TABLE, "Dupont");
    click_with(&mut state, TABLE, "Martin", true, false);
    assert!(applies(&state, TABLE, DELETE));
    click_tree(&mut state, "Annuaire", false);
    click_tree(&mut state, "Dupont", true);
    assert!(!applies(&state, TREE, DELETE));
}

/// Scenario "Racine sélectionnée".
#[test]
fn root_never_deleted() {
    let mut state = with_tree_action(json!({ "_type_": "Delete", "id": "d", "label": "d" }));
    click_tree(&mut state, "Racine", false);
    assert!(!applies(&state, TREE, "d"));
    click_tree(&mut state, "Annuaire", false);
    assert!(applies(&state, TREE, "d"));
}

/// Scenario "Liste dont les objets ne se suppriment pas": alone, or with another object.
#[test]
fn objects_of_a_list_kept() {
    let dir = directory_edited(|app| {
        let actions = app["actions"]["items"].as_array_mut().expect("actions");
        actions.push(json!({ "_type_": "Delete", "id": "d", "label": "d" }));
        let content = &mut app["window"]["content"]["children"];
        content[0]["widget"]["contextMenu"] = json!([{ "_type_": "Item", "action": "d" }]);
        let presentations = app["presentations"]["items"].as_array_mut().expect("list");
        let directory = presentations.iter_mut().find(|p| p["class"] == "Annuaire");
        directory.expect("Annuaire")["features"] =
            json!([ { "path": "personnes", "removable": false } ]);
    });
    let mut state = open_dir(&dir);
    click_tree(&mut state, "Dupont", false);
    assert!(!applies(&state, TREE, "d"));
    click_tree(&mut state, "Annuaire", true);
    assert!(!applies(&state, TREE, "d"));
    click_tree(&mut state, "Annuaire", false);
    assert!(applies(&state, TREE, "d"));
    click(&mut state, TABLE, "Dupont");
    assert!(!applies(&state, TABLE, DELETE));
}

// --- Toolbar ---

/// Scenarios "Bandeau de l'annuaire" and "Bouton actif après une sélection"; a view without
/// toolbar has none.
#[test]
fn toolbar_of_the_directory() {
    let mut state = open_directory();
    assert_eq!(
        entries(&state.toolbar(TABLE)),
        [
            ("Ajouter une personne".to_owned(), true),
            ("Supprimer".to_owned(), false)
        ]
    );
    click(&mut state, TABLE, "Dupont");
    assert_eq!(
        entries(&state.toolbar(TABLE))[1],
        ("Supprimer".to_owned(), true)
    );
    assert!(state.toolbar(TREE).is_empty());
    assert!(state.toolbar(FORM).is_empty());
}

/// Scenario "Libellé d'une action": the label in English.
#[test]
fn toolbar_in_english() {
    let mut state = open_directory();
    dispatch(&mut state, Intent::SetLanguage("en".to_owned()));
    let labels: Vec<String> = entries(&state.toolbar(TABLE))
        .into_iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(labels, ["Add a person", "Delete"]);
}

/// Scenario "Libellé d'une action manquant".
#[test]
fn missing_label_of_an_action() {
    let dir = directory_edited(|app| remove_labels(app, "fr", &["action-supprimer-personne"]));
    let state = open_dir(&dir);
    let missing = &state.app.as_ref().expect("app").missing_labels;
    assert_eq!(missing, &["action-supprimer-personne"]);
    assert_eq!(
        entries(&state.toolbar(TABLE))[1].0,
        "#action-supprimer-personne#"
    );
}

/// An action that no widget proposes has no label looked up: its missing label is not
/// reported.
#[test]
fn label_of_an_action_not_proposed() {
    let dir = directory_edited(|app| {
        app["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .push(json!({ "_type_": "Delete", "id": "d", "label": "action-d" }));
    });
    let state = open_dir(&dir);
    assert!(state.app.as_ref().expect("app").missing_labels.is_empty());
}

// --- Texts of the shortcuts ---

/// Scenarios "Raccourcis en français" and "Raccourcis en anglais".
#[test]
fn names_of_the_keys() {
    let catalog = Catalog::new();
    let text = |shortcut: &str, language| {
        shortcut_text(
            Shortcut::parse(shortcut).expect("shortcut"),
            &catalog,
            language,
        )
    };
    assert_eq!(text("Delete", TextLanguage::French), "Suppr");
    assert_eq!(text("Ctrl+Shift+N", TextLanguage::French), "Ctrl+Maj+N");
    assert_eq!(text("Insert", TextLanguage::French), "Inser");
    assert_eq!(text("Alt+F4", TextLanguage::French), "Alt+F4");
    assert_eq!(text("Delete", TextLanguage::English), "Delete");
    assert_eq!(text("Ctrl+Shift+N", TextLanguage::English), "Ctrl+Shift+N");
    assert_eq!(text("Ctrl+7", TextLanguage::English), "Ctrl+7");
}

/// The shortcuts of a view, the most precise first; the texts follow the language.
#[test]
fn shortcuts_of_a_view() {
    let mut state = open_directory();
    let shortcuts: Vec<(String, &str)> = state
        .shortcuts(TABLE)
        .iter()
        .map(|s| (s.shortcut.to_string(), s.action))
        .collect();
    assert_eq!(
        shortcuts,
        [("Ctrl+N".to_owned(), ADD), ("Delete".to_owned(), DELETE)]
    );
    assert!(state.shortcuts(FORM).is_empty());
    click(&mut state, TABLE, "Dupont");
    dispatch(&mut state, Intent::SetLanguage("en".to_owned()));
    let menu = state.context_menu(TABLE, Some(row_of(&state, TABLE, "Dupont")));
    assert_eq!(outline(&menu)[1], "Delete (Delete)");
}

// --- Creation ---

/// Scenario "Après la personne sélectionnée".
#[test]
fn created_after_the_person_selected() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Martin");
    let before = revision(&state);
    act(&mut state, TABLE, ADD);
    let names = names(&state);
    assert_eq!(names.len(), 11);
    assert_eq!(names[2], "");
    assert_eq!(revision(&state), before + 1);
    // Without any value.
    let created = persons(&state)[2];
    let store = document(&state).store();
    let class = store.model().class(store.class_of(created));
    assert!(
        class
            .attributes()
            .iter()
            .all(|a| store.get(created, a.id()) == ortelia_model::value::Value::Unset)
    );
}

/// Scenarios "Sans sélection" and "Depuis l'arbre".
#[test]
fn created_at_the_end() {
    let mut state = open_directory();
    act(&mut state, TABLE, ADD);
    assert_eq!(names(&state)[10], "");

    let mut state = open_directory();
    click_tree(&mut state, "Annuaire", false);
    act(&mut state, TREE, ADD);
    assert_eq!(names(&state)[10], "");
}

/// Scenario "Personne créée dans l'annuaire": from the table.
#[test]
fn person_created_in_the_table() {
    let mut state = open_directory();
    sort_by_name(&mut state);
    click(&mut state, TABLE, "Martin");
    let moves = table(&state).cursor_moves();
    act(&mut state, TABLE, ADD);
    let created = new_person(&state);
    let table = table(&state);
    let last = table.row_count() - 1;
    assert_eq!(table.object(last), Some(created));
    assert!(table.is_selected(last));
    assert_eq!((0..=last).filter(|&r| table.is_selected(r)).count(), 1);
    assert_eq!(table.cursor_row(), Some(last));
    assert_ne!(table.cursor_moves(), moves);
    assert_eq!(form(&state, FORM).object(), Some(created));
    assert_eq!(shown(&state).as_deref(), Some(""));
    assert_eq!(tree_selected(&state), ["Personne"]);
}

/// Scenario "Filtre d'une colonne effacé".
#[test]
fn filter_of_a_column_cleared() {
    let dir = directory_edited(|app| {
        presentation_of(app, "Personne")["table"]["columnFilter"] = true.into();
    });
    let mut state = open_dir(&dir);
    let column = column_of(&state, "Situation");
    for intent in [
        FilterIntent::Toggle { column },
        FilterIntent::KeepAll { kept: false },
    ] {
        send_to_table(&mut state, TABLE, TableIntent::Filter(intent));
    }
    assert_eq!(table(&state).row_count(), 0);
    act(&mut state, TABLE, ADD);
    let table = table(&state);
    assert!(!table.is_filtered(column) && table.open_filter().is_none());
    let created = new_person(&state);
    assert!((0..table.row_count()).any(|row| table.object(row) == Some(created)));
}

/// Scenario "Filtre préparé enlevé".
#[test]
fn prepared_filter_removed() {
    let mut state = open_dir(&directory_edited(|app| {
        declare_prepared_filters(app, "maries");
    }));
    assert_eq!(table(&state).row_count(), 3);
    act(&mut state, TABLE, ADD);
    let table = table(&state);
    assert_eq!((table.chosen_filter(), table.row_count()), (None, 11));
    let created = new_person(&state);
    let row = (0..11).find(|&row| table.object(row) == Some(created));
    assert!(table.is_selected(row.expect("its row")));
}

/// Scenario "Filtre effacé".
#[test]
fn filter_cleared() {
    let mut state = open_directory();
    dispatch(
        &mut state,
        Intent::table(TABLE, TableIntent::SetFilter("dup".to_owned())),
    );
    assert_eq!(table(&state).counter().as_deref(), Some("1 / 10"));
    act(&mut state, TABLE, ADD);
    let table = table(&state);
    assert_eq!(table.filter(), Some(""));
    assert_eq!(table.counter().as_deref(), Some("11 / 11"));
    let created = new_person(&state);
    let row = (0..table.row_count())
        .find(|&r| table.object(r) == Some(created))
        .expect("row");
    assert!(table.is_selected(row));
}

/// Scenario "Personne créée sous l'annuaire replié".
#[test]
fn person_created_in_the_tree() {
    let mut state = open_directory();
    let row = tree_row(&state, "Annuaire");
    dispatch(&mut state, Intent::tree(TREE, TreeIntent::Toggle { row }));
    assert_eq!(tree_labels(&state), ["Racine", "Annuaire"]);
    click_tree(&mut state, "Annuaire", false);
    let moves = tree(&state).cursor_moves();
    act(&mut state, TREE, ADD);
    let labels = tree_labels(&state);
    assert_eq!(labels.len(), 13);
    assert_eq!(labels.last().map(String::as_str), Some("Personne"));
    let tree = tree(&state);
    assert_eq!(tree_selected(&state), ["Personne"]);
    assert_eq!(tree.cursor_row(), Some(12));
    assert_ne!(tree.cursor_moves(), moves);
    let created = new_person(&state);
    let table = table(&state);
    let rows: Vec<usize> = (0..table.row_count())
        .filter(|&r| table.is_selected(r))
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(table.object(rows[0]), Some(created));
    assert_eq!(form(&state, FORM).object(), Some(created));
}

/// Scenario "Ctrl+N pendant la boîte des modifications non appliquées"; an action not
/// proposed by the view, or that does not apply, does nothing either.
#[test]
fn no_action_over_a_dialog() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    type_first_name(&mut state, "Anne");
    click(&mut state, TABLE, "Martin");
    state.prepare();
    assert!(state.dialog().is_some());
    let before = revision(&state);
    act(&mut state, TABLE, ADD);
    assert_eq!(revision(&state), before);

    let mut state = open_directory();
    let before = revision(&state);
    act(&mut state, FORM, ADD);
    act(&mut state, TABLE, "inconnue");
    click_tree(&mut state, "Racine", false);
    act(&mut state, TREE, ADD);
    assert_eq!(revision(&state), before);
}

/// Scenario "Astérisque après une création".
#[test]
fn asterisk_after_a_creation() {
    let mut state = open_directory();
    assert!(!state.window().title.starts_with('*'));
    act(&mut state, TABLE, ADD);
    assert!(
        state.window().title.starts_with('*'),
        "{}",
        state.window().title
    );
}

/// Scenario "Ajout pendant une modification" (form-editing).
#[test]
fn creation_with_a_modified_copy() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    let dupont = form(&state, FORM).object().expect("Dupont");
    type_first_name(&mut state, "Marie-Anne");
    act(&mut state, TABLE, ADD);
    let dialog = state.dialog().expect("dialog of the unapplied changes");
    let apply = dialog.buttons[0].intent.clone();
    dispatch(&mut state, apply);
    assert_eq!(first_name(&state, dupont), "Marie-Anne");
    assert_eq!(names(&state).len(), 11);
    assert_eq!(form(&state, FORM).object(), Some(new_person(&state)));
}

// --- Deletion ---

/// Scenarios "Boîte ouverte", "Suppression confirmée", and "Une personne en français"
/// (ui-texts).
#[test]
fn deletion_confirmed() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    let before = revision(&state);
    act(&mut state, TABLE, DELETE);
    assert_eq!(revision(&state), before);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Supprimer");
    assert_eq!(dialog.lines, ["Supprimer « Dupont » ?"]);
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(buttons, ["Supprimer", "Annuler"]);
    assert_eq!(
        dialog.buttons[0].intent,
        Intent::ConfirmDelete(LinkFate::Keep)
    );
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(state.dialog(), None);
    let names = names(&state);
    assert_eq!(names.len(), 9);
    assert!(!names.contains(&"Dupont".to_owned()));
    assert_eq!(revision(&state), before + 1);
}

/// Scenario "Suppression annulée".
#[test]
fn deletion_cancelled() {
    let mut state = open_directory();
    let before = revision(&state);
    click(&mut state, TABLE, "Dupont");
    act(&mut state, TABLE, DELETE);
    let cancel = state.dialog().expect("dialog").buttons[1].intent.clone();
    assert_eq!(cancel, Intent::CloseDialog);
    dispatch(&mut state, cancel);
    assert_eq!(state.dialog(), None);
    assert!(names(&state).contains(&"Dupont".to_owned()));
    assert_eq!(revision(&state), before);
    // The deletion no longer waits.
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(revision(&state), before);
}

/// Scenario "Ligne suivante".
#[test]
fn next_row_selected_after_deletion() {
    let mut state = open_directory();
    sort_by_name(&mut state);
    click(&mut state, TABLE, "Dupont");
    click_with(&mut state, TABLE, "Durand", true, false);
    act(&mut state, TABLE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(selected_names(&state, TABLE), ["Garcia"]);
    assert_eq!(shown(&state).as_deref(), Some("Garcia"));
}

/// Scenario "Dernière ligne".
#[test]
fn previous_row_selected_after_deletion() {
    let mut state = open_directory();
    sort_by_name(&mut state);
    click(&mut state, TABLE, "Robert");
    act(&mut state, TABLE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(selected_names(&state, TABLE), ["Richard"]);
}

/// Scenario "Toutes les lignes".
#[test]
fn nothing_selected_after_deleting_all() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    let last = table(&state).row_count() - 1;
    dispatch(
        &mut state,
        Intent::table(
            TABLE,
            TableIntent::ClickRow {
                row: last,
                toggle: false,
                range: true,
            },
        ),
    );
    click(&mut state, TABLE, "Dupont");
    let all = table(&state).row_count();
    for row in 0..all {
        let selected = table(&state).is_selected(row);
        if !selected {
            dispatch(
                &mut state,
                Intent::table(
                    TABLE,
                    TableIntent::ClickRow {
                        row,
                        toggle: true,
                        range: false,
                    },
                ),
            );
        }
    }
    assert_eq!(selected_names(&state, TABLE).len(), 10);
    act(&mut state, TABLE, DELETE);
    assert_eq!(
        state.dialog().expect("dialog").lines,
        ["Supprimer les 10 objets sélectionnés ?"]
    );
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert!(names(&state).is_empty());
    assert_eq!(form(&state, FORM).object(), None);
}

/// Scenario "Frère suivant".
#[test]
fn next_sibling_selected_after_deletion() {
    let mut state = open_directory();
    click_tree(&mut state, "Martin", false);
    act(&mut state, TREE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(tree_selected(&state), ["Bernard"]);
    assert_eq!(selected_names(&state, TABLE), ["Bernard"]);
    assert_eq!(shown(&state).as_deref(), Some("Bernard"));
}

/// Scenario "Dernier enfant".
#[test]
fn previous_sibling_selected_after_deletion() {
    let mut state = open_directory();
    click_tree(&mut state, "Garcia", false);
    act(&mut state, TREE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(tree_selected(&state), ["Lefebvre"]);
}

/// Scenario "Plus de frère".
#[test]
fn parent_selected_after_deletion() {
    let mut state = open_directory();
    click_tree(&mut state, "Dupont", false);
    let last = tree(&state).row_count() - 1;
    dispatch(
        &mut state,
        Intent::tree(
            TREE,
            TreeIntent::ClickRow {
                row: last,
                toggle: false,
                range: true,
            },
        ),
    );
    assert_eq!(tree_selected(&state).len(), 10);
    act(&mut state, TREE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(tree_selected(&state), ["* Annuaire"]);
}

/// Scenario "Copie modifiée d'une personne supprimée" (form-editing).
#[test]
fn shown_object_deleted() {
    let mut state = open_directory();
    sort_by_name(&mut state);
    click(&mut state, TABLE, "Dupont");
    type_first_name(&mut state, "Marie-Anne");
    act(&mut state, TABLE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(state.dialog(), None);
    assert_eq!(shown(&state).as_deref(), Some("Durand"));
}

/// Scenarios "Personne en anglais", "Plusieurs personnes en anglais" and "Plusieurs personnes
/// en français".
#[test]
fn texts_of_the_dialog() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    click_with(&mut state, TABLE, "Martin", true, false);
    act(&mut state, TABLE, DELETE);
    assert_eq!(
        state.dialog().expect("dialog").lines,
        ["Supprimer les 2 objets sélectionnés ?"]
    );
    dispatch(&mut state, Intent::CloseDialog);

    dispatch(&mut state, Intent::SetLanguage("en".to_owned()));
    click_with(&mut state, TABLE, "Petit", true, false);
    act(&mut state, TABLE, DELETE);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.lines, ["Delete the 3 selected objects?"]);
    assert_eq!(dialog.title, "Delete");
    dispatch(&mut state, Intent::CloseDialog);

    click(&mut state, TABLE, "Dupont");
    act(&mut state, TABLE, DELETE);
    assert_eq!(
        state.dialog().expect("dialog").lines,
        ["Delete \"Dupont\"?"]
    );
    // The language changed while the dialog is shown: its text follows.
    dispatch(&mut state, Intent::SetLanguage("fr".to_owned()));
    assert_eq!(
        state.dialog().expect("dialog").lines,
        ["Supprimer « Dupont » ?"]
    );
}

/// Scenario "Objet avec contenu"; the directory deleted with its persons.
#[test]
fn object_with_content() {
    let mut state = with_tree_action(json!({ "_type_": "Delete", "id": "d", "label": "d" }));
    click_tree(&mut state, "Annuaire", false);
    act(&mut state, TREE, "d");
    assert_eq!(
        state.dialog().expect("dialog").lines,
        ["Supprimer « Annuaire » et tout son contenu ?"]
    );
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    assert_eq!(tree_labels(&state), ["Racine"]);
    assert_eq!(tree_selected(&state), ["Racine"]);
    assert_eq!(table(&state).total_count(), 0);
}

/// Scenario "Suppression enregistrée".
#[test]
fn deletion_saved() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    click(&mut state, TABLE, "Dupont");
    click_with(&mut state, TABLE, "Martin", true, false);
    act(&mut state, TABLE, DELETE);
    dispatch(&mut state, Intent::ConfirmDelete(LinkFate::Keep));
    dispatch(&mut state, Intent::Save);
    assert!(!state.is_modified());
    let again = open_dir(&dir);
    let names = names(&again);
    assert_eq!(names.len(), 8);
    assert!(!names.contains(&"Dupont".to_owned()) && !names.contains(&"Martin".to_owned()));
    assert!(matches!(again.content(), MainContent::Layout(_)));
}

// --- Default values (specification `default-values`) ---

/// The annuaire in a temporary folder, whose `Personne.contact_autorise` declares the default
/// value `true`, with the subclass `Employe` of `Personne`, and `app.json` changed by `edit`.
fn directory_with_default(edit: impl FnOnce(&mut serde_json::Value)) -> tempfile::TempDir {
    let dir = directory_edited(edit);
    let model = crate::test_support::test_file("annuaire/annuaire.model.json")
        .replace(
            r#"{ "name": "contact_autorise", "type": "Boolean" }"#,
            r#"{ "name": "contact_autorise", "type": "Boolean", "defaultValue": "true" }"#,
        )
        .replace(
            r#""classes": ["#,
            r#""classes": [ { "name": "Employe", "superClass": "Personne" },"#,
        );
    assert!(model.contains(r#""defaultValue": "true""#) && model.contains("Employe"));
    std::fs::write(dir.path().join("annuaire.model.json"), model).expect("write");
    dir
}

/// The value of `contact_autorise` of `obj`.
fn contact(state: &AppState, obj: ObjectId) -> ortelia_model::value::Value<'_> {
    document(state)
        .store()
        .get(obj, attr(state, "contact_autorise"))
}

/// Scenarios "Personne créée avec une valeur par défaut" and "Valeurs par défaut dans la même
/// transaction".
#[test]
fn person_created_with_a_default_value() {
    let dir = directory_with_default(|_| {});
    let mut state = open_dir(&dir);
    let before = revision(&state);
    act(&mut state, TABLE, ADD);
    assert_eq!(revision(&state), before + 1);
    let created = new_person(&state);
    assert_eq!(
        contact(&state, created),
        ortelia_model::value::Value::Bool(true)
    );
    let store = document(&state).store();
    let class = store.model().class(store.class_of(created));
    let contact_attr = attr(&state, "contact_autorise");
    assert!(
        class
            .attributes()
            .iter()
            .filter(|a| a.id() != contact_attr)
            .all(|a| store.get(created, a.id()) == ortelia_model::value::Value::Unset)
    );
    assert_eq!(shown(&state).as_deref(), Some(""));
    assert_eq!(
        crate::form::tests::value(&state, "contact_autorise"),
        crate::FieldValue::Check(Some(true))
    );
    let changes = &document(&state)
        .journal()
        .last()
        .expect("transaction")
        .changes;
    assert!(
        matches!(
            changes.as_slice(),
            [
                ortelia_model::document::Change::Created { obj, .. },
                ortelia_model::document::Change::Set { obj: set, attr, .. },
            ] if *obj == created && *set == created && *attr == contact_attr
        ),
        "{changes:?}"
    );
}

/// Scenario "Attribut hérité": the action creates an `Employe`.
#[test]
fn inherited_default_value() {
    let dir = directory_with_default(|app| {
        let action = app["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .iter_mut()
            .find(|action| action["id"] == ADD)
            .expect(ADD);
        action["class"] = json!("Employe");
    });
    let mut state = open_dir(&dir);
    act(&mut state, TABLE, ADD);
    let created = new_person(&state);
    let store = document(&state).store();
    assert_eq!(
        store.model().class(store.class_of(created)).name(),
        "Employe"
    );
    assert_eq!(
        contact(&state, created),
        ortelia_model::value::Value::Bool(true)
    );
}

/// Scenario "Valeur par défaut enregistrée".
#[test]
fn default_value_saved() {
    let dir = directory_with_default(|_| {});
    let mut state = open_dir(&dir);
    act(&mut state, TABLE, ADD);
    dispatch(&mut state, Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(dir.path().join("personnes.json")).expect("read");
    let persons: serde_json::Value = serde_json::from_str(&text).expect("json");
    let created = persons
        .as_array()
        .expect("persons")
        .iter()
        .find(|person| person.get("nom").is_none())
        .expect("the new person");
    // `_type_` too: the subclass `Employe` makes the list polymorphic.
    assert_eq!(
        created,
        &json!({ "_type_": "Personne", "contact_autorise": true })
    );
}

/// Scenario "Attribut absent d'un fichier lu": `Moreau` has no `contact_autorise` in the file.
#[test]
fn no_default_value_when_reading() {
    let dir = directory_with_default(|_| {});
    let state = open_dir(&dir);
    let moreau = persons(&state)
        .into_iter()
        .find(|&p| name(&state, p) == "Moreau")
        .expect("Moreau");
    assert_eq!(contact(&state, moreau), ortelia_model::value::Value::Unset);
    assert!(!state.is_modified());
}

// --- Context menu ---

/// Scenarios "Menu de l'annuaire dans l'arbre", "Menu d'une personne dans l'arbre" and "Pas de
/// menu sur la racine": computed for the selection the right click will give.
#[test]
fn context_menu_of_the_tree() {
    let state = open_directory();
    let menu = |label: &str| {
        let row = tree_row(&state, label);
        entries(&state.context_menu(TREE, Some(row)))
            .into_iter()
            .map(|(label, enabled)| {
                assert!(enabled);
                label
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(menu("Annuaire"), ["Ajouter une personne"]);
    assert_eq!(menu("Dupont"), ["Supprimer"]);
    assert!(menu("Racine").is_empty());
    // Nothing changed.
    assert!(tree_selected(&state).is_empty());
    assert!(state.context_menu(FORM, None).is_empty());
}

/// Scenario "Ligne non sélectionnée".
#[test]
fn context_click_on_a_row_not_selected() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    let row = row_of(&state, TABLE, "Martin");
    assert!(!state.context_menu(TABLE, Some(row)).is_empty());
    dispatch(
        &mut state,
        Intent::table(TABLE, TableIntent::ContextClick { row }),
    );
    assert_eq!(selected_names(&state, TABLE), ["Martin"]);
    assert_eq!(shown(&state).as_deref(), Some("Martin"));
}

/// Scenario "Ligne d'une sélection multiple"; the same in the tree.
#[test]
fn context_click_on_a_row_selected() {
    let mut state = open_directory();
    click(&mut state, TABLE, "Dupont");
    click_with(&mut state, TABLE, "Martin", true, false);
    let row = row_of(&state, TABLE, "Martin");
    dispatch(
        &mut state,
        Intent::table(TABLE, TableIntent::ContextClick { row }),
    );
    assert_eq!(selected_names(&state, TABLE), ["Dupont", "Martin"]);

    let row = tree_row(&state, "Martin");
    dispatch(
        &mut state,
        Intent::tree(TREE, TreeIntent::ContextClick { row }),
    );
    assert_eq!(tree_selected(&state), ["Dupont", "Martin"]);
    let row = tree_row(&state, "Annuaire");
    dispatch(
        &mut state,
        Intent::tree(TREE, TreeIntent::ContextClick { row }),
    );
    assert_eq!(tree_selected(&state), ["Annuaire"]);
}

/// Scenario "Menu de la table en français".
#[test]
fn context_menu_of_the_table() {
    let state = open_directory();
    let row = row_of(&state, TABLE, "Dupont");
    assert_eq!(
        outline(&state.context_menu(TABLE, Some(row))),
        ["Ajouter une personne (Ctrl+N)", "Supprimer (Suppr)"]
    );
    // Outside the rows, without selection: only the creation.
    let menu = state.context_menu(TABLE, None);
    assert_eq!(entries(&menu), [("Ajouter une personne".to_owned(), true)]);
}
