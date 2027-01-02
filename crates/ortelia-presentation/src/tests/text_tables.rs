//! Tests of a table of texts: a content in a table with the form of its row, where the values are
//! edited (specification `form-contents`), on a small application that shows the same list in a
//! table of the window.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{ContentCell, FieldValue, FormCell, FormRef, Slot};
use crate::format::Cell;
use crate::test_support::{
    add_label, cell_labelled, content_table, equal, folder, form, icon_name, open_dir,
    presentation_of, shown_labels, table_view,
};
use crate::tests::content::{revision, run};
use crate::tree::tests::select_row;
use crate::{Align, AppState, CellView, TreeDetail};

const FORM: &str = "fiche";
const TABLE: &str = "table";

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p",
  "enums": [ { "name": "State", "literals": [ { "name": "NEW" }, { "name": "OLD" } ] } ],
  "classes": [
    { "name": "Root", "references": [
        { "name": "items", "type": "Item", "upperBound": -1, "ordered": false },
        { "name": "people", "type": "Person", "upperBound": -1 } ] },
    { "name": "Item", "attributes": [
        { "name": "name", "type": "String", "lowerBound": 1 },
        { "name": "rank", "type": "Int" },
        { "name": "day", "type": "Date" },
        { "name": "state", "type": "State" },
        { "name": "urgent", "type": "Boolean" } ], "references": [
        { "name": "owner", "type": "Person", "containment": false } ] },
    { "name": "Person", "attributes": [
        { "name": "name", "type": "String", "identifier": true } ] } ] } ] }"#;

const LABELS: [(&str, &str); 9] = [
    ("Item.name", "Nom"),
    ("Item.rank", "Rang"),
    ("Item.day", "Jour"),
    ("Item.state", "État"),
    ("Item.urgent", "Urgent"),
    ("Item.owner", "Qui"),
    ("State.NEW", "Neuf"),
    ("State.OLD", "Vieux"),
    ("Root.items", "Lignes"),
];

/// The application changed by `edit`, the root shown in the form; the table section of the items
/// has the columns `columns`.
fn application(columns: Json, edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let data = json!({ "people": [ { "name": "Zoé" } ], "items": [
        { "name": "un", "rank": 12, "day": "2026-03-05", "state": "OLD", "urgent": true,
          "owner": "Zoé" },
        { "name": "deux", "urgent": false },
        { "name": "trois\nlignes", "rank": 3, "state": "NEW" } ] });
    opened(MODEL, &data, |app| {
        presentation_of(app, "Item")["table"]["columns"] = columns;
        edit(app);
    })
}

/// The same application, on another model and other data.
fn opened(model: &str, data: &Json, edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let view = |id: &str, widget: Json| json!({ "_type_": "View", "id": id, "widget": widget });
    let mut app = json!({ "formatVersion": "0.73", "id": "t", "name": "T", "styles": {},
        "icons": { "items": [ { "id": "alerte", "file": "alerte.svg" } ] }, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "form": { "elements": [ { "_type_": "Field", "path": "items",
                "widget": { "_type_": "ContentWithForm",
                    "viewer": { "_type_": "ContentTable" } } } ] } },
            { "class": "Item", "label": { "path": "name" },
              "table": { "filter": true } },
            { "class": "Person", "label": { "path": "name" } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                view("arbre", json!({ "_type_": "Tree", "data": "/", "send": "sel" })),
                view(TABLE, json!({ "_type_": "Table", "data": "/items" })),
                view(FORM, json!({ "_type_": "Form", "receive": ["sel"] })) ] } } });
    for (element, text) in LABELS {
        add_label(&mut app, "fr", element, text);
    }
    edit(&mut app);
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", model),
        ("s.json", &data.to_string()),
        (
            "alerte.svg",
            "<svg xmlns='http://www.w3.org/2000/svg' width='16' height='16'/>",
        ),
    ]);
    let mut state = open_dir(&dir);
    select_row(&mut state, 0);
    (dir, state)
}

