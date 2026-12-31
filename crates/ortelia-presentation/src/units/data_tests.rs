//! Tests of the units read in the data (specifications `units` and `unit-field`), on a small
//! application: the measurements of several sensors, each of which has its unit.

use ortelia_config::ExportFormat;
use ortelia_model::store::ObjectId;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{ContentCell, FieldCell, FieldValue, FormCell, FormIntent, FormRef};
use crate::format::{Cell, Conventions};
use crate::layout::ViewContent;
use crate::table::{Bound, FilterContent};
use crate::test_support::{
    cell_labelled, content_table, folder, form, headers, open_dir, outline, saved_json,
    shown_labels, table_view,
};
use crate::tests::content::run;
use crate::{AppState, FilterIntent, Intent, TableIntent};

/// The measurements of all the sensors, and the form of the one selected.
pub(super) const TABLE: &str = "releves";
pub(super) const FORM: &str = "releve";
/// The sensors, and the form of the one selected.
pub(super) const SENSORS: &str = "capteurs";
const SENSOR: &str = "capteur";

/// The column of the values.
pub(super) const VALUE: usize = 1;

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p",
    "dataTypes": [ { "name": "Valeur", "baseType": "Float", "max": 1000 } ],
    "classes": [
    { "name": "Root", "references": [ { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Capteur", "attributes": [
        { "name": "nom", "type": "String", "identifier": true },
        { "name": "unite", "type": "String" } ],
      "references": [ { "name": "releves", "type": "Releve", "upperBound": -1 } ] },
    { "name": "Releve", "attributes": [
        { "name": "code", "type": "String", "identifier": true },
        { "name": "valeur", "type": "Valeur", "unitFrom": { "of": "Capteur", "path": "unite" } } ] }
    ] } ] }"#;

pub(super) fn files(edit: impl FnOnce(&mut Json)) -> TempDir {
    let view = |id: &str, widget: Json| json!({ "_type_": "View", "id": id, "widget": widget });
    let mut labels: Vec<Json> = [
        "Capteur.nom",
        "Capteur.unite",
        "Capteur.releves",
        "Releve.code",
    ]
    .iter()
    .chain(&["Releve.valeur"])
    .map(|element| {
        let name = element.rsplit('.').next();
        json!({ "_type_": "ElementLabel", "element": element,
                "texts": [ { "lang": "fr", "text": name } ] })
    })
    .collect();
    labels.push(json!({ "_type_": "TextLabel", "key": "menu",
        "texts": [ { "lang": "fr", "text": "Unités" } ] }));
    let mut app = json!({ "formatVersion": "0.72", "id": "t", "name": "T", "styles": {},
        "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": labels },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Releve", "label": { "path": "code" },
              "table": { "columns": [ { "path": "code" }, { "path": "valeur" } ],
                  "filter": true, "columnFilter": true } },
            { "class": "Capteur", "label": { "path": "nom" }, "form": { "elements": [
                { "_type_": "Field", "path": "nom" },
                { "_type_": "Field", "path": "unite", "widget": { "_type_": "UnitField" } },
                { "_type_": "Field", "path": "releves", "widget": { "_type_": "ContentTable" } }
            ] } } ] },
        "channels": [ { "id": "releve" }, { "id": "capteur" } ],
        "window": {
            "menu": [ { "_type_": "Menu", "label": "menu",
                "entries": [ { "_type_": "UnitMenus" } ] } ],
            "content": { "_type_": "Split", "id": "sp", "direction": "horizontal", "children": [
                view(TABLE, json!({ "_type_": "Table", "data": "/capteurs/releves",
                    "send": "releve" })),
                view(FORM, json!({ "_type_": "Form", "class": "Releve", "receive": ["releve"] })),
                view(SENSORS, json!({ "_type_": "Table", "data": "/capteurs",
                    "send": "capteur" })),
                view(SENSOR, json!({ "_type_": "Form", "receive": ["capteur"] })),
                view("problemes", json!({ "_type_": "Table", "document": "ortelia:problems",
                    "data": "/problems" })) ] } } });
    edit(&mut app);
    let sensor = |name: &str, unit: Option<&str>, values: &[(&str, f64)]| {
        let values: Vec<Json> = (values.iter())
            .map(|(code, value)| json!({ "code": code, "valeur": value }))
            .collect();
        let mut sensor = json!({ "nom": name, "releves": values });
        if let Some(unit) = unit {
            sensor["unite"] = json!(unit);
        }
        sensor
    };
    let mut first = sensor("Td", Some("degC"), &[("d1", 20.0), ("d2", -5.5)]);
    (first["releves"].as_array_mut().expect("a list")).push(json!({ "code": "d3" }));
    let data = json!({ "capteurs": [ first,
        sensor("V", Some("m/s"), &[("v1", 10.0), ("v2", 1200.0)]),
        sensor("P", Some("hPa"), &[("p1", 990.0)]),
        sensor("N", None, &[("n1", 7.0)]),
        sensor("Tk", Some("K"), &[("k1", 280.0)]) ] });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ])
}

