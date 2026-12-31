//! Tests of a chart in design mode (specifications `chart-view` and `configuration-editor`, delta
//! of `view-configuration`): configured in the place of a view, then in the window of design, on
//! the measurements of a small network.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::configuration::{configure, reasons};
use super::view_config::{apply, choose, flip, refusal, send, settings, widget};
use super::*;
use crate::chart::tests::{chart, choose as select, gap, open_with, plot, reading, runs, sensor};
use crate::chooser::ChooserIntent;
use crate::chooser::tests::{apply_intent, row_at, rows, toggle};
use crate::test_support::{click_with, selected_names, show_tab, widget_of};
use crate::tests::config_paths::{
    At, add as add_row, applied, choose_row, design, holder, link, no_problem, open, row, text,
    texts, type_at,
};
use crate::tests::creator::create_text;
use crate::tests::model_editor::{FORM, rename, select as select_node, unfold};
use crate::{ChartIntent, ViewButton, ViewConfigIntent, ViewKind};

const VIEW: &str = "courbe";

/// The network in design mode; `edit` changes its configuration first.
fn network_of(sensors: &[Json], edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let (dir, mut state) = open_with(sensors, edit);
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "design mode");
    state.prepare();
    assert_eq!(reasons(&mut state), [""; 0]);
    (dir, state)
}

/// That of two sensors.
fn network(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let measurements = [
        reading("08:00", 1.0),
        reading("09:00", 2.0),
        gap("09:30", Some("11:30")),
        reading("12:00", 3.0),
    ];
    let other = [reading("10:00", 5.0), reading("11:00", 6.0)];
    let sensors = [
        sensor("T1", "degC", &measurements),
        sensor("T2", "K", &other),
    ];
    network_of(&sensors, edit)
}

/// The same one, whose view `courbe` is empty.
fn network_without_chart() -> (TempDir, AppState) {
    network(|app| *widget_of(app, VIEW) = json!({ "_type_": "Empty" }))
}

/// The widget that the configuration of the view writes.
fn written() -> Json {
    json!({ "_type_": "Chart", "from": "Capteur", "data": "/mesures",
        "series": [ { "class": "Releve", "x": "instant", "y": "valeur" } ],
        "gaps": [ { "class": "Lacune", "start": "instant", "end": "fin" } ],
        "send": "c", "receive": ["c"] })
}

/// Scenarios "Réseau de stations météo", "Courbe des mesures", "Lacunes des mesures" and "Courbe
/// partagée".
#[test]
fn chart_of_the_measurements() {
    let (_dir, mut state) = network_without_chart();
    select(&mut state, "T1");
    flip(&mut state, VIEW);
    choose(&mut state, VIEW, ViewKind::Chart);
    let shown = settings(&state, VIEW);
    let data = shown.data.as_ref().expect("data");
    let labels: Vec<&str> = data.choices.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Capteur de la sélection : /mesures (Mesure)"]);
    assert_eq!(data.selected, data.choices[0].value);
    let buttons: Vec<ViewButton> = shown.buttons.iter().map(|b| b.button).collect();
    assert_eq!(buttons, [ViewButton::Follow]);
    assert!(shown.actions.is_empty());
    assert!(shown.file.is_none() && shown.lost.is_empty());
    apply(&mut state, VIEW);
    assert_eq!(widget(&state, VIEW), written());
    // The sensor already selected.
    assert_eq!(runs(&state).len(), 2);
    select(&mut state, "T2");
    assert_eq!(runs(&state), [[(10.0, 5.0), (11.0, 6.0)]]);

    // Nothing to apply again.
    flip(&mut state, VIEW);
    assert!(!state.view_config(VIEW).expect("turned over").can_apply);
    assert!(settings(&state, VIEW).lost.is_empty());
}

/// Scenario "Suivi coché"; then the chart made a table loses its button.
#[test]
fn chart_that_follows() {
    let (_dir, mut state) = network(|_| ());
    select(&mut state, "T1");
    assert_eq!(chart(&state).follow(), None);
    flip(&mut state, VIEW);
    let follow = ViewConfigIntent::Button {
        button: ViewButton::Follow,
        is_checked: true,
    };
    send(&mut state, VIEW, follow);
    apply(&mut state, VIEW);
    assert_eq!(widget(&state, VIEW)["followSelection"], json!(true));
    assert_eq!(chart(&state).follow(), Some(true));

    flip(&mut state, VIEW);
    choose(&mut state, VIEW, ViewKind::Table);
    let lost = &settings(&state, VIEW).lost;
    assert!(lost[0].contains("suivi de la sélection"), "{lost:?}");
}