fn columns(names: &[&str]) -> Json {
    names.iter().map(|name| json!({ "path": name })).collect()
}

/// Every kind of value, the date in a pattern that cannot be read back.
fn every_kind() -> Json {
    let mut columns = columns(&["name", "rank", "day", "state", "urgent", "owner"]);
    columns[2]["format"] = json!("EEEE dd MMMM");
    columns
}

fn table(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    content_table(state, FORM)
}

/// The cells shown, row by row.
fn cells(state: &AppState) -> Vec<Vec<CellView>> {
    let (form, cell) = table(state);
    let columns = form.content_columns(cell).expect("columns");
    let mut texts = form.row_texts(cell).expect("a table of texts");
    (form.table_rows(cell).into_iter())
        .map(|row| {
            (columns.iter())
                .map(|column| {
                    let cell = form.table_cell(cell, row, column).expect("a cell");
                    texts.view(row, column, &cell)
                })
                .collect()
        })
        .collect()
}

fn text(text: &str) -> Cell {
    Cell::Text(text.to_owned())
}

fn select(state: &mut AppState, index: usize) {
    let (form, cell) = table(state);
    let intent = form.select_intent(cell, form.table_rows(cell)[index]);
    run(state, intent);
}

/// Types `text` in the field `label` of the form of the row, without leaving it.
fn type_in(state: &mut AppState, label: &str, text: &str) {
    let (form, cell) = cell_labelled(state, FORM, label);
    let FormCell::Widget(field) = cell else {
        panic!("{cell:?}")
    };
    let intent = form.type_intent(field, text.to_owned());
    run(state, intent);
}

/// Clicks on the box `label` of the form of the row.
fn toggle(state: &mut AppState, label: &str) {
    let (form, cell) = cell_labelled(state, FORM, label);
    let FormCell::Widget(field) = cell else {
        panic!("{cell:?}")
    };
    let intent = form.toggle_intent(field);
    run(state, intent);
}

/// Scenario "Textes d'une vue table".
#[test]
fn texts_of_a_view() {
    let (_dir, state) = application(every_kind(), |_| {});
    let shown = cells(&state);
    let view = table_view(&state, TABLE);
    for (row, cells) in shown.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            assert_eq!(*cell, view.cell(row, column), "{row} {column}");
        }
    }
    let values: Vec<Cell> = shown[0].iter().map(|cell| cell.value.clone()).collect();
    let expected = [
        text("un"),
        text("12"),
        text("jeudi 05 mars"),
        text("Vieux"),
        Cell::Check(true),
        text("Zoé"),
    ];
    assert_eq!(values, expected);
    assert_eq!(shown[2][0].value, text("trois lignes"));
    let (form, cell) = table(&state);
    let layouts: Vec<_> = (form.content_columns(cell).expect("columns").iter())
        .map(|column| column.texts.expect("texts"))
        .collect();
    let of_view: Vec<_> = view.columns().iter().map(|c| c.cell_layout()).collect();
    assert_eq!(layouts, of_view);
    assert_eq!(layouts[1].align, Align::Right);
}

/// The options of a column of the section count as in a view: its alignment, its icon, and the
/// value it hides. Scenario "Icône à la place d'une valeur".
#[test]
fn icon_in_place_of_a_value() {
    let mut columns = columns(&["name", "urgent"]);
    columns[0]["align"] = json!("right");
    columns[1]["icon"] = json!({ "_type_": "ConditionalIcon", "rules": [
        { "when": equal("urgent", "true"), "icon": "alerte" } ] });
    columns[1]["hideValue"] = json!(true);
    let (_dir, mut state) = application(columns, |_| {});
    let view = table_view(&state, TABLE);
    let (form, cell) = table(&state);
    for (column, of_view) in
        (form.content_columns(cell).expect("columns").iter()).zip(view.columns())
    {
        assert_eq!(column.texts, Some(of_view.cell_layout()));
    }
    let urgent = |state: &AppState| {
        let cell = cells(state).remove(1).remove(1);
        let icon = (cell.icon.and_then(|icon| icon.icon)).map(|image| icon_name(state, image));
        (cell.value, icon, cell.hidden)
    };
    assert_eq!(urgent(&state), (Cell::Empty, None, Some("faux".into())));
    select(&mut state, 1);
    toggle(&mut state, "Urgent");
    let shown = (Cell::Empty, Some("alerte".into()), Some("vrai".into()));
    assert_eq!(urgent(&state), shown);
    assert_eq!(
        table_view(&state, TABLE).cell(1, 1).icon,
        None,
        "not applied"
    );
}