fn opened() -> (TempDir, AppState) {
    let dir = files(|_| {});
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.open_errors());
    (dir, state)
}

fn choose(state: &mut AppState, quantity: &str, unit: Option<&str>) {
    let intent = Intent::SetUnit {
        quantity: quantity.to_owned(),
        unit: unit.map(str::to_owned),
    };
    run(state, intent);
}

/// The texts of the column `column` of the measurements; empty without value.
fn column(state: &AppState, column: usize) -> Vec<String> {
    let table = table_view(state, TABLE);
    (0..table.row_count())
        .map(|row| match table.cell(row, column).value {
            Cell::Text(text) => text,
            Cell::Empty => String::new(),
            cell => panic!("{cell:?}"),
        })
        .collect()
}

pub(super) fn values(state: &AppState) -> Vec<String> {
    column(state, VALUE)
}

fn in_table(state: &mut AppState, intent: TableIntent) {
    run(state, Intent::table(TABLE, intent));
}

fn text_filter(state: &mut AppState, text: &str) {
    in_table(state, TableIntent::SetFilter(text.into()));
}

pub(super) fn filter(state: &mut AppState, intent: FilterIntent) {
    in_table(state, TableIntent::Filter(intent));
}

fn sort(state: &mut AppState) {
    let add = false;
    in_table(state, TableIntent::SortBy { column: VALUE, add });
}

/// Selects the row whose first column is `name` in the table `view`.
pub(super) fn select(state: &mut AppState, view: &str, name: &str) {
    let table = table_view(state, view);
    let row = (0..table.row_count())
        .find(|&row| table.cell(row, 0).value == Cell::Text(name.to_owned()))
        .expect(name);
    let click = TableIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    run(state, Intent::table(view, click));
}

/// The field that follows the label `label` in the form `view`.
pub(super) fn field<'a>(
    state: &'a AppState,
    view: &str,
    label: &str,
) -> (FormRef<'a>, &'a FieldCell) {
    match cell_labelled(state, view, label) {
        (form, FormCell::Widget(field)) => (form, field),
        (_, cell) => panic!("{cell:?}"),
    }
}

/// The text of a field, or of the entry chosen in a list.
pub(super) fn text_of(state: &AppState, view: &str, label: &str) -> String {
    let (form, field) = field(state, view, label);
    match form.value(field) {
        FieldValue::Text(text) | FieldValue::Choice { text, .. } => text,
        value => panic!("{value:?}"),
    }
}

/// Types `text` in the field `label` and leaves it.
fn type_text(state: &mut AppState, view: &str, label: &str, text: &str) {
    let (form, cell) = field(state, view, label);
    let intent = form.type_intent(cell, text.to_owned());
    run(state, intent);
    let (form, cell) = field(state, view, label);
    let intent = form.commit_intent(cell);
    run(state, intent);
}

