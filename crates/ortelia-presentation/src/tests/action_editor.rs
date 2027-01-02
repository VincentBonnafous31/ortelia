//! Tests of the editor of the actions (specification `action-editor`) and of the menu entries
//! that go away with their action, in the window of design of a copy of the directory.

use std::collections::HashSet;

use ortelia_model::validation::Severity;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::chooser::tests::{rows, store};
use crate::form::{FormCell, FormIntent, RowLine};
use crate::test_support::{
    add_cards, cell_labelled, form, icon_name, select_named_row, shown_labels,
};
use crate::tests::config_paths::{
    At, add, apply, button, content, design, directory_with, link, new_application, no_problem,
    open, text,
};
use crate::tests::content::revision;
use crate::tests::design_config::editor;
use crate::tests::label_editor::{
    click_problem, column_texts, edit_json, filter, headers, label_rows, remove_row, row_with,
    saved, selected_text, type_label,
};
use crate::tests::model_editor::{FORM, form_intent, problems, select};
use crate::tree::tests::{labels, row, tree};
use crate::{AppState, Intent, TreeDetail};

const ACTIONS: &str = "Actions";
const ID: &str = "Identifiant";
const ADD: &str = "ajouter-personne";
const DELETE: &str = "supprimer-personne";

/// The kinds of action, in the order of the button that adds.
const KINDS: [&str; 17] = [
    "Create",
    "Delete",
    "NewSource",
    "OpenSource",
    "ReloadSource",
    "SaveSource",
    "SaveSourceAs",
    "SaveAll",
    "Quit",
    "ToggleDesign",
    "SyncLabels",
    "SyncPresentations",
    "ImportModel",
    "ExportCsv",
    "ExportJson",
    "ExportXml",
    "OpenWindow",
];

/// The directory in design mode, its `app.json` changed by `edit` before, the node of the actions
/// selected.
fn both_windows(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let (dir, mut state) = directory_with(|dir| edit_json(&dir.join("app.json"), edit));
    select(design(&mut state), ACTIONS);
    (dir, state)
}

fn actions() -> (TempDir, AppState) {
    let (dir, mut state) = editor();
    select(&mut state, ACTIONS);
    (dir, state)
}

fn ids(state: &AppState) -> Vec<String> {
    column_texts(state, ID)
}

fn action_row(state: &AppState, id: &str) -> RowLine {
    row_with(state, ID, id)
}

fn remove(state: &mut AppState, id: &str) {
    let line = action_row(state, id);
    remove_row(state, &line);
}

/// The title of the settings under the table.
fn title(state: &AppState) -> Option<String> {
    let table = content(state, "items");
    match form(state, FORM).row_detail(&table).expect("a form") {
        TreeDetail::Invite(_) => None,
        TreeDetail::Object { title, .. } => title.map(str::to_owned),
    }
}

/// The value shown by the field `label` of the settings, or by the cell of this column.
fn value(state: &AppState, label: &str) -> String {
    text(state, At::Shown, label)
}

/// Adds an action of the kind `kind`, with its identifier and the text `label`.
fn add_action(state: &mut AppState, kind: &str, id: &str, label: &str) {
    add(state, "items", 0, kind);
    let line = action_row(state, "");
    type_label(state, line, ID, id);
    link(state, At::Shown, "Libellé", &format!("Texte : {label}"));
}

/// The toolbar of the table, its menu and that of the tree have the entries `expected`.
fn assert_entries(app: &mut Json, expected: &Json) {
    assert_eq!(&table_widget(app)["toolbar"], expected);
    assert_eq!(&table_widget(app)["contextMenu"], expected);
    assert_eq!(&tree_widget(app)["contextMenu"], expected);
}

/// Saves the configuration of the window of design, and gives what is written.
fn save(dir: &TempDir, state: &mut AppState) -> Json {
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let state = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    saved(dir)
}

fn item(action: &str) -> Json {
    json!({ "_type_": "Item", "action": action })
}

fn menu(entries: Json) -> Json {
    json!({ "_type_": "Menu", "label": "action-ajouter-personne", "entries": entries })
}

