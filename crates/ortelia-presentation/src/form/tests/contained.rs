//! Tests of a content shown in the form of its object (widget `ContentForm`, specification
//! `form-contents`, and the tab of an object received of `form-tabs`), on a small application of
//! boards, each with a panel that has a table of columns.

use ortelia_model::store::ObjectId;
use ortelia_model::validation::Severity;
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};

use super::*;
use crate::chooser::tests::store;
use crate::test_support::{show_tab, shown_labels};
use crate::tests::content::{revision, run};

const VIEW: &str = "tableau";

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [ { "name": "boards", "type": "Board", "upperBound": -1 } ] },
    { "name": "Board",
      "attributes": [ { "name": "name", "type": "String", "identifier": true } ],
      "references": [
        { "name": "panel", "type": "Panel" },
        { "name": "other", "type": "Panel" },
        { "name": "main", "type": "Panel", "lowerBound": 1 },
        { "name": "shape", "type": "Shape" },
        { "name": "node", "type": "Node" },
        { "name": "options", "type": "Options" },
        { "name": "note", "type": "Note" } ] },
    { "name": "Note", "attributes": [ { "name": "text", "type": "String" } ],
      "references": [ { "name": "about", "type": "Board", "containment": false } ],
      "constraints": [ { "name": "known", "message": "known", "severity": "ERROR", "condition":
        { "_type_": "Compare", "path": "about.name", "op": "EQ", "value": "b" } } ] },
    { "name": "Panel",
      "attributes": [ { "name": "title", "type": "String", "lowerBound": 1 } ],
      "references": [ { "name": "columns", "type": "Column", "upperBound": -1 } ] },
    { "name": "Column",
      "attributes": [ { "name": "name", "type": "String" }, { "name": "width", "type": "Int" } ],
      "references": [ { "name": "rules", "type": "Rule", "upperBound": -1 } ] },
    { "name": "Rule", "attributes": [ { "name": "text", "type": "String" } ] },
    { "name": "Shape", "abstract": true,
      "attributes": [ { "name": "name", "type": "String" } ] },
    { "name": "Circle", "superClass": "Shape",
      "attributes": [ { "name": "radius", "type": "Int" } ] },
    { "name": "Square", "superClass": "Shape",
      "attributes": [ { "name": "side", "type": "Int" } ] },
    { "name": "Node", "attributes": [ { "name": "name", "type": "String" } ],
      "references": [ { "name": "next", "type": "Node" } ] },
    { "name": "Options", "attributes": [ { "name": "text", "type": "String" } ],
      "references": [ { "name": "rules", "type": "Rule", "upperBound": -1 } ] } ] } ] }"#;

const BOARDS: &str = r#"[ { "name": "b",
    "panel": { "title": "P", "columns": [
        { "name": "c1", "width": 1 },
        { "name": "c2", "width": 2, "rules": [ { "text": "r" } ] } ] },
    "main": { "title": "M", "columns": [ { "name": "c1" }, { "name": "c4" } ] },
    "shape": { "_type_": "Circle", "name": "rond", "radius": 3 },
    "node": { "name": "n1", "next": { "name": "n2" } },
    "options": { "text": "o", "rules": [ { "text": "x" }, { "text": "y" } ] },
    "note": { "text": "t", "about": "b" } } ]"#;

fn field_json(path: &str) -> Json {
    json!({ "_type_": "Field", "path": path })
}

fn contained(path: &str) -> Json {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentForm" } })
}

fn tabs_json(tabs: &[(&str, Json)]) -> Json {
    let tabs: Vec<Json> = (tabs.iter())
        .map(|(label, elements)| json!({ "label": label, "elements": elements }))
        .collect();
    json!({ "_type_": "Tabs", "tabs": tabs })
}