/// Chooses `symbol` in the list of the units of the sensor shown.
fn choose_unit(state: &mut AppState, symbol: Option<&str>) {
    let (form, field) = field(state, SENSOR, "unite");
    let choice = symbol.map(|symbol| {
        let mut choices = field.choices().iter();
        choices.position(|choice| choice == symbol).expect("a unit")
    });
    let intent = form.choose_intent(field, choice);
    run(state, intent);
}

fn apply(state: &mut AppState, view: &str) {
    run(state, Intent::form(view, FormIntent::Apply));
}

/// The measurements as they are in the document: their code, then their value.
fn stored(state: &AppState, code: &str) -> Option<f64> {
    let store = state.app.as_ref().expect("open").context.document().store();
    let model = store.model();
    let found: ObjectId = (store.descendants(store.root().expect("root")).into_iter())
        .find(|&obj| store.identifier_of(obj) == Some(code))
        .expect(code);
    let class = model.class(store.class_of(found));
    match store.get(found, class.attribute("valeur").expect("valeur")) {
        ortelia_model::value::Value::Float(number) => Some(number),
        _ => None,
    }
}

/// The table of the measurements of the sensor shown, with the header of their values.
pub(super) fn table_of_sensor(state: &AppState) -> (FormRef<'_>, &ContentCell, String) {
    let (form, cell) = content_table(state, SENSOR);
    let columns = form.content_columns(cell).expect("a table");
    (form, cell, columns[VALUE].label.clone())
}

/// Scenarios "Table des mesures", "Deux capteurs" and "Unité inconnue d'un capteur"; the values
/// without unit are shown alone.
#[test]
fn units_in_the_cells() {
    let (_dir, mut state) = opened();
    assert_eq!(headers(table_view(&state, TABLE)), ["code", "valeur"]);
    assert_eq!(
        values(&state),
        [
            "20 °C", "-5,5 °C", "", "10 m/s", "1200 m/s", "990 hPa", "7", "280 K"
        ]
    );
    choose(&mut state, "speed", Some("km/h"));
    assert_eq!(
        values(&state)[..5],
        ["20 °C", "-5,5 °C", "", "36 km/h", "4320 km/h"]
    );
    choose(&mut state, "temperature", Some("K"));
    assert_eq!(values(&state)[..2], ["293,15 K", "267,65 K"]);
    assert_eq!(values(&state)[7], "280 K");
    assert_eq!(headers(table_view(&state, TABLE)), ["code", "valeur"]);
}

/// Whole numbers of two units compare as they are shown: in a sort, and with a bound.
#[test]
fn whole_numbers_of_two_units() {
    let dir = files(|_| {});
    let model = MODEL.replace(
        r#""baseType": "Float", "max": 1000"#,
        r#""baseType": "Int""#,
    );
    assert_ne!(model, MODEL);
    let sensor = |name: &str, unit: &str, values: [i64; 2]| {
        let values =
            values.map(|value| json!({ "code": format!("{unit}{value}"), "valeur": value }));
        json!({ "nom": name, "unite": unit, "releves": values })
    };
    let data = json!({ "capteurs": [ sensor("a", "km", [5, 1]), sensor("b", "m", [900, 1800]) ] });
    for (file, content) in [("t.model.json", model), ("s.json", data.to_string())] {
        std::fs::write(dir.path().join(file), content).expect("write");
    }
    let mut state = open_dir(&dir);
    choose(&mut state, "distance", Some("m"));
    filter(&mut state, FilterIntent::Toggle { column: VALUE });
    let hints = bounds(&state).expect("bounds").1;
    assert_eq!(hints, ["900", "5000"]);
    let (bound, text) = (Bound::From, "1500".to_owned());
    filter(&mut state, FilterIntent::SetBound { bound, text });
    assert_eq!(values(&state), ["5000 m", "1800 m"]);
    filter(&mut state, FilterIntent::Clear);
    choose(&mut state, "distance", None);
    sort(&mut state);
    assert_eq!(values(&state), ["900 m", "1 km", "1800 m", "5 km"]);
}

