//! Tests of the geographic coordinates (specifications `units`, `form-view`, `session-state`,
//! `table-export` and `validation`), on two stations with their positions.

use ortelia_config::ExportFormat;
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::tests::{
    FORM, TABLE, applied, bound, bounds, choose, column, field, leave, open_filter, reopened,
    select, stored, text_of, type_text,
};
use crate::form::{FieldValue, FormCell};
use crate::format::Conventions;
use crate::layout::ViewContent;
use crate::table::Bound;
use crate::test_support::{
    content_table, folder, headers, open_dir, outline, saved_json, state_file, table_view,
};
use crate::tests::content::run;
use crate::{AppState, Intent, UnitAfter};

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p",
    "dataTypes": [
        { "name": "Latitude", "baseType": "Float", "unit": "deg", "min": -90, "max": 90,
          "coordinate": "latitude" },
        { "name": "Longitude", "baseType": "Float", "unit": "deg", "min": -180, "max": 180,
          "coordinate": "longitude" } ],
    "classes": [
    { "name": "Root", "references": [ { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [
        { "name": "nom", "type": "String", "identifier": true },
        { "name": "latitude", "type": "Latitude" },
        { "name": "longitude", "type": "Longitude" },
        { "name": "azimut", "type": "Float", "unit": "deg" } ],
      "references": [ { "name": "points", "type": "Point", "upperBound": -1 } ] },
    { "name": "Point", "attributes": [ { "name": "latitude", "type": "Latitude" } ] } ] } ] }"#;

/// The columns of the table, after the name.
const LATITUDE: usize = 1;
const LONGITUDE: usize = 2;
const AZIMUTH: usize = 3;

const NORTH: &str = "48°26'39,12\" N";
const WEST: &str = "4°24'43,92\" W";

/// The files of the application, whose `app.json` is changed by `edit`.
fn files(edit: impl FnOnce(&mut Json)) -> TempDir {
    let view = |id: &str, widget: Json| json!({ "_type_": "View", "id": id, "widget": widget });
    let names = [
        "Station.nom",
        "Station.latitude",
        "Station.longitude",
        "Station.azimut",
        "Station.points",
        "Point.latitude",
    ];
    let mut labels: Vec<Json> = (names.iter())
        .map(|name| {
            let text = name.split_once('.').expect("a feature").1;
            json!({ "_type_": "ElementLabel", "element": name,
                "texts": [ { "lang": "fr", "text": text }, { "lang": "en", "text": text } ] })
        })
        .collect();
    labels.push(json!({ "_type_": "TextLabel", "key": "menu",
        "texts": [ { "lang": "fr", "text": "Unités" }, { "lang": "en", "text": "Units" } ] }));
    let number = |path: &str, place: &str| {
        json!({ "_type_": "Field", "path": path,
            "widget": { "_type_": "NumberField", "unitPlace": place } })
    };
    let mut app = json!({ "formatVersion": "0.73", "id": "t", "name": "T", "styles": {},
        "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": labels },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Station",
              "table": { "columnFilter": true, "columns": [ { "path": "nom" },
                { "path": "latitude" }, { "path": "longitude" }, { "path": "azimut" } ] },
              "form": { "elements": [ number("latitude", "list"), number("longitude", "list"),
                number("azimut", "label"),
                { "_type_": "Field", "path": "points",
                  "widget": { "_type_": "ContentTable" } } ] } },
            { "class": "Point", "table": { "columns": [ { "path": "latitude" } ] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": {
            "menu": [ { "_type_": "Menu", "label": "menu",
                "entries": [ { "_type_": "UnitMenus" } ] } ],
            "content": { "_type_": "Split", "id": "sp", "direction": "horizontal", "children": [
                view(TABLE, json!({ "_type_": "Table", "data": "/stations", "send": "sel" })),
                view(FORM, json!({ "_type_": "Form", "receive": ["sel"] })) ] } } });
    edit(&mut app);
    let data = json!({ "stations": [
        { "nom": "a", "latitude": 48.4442, "longitude": -4.4122, "azimut": 181.5,
          "points": [ { "latitude": 47.5 } ] },
        { "nom": "b", "latitude": 95, "longitude": 7 },
        { "nom": "c", "latitude": 47 } ] });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ])
}

