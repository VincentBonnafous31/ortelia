//! Tests of the columns shown and hidden, and of the gestures that a table allows (specifications
//! `table-view` and `session-state`), on the directory whose persons have the table of each test.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::test_support::{
    directory_edited, folder, open_dir, open_with_session, outline, presentation_of, saved_json,
    send_to_table, state_file, table,
};
use crate::tests::label_editor::edit_json;
use crate::{AppState, TableIntent, TableView};

pub(super) const VIEW: &str = "personnes";

/// The directory whose persons have the table `section`, opened with its session state.
pub(super) fn open(section: &Json) -> (TempDir, AppState) {
    let dir = directory_edited(|app| presentation_of(app, "Personne")["table"] = section.clone());
    let state = opened(&dir);
    (dir, state)
}

pub(super) fn opened(dir: &TempDir) -> AppState {
    let mut state = open_with_session(&dir.path().join("app.json"));
    assert!(state.dialog().is_none(), "{:?}", state.open_errors());
    state.prepare();
    state
}

/// Closes `state` and opens it again, its persons having now the table `section`.
pub(super) fn reopened(dir: &TempDir, state: &AppState, section: &Json) -> AppState {
    state.save_session();
    let path = dir.path().join("app.json");
    edit_json(&path, |app| {
        presentation_of(app, "Personne")["table"] = section.clone();
    });
    opened(dir)
}

/// A table of the columns `columns` whose user chooses them.
fn chosen(columns: Json) -> Json {
    json!({ "columnChoice": true, "columns": columns })
}

/// The names of the persons, then their first names.
fn two_columns() -> Json {
    json!([ { "path": "nom", "width": 140 }, { "path": "prenom" } ])
}

fn view(state: &AppState) -> &TableView {
    table(state).table
}

/// The names of the columns of `state` that `keep` keeps, in their order.
fn names(state: &AppState, keep: impl Fn(&crate::Column) -> bool) -> Vec<&str> {
    let model = state.app.as_ref().expect("opened").context.model();
    let columns = view(state).columns.iter().filter(|column| keep(column));
    (columns.filter_map(|column| column.shown.own()))
        .map(|shown| shown.name(model))
        .collect()
}

/// The names of the columns shown.
fn shown(state: &AppState) -> Vec<&str> {
    names(state, |column| column.visible)
}

/// The position of the column `name` among those shown.
pub(super) fn position(state: &AppState, name: &str) -> usize {
    let mut columns = shown(state).into_iter();
    columns.position(|other| other == name).expect("shown")
}

fn width(state: &AppState, name: &str) -> f32 {
    table(state).columns()[position(state, name)].width()
}

pub(super) fn send(state: &mut AppState, intent: TableIntent) {
    send_to_table(state, VIEW, intent);
}

/// Shows or hides the column `name`.
pub(super) fn show(state: &mut AppState, name: &str, shown: bool) {
    let choice = names(state, |_| true)
        .iter()
        .position(|other| *other == name);
    let choice = choice.expect("a column");
    send(state, TableIntent::ShowColumn { choice, shown });
}

fn sort(state: &mut AppState, name: &str, add: bool) {
    let column = position(state, name);
    send(state, TableIntent::SortBy { column, add });
}

fn resize(state: &mut AppState, name: &str, width: f32) {
    let column = position(state, name);
    send(state, TableIntent::ResizeColumn { column, width });
}

/// The columns by which the rows are sorted.
fn sorted_by(state: &AppState) -> Vec<&str> {
    let model = state.app.as_ref().expect("opened").context.model();
    let sort = view(state).sort.iter();
    sort.filter_map(|(column, _)| Some(column.own()?.name(model)))
        .collect()
}

/// The texts of the column `name`, from the first row to the last.
pub(super) fn texts(state: &AppState, name: &str) -> Vec<String> {
    let column = position(state, name);
    (0..table(state).row_count())
        .map(|row| {
            let value = table(state).cell(row, column).value;
            value.text().unwrap_or_default().to_owned()
        })
        .collect()
}

#[track_caller]
fn assert_width(state: &AppState, name: &str, expected: f32) {
    let width = width(state, name);
    assert!((width - expected).abs() < f32::EPSILON, "{name}: {width}");
}

// --- Hidden columns ---

/// The names, the sizes, hidden, and the first names, with the sort `sort`.
fn hidden_size(sort: Json) -> Json {
    json!({ "sort": sort, "columns": [
        { "path": "nom" }, { "path": "taille", "hidden": true }, { "path": "prenom" } ] })
}