/// A bound typed as a cell shows it keeps the row of this cell, whatever the unit of the first row,
/// and the unit shown afterwards.
#[test]
fn bound_as_a_cell_shows_it() {
    let sensor = |unit: &str, value: f64| {
        let values = [json!({ "code": unit, "valeur": value })];
        json!({ "nom": unit, "unite": unit, "releves": values })
    };
    for units in [["degC", "degF"], ["degF", "degC"]] {
        let sensors = units.map(|unit| sensor(unit, if unit == "degC" { 11.0 } else { 52.0 }));
        let dir = files(|_| {});
        let data = json!({ "capteurs": sensors }).to_string();
        std::fs::write(dir.path().join("s.json"), data).expect("write");
        for bound in [Bound::From, Bound::To] {
            let mut state = open_dir(&dir);
            choose(&mut state, "temperature", Some("degC"));
            filter(&mut state, FilterIntent::Toggle { column: VALUE });
            let hints = bounds(&state).expect("bounds").1;
            assert_eq!(hints, ["11", "11,1111"], "{units:?}");
            let text = "11,1111".to_owned();
            filter(&mut state, FilterIntent::SetBound { bound, text });
            let kept = |state: &AppState| column(state, 0).contains(&"degF".to_owned());
            assert!(kept(&state), "{units:?} {bound:?}");
            choose(&mut state, "temperature", Some("degF"));
            assert!(kept(&state), "{units:?} {bound:?}");
            // Typed again in the other unit.
            filter(&mut state, FilterIntent::Close);
            filter(&mut state, FilterIntent::Toggle { column: VALUE });
            let shown = &bounds(&state).expect("bounds").0[bound as usize];
            assert_eq!(shown, "52");
            let text = "52".to_owned();
            filter(&mut state, FilterIntent::SetBound { bound, text });
            assert!(kept(&state), "{units:?} {bound:?}");
        }
    }
}

/// Scenario "Filtre par l'unité".
#[test]
fn text_filter_on_the_unit() {
    let (_dir, mut state) = opened();
    text_filter(&mut state, "°C");
    assert_eq!(column(&state, 0), ["d1", "d2"]);
}

/// Scenario "Températures dans deux unités": by quantity, then the unknown units, then no unit; a
/// row without value stays the last one.
#[test]
fn sort_by_quantity() {
    let (_dir, mut state) = opened();
    sort(&mut state);
    let ascending = ["d2", "k1", "d1", "v1", "v2", "p1", "n1", "d3"];
    assert_eq!(column(&state, 0), ascending);
    // The unit shown does not count.
    choose(&mut state, "temperature", Some("degF"));
    assert_eq!(column(&state, 0), ascending);
    sort(&mut state);
    assert_eq!(
        column(&state, 0),
        ["n1", "p1", "v2", "v1", "d1", "k1", "d2", "d3"]
    );
}

/// The bounds proposed: their texts, the least and the greatest value, and their unit; `None` for
/// several quantities.
fn bounds(state: &AppState) -> Option<([String; 2], [String; 2], Option<String>)> {
    let open = table_view(state, TABLE).open_filter().expect("open");
    match open.content() {
        FilterContent::Mixed => None,
        FilterContent::Values(_) => panic!("values"),
        FilterContent::Bounds { bounds, unit, .. } => {
            assert!(bounds.iter().all(|bound| !bound.unreadable));
            Some((
                bounds.map(|bound| bound.text.to_owned()),
                bounds.map(|bound| bound.hint.to_owned()),
                unit.map(str::to_owned),
            ))
        }
    }
}

