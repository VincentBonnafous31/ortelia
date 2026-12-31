//! Tests of the unit, of the decimals and of the place of the unit that a field or a column
//! declares (specifications `units`, `form-view`, `session-state`, `validation` and
//! `table-export`), on the applications of the two other modules of tests.

use ortelia_config::ExportFormat;
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::data_tests as data;
use super::tests::{
    ALTITUDE, FORM, MODEL, RANGE, TABLE, TEMPERATURE, applied, bound, bounds, choose, column,
    field, files, leave, open_filter, reopened, select, stations, stored, text_of, two_kinds,
    type_text,
};
use crate::form::{FieldValue, FormCell};
use crate::format::Conventions;
use crate::layout::ViewContent;
use crate::table::Bound;
use crate::test_support::{headers, open_dir, saved_json, state_file, table_view};
use crate::tests::content::run;
use crate::{AppState, FilterIntent, Intent, TableIntent, UnitAfter};

/// Gives the keys of `options` to the column at `column`.
fn set_column(app: &mut Json, column: usize, options: &Json) {
    let column = &mut app["presentations"]["items"][0]["table"]["columns"][column];
    for (key, option) in options.as_object().expect("an object") {
        column[key] = option.clone();
    }
}

fn number_field(path: &str, options: &Json) -> Json {
    let mut widget = json!({ "_type_": "NumberField" });
    for (key, option) in options.as_object().expect("an object") {
        widget[key] = option.clone();
    }
    json!({ "_type_": "Field", "path": path, "widget": widget })
}

/// Replaces the form of the first presentation: a field for each path.
fn set_form(app: &mut Json, fields: &[(&str, Json)]) {
    let fields: Vec<Json> = (fields.iter())
        .map(|(path, options)| number_field(path, options))
        .collect();
    app["presentations"]["items"][0]["form"] = json!({ "elements": fields });
}

/// The stations with the column of the altitude in kilometres, with two decimals.
fn rounded_altitudes() -> (TempDir, AppState) {
    stations(|app| set_column(app, ALTITUDE, &json!({ "unit": "km", "decimals": 2 })))
}

/// The stations whose form shows the altitude with `options`, and the reach with a list.
fn altitude_field(options: &Json) -> (TempDir, AppState) {
    let reach = json!({ "unitPlace": "list" });
    stations(|app| set_form(app, &[("altitude", options.clone()), ("portee", reach)]))
}

/// What follows the field `label`: `list` or `text`, then the symbol.
fn after(state: &AppState, label: &str) -> String {
    let (form, field) = field(state, label);
    match form.unit_after(field) {
        UnitAfter::Nothing => String::new(),
        UnitAfter::Text(symbol) => format!("text {symbol}"),
        UnitAfter::List(symbol) => format!("list {symbol}"),
    }
}

/// Chooses `unit` in the list of the field `label`.
fn choose_in_field(state: &mut AppState, label: &str, unit: Option<&str>) {
    let (form, field) = field(state, label);
    let intent = form.choose_unit(field, unit);
    run(state, intent);
}

fn hint(state: &AppState, row: usize, column: usize) -> Option<String> {
    table_view(state, TABLE).cell_hint(row, column)
}

/// Scenarios "Colonne en kilomètres" and "Deux vues de la même altitude": the menu changes the
/// field, which declares nothing, and not the column.
#[test]
fn imposed_unit_of_a_column() {
    let (_dir, mut state) = stations(|app| set_column(app, ALTITUDE, &json!({ "unit": "km" })));
    choose(&mut state, "distance", Some("NM"));
    assert_eq!(column(&state, ALTITUDE), ["1,25", "1,199", "1,2"]);
    assert_eq!(
        headers(table_view(&state, TABLE))[ALTITUDE],
        "altitude (km)"
    );
    assert_eq!(headers(table_view(&state, TABLE))[RANGE], "portee (NM)");
    assert!(text_of(&state, "altitude (NM)").starts_with("0,67"));
}