/// The application, with its first station selected.
fn stations(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = files(edit);
    let mut state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.open_errors());
    select(&mut state, 0);
    (dir, state)
}

/// Chooses `unit` in the list of the field `label`.
fn choose_in_field(state: &mut AppState, label: &str, unit: Option<&str>) {
    let (form, field) = field(state, label);
    let intent = form.choose_unit(field, unit);
    run(state, intent);
}

/// The symbol of the list that follows the field `label`.
fn listed(state: &AppState, label: &str) -> String {
    let (form, field) = field(state, label);
    match form.unit_after(field) {
        UnitAfter::List(symbol) => symbol.to_owned(),
        after => panic!("{after:?}"),
    }
}

/// The header of the latitudes of the points of the station shown, and the first of them.
fn points(state: &AppState) -> (String, String) {
    let (form, cell) = content_table(state, FORM);
    let columns = form.content_columns(cell).expect("a table");
    let row = form.table_rows(cell)[0];
    let shown = form.table_cell(cell, row, &columns[0]).expect("a cell");
    let FormCell::Widget(field) = shown.cell else {
        panic!("{:?}", shown.cell);
    };
    match shown.form.value(field) {
        FieldValue::Text(text) => (columns[0].label.clone(), text),
        value => panic!("{value:?}"),
    }
}

/// Scenarios "Angles séparés", "Radians" and "Libellé sans unité": the menu of the coordinates
/// changes neither the azimuth nor the model, and that of the angles changes the azimuth alone.
#[test]
fn unit_of_the_menu() {
    let (_dir, mut state) = stations(|_| {});
    let header = |state: &AppState, column: usize| -> String {
        headers(table_view(state, TABLE))[column].to_string()
    };
    assert_eq!(header(&state, LATITUDE), "latitude (°)");
    assert_eq!(column(&state, LATITUDE)[0], "48,4442");
    choose(&mut state, "coordinate", Some("dms"));
    assert_eq!(header(&state, LATITUDE), "latitude");
    assert_eq!(
        column(&state, LATITUDE),
        [NORTH, "95°00'00\" N", "47°00'00\" N"]
    );
    assert_eq!(column(&state, LONGITUDE), [WEST, "7°00'00\" E", ""]);
    assert_eq!(column(&state, AZIMUTH)[0], "181,5");
    assert_eq!(text_of(&state, "latitude"), NORTH);
    assert_eq!(points(&state), ("latitude".into(), "47°30'00\" N".into()));
    choose(&mut state, "angle", Some("rad"));
    assert_eq!(header(&state, AZIMUTH), "azimut (rad)");
    assert_eq!(column(&state, LATITUDE)[0], NORTH);
    choose(&mut state, "coordinate", Some("rad"));
    assert_eq!(column(&state, LATITUDE)[0], "0,845511");
    assert!(!state.is_modified());
}

/// A column of coordinates has room for degrees, minutes and seconds.
#[test]
fn width_of_a_column() {
    let (_dir, state) = stations(|_| {});
    let columns = table_view(&state, TABLE).columns();
    assert!(columns[LONGITUDE].width() > columns[AZIMUTH].width());
}

/// Scenario "Menu des coordonnées".
#[test]
fn menu_of_the_coordinates() {
    let (_dir, mut state) = stations(|_| {});
    let menu = |state: &AppState| outline(&state.menu_bar().expect("a menu bar"));
    let expected = [
        "  Coordonnées",
        "    Celle du modèle *",
        "    °",
        "    rad",
        "    DMS",
    ];
    let found = menu(&state);
    assert!(found.windows(5).any(|lines| lines == expected), "{found:?}");
    run(&mut state, Intent::SetLanguage("en".into()));
    assert!(menu(&state).contains(&"  Coordinates".to_owned()));
}

