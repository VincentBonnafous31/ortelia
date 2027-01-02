//! Tests of the lists of values shown (specifications `value-formats`, `table-view`, `table-export`,
//! `form-view` and `app-config`), on a small network whose stations have a list of each type: a
//! table, the form of the station selected, and the three exports.

use std::fs;

use ortelia_config::Align;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::form::{FieldCell, FieldKind, FieldValue, FormCell, FormIntent, FormRef};
use crate::format::Cell;
use crate::sources::tests::answer;
use crate::table::Bound;
use crate::test_support::{
    cell_labelled, folder, form, headers, open_dir, open_with_session, send_to_table, table_view,
};
use crate::tests::content::{content_cell_of, row_values_of, rows_of, run};
use crate::tests::label_editor::edit_json;
use crate::{AppState, FilterContent, FilterIntent, Intent, TableIntent, TreeIntent};

const TABLE: &str = "stations";
const FORM: &str = "fiche";

/// The attributes of plural name have several values.
const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "r",
    "enums": [ { "name": "Niveau", "literals": [ { "name": "JAUNE" }, { "name": "ORANGE" } ] } ],
    "classes": [
    { "name": "Reseau", "attributes": [ { "name": "unite", "type": "String" } ], "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [
        { "name": "nom", "type": "String" },
        { "name": "tags", "type": "String", "upperBound": -1 },
        { "name": "altitude", "type": "Int" },
        { "name": "seuils", "type": "Float", "upperBound": -1 },
        { "name": "codes", "type": "Int", "upperBound": -1 },
        { "name": "options", "type": "Boolean", "upperBound": -1 },
        { "name": "niveaux", "type": "Niveau", "upperBound": -1 },
        { "name": "jours", "type": "Date", "upperBound": -1 },
        { "name": "portees", "type": "Float", "upperBound": -1, "unit": "m" } ] } ] } ] }"#;

/// The application on the stations `stations`, its `app.json` changed by `edit`.
fn files(stations: &Json, edit: impl FnOnce(&mut Json)) -> TempDir {
    let names = [
        "nom", "tags", "altitude", "seuils", "codes", "options", "niveaux", "jours", "portees",
    ];
    let mut labels: Vec<Json> = (names.iter())
        .map(|name| (format!("Station.{name}"), *name))
        .chain([
            ("Niveau.JAUNE".to_owned(), "Jaune"),
            ("Niveau.ORANGE".to_owned(), "Orange"),
        ])
        .map(|(element, text)| {
            json!({ "_type_": "ElementLabel", "element": element, "texts": [
                { "lang": "fr", "text": text }, { "lang": "en", "text": text } ] })
        })
        .collect();
    for (key, text) in [
        ("a", "a"),
        ("zero", "nul"),
        ("station", "{nom} ({tags})"),
        ("options", "{nom} ({options})"),
    ] {
        labels.push(json!({ "_type_": "TextLabel", "key": key, "texts": [
            { "lang": "fr", "text": text }, { "lang": "en", "text": text } ] }));
    }
    let action = |kind: &str| json!({ "_type_": kind, "id": kind, "label": "a" });
    let kinds = ["ExportCsv", "ExportJson", "ExportXml", "Delete"];
    let items = kinds.map(|kind| json!({ "_type_": "Item", "action": kind }));
    let mut app = json!({ "formatVersion": "0.73", "id": "r", "name": "R",
        "styles": {}, "icons": {}, "channels": [ { "id": "c" } ],
        "actions": { "items": kinds.map(action) },
        "labels": { "languages": [ { "code": "fr" }, { "code": "en" } ], "items": labels },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json", "target": "/" } ],
        "presentations": { "items": [ { "class": "Station", "label": { "text": "station" },
            "table": { "filter": true, "columnFilter": true } } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal", "children": [
            { "_type_": "View", "id": TABLE, "widget": { "_type_": "Table", "data": "/stations",
                "send": "c", "toolbar": items } },
            { "_type_": "View", "id": FORM, "widget": { "_type_": "Form", "class": "Station",
                "receive": ["c"], "banner": true } } ] } } });
    edit(&mut app);
    folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &json!({ "stations": stations }).to_string()),
    ])
}