/// Scenario "Saisie dans l'unité imposée"; the column follows the menu.
#[test]
fn imposed_unit_of_a_field() {
    let (_dir, mut state) = altitude_field(&json!({ "unit": "km" }));
    choose(&mut state, "distance", Some("m"));
    assert_eq!(text_of(&state, "altitude (km)"), "1,25");
    type_text(&mut state, "altitude (km)", "1,3");
    leave(&mut state, "altitude (km)");
    applied(&mut state);
    assert_eq!(stored(&state, "altitude"), Value::Int(1300));
    assert_eq!(column(&state, ALTITUDE)[0], "1300");
}

/// Scenario "Zéros gardés", an integer without conversion, and scenario "Zéro sans signe".
#[test]
fn decimals_of_a_column() {
    let (_dir, state) = rounded_altitudes();
    assert_eq!(column(&state, ALTITUDE), ["1,25", "1,20", "1,20"]);
    let (_dir, state) = stations(|app| {
        set_column(app, ALTITUDE, &json!({ "decimals": 2 }));
        set_column(app, TEMPERATURE, &json!({ "decimals": 0 }));
    });
    assert_eq!(column(&state, ALTITUDE), ["1250,00", "1199,00", "1200,00"]);
    assert_eq!(column(&state, TEMPERATURE), ["20", "-60", ""]);
    let (_dir, state) = altitudes(&[-40], json!({ "unit": "km", "decimals": 1 }));
    assert_eq!(column(&state, ALTITUDE), ["0,0"]);
}

/// Stations of altitudes `altitudes`, in metres, whose column has `options`.
fn altitudes(altitudes: &[i64], options: Json) -> (TempDir, AppState) {
    let dir = files(|app| set_column(app, ALTITUDE, &options));
    let stations: Vec<Json> = (altitudes.iter().enumerate())
        .map(|(index, altitude)| json!({ "nom": format!("s{index}"), "altitude": altitude }))
        .collect();
    let data = json!({ "stations": stations }).to_string();
    std::fs::write(dir.path().join("s.json"), data).expect("write");
    let mut state = open_dir(&dir);
    select(&mut state, 0);
    (dir, state)
}

/// Scenario "Tri des valeurs réelles": two values shown alike.
#[test]
fn sort_of_rounded_values() {
    let options = json!({ "unit": "km", "decimals": 1 });
    let (_dir, mut state) = altitudes(&[1214, 1212], options);
    let sort = TableIntent::SortBy {
        column: ALTITUDE,
        add: false,
    };
    run(&mut state, Intent::table(TABLE, sort));
    assert_eq!(column(&state, 0), ["s1", "s0"]);
    assert_eq!(column(&state, ALTITUDE), ["1,2", "1,2"]);
}

/// Scenarios "Borne recopiée" and "Borne rouverte".
#[test]
fn bound_typed_as_a_cell() {
    let options = json!({ "unit": "km", "decimals": 2 });
    for (side, index) in [(Bound::From, 0), (Bound::To, 1)] {
        let (_dir, mut state) = altitudes(&[1225, 1234, 1100, 1300], options.clone());
        open_filter(&mut state, ALTITUDE);
        bound(&mut state, side, "1,23");
        let kept = column(&state, ALTITUDE);
        let both = kept.iter().filter(|text| *text == "1,23").count();
        assert_eq!((both, kept.len()), (2, 3), "{side:?}: {kept:?}");
        // Closed, then open again.
        open_filter(&mut state, ALTITUDE);
        open_filter(&mut state, ALTITUDE);
        assert_eq!(bounds(&state)[index].text, "1,23");
    }
}

/// Scenario "Borne plus courte", and a longer one: exactly what is typed.
#[test]
fn bound_typed_otherwise() {
    let options = json!({ "unit": "km", "decimals": 2 });
    for (typed, side, expected) in [
        ("1,2", Bound::From, ["s1", "s2"].as_slice()),
        ("1,2", Bound::To, &["s0", "s1"]),
        ("1,201", Bound::From, &["s2"]),
        ("1,201", Bound::To, &["s0", "s1", "s2"]),
    ] {
        let (_dir, mut state) = altitudes(&[1199, 1200, 1201], options.clone());
        open_filter(&mut state, ALTITUDE);
        bound(&mut state, side, typed);
        assert_eq!(column(&state, 0), expected, "{side:?} {typed}");
    }
}