/// Requirement "Saisie d'une coordonnée", in a field.
#[test]
fn typed_in_a_field() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "coordinate", Some("dms"));
    for (label, attribute, typed, shown, value) in [
        ("latitude", "latitude", "45 30 s", "45°30'00\" S", -45.5),
        ("latitude", "latitude", NORTH, NORTH, 48.4442),
        ("longitude", "longitude", "7,25", "7°15'00\" E", 7.25),
        ("longitude", "longitude", "4 24 43,92 o", WEST, -4.4122),
        ("longitude", "longitude", "-4,4122", WEST, -4.4122),
    ] {
        type_text(&mut state, label, typed);
        leave(&mut state, label);
        assert_eq!(text_of(&state, label), shown, "{typed}");
        applied(&mut state);
        assert_eq!(stored(&state, attribute), Value::Float(value), "{typed}");
    }
}

/// Scenarios "Minutes impossibles" and "Mauvais hémisphère": the text is given up.
#[test]
fn unreadable_in_a_field() {
    for typed in ["48°75' N", "48°26' E"] {
        let (_dir, mut state) = stations(|_| {});
        choose(&mut state, "coordinate", Some("dms"));
        type_text(&mut state, "latitude", typed);
        leave(&mut state, "latitude");
        assert_eq!(text_of(&state, "latitude"), NORTH, "{typed}");
        assert!(!field(&state, "latitude").0.modified(), "{typed}");
    }
}

/// A field left without change keeps every digit of its value.
#[test]
fn field_left_unchanged() {
    let (dir, _) = stations(|_| {});
    let data = json!({ "stations": [ { "nom": "a", "latitude": 48.123_456_789_012 } ] });
    std::fs::write(dir.path().join("s.json"), data.to_string()).expect("write");
    let mut state = open_dir(&dir);
    select(&mut state, 0);
    choose(&mut state, "coordinate", Some("dms"));
    let (form, latitude) = field(&state, "latitude");
    let entered = form.entered_text(latitude);
    assert_eq!(entered, "48°07'24,4444\" N");
    type_text(&mut state, "latitude", &entered);
    leave(&mut state, "latitude");
    assert!(!field(&state, "latitude").0.modified());
}

/// Scenarios "Quatre décimales de degré", "Infobulle" and "Borne recopiée".
#[test]
fn rounded_column() {
    let decimals = |app: &mut Json| {
        app["presentations"]["items"][0]["table"]["columns"][LATITUDE]["decimals"] = json!(4);
    };
    for (side, index) in [(Bound::From, 0), (Bound::To, 1)] {
        let (_dir, mut state) = stations(decimals);
        choose(&mut state, "coordinate", Some("dms"));
        let shown = "48°26'39,1\" N";
        assert_eq!(column(&state, LATITUDE)[0], shown);
        let hint = table_view(&state, TABLE).cell_hint(0, LATITUDE);
        assert_eq!(hint.as_deref(), Some("48°26'39,12\" N (48,4442 °)"));
        open_filter(&mut state, LATITUDE);
        bound(&mut state, side, shown);
        let kept = column(&state, LATITUDE);
        assert!(kept.contains(&shown.to_owned()), "{side:?}: {kept:?}");
        assert_eq!(kept.len(), 2);
        open_filter(&mut state, LATITUDE);
        open_filter(&mut state, LATITUDE);
        assert_eq!(bounds(&state)[index].text, shown);
    }
}

/// Scenario "Borne après un changement d'écriture", and the values proposed.
#[test]
fn bound_kept_in_another_unit() {
    let (_dir, mut state) = stations(|_| {});
    open_filter(&mut state, LATITUDE);
    bound(&mut state, Bound::From, "48");
    let names = |state: &AppState| column(state, 0);
    assert_eq!(names(&state), ["a", "b"]);
    choose(&mut state, "coordinate", Some("dms"));
    assert_eq!(names(&state), ["a", "b"]);
    open_filter(&mut state, LATITUDE);
    let shown = bounds(&state).map(|bound| (bound.text.to_owned(), bound.hint.to_owned()));
    assert_eq!(shown[0].0, "48°00'00\" N");
    assert_eq!(shown[1].1, "95°00'00\" N");
}