fn open_with(stations: &Json, edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = files(stations, edit);
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.open_errors());
    (dir, state)
}

fn open(stations: &Json) -> (TempDir, AppState) {
    open_with(stations, |_| ())
}

fn station() -> Json {
    json!({ "nom": "Brest", "tags": ["cote", "vent"], "seuils": [1.5, 2.25], "codes": [0, 2],
            "options": [true, false], "niveaux": ["JAUNE", "ORANGE"],
            "jours": ["2026-01-12", "2026-06-30"], "portees": [1000, 2500] })
}

/// A station with 150 tags, the last one `phare`.
fn long_station() -> Json {
    let mut tags: Vec<String> = (0..149).map(|rank| format!("t{rank}")).collect();
    tags.push("phare".to_owned());
    json!({ "nom": "Ouessant", "tags": tags })
}

/// The position of the column `name`.
fn position(state: &AppState, name: &str) -> usize {
    let headers = headers(table_view(state, TABLE));
    let found = headers.iter().position(|header| header.starts_with(name));
    found.unwrap_or_else(|| panic!("no column {name}"))
}

/// The texts of the column `name`, from the first row shown to the last.
fn column(state: &AppState, name: &str) -> Vec<String> {
    let column = position(state, name);
    let table = table_view(state, TABLE);
    (0..table.row_count())
        .map(|row| match table.cell(row, column).value {
            Cell::Text(text) => text,
            Cell::Empty => String::new(),
            cell => panic!("{cell:?}"),
        })
        .collect()
}

fn send(state: &mut AppState, intent: TableIntent) {
    send_to_table(state, TABLE, intent);
}

fn select(state: &mut AppState, row: usize) {
    send(
        state,
        TableIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    );
}

/// Scenarios "Textes", "Décimaux en français" and "Littéraux", and the other types, in both
/// languages.
#[test]
fn texts_of_lists() {
    let (_dir, mut state) = open(&json!([station()]));
    for (name, french) in [
        ("tags", "cote, vent"),
        ("seuils", "1,5; 2,25"),
        ("codes", "0, 2"),
        ("options", "vrai, faux"),
        ("niveaux", "Jaune, Orange"),
        ("jours", "12/01/2026, 30/06/2026"),
    ] {
        assert_eq!(column(&state, name), [french]);
        let shown = &table_view(&state, TABLE).columns()[position(&state, name)];
        assert_eq!(shown.align(), Align::Left, "{name}");
    }
    run(&mut state, Intent::SetLanguage("en".into()));
    assert_eq!(column(&state, "seuils"), ["1.5; 2.25"]);
    assert_eq!(column(&state, "options"), ["true, false"]);
}

/// Scenario "Longue liste".
#[test]
fn long_list() {
    let (_dir, state) = open(&json!([long_station()]));
    let text = &column(&state, "tags")[0];
    assert!(text.ends_with(", t98, t99, …"), "{text}");
    assert_eq!(text.split(", ").count(), 101);
}

/// Scenario "Valeurs décrites" (`app-config`): the text of one value; the others keep theirs.
#[test]
fn described_value() {
    let (_dir, state) = open_with(&json!([station()]), |app| {
        app["presentations"]["items"][0]["features"] =
            json!([ { "path": "codes", "values": [ { "value": "0", "label": "zero" } ] } ]);
    });
    assert_eq!(column(&state, "codes"), ["nul, 2"]);
}