/// The least and the greatest values are proposed as the cells show them.
#[test]
fn extremes_as_in_the_cells() {
    let (_dir, mut state) = rounded_altitudes();
    open_filter(&mut state, ALTITUDE);
    let hints = bounds(&state).map(|bound| bound.hint.to_owned());
    assert_eq!(hints, ["1,20", "1,25"]);
}

/// Scenarios of "Valeur d'origine au survol", for a cell.
#[test]
fn hint_of_a_cell() {
    let (_dir, state) = altitudes(&[1234, 1250], json!({ "unit": "km", "decimals": 2 }));
    assert_eq!(
        hint(&state, 0, ALTITUDE).as_deref(),
        Some("1,234 km (1234 m)")
    );
    assert_eq!(
        hint(&state, 1, ALTITUDE).as_deref(),
        Some("1,25 km (1250 m)")
    );
    assert_eq!(hint(&state, 0, 0), None);
    let (_dir, state) = stations(|app| set_column(app, RANGE, &json!({ "decimals": 1 })));
    assert_eq!(hint(&state, 1, RANGE).as_deref(), Some("1,234567 km"));
    assert_eq!(hint(&state, 0, RANGE), None, "12,0 is complete");
    assert_eq!(hint(&state, 0, ALTITUDE), None);
    assert_eq!(hint(&state, 2, RANGE), None, "no value");
}

/// The same for a field, but while it is typed.
#[test]
fn hint_of_a_field() {
    let (_dir, mut state) = altitude_field(&json!({ "unit": "km", "decimals": 1 }));
    let hint = |state: &AppState| {
        let (form, field) = field(state, "altitude (km)");
        form.hint(field)
    };
    assert_eq!(hint(&state).as_deref(), Some("1,25 km (1250 m)"));
    type_text(&mut state, "altitude (km)", "1,3");
    assert_eq!(hint(&state), None);
}

/// Scenarios "Unité après la valeur" and "Unité inconnue"; without unit, nothing.
#[test]
fn place_of_the_unit() {
    let (_dir, state) = stations(|app| {
        set_form(
            app,
            &[
                ("altitude", json!({ "unitPlace": "after" })),
                ("pression", json!({ "unitPlace": "list" })),
                ("azimut", json!({})),
            ],
        );
    });
    assert_eq!(after(&state, "altitude"), "text m");
    assert_eq!(after(&state, "pression"), "text hPa");
    assert_eq!(after(&state, "azimut (°)"), "");
    let (form, pressure) = field(&state, "pression");
    assert_eq!(form.unit_entries(pressure), []);
}

/// Scenarios "Un seul champ change", "Retour à l'unité par défaut" and "Autre station".
#[test]
fn unit_chosen_for_a_field() {
    let (_dir, mut state) = altitude_field(&json!({ "unit": "km", "unitPlace": "list" }));
    assert_eq!(after(&state, "altitude"), "list km");
    let (form, altitude) = field(&state, "altitude");
    let entries = form.unit_entries(altitude);
    assert!(entries.iter().all(|entry| !entry.is_chosen));
    let symbols: Vec<&str> = entries.iter().map(|entry| entry.symbol).collect();
    assert_eq!(symbols, ["mm", "cm", "m", "km", "NM"]);
    choose_in_field(&mut state, "altitude", Some("m"));
    let shown = |state: &AppState, label: &str| (text_of(state, label), after(state, label));
    let pair = |text: &str, after: &str| (text.to_owned(), after.to_owned());
    assert_eq!(shown(&state, "altitude"), pair("1250", "list m"));
    assert_eq!(shown(&state, "portee"), pair("12", "list km"));
    assert_eq!(headers(table_view(&state, TABLE))[ALTITUDE], "altitude (m)");
    assert!(!field(&state, "altitude").0.modified());
    let (form, altitude) = field(&state, "altitude");
    let chosen: Vec<&str> = (form.unit_entries(altitude).iter())
        .filter(|entry| entry.is_chosen)
        .map(|entry| entry.name)
        .collect();
    assert_eq!(chosen, ["m"]);
    select(&mut state, 1);
    assert_eq!(shown(&state, "altitude"), pair("1199", "list m"));
    // The menu changes nothing for a field with a choice.
    choose(&mut state, "distance", Some("NM"));
    assert_eq!(shown(&state, "altitude"), pair("1199", "list m"));
    choose_in_field(&mut state, "altitude", None);
    assert_eq!(shown(&state, "altitude"), pair("1,199", "list km"));
}

