//! Tests of the units shown (specification `units`), on a small application: a list of stations,
//! in a table and in the form of the one selected.

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::kept;
use crate::form::{FieldCell, FieldValue, FormCell, FormIntent, FormRef};
use crate::format::Cell;
use crate::session::UnitSession;
use crate::table::{Bound, BoundView, FilterContent};
use crate::test_support::{
    cell_labelled, entry_intent, folder, headers, open_dir, outline, saved_json, state_file,
    table_view,
};
use crate::tests::content::run;
use crate::{AppState, FilterIntent, Intent, TableIntent};

pub(super) const FORM: &str = "fiche";
pub(super) const TABLE: &str = "table";

pub(super) const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p",
    "dataTypes": [ { "name": "Temperature", "baseType": "Float", "unit": "degC", "min": -50 } ],
    "classes": [
    { "name": "Root", "references": [ { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [
        { "name": "nom", "type": "String", "identifier": true },
        { "name": "altitude", "type": "Int", "unit": "m" },
        { "name": "portee", "type": "Float", "unit": "km" },
        { "name": "temperature", "type": "Temperature" },
        { "name": "azimut", "type": "Float", "unit": "deg" },
        { "name": "pression", "type": "Float", "unit": "hPa" },
        { "name": "note", "type": "String", "unit": "m" } ] } ] } ] }"#;

/// The columns of the table, after the name.
pub(super) const ALTITUDE: usize = 1;
pub(super) const RANGE: usize = 2;
pub(super) const TEMPERATURE: usize = 3;

/// The files of the application, whose `app.json` is changed by `edit`: three stations.
pub(super) fn files(edit: impl FnOnce(&mut Json)) -> TempDir {
    let view = |id: &str, widget: Json| json!({ "_type_": "View", "id": id, "widget": widget });
    let names = [
        "nom",
        "altitude",
        "portee",
        "temperature",
        "azimut",
        "pression",
        "note",
    ];
    let mut labels: Vec<Json> = (names.iter())
        .map(|name| {
            json!({ "_type_": "ElementLabel", "element": format!("Station.{name}"),
                "texts": [ { "lang": "fr", "text": name }, { "lang": "en", "text": name } ] })
        })
        .collect();
    for (key, text) in [("gabarit", "{nom} - {altitude} m"), ("menu", "Unités")] {
        labels.push(json!({ "_type_": "TextLabel", "key": key,
            "texts": [ { "lang": "fr", "text": text }, { "lang": "en", "text": text } ] }));
    }
    let columns: Vec<Json> = names.iter().map(|name| json!({ "path": name })).collect();
    let mut app = json!({ "formatVersion": "0.69", "id": "t", "name": "T", "styles": {},
        "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": labels },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Station", "label": { "text": "gabarit" },
              "table": { "columns": columns, "filter": true, "columnFilter": true } } ] },
        "channels": [ { "id": "sel" } ],
        "window": {
            "menu": [ { "_type_": "Menu", "label": "menu",
                "entries": [ { "_type_": "UnitMenus" } ] } ],
            "content": { "_type_": "Split", "id": "sp", "direction": "horizontal", "children": [
                view(TABLE, json!({ "_type_": "Table", "data": "/stations", "send": "sel" })),
                view("problemes", json!({ "_type_": "Table", "document": "ortelia:problems",
                    "data": "/problems" })),
                view(FORM, json!({ "_type_": "Form", "receive": ["sel"] })) ] } } });
    edit(&mut app);
    let data = json!({ "stations": [
        { "nom": "a", "altitude": 1250, "portee": 12, "temperature": 20, "azimut": 44.123_456,
          "pression": 1013.25, "note": "x" },
        { "nom": "b", "altitude": 1199, "portee": 1.234_567, "temperature": -60 },
        { "nom": "c", "altitude": 1200 } ] });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ])
}

/// The application, with its first station selected.
pub(super) fn stations(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = files(edit);
    let mut state = open_dir(&dir);
    select(&mut state, 0);
    (dir, state)
}

pub(super) fn select(state: &mut AppState, row: usize) {
    let click = TableIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    run(state, Intent::table(TABLE, click));
}

