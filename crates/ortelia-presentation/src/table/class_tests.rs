//! Tests of the columns of a list of several classes (specification `table-view`), on a sensor that
//! holds readings, gaps and notes.

use ortelia_service::test_apps::svg;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::format::Cell;
use crate::test_support::{folder, open_dir, open_with_session, send_to_table, table_view};
use crate::tests::label_editor::edit_json;
use crate::{AppState, TableIntent};

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "r", "enums": [
    { "name": "Qualite", "literals": [ { "name": "BON" }, { "name": "DOUTEUX" } ] },
    { "name": "Cause", "literals": [ { "name": "PANNE" }, { "name": "GEL" } ] } ], "classes": [
    { "name": "Capteur", "references": [
        { "name": "mesures", "type": "Mesure", "upperBound": -1 },
        { "name": "pluies", "type": "Pluie", "upperBound": -1 },
        { "name": "vides", "type": "Vide", "upperBound": -1 } ] },
    { "name": "Mesure", "abstract": true, "attributes": [ { "name": "instant", "type": "Int" } ] },
    { "name": "Releve", "superClass": "Mesure", "attributes": [
        { "name": "valeur", "type": "Int", "unit": "mm" }, { "name": "note", "type": "Int" },
        { "name": "etat", "type": "Qualite" } ] },
    { "name": "Lacune", "superClass": "Mesure", "attributes": [
        { "name": "cause", "type": "String" }, { "name": "note", "type": "Date" },
        { "name": "etat", "type": "Cause" } ] },
    { "name": "Pluie", "abstract": true },
    { "name": "Averse", "superClass": "Pluie", "attributes": [
        { "name": "valeur", "type": "Int", "unit": "mm" }, { "name": "force", "type": "Int", "unit": "mm" } ] },
    { "name": "Grele", "superClass": "Pluie", "attributes": [
        { "name": "valeur", "type": "Int", "unit": "degC" }, { "name": "force", "type": "Int", "unit": "mm" } ] },
    { "name": "Vide", "abstract": true, "attributes": [ { "name": "nom", "type": "String" } ] }
    ] } ] }"#;

/// The sensor, opened, with a table per list, of identifier the name of the list, and the
/// presentations `presentations`.
pub(super) fn open(presentations: Json) -> (TempDir, AppState) {
    open_with_styles(json!([]), presentations)
}

/// [`open`], with the styles `styles`.
pub(super) fn open_with_styles(styles: Json, presentations: Json) -> (TempDir, AppState) {
    let table = |list: &str| {
        json!({ "_type_": "View", "id": list,
            "widget": { "_type_": "Table", "data": format!("/{list}") } })
    };
    let icon = |id: &str| json!({ "id": id, "file": "i.svg" });
    let app = json!({ "formatVersion": "0.64", "id": "r", "name": "R",
        "styles": { "items": styles }, "icons": { "items": [ icon("a"), icon("b") ] },
        "channels": [], "actions": { "items": [] },
        "labels": { "languages": [ { "code": "fr" } ], "items": [] },
        "model": { "file": "m.model.json", "root": "Capteur" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json", "target": "/" } ],
        "presentations": { "items": presentations },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [ table("mesures"), table("pluies"), table("vides") ] } } });
    let data = json!({
        "mesures": [
            { "_type_": "Lacune", "instant": 1, "cause": "Foudre", "note": "2026-02-01",
              "etat": "GEL" },
            { "_type_": "Releve", "instant": 2, "valeur": 30, "note": 7, "etat": "DOUTEUX" },
            { "_type_": "Releve", "instant": 3, "valeur": 10, "note": 5, "etat": "BON" },
            { "_type_": "Lacune", "instant": 4, "note": "2026-01-01", "etat": "PANNE" },
            { "_type_": "Releve", "instant": 5, "valeur": 20 } ],
        "pluies": [ { "_type_": "Averse", "valeur": 4 }, { "_type_": "Grele", "valeur": 5 } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &data.to_string()),
        ("i.svg", &svg("red")),
    ]);
    let mut state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.dialog());
    state.prepare();
    (dir, state)
}