/// A unit imposed on a column, with its decimals: each value is converted.
#[test]
fn unit_of_a_list() {
    let (_dir, state) = open_with(&json!([station()]), |app| {
        app["presentations"]["items"][0]["table"] =
            json!({ "columns": [ { "path": "portees", "unit": "km", "decimals": 1 } ] });
    });
    assert_eq!(headers(table_view(&state, TABLE)), ["portees (km)"]);
    assert_eq!(column(&state, "portees"), ["1,0; 2,5"]);
}

/// Scenario "Attribut à plusieurs valeurs" (`table-view`): a column at its place in the model.
#[test]
fn deduced_columns() {
    let (_dir, state) = open_with(&json!([station()]), |app| {
        app["presentations"] = json!({});
    });
    let headers = headers(table_view(&state, TABLE));
    assert_eq!(headers[..4], ["nom", "tags", "altitude", "seuils"]);
}

fn named(nom: &str, values: Json) -> Json {
    let mut station = values;
    station["nom"] = json!(nom);
    station
}

/// Scenario "Tri", then in the other direction: a station without value stays last.
#[test]
fn sorted_by_a_list() {
    let (_dir, mut state) = open(&json!([
        named("deux", json!({ "seuils": [2] })),
        named("un-trois", json!({ "seuils": [1, 3] })),
        named("un", json!({ "seuils": [1] })),
        named("rien", json!({})),
    ]));
    let column_of_lists = position(&state, "seuils");
    let sort = |state: &mut AppState| {
        let intent = TableIntent::SortBy {
            column: column_of_lists,
            add: false,
        };
        send(state, intent);
    };
    sort(&mut state);
    assert_eq!(column(&state, "nom"), ["un", "un-trois", "deux", "rien"]);
    sort(&mut state);
    assert_eq!(column(&state, "nom"), ["deux", "un-trois", "un", "rien"]);
}

/// The literals in the order of the model, the texts without regard to their case.
#[test]
fn order_of_the_elements() {
    let (_dir, mut state) = open(&json!([
        named("b", json!({ "niveaux": ["ORANGE"], "tags": ["Éa"] })),
        named(
            "a",
            json!({ "niveaux": ["JAUNE", "ORANGE"], "tags": ["ez", "a"] })
        ),
    ]));
    for (name, expected) in [("niveaux", ["a", "b"]), ("tags", ["b", "a"])] {
        let column_of_lists = position(&state, name);
        let intent = TableIntent::SortBy {
            column: column_of_lists,
            add: false,
        };
        send(&mut state, intent);
        assert_eq!(column(&state, "nom"), expected, "{name}");
    }
}

/// Scenario "Filtre de texte", in the values that the cell does not show too.
#[test]
fn searched_by_the_text() {
    let (_dir, mut state) = open(&json!([station(), long_station()]));
    for (text, expected) in [
        ("phare", &["Ouessant"][..]),
        ("t12", &["Ouessant"]),
        ("vent", &["Brest"]),
        ("orange", &["Brest"]),
        ("absent", &[]),
    ] {
        send(&mut state, TableIntent::SetFilter(text.into()));
        assert_eq!(column(&state, "nom"), expected, "{text}");
    }
}

/// A station with 150 values of `name`: `value`, then `last`.
fn long_list_of(name: &str, value: Json, last: Json) -> Json {
    let mut values = vec![value; 149];
    values.push(last);
    named("Molène", json!({ name: values }))
}

/// Scenario "Filtre de texte": the booleans that the cell does not show have a text too.
#[test]
fn searched_by_a_boolean_left_out() {
    let (_dir, mut state) = open(&json!([long_list_of("options", json!(true), json!(false))]));
    send(&mut state, TableIntent::SetFilter("faux".into()));
    assert_eq!(column(&state, "nom"), ["Molène"]);
}