pub(super) fn choose(state: &mut AppState, quantity: &str, unit: Option<&str>) {
    let intent = Intent::SetUnit {
        quantity: quantity.to_owned(),
        unit: unit.map(str::to_owned),
    };
    run(state, intent);
}

/// The texts of the column `column` of the table; empty without value.
pub(super) fn column(state: &AppState, column: usize) -> Vec<String> {
    let table = table_view(state, TABLE);
    (0..table.row_count())
        .map(|row| match table.cell(row, column).value {
            Cell::Text(text) => text,
            Cell::Empty => String::new(),
            cell => panic!("{cell:?}"),
        })
        .collect()
}

/// The field that follows the label `label`, with its form.
pub(super) fn field<'a>(state: &'a AppState, label: &str) -> (FormRef<'a>, &'a FieldCell) {
    match cell_labelled(state, FORM, label) {
        (form, FormCell::Widget(field)) => (form, field),
        (_, cell) => panic!("{cell:?}"),
    }
}

pub(super) fn text_of(state: &AppState, label: &str) -> String {
    let (form, field) = field(state, label);
    match form.value(field) {
        FieldValue::Text(text) => text,
        value => panic!("{value:?}"),
    }
}

/// Types `text` in the field `label`, without leaving it.
pub(super) fn type_text(state: &mut AppState, label: &str, text: &str) {
    let (form, field) = field(state, label);
    let intent = form.type_intent(field, text.to_owned());
    run(state, intent);
}

/// Leaves the field `label`: what is typed is read.
pub(super) fn leave(state: &mut AppState, label: &str) {
    let (form, field) = field(state, label);
    let intent = form.commit_intent(field);
    run(state, intent);
}

/// The value of the attribute `name` of the first station of the document.
pub(super) fn stored(state: &AppState, name: &str) -> Value<'static> {
    let store = state.app.as_ref().expect("open").context.document().store();
    let model = store.model();
    let station = store.descendants(store.root().expect("root"));
    let station = (station.into_iter())
        .find(|&obj| store.identifier_of(obj) == Some("a"))
        .expect("the station a");
    let class = model.class(store.class_of(station));
    match store.get(station, class.attribute(name).expect(name)) {
        Value::Int(number) => Value::Int(number),
        Value::Float(number) => Value::Float(number),
        value => panic!("{value:?}"),
    }
}

/// The texts of the first row of the view of the problems.
fn problem(state: &AppState) -> String {
    let table = table_view(state, "problemes");
    let cells = (0..table.columns().len()).map(|column| table.cell(0, column).value);
    let texts: Vec<String> = cells
        .filter_map(|cell| cell.text().map(str::to_owned))
        .collect();
    texts.join(" ")
}

pub(super) fn applied(state: &mut AppState) {
    run(state, Intent::form(FORM, FormIntent::Apply));
}

/// Scenarios "Unité du modèle par défaut", "Unité inconnue" and, for the symbol, "Symbole d'une
/// unité connue"; the unit of a text is only written.
#[test]
fn units_of_the_model() {
    let (_dir, state) = stations(|_| {});
    assert_eq!(
        headers(table_view(&state, TABLE)),
        [
            "nom",
            "altitude (m)",
            "portee (km)",
            "temperature (°C)",
            "azimut (°)",
            "pression (hPa)",
            "note (m)"
        ]
    );
    assert_eq!(column(&state, ALTITUDE), ["1250", "1199", "1200"]);
    assert_eq!(column(&state, RANGE), ["12", "1,234567", ""]);
    assert_eq!(text_of(&state, "temperature (°C)"), "20");
}