/// The application, whose form of `Board` has the elements `elements`; the source is read-only if
/// `read_only`.
fn boards_app(elements: &Json, read_only: bool) -> TempDir {
    let table = json!({ "_type_": "ContentWithForm",
        "viewer": { "_type_": "ContentTable" } });
    let app = json!({ "formatVersion": "0.64", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "boards", "format": "json", "file": "boards.json",
            "target": "/boards", "readOnly": read_only } ],
        "channels": [ { "id": "sel" } ],
        "presentations": { "items": [
            { "class": "Board", "form": { "elements": elements } },
            { "class": "Column", "table": { "filter": true } },
            { "class": "Panel", "form": { "elements": [
                field_json("title"),
                { "_type_": "Field", "path": "columns", "widget": table } ] } },
            { "class": "Note", "form": { "elements": [
                field_json("text"),
                { "_type_": "Field", "path": "about", "visible":
                    { "_type_": "Compare", "path": "about.name", "op": "EQ", "value": "b" } } ] } },
            { "class": "Node", "form": { "elements": [
                tabs_json(&[("nom", json!([field_json("name")])),
                    ("suite", json!([contained("next")]))]) ] } } ] },
        "window": { "content": { "_type_": "View", "id": VIEW,
            "widget": { "_type_": "Form", "receive": ["sel"] } } } });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("boards.json", BOARDS),
    ])
}

/// The application opened, its only board shown.
fn board(elements: &Json) -> (TempDir, AppState) {
    let dir = boards_app(elements, false);
    let mut state = open_dir(&dir);
    let board = object(&state, &["boards"]);
    receive(&mut state, board);
    (dir, state)
}

fn receive(state: &mut AppState, obj: ObjectId) {
    state.publish_on("sel", &Event::select(vec![obj]));
    state.prepare();
}

/// The last object of the document at the end of the references `path`, from the root.
fn object(state: &AppState, path: &[&str]) -> ObjectId {
    let store = store(state);
    let root = (state.app.as_ref().expect("app").context.document()).root();
    path.iter().fold(root, |obj, name| {
        let reference = store.model().class(store.class_of(obj)).reference(name);
        *(store.children(obj, reference.expect(name)).last()).expect(name)
    })
}

fn apply(state: &mut AppState) {
    run(state, Intent::form(VIEW, FormIntent::Apply));
}

/// The form of the object at the end of the contents `path`, each shown in the form of its object.
fn at<'a>(state: &'a AppState, path: &[&str]) -> FormRef<'a> {
    path.iter().fold(form(state, VIEW), |form, name| {
        let content = form.content_form(content(form, name));
        content.object.unwrap_or_else(|| panic!("no object {name}"))
    })
}

/// The content of the reference `name` of `form`.
fn content<'a>(form: FormRef<'a>, name: &str) -> &'a ContentCell {
    let model = form.store.model();
    (content::contents_of(form.form().expect("a form")))
        .find(|cell| model.reference(cell.reference()).name() == name)
        .unwrap_or_else(|| panic!("no content {name}"))
}

/// The field of the attribute `name` of `form`.
fn widget<'a>(form: FormRef<'a>, name: &str) -> &'a FieldCell {
    field(form.form().expect("a form"), form.store.model(), name).expect(name)
}

/// Clicks on the box of the content at the end of `path`.
fn toggle(state: &mut AppState, path: &[&str]) {
    let (last, holders) = path.split_last().expect("a content");
    let form = at(state, holders);
    let intent = form.content_form(content(form, last)).toggle;
    run(state, intent.expect("a box"));
}

fn type_in(state: &mut AppState, path: &[&str], name: &str, value: &str) {
    let form = at(state, path);
    let field = widget(form, name);
    let intents = [
        form.type_intent(field, value.to_owned()),
        form.commit_intent(field),
    ];
    for intent in intents {
        run(state, intent);
    }
}

/// The names of the columns that the table of the content at `path` shows.
fn columns(state: &AppState, path: &[&str]) -> Vec<String> {
    let form = at(state, path);
    let table = content(form, "columns");
    let name = &form.content_columns(table).expect("a table")[0];
    (form.table_rows(table).into_iter())
        .map(|row| {
            let cell = form.table_cell(table, row, name).expect("a cell");
            let FormCell::Widget(field) = cell.cell else {
                panic!("a field");
            };
            match cell.form.value(field) {
                FieldValue::Text(text) => text,
                other => panic!("{other:?}"),
            }
        })
        .collect()
}

/// Selects the row at `place` of the table of the content at `path`.
fn select_column(state: &mut AppState, path: &[&str], place: usize) {
    let form = at(state, path);
    let table = content(form, "columns");
    let intent = form.select_intent(table, form.table_rows(table)[place]);
    run(state, intent);
}