/// Scenario "Filtre de texte": the values that the cell does not show are searched in the unit
/// shown, when the data give theirs.
#[test]
fn searched_in_the_unit_shown() {
    let dir = files(&json!([]), |_| ());
    edit_json(&dir.path().join("m.model.json"), |model| {
        let station = &mut model["packages"][0]["classes"][1];
        let ranges = (station["attributes"]
            .as_array_mut()
            .expect("attributes")
            .iter_mut())
        .find(|attribute| attribute["name"] == "portees")
        .expect("portees");
        *ranges = json!({ "name": "portees", "type": "Float", "upperBound": -1,
            "unitFrom": { "of": "Reseau", "path": "unite" } });
    });
    edit_json(&dir.path().join("r.json"), |data| {
        *data = json!({ "unite": "K",
            "stations": [long_list_of("portees", json!(273.15), json!(293.15))] });
    });
    let mut state = open_dir(&dir);
    run(
        &mut state,
        Intent::SetUnit {
            quantity: "temperature".into(),
            unit: Some("degC".into()),
        },
    );
    for (text, expected) in [("20", &["Molène"][..]), ("293", &[])] {
        send(&mut state, TableIntent::SetFilter(text.into()));
        assert_eq!(column(&state, "nom"), expected, "{text}");
    }
}

/// Scenario "Filtre de texte", in a table of a form.
#[test]
fn searched_in_a_table_of_a_form() {
    let stations = json!([
        long_station(),
        long_list_of("options", json!(true), json!(false)),
        named("Brest", json!({ "options": [true] })),
    ]);
    let (_dir, mut state) = open_with(&stations, |app| {
        let field = json!({ "_type_": "Field", "path": "stations",
            "widget": { "_type_": "ContentTable" } });
        let presentations = app["presentations"]["items"].as_array_mut();
        (presentations.expect("presentations"))
            .push(json!({ "class": "Reseau", "form": { "elements": [field] } }));
        let views = &mut app["window"]["content"]["children"];
        views[0]["widget"] = json!({ "_type_": "Tree", "data": "/", "send": "c" });
        views[1]["widget"]["class"] = json!("Reseau");
    });
    let click = TreeIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    run(&mut state, Intent::tree(TABLE, click));
    for (text, expected) in [("phare", "Ouessant"), ("faux", "Molène")] {
        let cell = content_cell_of(&state, FORM);
        let intent = form(&state, FORM).filter_intent(&cell, text.into());
        run(&mut state, intent);
        let found: Vec<String> = (rows_of(&state, FORM).iter())
            .map(|row| row_values_of(&state, FORM, row)[0].1.clone())
            .collect();
        assert_eq!(found, [expected], "{text}");
    }
}

fn ask(state: &mut AppState, intent: FilterIntent) {
    send(state, TableIntent::Filter(intent));
}

fn open_filter(state: &mut AppState, name: &str) {
    let column = position(state, name);
    ask(state, FilterIntent::Toggle { column });
}

/// The values of the filter open, with their numbers of rows; empty for that of the absent ones.
fn proposed(state: &AppState) -> Vec<(String, usize)> {
    let filter = table_view(state, TABLE).open_filter().expect("open");
    let FilterContent::Values(values) = filter.content() else {
        panic!("bounds")
    };
    let choices = (0..values.count()).map(|place| values.value(place).expect("listed"));
    choices
        .map(|choice| (choice.label.unwrap_or_default(), choice.count))
        .collect()
}

/// Checks or unchecks the value of text `label` in the filter open.
fn keep(state: &mut AppState, label: &str, kept: bool) {
    let value = proposed(state).iter().position(|(text, _)| text == label);
    let value = value.unwrap_or_else(|| panic!("no value {label}"));
    ask(state, FilterIntent::Keep { value, kept });
}

fn tagged() -> Json {
    json!([
        named("a", json!({ "tags": ["cote", "vent", "cote"] })),
        named("b", json!({ "tags": ["vent"] })),
        named("c", json!({})),
    ])
}