/// Scenario "Valeur modifiée dans la fiche"; a number is shown as it is typed, before it is read.
#[test]
fn value_changed_in_the_form() {
    let (_dir, mut state) = application(every_kind(), |_| {});
    let before = revision(&state);
    select(&mut state, 1);
    type_in(&mut state, "Nom", "neuf");
    assert_eq!(cells(&state)[1][0].value, text("neuf"));
    type_in(&mut state, "Rang", "4x");
    assert_eq!(cells(&state)[1][1].value, text("4x"));
    assert_eq!(revision(&state), before);
    assert_eq!(table_view(&state, TABLE).cell(1, 0).value, text("deux"));
}

/// Scenario "Format de la fiche": a date typed in the form is read in the format of the form,
/// whatever that of the column.
#[test]
fn date_in_the_format_of_the_form() {
    let mut columns = columns(&["name", "day"]);
    columns[1]["format"] = json!("MM/dd/yyyy");
    let (_dir, mut state) = application(columns, |app| {
        presentation_of(app, "Item")["form"] = json!({ "elements": [
            { "_type_": "Field", "path": "day",
              "widget": { "_type_": "DateField", "format": "dd/MM/yyyy" } } ] });
    });
    select(&mut state, 1);
    type_in(&mut state, "Jour", "03/05/2026");
    let (detail, FormCell::Widget(day)) = cell_labelled(&state, FORM, "Jour") else {
        panic!("a field")
    };
    let leave = detail.commit_intent(day);
    run(&mut state, leave);
    let (detail, FormCell::Widget(day)) = cell_labelled(&state, FORM, "Jour") else {
        panic!("a field")
    };
    assert_eq!(detail.value(day), FieldValue::Text("03/05/2026".into()));
    assert_eq!(
        cells(&state)[1][1].value,
        text("05/03/2026"),
        "the 3rd of May"
    );
}

/// Two classes share a column: the value that only one of them hides is still shown for the other,
/// as in a view. A content in columns has the alignment of its values.
#[test]
fn columns_of_several_classes() {
    let model = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 },
            { "name": "people", "type": "Person", "upperBound": -1 } ] },
        { "name": "Item", "abstract": true, "attributes": [
            { "name": "name", "type": "String" }, { "name": "urgent", "type": "Boolean" } ] },
        { "name": "Task", "superClass": "Item" },
        { "name": "Note", "superClass": "Item", "references": [
            { "name": "scores", "type": "Score", "upperBound": -1, "ordered": false } ] },
        { "name": "Score", "attributes": [ { "name": "points", "type": "Int" } ], "references": [
            { "name": "who", "type": "Person", "lowerBound": 1, "containment": false } ] },
        { "name": "Person", "attributes": [
            { "name": "name", "type": "String", "identifier": true } ] } ] } ] }"#;
    let data = json!({ "people": [ { "name": "Zoé" } ], "items": [
        { "_type_": "Task", "name": "t", "urgent": true },
        { "_type_": "Note", "name": "n", "urgent": true,
          "scores": [ { "points": 7, "who": "Zoé" } ] } ] });
    let (_dir, state) = opened(model, &data, |app| {
        let presentations = app["presentations"]["items"]
            .as_array_mut()
            .expect("a list");
        presentations.retain(|one| one["class"] != "Item");
        presentations.push(
            json!({ "class": "Task", "table": { "columns": [ { "path": "name" },
            { "path": "urgent", "hideValue": true,
              "icon": { "_type_": "ConditionalIcon", "default": "alerte" } } ] } }),
        );
        presentations.push(json!({ "class": "Note", "form": { "elements": [
            { "_type_": "Field", "path": "urgent" },
            { "_type_": "Field", "path": "scores", "widget": {
                "_type_": "ContentColumns", "by": "who", "value": "points" } } ] } }));
        let labels = app["labels"]["items"].as_array_mut().expect("labels");
        labels.retain(|one| one["element"] == "Root.items");
    });
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    let layouts: Vec<_> = (columns.iter())
        .map(|column| column.texts.expect("texts"))
        .collect();
    let shown: Vec<_> = (layouts.iter())
        .map(|layout| (layout.hides_value, layout.align))
        .collect();
    let expected = [
        (false, Align::Left),
        (false, Align::Center),
        (false, Align::Right),
    ];
    assert_eq!(shown, expected, "{layouts:?}");
}