/// The texts of the rules in the form of the column selected in the content at `path`: the value of
/// the only field of each row; `None` for the text that asks to select a row.
fn detail(state: &AppState, path: &[&str]) -> Option<Vec<String>> {
    let form = at(state, path);
    let table = content(form, "columns");
    let TreeDetail::Object { form, .. } = form.row_detail(table).expect("a table with a form")
    else {
        return None;
    };
    let rules = content(*form, "rules");
    let lines = form.content_lines(rules);
    let rows = lines.iter().filter_map(ContentLine::row);
    Some(rows.map(|row| row_text(*form, rules, row)).collect())
}

fn row_text(form: FormRef<'_>, cell: &ContentCell, row: &RowLine) -> String {
    let fields = &form.row_form(row.class).expect("a row form").fields;
    let FormCell::Widget(field) = &fields[0].cell else {
        panic!("a field");
    };
    match form.row(cell, row).value(field) {
        FieldValue::Text(text) => text,
        other => panic!("{other:?}"),
    }
}

/// What the form shows, see [`shown_labels`]: the names of the model and the keys, for the
/// application has no text.
fn labels(state: &AppState) -> Vec<String> {
    let labels = shown_labels(&form(state, VIEW));
    labels.iter().map(|label| plain(label)).collect()
}

/// `text` whose missing texts are their name or their key: `name` for `#Board.name#`.
fn plain(text: &str) -> String {
    let parts = text
        .split('#')
        .enumerate()
        .map(|(index, part)| match index % 2 {
            1 => part.rsplit('.').next().unwrap_or(part),
            _ => part,
        });
    parts.collect()
}

/// Scenario "Formulaire déduit": the field of the attribute, then the rows of the reference.
#[test]
fn deduced_form_of_a_content() {
    let (_dir, state) = board(&json!([contained("options")]));
    assert_eq!(labels(&state), ["[x] options", "text", "rules"]);
    let options = at(&state, &["options"]);
    let rules = content(options, "rules");
    assert!(options.content_columns(rules).is_none());
    let lines = options.content_lines(rules);
    let texts: Vec<String> = (lines.iter().filter_map(ContentLine::row))
        .map(|row| row_text(options, rules, row))
        .collect();
    assert_eq!(texts, ["x", "y"]);
    // The label of the title is under the box: no attribute reads another object.
    assert_eq!(
        options.value(widget(options, "text")),
        FieldValue::Text("o".into())
    );
}

/// Scenario "Case cochée": the object is in the copy only, and Cancel takes it away.
#[test]
fn box_checked() {
    let (_dir, mut state) = board(&json!([field_json("name"), contained("other")]));
    let before = revision(&state);
    assert_eq!(labels(&state), ["name", "[ ] other"]);
    toggle(&mut state, &["other"]);
    assert_eq!(labels(&state), ["name", "[x] other", "title", "<columns>"]);
    assert_eq!(columns(&state, &["other"]), Vec::<String>::new());
    assert_eq!(revision(&state), before);
    assert!(form(&state, VIEW).modified());
    type_in(&mut state, &["other"], "title", "O");
    run(&mut state, Intent::form(VIEW, FormIntent::Cancel));
    assert_eq!(labels(&state), ["name", "[ ] other"]);

    toggle(&mut state, &["other"]);
    type_in(&mut state, &["other"], "title", "O");
    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    let other = object(&state, &["boards", "other"]);
    let title = store(&state).model().class(store(&state).class_of(other));
    let title = title.attribute("title").expect("title");
    assert_eq!(store(&state).get(other, title), Value::Str("O"));
}

/// A condition that goes through a reference still holds once the content is copied, where the
/// target is kept by its name: that of a field, and that of a constraint.
#[test]
fn condition_through_a_reference_in_a_copy() {
    let (_dir, mut state) = board(&json!([contained("note")]));
    assert_eq!(labels(&state), ["[x] note", "text", "about"]);
    type_in(&mut state, &["note"], "text", "u");
    assert!(form(&state, VIEW).modified());
    assert_eq!(form(&state, VIEW).problems().map(|found| found.lines), None);
    assert_eq!(labels(&state), ["[x] note", "text", "about"]);
}