/// Keeps the values from 10, in the unit `symbol` shown; the text filter that chose this quantity
/// is then removed.
fn bounded(state: &mut AppState, symbol: &str) {
    text_filter(state, symbol);
    filter(state, FilterIntent::Toggle { column: VALUE });
    let bound = Bound::From;
    let text = "10".to_owned();
    filter(state, FilterIntent::SetBound { bound, text });
    text_filter(state, "");
}

/// Scenarios "Grandeurs mêlées", "Températures seules" and "Borne et changement d'unité affichée".
#[test]
fn bounds_by_quantity() {
    let (_dir, mut state) = opened();
    filter(&mut state, FilterIntent::Toggle { column: VALUE });
    assert_eq!(bounds(&state), None);
    text_filter(&mut state, "°C");
    let texts = |texts: [&str; 2]| texts.map(str::to_owned);
    let unit = |unit: &str| Some(unit.to_owned());
    let proposed = (texts(["", ""]), texts(["-5,5", "20"]), unit("°C"));
    assert_eq!(bounds(&state), Some(proposed));
    filter(&mut state, FilterIntent::Close);

    bounded(&mut state, "°C");
    assert_eq!(column(&state, 0), ["d1"], "280 K is under 10 °C");
    // Still proposed, for the same quantity: both units of temperature count.
    let proposed = (texts(["10", ""]), texts(["-5,5", "20"]), unit("°C"));
    assert_eq!(bounds(&state), Some(proposed));

    choose(&mut state, "temperature", Some("K"));
    assert_eq!(column(&state, 0), ["d1"]);
    filter(&mut state, FilterIntent::Toggle { column: VALUE });
    let proposed = (
        texts(["283,15", ""]),
        texts(["267,65", "293,15"]),
        unit("K"),
    );
    assert_eq!(bounds(&state), Some(proposed));
    let (bound, text) = (Bound::From, "270".to_owned());
    filter(&mut state, FilterIntent::SetBound { bound, text });
    assert_eq!(column(&state, 0), ["d1", "k1"]);
}

/// A unit that the catalogue does not know, and values without unit, have bounds too.
#[test]
fn bounds_without_quantity() {
    for (kept, other, symbol) in [("hPa", "p1", Some("hPa")), ("n1", "n1", None)] {
        let (_dir, mut state) = opened();
        text_filter(&mut state, kept);
        filter(&mut state, FilterIntent::Toggle { column: VALUE });
        let (_, _, unit) = bounds(&state).expect("bounds");
        assert_eq!(unit.as_deref(), symbol);
        let (bound, text) = (Bound::From, "5".to_owned());
        filter(&mut state, FilterIntent::SetBound { bound, text });
        text_filter(&mut state, "");
        assert_eq!(column(&state, 0), [other]);
    }
}

