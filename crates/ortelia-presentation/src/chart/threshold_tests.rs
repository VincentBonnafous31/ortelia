//! Tests of the thresholds of a chart and of the colours of its points (specification
//! `chart-view`), on the network of its other tests.

use ortelia_config::Color;
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::tests::{at, chart, choose, open_with, plot, reading, send, sensor, set};
use super::{ChartIntent, Interval};
use crate::test_support::{row_of, set_person, table_view, widget_of};
use crate::{AppState, Intent};

const FROST: Color = Color([0x2f, 0x7f, 0xd6]);
const DOUBTFUL: Color = Color([0xe0, 0x70, 0x20]);
const WRONG: Color = Color([0xd0, 0x30, 0x30]);

/// A thermometer in `degC`, whose maximum is `maximum`.
fn thermometer(name: &str, maximum: Option<f64>, values: &[f64]) -> Json {
    let mut sensor = sensor(name, "degC", &hourly(values));
    sensor["_type_"] = json!("Thermometre");
    if let Some(maximum) = maximum {
        sensor["maximum"] = json!(maximum);
    }
    sensor
}

/// A reading each hour from 8:00.
fn hourly(values: &[f64]) -> Vec<Json> {
    (values.iter().zip(8..))
        .map(|(&value, hour)| reading(&format!("{hour:02}:00"), value))
        .collect()
}

/// A reading of quality `quality`.
fn judged(time: &str, value: f64, quality: &str) -> Json {
    let mut reading = reading(time, value);
    reading["qualite"] = json!(quality);
    reading
}

fn fixed(value: f64, unit: &str) -> Json {
    json!({ "_type_": "FixedThreshold", "label": "gel", "value": value, "unit": unit })
}

fn maximum() -> Json {
    json!({ "_type_": "AttributeThreshold", "of": "Thermometre", "path": "maximum" })
}

/// The rule that gives `style` to the readings of quality `quality`.
fn rule(quality: &str, style: &str) -> Json {
    json!({ "style": style, "when": { "_type_": "Compare", "path": "qualite", "op": "EQ",
        "value": quality } })
}

/// The chart of the first of `sensors`, with `thresholds`, and the section `style` in its series.
fn open(sensors: &[Json], thresholds: Json, style: Json) -> (TempDir, AppState) {
    let (dir, mut state) = open_with(sensors, |app| {
        let labels = app["labels"]["items"].as_array_mut().expect("the labels");
        let text = |text: &str| json!([ { "lang": "fr", "text": text } ]);
        labels.push(json!({ "_type_": "TextLabel", "key": "gel", "texts": text("Gel") }));
        labels.push(
            json!({ "_type_": "ElementLabel", "element": "Thermometre.maximum",
            "texts": text("Maximum") }),
        );
        let limit = "Capteur.limite";
        labels.push(json!({ "_type_": "ElementLabel", "element": limit, "texts": text("Limite") }));
        app["styles"] = json!({ "items": [
            { "name": "gel", "color": "#2f7fd6" }, { "name": "gras", "bold": true },
            { "name": "douteux", "color": "#e07020" },
            { "name": "faux", "backgroundColor": "#d03030" } ] });
        let chart = widget_of(app, "courbe");
        chart["thresholds"] = thresholds;
        if !style.is_null() {
            chart["series"][0]["style"] = style;
        }
    });
    let first = sensors[0]["nom"].as_str().expect("a name");
    choose(&mut state, first);
    (dir, state)
}

/// The chart of a thermometer of maximum 12, with these thresholds.
fn chart_of(values: &[f64], thresholds: Json) -> (TempDir, AppState) {
    open(
        &[thermometer("T1", Some(12.0), values)],
        thresholds,
        Json::Null,
    )
}

/// The levels of the lines drawn.
fn levels(state: &AppState) -> Vec<f64> {
    let lines = plot(state).thresholds;
    lines.iter().map(|line| line.value).collect()
}

fn texts(state: &AppState) -> Vec<String> {
    let lines = plot(state).thresholds;
    lines.into_iter().map(|line| line.text).collect()
}