/// The row selected in a table is still selected when the content is applied from another tab.
#[test]
fn row_kept_by_apply_from_another_tab() {
    let elements = tabs_json(&[
        ("table", json!([contained("panel")])),
        ("nom", json!([field_json("name")])),
    ]);
    let (_dir, mut state) = board(&json!([elements]));
    select_column(&mut state, &["panel"], 1);
    assert_eq!(detail(&state, &["panel"]), Some(vec!["r".to_owned()]));
    type_in(&mut state, &["panel"], "title", "Q");
    show_tab(&mut state, VIEW, "#nom#");
    apply(&mut state);
    show_tab(&mut state, VIEW, "#table#");
    assert_eq!(detail(&state, &["panel"]), Some(vec!["r".to_owned()]));
}

/// Scenario "Case décochée": the object goes with what it contains, in one transaction.
#[test]
fn box_unchecked() {
    let (_dir, mut state) = board(&json!([contained("panel")]));
    let panel = object(&state, &["boards", "panel"]);
    let column = object(&state, &["boards", "panel", "columns"]);
    let before = revision(&state);
    toggle(&mut state, &["panel"]);
    assert_eq!(labels(&state), ["[ ] panel"]);
    assert!(store(&state).is_alive(panel));
    apply(&mut state);
    assert!(!store(&state).is_alive(panel) && !store(&state).is_alive(column));
    assert_eq!(revision(&state), before + 1);
}

