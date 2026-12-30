//! A content in a table (widget `ContentTable`).

use super::*;
use crate::test_support::presentation_of;

/// The application, whose group shows its members in a table, with a value `name` required, a
/// value `level`, and a `note` shown for the members of level 1 only; the group `name`
/// selected.
fn members_in_a_table(name: &str) -> (TempDir, AppState) {
    let dir = groups_app("members");
    let write = |file: &str, text: String| {
        std::fs::write(dir.path().join(file), text).expect("write");
    };
    write(
        "t.model.json",
        MODEL
            .replace("\"upperBound\": 2", "\"upperBound\": -1")
            .replace(
                r#"{ "name": "Member", "attributes": [ { "name": "name", "type": "String" } ] }"#,
                r#"{ "name": "Member", "attributes": [
                { "name": "name", "type": "String", "lowerBound": 1 },
                { "name": "level", "type": "Int" }, { "name": "note", "type": "String" } ] }"#,
            ),
    );
    let members = r#"[ { "name": "g", "members": [ { "name": "m1", "level": 2, "note": "n1" },
        { "name": "m2", "level": 1, "note": "n2" }, { "name": "m3", "level": 1 } ] },
        { "name": "vide" } ]"#;
    write("groups.json", members.to_owned());
    let app = dir.path().join("app.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    json["presentations"]["items"][0]["form"]["elements"][1]["widget"] =
        json!({ "_type_": "ContentTable" });
    json["presentations"]["items"][0]["tree"] = json!({ "children": [ { "path": "members" } ] });
    let member = json!({ "class": "Member", "label": { "path": "name" }, "form": { "elements": [
        { "_type_": "Field", "path": "name" }, { "_type_": "Field", "path": "level" },
        { "_type_": "Field", "path": "note", "visible":
            { "_type_": "Compare", "path": "level", "op": "EQ", "value": "1" } } ] } });
    json["presentations"]["items"]
        .as_array_mut()
        .expect("list")
        .push(member);
    write("app.json", json.to_string());
    let mut state = open_dir(&dir);
    let row = tree_row(&state, name);
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    (dir, state)
}

/// Gives a filter to the tables of members of the application `app`.
fn filter_members(app: &mut serde_json::Value) {
    presentation_of(app, "Member")["table"] = json!({ "filter": true });
}

/// The headers of the table of the view `groupe`.
fn headers(state: &AppState) -> Vec<String> {
    form(state, GROUP)
        .content_columns(&content_cell_of(state, GROUP))
        .expect("a table")
        .iter()
        .map(|column| column.label.clone())
        .collect()
}

/// The names of the members of the table, from top to bottom.
fn member_names(state: &AppState) -> Vec<String> {
    rows_of(state, GROUP)
        .iter()
        .map(|row| row_values_of(state, GROUP, row)[0].1.clone())
        .collect()
}

/// Scenarios "Colonnes d'une table" and "Liste vide".
#[test]
fn columns_of_a_table() {
    let (_dir, state) = members_in_a_table("g");
    assert_eq!(headers(&state).len(), 3);
    assert_eq!(member_names(&state), ["m1", "m2", "m3"]);
    let (_dir, empty) = members_in_a_table("vide");
    assert_eq!(headers(&empty), headers(&state));
    assert_eq!(rows_of(&empty, GROUP), []);
    assert_eq!(add_line(&empty).map(|add| add.full), Some(false));
    // A content without the widget has no columns.
    let (_dir, rows) = group_selected("members", "g");
    let cell = content_cell_of(&rows, GROUP);
    assert!(form(&rows, GROUP).content_columns(&cell).is_none());
}

