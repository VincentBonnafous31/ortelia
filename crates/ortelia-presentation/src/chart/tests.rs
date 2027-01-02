//! Tests of the chart (specification `chart-view`), on a small network: sensors that hold
//! measurements, some of which are gaps.

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::{ChartIntent, ChartRef, ChartView, Interval, Plot, Reading};
use crate::layout::ViewContent;
use crate::state::ViewRef;
use crate::test_support::{
    click, folder, layout, open_dir, row_of, set_person, table_view, widget_of,
};
use crate::tree::selection_tests::click_tree;
use crate::{AppState, Intent};

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "r", "classes": [
    { "name": "Reseau", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [ { "name": "nom", "type": "String" } ],
      "references": [ { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Capteur", "attributes": [
        { "name": "nom", "type": "String" }, { "name": "unite", "type": "String" },
        { "name": "limite", "type": "Float" } ],
      "references": [ { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
    { "name": "Thermometre", "superClass": "Capteur", "attributes": [
        { "name": "maximum", "type": "Float", "unit": "degC" } ] },
    { "name": "Mesure", "abstract": true, "attributes": [
        { "name": "nom", "type": "String" }, { "name": "instant", "type": "DateTime" } ] },
    { "name": "Releve", "superClass": "Mesure", "attributes": [
        { "name": "valeur", "type": "Float", "unitFrom": { "of": "Capteur", "path": "unite" } },
        { "name": "jour", "type": "Date" },
        { "name": "qualite", "type": "String" },
        { "name": "altitude", "type": "Int", "unit": "m" } ] },
    { "name": "Lacune", "superClass": "Mesure", "attributes": [
        { "name": "fin", "type": "DateTime" } ] } ] } ] }"#;

pub(crate) const HOUR: f64 = 3600.0;

/// The instant `time` (`08:30`) of the day of the tests.
pub(crate) fn at(time: &str) -> f64 {
    let text = format!("2026-12-31T{time}:00Z");
    let instant: jiff::Timestamp = text.parse().expect("an instant");
    instant.as_second() as f64
}

/// A reading at `time`.
pub(crate) fn reading(time: &str, value: f64) -> Json {
    json!({ "_type_": "Releve", "nom": time, "instant": format!("2026-12-31T{time}:00Z"),
            "valeur": value })
}

/// A gap from `time` to `end`.
pub(crate) fn gap(time: &str, end: Option<&str>) -> Json {
    let mut gap = json!({ "_type_": "Lacune", "nom": time,
        "instant": format!("2026-12-31T{time}:00Z") });
    if let Some(end) = end {
        gap["fin"] = json!(format!("2026-12-31T{end}:00Z"));
    }
    gap
}

pub(crate) fn sensor(name: &str, unit: &str, measurements: &[Json]) -> Json {
    json!({ "nom": name, "unite": unit, "mesures": measurements })
}

/// The network of the station `S1`, which has `sensors`, opened: the tree `arbre`, unfolded,
/// which sends on `c`; the chart `courbe` of the measurements of the sensor received, and the
/// table `mesures` of the same ones; and the application changed by `edit`.
pub(crate) fn open_with(sensors: &[Json], edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let by_name = |class: &str| json!({ "class": class, "label": { "path": "nom" } });
    let label = |element: &str, text: &str| {
        json!({ "_type_": "ElementLabel", "element": element,
                "texts": [ { "lang": "fr", "text": text } ] })
    };
    let mut app = json!({ "formatVersion": "0.73", "id": "r", "name": "R",
        "styles": {}, "icons": {}, "actions": {}, "channels": [ { "id": "c" } ],
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            label("Releve.valeur", "Valeur"), label("Releve.altitude", "Altitude") ] },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json",
            "target": "/" } ],
        "presentations": { "items": [
            by_name("Station"), by_name("Capteur"), by_name("Mesure") ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 3, "send": "c" } },
                { "_type_": "View", "id": "courbe", "widget": { "_type_": "Chart",
                    "from": "Capteur", "data": "/mesures",
                    "series": [ { "class": "Releve", "x": "instant", "y": "valeur" } ],
                    "gaps": [ { "class": "Lacune", "start": "instant", "end": "fin" } ],
                    "receive": ["c"] } },
                { "_type_": "View", "id": "mesures", "widget": { "_type_": "Table",
                    "from": "Capteur", "data": "/mesures", "send": "c", "receive": ["c"] } }
            ] } } });
    edit(&mut app);
    let data = json!({ "stations": [ { "nom": "S1", "capteurs": sensors } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("m.model.json", MODEL),
        ("r.json", &data.to_string()),
    ]);
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.dialog());
    (dir, state)
}

