//! Tests of a content in a table with a column per object (widget `ContentColumns`), on a small
//! application: items whose texts are shown in a column per language (specification
//! `form-contents`).

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::chooser::ChooserIntent;
use crate::form::{ContentCell, FieldValue, FormCell, FormRef, RowLine};
use crate::test_support::{folder, form, open_dir};
use crate::tests::content::run;
use crate::tree::tests::tree_intent;
use crate::{AppState, FormIntent, Intent, TreeIntent};

const VIEW: &str = "racine";

const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "attributes": [ { "name": "name", "type": "String" } ], "references": [
        { "name": "langs", "type": "Lang", "upperBound": -1 },
        { "name": "items", "type": "Item", "upperBound": -1, "ordered": false },
        { "name": "groups", "type": "Group", "upperBound": -1 } ] },
    { "name": "Group", "references": [
        { "name": "items", "type": "Item", "upperBound": -1 } ] },
    { "name": "Lang", "attributes": [
        { "name": "code", "type": "String", "identifier": true },
        { "name": "name", "type": "String" } ] },
    { "name": "Item", "attributes": [ { "name": "name", "type": "String" } ], "references": [
        { "name": "texts", "type": "Text", "upperBound": -1 } ] },
    { "name": "Text", "attributes": [ { "name": "text", "type": "String" } ], "references": [
        { "name": "lang", "type": "Lang", "containment": false } ] } ] } ] }"#;

