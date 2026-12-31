//! Tests of the selection of the chart (specification `chart-view`): the clicks, the events sent
//! and received, the marks to draw, and the period that follows the selection.

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::tests::{HOUR, at, chart, choose, gap, open_with, period, plot, reading, send};
use super::tests::{sensor, set, widget};
use super::{ChartIntent, Interval, SelectedMarks};
use crate::AppState;
use crate::broker::Event;
use crate::test_support::{
    self, form, layout, name_of, open_dir, selected_names, table_view, widget_of,
};

/// The chart of one sensor `T1` that has `measurements`, chosen: it shares its selection with the
/// table `mesures`, and has the button "Follow selection" if `follow` is given.
fn shared(measurements: &[Json], follow: Option<bool>) -> (TempDir, AppState) {
    let sensors = [
        sensor("T1", "degC", measurements),
        sensor("T2", "degC", &[reading("08:00", 5.0)]),
    ];
    let (dir, mut state) = open_with(&sensors, |app| share(app, follow));
    choose(&mut state, "T1");
    (dir, state)
}

/// The chart of `app` sends on the channel `c`, that the tree receives too; and a form shows the
/// object selected.
fn share(app: &mut Json, follow: Option<bool>) {
    widget_of(app, "arbre")["receive"] = json!(["c"]);
    let chart = widget_of(app, "courbe");
    chart["send"] = json!("c");
    if let Some(follow) = follow {
        chart["followSelection"] = json!(follow);
    }
    let views = app["window"]["content"]["children"].as_array_mut();
    views.expect("the views").push(
        json!({ "_type_": "View", "id": "fiche", "widget": { "_type_": "Form", "receive": ["c"] } }),
    );
}

/// A reading at `time` without value.
fn without_value(time: &str) -> Json {
    let mut reading = reading(time, 0.0);
    reading.as_object_mut().expect("an object").remove("valeur");
    reading
}

/// Readings at 8, 9, 10, 11 and 12 o'clock.
fn hours() -> Vec<Json> {
    let hours = ["08:00", "09:00", "10:00", "11:00", "12:00"];
    (hours.iter().zip(1..))
        .map(|(time, value)| reading(time, f64::from(value)))
        .collect()
}

/// A click on the measurement `name` of the table, and the next frame.
fn click(state: &mut AppState, name: &str) {
    test_support::click(state, "mesures", name);
    state.prepare();
}

fn ctrl_click_on(state: &mut AppState, name: &str) {
    test_support::click_with(state, "mesures", name, true, false);
    state.prepare();
}

fn click_at(state: &mut AppState, time: &str, toggle: bool, range: bool) {
    let at = at(time);
    send(state, ChartIntent::Click { at, toggle, range });
}

/// The names of the measurements selected in the chart, in the order of the list.
fn selected(state: &AppState) -> Vec<String> {
    let store = state.app.as_ref().expect("app").context.document().store();
    let event = widget(state).selection_event(store);
    (event.objects.iter())
        .map(|&obj| name_of(store, obj))
        .collect()
}

/// The number of events delivered to the view `mesures`.
fn received_by_the_table(state: &AppState) -> usize {
    layout(state).view("mesures").expect("the table").received
}

fn marks(state: &AppState) -> SelectedMarks {
    plot(state).selected
}

/// Shows the period from `from` to `to`, by a zoom from all of it, which `all` gives.
fn show(state: &mut AppState, all: (f64, f64), from: f64, to: f64) {
    send(state, ChartIntent::ShowAll);
    let factor = (all.1 - all.0) / (to - from);
    // The instant that keeps its place in both periods.
    let share = (from - all.0) / ((all.1 - all.0) - (to - from));
    let around = at("00:00") + (all.0 + share * (all.1 - all.0)) * HOUR;
    send(state, ChartIntent::Zoom { around, factor });
    let shown = period(state);
    assert!((shown.0 - from).abs() < 1e-3 && (shown.1 - to).abs() < 1e-3);
}

/// Asserts that the period shown is from `from` to `to`, to the second.
fn assert_period(state: &AppState, from: f64, to: f64) {
    let shown = period(state);
    let near = |a: f64, b: f64| (a - b).abs() < 1.0 / HOUR;
    assert!(near(shown.0, from) && near(shown.1, to), "{shown:?}");
}

// --- The clicks ---