/// Scenarios "Valeurs proposées", "Une seule valeur gardée" and "Valeur décochée": a value repeated
/// in a list counts once.
#[test]
fn filtered_by_values() {
    let (_dir, mut state) = open(&tagged());
    open_filter(&mut state, "tags");
    let value = |text: &str, count| (text.to_owned(), count);
    assert_eq!(
        proposed(&state),
        [value("cote", 1), value("vent", 2), value("", 1)]
    );
    keep(&mut state, "vent", false);
    assert_eq!(column(&state, "nom"), ["a", "c"]);
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    assert!(column(&state, "nom").is_empty());
    keep(&mut state, "cote", true);
    assert_eq!(column(&state, "nom"), ["a"]);
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    keep(&mut state, "", true);
    assert_eq!(column(&state, "nom"), ["c"]);
}

/// The filter of a list of literals and of booleans, by their labels; another one counts what it
/// leaves.
#[test]
fn filtered_by_labels() {
    let (_dir, mut state) = open(&json!([
        named(
            "a",
            json!({ "niveaux": ["JAUNE", "ORANGE"], "options": [true] })
        ),
        named(
            "b",
            json!({ "niveaux": ["ORANGE"], "options": [false, true] })
        ),
    ]));
    let value = |text: &str, count| (text.to_owned(), count);
    open_filter(&mut state, "niveaux");
    assert_eq!(proposed(&state), [value("Jaune", 1), value("Orange", 2)]);
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    keep(&mut state, "Jaune", true);
    open_filter(&mut state, "options");
    assert_eq!(proposed(&state), [value("vrai", 1)]);
}

/// The values kept come back with the session, as those of a single value.
#[test]
fn filter_of_the_session() {
    let dir = files(&tagged(), |_| ());
    let app = dir.path().join("app.json");
    let mut state = open_with_session(&app);
    open_filter(&mut state, "tags");
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    keep(&mut state, "cote", true);
    state.save_session();
    let state = open_with_session(&app);
    assert_eq!(column(&state, "nom"), ["a"]);
}

/// Scenarios "Bornes" and "Valeur entre les bornes".
#[test]
fn filtered_by_bounds() {
    let (_dir, mut state) = open(&json!([
        named("a", json!({ "seuils": [1, 10] })),
        named("b", json!({ "seuils": [1, 3] })),
    ]));
    open_filter(&mut state, "seuils");
    let mut kept = |from: &str, to: &str| {
        for (bound, text) in [(Bound::From, from), (Bound::To, to)] {
            let text = text.to_owned();
            ask(&mut state, FilterIntent::SetBound { bound, text });
        }
        column(&state, "nom")
    };
    assert_eq!(kept("5", "20"), ["a"]);
    assert!(kept("4", "6").is_empty());
    assert_eq!(kept("", "1"), ["a", "b"]);
}

/// What the action `kind` writes.
fn exported(stations: &Json, kind: &str) -> String {
    let (dir, mut state) = open(stations);
    run(&mut state, Intent::action(TABLE, kind));
    let file = dir.path().join("export");
    answer(&mut state, Some(&file));
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    fs::read_to_string(file).expect("the export")
}

/// Scenario "CSV": between quotation marks, for the separator that the cell holds.
#[test]
fn exported_to_csv() {
    let text = exported(&json!([station()]), "ExportCsv");
    let line = text.lines().nth(1).expect("a station");
    assert_eq!(
        line,
        "Brest;cote, vent;;\"1,5; 2,25\";0, 2;vrai, faux;Jaune, Orange;2026-01-12, 2026-06-30;\"1000; 2500\""
    );
}

/// Scenario "JSON": an array, of a single value too.
#[test]
fn exported_to_json() {
    let mut first = station();
    first["tags"] = json!(["cote"]);
    let text = exported(&json!([first]), "ExportJson");
    let written: Json = serde_json::from_str(&text).expect("JSON");
    first["portees"] = json!([1000.0, 2500.0]);
    assert_eq!(written, json!([first]));
}