/// The chart of one sensor `T1` in `degC` that has `measurements`, selected.
fn chart_of(measurements: &[Json]) -> (TempDir, AppState) {
    let (dir, mut state) = open_with(&[sensor("T1", "degC", measurements)], |_| ());
    choose(&mut state, "T1");
    (dir, state)
}

/// Clicks on the row `label` of the tree.
pub(crate) fn choose(state: &mut AppState, label: &str) {
    click_tree(state, label, false, false);
}

pub(crate) fn chart(state: &AppState) -> ChartRef<'_> {
    match state.view("courbe") {
        Some(ViewRef::Chart(chart)) => chart,
        _ => panic!("no chart"),
    }
}

/// The widget of the chart.
pub(crate) fn widget(state: &AppState) -> &ChartView {
    let app = state.app.as_ref().expect("the application");
    match &app.layout.view("courbe").expect("the view").content {
        ViewContent::Chart(chart) => chart,
        _ => panic!("no chart"),
    }
}

/// What a chart of 800 by 400 points draws.
pub(crate) fn plot(state: &AppState) -> Plot {
    chart(state).plot(800.0, 400.0).expect("measurements")
}

pub(crate) fn send(state: &mut AppState, intent: ChartIntent) {
    state.dispatch(Intent::chart("courbe", intent));
    state.prepare();
}

/// The hours and the values of the points of each run, those alone included.
pub(crate) fn runs(state: &AppState) -> Vec<Vec<(f64, f64)>> {
    let curve = &widget(state).curve;
    (curve.runs.iter())
        .map(|run| {
            (curve.points[run.clone()].iter())
                .map(|point| ((point.time - at("00:00")) / HOUR, point.value))
                .collect()
        })
        .collect()
}

/// The bounds of the period shown, in hours of the day, without the margins of the axis.
pub(crate) fn period(state: &AppState) -> (f64, f64) {
    let chart = widget(state);
    let shown = chart.shown().expect("measurements");
    let hour = |time| (time - at("00:00")) / HOUR;
    (hour(shown.from), hour(shown.to))
}

/// Sets the attribute `name` of the measurement `measurement`, called by its name.
pub(crate) fn set(state: &mut AppState, measurement: &str, name: &str, value: Value<'_>) {
    let row = row_of(state, "mesures", measurement);
    let obj = table_view(state, "mesures")
        .object(row)
        .expect("the measurement");
    let context = &mut state.app.as_mut().expect("the application").context;
    set_person(context, obj, name, value);
    state.prepare();
}

// --- The points ---

/// Scenario "Mesures dans le désordre".
#[test]
fn points_in_the_order_of_time() {
    let (_dir, state) = chart_of(&[
        reading("10:00", 3.0),
        reading("08:00", 1.0),
        reading("09:00", 2.0),
    ]);
    assert_eq!(runs(&state), [[(8.0, 1.0), (9.0, 2.0), (10.0, 3.0)]]);
    let drawn = plot(&state);
    let expected = [("08:00", 1.0), ("09:00", 2.0), ("10:00", 3.0)];
    let expected = expected.map(|(time, value)| [at(time), value]);
    assert_eq!(drawn.lines, [expected]);
    assert_eq!(drawn.markers, expected);
    assert!(drawn.gaps.is_empty());
}

