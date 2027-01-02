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
        r#"{{ "formatVersion": "0.73", "id": "test", "name": "Test", "presentations": {{}}, "icons": {{}},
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
            style: None,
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

/// The chart of the measurements, with these thresholds, and `style` in its series.
fn with_thresholds(thresholds: &str, style: &str) -> String {
    let series = SERIES.replace(" }", &format!("{style} }}"));
    chart(&series, "").replace(r#""gaps": []"#, &format!(r#""thresholds": [{thresholds}]"#))
}

/// The model of the network, whose measurements have the unit `unit`: `""`, a key of the model.
fn measured_in(unit: &str) -> Arc<Model> {
    let text = test_file("reseau-meteo/reseau.model.json");
    let value = r#""name": "valeur", "type": "Float""#;
    assert!(text.contains(value), "the values of the measurements");
    let text = text.replace(value, &format!("{value}{unit}"));
    // The unit that a sensor gives to its measurements.
    let rate = r#"{ "name": "frequence_s", "type": "Int", "unit": "s" }"#;
    compile(&text.replace(
        rate,
        &format!(r#"{rate}, {{ "name": "unite", "type": "String" }}"#),
    ))
}

const UNIT_OF_SENSOR: &str = r#", "unitFrom": { "of": "Capteur", "path": "unite" }"#;
const CELSIUS: &str = r#", "unit": "degC""#;

/// An application whose chart is `widget`, with the text and the style that the thresholds cite.
fn styled_app(widget: &str) -> AppFile {
    let mut app = chart_app(widget);
    let text = r##"{ "items": [ { "name": "gel", "color": "#2f7fd6" } ] }"##;
    app.styles = serde_json::from_str(text).expect("the styles");
    let text = r#"[ { "_type_": "TextLabel", "key": "seuil-gel",
                      "texts": [ { "lang": "fr", "text": "Gel" } ] } ]"#;
    app.labels.items = serde_json::from_str(text).expect("the texts");
    app
}

/// Asserts that the check of `widget` against `model` gives one error, at `at` of the widget, whose
/// message cites the view and `cited`.
fn refused(widget: &str, model: &Model, at: &str, cited: &str) {
    let errors = (styled_app(widget).check_located(model)).expect_err("an error");
    let [error] = &errors[..] else {
        panic!("one error expected: {errors:?}");
    };
    let message = error.what.to_string();
    let place = format!("window.content.widget.{at}");
    assert_eq!(error.at.to_string(), place, "{message}");
    assert!(message.contains(cited), "{message}");
    assert!(message.contains("courbe"), "{message}");
}

const FROST: &str = r#"{ "_type_": "FixedThreshold", "label": "seuil-gel", "value": 0,
                         "unit": "degC", "style": "gel" }"#;
const MAXIMUM: &str =
    r#"{ "_type_": "AttributeThreshold", "of": "Thermometre", "path": "plage_max" }"#;

/// Scenarios "Deux sortes de seuils", "Sous-classe de l'objet reçu" and "Style d'un seuil seul".
#[test]
fn thresholds_of_a_chart() {
    let model = measured_in(UNIT_OF_SENSOR);
    let app = styled_app(&with_thresholds(&format!("{FROST}, {MAXIMUM}"), ""));
    let checked = app.check(&model).expect("check");
    // Neither the text nor the style is reported as unused.
    let unused =
        |warning: &ConfigWarning| !matches!(warning, ConfigWarning::ChannelWithoutSender { .. });
    assert!(
        !warnings(&checked).iter().any(unused),
        "{:?}",
        checked.warnings
    );
    let [CheckedView::Chart(view)] = &checked.window.views()[..] else {
        panic!("a chart");
    };
    let sensor = model.class_id("Thermometre").expect("Thermometre");
    let maximum = model.class(sensor).attribute("plage_max");
    let [frost, own] = &view.thresholds[..] else {
        panic!("two thresholds: {:?}", view.thresholds);
    };
    assert_eq!(
        frost.level,
        ThresholdLevel::Fixed {
            label: "seuil-gel".into(),
            value: 0.0,
            unit: Some("degC".into()),
        }
    );
    let color = frost.style.expect("the style of the frost").color;
    assert_eq!(color, Some(Color([0x2f, 0x7f, 0xd6])));
    assert_eq!(
        own.level,
        ThresholdLevel::Attribute {
            of: sensor,
            attr: maximum.expect("plage_max"),
        }
    );
    assert_eq!(own.style, None);
}