/// Scenario "Saisie puis changement d'unité": the number typed is read in the former unit.
#[test]
fn unit_chosen_while_typing() {
    let (_dir, mut state) = altitude_field(&json!({ "unitPlace": "list" }));
    type_text(&mut state, "altitude", "1300");
    choose_in_field(&mut state, "altitude", Some("km"));
    assert_eq!(text_of(&state, "altitude"), "1,3");
    type_text(&mut state, "altitude", "1,4");
    leave(&mut state, "altitude");
    applied(&mut state);
    assert_eq!(stored(&state, "altitude"), Value::Int(1400));
}

/// Scenarios "Entrer et sortir" and "Plus de décimales saisies".
#[test]
fn complete_value_while_typing() {
    let (_dir, mut state) = altitude_field(&json!({ "unit": "km", "decimals": 1 }));
    let entered = |state: &AppState| {
        let (form, field) = field(state, "altitude (km)");
        form.entered_text(field)
    };
    assert_eq!(text_of(&state, "altitude (km)"), "1,3");
    assert_eq!(entered(&state), "1,25");
    // Typed again, then left as it was entered.
    type_text(&mut state, "altitude (km)", "1,25");
    leave(&mut state, "altitude (km)");
    assert!(!field(&state, "altitude (km)").0.modified());
    type_text(&mut state, "altitude (km)", "1,2375");
    leave(&mut state, "altitude (km)");
    assert_eq!(text_of(&state, "altitude (km)"), "1,2");
    applied(&mut state);
    assert_eq!(stored(&state, "altitude"), Value::Int(1238));
}

/// What the session state `saved` keeps of the form.
fn form_of(saved: &Json) -> Option<&Json> {
    let views = saved["views"].as_array()?;
    views.iter().find(|view| view["id"] == FORM)?.get("form")
}

/// Scenarios "Unité retrouvée", "Aucun choix" and "Unité disparue" of a field (`session-state`).
#[test]
fn unit_of_a_field_kept_in_the_session() {
    let list = json!({ "unitPlace": "list" });
    let dir = files(|app| set_form(app, &[("altitude", list)]));
    let mut state = reopened(&dir);
    state.save_session();
    assert_eq!(form_of(&saved_json(&dir)), None);
    select(&mut state, 0);
    choose_in_field(&mut state, "altitude", Some("km"));
    state.save_session();
    let saved = saved_json(&dir);
    let units = json!([ { "class": "Station", "attribute": "altitude", "unit": "km" } ]);
    assert_eq!(form_of(&saved), Some(&json!({ "units": units })));
    let mut state = reopened(&dir);
    select(&mut state, 0);
    assert_eq!(text_of(&state, "altitude"), "1,25");
    let mut gone = saved;
    let views = gone["views"].as_array_mut().expect("views");
    let view = views.iter_mut().find(|view| view["id"] == FORM);
    view.expect("the form")["form"]["units"] = json!([
        { "class": "Station", "attribute": "altitude", "unit": "ft" },
        { "class": "Station", "attribute": "disparu", "unit": "km" },
        { "class": "Disparue", "attribute": "altitude", "unit": "km" } ]);
    std::fs::write(state_file(&dir), gone.to_string()).expect("write");
    let mut state = reopened(&dir);
    select(&mut state, 0);
    assert_eq!(text_of(&state, "altitude"), "1250");
    assert_eq!(after(&state, "altitude"), "list m");
}

/// Scenario "Maximum d'une altitude" (`validation`): the bound is in the unit of the menu, not in
/// that of the field.
#[test]
fn unit_of_a_bound_in_a_message() {
    let options = json!({ "unit": "K", "unitPlace": "after" });
    let (_dir, mut state) = stations(|app| set_form(app, &[("temperature", options)]));
    select(&mut state, 1);
    let (form, temperature) = field(&state, "temperature");
    let lines = form.field_problems(temperature).expect("a problem").lines;
    assert!(lines.join(" ").contains("-50 °C"), "{lines:?}");
}