/// Scenarios "Unité choisie" and "Document inchangé"; the unit of the model then comes back.
#[test]
fn unit_chosen() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "distance", Some("km"));
    assert_eq!(headers(table_view(&state, TABLE))[1], "altitude (km)");
    assert_eq!(column(&state, ALTITUDE), ["1,25", "1,199", "1,2"]);
    assert_eq!(column(&state, RANGE), ["12", "1,234567", ""]);
    assert_eq!(text_of(&state, "altitude (km)"), "1,25");
    assert_eq!(text_of(&state, "note (m)"), "x");
    assert_eq!(stored(&state, "altitude"), Value::Int(1250));
    assert!(!state.is_modified());
    assert!(table_view(&state, TABLE).is_selected(0));

    choose(&mut state, "distance", Some("m"));
    assert_eq!(column(&state, RANGE), ["12000", "1234,57", ""]);
    choose(&mut state, "distance", None);
    assert_eq!(column(&state, RANGE), ["12", "1,234567", ""]);
    // Not a unit of the quantity: nothing changes.
    choose(&mut state, "distance", Some("K"));
    choose(&mut state, "vitesse", Some("m"));
    assert_eq!(column(&state, ALTITUDE), ["1250", "1199", "1200"]);
}

/// Scenario "Unité déclarée": the user may ask for that of the model.
#[test]
fn unit_declared() {
    let (_dir, mut state) = stations(|app| app["units"] = json!({ "shown": [ { "unit": "K" } ] }));
    assert_eq!(column(&state, TEMPERATURE), ["293,15", "213,15", ""]);
    choose(&mut state, "temperature", None);
    assert_eq!(column(&state, TEMPERATURE), ["20", "-60", ""]);
}

/// Scenario "Libellé d'un objet".
#[test]
fn label_of_an_object() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "distance", Some("km"));
    let problems = problem(&state);
    assert!(problems.contains("b - 1199 m"), "{problems}");
}

/// Scenarios "Altitude saisie en kilomètres" and "Entier arrondi".
#[test]
fn integer_typed_in_another_unit() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "distance", Some("km"));
    for (typed, value, shown) in [("1,3", 1300, "1,3"), ("1,2345", 1235, "1,235")] {
        type_text(&mut state, "altitude (km)", typed);
        leave(&mut state, "altitude (km)");
        assert_eq!(text_of(&state, "altitude (km)"), shown);
        applied(&mut state);
        assert_eq!(stored(&state, "altitude"), Value::Int(value));
    }
}

/// Scenario "Température saisie en kelvins".
#[test]
fn decimal_typed_in_another_unit() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "temperature", Some("K"));
    type_text(&mut state, "temperature (K)", "293,25");
    leave(&mut state, "temperature (K)");
    applied(&mut state);
    assert_eq!(stored(&state, "temperature"), Value::Float(20.1));
}

/// Scenario "Champ quitté sans changement", also when the same text is typed again.
#[test]
fn field_left_unchanged() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "angle", Some("rad"));
    let label = "azimut (rad)";
    assert_eq!(text_of(&state, label), "0,7701");
    leave(&mut state, label);
    applied(&mut state);
    assert_eq!(stored(&state, "azimut"), Value::Float(44.123_456));
    assert!(!state.is_modified());
}

/// A text being typed when the unit changes is read in the former one.
#[test]
fn unit_changed_while_typing() {
    let (_dir, mut state) = stations(|_| {});
    type_text(&mut state, "altitude (m)", "1500");
    choose(&mut state, "distance", Some("km"));
    assert_eq!(text_of(&state, "altitude (km)"), "1,5");
    applied(&mut state);
    assert_eq!(stored(&state, "altitude"), Value::Int(1500));
}

pub(super) fn bound(state: &mut AppState, bound: Bound, text: &str) {
    let text = text.to_owned();
    let intent = TableIntent::Filter(FilterIntent::SetBound { bound, text });
    run(state, Intent::table(TABLE, intent));
}

pub(super) fn open_filter(state: &mut AppState, column: usize) {
    let intent = TableIntent::Filter(FilterIntent::Toggle { column });
    run(state, Intent::table(TABLE, intent));
}

pub(super) fn bounds(state: &AppState) -> [BoundView<'_>; 2] {
    match table_view(state, TABLE)
        .open_filter()
        .expect("open")
        .content()
    {
        FilterContent::Bounds { bounds, .. } => bounds,
        FilterContent::Values(_) | FilterContent::Mixed => panic!("bounds"),
    }
}