/// The headers of the table `id`, without the marks of the labels missing, all of them here:
/// `Releve.valeur (mm)`.
fn headers(state: &AppState, id: &str) -> Vec<String> {
    (table_view(state, id).columns().iter())
        .map(|column| column.header().replace('#', ""))
        .collect()
}

pub(super) fn position(state: &AppState, id: &str, name: &str) -> usize {
    let is_named = |header: &String| header.split([' ', '.']).any(|part| part == name);
    (headers(state, id).iter().position(is_named)).unwrap_or_else(|| panic!("no column {name}"))
}

/// The texts of the column `name` of the measures, in the order shown; empty without value.
pub(super) fn texts(state: &AppState, name: &str) -> Vec<String> {
    let table = table_view(state, "mesures");
    let column = position(state, "mesures", name);
    (0..table.row_count())
        .map(|row| match table.cell(row, column).value {
            Cell::Empty => String::new(),
            // Without the marks of a label missing, as the headers.
            Cell::Text(text) | Cell::Color { text, .. } => text.replace('#', ""),
            Cell::Check(_) => panic!("a box"),
        })
        .collect()
}

fn sort(state: &mut AppState, name: &str) {
    let column = position(state, "mesures", name);
    send_to_table(state, "mesures", TableIntent::SortBy { column, add: false });
}

/// A presentation of `class` with a table of the columns `columns`.
fn section(class: &str, columns: Json) -> Json {
    json!({ "class": class, "table": { "columns": columns } })
}

/// Scenarios "Attributs des sous-classes", "Même nom dans deux classes" and "Cellule vide".
#[test]
fn attributes_of_the_sub_classes() {
    let (_dir, state) = open(json!([]));
    assert_eq!(
        headers(&state, "mesures"),
        [
            "Mesure.instant",
            "Releve.valeur (mm)",
            "Releve.note",
            "Releve.etat",
            "Lacune.cause"
        ]
    );
    assert_eq!(texts(&state, "instant"), ["1", "2", "3", "4", "5"]);
    assert_eq!(texts(&state, "valeur"), ["", "30", "10", "", "20"]);
    assert_eq!(texts(&state, "cause"), ["Foudre", "", "", "", ""]);
    assert_eq!(
        texts(&state, "note"),
        ["01/02/2026", "7", "5", "01/01/2026", ""]
    );
}

/// An abstract class without sub class: its headers, for a list always empty.
#[test]
fn class_without_object() {
    let (_dir, state) = open(json!([]));
    assert_eq!(headers(&state, "vides"), ["Vide.nom"]);
}

/// Scenarios "Colonnes de deux sous-classes" and "Table de la classe mère seule".
#[test]
fn sections_of_the_sub_classes() {
    let path = |path: &str| json!({ "path": path });
    let (_dir, state) = open(json!([
        section("Releve", json!([path("instant"), path("valeur")])),
        section("Lacune", json!([path("instant"), path("cause")])),
    ]));
    assert_eq!(
        headers(&state, "mesures"),
        ["Mesure.instant", "Releve.valeur (mm)", "Lacune.cause"]
    );
    let (_dir, state) = open(json!([section("Mesure", json!([path("instant")]))]));
    assert_eq!(headers(&state, "mesures"), ["Mesure.instant"]);
}

/// The widths and the alignments of a column shared: those of the first class that declares them.
#[test]
fn width_of_the_first_class_that_declares_it() {
    let (_dir, state) = open(json!([
        section("Releve", json!([{ "path": "instant", "align": "left" }])),
        section(
            "Lacune",
            json!([{ "path": "instant", "align": "center", "width": 77 }])
        ),
    ]));
    let column = &table_view(&state, "mesures").columns()[0];
    assert_eq!(column.width(), 77.0);
    assert_eq!(column.align(), ortelia_config::Align::Left);
}