/// Scenario "Bornes gardées d'une session à l'autre" (`session-state`), and a unit that the
/// application no longer has.
#[test]
fn bounds_kept_in_the_session() {
    let dir = files(|_| {});
    let reopened = |dir: &TempDir| {
        let mut state = AppState::open_with_session(&dir.path().join("app.json"), &[]);
        state.prepare();
        state
    };
    let mut state = reopened(&dir);
    choose(&mut state, "temperature", Some("degF"));
    bounded(&mut state, "°F");
    let kept = column(&state, 0);
    assert_eq!(kept, ["d1", "d2", "k1"]);
    state.save_session();
    let saved = saved_json(&dir).to_string();
    let bound = r#""from":"10","unit":"degF""#;
    assert!(saved.contains(bound), "{saved}");
    assert_eq!(column(&reopened(&dir), 0), kept);

    let file = crate::test_support::state_file(&dir);
    let other = saved.replace(bound, r#""from":"10","unit":"disparue""#);
    std::fs::write(file, other).expect("write");
    assert!(column(&reopened(&dir), 0).is_empty());
}

/// Scenarios "Libellé selon le relevé" and "Saisie dans l'unité affichée".
#[test]
fn unit_of_a_field() {
    let (_dir, mut state) = opened();
    let labels = |state: &AppState| shown_labels(&form(state, FORM));
    for (name, label) in [
        ("d1", "valeur (°C)"),
        ("v1", "valeur (m/s)"),
        ("n1", "valeur"),
    ] {
        select(&mut state, TABLE, name);
        assert_eq!(labels(&state), ["code", label]);
    }
    select(&mut state, TABLE, "v1");
    choose(&mut state, "speed", Some("km/h"));
    assert_eq!(text_of(&state, FORM, "valeur (km/h)"), "36");
    // Left as it is, it does not change.
    type_text(&mut state, FORM, "valeur (km/h)", "36");
    assert!(!form(&state, FORM).modified());
    type_text(&mut state, FORM, "valeur (km/h)", "72");
    apply(&mut state, FORM);
    assert_eq!(stored(&state, "v1"), Some(20.0));
}

/// Scenarios "Unité choisie sans appliquer" and "Unité d'un capteur changée"; the values typed in
/// the table are in the unit shown.
#[test]
fn unit_of_a_content() {
    let (_dir, mut state) = opened();
    select(&mut state, SENSORS, "Td");
    assert_eq!(table_of_sensor(&state).2, "valeur (°C)");
    choose_unit(&mut state, Some("K"));
    assert_eq!(table_of_sensor(&state).2, "valeur (K)");
    assert_eq!(values(&state)[0], "20 °C", "not applied yet");
    apply(&mut state, SENSOR);
    assert_eq!(stored(&state, "d1"), Some(20.0));
    assert_eq!(values(&state)[0], "20 K");

    choose(&mut state, "temperature", Some("degC"));
    let (form, cell, header) = table_of_sensor(&state);
    assert_eq!(header, "valeur (°C)");
    let row = form.table_rows(cell)[0];
    let columns = form.content_columns(cell).expect("a table");
    let shown = form.table_cell(cell, row, &columns[VALUE]).expect("a cell");
    let FormCell::Widget(field) = shown.cell else {
        panic!("{:?}", shown.cell);
    };
    assert_eq!(shown.form.value(field), FieldValue::Text("-253,15".into()));
    let intents = [
        shown.form.type_intent(field, "0".into()),
        shown.form.commit_intent(field),
    ];
    intents
        .into_iter()
        .for_each(|intent| run(&mut state, intent));
    apply(&mut state, SENSOR);
    assert_eq!(stored(&state, "d1"), Some(273.15));
}

/// Scenarios "Unité choisie" and "Unité inconnue montrée" (`unit-field`), and the empty entry.
#[test]
fn unit_chosen_in_a_list() {
    let (_dir, mut state) = opened();
    select(&mut state, SENSORS, "P");
    assert_eq!(text_of(&state, SENSOR, "unite"), "hPa");
    type_text(&mut state, SENSOR, "nom", "Q");
    apply(&mut state, SENSOR);
    assert_eq!(values(&state)[5], "990 hPa");
    choose_unit(&mut state, Some("°C"));
    assert_eq!(text_of(&state, SENSOR, "unite"), "°C");
    apply(&mut state, SENSOR);
    assert_eq!(values(&state)[5], "990 °C");
    choose_unit(&mut state, None);
    apply(&mut state, SENSOR);
    assert_eq!(values(&state)[5], "990");
}

/// Scenarios "Liste ouverte" and "Unité de l'application" (`unit-field`).
#[test]
fn units_of_the_list() {
    let dir = files(|app| {
        app["units"] = json!({ "quantities": [
            { "name": "pression", "units": [ { "name": "hPa" } ] } ] });
    });
    let mut state = open_dir(&dir);
    select(&mut state, SENSORS, "P");
    let (form, field) = field(&state, SENSOR, "unite");
    let lines: Vec<String> = (field.choices().iter().enumerate())
        .flat_map(|(index, choice)| {
            let title = field.title(index).map(|title| format!("[{title}]"));
            title.into_iter().chain([choice.clone()])
        })
        .collect();
    let place = lines.iter().position(|line| line == "[Température]");
    let place = place.expect("the temperatures");
    assert_eq!(lines[place + 1..place + 4], ["K", "°C", "°F"]);
    assert_eq!(lines[lines.len() - 2..], ["[pression]", "hPa"]);
    let last = field.choices().len() - 1;
    let chosen = FieldValue::Choice {
        selected: Some(last),
        text: "hPa".into(),
    };
    assert_eq!(form.value(field), chosen);
}

/// Scenario "Unités portées par les données": every quantity has its menu.
#[test]
fn menus_of_every_quantity() {
    let (_dir, state) = opened();
    let lines = outline(&state.menu_bar().expect("a menu bar"));
    let quantities: Vec<&str> = (lines.iter())
        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
        .map(|line| line.trim())
        .collect();
    assert_eq!(
        quantities,
        [
            "Angle",
            "Distance",
            "Température",
            "Durée",
            "Surface",
            "Vitesse"
        ]
    );
}

/// Scenario "Maximum d'un relevé" (`validation`): in the view of the problems, in the form of the
/// measurement, and in that of its sensor, even for a value of the working copy.
#[test]
fn bound_in_the_unit_of_the_object() {
    let (_dir, mut state) = opened();
    choose(&mut state, "speed", Some("km/h"));
    let in_view = |state: &AppState| -> String {
        let problems = table_view(state, "problemes");
        (0..problems.columns().len())
            .filter_map(|column| Some(problems.cell(0, column).value.text()?.to_owned()))
            .collect()
    };
    assert!(in_view(&state).contains("3600"), "{}", in_view(&state));

    select(&mut state, TABLE, "v2");
    let (shown, cell) = field(&state, FORM, "valeur (km/h)");
    let lines = shown.field_problems(cell).expect("a problem").lines;
    assert!(lines[0].contains("3600"), "{lines:?}");

    select(&mut state, SENSORS, "V");
    let banner = |state: &AppState| {
        let set = form(state, SENSOR).problem_set();
        set.banner().expect("a problem").lines.join(" ")
    };
    assert!(banner(&state).contains("3600"), "{}", banner(&state));
    choose_unit(&mut state, Some("km/h"));
    let copied = banner(&state);
    assert!(copied.contains("1000"), "{copied}");
    apply(&mut state, SENSOR);
    assert!(in_view(&state).contains("1000"), "{}", in_view(&state));
    // A row added copies the content in a draft.
    let (shown, cell, _) = table_of_sensor(&state);
    let buttons = shown.table_buttons(cell).expect("the buttons");
    let add = buttons.add[0].intent.clone().expect("a row can be added");
    run(&mut state, add);
    let copied = banner(&state);
    assert!(copied.contains("1000"), "{copied}");
}

/// Scenario "Relevé exporté": the number alone, in the unit shown.
#[test]
fn csv_without_the_unit() {
    let (_dir, mut state) = opened();
    choose(&mut state, "speed", Some("km/h"));
    let app = state.app.as_mut().expect("open");
    let content = &mut app.layout.view_mut(TABLE).expect("the view").content;
    let ViewContent::Table(table) = content else {
        panic!("a table");
    };
    let (separator, decimal) = (None, None);
    let format = ExportFormat::Csv { separator, decimal };
    let mut written = Vec::new();
    let document = app.context.document();
    table
        .export(
            document,
            format,
            Conventions::French,
            ["x", ""],
            &mut written,
        )
        .expect("written");
    let text = String::from_utf8(written).expect("a text");
    let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(
        lines[..5],
        ["code;valeur", "d1;20", "d2;-5,5", "d3;", "v1;36"]
    );
}