/// Scenarios "Borne en kilomètres" and "Borne après un changement d'unité".
#[test]
fn bound_in_the_unit_shown() {
    let (_dir, mut state) = stations(|_| {});
    choose(&mut state, "distance", Some("km"));
    open_filter(&mut state, ALTITUDE);
    bound(&mut state, Bound::From, "1,2");
    assert_eq!(column(&state, ALTITUDE), ["1,25", "1,2"]);
    choose(&mut state, "distance", None);
    assert_eq!(column(&state, ALTITUDE), ["1250", "1200"]);
    open_filter(&mut state, ALTITUDE);
    assert_eq!(bounds(&state)[0].text, "1200");
}

/// Scenario "Maximum recopié": as the upper bound, then as the lower one.
#[test]
fn bound_copied_from_the_values() {
    for side in [Bound::To, Bound::From] {
        let (_dir, mut state) = stations(|_| {});
        choose(&mut state, "distance", Some("m"));
        open_filter(&mut state, RANGE);
        bound(&mut state, side, "1234,57");
        let kept = column(&state, RANGE);
        assert!(kept.contains(&"1234,57".to_owned()), "{side:?}: {kept:?}");
        assert_eq!(kept.contains(&"12000".to_owned()), side == Bound::From);
    }
}

/// The application with two kinds of stations, one after the other in the table: `a` and `b` in
/// metres, `c` and `d` in kilometres, whose reach is of type `far`.
pub(super) fn two_kinds(far: &str) -> (TempDir, AppState) {
    let dir = files(|app| {
        app["labels"]["items"] = json!([ { "_type_": "TextLabel", "key": "menu",
            "texts": [ { "lang": "fr", "text": "Unités" }, { "lang": "en", "text": "Units" } ] } ]);
        app["presentations"]["items"] = json!([ { "class": "Station",
            "table": { "filter": true, "columnFilter": true } } ]);
    });
    let class = |name: &str, unit: &str, reach: &str| {
        json!({ "name": name, "superClass": "Station",
            "attributes": [ { "name": "portee", "type": reach, "unit": unit } ] })
    };
    let model = json!({ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [
            { "name": "stations", "type": "Station", "upperBound": -1 } ] },
        { "name": "Station", "abstract": true, "attributes": [
            { "name": "nom", "type": "String", "identifier": true } ] },
        class("Proche", "m", "Int"), class("Lointaine", "km", far) ] } ] });
    let row = |class: &str, name: &str, reach: i32| json!({ "_type_": class, "nom": name, "portee": reach });
    let data = json!({ "stations": [ row("Proche", "a", 1250), row("Proche", "b", 8000),
        row("Lointaine", "c", 12), row("Lointaine", "d", 2) ] });
    for (file, content) in [("t.model.json", model), ("s.json", data)] {
        std::fs::write(dir.path().join(file), content.to_string()).expect("write");
    }
    let state = open_dir(&dir);
    (dir, state)
}

/// Scenario "Tri de deux unités du modèle" (`table-view`): by the numbers shown, whatever the
/// types, and again when the unit changes.
#[test]
fn sort_of_two_units_of_the_model() {
    for far in ["Int", "Float"] {
        let (_dir, mut state) = two_kinds(far);
        run(
            &mut state,
            Intent::table(
                TABLE,
                TableIntent::SortBy {
                    column: 1,
                    add: false,
                },
            ),
        );
        choose(&mut state, "distance", Some("km"));
        assert_eq!(column(&state, 1), ["1,25", "2", "8", "12"], "{far}");
        choose(&mut state, "distance", Some("m"));
        assert_eq!(
            column(&state, 1),
            ["1250", "2000", "8000", "12000"],
            "{far}"
        );
    }
}