/// The widgets of the tree and of the table of the directory.
fn tree_widget(app: &mut Json) -> &mut Json {
    &mut app["window"]["content"]["children"][0]["widget"]
}

fn table_widget(app: &mut Json) -> &mut Json {
    &mut app["window"]["content"]["children"][1]["children"][0]["widget"]
}

// --- The node ---

/// Scenario « Nœud de l'annuaire ».
#[test]
fn one_node_for_the_actions() {
    let (_dir, state) = editor();
    let shown = labels(&state);
    let place = shown.iter().position(|l| l == ACTIONS).expect("a node");
    assert!(shown[place - 1].contains("personne"), "{shown:?}");
    assert_eq!(shown[place + 1], "Présentations");
    assert!(!tree(&state).expandable(row(&state, ACTIONS)));
    let of_action = |label: &&String| label.starts_with("Action : ");
    assert_eq!(shown.iter().find(of_action), None);
}

/// Scenario « Application neuve ».
#[test]
fn node_of_a_new_application() {
    let (_dir, mut state) = new_application();
    let editor = design(&mut state);
    select(editor, ACTIONS);
    assert_eq!(ids(editor), [""; 0]);
    no_problem(editor);
}

// --- The table and the settings ---

/// Scenarios « Actions de l'annuaire » and « Filtre ».
#[test]
fn actions_of_the_directory() {
    let (_dir, mut state) = actions();
    assert_eq!(headers(&state), [ID, "Libellé", "Raccourci"]);
    assert_eq!(ids(&state), [ADD, DELETE]);
    assert_eq!(icons(&state), ["action-creer", "action-supprimer"]);
    filter(&mut state, "suppr");
    assert_eq!(ids(&state), [DELETE]);
}

/// The icon of each row.
fn icons(state: &AppState) -> Vec<String> {
    let (cell, rows) = label_rows(state);
    let mut icons = (form(state, FORM).row_icons(&cell)).expect("a table with icons");
    let name = |row| {
        let icon = icons.icon(row).and_then(|icon| icon.icon);
        icon_name(state, icon.expect("an icon")).to_owned()
    };
    rows.iter().map(name).collect()
}

/// Scenarios « Genres proposés » and « Une icône par genre ».
#[test]
fn an_icon_for_each_kind() {
    let (_dir, mut state) = actions();
    let table = content(&state, "items");
    let buttons = form(&state, FORM).table_buttons(&table).expect("buttons");
    let offered: Vec<&str> = buttons
        .add
        .iter()
        .map(|add| add.class.expect("a kind"))
        .collect();
    assert_eq!(offered.len(), KINDS.len());
    assert!(offered[0].contains("Créer"), "{offered:?}");
    assert!(
        offered[10].contains("Synchroniser les libellés"),
        "{offered:?}"
    );
    for kind in KINDS {
        add(&mut state, "items", 0, kind);
    }
    let added: HashSet<String> = icons(&state).split_off(2).into_iter().collect();
    assert_eq!(added.len(), KINDS.len(), "{added:?}");
}

/// The labels of the settings under the table.
fn settings(state: &AppState) -> Vec<String> {
    shown_labels(&form(state, FORM))[1..].to_vec()
}

/// Scenarios « Création » and « Référence choisie ».
#[test]
fn settings_of_a_creation() {
    let (_dir, mut state) = actions();
    assert_eq!(title(&state), None);
    select_named_row(&mut state, ADD);
    assert_eq!(title(&state).as_deref(), Some("Créer"));
    let every = [
        ID,
        "Libellé",
        "Raccourci",
        "Classe du contenant",
        "Référence",
        "Classe",
    ];
    assert_eq!(settings(&state), every);
    assert_eq!(value(&state, ID), ADD);
    assert!(value(&state, "Classe du contenant").contains("Annuaire"));
    assert_eq!(value(&state, "Référence"), "personnes");
    assert_eq!(value(&state, "Classe"), "");
    assert!(button(&state, At::Shown, "Référence").is_some());
    open(&mut state, At::Shown, "Référence");
    assert!(rows(&state).iter().any(|l| l.contains("personnes")));
}

