//! Tests of the form of the row selected of a content in a table (widget `ContentWithForm`), whose
//! object holds contents (specification `form-contents`).

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{ContentCell, ContentLine, FieldValue, FormCell, FormRef, RowLine, Slot};
use crate::test_support::{cells_of, folder, form, open_dir, presentation_of};
use crate::tests::content::{content_cell_of, revision, rows_of, run};
use crate::tests::label_editor::edit_json;
use crate::tree::tests::select_row;
use crate::{AppState, FormIntent, Intent, TreeDetail};

const VIEW: &str = "racine";

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] },
    { "name": "Item", "attributes": [ { "name": "name", "type": "String" } ], "references": [
        { "name": "parts", "type": "Part", "upperBound": -1 },
        { "name": "note", "type": "Note" } ] },
    { "name": "Part", "attributes": [ { "name": "name", "type": "String", "lowerBound": 1 } ],
      "references": [ { "name": "parts", "type": "Part", "upperBound": -1 } ] },
    { "name": "Note", "attributes": [ { "name": "text", "type": "String" } ] } ] } ] }"#;

/// Three items, of one, two and one parts; the second part of the second one holds a part. The
/// tree shows the root, the items and their parts; the root is selected. `part`: the first part
/// of the second item.
fn application(part: Json) -> (TempDir, AppState) {
    let app = json!({ "formatVersion": "0.73", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "ElementLabel", "element": "Item.parts",
              "texts": [ { "lang": "fr", "text": "Pièces" } ] },
            { "_type_": "ElementLabel", "element": "Item.note",
              "texts": [ { "lang": "fr", "text": "Remarque" } ] } ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "tree": { "children": [ { "path": "items" } ] },
              "form": { "elements": [ { "_type_": "Field", "path": "items",
                  "widget": { "_type_": "ContentWithForm",
                      "viewer": { "_type_": "ContentTable" } } } ] } },
            { "class": "Item", "label": { "path": "name" }, "table": { "filter": true },
              "tree": { "children": [ { "path": "parts" } ] } },
            { "class": "Part", "label": { "path": "name" } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 3, "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW,
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    let data = json!({ "items": [
        { "name": "a", "parts": [ { "name": "a1" } ] },
        { "name": "b", "parts": [ part, { "name": "b2", "parts": [ { "name": "b21" } ] } ] },
        { "name": "c", "parts": [ { "name": "c1" } ] } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    select_row(&mut state, 0);
    (dir, state)
}

fn opened() -> (TempDir, AppState) {
    application(json!({ "name": "b1" }))
}

fn table(state: &AppState) -> ContentCell {
    content_cell_of(state, VIEW)
}

fn row(state: &AppState, place: usize) -> RowLine {
    rows_of(state, VIEW).swap_remove(place)
}

fn select(state: &mut AppState, place: usize) {
    let intent = form(state, VIEW).select_intent(&table(state), &row(state, place));
    run(state, intent);
}

/// The text of the first field of the object of `line`, a row of the content `cell` of `form`.
fn name_in(form: FormRef<'_>, cell: &ContentCell, line: &RowLine) -> String {
    let FormCell::Widget(field) = &form.row_form(line.class).expect("a row form").fields[0].cell
    else {
        panic!("a field")
    };
    match form.row(cell, line).value(field) {
        FieldValue::Text(text) => text,
        other => panic!("{other:?}"),
    }
}

/// The contents in the form of the row selected, each with this form and its label.
fn contents(state: &AppState) -> Vec<(String, FormRef<'_>, &ContentCell)> {
    let cells = cells_of(form(state, VIEW));
    (1..cells.len())
        .filter_map(|place| match (cells[place - 1].1, cells[place]) {
            (FormCell::Label(label), (form, FormCell::Content(content))) => {
                Some((label.clone(), form, content))
            }
            _ => None,
        })
        .collect()
}

/// The form of the row: the label of each content, then its lines, each after its depth; `+` for
/// the button that adds, with its label if it has one, and `-` for an empty reference.
fn detail(state: &AppState) -> Vec<(String, Vec<String>)> {
    (contents(state).into_iter())
        .map(|(label, form, cell)| {
            let text = |line: &ContentLine| match line {
                ContentLine::Row(row) => name_in(form, cell, row),
                ContentLine::Empty { .. } => "-".to_owned(),
                ContentLine::Add(add) => format!("+{}", add.label.as_deref().unwrap_or_default()),
            };
            let lines = form.content_lines(cell);
            let lines = lines.iter();
            let lines = lines.map(|line| format!("{} {}", line.depth(), text(line)));
            (label, lines.collect())
        })
        .collect()
}

/// The lines of the parts of the row selected.
fn parts(state: &AppState) -> Vec<String> {
    detail(state).remove(0).1
}

/// The parts of the row selected, with the form that shows them.
fn parts_cell(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    let (_, form, cell) = contents(state).remove(0);
    (form, cell)
}

/// The row at the line `place` of the parts.
fn detail_row(state: &AppState, place: usize) -> RowLine {
    let (form, cell) = parts_cell(state);
    form.content_lines(cell)[place]
        .row()
        .expect("a row")
        .clone()
}

/// Adds a part to the row selected.
fn add_part(state: &mut AppState) {
    let (shown, cell) = parts_cell(state);
    let Some(ContentLine::Add(add)) = shown.content_lines(cell).last().cloned() else {
        panic!("a button that adds")
    };
    let class = shown.content_classes(add.reference)[0].0;
    let intent = shown.add_intent(cell, &add, class);
    run(state, intent);
}

/// Types `text` in the first field of `line`, a part of the row selected.
fn type_part(state: &mut AppState, line: &RowLine, text: &str) {
    let (shown, cell) = parts_cell(state);
    let row_form = shown.row_form(line.class).expect("a row form");
    let FormCell::Widget(field) = &row_form.fields[0].cell else {
        panic!("a field")
    };
    let intent = (shown.row(cell, line)).type_intent(field, text.to_owned());
    run(state, intent);
}

/// Types `text` in the first field of the row `line` of the table of the view `racine`.
pub(crate) fn type_name(state: &mut AppState, line: &RowLine, text: &str) {
    let shown = form(state, VIEW);
    let row_form = shown.row_form(line.class).expect("a row form");
    let FormCell::Widget(field) = &row_form.fields[0].cell else {
        panic!("a field")
    };
    let intent = (shown.row(&table(state), line)).type_intent(field, text.to_owned());
    run(state, intent);
}

/// The names of the rows of the table, in the order shown.
fn names(state: &AppState) -> Vec<String> {
    let rows = rows_of(state, VIEW);
    let (shown, cell) = (form(state, VIEW), table(state));
    (rows.iter().map(|row| name_in(shown, &cell, row))).collect()
}

fn apply(state: &mut AppState) {
    run(state, Intent::form(VIEW, FormIntent::Apply));
}

/// The place of the row selected.
fn selected(state: &AppState) -> Option<usize> {
    form(state, VIEW).selected_row(&table(state))
}

/// Scenario "Ligne sélectionnée", then another row.
#[test]
fn form_of_the_row_selected() {
    let (_dir, mut state) = opened();
    select(&mut state, 1);
    let found = detail(&state);
    // The part `b1` has its own button that adds, under it.
    assert_eq!(found[0].0, "Pièces");
    assert_eq!(
        found[0].1,
        ["0 b1", "1 +", "0 b2", "1 b21", "2 +", "1 +", "0 +"]
    );
    assert_eq!(found[1], ("Remarque".to_owned(), vec!["0 -".to_owned()]));

    select(&mut state, 0);
    assert_eq!(parts(&state), ["0 a1", "1 +", "0 +"]);
    assert!(!form(&state, VIEW).modified());
    // The rows of the table are its objects, not those of their contents.
    assert_eq!(names(&state), ["a", "b", "c"]);
}

/// The same content cited twice, under conditions that exclude each other: each row shows it once,
/// under the label of the field that holds for it.
#[test]
fn content_cited_twice() {
    let (dir, _) = opened();
    edit_json(&dir.path().join("app.json"), |app| {
        let named = json!({ "_type_": "Compare", "path": "name", "op": "EQ", "value": "a" });
        let field = |label: &str, visible: Json| json!({ "_type_": "Field", "path": "parts", "label": label, "visible": visible });
        presentation_of(app, "Item")["form"] = json!({ "elements": [
            { "_type_": "Field", "path": "name" },
            field("premier", named.clone()),
            field("autre", json!({ "_type_": "Not", "condition": named })) ] });
        for (key, text) in [("premier", "Du premier"), ("autre", "Des autres")] {
            let label = json!({ "_type_": "TextLabel", "key": key,
                "texts": [ { "lang": "fr", "text": text } ] });
            let labels = app["labels"]["items"].as_array_mut().expect("labels");
            labels.push(label);
        }
    });
    let mut state = open_dir(&dir);
    select_row(&mut state, 0);
    for (place, label, first) in [(0, "Du premier", "0 a1"), (2, "Des autres", "0 c1")] {
        select(&mut state, place);
        let found = detail(&state);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].0.as_str(), found[0].1[0].as_str()),
            (label, first)
        );
    }
}

/// Scenario "Aucune ligne sélectionnée".
#[test]
fn no_row_selected() {
    let (_dir, state) = opened();
    let invite = form(&state, VIEW).row_detail(&table(&state));
    assert!(matches!(invite, Some(TreeDetail::Invite(_))));
}

/// The contents of the form and the cells are in the same copy.
#[test]
fn content_and_cell_applied_together() {
    let (_dir, mut state) = opened();
    let before = revision(&state);
    select(&mut state, 1);
    add_part(&mut state);
    assert_eq!(
        selected(&state),
        Some(1),
        "the selection stays in the table"
    );
    let added = detail_row(&state, 6);
    type_part(&mut state, &added, "b3");
    let first = row(&state, 0);
    type_name(&mut state, &first, "z");
    apply(&mut state);

    assert_eq!(revision(&state), before + 1);
    assert!(!form(&state, VIEW).modified());
    assert_eq!(names(&state), ["z", "b", "c"]);
    select(&mut state, 1);
    assert!(
        parts(&state).contains(&"0 b3".to_owned()),
        "{:?}",
        parts(&state)
    );
}

/// An object of the form moved, then removed: the row selected stays the same.
#[test]
fn object_of_the_form_moved_and_removed() {
    let (_dir, mut state) = opened();
    select(&mut state, 1);
    let second = detail_row(&state, 2);
    let (shown, cell) = parts_cell(&state);
    let up = shown.move_intent(cell, &second, true);
    run(&mut state, up);
    assert_eq!(parts(&state)[0], "0 b2");
    assert_eq!(selected(&state), Some(1));

    let first = detail_row(&state, 0);
    let (shown, cell) = parts_cell(&state);
    let remove = shown.remove_intent(cell, &first);
    run(&mut state, remove);
    assert_eq!(parts(&state), ["0 b1", "1 +", "0 +"]);
    assert_eq!(selected(&state), Some(1));
}

/// The row selected moved by the button of the table, then the rows filtered: the form
/// follows its row.
#[test]
fn form_follows_its_row() {
    let (_dir, mut state) = opened();
    select(&mut state, 1);
    let buttons = form(&state, VIEW)
        .table_buttons(&table(&state))
        .expect("buttons");
    let [_, down] = buttons.moves.expect("an ordered list");
    run(&mut state, down.expect("not the last one"));
    assert_eq!(names(&state), ["a", "c", "b"]);
    assert_eq!(selected(&state), Some(2));
    assert_eq!(parts(&state)[0], "0 b1");

    let filter = form(&state, VIEW).filter_intent(&table(&state), "b".into());
    run(&mut state, filter);
    assert_eq!(names(&state), ["b"]);
    assert_eq!(parts(&state)[0], "0 b1");
}

/// Scenario "Ligne ajoutée, ligne retirée", for the row added.
#[test]
fn row_added_with_empty_contents() {
    let (_dir, mut state) = opened();
    let buttons = form(&state, VIEW)
        .table_buttons(&table(&state))
        .expect("buttons");
    let add = buttons.add[0].intent.clone();
    run(&mut state, add.expect("a class to add"));
    assert_eq!(selected(&state), Some(3));
    let expected = [("Pièces", "0 +"), ("Remarque", "0 -")];
    assert_eq!(
        detail(&state),
        expected.map(|(l, t)| (l.to_owned(), vec![t.to_owned()]))
    );
}

/// Requirement "Problèmes hors des colonnes": a part without its name, in a row not selected.
#[test]
fn problem_in_a_row_not_selected() {
    let (_dir, mut state) = application(json!({}));
    select(&mut state, 0);
    let cell = table(&state);
    let shown = form(&state, VIEW);
    let set = shown.problem_set();
    let marked = |place| {
        set.table_row(&cell, &row(&state, place))
            .map(|p| p.lines.len())
    };
    assert_eq!([marked(0), marked(1), marked(2)], [None, Some(1), None]);
    assert_eq!(set.banner().map(|problems| problems.count), Some(1));

    // In its form, its field is framed, and its row still tells it.
    select(&mut state, 1);
    let line = detail_row(&state, 0);
    let (parts, parts_cell) = parts_cell(&state);
    let row_form = parts.row_form(line.class).expect("a row form");
    let FormCell::Widget(name) = &row_form.fields[0].cell else {
        panic!("a field")
    };
    let shown = form(&state, VIEW);
    let set = shown.problem_set();
    let Some(TreeDetail::Object { object, .. }) = shown.row_detail(&cell) else {
        panic!("the form of the row")
    };
    let inner = set.content_object(&cell, Slot::Object(object));
    assert!(inner.row(parts_cell, &line).field(name).is_some());
    assert!(set.table_row(&cell, &row(&state, 1)).is_some());
}

/// Scenario "Saisie en cours dans la fiche": the field typed in goes away with its row, and
/// never tells that it is left.
#[test]
fn row_selected_during_a_typing_in_the_form() {
    let (_dir, mut state) = opened();
    let problems = |state: &AppState| {
        let shown = form(state, VIEW);
        shown.problem_set().banner().map(|problems| problems.count)
    };
    select(&mut state, 1);
    let line = detail_row(&state, 0);
    type_part(&mut state, &line, "");
    assert_eq!(problems(&state), None, "during the typing");
    // The same row again: the field is still there.
    select(&mut state, 1);
    assert_eq!(problems(&state), None);
    select(&mut state, 0);
    assert_eq!(problems(&state), Some(1), "once the field is gone");
}

/// Scenario "Objet reçu dans une fiche": a part of the third item, selected in the tree.
#[test]
fn object_of_a_form_received() {
    let (_dir, mut state) = opened();
    let place = crate::tree::tests::row(&state, "c1");
    select_row(&mut state, place);
    assert_eq!(selected(&state), Some(2));
    let revealed = form(&state, VIEW)
        .revealed_row(&table(&state))
        .expect("shown");
    assert_eq!(revealed.row, Some(2));
    assert_eq!(parts(&state)[0], "0 c1");
}

/// Shows the parts of an item in a table with the form of its row too, in the form of its own row.
fn nested() -> (TempDir, AppState) {
    let (dir, _) = opened();
    edit_json(&dir.path().join("app.json"), |app| {
        presentation_of(app, "Item")["form"] = json!({ "elements": [
            { "_type_": "Field", "path": "name" },
            { "_type_": "Field", "path": "parts", "widget": { "_type_": "ContentWithForm",
                "viewer": { "_type_": "ContentTable" }, "side": "right" } } ] });
    });
    let mut state = open_dir(&dir);
    select_row(&mut state, 0);
    (dir, state)
}

/// The table of the parts, in the form of the item selected.
fn inner_table(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    (cells_of(form(state, VIEW)).into_iter())
        .filter_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.is_table() => Some((form, content)),
            _ => None,
        })
        .nth(1)
        .expect("the table of the parts")
}