/// Scenario "Relevé sans instant".
#[test]
fn reading_without_instant() {
    let mut without = reading("09:00", 2.0);
    without
        .as_object_mut()
        .expect("an object")
        .remove("instant");
    let (_dir, state) = chart_of(&[reading("08:00", 1.0), without, reading("10:00", 3.0)]);
    assert_eq!(runs(&state), [[(8.0, 1.0), (10.0, 3.0)]]);
}

/// Scenario "Lacune entre deux relevés".
#[test]
fn gap_between_two_readings() {
    let (_dir, state) = chart_of(&[
        reading("08:00", 1.0),
        reading("09:00", 2.0),
        gap("09:30", Some("11:30")),
        reading("12:00", 3.0),
        reading("13:00", 4.0),
    ]);
    let expected = [[(8.0, 1.0), (9.0, 2.0)], [(12.0, 3.0), (13.0, 4.0)]];
    assert_eq!(runs(&state), expected);
    let drawn = plot(&state);
    assert_eq!(drawn.lines.len(), 2);
    assert_eq!(drawn.gaps, [Interval::new(at("09:30"), at("11:30"))]);
}

/// Scenario "Valeur absente": two measurements that no line joins remain visible.
#[test]
fn reading_without_value() {
    let mut without = reading("09:00", 2.0);
    without.as_object_mut().expect("an object").remove("valeur");
    let (_dir, state) = chart_of(&[reading("08:00", 1.0), without, reading("10:00", 3.0)]);
    assert_eq!(runs(&state), [[(8.0, 1.0)], [(10.0, 3.0)]]);
    // Without room for the markers, those alone remain.
    for width in [800.0, 20.0] {
        let drawn = chart(&state).plot(width, 400.0).expect("measurements");
        assert!(drawn.lines.is_empty() && drawn.gaps.is_empty());
        assert_eq!(drawn.markers, [[at("08:00"), 1.0], [at("10:00"), 3.0]]);
    }
}

/// Scenario "Lacune sans fin"; an end before the beginning is none.
#[test]
fn gap_without_end() {
    for end in [None, Some("09:00")] {
        let gap = gap("09:30", end);
        let (_dir, state) = chart_of(&[reading("08:00", 1.0), gap, reading("10:00", 3.0)]);
        assert_eq!(runs(&state), [[(8.0, 1.0)], [(10.0, 3.0)]]);
        assert!(plot(&state).gaps.is_empty());
    }
}

/// A gap that begins at the instant of a reading cuts the curve after it; before the first
/// reading, or after the last one, it cuts nothing, but its band is in the period.
#[test]
fn gap_at_the_instant_of_a_reading() {
    let (_dir, state) = chart_of(&[
        gap("06:00", Some("07:00")),
        reading("08:00", 1.0),
        gap("08:00", Some("09:00")),
        reading("09:00", 2.0),
        reading("10:00", 3.0),
        gap("10:00", Some("12:00")),
    ]);
    assert_eq!(
        runs(&state),
        [vec![(8.0, 1.0)], vec![(9.0, 2.0), (10.0, 3.0)]]
    );
    assert_eq!(period(&state), (6.0, 12.0));
}

/// Dates, and integers whose unit is that of the model.
#[test]
fn days_and_integers() {
    let day = |day: &str, altitude: i64| json!({ "_type_": "Releve", "nom": day, "jour": day, "altitude": altitude });
    let days = [day("2026-12-31", 1200), day("2026-12-29", 1000)];
    let (_dir, mut state) = open_with(&[sensor("T1", "degC", &days)], |app| {
        let chart = widget_of(app, "courbe");
        chart.as_object_mut().expect("a widget").remove("gaps");
        chart["series"] = json!([ { "class": "Releve", "x": "jour", "y": "altitude" } ]);
    });
    choose(&mut state, "T1");
    assert_eq!(runs(&state), [[(-48.0, 1000.0), (0.0, 1200.0)]]);
    let chart = chart(&state);
    assert_eq!(chart.title(), "Altitude (m)");
    assert_eq!(chart.period(), "29/12/2026 – 31/12/2026");
    let texts: Vec<String> = (plot(&state).time_ticks.into_iter())
        .map(|tick| tick.text)
        .collect();
    assert_eq!(texts, ["29 déc.", "30 déc.", "31 déc."]);
    let Reading { value, time, .. } = chart.reading(at("00:00")).expect("a measurement");
    assert_eq!((value.as_str(), time.as_str()), ("1200 m", "31/12/2026"));
}

