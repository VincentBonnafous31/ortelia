//! Tests of the drawing of a chart (specification `chart-view`): what it shows of the presentation,
//! and the intents that the gestures of the mouse give.

use egui::epaint::ColorMode;
use egui::{Color32, Pos2, Rect, Role, Shape, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, HarnessBuilder};
use ortelia_presentation::{AppState, ChartIntent, Intent};
use serde_json::{Value as Json, json};

use super::{LINE_DARK, LINE_LIGHT};
use crate::tests::{Recorder, dispatcher_of, double_click, recorder_of, take_intents};

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "r", "classes": [
    { "name": "Capteur", "references": [
        { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
    { "name": "Mesure", "abstract": true, "attributes": [
        { "name": "instant", "type": "DateTime" } ] },
    { "name": "Releve", "superClass": "Mesure", "attributes": [
        { "name": "valeur", "type": "Float", "unit": "degC" } ] },
    { "name": "Lacune", "superClass": "Mesure", "attributes": [
        { "name": "fin", "type": "DateTime" } ] } ] } ] }"#;

/// 2026-12-31 at 13:00 UTC, in seconds: the middle of the period of [`two`].
const MIDDLE: f64 = 1_798_722_000.0;

const SIZE: egui::Vec2 = vec2(700.0, 360.0);

/// An application whose window is the chart of `measurements`, the list of its root.
fn opened(measurements: &[Json]) -> AppState {
    opened_with(measurements, |_| ())
}

/// The same one, whose chart has the button "Follow selection", active.
fn followed(measurements: &[Json]) -> AppState {
    opened_with(measurements, |app| {
        app["channels"] = json!([ { "id": "c" } ]);
        let widget = &mut app["window"]["content"]["widget"];
        widget["receive"] = json!(["c"]);
        widget["followSelection"] = json!(true);
    })
}

fn opened_with(measurements: &[Json], edit: impl FnOnce(&mut Json)) -> AppState {
    let mut app = json!({ "formatVersion": "0.72", "id": "r", "name": "R",
        "styles": {}, "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "ElementLabel", "element": "Releve.valeur",
              "texts": [ { "lang": "fr", "text": "Température" } ] } ] },
        "model": { "file": "m.model.json", "root": "Capteur" },
        "sources": [ { "_type_": "File", "id": "r", "format": "json", "file": "r.json",
            "target": "/" } ],
        "presentations": {},
        "window": { "content": { "_type_": "View", "id": "courbe", "widget": {
            "_type_": "Chart", "data": "/mesures",
            "series": [ { "class": "Releve", "x": "instant", "y": "valeur" } ],
            "gaps": [ { "class": "Lacune", "start": "instant", "end": "fin" } ] } } } });
    edit(&mut app);
    let dir = tempfile::tempdir().expect("temporary folder");
    for (name, content) in [
        ("app.json", app.to_string()),
        ("m.model.json", MODEL.to_owned()),
        ("r.json", json!({ "mesures": measurements }).to_string()),
    ] {
        std::fs::write(dir.path().join(name), content).expect("write");
    }
    let state = AppState::open(&dir.path().join("app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state
}

/// The minute `minute` of a day, from midnight.
fn instant(minute: u32) -> String {
    format!("2026-12-31T{:02}:{:02}:00Z", minute / 60, minute % 60)
}

fn reading(minute: u32, value: f64) -> Json {
    json!({ "_type_": "Releve", "instant": instant(minute), "valeur": value })
}

fn gap(from: u32, to: u32) -> Json {
    json!({ "_type_": "Lacune", "instant": instant(from), "fin": instant(to) })
}

/// A day of measurements, one every `step` minutes, without those from 9:00 to 11:30.
pub(crate) fn day(step: usize) -> AppState {
    opened(&measurements(step))
}

/// The day of [`day`], one measurement every hour, and one without value at 13:30: those from 7:00
/// to 14:00 selected, with the button "Follow selection".
pub(crate) fn selected_day() -> AppState {
    let mut measurements = measurements(60);
    measurements.push(json!({ "_type_": "Releve", "instant": instant(13 * 60 + 30) }));
    let mut state = followed(&measurements);
    state.prepare();
    for (hour, range) in [(7.0, false), (14.0, true)] {
        let click = ChartIntent::Click {
            at: MIDDLE + (hour - 13.0) * 3600.0,
            toggle: false,
            range,
        };
        state.dispatch(Intent::chart("courbe", click));
        state.prepare();
    }
    state
}

fn measurements(step: usize) -> Vec<Json> {
    let hour = |minute: u32| f64::from(minute) / 60.0;
    let mut measurements: Vec<Json> = (0..24 * 60)
        .step_by(step)
        .filter(|minute| !(9 * 60..=11 * 60 + 30).contains(minute))
        .map(|minute| {
            let turn = (hour(minute) - 15.0) / 24.0 * std::f64::consts::TAU;
            let ripple = 0.6 * (hour(minute) * 2.0).sin();
            reading(
                minute,
                ((12.0 + 6.0 * turn.cos() + ripple) * 10.0).round() / 10.0,
            )
        })
        .collect();
    measurements.push(gap(9 * 60, 11 * 60 + 30));
    measurements
}

/// Two measurements, 10 °C at 8:00 and 12.3 °C at 18:00.
fn two() -> AppState {
    opened(&[reading(8 * 60, 10.0), reading(18 * 60, 12.3)])
}

fn builder() -> HarnessBuilder<Recorder> {
    Harness::builder().with_size(SIZE)
}

/// The place of the plot, without its axes.
fn frame(harness: &Harness<'_, Recorder>) -> Rect {
    harness.get_by_role(Role::GraphicsDocument).rect()
}

fn wheel(harness: &mut Harness<'_, Recorder>, notches: f32) {
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, notches),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run();
}