/// The measurements whose column of the values has `column`, and whose form shows them with
/// `field`.
fn measurements(column: &Json, field: &Json) -> (TempDir, AppState) {
    let dir = data::files(|app| {
        set_column(app, data::VALUE, column);
        set_form(app, &[("valeur", field.clone())]);
    });
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.open_errors());
    (dir, state)
}

/// Scenario "Unité dans la cellule", and the hint of such a cell.
#[test]
fn decimals_with_units_of_the_data() {
    let (_dir, mut state) = measurements(&json!({ "decimals": 1 }), &json!({}));
    let values = data::values(&state);
    assert_eq!(values[..2], ["20,0 °C", "-5,5 °C"]);
    assert!(values.contains(&"990,0 hPa".to_owned()), "{values:?}");
    assert!(values.contains(&"7,0".to_owned()), "{values:?}");
    let hint = |state: &AppState| table_view(state, data::TABLE).cell_hint(0, data::VALUE);
    assert_eq!(hint(&state), None);
    choose(&mut state, "temperature", Some("K"));
    assert_eq!(data::values(&state)[0], "293,2 K");
    assert_eq!(hint(&state).as_deref(), Some("293,15 K (20 °C)"));
}

/// Scenario "Table d'un formulaire" (`form-view`): the unit stays in the header, the decimals are
/// those of the column, else of the field.
#[test]
fn numbers_of_a_table_in_a_form() {
    let list = json!({ "unitPlace": "list", "decimals": 2 });
    for (column, expected) in [(json!({}), "20,00"), (json!({ "decimals": 1 }), "20,0")] {
        let (_dir, mut state) = measurements(&column, &list);
        data::select(&mut state, data::SENSORS, "Td");
        let (form, cell, header) = data::table_of_sensor(&state);
        assert_eq!(header, "valeur (°C)");
        let rows = form.table_rows(cell);
        let columns = form.content_columns(cell).expect("columns");
        let shown = (form.table_cell(cell, rows[0], &columns[data::VALUE])).expect("a cell");
        let FormCell::Widget(field) = shown.cell else {
            panic!("a field")
        };
        assert_eq!(shown.form.unit_after(field), UnitAfter::Nothing);
        assert_eq!(shown.form.value(field), FieldValue::Text(expected.into()));
        assert_eq!(shown.hint(None), None);
        assert_eq!(shown.hint(Some("hidden".into())).as_deref(), Some("hidden"));
    }
}

/// Scenario "Relevés de deux grandeurs": the choice is that of a quantity.
#[test]
fn unit_chosen_for_a_quantity_of_the_data() {
    let (_dir, mut state) = measurements(&json!({}), &json!({ "unitPlace": "list" }));
    let shown = |state: &AppState| {
        let (form, field) = data::field(state, data::FORM, "valeur");
        (
            data::text_of(state, data::FORM, "valeur"),
            match form.unit_after(field) {
                UnitAfter::List(symbol) => format!("list {symbol}"),
                UnitAfter::Text(symbol) => format!("text {symbol}"),
                UnitAfter::Nothing => String::new(),
            },
        )
    };
    let choose = |state: &mut AppState, unit: &str| {
        let (form, field) = data::field(state, data::FORM, "valeur");
        let intent = form.choose_unit(field, Some(unit));
        run(state, intent);
    };
    let pair = |text: &str, after: &str| (text.to_owned(), after.to_owned());
    data::select(&mut state, data::TABLE, "d1");
    assert_eq!(shown(&state), pair("20", "list °C"));
    choose(&mut state, "K");
    assert_eq!(shown(&state), pair("293,15", "list K"));
    data::select(&mut state, data::TABLE, "v1");
    assert_eq!(shown(&state), pair("10", "list m/s"));
    choose(&mut state, "km/h");
    assert_eq!(shown(&state), pair("36", "list km/h"));
    data::select(&mut state, data::TABLE, "d2");
    assert_eq!(shown(&state), pair("267,65", "list K"));
    data::select(&mut state, data::TABLE, "p1");
    assert_eq!(shown(&state), pair("990", "text hPa"));
    data::select(&mut state, data::TABLE, "n1");
    assert_eq!(shown(&state), pair("7", ""));
}