// --- The object received ---

fn two_sensors() -> [Json; 2] {
    [
        sensor(
            "T1",
            "degC",
            &[reading("08:00", 1.0), reading("18:00", 2.0)],
        ),
        sensor(
            "T2",
            "degC",
            &[reading("10:00", 5.0), reading("11:00", 6.0)],
        ),
    ]
}

/// Scenarios "Capteur cliqué", "Mesure cliquée" and "Station cliquée".
#[test]
fn chart_of_the_object_received() {
    let (_dir, mut state) = open_with(&two_sensors(), |_| ());
    assert!(chart(&state).is_empty());
    let first = [[(8.0, 1.0), (18.0, 2.0)]];
    let second = [[(10.0, 5.0), (11.0, 6.0)]];
    choose(&mut state, "T1");
    assert_eq!(runs(&state), first);
    choose(&mut state, "T2");
    assert_eq!(runs(&state), second);
    click(&mut state, "mesures", "11:00");
    assert_eq!(runs(&state), second);
    choose(&mut state, "S1");
    assert!(chart(&state).is_empty());
}

/// Scenario "Autre capteur": the period goes with the sensor, and stays with it.
#[test]
fn period_of_another_sensor() {
    let (_dir, mut state) = open_with(&two_sensors(), |_| ());
    choose(&mut state, "T1");
    let zoom = ChartIntent::Zoom {
        around: at("13:00"),
        factor: 2.0,
    };
    send(&mut state, zoom);
    assert_eq!(period(&state), (10.5, 15.5));
    click(&mut state, "mesures", "18:00");
    assert_eq!(period(&state), (10.5, 15.5));
    choose(&mut state, "T2");
    assert_eq!(period(&state), (10.0, 11.0));
}

/// A stack of tabs that follows the selection shows the chart of the object received.
#[test]
fn chart_in_a_tab() {
    let (_dir, mut state) = open_with(&two_sensors(), |app| {
        let children = app["window"]["content"]["children"].as_array_mut();
        let children = children.expect("the views");
        let chart = children.remove(1);
        let stations = json!({ "_type_": "View", "id": "stations", "widget": {
            "_type_": "Table", "data": "/stations", "receive": ["c"] } });
        children.push(
            json!({ "_type_": "TabStack", "id": "pile", "followSelection": true,
            "children": [ stations, chart ] }),
        );
    });
    let current = |state: &AppState| {
        let stack = layout(state).tab_stack("pile").expect("the stack");
        stack.children()[stack.current()].id().to_owned()
    };
    assert_eq!(current(&state), "stations");
    // Hidden, it computes nothing.
    assert_eq!(widget(&state).computations, 0);
    choose(&mut state, "T1");
    assert_eq!(current(&state), "courbe");
    assert_eq!(runs(&state).len(), 1);
    choose(&mut state, "S1");
    assert_eq!(current(&state), "stations");
}

// --- The document ---

/// Scenarios "Valeur changée" and "Image sans changement".
#[test]
fn value_changed() {
    let (_dir, mut state) = chart_of(&[reading("08:00", 1.0), reading("09:00", 2.0)]);
    let computations = widget(&state).computations;
    state.prepare();
    state.prepare();
    assert_eq!(widget(&state).computations, computations);
    set(&mut state, "09:00", "valeur", Value::Float(7.5));
    assert_eq!(runs(&state), [[(8.0, 1.0), (9.0, 7.5)]]);
    assert_eq!(widget(&state).computations, computations + 1);
    // A value that a file cannot hold is none.
    set(&mut state, "09:00", "valeur", Value::Float(f64::NAN));
    assert_eq!(runs(&state), [[(8.0, 1.0)]]);
}