/// Scenario "Sorte inconnue", and the keys that a threshold must have.
#[test]
fn keys_of_a_threshold() {
    let error = |threshold: &str| {
        let widget = with_thresholds(threshold, "");
        content_parse_error(&format!(
            r#"{{ "_type_": "View", "id": "courbe", "widget": {widget} }}"#
        ))
    };
    let unknown = error(&MAXIMUM.replace("AttributeThreshold", "Threshold"));
    assert!(unknown.contains("`Threshold`"), "{unknown}");
    let without_label = error(&FROST.replace(r#""label": "seuil-gel", "#, ""));
    assert!(without_label.contains("`label`"), "{without_label}");
    let mixed = error(&MAXIMUM.replace(r#""path""#, r#""value": 0, "path""#));
    assert!(mixed.contains("`value`"), "{mixed}");
}

/// Scenarios "Classe qui ne contient pas les mesures" and "Attribut qui n'est pas un nombre", and
/// unknown names.
#[test]
fn attribute_of_a_threshold() {
    let model = measured_in(UNIT_OF_SENSOR);
    let widget = |from: &str, to: &str| with_thresholds(&MAXIMUM.replace(from, to), "");
    let refused = |from: &str, to: &str, at: &str| refused(&widget(from, to), &model, at, to);
    refused("Thermometre", "ZoneAlerte", "thresholds[0].of");
    refused("Thermometre", "Thermo", "thresholds[0].of");
    refused("plage_max", "unite", "thresholds[0].path");
    refused("plage_max", "maximum", "thresholds[0].path");
    // A container of the sensor, and an attribute of a super class.
    let station = widget("Thermometre", "Station").replace("plage_max", "altitude");
    assert!(styled_app(&station).check(&model).is_ok());
    let inherited = widget("plage_max", "frequence_s");
    assert!(styled_app(&inherited).check(&model).is_ok());
}

/// Scenarios "Unité absente", "Unité inconnue", "Autre grandeur que le modèle" and "Unité du modèle
/// par défaut".
#[test]
fn unit_of_a_threshold() {
    let frost = |unit: &str| with_thresholds(&FROST.replace(r#""unit": "degC","#, unit), "");
    let (read, celsius, none) = (
        measured_in(UNIT_OF_SENSOR),
        measured_in(CELSIUS),
        measured_in(""),
    );
    let at = "thresholds[0].unit";
    refused(&frost(""), &read, at, "unit");
    for model in [&read, &celsius, &none] {
        refused(&frost(r#""unit": "celsius","#), model, at, "`celsius`");
    }
    let speed = frost(r#""unit": "m/s","#);
    refused(&speed, &celsius, at, "`m/s`");
    // Read in the data: known when it is drawn.
    assert!(styled_app(&speed).check(&read).is_ok());

    for unit in ["", r#""unit": "K","#] {
        assert!(styled_app(&frost(unit)).check(&celsius).is_ok(), "{unit}");
    }
    // Numbers without unit.
    assert!(styled_app(&frost("")).check(&none).is_ok());
    refused(&frost(r#""unit": "degC","#), &none, at, "`degC`");

    // The unit of an attribute.
    let own = |path: &str| with_thresholds(&MAXIMUM.replace("plage_max", path), "");
    let at = "thresholds[0].path";
    assert!(styled_app(&own("plage_max")).check(&celsius).is_ok());
    refused(&own("frequence_s"), &celsius, at, "`s`");
    refused(&own("plage_max"), &none, at, "`degC`");
}

/// A coordinate and another angle compare: a unit is looked up by its name to be drawn.
#[test]
fn threshold_of_coordinates() {
    let text = test_file("reseau-meteo/reseau.model.json");
    let replaced = |text: &str, from: &str, to: &str| {
        assert!(text.contains(from), "{from}");
        text.replace(from, to)
    };
    let types = r#""dataTypes": ["#;
    let latitude = r#"{ "name": "Latitude", "unit": "deg", "coordinate": "latitude",
        "baseType": "Float" },"#;
    let text = replaced(&text, types, &format!("{types}{latitude}"));
    let model = compile(&replaced(
        &text,
        r#""name": "valeur", "type": "Float""#,
        r#""name": "valeur", "type": "Latitude""#,
    ));
    let read = |path: &str| with_thresholds(&MAXIMUM.replace("plage_max", path), "");
    let station = read("latitude").replace("Thermometre", "Station");
    assert!(styled_app(&station).check(&model).is_ok());
    refused(&read("plage_max"), &model, "thresholds[0].path", "`degC`");
}

/// Scenarios "Style d'un seuil inconnu", "Règle sur la qualité", "Style inconnu", "Condition sur un
/// attribut inconnu" and "Section vide".
#[test]
fn styles_of_a_chart() {
    let model = measured_in(UNIT_OF_SENSOR);
    refused(
        &with_thresholds(&FROST.replace(r#""gel""#, r#""gele""#), ""),
        &model,
        "thresholds[0].style",
        "`gele`",
    );

    let rule = r#", "style": { "rules": [ { "style": "gel", "when":
        { "_type_": "Compare", "path": "qualite", "op": "EQ", "value": "DOUTEUSE" } } ] }"#;
    let checked = (styled_app(&with_thresholds("", rule)).check(&model)).expect("check");
    let [CheckedView::Chart(view)] = &checked.window.views()[..] else {
        panic!("a chart");
    };
    let style = view.series[0].style.as_ref().expect("the style");
    assert_eq!((style.default_style, style.rules.len()), (None, 1));

    let empty = with_thresholds("", r#", "style": {}"#);
    refused(&empty, &model, "series[0].style", "series[0].style");
    let refused = |from: &str, to: &str, at: &str| {
        let widget = with_thresholds("", &rule.replace(from, to));
        let cited = to.trim_matches('"');
        refused(&widget, &model, &format!("series[0].style.{at}"), cited);
    };
    refused(r#""gel""#, r#""douteux""#, "rules[0].style");
    refused("qualite", "fiabilite", "rules[0].when.path");
}
