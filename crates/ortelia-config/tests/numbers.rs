//! Tests of the unit and of the decimals of a field and of a column (specification `app-config`,
//! "Réglages d'un nombre vérifiés").

mod common;

use common::{check_with, compile, single_error};
use ortelia_config::{
    AppFile, CheckedApp, CheckedElement, CheckedWidget, ConfigError, NumberLook, UnitPlace,
};
use serde_json::{Value, json};

/// A station holds sensors, which give their unit to their measurements.
const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
    { "name": "Station", "attributes": [
        { "name": "nom", "type": "String" },
        { "name": "altitude", "type": "Int", "unit": "m" },
        { "name": "pression", "type": "Float", "unit": "hPa" } ],
      "references": [ { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Capteur", "attributes": [ { "name": "unite", "type": "String" } ],
      "references": [ { "name": "releves", "type": "Releve", "upperBound": -1 } ] },
    { "name": "Releve", "attributes": [ { "name": "valeur", "type": "Float",
        "unitFrom": { "of": "Capteur", "path": "unite" } } ] } ] } ] }"#;

/// The application with the presentation `presentation`.
fn app(presentation: &Value) -> Value {
    json!({ "formatVersion": "0.68", "id": "a", "name": "A", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "m.model.json", "root": "Station" },
        "presentations": { "items": [ presentation ] },
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Form" } } } })
}

fn check(presentation: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(&app(presentation), &compile(MODEL))
}

/// `value` with the keys of `options`.
fn with(mut value: Value, options: &Value) -> Value {
    for (key, option) in options.as_object().expect("an object") {
        value[key] = option.clone();
    }
    value
}

/// The presentation of `class` whose form shows `path` by a `NumberField` with `options`.
fn field(class: &str, path: &str, options: &Value) -> Value {
    let widget = with(json!({ "_type_": "NumberField" }), options);
    json!({ "class": class, "form": { "elements": [
        { "_type_": "Field", "path": path, "widget": widget } ] } })
}

/// The presentation of `class` whose table has the column `path` with `options`.
fn column(class: &str, path: &str, options: &Value) -> Value {
    json!({ "class": class, "table": { "columns": [ with(json!({ "path": path }), options) ] } })
}

fn look(unit: Option<&str>, decimals: Option<usize>) -> NumberLook {
    NumberLook {
        unit: unit.map(str::to_owned),
        decimals,
    }
}

/// The options of a field, then those of a column.
#[test]
fn options_of_a_number() {
    let widget = |options: &Value| {
        let checked = check(&field("Station", "altitude", options)).expect("check");
        let presentation = checked.presentations().values().next().expect("one");
        match &presentation.form.as_ref().expect("form").elements[..] {
            [CheckedElement::Field(field)] => field.widget.clone(),
            other => panic!("{other:?}"),
        }
    };
    let number = |look, place| CheckedWidget::NumberField { look, place };
    assert_eq!(
        widget(&json!({ "unit": "km", "decimals": 2, "unitPlace": "list" })),
        number(look(Some("km"), Some(2)), UnitPlace::List)
    );
    assert_eq!(
        widget(&json!({ "unitPlace": "after" })),
        number(look(None, None), UnitPlace::After)
    );
    assert_eq!(
        widget(&json!({})),
        number(look(None, None), UnitPlace::Label)
    );
    let options = json!({ "unit": "km", "decimals": 0 });
    let checked = check(&column("Station", "altitude", &options)).expect("check");
    let presentation = checked.presentations().values().next().expect("one");
    let columns = &presentation.table.as_ref().expect("table").columns;
    assert_eq!(columns[0].look, look(Some("km"), Some(0)));
}

/// Scenarios "Unité d'une autre grandeur", "Attribut sans unité connue", "Unité lue sur un
/// conteneur" and "Trop de décimales": the same for a field and for a column.
#[test]
fn refused_options() {
    let s = |text: &str| text.to_owned();
    let other = |path: &str, unit: &str| ConfigError::OtherQuantity {
        class: s("Station"),
        path: s(path),
        unit: s(unit),
    };
    for (class, path, options, error, cited) in [
        (
            "Station",
            "altitude",
            json!({ "unit": "K" }),
            other("altitude", "K"),
            ["altitude", "K"],
        ),
        (
            "Station",
            "altitude",
            json!({ "unit": "ft" }),
            other("altitude", "ft"),
            ["altitude", "ft"],
        ),
        (
            "Station",
            "pression",
            json!({ "unit": "m" }),
            other("pression", "m"),
            ["pression", "m"],
        ),
        (
            "Releve",
            "valeur",
            json!({ "unit": "K" }),
            ConfigError::UnitOfData {
                class: s("Releve"),
                path: s("valeur"),
                unit: s("K"),
            },
            ["valeur", "K"],
        ),
        (
            "Station",
            "altitude",
            json!({ "decimals": 11 }),
            ConfigError::Decimals {
                class: s("Station"),
                path: s("altitude"),
                decimals: 11,
            },
            ["altitude", "11"],
        ),
    ] {
        for presentation in [field(class, path, &options), column(class, path, &options)] {
            assert_eq!(single_error(check(&presentation), &cited), error);
        }
    }
    let decimals = json!({ "decimals": 1, "unitPlace": "list" });
    assert!(check(&field("Releve", "valeur", &decimals)).is_ok());
    assert!(check(&column("Releve", "valeur", &json!({ "decimals": 1 }))).is_ok());
}

/// Scenario "Décimales d'un texte"; the widget itself does not suit a text.
#[test]
fn options_of_a_text() {
    let options = json!({ "decimals": 2 });
    let error = single_error(
        check(&column("Station", "nom", &options)),
        &["nom", "decimals"],
    );
    assert!(matches!(error, ConfigError::NotNumber { .. }), "{error:?}");
    let error = single_error(check(&field("Station", "nom", &options)), &["nom"]);
    assert!(
        matches!(error, ConfigError::WidgetMismatch { .. }),
        "{error:?}"
    );
}

/// An unknown place is refused at the reading.
#[test]
fn unknown_place() {
    let app = app(&field(
        "Station",
        "altitude",
        &json!({ "unitPlace": "before" }),
    ));
    let error = AppFile::parse(&app.to_string()).expect_err("unknown");
    assert!(error.to_string().contains("before"), "{error}");
}