// --- The units ---

/// Scenario "Unité lue dans le capteur"; without unit, or without measurement, the label alone.
#[test]
fn unit_of_the_sensor() {
    let sensors = [
        sensor("T1", "degC", &[reading("08:00", 20.0)]),
        sensor("V1", "m/s", &[reading("08:00", 20.0)]),
        sensor("N1", "", &[reading("08:00", 20.0)]),
        sensor("V2", "m/s", &[]),
    ];
    let (_dir, mut state) = open_with(&sensors, |_| ());
    let titles = [
        ("T1", "Valeur (°C)"),
        ("V1", "Valeur (m/s)"),
        ("N1", "Valeur"),
        ("V2", "Valeur"),
    ];
    for (sensor, title) in titles {
        choose(&mut state, sensor);
        assert_eq!(chart(&state).title(), title, "{sensor}");
    }
}

/// Scenario "Unité choisie dans le menu".
#[test]
fn unit_chosen() {
    let (_dir, mut state) = chart_of(&[reading("08:00", 20.0), reading("09:00", 21.0)]);
    state.dispatch(Intent::SetUnit {
        quantity: "temperature".into(),
        unit: Some("K".into()),
    });
    state.prepare();
    let [run] = &runs(&state)[..] else {
        panic!("one run");
    };
    assert!((run[0].1 - 293.15).abs() < 1e-9 && (run[1].1 - 294.15).abs() < 1e-9);
    assert_eq!(chart(&state).title(), "Valeur (K)");
    let reading = chart(&state).reading(at("08:00")).expect("a measurement");
    assert_eq!(reading.value, "293,15 K");
}

// --- The period ---

/// Ten hours: a reading each hour from 8:00 to 18:00, their values from 0 to 10.
fn ten_hours() -> Vec<Json> {
    (8..=18)
        .map(|hour| reading(&format!("{hour:02}:00"), f64::from(hour - 8)))
        .collect()
}

/// Scenarios "Molette", "Réduction au-delà de tout" and "Déplacement jusqu'au bord".
#[test]
fn zoom_and_move() {
    let (_dir, mut state) = chart_of(&ten_hours());
    assert_eq!(period(&state), (8.0, 18.0));
    let zoom = |around: &str, factor: f64| ChartIntent::Zoom {
        around: at(around),
        factor,
    };
    send(&mut state, zoom("13:00", 2.0));
    assert_eq!(period(&state), (10.5, 15.5));
    assert_eq!(
        chart(&state).period(),
        "31/12/2026 10:30:00 – 31/12/2026 15:30:00"
    );
    // The instant under the pointer keeps its place.
    send(&mut state, zoom("10:30", 5.0));
    assert_eq!(period(&state), (10.5, 11.5));
    send(&mut state, ChartIntent::Move { by: -100.0 * HOUR });
    assert_eq!(period(&state), (8.0, 9.0));
    send(&mut state, ChartIntent::Move { by: 2.0 * HOUR });
    assert_eq!(period(&state), (10.0, 11.0));
    send(&mut state, ChartIntent::Move { by: 100.0 * HOUR });
    assert_eq!(period(&state), (17.0, 18.0));
    send(&mut state, zoom("17:00", 0.01));
    assert_eq!(period(&state), (8.0, 18.0));
    send(&mut state, zoom("13:00", 0.5));
    assert_eq!(period(&state), (8.0, 18.0));
    send(&mut state, zoom("13:00", 4.0));
    send(&mut state, ChartIntent::ShowAll);
    assert_eq!(period(&state), (8.0, 18.0));
}