/// Scenarios "Clic près d'une mesure" and "Clic sur une lacune"; the period does not move.
#[test]
fn click_on_what_the_pointer_shows() {
    let (_dir, mut state) = shared(
        &[
            reading("08:00", 1.0),
            reading("09:00", 2.0),
            gap("09:30", Some("11:30")),
            reading("12:00", 3.0),
        ],
        None,
    );
    click_at(&mut state, "08:40", false, false);
    assert_eq!(selected(&state), ["09:00"]);
    click_at(&mut state, "10:00", false, false);
    assert_eq!(selected(&state), ["09:30"]);
    click_at(&mut state, "12:00", false, false);
    assert_eq!(selected(&state), ["12:00"]);
    assert_eq!(period(&state), (8.0, 12.0));
}

/// Scenario "Ctrl+clic".
#[test]
fn ctrl_click() {
    let (_dir, mut state) = shared(&hours(), None);
    click_at(&mut state, "08:00", false, false);
    click_at(&mut state, "10:00", true, false);
    assert_eq!(selected(&state), ["08:00", "10:00"]);
    click_at(&mut state, "08:00", true, false);
    assert_eq!(selected(&state), ["10:00"]);
}

/// Scenario "Maj+clic à travers une lacune", in the order of time, whatever that of the list; and a
/// reading without value, that no click reaches.
#[test]
fn shift_click() {
    let (_dir, mut state) = shared(
        &[
            reading("12:00", 3.0),
            gap("09:30", None),
            reading("08:00", 1.0),
            without_value("10:00"),
            reading("09:00", 2.0),
            reading("13:00", 4.0),
        ],
        None,
    );
    click_at(&mut state, "09:00", false, false);
    click_at(&mut state, "12:00", false, true);
    assert_eq!(selected(&state), ["12:00", "09:30", "10:00", "09:00"]);
    // From the same anchor, backwards.
    click_at(&mut state, "08:00", false, true);
    assert_eq!(selected(&state), ["08:00", "09:00"]);
}

/// A click of a chart that shows nothing.
#[test]
fn click_on_an_empty_chart() {
    let (_dir, mut state) = shared(&[], Some(true));
    click_at(&mut state, "08:00", false, false);
    assert!(selected(&state).is_empty());
    // Its button answers.
    send(&mut state, ChartIntent::ToggleFollow);
    assert_eq!(chart(&state).follow(), Some(false));
}

// --- The events ---

/// Scenarios "Pic corrigé" and "Clic sur le point déjà sélectionné".
#[test]
fn selection_sent() {
    let (_dir, mut state) = shared(&hours(), None);
    click_at(&mut state, "10:00", false, false);
    assert_eq!(selected_names(&state, "mesures"), ["10:00"]);
    let shown = form(&state, "fiche").object().expect("an object");
    let store = state.app.as_ref().expect("app").context.document().store();
    assert_eq!(name_of(store, shown), "10:00");

    let received = received_by_the_table(&state);
    click_at(&mut state, "10:10", false, false);
    assert_eq!(received_by_the_table(&state), received);
    click_at(&mut state, "11:00", false, false);
    assert_eq!(received_by_the_table(&state), received + 1);
}

/// Scenario "Dernier point retiré": the table keeps the measurements of the sensor.
#[test]
fn last_point_removed() {
    let (_dir, mut state) = shared(&hours(), None);
    click_at(&mut state, "10:00", false, false);
    click_at(&mut state, "10:00", true, false);
    assert!(selected(&state).is_empty());
    assert_eq!(table_view(&state, "mesures").row_count(), 5);
    assert!(selected_names(&state, "mesures").is_empty());
    assert_eq!(widget(&state).curve.points.len(), 5);
}

