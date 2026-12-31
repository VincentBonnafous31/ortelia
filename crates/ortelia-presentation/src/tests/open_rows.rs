//! Tests of the rows that open (key `openRows` of the widget `ContentTable`, specification
//! `form-contents`), on a small application: a network of stations, each with its sensors. The
//! presentations of an application, which open so, have their own tests
//! (`tests::presentation_editor`).

use serde_json::json;
use tempfile::TempDir;

use crate::test_support::{content_table, folder, form, open_dir};
use crate::tests::content::run;
use crate::tests::saving::answer;
use crate::tree::tests::{labels, row as tree_row, select_row, selected};
use crate::{AppState, FormIntent, Intent};

const VIEW: &str = "fiche";

const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Network", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [
        { "name": "name", "type": "String", "identifier": true } ], "references": [
        { "name": "sensors", "type": "Sensor", "upperBound": -1 } ] },
    { "name": "Sensor", "attributes": [
        { "name": "code", "type": "String" } ], "references": [
        { "name": "details", "type": "Detail", "upperBound": -1 } ] },
    { "name": "Detail", "attributes": [ { "name": "what", "type": "String" } ] } ] } ] }"#;

/// The application, its station selected: the sensors `a` and `b`, the second one with a detail.
/// `open_rows`: the rows of the table of the sensors open; `send`: the form sends on the channel of the tree.
fn application(open_rows: bool, send: bool) -> (TempDir, AppState) {
    application_of(open_rows, send, None)
}

