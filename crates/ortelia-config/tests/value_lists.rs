//! Tests of the attributes with several values in `app.json` (specification `app-config`): where they
//! can be cited, and where a single value is read.

mod common;

use std::sync::Arc;

use common::{check_with, compile, single_error};
use ortelia_config::{
    ChartProposal, CheckedApp, CheckedElement, CheckedWidget, ConfigError, Shown,
};
use ortelia_model::metamodel::Model;
use serde_json::{Value, json};

/// The stations and the sheets of a network. Every list of values has a plural name.
const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "r", "classes": [
    { "name": "Reseau", "attributes": [
        { "name": "limite", "type": "Float" },
        { "name": "limites", "type": "Float", "upperBound": -1 } ],
      "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 },
        { "name": "fiches", "type": "Fiche", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [
        { "name": "nom", "type": "String" },
        { "name": "jours", "type": "Date", "upperBound": -1 },
        { "name": "jour", "type": "Date" },
        { "name": "seuils", "type": "Float", "upperBound": -1, "unit": "m" },
        { "name": "valeur", "type": "Float" },
        { "name": "tags", "type": "String", "upperBound": -1 },
        { "name": "options", "type": "Boolean", "upperBound": -1 },
        { "name": "niveaux", "type": "Niveau", "upperBound": -1 } ] },
    { "name": "Fiche", "attributes": [
        { "name": "id", "type": "String", "identifier": true },
        { "name": "chemins", "type": "String", "upperBound": -1 } ],
      "references": [ { "name": "fiches", "type": "Fiche", "upperBound": -1 } ] } ],
  "enums": [ { "name": "Niveau", "literals": [ { "name": "JAUNE" }, { "name": "ORANGE" } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    compile(MODEL)
}

/// The application whose presentations are `presentations`, with a view `widget`.
fn app(presentations: Value, widget: Value) -> Value {
    json!({ "formatVersion": "0.73", "id": "r", "name": "R", "styles": {}, "actions": {},
        "icons": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "t", "texts": [ { "lang": "fr", "text": "{nom} ({tags}, {options})" } ] },
            { "_type_": "TextLabel", "key": "zero", "texts": [ { "lang": "fr", "text": "nul" } ] } ] },
        "model": { "file": "m.model.json", "root": "Reseau" },
        "presentations": { "items": presentations },
        "window": { "content": { "_type_": "View", "id": "v", "widget": widget } } })
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(app, &model())
}

/// The check of an application whose presentation of `Station` has the keys of `keys`.
fn check_station(mut keys: Value) -> Result<CheckedApp, Vec<ConfigError>> {
    keys["class"] = json!("Station");
    let table = json!({ "_type_": "Table", "data": "/stations" });
    check(&app(json!([keys]), table))
}

/// Scenario "Colonne et libellé", with an initial sort, a field and a condition.
#[test]
fn places_that_accept_a_list() {
    let condition =
        json!({ "_type_": "Compare", "path": "tags", "op": "CONTAINS", "value": "vent" });
    check_station(json!({
        "label": { "text": "t" },
        "table": { "columns": [ { "path": "tags" }, { "path": "seuils", "unit": "km", "decimals": 1 },
                                { "path": "options" }, { "path": "niveaux" } ],
                   "sort": [ { "path": "seuils" } ] },
        "form": { "elements": [ { "_type_": "Field", "path": "tags", "visible": condition } ] }
    }))
    .expect("accepted");
    check_station(json!({ "label": { "path": "options" } })).expect("accepted");
}

/// Scenario "Série d'une courbe", with the other attributes that a chart reads.
#[test]
fn chart() {
    let chart = |series: Value, gap: Value, threshold: &str| {
        check(&app(
            json!([]),
            json!({ "_type_": "Chart", "data": "/stations", "series": [series], "gaps": [gap],
                "thresholds": [ { "_type_": "AttributeThreshold", "of": "Reseau", "path": threshold } ] }),
        ))
    };
    let series = |x: &str, y: &str| json!({ "class": "Station", "x": x, "y": y });
    let gap = |start: &str, end: &str| json!({ "class": "Station", "start": start, "end": end });
    chart(series("jour", "valeur"), gap("jour", "jour"), "limite").expect("accepted");
    for (checked, attribute) in [
        (
            chart(series("jour", "seuils"), gap("jour", "jour"), "limite"),
            "seuils",
        ),
        (
            chart(series("jours", "valeur"), gap("jour", "jour"), "limite"),
            "jours",
        ),
        (
            chart(series("jour", "valeur"), gap("jours", "jour"), "limite"),
            "jours",
        ),
        (
            chart(series("jour", "valeur"), gap("jour", "jours"), "limite"),
            "jours",
        ),
        (
            chart(series("jour", "valeur"), gap("jour", "jour"), "limites"),
            "limites",
        ),
    ] {
        let error = single_error(checked, &["`v`", attribute, "several values"]);
        assert!(matches!(error, ConfigError::ChartList { .. }), "{error:?}");
    }
}