/// Scenario "Mesure supprimée", for a chart on the screen and for one hidden by a tab.
#[test]
fn measurement_deleted() {
    for is_hidden in [false, true] {
        let sensors = [sensor("T1", "degC", &hours())];
        let (_dir, mut state) = open_with(&sensors, |app| {
            share(app, None);
            if is_hidden {
                let views = app["window"]["content"]["children"].as_array_mut();
                let views = views.expect("the views");
                let (table, chart) = (views.remove(2), views.remove(1));
                views.push(json!({ "_type_": "TabStack", "id": "pile",
                    "children": [ table, chart ] }));
            }
        });
        choose(&mut state, "T1");
        click(&mut state, "09:00");
        ctrl_click_on(&mut state, "11:00");
        assert_eq!(selected(&state), ["09:00", "11:00"]);
        // The table, whose selection has lost the same object, sends too: the chart is asked alone.
        let app = state.app.as_mut().expect("the application");
        let store = app.context.document().store();
        let objects = widget_objects(app, store);
        let deleted = objects[0];
        (app.context.document_mut().edit().delete(deleted)).expect("delete");
        let document = app.context.document();
        let node = app.layout.view_mut("courbe").expect("the chart");
        let event = node.prepare(document, None, !is_hidden);
        assert_eq!(event, Some(Event::select(vec![objects[1]])));
        assert_eq!(node.prepare(document, None, !is_hidden), None);
    }
}

fn widget_objects(
    app: &crate::state::OpenedApp,
    store: &ortelia_model::store::Store,
) -> Vec<ortelia_model::store::ObjectId> {
    let node = app.layout.view("courbe").expect("the chart");
    node.selection_event(store).expect("a selection").objects
}

/// Scenarios "Ligne cliquée dans la table" and "Capteur cliqué"; nothing is sent in return.
#[test]
fn selection_received() {
    let (_dir, mut state) = shared(&hours(), None);
    let received = received_by_the_table(&state);
    click(&mut state, "09:00");
    assert_eq!(selected(&state), ["09:00"]);
    assert_eq!(received_by_the_table(&state), received);
    choose(&mut state, "T1");
    assert!(selected(&state).is_empty());
    assert_eq!(widget(&state).curve.points.len(), 5);
    // The measurements of another sensor are not in its list.
    choose(&mut state, "T2");
    assert_eq!(widget(&state).curve.points.len(), 1);
    assert!(selected(&state).is_empty());
}

// --- The marks ---

/// Scenario "Trois marques", with a gap without end.
#[test]
fn marks_of_the_selection() {
    let (_dir, mut state) = shared(
        &[
            reading("08:00", 1.0),
            gap("08:30", Some("09:30")),
            reading("10:00", 2.0),
            without_value("11:00"),
            gap("12:00", None),
        ],
        None,
    );
    assert_eq!(marks(&state), SelectedMarks::default());
    click(&mut state, "08:00");
    for name in ["08:30", "11:00", "12:00"] {
        ctrl_click_on(&mut state, name);
    }
    let expected = SelectedMarks {
        points: vec![[at("08:00"), 1.0]],
        is_crowded: false,
        gaps: vec![Interval::new(at("08:30"), at("09:30"))],
        instants: vec![at("11:00"), at("12:00")],
    };
    assert_eq!(marks(&state), expected);
    // They follow the values.
    set(&mut state, "08:00", "valeur", Value::Float(5.0));
    assert_eq!(marks(&state).points, [[at("08:00"), 5.0]]);
}

/// Scenario "Sélection hors de la période".
#[test]
fn selection_out_of_the_period() {
    let (_dir, mut state) = shared(&hours(), None);
    show(&mut state, (8.0, 12.0), 8.0, 9.5);
    click(&mut state, "12:00");
    assert_eq!(selected(&state), ["12:00"]);
    assert_eq!(marks(&state), SelectedMarks::default());
}

/// Scenario "Tout sélectionné": the marks depend on the place, not on the measurements; too many
/// for rings.
#[test]
fn everything_selected() {
    let many: Vec<Json> = (0..3000)
        .map(|i| {
            let (minutes, seconds) = (i / 60, i % 60);
            json!({ "_type_": "Releve", "nom": i.to_string(), "valeur": f64::from(i % 7),
                "instant": format!("2026-12-31T08:{minutes:02}:{seconds:02}Z") })
        })
        .collect();
    let (_dir, mut state) = shared(&many, None);
    click_at(&mut state, "08:00", false, false);
    click_at(&mut state, "09:00", false, true);
    assert_eq!(selected(&state).len(), 3000);
    let narrow = chart(&state).plot(80.0, 40.0).expect("a plot").selected;
    assert!((10..=60).contains(&narrow.points.len()), "{narrow:?}");
    let wide = chart(&state).plot(800.0, 400.0).expect("a plot").selected;
    assert!((100..3000).contains(&wide.points.len()));
    assert!(wide.is_crowded);
}

