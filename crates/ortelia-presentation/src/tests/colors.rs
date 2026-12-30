//! Tests of the colour fields and of the colours in the cells of the tables (specification
//! `color-field`), on a small application: a list of layers, in a table of the window and in a form.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{FieldCell, FieldKind, FieldValue, FormCell, FormRef};
use crate::format::Cell;
use crate::test_support::{cell_labelled, content_table, folder, open_dir, table_view};
use crate::tests::content::run;
use crate::tree::tests::select_row;
use crate::{AppState, Color, Intent, TableIntent};

const FORM: &str = "fiche";
const TABLE: &str = "table";
const TINT: &str = "Teinte";
const GREEN: Color = Color([0x2f, 0x9a, 0x57]);

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [ { "name": "layers", "type": "Layer", "upperBound": -1 } ] },
    { "name": "Layer", "attributes": [
        { "name": "name", "type": "String" }, { "name": "tint", "type": "String" } ] } ] } ] }"#;

/// The layers, of the tints `#2f9a57`, `vert`, `#B3261E` and none. `form`: the elements of the form
/// of a layer; without them, its class has no form.
fn layers(form: Option<Json>) -> (TempDir, AppState) {
    let view = |id: &str, widget: Json| json!({ "_type_": "View", "id": id, "widget": widget });
    let label = |element: &str, text: &str| {
        json!({ "_type_": "ElementLabel", "element": element,
            "texts": [ { "lang": "fr", "text": text } ] })
    };
    let columns = json!([ { "path": "name" }, { "path": "tint" } ]);
    let mut layer = json!({ "class": "Layer", "label": { "path": "name" },
        "table": { "columns": columns, "filter": true } });
    if let Some(elements) = form {
        layer["form"] = json!({ "elements": elements });
    }
    let app = json!({ "formatVersion": "0.63", "id": "t", "name": "T", "styles": {}, "icons": {},
        "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            label("Layer.name", "Nom"), label("Layer.tint", TINT), label("Root.layers", "Couches") ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "form": { "elements": [ { "_type_": "Field", "path": "layers",
                "widget": { "_type_": "ContentWithForm",
                    "viewer": { "_type_": "ContentTable" } } } ] } }, layer ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                view("arbre", json!({ "_type_": "Tree", "data": "/", "send": "sel" })),
                view(TABLE, json!({ "_type_": "Table", "data": "/layers" })),
                view(FORM, json!({ "_type_": "Form", "receive": ["sel"] })) ] } } });
    let data = json!({ "layers": [ { "name": "a", "tint": "#2f9a57" },
        { "name": "b", "tint": "vert" }, { "name": "c", "tint": "#B3261E" }, { "name": "d" } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    select_row(&mut state, 0);
    (dir, state)
}

fn field_of(widget: &str) -> Json {
    json!({ "_type_": "Field", "path": "tint", "widget": { "_type_": widget } })
}

/// The layers whose tint is a colour field.
fn colored() -> (TempDir, AppState) {
    layers(Some(
        json!([ { "_type_": "Field", "path": "name" }, field_of("ColorField") ]),
    ))
}

/// The layer `index` selected in the form.
fn select(state: &mut AppState, index: usize) {
    let (form, cell) = content_table(state, FORM);
    let intent = form.select_intent(cell, form.table_rows(cell)[index]);
    run(state, intent);
}

/// The field of the tint, with the form of its layer.
fn tint(state: &AppState) -> (FormRef<'_>, &FieldCell) {
    match cell_labelled(state, FORM, TINT) {
        (form, FormCell::Widget(field)) => (form, field),
        (_, cell) => panic!("{cell:?}"),
    }
}

/// The text and the colour of the field of the tint.
fn shown(state: &AppState) -> (String, Option<Color>) {
    let (form, field) = tint(state);
    assert_eq!(field.kind(), FieldKind::ColorField);
    match form.value(field) {
        FieldValue::Text(text) => (text, form.color(field)),
        value => panic!("{value:?}"),
    }
}

fn send(state: &mut AppState, of: impl Fn(FormRef<'_>, &FieldCell) -> Intent) {
    let (form, field) = tint(state);
    let intent = of(form, field);
    run(state, intent);
}

/// The cells of the tints of the table of the window.
fn cells(state: &AppState) -> Vec<Cell> {
    let table = table_view(state, TABLE);
    (0..table.row_count())
        .map(|row| table.cell(row, 1).value)
        .collect()
}

/// The tint `text` of the colour `color`.
fn swatch(color: Color, text: &str) -> Cell {
    Cell::Color {
        color,
        text: text.to_owned(),
    }
}

/// Scenarios "Couleur montrée", "Code incomplet" and "Champ sans valeur".
#[test]
fn color_of_a_field() {
    let (_dir, mut state) = colored();
    select(&mut state, 2);
    let red = Color([0xb3, 0x26, 0x1e]);
    assert_eq!(shown(&state), ("#B3261E".into(), Some(red)));
    send(&mut state, |form, field| {
        form.type_intent(field, "#b32".into())
    });
    assert_eq!(shown(&state), ("#b32".into(), None));
    select(&mut state, 3);
    assert_eq!(shown(&state), (String::new(), None));
}

/// Scenarios "Couleur de la palette" and "Couleur retirée", for what the copy becomes.
#[test]
fn color_chosen_then_removed() {
    let (_dir, mut state) = colored();
    select(&mut state, 3);
    let blue = state.texts().palette.plain()[0].color;
    send(&mut state, |form, field| {
        form.color_intent(field, Some(blue))
    });
    assert_eq!(shown(&state), ("#2f7fd6".into(), Some(blue)));
    send(&mut state, |form, field| form.color_intent(field, None));
    assert_eq!(shown(&state), (String::new(), None));
}

/// Scenarios "Vue table" and "Valeur qui n'est pas une couleur".
#[test]
fn color_in_a_table() {
    let group = json!([ { "_type_": "Group", "label": "Aspect",
        "elements": [ field_of("ColorField") ] } ]);
    let (_dir, mut state) = layers(Some(group));
    let expected = [
        swatch(GREEN, "#2f9a57"),
        Cell::Text("vert".into()),
        swatch(Color([0xb3, 0x26, 0x1e]), "#B3261E"),
        Cell::Empty,
    ];
    assert_eq!(cells(&state), expected);
    state.dispatch(Intent::table(TABLE, TableIntent::SetFilter("9a57".into())));
    state.prepare();
    assert_eq!(cells(&state), expected[..1]);
}

/// Scenario "Champ de texte".
#[test]
fn text_without_color_field() {
    for form in [Some(json!([field_of("TextField")])), None] {
        let (_dir, state) = layers(form);
        assert_eq!(cells(&state)[0], Cell::Text("#2f9a57".into()));
    }
}

/// Scenario "Table en textes d'un formulaire".
#[test]
fn color_followed_in_the_table_of_a_form() {
    let (_dir, mut state) = colored();
    let first = |state: &AppState| {
        let (form, table) = content_table(state, FORM);
        let columns = form.content_columns(table).expect("columns");
        let row = form.table_rows(table)[0];
        let cell = form.table_cell(table, row, &columns[1]).expect("a cell");
        let mut texts = form.row_texts(table).expect("a table of texts");
        texts.view(row, &columns[1], &cell).value
    };
    assert_eq!(first(&state), swatch(GREEN, "#2f9a57"));
    select(&mut state, 0);
    send(&mut state, |form, field| {
        form.color_intent(field, Some(Color::BLACK))
    });
    assert_eq!(first(&state), swatch(Color::BLACK, "#000000"));
    assert_eq!(cells(&state)[0], swatch(GREEN, "#2f9a57"), "not applied");
}