/// Scenario "Ligne descendue".
#[test]
fn row_of_a_table_moved_down() {
    let (_dir, mut state) = members_in_a_table("g");
    let before = revision(&state);
    let first = rows_of(&state, GROUP)[0].clone();
    let intent = form(&state, GROUP).move_intent(&content_cell_of(&state, GROUP), &first, false);
    run(&mut state, intent);
    assert_eq!(member_names(&state), ["m2", "m1", "m3"]);
    assert_eq!(revision(&state), before);
    let apply = form(&state, GROUP).intent(FormIntent::Apply);
    run(&mut state, apply);
    assert!(revision(&state) > before);
    assert!(!form(&state, GROUP).modified());
    assert_eq!(member_names(&state), ["m2", "m1", "m3"]);
}

/// Scenario "Cellule masquée": the fields of a row are indices of the columns.
#[test]
fn hidden_cell_of_a_table() {
    let (_dir, state) = members_in_a_table("g");
    let rows = rows_of(&state, GROUP);
    assert_eq!(rows[0].fields, [0, 1]);
    assert_eq!(rows[1].fields, [0, 1, 2]);
    assert_eq!(row_values_of(&state, GROUP, &rows[1])[2].1, "n2");
}

/// Scenario "Cellule en erreur".
#[test]
fn cell_of_a_table_in_error() {
    let (_dir, mut state) = members_in_a_table("g");
    let cell = content_cell_of(&state, GROUP);
    let add = add_line(&state).expect("button that adds");
    let class = form(&state, GROUP).content_classes(add.reference)[0].0;
    let intent = form(&state, GROUP).add_intent(&cell, &add, class);
    run(&mut state, intent);
    let added = rows_of(&state, GROUP).pop().expect("a row");
    let shown = form(&state, GROUP);
    let columns = shown.content_columns(&cell).expect("a table");
    let shown_cell = (shown.table_cell(&cell, &added, &columns[0])).expect("a cell");
    let FormCell::Widget(name) = shown_cell.cell else {
        panic!("a field");
    };
    let set = shown.problem_set();
    assert!(set.table_cell(&cell, &shown_cell).field(name).is_some());
    assert_eq!(set.banner().map(|p| p.count), Some(1));
}