/// Scenario "XML": an element per value.
#[test]
fn exported_to_xml() {
    let text = exported(&json!([station()]), "ExportXml");
    for expected in [
        "<tags>cote</tags>\n    <tags>vent</tags>",
        "<seuils>1.5</seuils>\n    <seuils>2.25</seuils>",
        "<niveaux>JAUNE</niveaux>\n    <niveaux>ORANGE</niveaux>",
        "<options>true</options>\n    <options>false</options>",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

/// Scenario "Longue liste" (`table-export`).
#[test]
fn long_list_exported() {
    for kind in ["ExportCsv", "ExportJson", "ExportXml"] {
        let text = exported(&json!([long_station()]), kind);
        assert!(text.contains("t120") && text.contains("phare"), "{kind}");
        assert!(!text.contains('…'), "{kind}");
    }
}

/// The field of label `label` of the form.
fn field<'a>(state: &'a AppState, label: &str) -> (FormRef<'a>, &'a FieldCell) {
    match cell_labelled(state, FORM, label) {
        (form, FormCell::Widget(field)) => (form, field),
        (_, cell) => panic!("{cell:?}"),
    }
}

fn text_of(state: &AppState, label: &str) -> String {
    let (form, field) = field(state, label);
    match form.value(field) {
        FieldValue::Text(text) => text,
        value => panic!("{value:?}"),
    }
}

/// Scenarios "Widget d'une liste de valeurs" and "Liste gardée par le formulaire", with the banner:
/// scenario "Colonne et libellé" (`app-config`).
#[test]
fn list_in_a_form() {
    let (_dir, mut state) = open(&json!([station()]));
    select(&mut state, 0);
    let banner = |state: &AppState| form(state, FORM).banner().and_then(|banner| banner.label);
    assert_eq!(banner(&state).as_deref(), Some("Brest (cote, vent)"));
    for (label, text) in [
        ("tags", "cote, vent"),
        ("seuils", "1,5; 2,25"),
        ("options", "vrai, faux"),
        ("niveaux", "Jaune, Orange"),
    ] {
        assert_eq!(text_of(&state, label), text);
        let (form, field) = field(&state, label);
        assert_eq!(field.kind(), FieldKind::TextField, "{label}");
        assert!(!form.field_editable(field), "{label}");
    }
    let (form, name) = field(&state, "nom");
    assert!(form.field_editable(name));
    let typed = form.type_intent(name, "Brest-Guipavas".into());
    let left = form.commit_intent(name);
    for intent in [typed, left, Intent::form(FORM, FormIntent::Apply)] {
        run(&mut state, intent);
    }
    assert_eq!(column(&state, "nom"), ["Brest-Guipavas"]);
    assert_eq!(column(&state, "tags"), ["cote, vent"]);
    assert_eq!(
        banner(&state).as_deref(),
        Some("Brest-Guipavas (cote, vent)")
    );
}

/// A field of a list can be typed by nobody: an intent on it changes nothing.
#[test]
fn list_not_typed() {
    let (_dir, mut state) = open(&json!([station()]));
    select(&mut state, 0);
    let (form, tags) = field(&state, "tags");
    let intents = [
        form.type_intent(tags, "pluie".into()),
        form.commit_intent(tags),
        Intent::form(FORM, FormIntent::Apply),
    ];
    for intent in intents {
        run(&mut state, intent);
    }
    assert_eq!(column(&state, "tags"), ["cote, vent"]);
    assert!(!state.is_modified());
}

/// The label of an object holds the texts of its booleans, in a dialog too.
#[test]
fn label_with_a_list_of_booleans() {
    let (_dir, mut state) = open_with(&json!([station()]), |app| {
        app["presentations"]["items"][0]["label"] = json!({ "text": "options" });
    });
    select(&mut state, 0);
    run(&mut state, Intent::action(TABLE, "Delete"));
    let lines = state.dialog().expect("a dialog").lines.join(" ");
    assert!(lines.contains("Brest (vrai, faux)"), "{lines}");
}
