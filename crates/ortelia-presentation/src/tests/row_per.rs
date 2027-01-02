//! Tests of a table with a row per object that a reference can designate (key `rowPer` of the
//! widget `ContentTable`), on a small application: notes about themes (specification
//! `form-contents`). The presentations of an application, which are shown so, have their own
//! tests (`tests::presentation_editor`).

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{ContentCell, FormCell, FormRef, RowLine};
use crate::test_support::{content_table, equal, folder, form, open_dir, shown_labels};
use crate::tests::content::run;
use crate::tree::tests::tree_intent;
use crate::{AppState, FormIntent, Intent, TreeDetail, TreeIntent};

const VIEW: &str = "racine";

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [
        { "name": "avant", "type": "Detail", "upperBound": -1 },
        { "name": "themes", "type": "Theme", "upperBound": -1 },
        { "name": "notes", "type": "Note", "upperBound": -1, "ordered": false },
        { "name": "page", "type": "Page" } ] },
    { "name": "Page", "references": [
        { "name": "notes", "type": "Note", "upperBound": -1, "ordered": false } ] },
    { "name": "Theme", "attributes": [
        { "name": "nom", "type": "String", "identifier": true },
        { "name": "titre", "type": "String" } ] },
    { "name": "Note", "attributes": [
        { "name": "texte", "type": "String", "lowerBound": 1 },
        { "name": "lieu", "type": "String" } ], "references": [
        { "name": "cible", "type": "Theme", "containment": false },
        { "name": "details", "type": "Detail", "upperBound": -1 } ] },
    { "name": "Detail", "attributes": [ { "name": "quoi", "type": "String" } ] } ] } ] }"#;

/// The application, the root selected: three themes, and the notes `notes`. `element`: the only
/// one of the form of the root.
fn application(element: Json, notes: Json) -> (TempDir, AppState) {
    application_with(element, notes, |_| ())
}

/// [`application`], its `app.json` changed by `edit`.
fn application_with(
    element: Json,
    notes: Json,
    edit: impl FnOnce(&mut Json),
) -> (TempDir, AppState) {
    application_of(MODEL, element, notes, edit)
}