fn set_unit(state: &mut AppState, unit: &str) {
    state.dispatch(Intent::SetUnit {
        quantity: "temperature".into(),
        unit: Some(unit.into()),
    });
    state.prepare();
}

// --- The levels ---

/// Scenarios "Seuil fixe" and "Texte d'un seuil fixe", and the colour of its style.
#[test]
fn fixed_threshold() {
    let mut frost = fixed(0.0, "degC");
    frost["style"] = json!("gel");
    let (_dir, state) = chart_of(&[-2.0, 10.0], json!([frost, fixed(5.0, "degC")]));
    assert_eq!(levels(&state), [0.0, 5.0]);
    assert_eq!(texts(&state), ["Gel 0 °C", "Gel 5 °C"]);
    let colors: Vec<_> = (plot(&state).thresholds.iter())
        .map(|line| line.color)
        .collect();
    assert_eq!(colors, [Some(FROST), None]);
}

/// Scenarios "Limite de chaque capteur", "Limite changée", "Texte d'un attribut" and "Attribut sans
/// valeur".
#[test]
fn threshold_of_each_sensor() {
    let values = [5.0, 10.0];
    let sensors = [
        thermometer("T1", Some(12.5), &values),
        thermometer("T2", Some(11.0), &values),
        thermometer("T3", None, &values),
        sensor("S4", "degC", &hourly(&values)),
    ];
    let (_dir, mut state) = open(&sensors, json!([maximum()]), Json::Null);
    assert_eq!(levels(&state), [12.5]);
    assert_eq!(texts(&state), ["Maximum 12,5 °C"]);
    for (name, expected) in [("T2", vec![11.0]), ("T3", vec![]), ("S4", vec![])] {
        choose(&mut state, name);
        assert_eq!(levels(&state), expected, "{name}");
    }

    choose(&mut state, "T1");
    let row = row_of(&state, "mesures", "08:00");
    let measured = (table_view(&state, "mesures").object(row)).expect("the measurement");
    let context = &mut state.app.as_mut().expect("the application").context;
    let (sensor, _) = (context.document().store())
        .container(measured)
        .expect("the sensor");
    set_person(context, sensor, "maximum", Value::Float(11.5));
    state.prepare();
    assert_eq!(levels(&state), [11.5]);
}

/// Scenarios "Autre grandeur", "Seuil dans une autre unité que les mesures" and "Unité choisie dans
/// le menu".
#[test]
fn units_of_the_thresholds() {
    let wind = sensor("V1", "m/s", &hourly(&[-2.0, 10.0]));
    let (_dir, state) = open(&[wind], json!([fixed(0.0, "degC")]), Json::Null);
    assert_eq!(levels(&state), [0.0; 0]);

    let (_dir, mut state) = chart_of(&[-2.0, 10.0], json!([fixed(280.0, "K"), maximum()]));
    assert!((levels(&state)[0] - 6.85).abs() < 1e-9);
    assert_eq!(texts(&state), ["Gel 6,85 °C", "Maximum 12 °C"]);
    set_unit(&mut state, "K");
    let [converted, own] = levels(&state)[..] else {
        panic!("two lines");
    };
    assert!((converted - 280.0).abs() < 1e-9 && (own - 285.15).abs() < 1e-9);
    assert_eq!(texts(&state), ["Gel 280 K", "Maximum 285,15 K"]);
}

/// Scenario "Seuil converti": written with as many digits as a converted cell of a table.
#[test]
fn digits_of_a_converted_threshold() {
    let (_dir, mut state) = chart_of(&[30.0, 40.0], json!([fixed(100.0, "degF")]));
    assert_eq!(texts(&state), ["Gel 37,7778 °C"]);
    // The line itself is not rounded.
    assert!((levels(&state)[0] - 340.0 / 9.0).abs() < 1e-9);
    set_unit(&mut state, "degF");
    assert_eq!(texts(&state), ["Gel 100 °F"]);
}