/// Scenario "Colonne en kilomètres" (`table-export`): every decimal is written.
#[test]
fn export_of_a_rounded_column() {
    let (_dir, mut state) = altitudes(&[1234], json!({ "unit": "km", "decimals": 1 }));
    let csv = exported(&mut state);
    assert!(
        csv.contains("altitude (km)") && csv.contains("1,234"),
        "{csv}"
    );
}

/// The table of the window exported as CSV, with a decimal comma.
fn exported(state: &mut AppState) -> String {
    let app = state.app.as_mut().expect("open");
    let content = &mut app.layout.view_mut(TABLE).expect("the view").content;
    let ViewContent::Table(table) = content else {
        panic!("a table");
    };
    let format = ExportFormat::Csv {
        separator: None,
        decimal: None,
    };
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
    String::from_utf8(written).expect("a text")
}

/// More digits than those shown without `decimals`: in the cell, in the field entered and in the
/// hint.
#[test]
fn digits_of_a_converted_number() {
    let options = json!({ "unit": "km", "decimals": 5 });
    let dir = files(|app| {
        set_column(app, RANGE, &json!({ "unit": "m", "decimals": 3 }));
        set_form(app, &[("altitude", options)]);
    });
    let data =
        json!({ "stations": [ { "nom": "a", "altitude": 12_345_678, "portee": 1.234_567_8 } ] });
    std::fs::write(dir.path().join("s.json"), data.to_string()).expect("write");
    let mut state = open_dir(&dir);
    select(&mut state, 0);
    assert_eq!(column(&state, RANGE), ["1234,568"]);
    let of_model = Some("1234,5678 m (1,2345678 km)");
    assert_eq!(hint(&state, 0, RANGE).as_deref(), of_model);
    assert_eq!(text_of(&state, "altitude (km)"), "12345,67800");
    let (form, altitude) = field(&state, "altitude (km)");
    assert_eq!(form.entered_text(altitude), "12345,678");
}

fn read_json(dir: &TempDir, file: &str) -> Json {
    let text = std::fs::read_to_string(dir.path().join(file)).expect("read");
    serde_json::from_str(&text).expect("JSON")
}

/// The station `a`, whose form shows that of its beacon, at 1250 m, with the list of the units.
fn beacon() -> (TempDir, AppState) {
    let dir = files(|app| {
        let beacon = json!({ "_type_": "Field", "path": "balise",
            "widget": { "_type_": "ContentForm" } });
        app["presentations"]["items"][0]["form"] = json!({ "elements": [beacon] });
        let list = number_field("hauteur", &json!({ "unitPlace": "list" }));
        let items = app["presentations"]["items"].as_array_mut();
        (items.expect("a list")).push(json!({ "class": "Balise", "form": { "elements": [list] } }));
    });
    let mut model: Json = serde_json::from_str(MODEL).expect("a model");
    let classes = model["packages"][0]["classes"].as_array_mut();
    let classes = classes.expect("the classes");
    classes[1]["references"] = json!([ { "name": "balise", "type": "Balise" } ]);
    classes.push(json!({ "name": "Balise",
        "attributes": [ { "name": "hauteur", "type": "Int", "unit": "m" } ] }));
    let data = json!({ "stations": [ { "nom": "a", "balise": { "hauteur": 1250 } } ] });
    for (file, content) in [("t.model.json", model), ("s.json", data)] {
        std::fs::write(dir.path().join(file), content.to_string()).expect("write");
    }
    let mut state = open_dir(&dir);
    select(&mut state, 0);
    (dir, state)
}