/// The period lasts one second at least, and wrong intents change nothing.
#[test]
fn bounds_of_the_zoom() {
    let (_dir, mut state) = chart_of(&ten_hours());
    for factor in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        let around = at("13:00");
        send(&mut state, ChartIntent::Zoom { around, factor });
        let shown = period(&state);
        assert!(
            shown.0 >= 8.0 && shown.1 <= 18.0 && shown.0 < shown.1,
            "{factor}"
        );
        send(&mut state, ChartIntent::ShowAll);
    }
    send(&mut state, ChartIntent::Move { by: f64::NAN });
    assert_eq!(period(&state), (8.0, 18.0));
    let zoom = ChartIntent::Zoom {
        around: at("13:00"),
        factor: 1e9,
    };
    send(&mut state, zoom);
    let (from, to) = period(&state);
    assert!(((to - from) * HOUR - 1.0).abs() < 1e-3, "{from} {to}");
    // Without measurement, nothing to zoom.
    choose(&mut state, "S1");
    send(&mut state, zoom);
    assert!(chart(&state).is_empty());
}

/// The measurements removed take the period with them.
#[test]
fn period_within_the_measurements_left() {
    let (_dir, mut state) = chart_of(&ten_hours());
    send(
        &mut state,
        ChartIntent::Zoom {
            around: at("18:00"),
            factor: 5.0,
        },
    );
    assert_eq!(period(&state), (16.0, 18.0));
    for hour in ["15:00", "16:00", "17:00", "18:00"] {
        set(&mut state, hour, "instant", Value::Unset);
    }
    assert_eq!(period(&state), (12.0, 14.0));
}

/// One measurement: a period of a second around it, told as an instant.
#[test]
fn single_measurement() {
    let (_dir, state) = chart_of(&[reading("08:00", 0.0)]);
    assert_eq!(chart(&state).period(), "31/12/2026 08:00:00");
    let drawn = plot(&state);
    assert_eq!(drawn.markers, [[at("08:00"), 0.0]]);
    assert!(drawn.time.from < at("08:00") && at("08:00") < drawn.time.to);
    assert_eq!((drawn.values.from, drawn.values.to), (-1.0, 1.0));
}

// --- The axes ---

/// Scenario "Pic hors de la période": the ends of the lines that leave the period count.
#[test]
fn values_of_the_period() {
    let mut readings = ten_hours();
    readings[0] = reading("08:00", 100.0);
    let (_dir, mut state) = chart_of(&readings);
    assert!(plot(&state).values.to > 100.0);
    send(
        &mut state,
        ChartIntent::Zoom {
            around: at("18:00"),
            factor: 2.0,
        },
    );
    let values = plot(&state).values;
    assert!(values.from < 5.0 && values.from > 3.0, "{values:?}");
    assert!(values.to > 10.0 && values.to < 12.0, "{values:?}");
    // Between two readings, the line that crosses the period.
    let (_dir, mut state) = chart_of(&[reading("08:00", 0.0), reading("18:00", 10.0)]);
    send(
        &mut state,
        ChartIntent::Zoom {
            around: at("13:00"),
            factor: 10.0,
        },
    );
    let drawn = plot(&state);
    assert_eq!(drawn.lines, [[[at("08:00"), 0.0], [at("18:00"), 10.0]]]);
    assert!(drawn.markers.is_empty());
    assert!(
        drawn.values.from > 4.0 && drawn.values.to < 6.0,
        "{drawn:?}"
    );
}

/// Scenario "Valeurs égales".
#[test]
fn equal_values() {
    let (_dir, state) = chart_of(&[reading("08:00", 20.0), reading("09:00", 20.0)]);
    let values = plot(&state).values;
    assert_eq!((values.from, values.to), (19.0, 21.0));
}

/// The graduations of a chart: round hours, and values in the order of the axis.
#[test]
fn graduations() {
    let (_dir, state) = chart_of(&ten_hours());
    let drawn = plot(&state);
    let texts = |ticks: &[super::Tick]| -> Vec<String> {
        ticks.iter().map(|tick| tick.text.clone()).collect()
    };
    assert_eq!(
        texts(&drawn.time_ticks),
        ["09:00", "12:00", "15:00", "18:00"]
    );
    assert_eq!(texts(&drawn.value_ticks), ["0", "2", "4", "6", "8", "10"]);
}

// --- The measurement under the pointer ---