/// A threshold without unit is in that of the measurements, even if they have none: those that have
/// one are then not drawn.
#[test]
fn threshold_without_unit() {
    let limited = |name: &str, unit: &str| {
        let mut sensor = sensor(name, unit, &hourly(&[-2.0, 10.0]));
        sensor["limite"] = json!(8.0);
        sensor
    };
    let sensors = [limited("N1", ""), limited("V1", "m/s")];
    let limit = json!({ "_type_": "AttributeThreshold", "of": "Capteur", "path": "limite" });
    let (_dir, mut state) = open(&sensors, json!([fixed(0.0, "degC"), limit]), Json::Null);
    assert_eq!(texts(&state), ["Limite 8"]);
    choose(&mut state, "V1");
    assert_eq!(texts(&state), ["Limite 8 m/s"]);
}

/// Without measurement, there is nothing to draw.
#[test]
fn thresholds_without_measurement() {
    let (_dir, state) = chart_of(&[], json!([fixed(0.0, "degC"), maximum()]));
    assert!(chart(&state).plot(800.0, 400.0).is_none());
}

// --- The axis ---

fn axis(state: &AppState) -> Interval {
    plot(state).values
}

/// Scenarios "Seuil proche", "Seuil lointain", "Deux seuils" and "Valeurs égales".
#[test]
fn axis_and_thresholds() {
    let frost = |value: f64| fixed(value, "degC");
    let alone = |values: &[f64]| axis(&chart_of(values, json!([])).1);

    let (_dir, near) = chart_of(&[3.0, 15.0], json!([frost(0.0)]));
    assert_eq!(levels(&near), [0.0]);
    let (extended, without) = (axis(&near), alone(&[3.0, 15.0]));
    assert!(extended.from < 0.0, "{extended:?}");
    assert_eq!(extended.to, without.to);

    let (_dir, far) = chart_of(&[3.0, 15.0], json!([frost(60.0)]));
    assert_eq!((levels(&far), axis(&far)), (vec![], without));

    // The nearest one first, whatever their order: both together would take more than half.
    for thresholds in [[18.0, -5.0], [-5.0, 18.0]] {
        let (_dir, two) = chart_of(&[0.0, 10.0], json!(thresholds.map(frost)));
        assert_eq!(levels(&two), [-5.0]);
    }

    let (_dir, equal) = chart_of(&[20.0, 20.0], json!([frost(21.5)]));
    assert_eq!(levels(&equal), [21.5]);
}

/// Scenario "Période calme": the threshold of the whole period leaves the axis of a quiet one.
#[test]
fn threshold_out_of_a_quiet_period() {
    let values = [3.0, 14.0, 15.0, 14.0, 15.0, 14.0];
    let (_dir, mut state) = chart_of(&values, json!([fixed(0.0, "degC")]));
    assert_eq!(levels(&state), [0.0]);
    let intent = ChartIntent::Zoom {
        around: at("13:00"),
        factor: 2.0,
    };
    send(&mut state, intent);
    assert_eq!(levels(&state), [0.0; 0]);
    assert!(axis(&state).from > 13.0, "{:?}", axis(&state));
}

// --- The colours of the points ---

/// The colours given to draw, and the places of their points.
fn colored(state: &AppState) -> Vec<(Color, Vec<[f64; 2]>)> {
    let colored = plot(state).colored;
    (colored.into_iter())
        .map(|colored| (colored.color, colored.points))
        .collect()
}

/// The chart of these readings, with a section `style`.
fn styled(readings: &[Json], style: Json) -> (TempDir, AppState) {
    open(&[sensor("T1", "degC", readings)], json!([]), style)
}

/// Scenarios "Mesure douteuse", "Pointeur sur un point coloré" and "Qualité corrigée".
#[test]
fn doubtful_reading() {
    let readings = [
        reading("08:00", 1.0),
        judged("09:00", 2.0, "DOUTEUSE"),
        reading("10:00", 3.0),
    ];
    let style = json!({ "rules": [rule("DOUTEUSE", "douteux")] });
    let (_dir, mut state) = styled(&readings, style);
    assert_eq!(colored(&state), [(DOUBTFUL, vec![[at("09:00"), 2.0]])]);
    // The line and the markers are those of a chart without style.
    assert_eq!(plot(&state).markers.len(), 3);
    let color_at = |state: &AppState, time: &str| {
        let reading = chart(state).reading(at(time)).expect("a measurement");
        reading.color
    };
    assert_eq!(color_at(&state, "09:00"), Some(DOUBTFUL));
    assert_eq!(color_at(&state, "10:00"), None);

    set(&mut state, "09:00", "qualite", Value::Str("BONNE"));
    assert_eq!(colored(&state), []);
    assert_eq!(color_at(&state, "09:00"), None);
}

