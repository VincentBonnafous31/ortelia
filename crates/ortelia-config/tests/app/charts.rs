//! The charts: their list, their series and their gaps.

use super::*;

/// The errors of the check of an application of the weather network whose view `courbe` is the chart
/// `widget`, with their places.
fn chart_errors(widget: &str) -> Vec<(String, String)> {
    match chart_app(widget).check_located(&network_model()) {
        Ok(_) => Vec::new(),
        Err(errors) => (errors.into_iter())
            .map(|error| (error.at.to_string(), error.what.to_string()))
            .collect(),
    }
}

fn chart_app(widget: &str) -> AppFile {
    let text = format!(
        r#"{{ "formatVersion": "0.71", "id": "test", "name": "Test", "presentations": {{}}, "icons": {{}},
             "styles": {{}}, "actions": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
             "channels": [ {{ "id": "c" }} ], "model": {{ "file": "m.model.json", "root": "Reseau" }},
             "window": {{ "content": {{ "_type_": "View", "id": "courbe", "widget": {widget} }} }} }}"#
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The chart of the measurements of the sensor received, with these series and these gaps.
fn chart(series: &str, gaps: &str) -> String {
    format!(
        r#"{{ "_type_": "Chart", "from": "Capteur", "data": "/mesures", "receive": ["c"],
             "series": [{series}], "gaps": [{gaps}] }}"#
    )
}

const SERIES: &str = r#"{ "class": "Releve", "x": "instant", "y": "valeur" }"#;
const GAP: &str = r#"{ "class": "Lacune", "start": "instant", "end": "fin" }"#;

/// Asserts that the check of `widget` gives one error, at `at`, whose message cites all of `cited`.
fn error(widget: &str, at: &str, cited: &[&str]) {
    let errors = chart_errors(widget);
    let [(place, message)] = &errors[..] else {
        panic!("one error expected: {errors:?}");
    };
    let widget = "window.content.widget.";
    assert_eq!(place.strip_prefix(widget), Some(at), "{message}");
    assert!(cited.iter().all(|c| message.contains(c)), "{message}");
}

