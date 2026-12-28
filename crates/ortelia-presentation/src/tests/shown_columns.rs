//! Tests of a table that chooses its columns (key `columns` of the widget `ContentTable`) and shows
//! the other properties of its row selected under it, on a small application: blocks of two
//! classes (specification `form-contents`). The actions of an application, which are shown so,
//! have their own tests (`tests::action_editor`).

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::form::{ContentCell, FormCell, FormRef, RowLine, TableDetail};
use crate::test_support::{
    add_label, cell_labelled, cells_of, folder, form, open_dir, shown_labels,
};
use crate::tests::config_paths::{At, apply, text};
use crate::tests::content::{revision, run};
use crate::tests::label_editor::{remove_row, type_label};
use crate::tree::tests::tree_intent;
use crate::{AppState, TreeDetail, TreeIntent};

const VIEW: &str = "proprietes";

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [
        { "name": "items", "type": "Bloc", "upperBound": -1, "ordered": false },
        { "name": "page", "type": "Page" } ] },
    { "name": "Page", "references": [
        { "name": "items", "type": "Bloc", "upperBound": -1, "ordered": false } ] },
    { "name": "Bloc", "abstract": true, "attributes": [ { "name": "nom", "type": "String" } ] },
    { "name": "Titre", "superClass": "Bloc", "attributes": [
        { "name": "rang", "type": "Int", "lowerBound": 1 } ] },
    { "name": "Note", "superClass": "Bloc", "attributes": [
        { "name": "note", "type": "String", "lowerBound": 1 },
        { "name": "rang", "type": "Int" } ], "references": [
        { "name": "details", "type": "Detail", "upperBound": -1 } ] },
    { "name": "Encart", "superClass": "Bloc", "references": [
        { "name": "details", "type": "Detail", "upperBound": -1 } ] },
    { "name": "Detail", "attributes": [
        { "name": "quoi", "type": "String", "lowerBound": 1 } ], "references": [
        { "name": "sur", "type": "Sujet", "containment": false } ] },
    { "name": "Sujet", "attributes": [
        { "name": "code", "type": "String", "identifier": true } ] } ] } ] }"#;

/// The application, the root selected in its tree. If `hidden`, the form of a `Titre` does not show
/// `rang`, which the first one does not have though it is mandatory.
fn application(hidden: bool) -> (TempDir, AppState) {
    application_with(|app, data| {
        if hidden {
            (data["items"][0].as_object_mut())
                .expect("a row")
                .remove("rang");
            let form = json!({ "elements": [ { "_type_": "Field", "path": "nom" } ] });
            present(app, "Titre", form);
        }
    })
}

/// Declares the form of `class`.
fn present(app: &mut Value, class: &str, form: Value) {
    let items = app["presentations"]["items"].as_array_mut();
    (items.expect("a list")).push(json!({ "class": class, "form": form }));
}