/// Scenario "Bornes de deux unités du modèle" (`table-view`).
#[test]
fn bounds_of_two_units_of_the_model() {
    for far in ["Int", "Float"] {
        let (_dir, mut state) = two_kinds(far);
        choose(&mut state, "distance", Some("km"));
        open_filter(&mut state, 1);
        let hints = bounds(&state).map(|bound| bound.hint.to_owned());
        assert_eq!(hints, ["1,25", "12"], "{far}");
        bound(&mut state, Bound::From, "5");
        assert_eq!(column(&state, 1), ["8", "12"], "{far}");
        bound(&mut state, Bound::From, "");
        bound(&mut state, Bound::To, "5");
        assert_eq!(column(&state, 1), ["1,25", "2"], "{far}");
        // The same ones in another unit.
        choose(&mut state, "distance", Some("m"));
        assert_eq!(column(&state, 1), ["1250", "2000"], "{far}");
    }
}

/// The text filter reads the numbers shown.
#[test]
fn text_filter_on_the_numbers_shown() {
    let (_dir, mut state) = stations(|_| {});
    run(
        &mut state,
        Intent::table(TABLE, TableIntent::SetFilter("1,199".into())),
    );
    assert!(column(&state, ALTITUDE).is_empty());
    choose(&mut state, "distance", Some("km"));
    assert_eq!(column(&state, ALTITUDE), ["1,199"]);
}

/// Scenarios "Grandeurs du modèle" and "Unité cochée", in both languages.
#[test]
fn menus_of_the_quantities() {
    let (_dir, mut state) = stations(|_| {});
    let menus = |state: &AppState| outline(&state.menu_bar().expect("a menu bar"));
    let angle = ["  Angle", "    Celle du modèle *", "    °", "    rad"];
    let found = menus(&state);
    assert_eq!(found[0], "Unités");
    assert_eq!(found[1..5], angle);
    assert_eq!(found[5], "  Distance");
    assert_eq!(
        found[12..],
        [
            "  Température",
            "    Celle du modèle *",
            "    K",
            "    °C",
            "    °F"
        ]
    );
    let intent = entry_intent(&state.menu_bar().expect("a menu bar"), "km");
    run(&mut state, intent);
    let found = menus(&state);
    assert_eq!(
        found[6..12],
        [
            "    Celle du modèle",
            "    mm",
            "    cm",
            "    m",
            "    km *",
            "    NM"
        ]
    );
    run(&mut state, Intent::SetLanguage("en".into()));
    let found = menus(&state);
    assert_eq!(found[12..14], ["  Temperature", "    As in the model *"]);
    assert_eq!(column(&state, ALTITUDE), ["1.25", "1.199", "1.2"]);
}

/// The menu of a quantity of the application: by its label, else by its name; an added unit is at
/// the end of those of Ortelia.
#[test]
fn menus_of_the_application() {
    let (_dir, state) = stations(|app| {
        app["units"] = json!({ "quantities": [
            { "name": "pression", "label": "menu", "units": [ { "name": "hPa" } ] },
            { "name": "distance", "units": [ { "name": "ft", "factor": 0.3048 } ] } ] });
    });
    let found = outline(&state.menu_bar().expect("a menu bar"));
    assert_eq!(found[11..13], ["    NM", "    ft"]);
    assert_eq!(
        found[found.len() - 3..],
        ["  Unités", "    Celle du modèle *", "    hPa"]
    );
}

/// Scenario "Menu sans grandeur".
#[test]
fn no_quantity() {
    let dir = files(|_| {});
    let file = dir.path().join("t.model.json");
    let units = ["\"m\"", "\"km\"", "\"degC\"", "\"deg\""];
    let model = (units.iter()).fold(MODEL.to_owned(), |text, unit| text.replace(unit, "\"x\""));
    std::fs::write(file, model).expect("write");
    let state = open_dir(&dir);
    let bar = state.menu_bar().expect("a menu bar");
    let [crate::MenuNode::Menu { entries, .. }] = &bar[..] else {
        panic!("{bar:?}");
    };
    assert!(entries.is_empty(), "{entries:?}");
}