/// The intents of the chart recorded since the last call.
fn asked(harness: &mut Harness<'_, Recorder>) -> Vec<ChartIntent> {
    (take_intents(harness).into_iter())
        .map(|intent| match intent {
            Intent::Chart { view, intent } => {
                assert_eq!(view, "courbe");
                intent
            }
            other => panic!("{other:?}"),
        })
        .collect()
}

/// The strokes of the color `color` in the shapes painted, with their number of points.
fn lines(harness: &Harness<'_, Recorder>, color: Color32) -> Vec<usize> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            Shape::Path(path) if path.stroke.color == ColorMode::Solid(color) => {
                Some(path.points.len())
            }
            Shape::LineSegment { stroke, .. } if stroke.color == color => Some(2),
            _ => None,
        })
        .collect()
}

/// The title, the period and the accessible name; two runs of points, on each side of the gap.
#[test]
fn chart_drawn() {
    for (theme, color) in [
        (egui::Theme::Light, LINE_LIGHT),
        (egui::Theme::Dark, LINE_DARK),
    ] {
        let mut harness = recorder_of(builder().with_theme(theme), day(60));
        harness.run();
        harness.get_by_label("Température (°C)");
        let period = "31/12/2026 00:00:00 – 31/12/2026 23:00:00";
        harness.get_by_label(period);
        let name = format!("Température (°C), {period}, 21 valeurs");
        harness.get_by_role_and_label(Role::GraphicsDocument, &name);
        let lines = lines(&harness, color);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(asked(&mut harness).is_empty());
    }
}

/// Scenario "Capteur sans mesure".
#[test]
fn chart_without_measurement() {
    let mut harness = recorder_of(builder(), opened(&[]));
    harness.run();
    harness.get_by_label("Aucune valeur");
    assert!(harness.query_by_role(Role::GraphicsDocument).is_none());
}

/// Scenario "Entre deux mesures": the measurement nearest in time, wherever the pointer is.
#[test]
fn measurement_under_the_pointer() {
    let mut harness = recorder_of(builder(), two());
    harness.run();
    assert!(harness.query_by_label("12,3 °C").is_none());
    let frame = frame(&harness);
    harness.hover_at(Pos2::new(
        frame.left() + 0.6 * frame.width(),
        frame.top() + 5.0,
    ));
    harness.run();
    harness.get_by_label("12,3 °C");
    harness.get_by_label("31/12/2026 18:00:00");
    harness.hover_at(Pos2::new(
        frame.left() + 0.4 * frame.width(),
        frame.top() + 5.0,
    ));
    harness.run();
    harness.get_by_label("10 °C");
    harness.remove_cursor();
    harness.run();
    assert!(harness.query_by_label("10 °C").is_none());
}