/// Scenario "Colonne masquée au départ" (`table-view`).
#[test]
fn column_hidden_at_first() {
    let (_dir, mut state) = open(&hidden_size(json!([])));
    assert_eq!(shown(&state), ["nom", "prenom"]);
    sort(&mut state, "prenom", false);
    assert_eq!(sorted_by(&state), ["prenom"]);
    assert_eq!(texts(&state, "prenom")[0], "Antoine");
    assert!(table(&state).sort_indicator(1).is_some());
}

/// Scenario "Tri par une colonne masquée"; the session state gives this sort back.
#[test]
fn sort_by_a_hidden_column() {
    let section = hidden_size(json!([ { "path": "taille", "order": "desc" } ]));
    let (dir, state) = open(&section);
    let assert_sorted = |state: &AppState| {
        assert_eq!(texts(state, "nom")[0], "Moreau");
        assert!((0..2).all(|column| table(state).sort_indicator(column).is_none()));
    };
    assert_sorted(&state);
    assert_sorted(&reopened(&dir, &state, &section));
}

// --- Choice ---

/// Scenario "Propriété sans colonne montrée".
#[test]
fn property_without_column_shown() {
    let (_dir, mut state) = open(&chosen(two_columns()));
    assert_eq!(shown(&state), ["nom", "prenom"]);
    show(&mut state, "taille", true);
    assert_eq!(shown(&state), ["nom", "prenom", "taille"]);
    assert_eq!(texts(&state, "taille")[..2], ["1,68", "1,82"]);
}

/// Scenario "Propriétés proposées".
#[test]
fn columns_offered() {
    let (_dir, state) = open(&chosen(two_columns()));
    let menu = outline(&state.column_menu(VIEW));
    assert_eq!(menu[..3], ["Nom [x]", "Prénom [x]", "Né le [ ]"]);
    assert_eq!(menu.iter().filter(|line| line.ends_with(" [ ]")).count(), 7);
    assert_eq!(menu[9..], ["---", "Rétablir les colonnes"]);
    assert_eq!(
        names(&state, |column| !column.visible),
        [
            "date_naissance",
            "nombre_enfants",
            "taille",
            "contact_autorise",
            "situation",
            "inscription",
            "notes"
        ]
    );
}

/// Scenario "Référence sans contenance proposée".
#[test]
fn reference_offered() {
    let model = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [
            { "name": "tasks", "type": "Task", "upperBound": -1 },
            { "name": "people", "type": "Person", "upperBound": -1 } ] },
        { "name": "Task",
          "attributes": [ { "name": "name", "type": "String" }, { "name": "rank", "type": "Int" } ],
          "references": [
            { "name": "steps", "type": "Task", "upperBound": -1 },
            { "name": "owners", "type": "Person", "containment": false, "upperBound": -1 } ] },
        { "name": "Person",
          "attributes": [ { "name": "code", "type": "String", "identifier": true } ] } ] } ] }"#;
    let app = json!({ "formatVersion": "0.72", "id": "t", "name": "T",
        "styles": {}, "icons": { "items": [] }, "channels": [], "actions": { "items": [] },
        "labels": { "languages": [ { "code": "fr" } ], "items": [] },
        "model": { "file": "m.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Task", "table": chosen(json!([ { "path": "name" } ])) } ] },
        "window": { "content": { "_type_": "View", "id": VIEW,
            "widget": { "_type_": "Table", "data": "/tasks" } } } });
    let data = r#"{ "people": [ { "code": "a" }, { "code": "b" } ],
        "tasks": [ { "name": "t", "owners": [ "a", "b" ] } ] }"#;
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", model),
        ("s.json", data),
    ]);
    let mut state = open_dir(&dir);
    state.prepare();
    assert_eq!(names(&state, |_| true), ["name", "rank", "owners"]);
    show(&mut state, "owners", true);
    assert_eq!(texts(&state, "owners"), ["a, b"]);
}