/// The application, the root selected: two languages of the same label, and three items, the last
/// one without text. `elements`: those of the form of the root after its name.
fn application(elements: Json) -> (TempDir, AppState) {
    let mut fields = vec![json!({ "_type_": "Field", "path": "name" })];
    fields.extend(elements.as_array().expect("elements").iter().cloned());
    let app = json!({ "formatVersion": "0.68", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "choosers": [ { "_type_": "TreeChooser", "id": "code", "origins": [ { "class": "Root" } ],
            "selectable": [ { "class": "Lang" } ], "result": "Path" } ],
        "presentations": { "items": [
            { "class": "Root", "tree": { "children": [ { "path": "langs" } ] },
              "form": { "elements": fields } },
            { "class": "Lang", "label": { "path": "name" },
              "form": { "elements": [ { "_type_": "Field", "path": "code" } ] } },
            { "class": "Item", "form": { "elements": [
                { "_type_": "Field", "path": "name" },
                { "_type_": "Field", "path": "texts",
                  "widget": { "_type_": "ContentColumns", "by": "lang", "value": "text" } } ] } },
            { "class": "Group", "tree": { "children": [] },
              "form": { "elements": [ table_of("items") ] } },
            { "class": "Text",
              "features": [ { "path": "text", "chooser": "code", "editable": false } ] } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW,
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    let text = |lang: &str, text: &str| json!({ "lang": lang, "text": text });
    let mut data = json!({ "name": "r",
        "langs": [ { "code": "fr", "name": "Français" }, { "code": "fr-CA", "name": "Français" } ],
        "items": [
            { "name": "a", "texts": [ text("fr", "2"), text("fr-CA", "1") ] },
            { "name": "b", "texts": [ text("fr", "1"), text("fr-CA", "2") ] },
            { "name": "c" } ] });
    if elements.to_string().contains("groups") {
        let group = |name: &str| json!({ "items": [ { "name": name, "texts": [ text("fr", "3"), text("fr-CA", "4") ] } ] });
        data["groups"] = json!([group("d"), group("e")]);
    }
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    (dir, state)
}

fn table_of(path: &str) -> Json {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentTable" } })
}

/// The content cell at `index` among those of the form.
fn content(state: &AppState, index: usize) -> ContentCell {
    let cells = &form(state, VIEW).form().expect("a form").cells;
    let mut contents = cells.iter().filter_map(|cell| match cell {
        FormCell::Content(content) => Some(content.clone()),
        _ => None,
    });
    contents.nth(index).expect("a content field")
}

fn rows(state: &AppState, cell: &ContentCell) -> Vec<RowLine> {
    let shown = form(state, VIEW);
    if cell.is_table() {
        return shown.table_rows(cell).into_iter().cloned().collect();
    }
    let lines = shown.content_lines(cell);
    lines
        .iter()
        .filter_map(|line| line.row().cloned())
        .collect()
}

/// Reads the cell of the column `column` of the row `row`.
fn in_cell<R>(
    state: &AppState,
    cell: &ContentCell,
    (row, column): (usize, usize),
    read: impl FnOnce(FormRef<'_>, &FormCell) -> R,
) -> R {
    let shown = form(state, VIEW);
    let column = &shown.content_columns(cell).expect("a table")[column];
    let row = &rows(state, cell)[row];
    let found = shown.table_cell(cell, row, column).expect("a cell");
    read(found.form, found.cell)
}

fn text(state: &AppState, cell: &ContentCell, place: (usize, usize)) -> String {
    in_cell(state, cell, place, |form, cell| {
        let FormCell::Widget(field) = cell else {
            panic!("a field")
        };
        match form.value(field) {
            FieldValue::Text(text) => text,
            other => panic!("{other:?}"),
        }
    })
}

fn names(state: &AppState, cell: &ContentCell) -> Vec<String> {
    (0..rows(state, cell).len())
        .map(|row| text(state, cell, (row, 0)))
        .collect()
}

/// Types the name of the root, then applies.
fn rename_root(state: &mut AppState, name: &str) {
    let shown = form(state, VIEW);
    let cells = &shown.form().expect("a form").cells;
    let field = cells.iter().find_map(|cell| match cell {
        FormCell::Widget(field) => Some(field),
        _ => None,
    });
    let typed = shown.type_intent(field.expect("the name"), name.to_owned());
    let apply = shown.intent(FormIntent::Apply);
    run(state, typed);
    run(state, apply);
}

/// Two columns whose objects have the same label: a click on the header of one sorts by it, and
/// it alone has the arrow.
#[test]
fn columns_of_the_same_header() {
    let (_dir, mut state) = application(json!([table_of("items")]));
    let cell = content(&state, 0);
    let labels: Vec<String> = (form(&state, VIEW)
        .content_columns(&cell)
        .expect("a table")
        .iter())
    .map(|column| column.label.clone())
    .collect();
    assert_eq!(labels[1..], ["Français", "Français"]);
    let sort = |state: &mut AppState, column: usize| -> (Vec<String>, Vec<String>) {
        let intent = form(state, VIEW).sort_intent(&cell, column);
        run(state, intent.expect("a list without order"));
        let shown = form(state, VIEW);
        let columns = shown.content_columns(&cell).expect("a table");
        let arrows = columns
            .iter()
            .map(|c| shown.sort_indicator(&cell, c).unwrap_or_default());
        (names(state, &cell), arrows.collect())
    };
    let (order, arrows) = sort(&mut state, 2);
    assert_eq!((order[0].as_str(), order[1].as_str()), ("a", "b"));
    assert_eq!(arrows, ["", "", "⏶"]);
    let (order, arrows) = sort(&mut state, 1);
    assert_eq!((order[0].as_str(), order[1].as_str()), ("b", "a"));
    assert_eq!(arrows, ["", "⏶", ""]);
}

fn remove_first(state: &mut AppState, table: &ContentCell) {
    let first = rows(state, table).remove(0);
    let select = form(state, VIEW).select_intent(table, &first);
    run(state, select);
    let buttons = form(state, VIEW).table_buttons(table);
    let remove = buttons.and_then(|buttons| buttons.remove).flatten();
    run(state, remove.expect("a row selected"));
}

/// The number of texts of the document, and that of its references that designate nothing.
fn texts_and_unresolved(state: &AppState) -> (usize, usize) {
    let store = state.app.as_ref().expect("app").context.document().store();
    let texts = (store.descendants(store.root().expect("a root")).into_iter())
        .filter(|&obj| store.model().class_name(store.class_of(obj)) == "Text");
    (texts.count(), store.unresolved_count())
}

/// The same with the tables in the forms of the nodes of a tree: only one node is selected, and
/// the texts of the others go too.
#[test]
fn column_removed_from_the_tables_of_every_node() {
    let mut tree = table_of("groups");
    tree["widget"] = json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree" } });
    let (_dir, mut state) = application(json!([table_of("langs"), tree]));
    let groups = content(&state, 1);
    let select = form(&state, VIEW).content_tree(&groups).select_intent(0);
    run(&mut state, select.expect("a node"));
    assert_eq!(texts_and_unresolved(&state), (8, 0));
    let langs = content(&state, 0);
    remove_first(&mut state, &langs);
    rename_root(&mut state, "k");
    // Those of the items out of the groups, which the form does not show, stay.
    assert_eq!(texts_and_unresolved(&state), (6, 2));
}

/// A language removed while the table of the items is hidden by its condition: its texts go with
/// it all the same.
#[test]
fn column_removed_while_its_table_is_hidden() {
    let mut items = table_of("items");
    items["visible"] = json!({ "_type_": "Compare", "path": "name", "op": "NE", "value": "h" });
    let (_dir, mut state) = application(json!([table_of("langs"), items]));
    rename_root(&mut state, "h");
    let langs = content(&state, 0);
    remove_first(&mut state, &langs);
    rename_root(&mut state, "k");
    assert_eq!(texts_and_unresolved(&state), (2, 0));
    let items = content(&state, 1);
    assert_eq!(text(&state, &items, (0, 1)), "1");
}

/// The same content in rows, then in a table: both are drawn, and the filter and the sort are
/// those of the table alone.
#[test]
fn content_in_rows_and_in_a_table() {
    let in_rows = json!({ "_type_": "Field", "path": "items" });
    let (_dir, mut state) = application(json!([in_rows, table_of("items")]));
    let (in_rows, table) = (content(&state, 0), content(&state, 1));
    assert!(form(&state, VIEW).content_columns(&in_rows).is_none());
    let columns = |state: &AppState| form(state, VIEW).content_columns(&table).map(<[_]>::len);
    assert_eq!(columns(&state), Some(3));
    let intent = form(&state, VIEW).filter_intent(&table, "b".into());
    run(&mut state, intent);
    assert_eq!(names(&state, &table), ["b"]);
    assert_eq!(rows(&state, &in_rows).len(), 3);
}

/// The `…` button of a cell without object yet, whose field cannot be typed in: it opens the
/// dialog, and its answer fills the cell.
#[test]
fn empty_cell_filled_by_a_chooser() {
    let (_dir, mut state) = application(json!([table_of("items")]));
    let cell = content(&state, 0);
    // In the document, then in the draft that the first answer made.
    for column in [1, 2] {
        assert_eq!(text(&state, &cell, (2, column)), "");
        let open: Intent = in_cell(&state, &cell, (2, column), |form, cell| {
            let FormCell::Widget(field) = cell else {
                panic!("a field")
            };
            let button = form.chooser(field).expect("a chooser");
            assert!(button.enabled);
            form.chooser_intent(&button)
        });
        run(&mut state, open);
        let rows = state.chooser().expect("the dialog").row_count();
        let intent = Intent::Chooser(ChooserIntent::Click { row: rows - 1 });
        run(&mut state, intent);
        run(&mut state, Intent::Chooser(ChooserIntent::Choose));
        assert_eq!(text(&state, &cell, (2, column)), "fr-CA");
    }
}
