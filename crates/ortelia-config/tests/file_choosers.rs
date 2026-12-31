//! Tests of the file choosers of `app.json` and of the descriptions that cite them
//! (specification `app-config`, requirements « Sélecteurs déclarés », « Sélecteur de fichier
//! vérifié » and « Sélecteur d'un descripteur vérifié »): on a small model where a `Device` holds
//! the path of its manual.

mod common;

use std::sync::Arc;

use common::{check_with, compile};
use ortelia_config::{AppFile, CheckedApp, CitedChooser, ConfigError, SetId};
use ortelia_model::metamodel::Model;
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Root",
      "references": [ { "name": "devices", "type": "Device", "upperBound": -1 } ] },
    { "name": "Device",
      "attributes": [
        { "name": "id", "type": "String", "identifier": true },
        { "name": "manual", "type": "String" },
        { "name": "width", "type": "Int" } ],
      "references": [
        { "name": "next", "type": "Device", "containment": false } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    compile(MODEL)
}

/// An application of root `Root` with the choosers `choosers`, whose descriptions of the
/// properties of a device are `features`.
fn app(choosers: Value, features: Value) -> Value {
    json!({ "formatVersion": "0.72", "id": "m", "name": "M", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "m.model.json", "root": "Root" },
        "presentations": { "items": [ { "class": "Device", "features": features } ] },
        "choosers": choosers,
        "window": {} })
}

fn chooser(extension: &str) -> Value {
    json!({ "_type_": "FileChooser", "id": "notice", "extension": extension })
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(app, &model())
}

/// The single error of the check of `app`; its message cites each of `cited`.
fn single_error(app: &Value, cited: &[&str]) -> ConfigError {
    common::single_error(check(app), cited)
}

/// Scenario « Sans extension », and a description that cites each of two file choosers: those of
/// the other kinds do not change their indexes.
#[test]
fn valid_choosers() {
    let model = model();
    let tree = json!({ "_type_": "TreeChooser", "id": "appareil", "source": "/",
        "selectable": [ { "class": "Device" } ], "result": "Objects" });
    let any = json!({ "_type_": "FileChooser", "id": "fichier" });
    let features = json!([ { "path": "manual", "chooser": "notice" } ]);
    let app = app(json!([tree, any, chooser("pdf")]), features);
    let checked = check(&app).expect("check");
    let [any, manual] = &checked.file_choosers[..] else {
        panic!("two file choosers")
    };
    assert_eq!((&any.id[..], &any.extension), ("fichier", &None));
    assert_eq!(manual.extension.as_deref(), Some("pdf"));
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);

    let device = model.class_id("Device").expect("Device");
    let attr = model.class(device).attribute("manual").expect("manual");
    let described = checked.feature_of(&model, SetId::DEFAULT, device, Feature::Attribute(attr));
    let Some(CitedChooser::File(id)) = described.and_then(|f| f.chooser) else {
        panic!("{described:?}")
    };
    assert_eq!(checked.file_chooser(id).id, "notice");
}

/// The keys of a file chooser: its identifier, required, and no key of the other kinds.
#[test]
fn keys() {
    for (chooser, cited) in [
        (json!({ "_type_": "FileChooser" }), "id"),
        (
            json!({ "_type_": "FileChooser", "id": "a", "folder": "b" }),
            "folder",
        ),
    ] {
        let app = app(json!([chooser]), json!([]));
        let error = AppFile::parse(&app.to_string()).expect_err("refused");
        assert!(error.to_string().contains(cited), "{error}");
    }
}

/// Scenario « Extension avec un point », and the other texts that are not an extension. A
/// description that cites the chooser adds no error.
#[test]
fn extension() {
    for extension in [".json", "*", "*.json", "tar.gz", "a b", ""] {
        let features = json!([ { "path": "manual", "chooser": "notice" } ]);
        let app = app(json!([chooser(extension)]), features);
        let expected = ConfigError::FileExtension {
            chooser: "notice".into(),
            extension: extension.into(),
        };
        assert_eq!(single_error(&app, &["notice", extension]), expected);
    }
}

/// Scenarios « Fichier pour une référence » and « Fichier pour un identifiant », and an attribute
/// that is not a text.
#[test]
fn descriptions_that_cannot_cite_the_chooser() {
    for path in ["next", "id", "width"] {
        let features = json!([ { "path": path, "chooser": "notice" } ]);
        let app = app(json!([chooser("pdf")]), features);
        let expected = ConfigError::FeatureChooserMismatch {
            class: "Device".into(),
            path: path.into(),
            chooser: "notice".into(),
        };
        assert_eq!(single_error(&app, &["Device", path, "notice"]), expected);
    }
}

/// A file chooser names nothing of the model: it can be declared without root, and before the
/// model.
#[test]
fn chooser_without_root() {
    let mut app = app(json!([chooser("pdf")]), json!([]));
    app["model"] = json!({ "file": "m.model.json" });
    assert_eq!(check(&app).expect("check").file_choosers.len(), 1);
}