/// Scenarios "Mesures du capteur reçu", "Attribut hérité" and "Lacune complète".
#[test]
fn chart_of_the_measurements() {
    let model = network_model();
    let app = chart_app(&chart(SERIES, GAP));
    let checked = app.check(&model).expect("check");
    let views = checked.window.views();
    let [CheckedView::Chart(view)] = &views[..] else {
        panic!("a chart: {views:?}");
    };
    let class = |name: &str| model.class_id(name).expect(name);
    let attribute = |of: &str, name: &str| model.class(class(of)).attribute(name).expect(name);
    assert_eq!(view.from, Some(class("Capteur")));
    assert_eq!(
        view.series,
        [CheckedSeries {
            class: class("Releve"),
            x: attribute("Mesure", "instant"),
            y: attribute("Releve", "valeur"),
        }]
    );
    assert_eq!(
        view.gaps,
        [CheckedGap {
            class: class("Lacune"),
            start: attribute("Mesure", "instant"),
            end: Some(attribute("Lacune", "fin")),
        }]
    );
    // The end of a gap is optional, as are the gaps.
    let without_end = r#"{ "class": "Lacune", "start": "instant" }"#;
    assert_eq!(chart_errors(&chart(SERIES, without_end)), []);
    let without_gaps = chart(SERIES, "").replace(r#", "gaps": []"#, "");
    assert_eq!(chart_errors(&without_gaps), []);
}

/// Scenarios "Courbe qui envoie", "Canal inconnu", "Courbe qui suit la sélection" and "Courbe qui
/// suit sans canal reçu".
#[test]
fn channels_of_a_chart() {
    let whole = chart(SERIES, GAP);
    let with = |keys: &str| whole.replace(r#""data""#, &format!(r#"{keys}, "data""#));
    let both = with(r#""send": "c", "followSelection": true"#);
    let checked = chart_app(&both).check(&network_model()).expect("check");
    let [CheckedView::Chart(view)] = &checked.window.views()[..] else {
        panic!("a chart");
    };
    assert_eq!(view.follow_selection, Some(true));
    let [channel] = &checked.channels[..] else {
        panic!("a channel");
    };
    assert_eq!(channel.senders, ["courbe"]);
    assert_eq!(channel.receivers, ["courbe"]);

    let errors = chart_errors(&with(r#""send": "autre""#));
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = &errors[0].1;
    assert!(message.contains("courbe") && message.contains("autre"));
    // From the root: `followSelection` alone needs a channel.
    let deaf = with(r#""followSelection": false"#)
        .replace(r#""receive": ["c"],"#, "")
        .replace(r#""from": "Capteur", "#, "")
        .replace("/mesures", "/stations");
    let errors = chart_errors(&deaf);
    let follow = (errors.iter()).find(|(at, _)| at.ends_with(".followSelection"));
    let (_, message) = follow.expect("an error of the button");
    assert!(message.contains("courbe") && message.contains("followSelection"));
}

/// Scenario "Courbe sans données", and a series without value.
#[test]
fn keys_of_a_chart() {
    let refused = |widget: &str, key: &str| {
        let message = content_parse_error(&format!(
            r#"{{ "_type_": "View", "id": "courbe", "widget": {widget} }}"#
        ));
        assert!(message.contains(&format!("`{key}`")), "{message}");
    };
    let whole = chart(SERIES, GAP);
    refused(&whole.replace(r#""data": "/mesures", "#, ""), "data");
    refused(&whole.replace(r#", "y": "valeur""#, ""), "y");
}

/// Scenarios "Liste traversée" and "Départ sans canal reçu", and a path that is not a list.
#[test]
fn data_of_a_chart() {
    let whole = chart(SERIES, GAP);
    let from_root = whole.replace(
        r#""from": "Capteur", "data": "/mesures""#,
        r#""data": "/x""#,
    );
    let traversed = from_root.replace("/x", "/stations/interventions");
    error(&traversed, "data", &["courbe", "stations"]);
    let unreceived = whole.replace(r#""receive": ["c"],"#, "");
    error(&unreceived, "from", &["courbe", "from"]);
    let emprise = whole
        .replace("Capteur", "ZoneAlerte")
        .replace("/mesures", "/emprise");
    error(&emprise, "data", &["courbe", "emprise"]);
}

/// Scenarios "Sans série" and "Deux séries".
#[test]
fn one_series() {
    error(&chart("", GAP), "series", &["courbe", "series"]);
    let two = format!("{SERIES}, {SERIES}");
    error(&chart(&two, GAP), "series", &["courbe", "series", "2"]);
}

/// Scenarios "Classe étrangère à la liste", "Attribut inconnu", "Valeur qui n'est pas un nombre" and
/// "Fin qui n'est pas un instant".
#[test]
fn names_of_a_chart() {
    let series = |from: &str, to: &str| chart(&SERIES.replace(from, to), GAP);
    let at = |key: &str| format!("series[0].{key}");
    error(
        &series("Releve", "Station"),
        &at("class"),
        &["courbe", "Station", "Mesure"],
    );
    error(
        &series("Releve", "Relevé"),
        &at("class"),
        &["courbe", "Relevé"],
    );
    error(&series("Releve", "Mesure"), &at("y"), &["Mesure", "valeur"]);
    error(
        &series("valeur", "qualite"),
        &at("y"),
        &["courbe", "qualite"],
    );
    error(
        &series("instant", "valeur"),
        &at("x"),
        &["courbe", "valeur"],
    );

    let gap = |from: &str, to: &str| chart(SERIES, &GAP.replace(from, to));
    error(&gap("fin", "cause"), "gaps[0].end", &["courbe", "cause"]);
    error(
        &gap("instant", "debut"),
        "gaps[0].start",
        &["Lacune", "debut"],
    );
    // Both attributes of a series are checked at once.
    let both = SERIES.replace("instant", "a").replace("valeur", "b");
    assert_eq!(chart_errors(&chart(&both, GAP)).len(), 2);
}