/// Scenario "Sur une lacune".
#[test]
fn gap_under_the_pointer() {
    let mut harness = recorder_of(builder(), day(60));
    harness.run();
    let frame = frame(&harness);
    // 10:00, among 23 hours.
    harness.hover_at(Pos2::new(
        frame.left() + (10.0 / 23.0) as f32 * frame.width(),
        frame.center().y,
    ));
    harness.run();
    harness.get_by_label("Aucune valeur");
    harness.get_by_label("31/12/2026 09:00:00 – 31/12/2026 11:30:00");
}

/// Scenario "Molette": forward, a shorter period around the instant under the pointer.
#[test]
fn wheel_zooms() {
    let mut harness = recorder_of(builder(), two());
    harness.run();
    let place = frame(&harness).center();
    harness.hover_at(place);
    harness.run();
    assert!(asked(&mut harness).is_empty());
    for (notches, shorter) in [(1.0, true), (-1.0, false)] {
        wheel(&mut harness, notches);
        let intents = asked(&mut harness);
        assert!(!intents.is_empty());
        for intent in intents {
            let ChartIntent::Zoom { around, factor } = intent else {
                panic!("{intent:?}")
            };
            assert_eq!(factor > 1.0, shorter, "{factor}");
            assert!((around - MIDDLE).abs() < 120.0, "{around}");
        }
    }
}

/// Scenarios "Clic près d'une mesure" and "Ctrl+clic": the instant under the pointer, and the keys.
#[test]
fn click_selects() {
    let mut harness = recorder_of(builder(), two());
    harness.run();
    let place = frame(&harness).center();
    harness.hover_at(place);
    harness.run();
    let ctrl = egui::Modifiers::COMMAND | egui::Modifiers::CTRL;
    for (modifiers, keys) in [
        (egui::Modifiers::NONE, (false, false)),
        (ctrl, (true, false)),
        (egui::Modifiers::SHIFT, (false, true)),
    ] {
        // Far enough from the last one for another click, not a double one.
        harness.run_steps(10);
        harness.event(egui::Event::ModifiersChanged(modifiers));
        for pressed in [true, false] {
            harness.event_modifiers(
                egui::Event::PointerButton {
                    pos: place,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers,
                },
                modifiers,
            );
        }
        harness.run();
        let intents = asked(&mut harness);
        let [ChartIntent::Click { at, toggle, range }] = intents[..] else {
            panic!("{intents:?}")
        };
        assert_eq!((toggle, range), keys);
        assert!((at - MIDDLE).abs() < 120.0, "{at}");
    }
}

/// Scenario "Trois marques": two rings of measurements on each side of the gap selected, whose band
/// is stronger, and the line of the measurement without value.
#[test]
fn selection_marked() {
    let mut harness = recorder_of(builder(), selected_day());
    harness.run();
    let color = harness.ctx.global_style().visuals.text_color();
    let rings = (harness.output().shapes.iter())
        .filter(|clipped| {
            matches!(&clipped.shape, Shape::Circle(circle)
                if circle.stroke.color == color && circle.fill == Color32::TRANSPARENT)
        })
        .count();
    // 7:00, 8:00, 12:00, 13:00 and 14:00.
    assert_eq!(rings, 5);
    assert_eq!(lines(&harness, color), [2]);
}

/// Scenario "Tout sélectionné": a dot for each mark, where rings would hide the line.
#[test]
fn crowded_selection_marked() {
    let mut state = followed(&measurements(2));
    state.prepare();
    for (hour, range) in [(0.0, false), (24.0, true)] {
        let at = MIDDLE + (hour - 13.0) * 3600.0;
        let toggle = false;
        let click = ChartIntent::Click { at, toggle, range };
        state.dispatch(Intent::chart("courbe", click));
        state.prepare();
    }
    let mut harness = recorder_of(builder(), state);
    harness.run();
    let color = harness.ctx.global_style().visuals.text_color();
    let circles = |is_dot: bool| {
        let shapes = harness.output().shapes.iter();
        let circles = shapes.filter(|clipped| match &clipped.shape {
            Shape::Circle(circle) if is_dot => circle.fill == color,
            Shape::Circle(circle) => circle.stroke.color == color,
            _ => false,
        });
        circles.count()
    };
    assert!(circles(true) > 30, "{}", circles(true));
    assert_eq!(circles(false), 0);
}