/// Without selection to follow, the chart has no list.
#[test]
fn chart_apart() {
    let (_dir, mut state) = network_without_chart();
    flip(&mut state, VIEW);
    choose(&mut state, VIEW, ViewKind::Chart);
    let apart = ViewConfigIntent::Selection(crate::SharedWith::Nobody);
    send(&mut state, VIEW, apart);
    let reason = refusal(&state, VIEW);
    assert!(
        reason.starts_with("Ces données sont celles de la sélection"),
        "{reason}"
    );
}

/// Scenario "Courbe changée en table".
#[test]
fn chart_made_a_table() {
    let (_dir, mut state) = network(|_| ());
    flip(&mut state, VIEW);
    choose(&mut state, VIEW, ViewKind::Table);
    let lost = "Appliquer supprimera de cette vue : séries et lacunes de la courbe";
    assert_eq!(settings(&state, VIEW).lost, [lost]);
    apply(&mut state, VIEW);
    let table = widget(&state, VIEW);
    assert_eq!(table["_type_"], "Table");
    assert!(table.get("series").is_none());
}

/// Other data for a chart: its series are those of these data, and its thresholds are lost, scenario
/// "Autres données" of the thresholds.
#[test]
fn other_data() {
    let (_dir, mut state) = network(with_maximum);
    super::start::remodel(&mut state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let classes = classes.expect("the classes");
        let station = classes.iter_mut().find(|class| class["name"] == "Station");
        let references = station.expect("a station")["references"].as_array_mut();
        let visits = json!({ "name": "visites", "type": "Visite", "upperBound": -1 });
        references.expect("references").push(visits);
        classes.push(json!({ "name": "Visite", "attributes": [
            { "name": "jour", "type": "Date" }, { "name": "duree", "type": "Int" } ] }));
    });
    flip(&mut state, VIEW);
    let data = settings(&state, VIEW).data.as_ref().expect("data");
    let labels: Vec<&str> = data.choices.iter().map(|c| c.label.as_str()).collect();
    // Those that have an instant first.
    let visits = "Station de la sélection : /visites (Visite)";
    assert_eq!(
        labels,
        ["Capteur de la sélection : /mesures (Mesure)", visits]
    );
    assert_eq!(data.selected, data.choices[0].value);
    let visits = data.choices[1].value.clone();
    send(&mut state, VIEW, ViewConfigIntent::Data(visits));
    let lost = "séries et lacunes de la courbe, seuils de la courbe";
    let lost = format!("Appliquer supprimera de cette vue : {lost}");
    assert_eq!(settings(&state, VIEW).lost, [lost]);
    apply(&mut state, VIEW);
    let expected = json!({ "_type_": "Chart", "from": "Station", "data": "/visites",
        "series": [ { "class": "Visite", "x": "jour", "y": "duree" } ], "receive": ["c"] });
    let mut chart = widget(&state, VIEW);
    for list in ["gaps", "thresholds"] {
        if chart[list] == json!([]) {
            chart.as_object_mut().expect("a widget").remove(list);
        }
    }
    assert_eq!(chart, expected);
}

/// The chart keeps its sensor and its period when the configuration changes.
#[test]
fn chart_carried() {
    let (_dir, mut state) = network(|_| ());
    select(&mut state, "T1");
    let around = plot(&state).lines[0][0][0];
    let zoom = ChartIntent::Zoom {
        around,
        factor: 4.0,
    };
    state.dispatch(Intent::chart(VIEW, zoom));
    state.prepare();
    let period = chart(&state).period();
    assert_eq!(period, "31/12/2026 08:00:00 – 31/12/2026 09:00:00");
    configure(&mut state, |json| json["name"] = json!("Autre"));
    state.prepare();
    assert_eq!(chart(&state).period(), period);
    assert_eq!(runs(&state).len(), 2);
}