fn select_part(state: &mut AppState, place: usize) {
    let (shown, cell) = inner_table(state);
    let intent = shown.select_intent(cell, shown.table_rows(cell)[place]);
    run(state, intent);
}

/// Scenario "Fiche dans une fiche".
#[test]
fn form_in_a_form() {
    let (_dir, mut state) = nested();
    let before = revision(&state);
    select(&mut state, 1);
    let (shown, cell) = inner_table(&state);
    assert_eq!(shown.table_rows(cell).len(), 2);
    assert!(matches!(
        shown.row_detail(cell),
        Some(TreeDetail::Invite(_))
    ));
    select_part(&mut state, 1);
    // The form of the part `b2`, whose part `b21` is in lines.
    assert_eq!(detail(&state).remove(0).1[0], "0 b21");
    let line = detail_row(&state, 0);
    type_part(&mut state, &line, "b22");
    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    assert_eq!(selected(&state), Some(1));
    let (shown, cell) = inner_table(&state);
    assert_eq!(shown.selected_row(cell), Some(1));
    assert_eq!(detail(&state).remove(0).1[0], "0 b22");

    // Another item: no row of its own table is selected.
    select(&mut state, 0);
    let (shown, cell) = inner_table(&state);
    assert_eq!(shown.selected_row(cell), None);
}

/// Scenario "Objet reçu dans une fiche", in two tables.
#[test]
fn object_received_in_a_form_in_a_form() {
    let (_dir, mut state) = nested();
    let place = crate::tree::tests::row(&state, "b2");
    select_row(&mut state, place);
    assert_eq!(selected(&state), Some(1));
    let (shown, cell) = inner_table(&state);
    assert_eq!(shown.selected_row(cell), Some(1));
}