/// Scenario "Minimum en kelvins": the banner, and the view of the problems.
#[test]
fn bound_in_a_message() {
    let (_dir, mut state) = stations(|_| {});
    select(&mut state, 1);
    let texts = |state: &AppState, label: &str| {
        let (form, field) = field(state, label);
        let problems = form.field_problems(field).expect("a problem").lines;
        (problems.join(" "), problem(state))
    };
    let (banner, view) = texts(&state, "temperature (°C)");
    assert!(banner.contains("-50") && view.contains("-50"), "{view}");
    choose(&mut state, "temperature", Some("K"));
    let (banner, view) = texts(&state, "temperature (K)");
    assert!(banner.contains("223,15"), "{banner}");
    assert!(view.contains("223,15"), "{view}");
}

/// Scenario "Borne citée puis saisie" (`validation`): the maximum, once rounded, is accepted.
#[test]
fn bound_quoted_then_typed() {
    let dir = files(|_| {});
    let model = MODEL.replace(
        r#""name": "azimut", "type": "Float""#,
        r#""name": "azimut", "type": "Azimut""#,
    );
    let azimuth =
        r#""dataTypes": [ { "name": "Azimut", "baseType": "Float", "unit": "deg", "max": 90 }, "#;
    let model = model.replace(r#""dataTypes": [ "#, azimuth);
    std::fs::write(dir.path().join("t.model.json"), model).expect("write");
    let mut state = open_dir(&dir);
    select(&mut state, 0);
    choose(&mut state, "angle", Some("rad"));
    let message = |state: &AppState| {
        let (form, field) = field(state, "azimut (rad)");
        (form.field_problems(field)).map(|problems| problems.lines.join(" "))
    };
    type_text(&mut state, "azimut (rad)", "2");
    leave(&mut state, "azimut (rad)");
    let quoted = message(&state).expect("a problem");
    assert!(quoted.contains("1,57079"), "{quoted}");
    type_text(&mut state, "azimut (rad)", "1,57079");
    leave(&mut state, "azimut (rad)");
    assert_eq!(message(&state), None);
}

/// The application of `dir` opened with its session state.
pub(super) fn reopened(dir: &TempDir) -> AppState {
    let mut state = AppState::open_with_session(&dir.path().join("app.json"), &[]);
    state.prepare();
    state
}

/// Scenarios "Unité gardée d'une session à l'autre" and "Aucun choix" (`session-state`); the unit
/// of the model chosen is kept too.
#[test]
fn choice_kept_in_the_session() {
    let dir = files(|app| app["units"] = json!({ "shown": [ { "unit": "K" } ] }));
    let mut state = reopened(&dir);
    state.save_session();
    assert_eq!(saved_json(&dir).get("units"), None);
    choose(&mut state, "distance", Some("km"));
    choose(&mut state, "temperature", None);
    state.save_session();
    assert_eq!(
        saved_json(&dir)["units"],
        json!([ { "quantity": "distance", "unit": "km" }, { "quantity": "temperature" } ])
    );
    let state = reopened(&dir);
    assert_eq!(column(&state, ALTITUDE), ["1,25", "1,199", "1,2"]);
    assert_eq!(column(&state, TEMPERATURE), ["20", "-60", ""]);
}

/// Scenario "Unité disparue" (`session-state`): the declared unit is shown, as without choice.
#[test]
fn choice_no_longer_declared() {
    let dir = files(|app| app["units"] = json!({ "shown": [ { "unit": "km" } ] }));
    let saved = json!({ "formatVersion": "1", "units": [
        { "quantity": "distance", "unit": "ft" }, { "quantity": "vitesse", "unit": "kn" } ] });
    std::fs::write(state_file(&dir), saved.to_string()).expect("write");
    let state = reopened(&dir);
    assert_eq!(column(&state, ALTITUDE), ["1,25", "1,199", "1,2"]);
}

/// A declaration that changes replaces the choice of the user; the other choices stay.
#[test]
fn choices_kept_by_the_declarations() {
    let unit = |quantity: &str, unit: &str| UnitSession {
        quantity: quantity.to_owned(),
        unit: Some(unit.to_owned()),
    };
    let choices = vec![unit("distance", "km"), unit("angle", "rad")];
    let after = [unit("distance", "NM")];
    assert_eq!(kept(choices.clone(), &[], &after), [unit("angle", "rad")]);
    assert_eq!(kept(choices.clone(), &after, &after), choices);
}