/// The measurements selected stay so when the configuration changes, and the period does not move.
#[test]
fn selection_carried() {
    let (_dir, mut state) = network(|app| {
        let chart = widget_of(app, VIEW);
        chart["send"] = json!("c");
        chart["followSelection"] = json!(true);
    });
    select(&mut state, "T1");
    let from = plot(&state).lines[0][0][0];
    let (toggle, range) = (false, false);
    let click = ChartIntent::Click {
        at: from,
        toggle,
        range,
    };
    state.dispatch(Intent::chart(VIEW, click));
    state.prepare();
    let selected = plot(&state).selected;
    assert_eq!(selected.points, [[from, 1.0]]);
    // Another period than the one that shows the selection.
    let end = Intent::chart(VIEW, ChartIntent::Move { by: 1e6 });
    let zoom = ChartIntent::Zoom {
        around: from,
        factor: 4.0,
    };
    state.dispatch(Intent::chart(VIEW, zoom));
    state.dispatch(end);
    state.prepare();
    let period = chart(&state).period();
    configure(&mut state, |json| json["name"] = json!("Autre"));
    state.prepare();
    assert_eq!(chart(&state).period(), period);
    state.dispatch(Intent::chart(VIEW, ChartIntent::ShowAll));
    state.prepare();
    assert_eq!(plot(&state).selected, selected);
}

/// A view just added shows the list of the sensor whose measurements, several, are selected in the
/// only view that has a selection: a chart, or a table.
#[test]
fn view_added_beside_a_selection() {
    let table = json!({ "_type_": "Table", "from": "Capteur", "data": "/mesures", "send": "c",
        "receive": ["c"] });
    let empty = json!({ "_type_": "Empty" });
    for (sender, added) in [(VIEW, "mesures"), ("mesures", VIEW)] {
        let widget_for = |id: &str| if id == VIEW { written() } else { table.clone() };
        let (_dir, mut state) = network(|app| {
            *widget_of(app, sender) = widget_for(sender);
            *widget_of(app, added) = empty.clone();
        });
        select(&mut state, "T1");
        if sender == VIEW {
            for (at, toggle) in [("08:00", false), ("09:00", true)] {
                let (at, range) = (crate::chart::tests::at(at), false);
                let click = ChartIntent::Click { at, toggle, range };
                state.dispatch(Intent::chart(VIEW, click));
            }
        } else {
            click_with(&mut state, sender, "08:00", false, false);
            click_with(&mut state, sender, "09:00", true, false);
        }
        state.prepare();
        // The tree, whose sensor is no longer what is selected, is not asked.
        configure(&mut state, |json| {
            *widget_of(json, "arbre") = json!({ "_type_": "Empty" });
            *widget_of(json, added) = widget_for(added);
        });
        assert_eq!(reasons(&mut state), [""; 0]);
        state.prepare();
        if added == VIEW {
            assert_eq!(runs(&state).len(), 2);
            assert_eq!(plot(&state).selected.points.len(), 2);
        } else {
            assert_eq!(selected_names(&state, added), ["08:00", "09:00"]);
        }
    }
}

/// The points placed by another date: all of them, and not the period chosen among the instants.
#[test]
fn period_of_another_axis() {
    let days = [("08:00", "2026-12-01"), ("09:00", "2026-12-31")].map(|(time, day)| {
        let mut reading = reading(time, 1.0);
        reading["jour"] = json!(day);
        reading
    });
    let (_dir, mut state) = network_of(&[sensor("T1", "degC", &days)], |_| ());
    select(&mut state, "T1");
    let around = plot(&state).lines[0][0][0];
    let factor = 4.0;
    state.dispatch(Intent::chart(VIEW, ChartIntent::Zoom { around, factor }));
    configure(&mut state, |json| {
        let widget = widget_of(json, VIEW);
        widget["series"][0]["x"] = json!("jour");
    });
    state.prepare();
    assert_eq!(chart(&state).period(), "01/12/2026 – 31/12/2026");
}