/// Scenarios "Entre deux mesures" and "Sur une lacune".
#[test]
fn measurement_under_the_pointer() {
    let (_dir, state) = chart_of(&[
        reading("08:00", 10.0),
        reading("09:00", 12.3),
        gap("09:30", Some("11:30")),
        reading("12:00", 11.0),
    ]);
    let chart = chart(&state);
    let measurement = |time: &str, value: f64, text: &str| {
        Some(Reading {
            at: Some([at(time), value]),
            color: None,
            value: text.into(),
            time: format!("31/12/2026 {time}:00"),
        })
    };
    assert_eq!(
        chart.reading(at("08:40")),
        measurement("09:00", 12.3, "12,3 °C")
    );
    assert_eq!(
        chart.reading(at("08:10")),
        measurement("08:00", 10.0, "10 °C")
    );
    assert_eq!(
        chart.reading(at("03:00")),
        measurement("08:00", 10.0, "10 °C")
    );
    assert_eq!(
        chart.reading(at("23:00")),
        measurement("12:00", 11.0, "11 °C")
    );
    let gap = Reading {
        at: None,
        color: None,
        value: "Aucune valeur".into(),
        time: "31/12/2026 09:30:00 – 31/12/2026 11:30:00".into(),
    };
    assert_eq!(chart.reading(at("10:00")), Some(gap));
}

/// Only the measurements of the period are told.
#[test]
fn nothing_under_the_pointer() {
    let (_dir, mut state) = chart_of(&[reading("08:00", 0.0), reading("18:00", 10.0)]);
    send(
        &mut state,
        ChartIntent::Zoom {
            around: at("13:00"),
            factor: 10.0,
        },
    );
    assert_eq!(chart(&state).reading(at("13:00")), None);
}

// --- Without measurement, and many ---

/// Scenario "Capteur sans mesure".
#[test]
fn no_measurement() {
    let (_dir, state) = chart_of(&[gap("08:00", Some("09:00"))]);
    let chart = chart(&state);
    assert!(chart.is_empty());
    assert_eq!(chart.no_value(), "Aucune valeur");
    assert_eq!(chart.plot(800.0, 400.0), None);
    assert_eq!(chart.reading(at("08:30")).map(|_| ()), Some(()));
    assert_eq!(chart.period(), "");
}

/// Scenario "Nom lu".
#[test]
fn accessible_name() {
    let (_dir, mut state) = chart_of(&ten_hours());
    let all = "Valeur (°C), 31/12/2026 08:00:00 – 31/12/2026 18:00:00, 11 valeurs";
    assert_eq!(chart(&state).name(), all);
    send(
        &mut state,
        ChartIntent::Zoom {
            around: at("08:00"),
            factor: 20.0,
        },
    );
    let one = "Valeur (°C), 31/12/2026 08:00:00 – 31/12/2026 08:30:00, 1 valeur";
    assert_eq!(chart(&state).name(), one);
}

/// Scenario "Période courte": only the measurements of the period and one on each side are drawn.
#[test]
fn points_of_a_short_period() {
    let readings: Vec<Json> = (0..2000)
        .map(|rank| {
            let minutes = format!("{:02}:{:02}", rank / 60 % 24, rank % 60);
            let mut reading = reading(&minutes, f64::from(rank % 7));
            reading["instant"] =
                json!(format!("2026-12-{:02}T{minutes}:00Z", 1 + rank / (24 * 60)));
            reading
        })
        .collect();
    let (_dir, mut state) = chart_of(&readings);
    assert!(plot(&state).markers.is_empty());
    let around = at("12:00") - 30.0 * 24.0 * HOUR;
    let factor = 1999.0 / 9.5;
    send(&mut state, ChartIntent::Zoom { around, factor });
    let drawn = plot(&state);
    assert_eq!(drawn.lines.len(), 1);
    assert!(
        (10..=12).contains(&drawn.lines[0].len()),
        "{}",
        drawn.lines[0].len()
    );
    assert!(
        (9..=10).contains(&drawn.markers.len()),
        "{}",
        drawn.markers.len()
    );
}