/// Scenarios "Latitude et longitude" and "Table d'un contenu"; the other views stay.
#[test]
fn coordinates_of_a_form_together() {
    let (_dir, mut state) = stations(|_| {});
    assert_eq!(points(&state), ("latitude (°)".into(), "47,5".into()));
    choose_in_field(&mut state, "latitude", Some("dms"));
    assert_eq!(text_of(&state, "latitude"), NORTH);
    assert_eq!(text_of(&state, "longitude"), WEST);
    assert_eq!(listed(&state, "latitude"), "DMS");
    assert_eq!(listed(&state, "longitude"), "DMS");
    assert_eq!(points(&state), ("latitude".into(), "47°30'00\" N".into()));
    assert_eq!(text_of(&state, "azimut (°)"), "181,5");
    assert_eq!(column(&state, LATITUDE)[0], "48,4442");
    assert!(!field(&state, "latitude").0.modified());
    // The choice is that of the view: in both lists, for the next station, whatever the menu.
    let chosen = |state: &AppState, label: &str| -> Vec<String> {
        let (form, field) = field(state, label);
        let entries = form.unit_entries(field);
        let chosen = entries.iter().filter(|entry| entry.is_chosen);
        chosen.map(|entry| entry.name.to_owned()).collect()
    };
    assert_eq!(chosen(&state, "longitude"), ["dms"]);
    select(&mut state, 1);
    choose(&mut state, "coordinate", Some("rad"));
    assert_eq!(text_of(&state, "longitude"), "7°00'00\" E");
    choose_in_field(&mut state, "longitude", None);
    assert_eq!(listed(&state, "latitude"), "rad");
    assert_eq!(chosen(&state, "latitude"), [""; 0]);
}

/// The choice passes before a unit imposed by the field, which comes back with the default one.
#[test]
fn choice_before_the_imposed_unit() {
    let (_dir, mut state) = stations(|app| {
        let fields = &mut app["presentations"]["items"][0]["form"]["elements"];
        fields[1]["widget"]["unit"] = json!("rad");
    });
    assert_eq!(listed(&state, "longitude"), "rad");
    choose_in_field(&mut state, "latitude", Some("dms"));
    assert_eq!(text_of(&state, "longitude"), WEST);
    choose_in_field(&mut state, "latitude", None);
    assert_eq!(listed(&state, "longitude"), "rad");
    assert_eq!(listed(&state, "latitude"), "°");
}

/// Scenario "Saisie en cours": the number typed is read in the former unit.
#[test]
fn unit_chosen_while_typing() {
    let (_dir, mut state) = stations(|_| {});
    type_text(&mut state, "latitude", "45,5");
    choose_in_field(&mut state, "longitude", Some("dms"));
    assert_eq!(text_of(&state, "latitude"), "45°30'00\" N");
    applied(&mut state);
    assert_eq!(stored(&state, "latitude"), Value::Float(45.5));
}

/// The language keeps the choice of the view.
#[test]
fn choice_kept_by_the_language() {
    let (_dir, mut state) = stations(|_| {});
    choose_in_field(&mut state, "latitude", Some("dms"));
    run(&mut state, Intent::SetLanguage("en".into()));
    assert_eq!(text_of(&state, "latitude"), "48°26'39.12\" N");
    assert_eq!(points(&state).0, "latitude");
}