/// Scenario "Dernière mesure sans valeur": its instant is in the period.
#[test]
fn period_up_to_the_last_blank() {
    let (_dir, state) = shared(
        &[
            reading("08:00", 1.0),
            reading("09:00", 2.0),
            without_value("10:00"),
        ],
        None,
    );
    assert_eq!(period(&state), (8.0, 10.0));
}

// --- The period that follows ---

/// Scenarios "Mesure hors de la période", "Mesure déjà montrée" and "Bouton inactif".
#[test]
fn period_that_follows() {
    let (_dir, mut state) = shared(&hours(), Some(true));
    assert_eq!(chart(&state).follow(), Some(true));
    show(&mut state, (8.0, 12.0), 8.0, 9.0);
    click(&mut state, "12:00");
    assert_period(&state, 11.0, 12.0);
    click(&mut state, "09:00");
    assert_period(&state, 9.0, 10.0);

    show(&mut state, (8.0, 12.0), 8.0, 10.0);
    click(&mut state, "11:00");
    assert_period(&state, 9.0, 11.0);
    click(&mut state, "10:00");
    assert_period(&state, 9.0, 11.0);

    // A move of the user is not undone at the next frame.
    let by = -HOUR;
    send(&mut state, ChartIntent::Move { by });
    state.prepare();
    assert_period(&state, 8.0, 10.0);

    send(&mut state, ChartIntent::ToggleFollow);
    assert_eq!(chart(&state).follow(), Some(false));
    click(&mut state, "12:00");
    assert_period(&state, 8.0, 10.0);
    assert_eq!(selected(&state), ["12:00"]);
}

/// A chart that shows everything keeps doing so; one without button follows nothing.
#[test]
fn whole_period_that_follows() {
    let (_dir, mut state) = shared(&hours(), Some(true));
    click(&mut state, "12:00");
    assert_eq!(period(&state), (8.0, 12.0));
    assert_eq!(widget(&state).period, None);

    let (_dir, mut state) = shared(&hours(), None);
    assert_eq!(chart(&state).follow(), None);
    show(&mut state, (8.0, 12.0), 8.0, 9.0);
    click(&mut state, "12:00");
    assert_period(&state, 8.0, 9.0);
}

/// Scenario "Courbe cachée".
#[test]
fn chart_hidden_by_a_tab() {
    let (_dir, mut state) = open_with(&[sensor("T1", "degC", &hours())], |app| {
        share(app, None);
        let views = app["window"]["content"]["children"].as_array_mut();
        let views = views.expect("the views");
        let chart = views.remove(1);
        let empty = json!({ "_type_": "View", "id": "vide", "widget": { "_type_": "Empty" } });
        views.push(json!({ "_type_": "TabStack", "id": "pile", "children": [ chart, empty ] }));
    });
    choose(&mut state, "T1");
    show(&mut state, (8.0, 12.0), 8.0, 9.0);
    let tab = |state: &mut AppState, tab: &str| {
        state.dispatch(crate::Intent::ShowTab {
            stack: "pile".into(),
            tab: tab.into(),
        });
        state.prepare();
    };
    tab(&mut state, "vide");
    click(&mut state, "12:00");
    let computations = widget(&state).computations;
    tab(&mut state, "courbe");
    assert_period(&state, 11.0, 12.0);
    assert_eq!(widget(&state).computations, computations);
}

/// Scenario "Suivi d'une courbe rouvert" (`session-state`).
#[test]
fn button_in_the_session() {
    let (dir, mut state) = shared(&hours(), Some(true));
    send(&mut state, ChartIntent::ToggleFollow);
    let saved = state.session().expect("a state");
    assert_eq!(saved.charts.len(), 1);
    let text = serde_json::to_string(&saved).expect("JSON");
    assert!(text.contains(r#""charts":[{"view":"courbe","followSelection":false}]"#));
    let mut state = open_dir(&dir);
    assert_eq!(chart(&state).follow(), Some(true));
    state.restore_views(&saved);
    assert_eq!(chart(&state).follow(), Some(false));

    // A chart without button is not in the file, and takes nothing from it.
    let (_dir, mut state) = shared(&hours(), None);
    assert!(state.session().expect("a state").charts.is_empty());
    state.restore_views(&saved);
    assert_eq!(chart(&state).follow(), None);
    assert_eq!(table_view(&state, "mesures").row_count(), 5);
}