/// Scenario "Sans objet": the box has no object to create, and nothing can be edited; nor in a
/// source in read-only mode.
#[test]
fn box_without_object() {
    let elements = json!([contained("panel")]);
    let dir = boards_app(&elements, false);
    let app = dir.path().join("app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    let text = text.replace(r#""_type_":"Form","#, r#""_type_":"Form","class":"Board","#);
    std::fs::write(&app, text).expect("write");
    let state = open_dir(&dir);
    let empty = form(&state, VIEW);
    assert_eq!(empty.object(), None);
    assert_eq!(labels(&state), ["[ ] panel"]);
    assert!(!empty.content_editable());

    let dir = boards_app(&elements, true);
    let mut state = open_dir(&dir);
    let board = object(&state, &["boards"]);
    receive(&mut state, board);
    assert_eq!(labels(&state), ["[x] panel", "title", "<columns>"]);
    let shown = at(&state, &["panel"]);
    assert!(!shown.content_editable() && !shown.field_editable(widget(shown, "title")));
    toggle(&mut state, &["panel"]);
    assert_eq!(labels(&state), ["[x] panel", "title", "<columns>"]);
}

/// Scenario "Autre classe": the list of the classes takes the place of the box.
#[test]
fn other_class() {
    let (_dir, mut state) = board(&json!([contained("shape")]));
    assert_eq!(labels(&state), ["[x] shape", "name", "radius"]);
    let shown = form(&state, VIEW);
    let cell = content(shown, "shape");
    let shape = shown.content_form(cell);
    assert!(shape.toggle.is_none());
    let classes = shown.content_classes(cell.reference());
    let names: Vec<String> = classes.iter().map(|(_, name)| plain(name)).collect();
    assert_eq!(names, ["Circle", "Square"]);
    assert_eq!(shape.class, Some(classes[0].0));
    let intent = shown.class_intent(cell, shape.slot, Some(classes[1].0));
    run(&mut state, intent);
    assert_eq!(labels(&state), ["[x] shape", "name", "side"]);
    let square = at(&state, &["shape"]);
    assert_eq!(
        square.value(widget(square, "name")),
        FieldValue::Text("rond".into())
    );
    // The empty entry removes the object, then another class is created in its empty place.
    let shown = form(&state, VIEW);
    let slot = shown.content_form(cell_of(&state)).slot;
    let intent = shown.class_intent(cell_of(&state), slot, None);
    run(&mut state, intent);
    assert_eq!(labels(&state), ["[ ] shape"]);
    let shown = form(&state, VIEW);
    let circle = shown.content_classes(cell_of(&state).reference())[0].0;
    let slot = shown.content_form(cell_of(&state)).slot;
    let intent = shown.class_intent(cell_of(&state), slot, Some(circle));
    run(&mut state, intent);
    assert_eq!(labels(&state), ["[x] shape", "name", "radius"]);
}

fn cell_of(state: &AppState) -> &ContentCell {
    content(form(state, VIEW), "shape")
}

/// Scenario "Ligne sélectionnée gardée par Appliquer".
#[test]
fn selected_row_kept_by_apply() {
    let (_dir, mut state) = board(&json!([contained("panel")]));
    assert_eq!(columns(&state, &["panel"]), ["c1", "c2"]);
    assert_eq!(detail(&state, &["panel"]), None);
    select_column(&mut state, &["panel"], 1);
    assert_eq!(detail(&state, &["panel"]), Some(vec!["r".to_owned()]));
    // The width of the row selected.
    let shown = at(&state, &["panel"]);
    let table = content(shown, "columns");
    let width = &shown.content_columns(table).expect("a table")[1];
    let row = shown.table_rows(table)[1];
    let cell = shown.table_cell(table, row, width).expect("a cell");
    let FormCell::Widget(field) = cell.cell else {
        panic!("a field");
    };
    let intents = [
        cell.form.type_intent(field, "7".into()),
        cell.form.commit_intent(field),
    ];
    for intent in intents {
        run(&mut state, intent);
    }
    for _ in 0..2 {
        let shown = at(&state, &["panel"]);
        assert_eq!(shown.selected_row(content(shown, "columns")), Some(1));
        assert_eq!(detail(&state, &["panel"]), Some(vec!["r".to_owned()]));
        apply(&mut state);
    }
    let column = object(&state, &["boards", "panel", "columns"]);
    let class = store(&state).model().class(store(&state).class_of(column));
    let width = class.attribute("width").expect("width");
    assert_eq!(store(&state).get(column, width), Value::Int(7));
}

/// Scenario "Deux tables de même référence".
#[test]
fn two_tables_of_one_reference() {
    let (_dir, mut state) = board(&json!([contained("panel"), contained("main")]));
    let shown = at(&state, &["panel"]);
    let intent = shown.filter_intent(content(shown, "columns"), "c2".into());
    run(&mut state, intent);
    assert_eq!(columns(&state, &["panel"]), ["c2"]);
    assert_eq!(columns(&state, &["main"]), ["c1", "c4"]);
    select_column(&mut state, &["main"], 0);
    let shown = at(&state, &["panel"]);
    assert_eq!(shown.selected_row(content(shown, "columns")), None);
}

/// The buttons above a table act on the content that it shows, at its place.
#[test]
fn column_added_to_a_panel() {
    let (_dir, mut state) = board(&json!([contained("panel"), contained("main")]));
    let shown = at(&state, &["main"]);
    let buttons = shown
        .table_buttons(content(shown, "columns"))
        .expect("buttons");
    let add = buttons.add[0].intent.clone().expect("not full");
    run(&mut state, add);
    assert_eq!(columns(&state, &["main"]), ["c1", "c4", ""]);
    assert_eq!(columns(&state, &["panel"]), ["c1", "c2"]);
    let shown = at(&state, &["main"]);
    let table = content(shown, "columns");
    assert_eq!(shown.selected_row(table), Some(2));
    assert_eq!(shown.revealed_row(table).and_then(|row| row.row), Some(2));
    let Some(TreeDetail::Object { form, .. }) = shown.row_detail(table) else {
        panic!("a row is selected")
    };
    assert!(form.focus_request().is_some(), "the user types in it next");
    apply(&mut state);
    let main = object(&state, &["boards", "main"]);
    let columns = store(&state).model().class(store(&state).class_of(main));
    let columns = columns.reference("columns").expect("columns");
    assert_eq!(store(&state).children(main, columns).len(), 3);
}

/// Scenario "Objet montré en ligne": in a row, a content form is shown in rows.
#[test]
fn content_form_in_a_row() {
    let dir = boards_app(&json!([field_json("name"), contained("panel")]), false);
    let mut state = open_dir(&dir);
    let root = (state.app.as_ref().expect("app").context.document()).root();
    // The form deduced from `Root` has no content: declared.
    let app = dir.path().join("app.json");
    let mut json: Json =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    let presentations = json["presentations"]["items"].as_array_mut().expect("list");
    presentations.push(json!({ "class": "Root", "form": { "elements": [field_json("boards")] } }));
    std::fs::write(&app, json.to_string()).expect("write");
    state = {
        drop(state);
        open_dir(&dir)
    };
    receive(&mut state, root);
    let shown = form(&state, VIEW);
    let boards = content(shown, "boards");
    let lines = shown.content_lines(boards);
    let rows: Vec<(&str, usize)> = (lines.iter().filter_map(ContentLine::row))
        .map(|row| (shown.store.model().class(row.class).name(), row.depth))
        .collect();
    assert_eq!(
        rows,
        [
            ("Board", 0),
            ("Panel", 1),
            ("Column", 2),
            ("Column", 2),
            ("Rule", 3)
        ]
    );
}

/// Scenario "Champ obligatoire vide": the field of the object contained is framed, and the
/// banner counts its problem; a tab that is not current too.
#[test]
fn required_field_of_a_content() {
    let elements = json!([tabs_json(&[
        ("un", json!([contained("panel")])),
        ("deux", json!([contained("main"), field_json("name")])),
    ])]);
    let (_dir, mut state) = board(&elements);
    type_in(&mut state, &["panel"], "title", "");
    let shown = form(&state, VIEW);
    let problems = shown.problem_set();
    let cell = content(shown, "panel");
    let panel = shown.content_form(cell);
    let of_panel = problems.content_object(cell, panel.slot);
    let title = widget(panel.object.expect("a panel"), "title");
    assert_eq!(
        of_panel.field(title).map(|p| p.severity),
        Some(Severity::Error)
    );
    assert_eq!(problems.content(cell, &shown.content_form(cell)), None);
    assert_eq!(problems.banner().map(|p| p.count), Some(1));
    // The title of the tab, current or not.
    for tab in [0, 1] {
        let intent = form(&state, VIEW).tab_intent(tabs_of(&state), tab);
        run(&mut state, intent);
        let shown = form(&state, VIEW);
        let layouts = shown.layout().expect("layout").tabs(0).expect("tabs");
        let marked = |rank| {
            let problems = shown.problem_set();
            (shown.tab_problems(&problems, tabs_of(&state), layouts, rank)).map(|p| p.lines.len())
        };
        assert_eq!([marked(0), marked(1)], [Some(1), None], "tab {tab}");
        assert_eq!(shown.problems().map(|p| p.count), Some(1));
    }
}

fn tabs_of(state: &AppState) -> &TabsCell {
    match &form(state, VIEW).form().expect("a form").cells[0] {
        FormCell::Tabs(tabs) => tabs,
        other => panic!("{other:?}"),
    }
}

/// A cell in error of a table in a tab that is not current marks its title too, and is counted.
#[test]
fn problem_of_a_hidden_table() {
    let (dir, _) = board(&json!([]));
    let app = dir.path().join("app.json");
    let mut json: Json =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    json["presentations"]["items"][0]["form"]["elements"] = json!([tabs_json(&[
        ("un", json!([field_json("name")])),
        ("deux", json!([contained("panel")])),
    ])]);
    std::fs::write(&app, json.to_string()).expect("write");
    let model = MODEL.replace(
        r#"{ "name": "width", "type": "Int" }"#,
        r#"{ "name": "width", "type": "Int", "lowerBound": 1 }"#,
    );
    std::fs::write(dir.path().join("t.model.json"), model).expect("write");
    let boards = BOARDS.replace(r#""name": "c1", "width": 1"#, r#""name": "c1""#);
    std::fs::write(dir.path().join("boards.json"), boards).expect("write");
    let mut state = open_dir(&dir);
    let board = object(&state, &["boards"]);
    receive(&mut state, board);
    let shown = form(&state, VIEW);
    assert_eq!(labels(&state), ["|un*|deux|", "name"]);
    let layouts = shown.layout().expect("layout").tabs(0).expect("tabs");
    let problems = shown.problem_set();
    let tabs = tabs_of(&state);
    assert_eq!(shown.tab_problems(&problems, tabs, layouts, 0), None);
    let marked = shown
        .tab_problems(&problems, tabs, layouts, 1)
        .expect("marked");
    assert_eq!((marked.severity, marked.lines.len()), (Severity::Error, 1));
    assert_eq!(shown.problems().map(|p| p.count), Some(1));
}

/// Scenario "Référence obligatoire vide": the box is framed.
#[test]
fn required_content_removed() {
    let (_dir, mut state) = board(&json!([contained("main"), contained("panel")]));
    toggle(&mut state, &["main"]);
    let shown = form(&state, VIEW);
    let problems = shown.problem_set();
    let framed = |name: &str| {
        let cell = content(shown, name);
        problems.content(cell, &shown.content_form(cell))
    };
    let main = framed("main").expect("framed");
    assert_eq!((main.severity, main.lines.len()), (Severity::Error, 1));
    assert_eq!(framed("panel"), None);
    assert_eq!(problems.banner().map(|p| p.count), Some(1));
}

/// A class that contains itself: its form is built once, shown as deep as its objects go, and
/// each level has its own current tab.
#[test]
fn class_that_contains_itself() {
    let (_dir, mut state) = board(&json!([contained("node")]));
    let nom = "|nom*|suite|";
    let suite = "|nom|suite*|";
    assert_eq!(labels(&state), ["[x] node", nom, "name"]);
    let choose = |state: &mut AppState, path: &[&str], tab: usize| {
        let form = at(state, path);
        let FormCell::Tabs(tabs) = &form.form().expect("a form").cells[0] else {
            panic!("tabs");
        };
        let intent = form.tab_intent(tabs, tab);
        run(state, intent);
    };
    choose(&mut state, &["node"], 1);
    assert_eq!(labels(&state), ["[x] node", suite, "[x] next", nom, "name"]);
    choose(&mut state, &["node", "next"], 1);
    let expected = ["[x] node", suite, "[x] next", suite, "[ ] next"];
    assert_eq!(labels(&state), expected);
    // One level more, in the copy: with its first tab.
    toggle(&mut state, &["node", "next", "next"]);
    assert_eq!(labels(&state)[4..], ["[x] next", nom, "name"]);
    type_in(&mut state, &["node", "next", "next"], "name", "n3");
    apply(&mut state);
    let deepest = object(&state, &["boards", "node", "next", "next"]);
    let class = store(&state).model().class(store(&state).class_of(deepest));
    let name = class.attribute("name").expect("name");
    assert_eq!(store(&state).get(deepest, name), Value::Str("n3"));
    assert_eq!(labels(&state)[4..], ["[x] next", nom, "name"]);
}

/// Requirement "Onglet d'un objet reçu": the tabs that lead to the object become current, at each
/// level, and its row is shown; an object shown in its form shows its tab too.
#[test]
fn tab_of_an_object_received() {
    let elements = json!([tabs_json(&[
        ("un", json!([field_json("name")])),
        (
            "deux",
            json!([tabs_json(&[
                ("a", json!([contained("node")])),
                ("b", json!([contained("panel")])),
            ])])
        ),
    ])]);
    let (_dir, mut state) = board(&elements);
    assert_eq!(labels(&state), ["|un*|deux|", "name"]);
    let column = object(&state, &["boards", "panel", "columns"]);
    let shown_board = form(&state, VIEW).object();
    receive(&mut state, column);
    assert_eq!(form(&state, VIEW).object(), shown_board);
    let deux = "|un|deux*|";
    let in_b = [
        deux,
        "|a|b*|",
        "[x] panel",
        "title",
        "<columns>",
        "name",
        "width",
        "rules",
    ];
    assert_eq!(labels(&state), in_b);
    let panel = at(&state, &["panel"]);
    let table = content(panel, "columns");
    assert_eq!(panel.selected_row(table), Some(1));
    assert!(panel.revealed_row(table).is_some());

    // The board itself does not change the tab, nor does its panel, already shown.
    for path in [&["boards"][..], &["boards", "panel"]] {
        let obj = object(&state, path);
        receive(&mut state, obj);
        assert_eq!(labels(&state), in_b);
    }
    // An object under the second tab of a node: both levels, then that of the node.
    let next = object(&state, &["boards", "node", "next"]);
    receive(&mut state, next);
    let (nom, suite) = ("|nom*|suite|", "|nom|suite*|");
    assert_eq!(
        labels(&state),
        [deux, "|a*|b|", "[x] node", suite, "[x] next", nom, "name"]
    );
}