/// A chart proposed reads single values, though the lists come first.
#[test]
fn chart_proposed() {
    let model = model();
    let station = model.class_id("Station").expect("Station");
    let proposal = ChartProposal::of(&model, station).expect("a proposal");
    let read = [proposal.series.x, proposal.series.y].map(|attr| model.attribute(attr).name());
    assert_eq!(read, ["jour", "valeur"]);
    let sheet = model.class_id("Fiche").expect("Fiche");
    assert!(ChartProposal::of(&model, sheet).is_none());
}

/// Scenario "Sélecteur", with the other keys that change a single value.
#[test]
fn described_by_a_chooser() {
    for (key, value) in [
        ("chooser", json!("absent")),
        ("creator", json!("absent")),
        ("editable", json!(true)),
        ("editable", json!(false)),
    ] {
        let checked = check_station(json!({ "features": [ { "path": "tags", key: value } ] }));
        let error = single_error(checked, &["Station", "tags", key]);
        assert!(
            matches!(error, ConfigError::FeatureList { .. }),
            "{error:?}"
        );
    }
}

/// Scenario "Valeurs décrites": each one is of the type of an element.
#[test]
fn described_values() {
    let described = |value: &str| {
        let values = json!([ { "value": value, "label": "zero" } ]);
        check_station(json!({ "features": [ { "path": "seuils", "values": values } ] }))
    };
    described("0").expect("accepted");
    single_error(described("x"), &["Station", "seuils"]);
}

/// Scenario "Liste de nombres", and the widget by default of each list.
#[test]
fn widgets() {
    let field = |path: &str, widget: &str| {
        let widget = json!({ "_type_": widget });
        check_station(json!({ "form": { "elements": [
            { "_type_": "Field", "path": path, "widget": widget } ] } }))
    };
    for path in ["tags", "seuils", "options", "niveaux", "jours"] {
        field(path, "TextField").expect("accepted");
    }
    for (path, widget) in [
        ("seuils", "NumberField"),
        ("options", "CheckBox"),
        ("niveaux", "ComboBox"),
        ("tags", "TextArea"),
        ("jours", "DateField"),
    ] {
        let error = single_error(field(path, widget), &[path, widget]);
        assert!(
            matches!(error, ConfigError::WidgetMismatch { .. }),
            "{error:?}"
        );
    }

    let app = check_station(json!({ "form": { "elements": [
        { "_type_": "Field", "path": "seuils" }, { "_type_": "Field", "path": "options" } ] } }));
    let app = app.expect("accepted");
    let presentation = app.presentations().values().next().expect("one");
    for element in &presentation.form.as_ref().expect("a form").elements {
        let CheckedElement::Field(field) = element else {
            panic!("{element:?}")
        };
        assert!(matches!(field.shown, Shown::Attribute(_)));
        assert_eq!(field.widget, CheckedWidget::TextField);
    }
}

/// The attributes that hold a path: that of an image, and the one that a box fills in a tree.
#[test]
fn paths_of_files() {
    let several = |checked, cited: &[&str]| {
        let error = single_error(checked, cited);
        assert!(
            matches!(error, ConfigError::SeveralValues { .. }),
            "{error:?}"
        );
    };
    several(
        check_station(json!({ "icon": { "image": "tags" } })),
        &["Station.tags", "several values"],
    );

    let form = json!({ "_type_": "Tree", "data": "/" });
    let mut images = app(json!([]), form.clone());
    images["choosers"] = json!([ { "_type_": "ImageChooser", "id": "image", "target": "/fiches",
        "class": "Fiche", "file": "chemins", "folder": "images" } ]);
    several(check(&images), &["Fiche.chemins"]);

    let tree = json!({ "_type_": "ContentTree", "fill": { "label": "zero", "class": "Fiche",
        "attribute": "chemins", "chooser": "chemin" } });
    let mut filled = app(
        json!([ { "class": "Reseau", "form": { "elements": [
            { "_type_": "Field", "path": "fiches", "widget": tree } ] } } ]),
        form,
    );
    filled["choosers"] = json!([ { "_type_": "TreeChooser", "id": "chemin", "source": "/",
        "result": "Path", "selectable": [ { "class": "Fiche" } ] } ]);
    several(check(&filled), &["Fiche.chemins"]);
}