/// Scenarios "Place retrouvée" and "Dernière colonne montrée".
#[test]
fn column_hidden_then_shown() {
    let (_dir, mut state) = open(&chosen(two_columns()));
    resize(&mut state, "nom", 200.0);
    let layout = table(&state).layout();
    show(&mut state, "nom", false);
    assert_eq!(shown(&state), ["prenom"]);
    // The interface forgets the widths that it keeps by position.
    assert!(table(&state).layout() != layout);

    let menu = outline(&state.column_menu(VIEW));
    assert_eq!(menu[..2], ["Nom [ ]", "Prénom [x] [off]"]);
    show(&mut state, "prenom", false);
    assert_eq!(shown(&state), ["prenom"]);

    show(&mut state, "nom", true);
    assert_eq!(shown(&state), ["nom", "prenom"]);
    assert_width(&state, "nom", 200.0);
}

/// Scenario "Tri d'une colonne masquée"; a table that is not sorted keeps its order.
#[test]
fn sort_of_a_column_hidden() {
    let mut section = chosen(two_columns());
    section["sort"] = json!([ { "path": "nom" }, { "path": "prenom" } ]);
    let (_dir, mut state) = open(&section);
    show(&mut state, "nom", false);
    assert_eq!(sorted_by(&state), ["prenom"]);
    assert_eq!(texts(&state, "prenom")[0], "Antoine");

    section["sortable"] = json!(false);
    let (_dir, mut state) = open(&section);
    show(&mut state, "nom", false);
    assert_eq!(sorted_by(&state), ["nom", "prenom"]);
}

/// Scenario "Colonnes sans choix" (`table-view`).
#[test]
fn no_choice() {
    let (_dir, mut state) = open(&json!({ "columns": two_columns() }));
    assert!(state.column_menu(VIEW).is_empty());
    show(&mut state, "nom", false);
    assert_eq!(shown(&state), ["nom", "prenom"]);
}

/// Scenario "Colonnes rétablies".
#[test]
fn columns_reset() {
    let mut section = chosen(two_columns());
    section["filter"] = json!(true);
    let (_dir, mut state) = open(&section);
    let before = width(&state, "prenom");
    show(&mut state, "taille", true);
    send(&mut state, TableIntent::MoveColumn { from: 2, to: 0 });
    assert_eq!(shown(&state), ["taille", "nom", "prenom"]);
    resize(&mut state, "nom", 200.0);
    sort(&mut state, "taille", false);
    sort(&mut state, "nom", true);
    send(&mut state, TableIntent::SetFilter("ar".to_owned()));
    send(&mut state, TableIntent::ResetColumns);
    assert_eq!(shown(&state), ["nom", "prenom"]);
    assert_width(&state, "nom", 140.0);
    assert_width(&state, "prenom", before);
    assert_eq!(sorted_by(&state), ["nom"]);
    assert_eq!(
        texts(&state, "nom"),
        ["Bernard", "Dupont", "Garcia", "Martin", "Richard"]
    );
}

/// Scenario "Colonne masquée" (`table-view`): the filter only reads the columns shown.
#[test]
fn filter_of_a_column_hidden() {
    let mut section = chosen(json!([ { "path": "nom" }, { "path": "date_naissance" } ]));
    section["filter"] = json!(true);
    let (_dir, mut state) = open(&section);
    send(&mut state, TableIntent::SetFilter("1985".to_owned()));
    assert_eq!(texts(&state, "nom"), ["Dupont"]);
    show(&mut state, "date_naissance", false);
    assert_eq!(table(&state).row_count(), 0);
    show(&mut state, "date_naissance", true);
    assert_eq!(texts(&state, "nom"), ["Dupont"]);
}

/// Scenario "Colonne déplacée par-dessus une colonne masquée".
#[test]
fn column_moved_past_a_hidden_one() {
    let mut section = hidden_size(json!([]));
    section["columnChoice"] = json!(true);
    let (_dir, mut state) = open(&section);
    send(&mut state, TableIntent::MoveColumn { from: 0, to: 1 });
    show(&mut state, "taille", true);
    assert_eq!(shown(&state), ["taille", "prenom", "nom"]);
}

// --- Gestures ---

/// Scenarios "Table qui ne se trie pas", "Largeurs fixes" and "Colonnes fixes".
#[test]
fn gestures_refused() {
    let section = json!({ "sortable": false, "resizable": false, "movable": false,
        "columns": two_columns(), "sort": [ { "path": "nom" } ] });
    let (_dir, mut state) = open(&section);
    sort(&mut state, "prenom", false);
    resize(&mut state, "nom", 200.0);
    send(&mut state, TableIntent::MoveColumn { from: 1, to: 0 });
    assert_eq!(sorted_by(&state), ["nom"]);
    assert!(table(&state).sort_indicator(0).is_some());
    assert_width(&state, "nom", 140.0);
    assert_eq!(shown(&state), ["nom", "prenom"]);
}