/// A list that starts from another class: that of the object already selected, for a chart as for a
/// table.
#[test]
fn list_of_another_class() {
    let (_dir, mut state) = network(|app| {
        let table = widget_of(app, "mesures");
        (table["from"], table["data"]) = (json!("Station"), json!("/capteurs"));
    });
    super::start::remodel(&mut state, |json| {
        let classes = json["packages"][0]["classes"].as_array_mut();
        let mut classes = classes.expect("the classes").iter_mut();
        let sensor = classes.find(|class| class["name"] == "Capteur");
        let attributes = sensor.expect("a sensor")["attributes"].as_array_mut();
        attributes.expect("attributes").extend([
            json!({ "name": "pose", "type": "Date" }),
            json!({ "name": "rang", "type": "Int" }),
        ]);
    });
    configure(&mut state, |json| {
        *widget_of(json, VIEW) = json!({ "_type_": "Chart", "from": "Station",
            "data": "/capteurs", "receive": ["c"],
            "series": [ { "class": "Capteur", "x": "pose", "y": "rang" } ] });
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    // Their list is that of its station.
    select(&mut state, "T2");
    let count = |state: &AppState| match state.view("mesures") {
        Some(ViewRef::Table(table)) => table.row_count(),
        _ => panic!("a table"),
    };
    state.prepare();
    assert_eq!(count(&state), 2);
    configure(&mut state, |json| {
        *widget_of(json, VIEW) = written();
        let table = widget_of(json, "mesures");
        (table["from"], table["data"]) = (json!("Capteur"), json!("/mesures"));
    });
    state.prepare();
    assert_eq!(runs(&state), [[(10.0, 5.0), (11.0, 6.0)]]);
    assert_eq!(count(&state), 2);
}

/// Selects the view of the chart in the window of design, and shows its series.
fn select_chart(editor: &mut AppState) {
    unfold(editor, "Split : s");
    select_node(editor, "Vue : courbe");
    show_tab(editor, FORM, "Séries");
}

/// Scenario "Attribut renommé".
#[test]
fn attribute_renamed() {
    let (_dir, mut state) = network(|_| ());
    select(&mut state, "T1");
    let editor = design(&mut state);
    unfold(editor, "Classe : Releve");
    rename(editor, "Attribut valeur : Float", "Feature", "mesure");
    assert_eq!(texts(editor, "Series", "y"), ["mesure"]);
    unfold(editor, "Classe : Mesure");
    rename(editor, "Attribut instant : DateTime", "Feature", "quand");
    assert_eq!(texts(editor, "Series", "x"), ["quand"]);
    assert_eq!(texts(editor, "Gap", "start"), ["quand"]);
    no_problem(editor);
    crate::tests::config_paths::follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(runs(&state).len(), 2);
}

/// Scenario "Lacune ajoutée".
#[test]
fn gap_added() {
    let (_dir, mut state) = network(|app| {
        let chart = widget_of(app, VIEW).as_object_mut();
        chart.expect("a widget").remove("gaps");
    });
    select(&mut state, "T1");
    assert!(plot(&state).gaps.is_empty());
    let editor = design(&mut state);
    select_chart(editor);
    add_row(editor, "gaps", 0, "Gap");
    let at = At::Row("gaps", "Gap", 0);
    link(editor, at, "Classe", "Classe : Lacune <- Mesure");
    open(editor, at, "Début");
    choose_row(editor, &["instant"]);
    open(editor, at, "Fin");
    choose_row(editor, &["fin"]);
    applied(&mut state);
    assert_eq!(widget(&state, VIEW)["gaps"], written()["gaps"]);
    assert_eq!(plot(&state).gaps.len(), 1);
}

/// The values of several objects would make one line: a list is not crossed to reach another.
#[test]
fn list_not_crossed() {
    let (_dir, mut state) = network(|_| ());
    let editor = design(&mut state);
    select_chart(editor);
    show_tab(editor, FORM, "Données");
    let station = "Classe : Station";
    link(editor, At::Shown, "Classe de l'objet reçu", station);
    open(editor, At::Shown, "Données");
    let sensors = row_at(editor, &["capteurs"]);
    let sensors = editor.chooser().expect("a dialog").node(sensors);
    assert!(!sensors.expect("a row").expandable);
}

/// Scenarios "Valeur d'une série" and "Données d'une courbe".
#[test]
fn paths_chosen() {
    let (_dir, mut state) = network(|_| ());
    let editor = design(&mut state);
    select_chart(editor);
    open(editor, At::Row("series", "Series", 0), "Valeur");
    for attribute in ["valeur", "instant"] {
        let row = row_at(editor, &[attribute]);
        assert!(
            editor.chooser().expect("a dialog").selectable(row),
            "{attribute}"
        );
    }
    apply_intent(editor, ChooserIntent::Cancel);
    show_tab(editor, FORM, "Données");
    open(editor, At::Shown, "Données");
    assert_eq!(rows(editor), ["Capteur", "  mesures"]);
    choose_row(editor, &["mesures"]);
    assert_eq!(text(editor, At::Shown, "Données"), "/mesures");
}

// --- The thresholds and the colours of the points ---

/// The chart with a threshold at the maximum of each thermometer.
fn with_maximum(app: &mut Json) {
    widget_of(app, VIEW)["thresholds"] =
        json!([ { "_type_": "AttributeThreshold", "of": "Thermometre", "path": "maximum" } ]);
}

/// The chart whose readings of quality `DOUTEUSE` are red.
fn with_style(app: &mut Json) {
    app["styles"] = json!({ "items": [ { "name": "douteux", "color": "#c02020" } ] });
    widget_of(app, VIEW)["series"][0]["style"] = json!({ "rules": [ { "style": "douteux",
        "when": { "_type_": "Compare", "path": "qualite", "op": "EQ", "value": "DOUTEUSE" } } ] });
}

/// A thermometer of maximum 6, with two readings, the second one doubtful; it is selected.
fn thermometer(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let mut doubtful = reading("09:00", 5.0);
    doubtful["qualite"] = json!("DOUTEUSE");
    let mut sensor = sensor("T1", "degC", &[reading("08:00", 1.0), doubtful]);
    (sensor["_type_"], sensor["maximum"]) = (json!("Thermometre"), json!(6.0));
    let (dir, mut state) = network_of(&[sensor], edit);
    select(&mut state, "T1");
    (dir, state)
}

/// The texts of the thresholds drawn.
fn thresholds(state: &AppState) -> Vec<String> {
    let lines = plot(state).thresholds;
    lines.into_iter().map(|line| line.text).collect()
}

/// Scenario "Seuil fixe ajouté".
#[test]
fn fixed_threshold_added() {
    let (_dir, mut state) = thermometer(|_| ());
    let editor = design(&mut state);
    select_chart(editor);
    show_tab(editor, FORM, "Seuils");
    add_row(editor, "thresholds", 0, "FixedThreshold");
    let at = At::Row("thresholds", "FixedThreshold", 0);
    create_text(editor, at, "Texte", "limite");
    type_at(editor, at, "Valeur", "5");
    open(editor, at, "Unité");
    toggle(editor, &["temperature"]);
    choose_row(editor, &["temperature", "degC"]);
    applied(&mut state);
    let expected = json!([ { "_type_": "FixedThreshold", "label": "limite", "value": 5.0,
        "unit": "degC" } ]);
    assert_eq!(widget(&state, VIEW)["thresholds"], expected);
    assert_eq!(thresholds(&state), ["Essai 5 °C"]);
}

/// Scenario "Attribut d'un seuil choisi".
#[test]
fn attribute_of_a_threshold_chosen() {
    let (_dir, mut state) = thermometer(|_| ());
    let editor = design(&mut state);
    select_chart(editor);
    show_tab(editor, FORM, "Seuils");
    add_row(editor, "thresholds", 0, "AttributeThreshold");
    let at = At::Row("thresholds", "AttributeThreshold", 0);
    link(editor, at, "Conteneur", "Classe : Thermometre <- Capteur");
    open(editor, at, "Attribut");
    for attribute in ["maximum", "limite"] {
        let row = row_at(editor, &[attribute]);
        let dialog = editor.chooser().expect("a dialog");
        assert!(dialog.selectable(row), "{attribute}");
    }
    choose_row(editor, &["maximum"]);
    applied(&mut state);
    assert_eq!(plot(&state).thresholds[0].value, 6.0);
}

/// Scenarios "Attribut renommé" of a threshold and "Attribut d'une condition renommé".
#[test]
fn attributes_of_thresholds_and_colors_renamed() {
    let (_dir, mut state) = thermometer(|app| {
        with_maximum(app);
        with_style(app);
    });
    assert_eq!(plot(&state).colored.len(), 1);
    let editor = design(&mut state);
    unfold(editor, "Classe : Thermometre <- Capteur");
    rename(editor, "Attribut maximum : Float", "Feature", "plafond");
    assert_eq!(texts(editor, "AttributeThreshold", "path"), ["plafond"]);
    unfold(editor, "Classe : Releve <- Mesure");
    rename(editor, "Attribut qualite : String", "Feature", "fiabilite");
    assert_eq!(texts(editor, "Compare", "path"), ["fiabilite"]);
    no_problem(editor);
}

/// Scenario "Chemin d'une condition choisi".
#[test]
fn path_of_a_color_chosen() {
    let (_dir, mut state) = thermometer(with_style);
    let editor = design(&mut state);
    select_chart(editor);
    // The conditions are shown with their rule, itself with the series.
    for (list, class) in [("series", "Series"), ("rules", "StyleRule")] {
        let (cell, line) = row(editor, (list, class, 0));
        let intent = holder(editor, list).select_intent(&cell, &line);
        editor.dispatch(intent);
        editor.prepare();
    }
    let condition = At::Row("when", "Compare", 0);
    assert_eq!(text(editor, condition, "Chemin"), "qualite");
    open(editor, condition, "Chemin");
    let quality = row_at(editor, &["qualite"]);
    assert!(editor.chooser().expect("a dialog").selectable(quality));
}