/// Scenario « Action sans autre réglage ».
#[test]
fn action_without_other_setting() {
    let (_dir, mut state) = actions();
    add(&mut state, "items", 0, "Quit");
    assert_eq!(title(&state).as_deref(), Some("Quitter"));
    assert_eq!(settings(&state), [ID, "Libellé", "Raccourci"]);
}

/// Scenario « Suppression ajoutée ».
#[test]
fn deletion_added() {
    let (dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    add_action(editor, "Delete", "effacer", "action-supprimer-personne");
    let line = action_row(editor, "effacer");
    type_label(editor, line, "Raccourci", "Ctrl+E");
    apply(editor);
    no_problem(editor);
    let app = save(&dir, &mut state);
    assert_eq!(
        app["actions"]["items"][2],
        json!({ "_type_": "Delete", "id": "effacer", "label": "action-supprimer-personne",
            "shortcut": "Ctrl+E" })
    );
}

/// Scenario « Ouverture d'une fenêtre ajoutée ».
#[test]
fn opening_of_a_window_added() {
    let (dir, mut state) = both_windows(add_cards);
    let editor = design(&mut state);
    add(editor, "items", 0, "OpenWindow");
    let line = action_row(editor, "");
    type_label(editor, line, ID, "ouvrir");
    assert_eq!(title(editor).as_deref(), Some("Ouvrir une fenêtre"));
    link(editor, At::Shown, "Fenêtre", "Fenêtre : fiches");
    apply(editor);
    no_problem(editor);
    let app = save(&dir, &mut state);
    assert_eq!(
        app["actions"]["items"][4],
        json!({ "_type_": "OpenWindow", "id": "ouvrir", "window": "fiches" })
    );
}

/// Scenario « Réglage obligatoire absent ».
#[test]
fn missing_setting_of_another_row() {
    let (_dir, mut state) = actions();
    add_action(&mut state, "Create", "essai", "action-ajouter-personne");
    let marked = |state: &AppState, id: &str| {
        let problems = form(state, FORM).problem_set();
        let found = problems.table_row(&content(state, "items"), &action_row(state, id));
        found.map(|p| p.severity)
    };
    assert_eq!(marked(&state, "essai"), Some(Severity::Error));
    select_named_row(&mut state, DELETE);
    assert_eq!(marked(&state, "essai"), Some(Severity::Error));
    assert_eq!(marked(&state, DELETE), None);
}

/// Scenario « Classe absente ».
#[test]
fn from_a_problem_to_its_action() {
    let (_dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    add_action(editor, "Create", "essai", "action-ajouter-personne");
    apply(editor);
    let found = problems(editor);
    let store = store(editor);
    assert!(!found.is_empty());
    for problem in &found {
        assert_eq!(store.identifier_of(problem.object), Some("essai"));
    }
    select(editor, "Présentations");
    click_problem(editor);
    assert!(tree(editor).is_selected(row(editor, ACTIONS)));
    assert_eq!(selected_text(editor, ID).as_deref(), Some("essai"));
    let (_, cell) = cell_labelled(editor, FORM, "Classe du contenant");
    let FormCell::Link(link) = cell else {
        panic!("a reference")
    };
    let table = content(editor, "items");
    let slot = crate::form::Slot::Object(action_row(editor, "essai").object);
    let problems = form(editor, FORM).problem_set();
    let problem = problems.content_object(&table, slot).link(link);
    assert_eq!(problem.expect("a problem").severity, Severity::Error);
}

// --- Removed with its entries ---

/// Scenario « Action de l'annuaire retirée ».
#[test]
fn entries_removed_with_their_action() {
    let (dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    let before = revision(editor);
    remove(editor, DELETE);
    assert_eq!(revision(editor), before);
    apply(editor);
    assert_eq!(revision(editor), before + 1);
    let mut app = save(&dir, &mut state);
    let left = json!([item(ADD)]);
    assert_entries(&mut app, &left);
}

/// Scenario « Menu vidé », with the separators left alone, and those that still separate.
#[test]
fn menus_left_empty() {
    let separator = json!({ "_type_": "MenuSeparator" });
    let (dir, mut state) = both_windows(|app| {
        tree_widget(app)["contextMenu"] = json!([
            item(ADD),
            separator,
            menu(json!([menu(json!([item(DELETE)]))]))
        ]);
        table_widget(app)["contextMenu"] = json!([separator, item(DELETE), separator]);
        table_widget(app)["toolbar"] = json!([item(ADD), separator, item(DELETE), item("partir")]);
        let items = app["actions"]["items"].as_array_mut().expect("actions");
        items.push(json!({ "_type_": "Quit", "id": "partir" }));
    });
    let editor = design(&mut state);
    remove(editor, DELETE);
    apply(editor);
    let mut app = save(&dir, &mut state);
    assert_eq!(
        tree_widget(&mut app)["contextMenu"],
        json!([item(ADD), separator])
    );
    assert_eq!(table_widget(&mut app).get("contextMenu"), None);
    assert_eq!(
        table_widget(&mut app)["toolbar"],
        json!([item(ADD), separator, item("partir")])
    );
}

/// The bar of the window and the toolbar of a content in a table lose their entries too.
#[test]
fn entries_of_the_window_and_of_a_content() {
    let (dir, mut state) = both_windows(|app| {
        let items = app["actions"]["items"].as_array_mut().expect("actions");
        items.push(json!({ "_type_": "Quit", "id": "partir" }));
        items.push(json!({ "_type_": "SaveAll", "id": "garder" }));
        app["window"]["menu"] = json!([menu(json!([item("garder"), item("partir")]))]);
        let directory = (app["presentations"]["items"].as_array_mut().expect("list"))
            .iter_mut()
            .find(|p| p["class"] == "Annuaire");
        directory.expect("Annuaire")["form"] = json!({ "elements": [ { "_type_": "Field",
            "path": "personnes",
            "widget": { "_type_": "ContentTable", "toolbar": [item("partir")] } } ] });
    });
    let editor = design(&mut state);
    remove(editor, "partir");
    apply(editor);
    let app = save(&dir, &mut state);
    assert_eq!(
        app["window"]["menu"],
        json!([menu(json!([item("garder")]))])
    );
    let text = app["presentations"].to_string();
    assert!(
        text.contains("ContentTable") && !text.contains("partir"),
        "{text}"
    );
}

/// Scenario « Avant Appliquer ».
#[test]
fn removal_cancelled() {
    let (_dir, mut state) = actions();
    let before = revision(&state);
    remove(&mut state, DELETE);
    assert_eq!(ids(&state), [ADD]);
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(ids(&state), [ADD, DELETE]);
    assert_eq!(revision(&state), before);
    no_problem(&state);
}

/// Scenario « Action remplacée ».
#[test]
fn action_replaced() {
    let (dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    remove(editor, DELETE);
    add_action(editor, "Delete", DELETE, "action-supprimer-personne");
    apply(editor);
    no_problem(editor);
    let mut app = save(&dir, &mut state);
    let kept = json!([item(ADD), item(DELETE)]);
    assert_entries(&mut app, &kept);
}

/// Scenario « Identifiant repris par une action renommée ».
#[test]
fn identifier_taken_by_an_action_renamed() {
    let (dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    remove(editor, ADD);
    let line = action_row(editor, DELETE);
    type_label(editor, line, ID, ADD);
    apply(editor);
    no_problem_of_the_menus(editor);
    let mut app = save(&dir, &mut state);
    let left = json!([item(ADD)]);
    assert_entries(&mut app, &left);
}

/// No error: the text of the action removed, no longer used, gives a warning.
fn no_problem_of_the_menus(state: &AppState) {
    let found = problems(state);
    assert!(
        found.iter().all(|p| p.severity != Severity::Error),
        "{found:?}"
    );
}

/// Scenario « Entrées gardées ».
#[test]
fn action_renamed() {
    let (dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    let line = action_row(editor, ADD);
    type_label(editor, line, ID, "nouvelle-personne");
    apply(editor);
    let mut app = save(&dir, &mut state);
    let kept = json!([item("nouvelle-personne"), item(DELETE)]);
    assert_entries(&mut app, &kept);
}