/// Scenarios "Écriture retrouvée" and "Écriture inconnue" (`session-state`).
#[test]
fn choice_kept_in_the_session() {
    let dir = files(|_| {});
    let mut state = reopened(&dir);
    select(&mut state, 0);
    choose_in_field(&mut state, "latitude", Some("dms"));
    state.save_session();
    let mut saved = saved_json(&dir);
    let views = saved["views"].as_array_mut().expect("the views");
    let view = views.iter_mut().find(|view| view["id"] == FORM);
    let form = &mut view.expect("the form")["form"];
    assert_eq!(*form, json!({ "coordinates": "dms" }));
    form["coordinates"] = json!("utm");
    let mut state = reopened(&dir);
    select(&mut state, 0);
    assert_eq!(text_of(&state, "longitude"), WEST);
    assert_eq!(points(&state).0, "latitude");
    std::fs::write(state_file(&dir), saved.to_string()).expect("write");
    let mut state = reopened(&dir);
    select(&mut state, 0);
    assert_eq!(text_of(&state, "latitude"), "48,4442");
    assert_eq!(listed(&state, "latitude"), "°");
}

/// The unit of one field kept in the session, from before its attribute was a coordinate, is left
/// out: no list would change it.
#[test]
fn unit_of_a_field_that_became_a_coordinate() {
    let dir = files(|_| {});
    let mut state = reopened(&dir);
    select(&mut state, 0);
    choose_in_field(&mut state, "latitude", Some("dms"));
    state.save_session();
    let mut saved = saved_json(&dir);
    let views = saved["views"].as_array_mut().expect("the views");
    let view = views.iter_mut().find(|view| view["id"] == FORM);
    let units = json!([ { "class": "Station", "attribute": "latitude", "unit": "rad" } ]);
    view.expect("the form")["form"] = json!({ "units": units });
    std::fs::write(state_file(&dir), saved.to_string()).expect("write");
    let mut state = reopened(&dir);
    select(&mut state, 0);
    assert_eq!(listed(&state, "latitude"), "°");
    choose_in_field(&mut state, "latitude", Some("dms"));
    assert_eq!(text_of(&state, "latitude"), NORTH);
}

/// The least and the greatest values proposed keep their rows once they are typed, even if they
/// have more decimals than the cells.
#[test]
fn extremes_typed() {
    let dir = files(|_| {});
    let data = json!({ "stations": [
        { "nom": "a", "latitude": 48.444_212_37 }, { "nom": "b", "latitude": 47.123_456_78 } ] });
    std::fs::write(dir.path().join("s.json"), data.to_string()).expect("write");
    for (side, index) in [(Bound::From, 0), (Bound::To, 1)] {
        let mut state = open_dir(&dir);
        choose(&mut state, "coordinate", Some("dms"));
        open_filter(&mut state, LATITUDE);
        let hint = bounds(&state)[index].hint.to_owned();
        bound(&mut state, side, &hint);
        assert_eq!(column(&state, 0), ["a", "b"], "{side:?} {hint}");
    }
}

/// Scenario "Latitude trop grande" (`validation`), in the unit of the view.
#[test]
fn bound_in_a_message() {
    let (_dir, mut state) = stations(|_| {});
    select(&mut state, 1);
    let message = |state: &AppState| {
        let (form, latitude) = field(state, "latitude");
        let problems = form.field_problems(latitude).expect("a problem");
        problems.lines.join(" ")
    };
    assert!(message(&state).contains("90 °"), "{}", message(&state));
    choose_in_field(&mut state, "longitude", Some("dms"));
    let quoted = message(&state);
    assert!(quoted.ends_with("90°00'00\" N"), "{quoted}");
}

/// Scenario "Colonne en DMS" (`table-export`): decimal degrees.
#[test]
fn export_in_degrees() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "coordinate", Some("dms"));
    let app = state.app.as_mut().expect("open");
    let content = &mut app.layout.view_mut(TABLE).expect("the view").content;
    let ViewContent::Table(table) = content else {
        panic!("a table");
    };
    let (separator, decimal) = (None, None);
    let format = ExportFormat::Csv { separator, decimal };
    let mut written = Vec::new();
    let document = app.context.document();
    let conventions = Conventions::English;
    table
        .export(document, format, conventions, ["x", ""], &mut written)
        .expect("written");
    let text = String::from_utf8(written).expect("a text");
    assert!(
        text.contains("48.4442") && text.contains("-4.4122"),
        "{text}"
    );
}