/// Scenario "Unités différentes".
#[test]
fn units_of_a_shared_column() {
    let (_dir, state) = open(json!([]));
    assert_eq!(
        headers(&state, "pluies"),
        ["Averse.valeur", "Averse.force (mm)"]
    );
}

/// Scenario "Icône d'une seule classe", with a condition that compares a gap to its neighbours: it
/// is not evaluated for the readings.
#[test]
fn icon_of_one_class() {
    let unique = json!({ "_type_": "Unique", "path": "cause" });
    let (_dir, state) = open(json!([
        section("Releve", json!([{ "path": "instant" }])),
        section(
            "Lacune",
            json!([{ "path": "instant", "icon": { "_type_": "ConditionalIcon", "default": "a",
                "rules": [ { "icon": "b", "when": unique } ] } }])
        ),
    ]));
    let table = table_view(&state, "mesures");
    assert!(table.columns()[0].has_icon_room());
    let icons: Vec<bool> = (0..5)
        .map(|row| table.cell(row, 0).icon.is_some())
        .collect();
    assert_eq!(icons, [true, false, false, true, false]);
    assert_eq!(texts(&state, "instant"), ["1", "2", "3", "4", "5"]);
}

/// The value hidden by one class only.
#[test]
fn value_hidden_by_one_class() {
    let icon = json!({ "_type_": "ConditionalIcon", "default": "a" });
    let (_dir, state) = open(json!([
        section("Releve", json!([{ "path": "instant" }])),
        section(
            "Lacune",
            json!([{ "path": "instant", "icon": icon, "hideValue": true }])
        ),
    ]));
    let table = table_view(&state, "mesures");
    assert!(!table.columns()[0].hides_value());
    assert_eq!(texts(&state, "instant"), ["", "2", "3", "", "5"]);
    assert_eq!(table.cell(0, 0).hidden.as_deref(), Some("1"));
    assert_eq!(table.cell(1, 0).hidden, None);
}

/// Scenario "Tri sur l'attribut d'une sous-classe": the rows without value last, both ways.
#[test]
fn sort_by_the_attribute_of_a_sub_class() {
    let (_dir, mut state) = open(json!([]));
    sort(&mut state, "valeur");
    assert_eq!(texts(&state, "valeur"), ["10", "20", "30", "", ""]);
    sort(&mut state, "valeur");
    assert_eq!(texts(&state, "valeur"), ["30", "20", "10", "", ""]);
    // A text.
    sort(&mut state, "cause");
    assert_eq!(texts(&state, "cause"), ["Foudre", "", "", "", ""]);
    sort(&mut state, "cause");
    assert_eq!(texts(&state, "cause"), ["Foudre", "", "", "", ""]);
}

/// Scenario "Types différents".
#[test]
fn sort_of_two_types() {
    let (_dir, mut state) = open(json!([]));
    sort(&mut state, "note");
    assert_eq!(
        texts(&state, "note"),
        ["5", "7", "01/01/2026", "01/02/2026", ""]
    );
    sort(&mut state, "note");
    assert_eq!(
        texts(&state, "note"),
        ["01/02/2026", "01/01/2026", "7", "5", ""]
    );
}

/// Scenario "Énumérés différents": the literals of each enum together, in their order.
#[test]
fn sort_of_two_enums() {
    let (_dir, mut state) = open(json!([]));
    sort(&mut state, "etat");
    let expected = [
        "Qualite.BON",
        "Qualite.DOUTEUX",
        "Cause.PANNE",
        "Cause.GEL",
        "",
    ];
    assert_eq!(texts(&state, "etat"), expected);
    sort(&mut state, "etat");
    let expected = [
        "Cause.GEL",
        "Cause.PANNE",
        "Qualite.DOUTEUX",
        "Qualite.BON",
        "",
    ];
    assert_eq!(texts(&state, "etat"), expected);
}