/// [`application_with`], of the model `model`.
fn application_of(
    model: &str,
    element: Json,
    notes: Json,
    edit: impl FnOnce(&mut Json),
) -> (TempDir, AppState) {
    let mut app = json!({ "formatVersion": "0.73", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "tree": { "children": [] }, "form": { "elements": [ element ] } },
            { "class": "Page", "form": { "elements": [ notes_table() ] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW,
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    edit(&mut app);
    let themes = ["t1", "t2", "t3"].map(|nom| json!({ "nom": nom }));
    // Read before the notes: an identifier of a note of the document names nothing in a draft.
    let before: Vec<Json> = (0..20).map(|_| json!({})).collect();
    let data =
        json!({ "avant": before, "themes": themes, "notes": notes, "page": { "notes": notes } });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", model),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    state.prepare();
    (dir, state)
}

fn notes_table() -> Json {
    json!({ "_type_": "Field", "path": "notes",
        "widget": { "_type_": "ContentWithForm",
            "viewer": { "_type_": "ContentTable", "rowPer": "cible" } } })
}

/// The table of the notes, with the form that shows it.
fn table(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    content_table(state, VIEW)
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

/// Types `text` in the field `label` of the row `index`, without leaving it.
fn type_text(state: &mut AppState, index: usize, label: &str, text: &str) {
    let intent = {
        let (form, cell) = table(state);
        let row = row(state, index);
        let scoped = form.row(cell, &row);
        let mut fields = scoped
            .row_form(row.class)
            .expect("a row form")
            .fields
            .iter();
        let field = fields
            .find_map(|field| match &field.cell {
                FormCell::Widget(cell) if field.label.contains(label) => Some(cell),
                _ => None,
            })
            .expect("the field");
        scoped.type_intent(field, text.to_owned())
    };
    run(state, intent);
}

/// The number of problems of the banner.
fn problems(state: &AppState) -> usize {
    let banner = form(state, VIEW).problem_set().banner();
    banner.map_or(0, |problems| problems.count)
}

fn removable(state: &AppState) -> bool {
    let (form, cell) = table(state);
    form.table_buttons(cell)
        .expect("buttons")
        .remove
        .flatten()
        .is_some()
}

/// Scenario "Cible sans objet". A row without object lacks nothing, even once another one changed;
/// and the first character typed in a row whose object has a problem of the document.
#[test]
fn problems_of_the_rows() {
    let notes = json!([ { "cible": "t2" } ]);
    let (_dir, mut state) = application(notes_table(), notes);
    let (shown, cell) = table(&state);
    assert_eq!(shown.table_rows(cell).len(), 3);
    assert!(!shown.modified());
    assert_eq!(problems(&state), 1);
    type_text(&mut state, 1, "lieu", "i");
    assert!(form(&state, VIEW).modified());
    // Read again when the field is left: the only note still has no text.
    problems(&state);
    type_text(&mut state, 1, "texte", "x");
    let (shown, cell) = table(&state);
    let select = shown.select_intent(cell, shown.table_rows(cell)[1]);
    run(&mut state, select);
    assert_eq!(problems(&state), 0);
}

/// A note of the document that holds nothing but a target that no longer exists: it can be
/// removed, and stays when the document changes elsewhere.
#[test]
fn empty_object_of_the_document() {
    let notes = json!([ { "cible": "ancien" } ]);
    let (_dir, mut state) = application(notes_table(), notes);
    select(&mut state, 0);
    assert!(!removable(&state));
    select(&mut state, 3);
    assert!(removable(&state));
    rename_title(&mut state);
    let (shown, cell) = table(&state);
    assert_eq!(shown.table_rows(cell).len(), 4);
    select(&mut state, 3);
    let (shown, cell) = table(&state);
    let remove = shown.table_buttons(cell).expect("buttons").remove.flatten();
    run(&mut state, remove.expect("the note"));
    run(&mut state, Intent::form(VIEW, FormIntent::Apply));
    let (shown, cell) = table(&state);
    assert_eq!(shown.table_rows(cell).len(), 3);
    assert_eq!(problems(&state), 0);
}

/// Changes the title of the first theme, as another view would.
fn rename_title(state: &mut AppState) {
    let document = state.app.as_mut().expect("open").context.document_mut();
    let store = document.store();
    let model = store.model();
    let class = model.class(model.class_id("Theme").expect("Theme"));
    let titre = class.attribute("titre").expect("titre");
    let themes = store.descendants(document.root());
    let theme = (themes.into_iter()).find(|&obj| store.class_of(obj) == class.id());
    let theme = theme.expect("a theme");
    let mut edit = document.edit();
    edit.set(theme, titre, Value::Str("neuf")).expect("set");
    drop(edit);
    state.prepare();
}

/// The rows without object keep their names when the document changes elsewhere: a dialog open
/// on one of them answers it.
#[test]
fn row_kept_when_the_document_changes() {
    let (_dir, mut state) = application(notes_table(), json!([]));
    let before = row(&state, 2).object;
    rename_title(&mut state);
    assert_eq!(row(&state, 2).object, before);
}

/// In the form of an object contained, the table is an ordinary one: it has a row per object, and
/// the form of its row selected.
#[test]
fn table_of_an_object_contained() {
    let page = json!({ "_type_": "Field", "path": "page", "widget": { "_type_": "ContentForm" } });
    let notes = json!([ { "cible": "t2", "texte": "a" } ]);
    let (_dir, mut state) = application(page, notes.clone());
    let detail = |state: &AppState| {
        let (form, cell) = table(state);
        assert_eq!(form.table_rows(cell).len(), 1);
        matches!(form.row_detail(cell), Some(TreeDetail::Object { .. }))
    };
    assert!(!detail(&state));
    select(&mut state, 0);
    assert!(detail(&state));

    let (_dir, mut state) = application(notes_table(), notes);
    select(&mut state, 1);
    let (form, cell) = table(&state);
    assert!(matches!(
        form.row_detail(cell),
        Some(TreeDetail::Object { .. })
    ));
}

/// Scenario "Onglet de la case cochée": the form of the row shows the tab of the object just
/// created, and keeps it once the box is unchecked.
#[test]
fn tab_of_the_box_checked() {
    let model = MODEL.replace(
        r#"{ "name": "details", "type": "Detail", "upperBound": -1 }"#,
        r#"{ "name": "details", "type": "Detail" }"#,
    );
    let (_dir, mut state) = application_of(&model, notes_table(), json!([]), |app| {
        let details = json!({ "_type_": "Field", "path": "details",
            "widget": { "_type_": "ContentForm" } });
        let tabs = json!([
            { "label": "un", "elements": [ { "_type_": "Field", "path": "texte" } ] },
            { "label": "deux", "elements": [ details ] } ]);
        app["labels"]["items"] = json!([
            { "_type_": "TextLabel", "key": "un", "texts": [ { "lang": "fr", "text": "Un" } ] },
            { "_type_": "TextLabel", "key": "deux",
              "texts": [ { "lang": "fr", "text": "Deux" } ] } ]);
        let items = app["presentations"]["items"].as_array_mut();
        items.expect("a list").push(json!({ "class": "Note",
            "form": { "elements": [ { "_type_": "Tabs", "tabs": tabs } ] } }));
    });
    select(&mut state, 1);
    let current = |state: &AppState| -> String {
        let labels = shown_labels(&form(state, VIEW));
        let tabs = labels.into_iter().find(|label| label.starts_with('|'));
        tabs.expect("the tabs")
    };
    let check = |state: &mut AppState| {
        let (shown, cell) = table(state);
        let columns = shown.content_columns(cell).expect("columns");
        let column = columns.iter().find(|column| column.is_check());
        let row = shown.table_rows(cell)[1];
        let place = shown.table_cell(cell, row, column.expect("a column of boxes"));
        let place = place.expect("a cell");
        let FormCell::Content(content) = place.cell else {
            panic!("a box");
        };
        let intent = place.form.content_form(content).toggle;
        run(state, intent.expect("a box that can be clicked"));
    };
    assert_eq!(current(&state), "|Un*|Deux|");
    check(&mut state);
    assert_eq!(current(&state), "|Un|Deux*|");
    check(&mut state);
    assert_eq!(current(&state), "|Un|Deux*|");
}

/// The style of a row follows its class, and that of a column of the table section has no effect
/// here (specification `styles`). A condition on the theme designated is read in the document while
/// the note is changed: the copy keeps its target by name.
#[test]
fn style_of_a_row() {
    let notes = json!([ { "cible": "t2", "texte": "a" } ]);
    let (_dir, mut state) = application_with(notes_table(), notes, |app| {
        app["styles"]["items"] = json!([
            { "name": "fort", "bold": true }, { "name": "code", "monospace": true } ]);
        let columns = json!([ { "path": "texte", "style": { "default": "code" } } ]);
        let rule = json!({ "when": equal("cible.nom", "t2"), "style": "fort" });
        let items = app["presentations"]["items"].as_array_mut();
        items.expect("a list").push(json!({ "class": "Note",
            "table": { "columns": columns }, "style": { "rules": [ rule ] } }));
    });
    let bold = |state: &AppState| -> Vec<bool> {
        let (form, cell) = table(state);
        let columns = form.content_columns(cell).expect("columns");
        let mut styles = form.row_styles(cell);
        (form.table_rows(cell).into_iter())
            .map(|row| {
                let own = styles.row(row);
                for column in columns {
                    assert_eq!(styles.cell(row, column, own), own.style());
                }
                own.style().bold
            })
            .collect()
    };
    assert_eq!(bold(&state), [false, true, false]);
    type_text(&mut state, 1, "texte", "b");
    assert_eq!(bold(&state), [false, true, false]);
}