/// Scenario "Saisie dans la fiche d'un objet contenu": the number is read in the unit chosen.
#[test]
fn number_typed_in_a_contained_form() {
    let (dir, mut state) = beacon();
    let field = |state: &AppState,
                 act: &dyn Fn(crate::FormRef<'_>, &crate::FieldCell) -> Intent| {
        let shown = crate::test_support::form(state, FORM);
        let cells = &shown.form().expect("a form").cells;
        let FormCell::Content(content) = &cells[0] else {
            panic!("a content")
        };
        let beacon = shown.content_form(content).object.expect("the beacon");
        let field = (beacon.form().expect("a form").cells.iter()).find_map(|cell| match cell {
            FormCell::Widget(field) => Some(field),
            _ => None,
        });
        act(beacon, field.expect("a field"))
    };
    let intent = field(&state, &|form, field| form.choose_unit(field, Some("km")));
    run(&mut state, intent);
    let intent = field(&state, &|form, field| {
        assert_eq!(form.value(field), FieldValue::Text("1,25".into()));
        form.type_intent(field, "1,3".into())
    });
    run(&mut state, intent);
    let intent = field(&state, &|form, field| {
        assert_eq!(form.value(field), FieldValue::Text("1,3".into()));
        form.commit_intent(field)
    });
    run(&mut state, intent);
    applied(&mut state);
    run(&mut state, Intent::Save);
    let saved = read_json(&dir, "s.json");
    assert_eq!(saved["stations"][0]["balise"]["hauteur"], 1300);
}

/// Scenario "Deux champs d'un même attribut": each one reads what is typed in it.
#[test]
fn two_fields_of_one_attribute() {
    let (_dir, mut state) = stations(|app| {
        let fields = [
            ("altitude", json!({})),
            ("altitude", json!({ "unit": "km" })),
        ];
        set_form(app, &fields);
    });
    type_text(&mut state, "altitude (km)", "2");
    assert_eq!(text_of(&state, "altitude (km)"), "2");
    assert_eq!(text_of(&state, "altitude (m)"), "1250");
    leave(&mut state, "altitude (km)");
    applied(&mut state);
    assert_eq!(stored(&state, "altitude"), Value::Int(2000));
}

/// Scenario "Entier saisi avec ses zéros"; a fraction is not an integer.
#[test]
fn integer_typed_with_its_decimals() {
    let (_dir, mut state) = altitude_field(&json!({ "decimals": 2 }));
    assert_eq!(text_of(&state, "altitude (m)"), "1250,00");
    for (typed, shown) in [
        ("1300,00", "1300,00"),
        ("1300,5", "1300,00"),
        ("-7", "-7,00"),
    ] {
        type_text(&mut state, "altitude (m)", typed);
        leave(&mut state, "altitude (m)");
        assert_eq!(text_of(&state, "altitude (m)"), shown, "{typed}");
    }
}

/// Scenario "Borne et changement d'unité affichée" of a rounded column: the bound keeps its digits.
#[test]
fn precise_bound_in_another_unit() {
    let (dir, _) = measurements(&json!({ "decimals": 3 }), &json!({}));
    let data = json!({ "capteurs": [ { "nom": "s", "unite": "m",
        "releves": [ { "code": "a", "valeur": 1234.567 } ] } ] });
    std::fs::write(dir.path().join("s.json"), data.to_string()).expect("write");
    let mut state = open_dir(&dir);
    let set = |state: &mut AppState, bound: Bound, text: &str| {
        data::filter(state, FilterIntent::Close);
        data::filter(
            state,
            FilterIntent::Toggle {
                column: data::VALUE,
            },
        );
        let text = text.to_owned();
        data::filter(state, FilterIntent::SetBound { bound, text });
    };
    set(&mut state, Bound::From, "1234,567");
    assert_eq!(data::values(&state), ["1234,567 m"]);
    choose(&mut state, "distance", Some("km"));
    set(&mut state, Bound::To, "9");
    assert_eq!(data::values(&state), ["1,235 km"]);
}

/// Scenario "Unité imposée par une seule classe" (`table-view`): that of the whole column.
#[test]
fn imposed_unit_of_a_shared_column() {
    let (dir, _) = two_kinds("Int");
    let mut app = read_json(&dir, "app.json");
    let items = app["presentations"]["items"].as_array_mut();
    items
        .expect("a list")
        .push(json!({ "class": "Lointaine", "table": { "columns": [
        { "path": "nom" }, { "path": "portee", "unit": "km", "decimals": 1 } ] } }));
    std::fs::write(dir.path().join("app.json"), app.to_string()).expect("write");
    let mut state = open_dir(&dir);
    choose(&mut state, "distance", Some("m"));
    assert_eq!(column(&state, 1), ["1,3", "8,0", "12,0", "2,0"]);
    let headers = headers(table_view(&state, TABLE));
    assert!(headers[1].ends_with(" (km)"), "{headers:?}");
}