/// The filter reads the cells of each class.
#[test]
fn filter_on_the_attribute_of_a_sub_class() {
    let (_dir, mut state) = open(json!([]));
    let filter = TableIntent::SetFilter("foudre".into());
    send_to_table(&mut state, "mesures", filter);
    assert_eq!(texts(&state, "instant"), ["1"]);
}

/// Scenario "Tri d'une sous-classe"; the sort of the class shown comes first, and a criterion
/// without column is ignored.
#[test]
fn first_sort() {
    let sorted = |class: &str, columns: &[&str], sort: &str, order: &str| {
        let columns: Vec<Json> = columns.iter().map(|path| json!({ "path": path })).collect();
        json!({ "class": class, "table": { "columns": columns,
            "sort": [ { "path": sort, "order": order } ] } })
    };
    let (_dir, state) = open(json!([sorted("Releve", &["instant"], "instant", "desc")]));
    assert_eq!(texts(&state, "instant"), ["5", "4", "3", "2", "1"]);

    let of_the_class = || sorted("Mesure", &["instant"], "instant", "desc");
    let (_dir, state) = open(json!([
        of_the_class(),
        sorted("Releve", &["instant", "valeur"], "valeur", "asc"),
        section("Lacune", json!([{ "path": "instant" }])),
    ]));
    assert_eq!(texts(&state, "instant"), ["5", "4", "3", "2", "1"]);

    // The class shown sorts by a property that no class of the list shows.
    let (_dir, state) = open(json!([
        of_the_class(),
        sorted("Releve", &["valeur"], "valeur", "asc"),
        section("Lacune", json!([{ "path": "cause" }])),
    ]));
    assert_eq!(texts(&state, "valeur"), ["10", "20", "30", "", ""]);
}

/// The columns of the sub classes are kept in the session by their name.
#[test]
fn columns_in_the_session() {
    let (dir, _) = open(json!([]));
    let reopen = || open_with_session(&dir.path().join("app.json"));
    let mut state = reopen();
    let last = position(&state, "mesures", "cause");
    let moved = TableIntent::MoveColumn { from: last, to: 0 };
    send_to_table(&mut state, "mesures", moved);
    sort(&mut state, "valeur");
    state.save_session();
    let state = reopen();
    assert_eq!(headers(&state, "mesures")[0], "Lacune.cause");
    assert_eq!(texts(&state, "valeur"), ["10", "20", "30", "", ""]);
}

/// A presentation of `class` whose table has the section `table`.
fn table_section(class: &str, table: Json) -> Json {
    json!({ "class": class, "table": table })
}

/// Scenarios "Options de la classe affichée", "Options d'une sous-classe", "Aucune section",
/// "Compteur sans filtre" and "Table sans filtre".
#[test]
fn options_of_one_section() {
    // The filter, the counter and the headers.
    let options = |presentations: Json| {
        let (_dir, state) = open(presentations);
        let table = table_view(&state, "mesures");
        (
            table.filter().is_some(),
            table.counter(),
            table.has_header(),
        )
    };
    let sub_classes = [
        table_section(
            "Releve",
            json!({ "columns": [ { "path": "valeur" } ], "counter": true }),
        ),
        table_section(
            "Lacune",
            json!({ "columns": [ { "path": "cause" } ], "header": false }),
        ),
    ];
    assert_eq!(options(json!(sub_classes)), (false, Some("5".into()), true));

    let mut all = sub_classes.to_vec();
    all.push(table_section("Mesure", json!({ "filter": true })));
    assert_eq!(options(json!(all)), (true, None, true));
    let (_dir, state) = open(json!(all));
    assert_eq!(
        headers(&state, "mesures"),
        ["Releve.valeur (mm)", "Lacune.cause"]
    );

    assert_eq!(options(json!([])), (false, None, true));
}