/// Scenario "Bouton dessiné", for a chart that has measurements and for one that has none; a chart
/// that does not declare it has no button.
#[test]
fn follow_button() {
    for state in [followed(&measurements(60)), followed(&[])] {
        let mut harness = dispatcher_of(builder(), state);
        harness.run();
        for active in [true, false] {
            let button = harness.get_by_role_and_label(Role::Button, "Suivre la sélection");
            let toggled = button.accesskit_node().toggled();
            assert_eq!(toggled == Some(egui::accesskit::Toggled::True), active);
            button.click();
            harness.run();
        }
    }
    let mut harness = recorder_of(builder(), day(60));
    harness.run();
    let button = harness.query_by_role_and_label(Role::Button, "Suivre la sélection");
    assert!(button.is_none());
}

/// Scenarios "Glissement" and "Double-clic": a drag to the left shows what comes later, and selects
/// nothing; a double click selects, then shows everything.
#[test]
fn drag_and_double_click() {
    let mut harness = recorder_of(builder(), two());
    harness.run();
    let place = frame(&harness).center();
    harness.hover_at(place);
    harness.drag_at(place);
    harness.run();
    harness.hover_at(place - vec2(100.0, 0.0));
    harness.run();
    harness.drop_at(place - vec2(100.0, 0.0));
    harness.run();
    let moved: f64 = (asked(&mut harness).into_iter())
        .map(|intent| match intent {
            ChartIntent::Move { by } => by,
            other => panic!("{other:?}"),
        })
        .sum();
    let expected = 100.0 / f64::from(frame(&harness).width()) * 10.4 * 3600.0;
    assert!(
        (moved - expected).abs() < 0.02 * expected,
        "{moved} {expected}"
    );

    double_click(&mut harness, place);
    let intents = asked(&mut harness);
    assert!(
        matches!(
            intents[..],
            [ChartIntent::Click { .. }, ChartIntent::ShowAll]
        ),
        "{intents:?}"
    );
}

/// The whole loop: the period shown follows the wheel, then the double click.
#[test]
fn period_that_follows() {
    // The wheel turns over several frames.
    let mut harness = dispatcher_of(builder().with_step_dt(0.1).with_max_steps(20), day(60));
    harness.run();
    harness.hover_at(frame(&harness).center());
    wheel(&mut harness, 5.0);
    let all = "31/12/2026 00:00:00 – 31/12/2026 23:00:00";
    assert!(harness.query_by_label(all).is_none());
    let place = frame(&harness).center();
    double_click(&mut harness, place);
    harness.get_by_label(all);
}

/// However small its place, the chart is drawn.
#[test]
fn small_place() {
    for size in [vec2(60.0, 40.0), vec2(200.0, 30.0), vec2(20.0, 400.0)] {
        for state in [day(5), selected_day()] {
            let mut harness = recorder_of(Harness::builder().with_size(size), state);
            harness.run();
        }
    }
}

/// The day of [`day`] with the thresholds `thresholds`, texts and levels, those above 17 °C orange,
/// and the first threshold blue.
pub(crate) fn day_with(step: usize, thresholds: &[(&str, f64)]) -> AppState {
    opened_with(&measurements(step), |app| {
        let labels = app["labels"]["items"].as_array_mut().expect("the texts");
        labels.extend(thresholds.iter().map(|(text, _)| {
            json!({ "_type_": "TextLabel", "key": text,
                    "texts": [ { "lang": "fr", "text": text } ] })
        }));
        app["styles"] = json!({ "items": [
            { "name": "froid", "color": "#2f7fd6" }, { "name": "chaud", "color": "#d9691e" } ] });
        let widget = &mut app["window"]["content"]["widget"];
        widget["thresholds"] = (thresholds.iter())
            .map(|(text, value)| json!({ "_type_": "FixedThreshold", "label": text, "value": value }))
            .collect();
        widget["thresholds"][0]["style"] = json!("froid");
        widget["series"][0]["style"] = json!({ "rules": [ { "style": "chaud", "when": {
            "_type_": "Compare", "path": "valeur", "op": "GT", "value": "17" } } ] });
    })
}