/// Scenarios "Première règle" and "Style de fond", the default style, and a style without colour.
#[test]
fn order_of_the_colors() {
    let readings = [
        judged("08:00", 1.0, "FAUSSE"),
        judged("09:00", 2.0, "DOUTEUSE"),
        reading("10:00", 3.0),
        judged("11:00", 4.0, "ESTIMEE"),
    ];
    let style = json!({ "default": "gel", "rules": [
        rule("FAUSSE", "faux"), rule("DOUTEUSE", "douteux"), rule("ESTIMEE", "gras") ] });
    let (_dir, state) = styled(&readings, style);
    assert_eq!(
        colored(&state),
        [
            (FROST, vec![[at("10:00"), 3.0]]),
            (DOUBTFUL, vec![[at("09:00"), 2.0]]),
            (WRONG, vec![[at("08:00"), 1.0]]),
        ]
    );
    let bold = json!({ "rules": [rule("FAUSSE", "gras")] });
    assert_eq!(colored(&styled(&readings, bold).1), []);
}

/// Scenario "Voisins comptés une fois": the readings of the same value.
#[test]
fn readings_in_double() {
    let is_double = json!({ "_type_": "Not", "condition": { "_type_": "Unique",
        "path": "valeur", "among": [ { "reference": "mesures" } ] } });
    let style = json!({ "rules": [ { "style": "douteux", "when": is_double } ] });
    let (_dir, state) = styled(&hourly(&[1.0, 2.0, 1.0]), style);
    let doubles = vec![[at("08:00"), 1.0], [at("10:00"), 1.0]];
    assert_eq!(colored(&state), [(DOUBTFUL, doubles)]);
}

/// A period: only its points are given.
#[test]
fn colors_of_the_period() {
    let readings: Vec<Json> = (8..=18)
        .map(|hour| judged(&format!("{hour:02}:00"), f64::from(hour), "DOUTEUSE"))
        .collect();
    let style = json!({ "rules": [rule("DOUTEUSE", "douteux")] });
    let (_dir, mut state) = styled(&readings, style);
    assert_eq!(colored(&state)[0].1.len(), 11);
    let intent = ChartIntent::Zoom {
        around: at("18:00"),
        factor: 5.0,
    };
    send(&mut state, intent);
    let hours = ["16:00", "17:00", "18:00"].map(at);
    let times: Vec<f64> = colored(&state)[0].1.iter().map(|point| point[0]).collect();
    assert_eq!(times, hours);
}

/// Scenarios "Courbe dense" and "Tous douteux".
#[test]
fn many_readings() {
    let many = |doubtful: fn(u32) -> bool| -> Vec<Json> {
        (0..20_000)
            .map(|n| {
                let (hour, minute, second) = (n / 3600, n / 60 % 60, n % 60);
                let quality = if doubtful(n) { "DOUTEUSE" } else { "BONNE" };
                json!({ "_type_": "Releve", "nom": n.to_string(), "qualite": quality,
                    "instant": format!("2026-12-31T{hour:02}:{minute:02}:{second:02}Z"),
                    "valeur": f64::from(n % 100) })
            })
            .collect()
    };
    let style = || json!({ "rules": [rule("DOUTEUSE", "douteux")] });
    let (_dir, state) = styled(&many(|n| n == 7000), style());
    let drawn = plot(&state);
    assert!(drawn.markers.is_empty());
    let place = [at("01:56") + 40.0, 0.0];
    assert_eq!(colored(&state), [(DOUBTFUL, vec![place])]);

    let (_dir, state) = styled(&many(|_| true), style());
    let points = plot(&state).colored[0].points.len();
    // At most one for each place of 4 by 4 points.
    assert!(points > 100 && points <= 200 * 100, "{points}");
}
