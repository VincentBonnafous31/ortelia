//! Tests of the units of `app.json` (specification `app-config`, "Unités déclarées").

mod common;

use common::{check_with, directory_model, test_file};
use ortelia_config::{AppFile, CheckedApp, ConfigError};
use serde_json::{Value, json};

/// The `app.json` of the directory with the section `units`.
fn directory(units: &Value) -> Value {
    let mut app: Value = serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    app["units"] = units.clone();
    app
}

fn checked(units: &Value) -> CheckedApp {
    check_with(&directory(units), &directory_model()).expect("check")
}

/// `value` of the unit `from` in the unit `to`, by the units of `app`.
fn converted(app: &CheckedApp, value: f64, from: &str, to: &str) -> f64 {
    let find = |name| app.units.find(name).expect(name);
    let conversion = app.units.conversion(find(from), find(to));
    conversion.expect("two units").convert(value)
}

/// Scenario "Grandeur nouvelle"; without label, the quantity has none.
#[test]
fn new_quantity() {
    let app = checked(&json!({ "quantities": [ { "name": "debit", "units": [
        { "name": "m3/s" },
        { "name": "L/s", "symbol": "l/s", "factor": 0.001 }
    ] } ] }));
    assert_eq!(converted(&app, 10.0, "m3/s", "L/s"), 10_000.0);
    let flow = app.units.quantities.last().expect("a quantity");
    assert_eq!(flow.name, "debit");
    assert_eq!(flow.label, None);
    assert_eq!(flow.units[0].symbol, "m3/s");
}

/// Scenario "Unité ajoutée à une grandeur": those of Ortelia stay, before it.
#[test]
fn unit_added_to_a_quantity() {
    let app = checked(&json!({
        "quantities": [ { "name": "distance", "units": [ { "name": "ft", "factor": 0.3048 } ] } ],
        "shown": [ { "unit": "ft" } ]
    }));
    assert_eq!(converted(&app, 100.0, "ft", "m"), 30.48);
    let distance = &app.units.quantities[app.units.find_quantity("distance").expect("distance")];
    assert_eq!(distance.units.len(), 6);
    assert_eq!(distance.shown, Some(5));
}

/// Scenario "Écriture par défaut": the coordinates alone.
#[test]
fn coordinates_by_default() {
    let app = checked(&json!({ "coordinates": "dms" }));
    let shown = (app.units.quantities.iter())
        .filter_map(|q| Some((q.name.as_str(), q.units[q.shown?].name.as_str())));
    assert_eq!(shown.collect::<Vec<_>>(), [("coordinate", "dms")]);
    let unknown = directory(&json!({ "coordinates": "utm" })).to_string();
    assert!(AppFile::parse(&unknown).is_err());
}

/// Without section, and with an empty one: the units of Ortelia, none declared as shown.
#[test]
fn units_of_ortelia_alone() {
    let without = check_with(&directory(&Value::Null), &directory_model()).expect("check");
    assert_eq!(without.units, checked(&json!({})).units);
    assert!(without.units.quantities.iter().all(|q| q.shown.is_none()));
}

/// Scenarios "Unité déjà connue", "Facteur nul", "Deux unités affichées" and "Unité affichée
/// inconnue", and the other faults: each one at its place, by its name.
#[test]
fn faults() {
    let s = |text: &str| text.to_owned();
    let one = |name: &str| json!([ { "name": name } ]);
    let quantities = |list: Value| json!({ "quantities": list });
    for (units, error, at) in [
        (
            quantities(json!([ { "name": "hauteur", "units": one("m") } ])),
            ConfigError::DuplicateUnit { unit: s("m") },
            "units.quantities[0].units[0].name",
        ),
        (
            quantities(json!([ { "name": "hauteur", "units": [
                { "name": "ft", "factor": 0 } ] } ])),
            ConfigError::UnitFactor { unit: s("ft") },
            "units.quantities[0].units[0].factor",
        ),
        (
            quantities(json!([ { "name": "vitesse", "units": [] } ])),
            ConfigError::EmptyQuantity {
                quantity: s("vitesse"),
            },
            "units.quantities[0].units",
        ),
        (
            quantities(json!([
                { "name": "vitesse", "units": one("mach") }, { "name": "vitesse", "units": one("fpm") }
            ])),
            ConfigError::DuplicateQuantity {
                quantity: s("vitesse"),
            },
            "units.quantities[1].name",
        ),
        (
            quantities(json!([ { "name": "coordinate", "units": one("grad") } ])),
            ConfigError::ReservedQuantity {
                quantity: s("coordinate"),
            },
            "units.quantities[0].name",
        ),
        (
            quantities(json!([ { "name": "", "units": one("mach") } ])),
            ConfigError::EmptyUnitName,
            "units.quantities[0].name",
        ),
        (
            quantities(json!([ { "name": "vitesse", "units": one("") } ])),
            ConfigError::EmptyUnitName,
            "units.quantities[0].units[0].name",
        ),
        (
            json!({ "shown": [ { "unit": "km" }, { "unit": "K" }, { "unit": "m" } ] }),
            ConfigError::TwoShownUnits {
                quantity: s("distance"),
            },
            "units.shown[2].unit",
        ),
        (
            json!({ "shown": [ { "unit": "parsec" } ] }),
            ConfigError::UnknownUnit { unit: s("parsec") },
            "units.shown[0].unit",
        ),
    ] {
        let found = (AppFile::parse(&directory(&units).to_string()).expect("parse"))
            .check_located(&directory_model())
            .expect_err("errors");
        let [found] = &found[..] else {
            panic!("{found:?}");
        };
        assert_eq!((&found.what, found.at.to_string().as_str()), (&error, at));
    }
}

/// The label of a quantity is a text of the application: missing, it is reported.
#[test]
fn label_of_a_quantity() {
    let units = json!({ "quantities": [
        { "name": "distance", "label": "grandeur-distance", "units": [ { "name": "ft" } ] } ] });
    let mut app = directory(&units);
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    labels.push(json!({ "_type_": "TextLabel", "key": "grandeur-distance",
        "texts": [ { "lang": "fr", "text": "Longueur" }, { "lang": "en", "text": "Length" } ] }));
    let checked = check_with(&app, &directory_model()).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let place = checked.units.find_quantity("distance").expect("distance");
    let label = checked.units.quantities[place].label.as_deref();
    assert_eq!(label, Some("grandeur-distance"));
}