/// A table hidden by its condition, then shown again after Apply: its filter still shows the rows
/// that match, and not an empty table.
#[test]
fn filtered_table_hidden_then_shown() {
    let (dir, _) = members_in_a_table("g");
    let app = dir.path().join("app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    let mut json: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    filter_members(&mut json);
    let field = &mut json["presentations"]["items"][0]["form"]["elements"][1];
    field["visible"] = json!({ "_type_": "Compare", "path": "name", "op": "NE", "value": "h" });
    std::fs::write(&app, json.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let row = tree_row(&state, "g");
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    let intent = form(&state, GROUP).filter_intent(&content_cell_of(&state, GROUP), "m2".into());
    run(&mut state, intent);
    assert_eq!(member_names(&state), ["m2"]);
    let rename = |state: &mut AppState, name: &str| {
        let intents = {
            let shown = form(state, GROUP);
            let cells = &shown.form().expect("a form").cells;
            let field = cells.iter().find_map(|cell| match cell {
                FormCell::Widget(field) => Some(field),
                _ => None,
            });
            let typed = shown.type_intent(field.expect("the field of the name"), name.to_owned());
            [typed, shown.intent(FormIntent::Apply)]
        };
        for intent in intents {
            run(state, intent);
        }
    };
    rename(&mut state, "h");
    rename(&mut state, "k");
    assert_eq!(member_names(&state), ["m2"]);
}

/// A list without order, whose table is sorted by a number: by its value, not by its text, the
/// members without one last; and the buttons above it, disabled when the list is full.
#[test]
fn table_sorted_by_a_number() {
    let (dir, _) = members_in_a_table("g");
    let change = |file: &str, edit: &dyn Fn(&mut serde_json::Value)| {
        let path = dir.path().join(file);
        let text = std::fs::read_to_string(&path).expect("read");
        let mut json = serde_json::from_str(&text).expect("JSON");
        edit(&mut json);
        std::fs::write(&path, json.to_string()).expect("write");
    };
    change("t.model.json", &|json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let references = (classes.expect("classes").iter_mut())
            .filter_map(|class| class.get_mut("references")?.as_array_mut())
            .flatten();
        for reference in references.filter(|r| r["name"] == "members") {
            reference["ordered"] = json!(false);
            reference["upperBound"] = json!(5);
        }
    });
    change("groups.json", &|json| {
        json[0]["members"] = json!([ { "name": "a", "level": 10 }, { "name": "b" },
            { "name": "c", "level": 9 }, { "name": "d", "level": 10 } ]);
    });
    let mut state = open_dir(&dir);
    let row = tree_row(&state, "g");
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    // The columns: name, level, note.
    let level = 1;
    let sort = |state: &mut AppState| {
        let cell = content_cell_of(state, GROUP);
        let intent = form(state, GROUP).sort_intent(&cell, level);
        run(state, intent.expect("a list without order"));
        member_names(state)
    };
    assert_eq!(sort(&mut state), ["c", "a", "d", "b"]);
    assert_eq!(sort(&mut state), ["a", "d", "c", "b"]);
    assert_eq!(sort(&mut state), ["a", "b", "c", "d"]);

    // A click on the header while a number is typed: sorted by this number.
    let intent = {
        let shown = form(&state, GROUP);
        let row = rows_of(&state, GROUP).remove(0);
        let cell = content_cell_of(&state, GROUP);
        let widgets = shown.row_form(row.class).expect("a row form");
        let FormCell::Widget(field) = &widgets.fields[level].cell else {
            panic!("the field of the level");
        };
        shown.row(&cell, &row).type_intent(field, "5".into())
    };
    run(&mut state, intent);
    assert_eq!(sort(&mut state), ["a", "c", "d", "b"]);
    assert_eq!(sort(&mut state), ["d", "c", "a", "b"]);
    assert_eq!(sort(&mut state), ["a", "b", "c", "d"]);

    let add = |state: &AppState| {
        let cell = content_cell_of(state, GROUP);
        let buttons = form(state, GROUP).table_buttons(&cell).expect("buttons");
        // One class, without name; and no order.
        assert!(buttons.moves.is_none() && buttons.add[0].class.is_none());
        buttons.add.into_iter().next().and_then(|add| add.intent)
    };
    let intent = add(&state).expect("room for one more");
    run(&mut state, intent);
    assert!(add(&state).is_none());
}

/// The rows of a table with a filter do not move while a text is typed in it, and move again once
/// it is blank (scenario "Filtre d'un contenu en table").
#[test]
fn rows_not_moved_under_a_filter() {
    let (dir, _) = members_in_a_table("g");
    let app = dir.path().join("app.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    filter_members(&mut json);
    std::fs::write(&app, json.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let row = tree_row(&state, "g");
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    // The buttons that move the row `row`, once it is selected: enabled or not.
    let moves = |state: &mut AppState, row: usize| {
        let cell = content_cell_of(state, GROUP);
        let intent = form(state, GROUP).select_intent(&cell, &rows_of(state, GROUP)[row]);
        run(state, intent);
        let buttons = form(state, GROUP).table_buttons(&cell).expect("buttons");
        buttons
            .moves
            .map(|moves| moves.map(|intent| intent.is_some()))
    };
    let filter = |state: &mut AppState, text: &str| {
        let intent = form(state, GROUP).filter_intent(&content_cell_of(state, GROUP), text.into());
        run(state, intent);
    };
    assert_eq!(moves(&mut state, 0), Some([false, true]));
    assert_eq!(moves(&mut state, 1), Some([true, true]));
    assert_eq!(moves(&mut state, 2), Some([true, false]));
    // The words may be in two cells, never across two: the name `m2`, the note `n2`.
    filter(&mut state, "M2 n2");
    assert_eq!(member_names(&state), ["m2"]);
    assert_eq!(moves(&mut state, 0), Some([false, false]));
    filter(&mut state, "m2n2");
    assert_eq!(member_names(&state), [""; 0]);
    // The button that adds stays.
    assert_eq!(add_line(&state).map(|add| add.full), Some(false));
    filter(&mut state, " ");
    assert_eq!(moves(&mut state, 1), Some([true, true]));
}

/// Scenarios "Colonne partagée" and "Champ d'une seule classe": two classes in a list, whose
/// fields `code` and `title` have the same label key.
#[test]
fn columns_of_two_classes() {
    let app = json!({ "formatVersion": "0.58", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "nom",
              "texts": [ { "lang": "fr", "text": "Nom" } ] } ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "tree": { "children": [] }, "form": { "elements": [
                { "_type_": "Field", "path": "items", "widget": { "_type_": "ContentTable" } } ] } },
            { "class": "Coded", "form": { "elements": [
                { "_type_": "Field", "path": "code", "label": "nom" },
                { "_type_": "Field", "path": "note" },
                { "_type_": "Field", "path": "level" } ] } },
            { "class": "Titled", "form": { "elements": [
                { "_type_": "Field", "path": "note" },
                { "_type_": "Field", "path": "title", "label": "nom" } ] } } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": "groupe",
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } },
        "channels": [ { "id": "sel" } ] });
    let model = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] },
        { "name": "Item", "abstract": true, "attributes": [ { "name": "note", "type": "String" } ] },
        { "name": "Coded", "superClass": "Item", "attributes": [
            { "name": "code", "type": "String" }, { "name": "level", "type": "Int" } ] },
        { "name": "Titled", "superClass": "Item", "attributes": [
            { "name": "title", "type": "String" } ] } ] } ] }"#;
    let data = r#"{ "items": [ { "_type_": "Titled", "title": "t1", "note": "n1" },
        { "_type_": "Coded", "code": "c2", "level": 3 } ] }"#;
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", model),
        ("s.json", data),
    ]);
    let mut state = open_dir(&dir);
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    // The order of the model, then of the fields of the first class that has them.
    assert_eq!(headers(&state).len(), 3);
    assert_eq!(headers(&state)[0], "Nom");
    let shown = form(&state, GROUP);
    let cell = content_cell_of(&state, GROUP);
    let columns = shown.content_columns(&cell).expect("a table");
    let texts: Vec<Vec<Option<String>>> = (rows_of(&state, GROUP).iter())
        .map(|row| {
            (columns.iter())
                .map(|column| {
                    let shown = shown.table_cell(&cell, row, column)?;
                    let FormCell::Widget(field) = shown.cell else {
                        panic!("a field")
                    };
                    match shown.form.value(field) {
                        FieldValue::Text(text) => Some(text),
                        other => panic!("{other:?}"),
                    }
                })
                .collect()
        })
        .collect();
    let text = |text: &str| Some(text.to_owned());
    assert_eq!(
        texts,
        [
            [text("t1"), text("n1"), None],
            [text("c2"), text(""), text("3")]
        ]
    );
}

/// Scenario "Objet montré en ligne": the table of a class shown in a row of another content is
/// shown in rows, under the row of its object.
#[test]
fn table_in_a_row() {
    let (dir, _) = members_in_a_table("g");
    let app = dir.path().join("app.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&app).expect("read")).expect("JSON");
    json["presentations"]["items"]
        .as_array_mut()
        .expect("list")
        .push(json!({ "class": "Root", "form": { "elements": [
            { "_type_": "Field", "path": "groups" } ] } }));
    let form_view = &mut json["window"]["content"]["children"][1]["widget"];
    form_view.as_object_mut().expect("widget").remove("class");
    std::fs::write(&app, json.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    tree_intent(&mut state, click);
    let cell = content_cell_of(&state, GROUP);
    assert!(form(&state, GROUP).content_columns(&cell).is_none());
    let depths: Vec<usize> = rows_of(&state, GROUP).iter().map(|row| row.depth).collect();
    assert_eq!(depths, [0, 1, 1, 1, 0]);
}