/// Scenarios "Fiche d'une table en textes" and "Propriété sans champ": the form of the row is that
/// of its class, neither less nor more.
#[test]
fn whole_form_of_the_row() {
    let labels = |state: &AppState| shown_labels(&form(state, FORM))[1..].to_vec();
    let (_dir, mut state) = application(columns(&["name", "rank"]), |_| {});
    select(&mut state, 1);
    let every = ["Nom", "Rang", "Jour", "État", "Urgent", "Qui"];
    assert_eq!(labels(&state), every);
    let (_dir, mut state) = application(columns(&["name", "rank"]), |app| {
        presentation_of(app, "Item")["form"] =
            json!({ "elements": [ { "_type_": "Field", "path": "name" } ] });
    });
    select(&mut state, 0);
    assert_eq!(labels(&state), ["Nom"]);
    assert_eq!(cells(&state)[0][1].value, text("12"));
}

/// Scenario "Valeur obligatoire absente": the cell and the field have the same problem, counted
/// once.
#[test]
fn required_value_missing() {
    let (_dir, mut state) = application(columns(&["rank", "name"]), |_| {});
    select(&mut state, 1);
    type_in(&mut state, "Nom", "");
    let (detail, FormCell::Widget(name)) = cell_labelled(&state, FORM, "Nom") else {
        panic!("a field")
    };
    let leave = detail.commit_intent(name);
    run(&mut state, leave);
    let problems = form(&state, FORM).problem_set();
    assert_eq!(problems.banner().expect("a problem").count, 1);
    let (outer, content) = table(&state);
    let columns = outer.content_columns(content).expect("columns");
    let framed: Vec<bool> = (outer.table_rows(content).into_iter())
        .flat_map(|row| {
            (columns.iter())
                .map(|column| outer.table_cell(content, row, column).expect("a cell"))
                .map(|shown| {
                    let FormCell::Widget(field) = shown.cell else {
                        panic!("a field")
                    };
                    problems.table_cell(content, &shown).field(field).is_some()
                })
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(framed, [false, false, false, true, false, false]);
    let TreeDetail::Object { object, .. } = outer.row_detail(content).expect("a form") else {
        panic!("a row is selected")
    };
    let of_detail = problems.content_object(content, Slot::Object(object));
    let (_, FormCell::Widget(name)) = cell_labelled(&state, FORM, "Nom") else {
        panic!("a field")
    };
    assert!(of_detail.field(name).is_some());
}

/// Requirement "Clavier d'une table en textes": an arrow selects the row beside, in the order
/// shown, and shows it.
#[test]
fn arrows() {
    let (_dir, mut state) = application(columns(&["name"]), |_| {});
    let arrow = |state: &mut AppState, forward: bool| {
        let (form, cell) = table(state);
        let intent = form.arrow_intent(cell, forward);
        let moved = intent.is_some();
        if let Some(intent) = intent {
            run(state, intent);
        }
        moved
    };
    let selected = |state: &AppState| table(state).0.selected_row(table(state).1);
    let revealed = |state: &AppState| {
        let (form, cell) = table(state);
        form.revealed_row(cell)
            .map(|row| (row.count, row.row, row.added))
    };
    let mut last = 0;
    for expected in [0, 1, 2] {
        assert!(arrow(&mut state, true));
        assert_eq!(selected(&state), Some(expected));
        let (count, row, added) = revealed(&state).expect("a row to show");
        assert!(count > last && row == Some(expected) && !added);
        last = count;
    }
    assert!(!arrow(&mut state, true), "the last row");
    assert!(arrow(&mut state, false));
    assert_eq!(selected(&state), Some(1));
    let (form, cell) = table(&state);
    let filter = form.filter_intent(cell, "un".into());
    run(&mut state, filter);
    assert!(arrow(&mut state, true), "the row selected is hidden");
    assert_eq!(selected(&state), Some(0));
    let (form, cell) = table(&state);
    assert_eq!(form.content_filter(cell), Some("un"));
    assert!(!form.modified());
}

/// Requirement "Ligne ajoutée à une table en textes": the form of the row added asks for the focus,
/// not the one of a row reached by an arrow.
#[test]
fn focus_of_a_row_added() {
    let (_dir, mut state) = application(columns(&["name"]), |_| {});
    let request = |state: &AppState| {
        let (form, cell) = table(state);
        match form.row_detail(cell) {
            Some(TreeDetail::Object { form, .. }) => form.focus_request(),
            _ => None,
        }
    };
    let (form, cell) = table(&state);
    let down = form.arrow_intent(cell, true).expect("a row");
    run(&mut state, down);
    assert_eq!(request(&state), None);
    let (form, cell) = table(&state);
    let add = form.table_buttons(cell).expect("buttons").add[0]
        .intent
        .clone();
    run(&mut state, add.expect("not full"));
    let (form, cell) = table(&state);
    assert_eq!(form.selected_row(cell), Some(3));
    assert!(form.revealed_row(cell).is_some_and(|row| !row.added));
    assert!(request(&state).is_some());
    select(&mut state, 0);
    assert_eq!(request(&state), None);
}

/// The filter finds the texts that the cells show, and the icons that hide a value are found by it.
#[test]
fn filter_on_the_texts_shown() {
    let (_dir, mut state) = application(every_kind(), |_| {});
    let count = |state: &mut AppState, text: &str| {
        let (form, cell) = table(state);
        let intent = form.filter_intent(cell, text.into());
        run(state, intent);
        let (form, cell) = table(state);
        form.table_rows(cell).len()
    };
    assert_eq!(count(&mut state, "jeudi"), 1);
    assert_eq!(count(&mut state, "2026"), 0);
    assert_eq!(count(&mut state, ""), 3);
}

/// Scenario "Source en lecture seule".
#[test]
fn read_only_source() {
    let (_dir, mut state) = application(every_kind(), |app| {
        app["sources"][0]["readOnly"] = json!(true);
    });
    select(&mut state, 0);
    let (outer, cell) = table(&state);
    assert_eq!(outer.selected_row(cell), Some(0));
    let (detail, FormCell::Widget(name)) = cell_labelled(&state, FORM, "Nom") else {
        panic!("a field")
    };
    assert!(!detail.field_editable(name));
    assert_eq!(cells(&state)[0][0].value, text("un"));
}

/// A table with a row per object is one of texts too; the reference that names its rows stays out
/// of the form.
#[test]
fn row_per_object() {
    let (_dir, mut state) = application(columns(&["name"]), |app| {
        let form = &mut presentation_of(app, "Root")["form"];
        form["elements"][0]["widget"]["viewer"]["rowPer"] = json!("owner");
    });
    let shown = cells(&state);
    assert!(shown[0].iter().any(|cell| cell.value == text("Zoé")));
    select(&mut state, 0);
    let labels = shown_labels(&form(&state, FORM));
    assert!(labels.contains(&"Nom".into()) && !labels.contains(&"Qui".into()));
}