// --- Session state ---

/// What the session state tells of each column hidden or not, by its name.
fn saved(state: &AppState) -> Vec<(String, Option<bool>)> {
    let session = state.session().expect("opened");
    let view = session.views.iter().find(|view| view.id == VIEW);
    let table = view.and_then(|view| view.table.as_ref()).expect("a table");
    let columns = table.columns.iter();
    columns
        .map(|column| (column.name.path.clone(), column.hidden))
        .collect()
}

/// Scenarios "Colonnes choisies" and "Colonnes choisies retrouvées".
#[test]
fn choice_kept() {
    let section = chosen(two_columns());
    let (dir, mut state) = open(&section);
    show(&mut state, "notes", true);
    show(&mut state, "prenom", false);
    resize(&mut state, "notes", 222.0);
    let columns = saved(&state);
    assert_eq!(columns[1], ("prenom".to_owned(), Some(true)));
    assert_eq!(columns[8], ("notes".to_owned(), Some(false)));
    let state = reopened(&dir, &state, &section);
    assert_eq!(shown(&state), ["nom", "notes"]);
    assert_width(&state, "notes", 222.0);
}

/// Scenarios "Colonnes sans choix" and "Choix permis depuis l'enregistrement" (`session-state`).
#[test]
fn choice_allowed_later() {
    let mut section = hidden_size(json!([]));
    let (dir, state) = open(&section);
    assert!(saved(&state).iter().all(|(_, hidden)| hidden.is_none()));
    section["columnChoice"] = json!(true);
    let state = reopened(&dir, &state, &section);
    assert_eq!(shown(&state), ["nom", "prenom"]);
}

/// Scenario "Colonne montrée par une nouvelle présentation": the user never chose to hide it.
#[test]
fn column_declared_later() {
    let (dir, state) = open(&chosen(two_columns()));
    let columns = json!([ { "path": "nom" }, { "path": "prenom", "hidden": true },
        { "path": "taille" } ]);
    let state = reopened(&dir, &state, &chosen(columns));
    assert_eq!(shown(&state), ["nom", "taille"]);
}

/// Scenario "Gestes retirés"; the columns are no longer chosen either.
#[test]
fn gestures_removed() {
    let mut section = chosen(two_columns());
    section["sort"] = json!([ { "path": "prenom" } ]);
    let (dir, mut state) = open(&section);
    show(&mut state, "taille", true);
    send(&mut state, TableIntent::MoveColumn { from: 1, to: 0 });
    resize(&mut state, "nom", 200.0);
    sort(&mut state, "nom", false);
    sort(&mut state, "nom", false);
    for option in ["sortable", "resizable", "movable", "columnChoice"] {
        section[option] = json!(false);
    }
    let state = reopened(&dir, &state, &section);
    assert_eq!(shown(&state), ["nom", "prenom"]);
    assert_width(&state, "nom", 140.0);
    assert_eq!(sorted_by(&state), ["prenom"]);
}

/// Scenario "Colonne montrée disparue".
#[test]
fn only_column_shown_gone() {
    let (dir, _) = open(&chosen(two_columns()));
    let columns = json!([ { "path": "surnom", "hidden": false }, { "path": "nom", "hidden": true },
        { "path": "prenom", "hidden": true } ]);
    let session = json!({ "formatVersion": crate::session::FORMAT_VERSION,
        "views": [ { "id": VIEW, "table": { "columns": columns } } ] });
    std::fs::write(state_file(&dir), session.to_string()).expect("write");
    assert_eq!(shown(&opened(&dir)), ["nom", "prenom"]);
}

/// Scenarios "Réglages non écrits" and "Réglages d'avant l'option".
#[test]
fn settings_not_kept() {
    let mut section = json!({ "filter": true, "columns": two_columns() });
    let (dir, mut state) = open(&section);
    sort(&mut state, "prenom", false);
    section["keepSettings"] = json!(false);
    let mut state = reopened(&dir, &state, &section);
    assert!(sorted_by(&state).is_empty(), "the file is older");

    send(&mut state, TableIntent::SetFilter("dup".to_owned()));
    sort(&mut state, "prenom", false);
    state.save_session();
    let file = saved_json(&dir);
    let mut views = file["views"].as_array().expect("views").iter();
    assert!(views.all(|view| view["id"] != VIEW), "{file}");
    assert!(!file.to_string().contains("dup"));
}
