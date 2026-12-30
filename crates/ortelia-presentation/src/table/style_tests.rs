//! Tests of the styles of the cells (specification `styles`), on the sensor of `class_tests`, whose
//! list has two classes, and on a directory of 50 000 persons.

use serde_json::{Value as Json, json};

use super::class_tests::{open_with_styles, position, texts};
use super::tests::table;
use crate::test_support::{
    directory_edited_with, equal, numbered_persons, presentation_of, send_to_table, set_person,
    table_view,
};
use crate::{AppState, CellStyle, Color, TableIntent};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;

const LIST: &str = "mesures";
const RED: Color = Color([0xff, 0, 0]);
const GREY: Color = Color([0x80, 0x80, 0x80]);

fn styles() -> Json {
    json!([
        { "name": "rouge", "color": "#ff0000" },
        { "name": "gris", "color": "#808080", "strikethrough": true },
        { "name": "gras", "bold": true },
        { "name": "normal" }
    ])
}

/// A rule that gives `style` to the objects whose attribute `path` is `value`.
fn rule(path: &str, value: &str, style: &str) -> Json {
    json!({ "when": equal(path, value), "style": style })
}

/// The styles of the rows of the measures, without those of their columns.
fn rows(state: &AppState) -> Vec<CellStyle> {
    let table = table_view(state, LIST);
    (0..table.row_count())
        .map(|row| table.row_style(row).style())
        .collect()
}

/// The styles of the cells of the measures in the column `name`.
fn cells(state: &AppState, name: &str) -> Vec<CellStyle> {
    let table = table_view(state, LIST);
    let column = position(state, LIST, name);
    (0..table.row_count())
        .map(|row| table.cell_style(row, column, table.row_style(row)))
        .collect()
}

fn colors(styles: &[CellStyle]) -> Vec<Option<Color>> {
    styles.iter().map(|style| style.color).collect()
}

/// Scenarios "Première règle vraie", "Style par défaut" and "Aucun style": each row has the section
/// of its class, and keeps its style when it moves.
#[test]
fn style_of_a_row() {
    let presentations = json!([
        { "class": "Releve", "style": { "default": "gris",
            "rules": [ rule("etat", "BON", "rouge"), rule("note", "5", "gras") ] } }
    ]);
    let (_dir, mut state) = open_with_styles(styles(), presentations);
    assert_eq!(
        colors(&rows(&state)),
        [None, Some(GREY), Some(RED), None, Some(GREY)]
    );
    // The first rule alone: neither bold as the second one, nor struck through as the default.
    let first = CellStyle {
        color: Some(RED),
        ..CellStyle::default()
    };
    assert_eq!(rows(&state)[2], first);
    assert_eq!(cells(&state, "instant"), rows(&state));
    assert_eq!(rows(&state)[0], CellStyle::default());

    let column = position(&state, LIST, "instant");
    for _ in 0..2 {
        send_to_table(&mut state, LIST, TableIntent::SortBy { column, add: false });
    }
    assert_eq!(texts(&state, "instant"), ["5", "4", "3", "2", "1"]);
    assert_eq!(
        colors(&rows(&state)),
        [Some(GREY), None, Some(RED), Some(GREY), None]
    );
}

/// Scenarios "Style hérité" and "Colonne partagée".
#[test]
fn style_of_a_class_and_of_a_column() {
    let presentations = json!([
        { "class": "Mesure", "style": { "rules": [ rule("instant", "2", "gris") ] } },
        { "class": "Releve", "table": { "columns": [
            { "path": "instant", "style": { "default": "rouge" } }, { "path": "etat" } ] } },
        { "class": "Lacune", "table": { "columns": [ { "path": "instant" }, { "path": "etat" } ] } }
    ]);
    let (_dir, state) = open_with_styles(styles(), presentations);
    assert_eq!(
        colors(&cells(&state, "instant")),
        [None, Some(RED), Some(RED), None, Some(RED)]
    );
    let struck: Vec<bool> = (cells(&state, "instant").iter())
        .map(|style| style.strikethrough)
        .collect();
    assert_eq!(struck, [false, true, false, false, false]);
    assert_eq!(cells(&state, "etat"), rows(&state));
}

/// Scenario "Alerte sélectionnée".
#[test]
fn selected_row() {
    let presentations = json!([ { "class": "Mesure", "style": { "default": "gris" } } ]);
    let (_dir, mut state) = open_with_styles(styles(), presentations);
    let click = TableIntent::ClickRow {
        row: 1,
        toggle: false,
        range: false,
    };
    send_to_table(&mut state, LIST, click);
    let selected = CellStyle {
        strikethrough: true,
        ..CellStyle::default()
    };
    assert_eq!(rows(&state)[1], selected);
    assert_eq!(cells(&state, "etat")[1], selected);
    assert_eq!(rows(&state)[0].color, Some(GREY));
}

/// The directory of `persons`, the section `style` given to the persons.
fn numbered(style: &Json, persons: &str) -> (tempfile::TempDir, AppContext) {
    let edit = |app: &mut Json| {
        app["styles"]["items"] = styles();
        presentation_of(app, "Personne")["style"] = style.clone();
    };
    let dir = directory_edited_with(edit, persons);
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    (dir, context)
}

/// Scenario "Défilement d'une grande table": the preparation of the table evaluates nothing.
#[test]
fn conditions_of_the_visible_rows_only() {
    let style = json!({ "rules": [
        rule("nombre_enfants", "0", "gris"), rule("nombre_enfants", "1", "rouge") ] });
    let (_dir, context) = numbered(&style, &numbered_persons(50_000));
    let table = table(&context);
    let read = table.read(context.document());
    let styled = |row: &usize| read.row_style(*row).style() != CellStyle::default();
    assert!((15..=25).contains(&(120..=160).filter(styled).count()));
    assert_eq!(table.list_evaluations, 0);
}

/// Scenarios "Nom en double" and "Valeur modifiée": the neighbours are counted once per revision.
#[test]
fn duplicates_counted_once() {
    let twice = json!({ "_type_": "Not", "condition": { "_type_": "Unique", "path": "nom" } });
    let style = json!({ "rules": [ { "when": twice, "style": "rouge" } ] });
    let persons = numbered_persons(50_000).replace("\"Nom 7\"", "\"Nom 42\"");
    let (_dir, mut context) = numbered(&style, &persons);
    let mut table = table(&context);
    let red = |table: &super::TableView, context: &AppContext| {
        let read = table.read(context.document());
        let is_red = |&row: &usize| read.row_style(row).style().color == Some(RED);
        (0..read.row_count()).filter(is_red).count()
    };
    assert_eq!(red(&table, &context), 2);
    assert_eq!(red(&table, &context), 2);
    assert_eq!(table.list_evaluations, 1);

    let obj = table.base[7];
    set_person(&mut context, obj, "nom", Value::Str("Nom 7"));
    table.prepare(context.document());
    assert_eq!(red(&table, &context), 0);
    assert_eq!(table.list_evaluations, 2);
}