/// The application and its data changed by `edit`, the root selected in its tree.
fn application_with(edit: impl FnOnce(&mut Value, &mut Value)) -> (TempDir, AppState) {
    let table = json!({ "elements": [ { "_type_": "Field", "path": "items",
        "widget": { "_type_": "ContentTable", "filter": true,
            "columns": [ { "path": "rang" }, { "path": "nom" } ] } } ] });
    let labels: Vec<Value> = [
        ("Bloc.nom", "Nom"),
        ("Titre", "Titre"),
        ("Titre.rang", "Rang"),
        ("Note", "Note"),
        ("Note.rang", "Rang"),
        ("Note.note", "Texte"),
        ("Note.details", "Détails"),
    ]
    .iter()
    .map(|(element, text)| {
        json!({ "_type_": "ElementLabel", "element": element,
            "texts": [ { "lang": "fr", "text": text } ] })
    })
    .collect();
    let mut app = json!({ "formatVersion": "0.45", "id": "t", "name": "T", "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": labels },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "form": table,
              "tree": { "children": [ { "path": "items" }, { "path": "page" } ] } },
            { "class": "Page", "form": { "elements": [] }, "tree": { "children": [] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 1, "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW,
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    let mut data = json!({ "items": [
        { "_type_": "Titre", "nom": "un", "rang": 1 },
        { "_type_": "Note", "nom": "deux", "rang": 2, "note": "bien" },
        { "_type_": "Note", "nom": "trois", "rang": 3 } ], "page": {} });
    edit(&mut app, &mut data);
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    click(&mut state, 0);
    (dir, state)
}

fn click(state: &mut AppState, row: usize) {
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(state, click);
    state.prepare();
}

/// The table, with the form that shows it.
fn table(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    (cells_of(form(state, VIEW)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.is_table() => Some((form, content)),
            _ => None,
        })
        .expect("the table")
}

fn row(state: &AppState, index: usize) -> RowLine {
    let (form, cell) = table(state);
    form.table_rows(cell)[index].clone()
}

fn select(state: &mut AppState, index: usize) {
    let (form, cell) = table(state);
    let intent = form.select_intent(cell, &row(state, index));
    run(state, intent);
}

fn selected(state: &AppState) -> Option<usize> {
    let (form, cell) = table(state);
    form.selected_row(cell)
}

/// The title and the labels of the form under the table; `None` for the invitation.
fn under(state: &AppState) -> Option<(Option<String>, Vec<String>)> {
    let (form, cell) = table(state);
    match form.row_detail(cell).expect("a table with a form") {
        TreeDetail::Invite(_) => None,
        TreeDetail::Object { title, .. } => {
            let mut labels = shown_labels(&form);
            labels.remove(0);
            Some((title.map(str::to_owned), labels))
        }
    }
}

fn marked(state: &AppState, index: usize) -> bool {
    let (form, cell) = table(state);
    let row = row(state, index);
    form.problem_set().table_row(cell, &row).is_some()
}

fn count(state: &AppState) -> usize {
    let banner = form(state, VIEW).problem_set().banner();
    banner.map_or(0, |problems| problems.count)
}

fn type_under(state: &mut AppState, label: &str, text: &str) {
    let intents = {
        let (form, cell) = cell_labelled(state, VIEW, label);
        let FormCell::Widget(field) = cell else {
            panic!("{cell:?}")
        };
        [
            form.type_intent(field, text.to_owned()),
            form.commit_intent(field),
        ]
    };
    for intent in intents {
        run(state, intent);
    }
}

fn value(state: &AppState, label: &str) -> String {
    text(state, At::Shown, label)
}

/// Scenarios "Ordre des colonnes" and "Colonne partagée par le nom": `rang` is declared by each
/// class.
#[test]
fn columns_in_their_order() {
    let (_dir, state) = application(false);
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    let labels: Vec<&str> = columns.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Rang", "Nom"]);
    for index in 0..3 {
        assert!((form.table_cell(cell, &row(&state, index), &columns[0])).is_some());
    }
    assert_eq!(under(&state), None);
    assert!(!form.modified());
}

/// The columns chosen in `app`.
fn choose_columns(app: &mut Value, names: &[&str]) {
    let columns: Vec<Value> = names.iter().map(|name| json!({ "path": name })).collect();
    app["presentations"]["items"][0]["form"]["elements"][0]["widget"]["columns"] = columns.into();
}

/// Scenario "Clé de libellé d'une propriété non citée": `note` has the label key of `rang`, which
/// alone is a column.
#[test]
fn label_key_of_a_property_not_chosen() {
    let (_dir, mut state) = application_with(|app, _| {
        add_label(app, "fr", "commun", "Commun");
        let field = |path: &str| json!({ "_type_": "Field", "path": path, "label": "commun" });
        let form = json!({ "elements": [ field("note"), field("rang") ] });
        present(app, "Note", form);
        choose_columns(app, &["rang"]);
    });
    select(&mut state, 1);
    let (form, cell) = table(&state);
    assert_eq!(form.content_columns(cell).expect("columns").len(), 1);
    let line = row(&state, 1);
    // The column has the label of its first class.
    let shown = crate::tests::label_editor::text(&state, &line, "Rang");
    assert_eq!(shown.as_deref(), Some("2"));
    assert_eq!(under(&state).expect("a form").1, ["Commun"]);
    assert_eq!(value(&state, "Commun"), "bien");
}

/// Scenario "Liste montrée en lignes par une classe": `Encart` shows its details in columns,
/// `Note` in rows, under the table.
#[test]
fn list_in_columns_for_one_class() {
    let (_dir, mut state) = application_with(|app, _| {
        let widget = json!({ "_type_": "ContentColumns", "by": "sur", "value": "quoi" });
        let form = json!({ "elements": [
            { "_type_": "Field", "path": "details", "widget": widget } ] });
        present(app, "Encart", form);
        choose_columns(app, &["nom", "details"]);
    });
    select(&mut state, 1);
    let labels = under(&state).expect("a form").1;
    assert!(labels.contains(&"Détails".to_owned()), "{labels:?}");
}

/// Scenarios "Ligne sélectionnée" and "Rien d'autre à régler".
#[test]
fn form_of_the_row() {
    let (_dir, mut state) = application(false);
    select(&mut state, 1);
    let labels = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
    let (title, shown) = under(&state).expect("a form");
    assert_eq!(title.as_deref(), Some("Note"));
    assert_eq!(shown, labels(&["Texte", "Détails"]));
    assert_eq!(value(&state, &shown[0]), "bien");
    assert!(!form(&state, VIEW).modified(), "nothing copied");
    select(&mut state, 0);
    assert_eq!(under(&state), Some((Some("Titre".into()), labels(&[]))));
    let text = form(&state, VIEW).no_setting_text();
    assert_eq!(text.as_deref(), Some("Pas d'autre réglage"));
    let (form, cell) = table(&state);
    assert_eq!(form.table_detail(cell), None::<TableDetail<'_>>);
}

/// Scenario "Cellule et formulaire modifiés".
#[test]
fn cell_and_form_changed() {
    let (_dir, mut state) = application(false);
    select(&mut state, 1);
    let before = revision(&state);
    let line = row(&state, 1);
    type_label(&mut state, line, "Rang", "9");
    let note = under(&state).expect("a form").1[0].clone();
    assert_eq!(value(&state, &note), "bien");
    type_under(&mut state, &note, "mieux");
    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    assert_eq!(selected(&state), Some(1));
    assert_eq!(value(&state, "Rang"), "9");
    assert_eq!(value(&state, &note), "mieux");
}

/// Scenario "Ligne retirée".
#[test]
fn row_removed() {
    let (_dir, mut state) = application(false);
    select(&mut state, 1);
    let line = row(&state, 1);
    remove_row(&mut state, &line);
    assert_eq!(selected(&state), Some(1));
    assert_eq!(value(&state, "Nom"), "trois");
    let note = under(&state).expect("a form").1[0].clone();
    assert_eq!(value(&state, &note), "");
}

/// Scenario "Ligne non sélectionnée", in the document then in the copy.
#[test]
fn problem_out_of_the_columns() {
    let (_dir, mut state) = application(false);
    select(&mut state, 0);
    assert_eq!(
        [0, 1, 2].map(|row| marked(&state, row)),
        [false, false, true]
    );
    assert_eq!(count(&state), 1);
    let line = row(&state, 0);
    type_label(&mut state, line, "Rang", "5");
    assert_eq!(
        [0, 1, 2].map(|row| marked(&state, row)),
        [false, false, true]
    );
    assert_eq!(count(&state), 1);
    select(&mut state, 2);
    assert!(marked(&state, 2));
    let note = under(&state).expect("a form").1[0].clone();
    type_under(&mut state, &note, "écrite");
    assert_eq!([0, 1, 2].map(|row| marked(&state, row)), [false; 3]);
    assert_eq!(count(&state), 0);
}

/// A column that the form of the class of the row does not show has no cell there: the problem goes
/// on the row.
#[test]
fn problem_of_a_column_without_cell() {
    let (_dir, state) = application(true);
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    assert!(
        form.table_cell(cell, &row(&state, 0), &columns[0])
            .is_none()
    );
    assert!(marked(&state, 0));
}