const COLD: Color32 = Color32::from_rgb(0x2f, 0x7f, 0xd6);
const HOT: Color32 = Color32::from_rgb(0xd9, 0x69, 0x1e);

/// The places of the texts painted that begin with `Seuil`.
fn threshold_texts(harness: &Harness<'_, Recorder>) -> Vec<(String, Rect)> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text().starts_with("Seuil") => {
                let place = Rect::from_min_size(text.pos, text.galley.size());
                Some((text.galley.text().to_owned(), place))
            }
            _ => None,
        })
        .collect()
}

/// Scenarios "Seuil fixe" and "Texte d'un seuil": a dashed line in the colour of its style, or in
/// that of the secondary texts, and its text at its end.
#[test]
fn thresholds_drawn() {
    let state = day_with(60, &[("Seuil bas", 5.0), ("Seuil haut", 19.0)]);
    let mut harness = recorder_of(builder(), state);
    harness.run();
    let weak = harness.ctx.global_style().visuals.weak_text_color();
    for color in [COLD, weak] {
        let dashes = lines(&harness, color).len();
        assert!(dashes > 20, "{dashes}");
    }
    let frame = frame(&harness);
    let texts = threshold_texts(&harness);
    let names: Vec<&str> = texts.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(names, ["Seuil bas 5 °C", "Seuil haut 19 °C"]);
    for (text, place) in &texts {
        assert!(frame.contains_rect(*place), "{text}");
        assert!(place.right() > frame.right() - 20.0, "{text}");
    }
    assert!(texts[0].1.top() > texts[1].1.top());
}

/// Scenario "Deux seuils voisins": their texts do not cover one another; that of a fifth line at the
/// same place has no room left.
#[test]
fn texts_of_near_thresholds() {
    let near = ["Seuil a", "Seuil b", "Seuil c", "Seuil d", "Seuil e"].map(|text| (text, 12.0));
    let mut harness = recorder_of(builder(), day_with(60, &near));
    harness.run();
    let texts = threshold_texts(&harness);
    assert_eq!(texts.len(), 4, "{texts:?}");
    for (i, (text, place)) in texts.iter().enumerate() {
        for (other, near) in &texts[i + 1..] {
            assert!(!place.intersects(*near), "{text} covers {other}");
        }
    }
}

/// The filled circles of colour `color`, with their radius.
fn discs(harness: &Harness<'_, Recorder>, color: Color32) -> Vec<f32> {
    (harness.output().shapes.iter())
        .filter_map(|clipped| match &clipped.shape {
            Shape::Circle(circle) if circle.fill == color => Some(circle.radius),
            _ => None,
        })
        .collect()
}

/// Scenarios "Courbe dense" and "Pointeur sur un point coloré".
#[test]
fn colored_points_drawn() {
    let mut harness = recorder_of(builder(), day_with(2, &[("Seuil bas", 5.0)]));
    harness.run();
    assert!(discs(&harness, LINE_DARK).is_empty());
    assert!(discs(&harness, LINE_LIGHT).is_empty());
    let hot = discs(&harness, HOT);
    assert!(hot.len() > 20, "{hot:?}");
    assert!(hot.iter().all(|radius| *radius == super::COLORED_RADIUS));

    let frame = frame(&harness);
    let at = |hour: f32| {
        let x = frame.left() + hour / 24.0 * frame.width();
        Pos2::new(x, frame.center().y)
    };
    let pointed = |harness: &Harness<'_, Recorder>, color: Color32| {
        let discs = discs(harness, color).into_iter();
        discs.filter(|r| *r == super::POINTED_RADIUS).count()
    };
    // The warmest hours, then the coldest ones.
    for (hour, count) in [(15.0, 1), (3.0, 0)] {
        harness.hover_at(at(hour));
        harness.run();
        assert_eq!(pointed(&harness, HOT), count, "{hour}");
    }
}