/// Scenario "Table sans colonne déclarée", with a sort that no column declares.
#[test]
fn section_without_column() {
    let section = json!({ "filter": true, "sort": [ { "path": "instant", "order": "desc" } ] });
    let (_dir, state) = open(json!([table_section("Mesure", section)]));
    let (_other, deduced) = open(json!([]));
    assert_eq!(headers(&state, "mesures"), headers(&deduced, "mesures"));
    assert_eq!(texts(&state, "instant"), ["5", "4", "3", "2", "1"]);
}

/// Scenarios "Icône d'une station" and "Icône qui compare des voisins": those of the gaps are
/// evaluated once.
#[test]
fn icon_of_the_object() {
    let icons = json!([
        table_section("Mesure", json!({ "objectIcon": true })),
        { "class": "Lacune", "icon": { "default": "a", "rules": [
            { "icon": "b", "when": { "_type_": "Unique", "path": "cause" } } ] } },
    ]);
    let (_dir, mut state) = open(icons);
    let (_other, without) = open(json!([]));
    assert_eq!(headers(&state, "mesures"), headers(&without, "mesures"));
    assert!(!table_view(&without, "mesures").has_row_icons());
    assert_eq!(table_view(&without, "mesures").row_icon(0), None);
    let drawn = |state: &AppState| -> Vec<bool> {
        let table = table_view(state, "mesures");
        assert!(table.has_row_icons());
        (0..table.row_count())
            .map(|row| table.row_icon(row).is_some())
            .collect()
    };
    assert_eq!(drawn(&state), [true, false, false, true, false]);
    // They follow their object.
    sort(&mut state, "valeur");
    assert_eq!(drawn(&state), [false, false, false, true, true]);
    assert_eq!(table_view(&state, "mesures").table.list_evaluations, 1);
}

/// Scenarios "Filtre retiré" and "En-tête retiré" (`session-state`).
#[test]
fn session_of_options_removed() {
    let (dir, _) = open(json!([]));
    let path = dir.path().join("app.json");
    let declare = |section: Json| {
        edit_json(&path, |app| {
            app["presentations"]["items"] = json!([table_section("Mesure", section)]);
        });
    };
    let sorted = json!([ { "path": "instant", "order": "asc" } ]);
    declare(json!({ "filter": true, "sort": sorted }));
    let mut state = open_with_session(&path);
    let last = position(&state, "mesures", "cause");
    for intent in [
        TableIntent::SetFilter("foudre".into()),
        TableIntent::ResizeColumn {
            column: last,
            width: 222.0,
        },
        TableIntent::MoveColumn { from: last, to: 0 },
    ] {
        send_to_table(&mut state, "mesures", intent);
    }
    sort(&mut state, "valeur");
    assert_eq!(texts(&state, "instant"), ["1"]);
    state.save_session();

    declare(json!({ "header": false, "sort": sorted }));
    let state = open_with_session(&path);
    assert_eq!(texts(&state, "instant"), ["1", "2", "3", "4", "5"]);
    let last = position(&state, "mesures", "cause");
    assert_eq!(last, 4);
    let width = table_view(&state, "mesures").columns()[last].width();
    assert!((width - 222.0).abs() < f32::EPSILON, "{width}");
}

/// Scenario "Colonne partagée masquée par une seule classe".
#[test]
fn column_hidden_by_one_class() {
    let is_shown = |both: bool| {
        let instant =
            |hidden: bool| json!([ { "path": "instant", "hidden": hidden }, { "path": "note" } ]);
        let sections = [
            section("Releve", instant(both)),
            section("Lacune", instant(true)),
        ];
        let (_dir, state) = open(json!(sections));
        headers(&state, "mesures")
            .iter()
            .any(|header| header.contains("instant"))
    };
    assert!(is_shown(false));
    assert!(!is_shown(true));
}