/// [`application`], its form limited to the class `class`.
fn application_of(open_rows: bool, send: bool, class: Option<&str>) -> (TempDir, AppState) {
    let widget = json!({ "_type_": "ContentTable", "openRows": open_rows });
    let mut view = json!({ "_type_": "Form", "receive": ["sel"] });
    if send {
        view["send"] = json!("sel");
    }
    if let Some(class) = class {
        view["class"] = json!(class);
    }
    let label = |path: &str| json!({ "path": path });
    let children = |path: &str| json!({ "children": [ { "path": path } ] });
    let app = json!({ "formatVersion": "0.67", "id": "t", "name": "T", "icons": {}, "styles": {},
        "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "t.model.json", "root": "Network" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Network", "tree": children("stations") },
            { "class": "Station", "label": label("name"), "tree": children("sensors"),
              "form": { "elements": [
                { "_type_": "Field", "path": "name" },
                { "_type_": "Field", "path": "sensors", "widget": widget } ] } },
            { "class": "Sensor", "label": label("code"), "tree": { "children": [] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 3, "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW, "widget": view } ] } } });
    let data = json!({ "stations": [ { "name": "S", "sensors": [
        { "code": "a" }, { "code": "b", "details": [ { "what": "x" } ] } ] } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    select(&mut state, "S");
    (dir, state)
}

fn select(state: &mut AppState, label: &str) {
    let row = tree_row(state, label);
    select_row(state, row);
}

/// Double-clicks on the row `row` of the table of the sensors: the first click selects it.
fn double_click(state: &mut AppState, row: usize) {
    let (form, cell) = content_table(state, VIEW);
    let line = form.table_rows(cell)[row];
    let intents = (form.select_intent(cell, line), form.open_intent(cell, line));
    run(state, intents.0);
    run(state, intents.1.expect("a table whose rows open"));
}

/// The label of the object that the form shows.
fn shown(state: &AppState) -> String {
    let banner = form(state, VIEW).banner().expect("a banner");
    banner.label.unwrap_or_default()
}

/// Adds a sensor `code` in the table, not applied.
fn add_sensor(state: &mut AppState, code: &str) {
    let (shown, cell) = content_table(state, VIEW);
    let buttons = shown.table_buttons(cell).expect("buttons");
    let add = buttons.add.first().expect("a button").intent.clone();
    run(state, add.expect("a sensor can be added"));
    let (shown, cell) = content_table(state, VIEW);
    let row = shown.table_rows(cell).last().copied().expect("a row");
    let columns = shown.content_columns(cell).expect("columns");
    let field = shown.table_cell(cell, row, &columns[0]).expect("a cell");
    let crate::form::FormCell::Widget(widget) = field.cell else {
        panic!("a field");
    };
    let typed = field.form.type_intent(widget, code.to_owned());
    run(state, typed);
}

fn sensors(state: &AppState) -> usize {
    let (form, cell) = content_table(state, VIEW);
    form.table_rows(cell).len()
}

/// Scenario "Objet ouvert".
#[test]
fn row_opened() {
    let (_dir, mut state) = application(true, true);
    double_click(&mut state, 1);
    assert_eq!(selected(&state), ["b"]);
    assert_eq!(shown(&state), "b");
    assert!(!state.is_modified());
}

/// Scenario "Vue sans canal d'envoi": the interface has nothing to emit; the intent has no other
/// effect than a click, even with changes to apply.
#[test]
fn view_without_channel() {
    let (_dir, mut state) = application(true, false);
    add_sensor(&mut state, "c");
    let (form, cell) = content_table(&state, VIEW);
    let row = form.table_rows(cell)[1];
    assert_eq!(form.open_intent(cell, row), None);
    let open = FormIntent::ContentOpen {
        path: form.content_path(cell),
        row: row.key,
    };
    run(&mut state, Intent::form(VIEW, open));
    let (form, cell) = content_table(&state, VIEW);
    assert_eq!(form.selected_row(cell), Some(1));
    assert!(state.dialog().is_none());
    assert_eq!(
        (selected(&state), shown(&state)),
        (vec!["S".into()], "S".into())
    );
}

/// Scenario "Table dont les lignes ne s'ouvrent pas": no intent, and an object received is shown by
/// its row.
#[test]
fn rows_that_do_not_open() {
    let (_dir, mut state) = application(false, true);
    let (form, cell) = content_table(&state, VIEW);
    assert_eq!(form.open_intent(cell, form.table_rows(cell)[1]), None);
    select(&mut state, "b");
    assert_eq!(shown(&state), "S");
    let (form, cell) = content_table(&state, VIEW);
    assert_eq!(form.selected_row(cell), Some(1));
}

/// Scenario "Objet d'une table dont les lignes s'ouvrent" (`form-view`).
#[test]
fn object_received_of_such_a_table() {
    let (_dir, mut state) = application(true, true);
    select(&mut state, "b");
    assert_eq!(shown(&state), "b");
    select(&mut state, "S");
    assert_eq!(sensors(&state), 2);
}

/// Scenario "Vue limitée à une autre classe" (`form-view`): the form cannot show the sensor, and keeps
/// its station.
#[test]
fn view_of_another_class() {
    let (_dir, mut state) = application_of(true, true, Some("Station"));
    let row_of_b = |state: &AppState| {
        assert_eq!(shown(state), "S");
        let (form, cell) = content_table(state, VIEW);
        assert_eq!(form.selected_row(cell), Some(1));
    };
    double_click(&mut state, 1);
    assert_eq!(selected(&state), ["b"]);
    row_of_b(&state);
    select(&mut state, "a");
    select(&mut state, "b");
    row_of_b(&state);
}

/// Scenario "Ligne ajoutée puis ouverte": the object that the document has got.
#[test]
fn row_added_then_opened() {
    let (_dir, mut state) = application(true, true);
    add_sensor(&mut state, "c");
    double_click(&mut state, 2);
    assert_eq!(shown(&state), "S");
    answer(&mut state, "Appliquer");
    assert!(labels(&state).iter().any(|label| label == "c"));
    assert_eq!(selected(&state), ["c"]);
    assert_eq!(shown(&state), "c");
}

/// An object of the document whose content is replaced by Apply: the one that takes its place.
#[test]
fn row_opened_after_apply() {
    let (_dir, mut state) = application(true, true);
    add_sensor(&mut state, "c");
    double_click(&mut state, 1);
    answer(&mut state, "Appliquer");
    assert_eq!(selected(&state), ["b"]);
    assert_eq!(shown(&state), "b");
}

/// Scenarios "Modification abandonnée" and "Ligne existante ouverte après Abandonner".
#[test]
fn change_discarded() {
    let (_dir, mut state) = application(true, true);
    add_sensor(&mut state, "c");
    double_click(&mut state, 2);
    answer(&mut state, "Abandonner");
    assert!(!state.is_modified());
    assert_eq!((shown(&state).as_str(), sensors(&state)), ("S", 2));
    assert_eq!(selected(&state), ["S"]);

    add_sensor(&mut state, "c");
    double_click(&mut state, 0);
    answer(&mut state, "Abandonner");
    assert!(!state.is_modified());
    assert_eq!(selected(&state), ["a"]);
    assert_eq!(shown(&state), "a");
}

/// A selection received while the question of an opening is asked takes its place: the last one
/// wins, as between two selections.
#[test]
fn selection_received_meanwhile() {
    let (_dir, mut state) = application(true, true);
    add_sensor(&mut state, "c");
    double_click(&mut state, 1);
    select(&mut state, "a");
    answer(&mut state, "Abandonner");
    assert_eq!(shown(&state), "a");
}
