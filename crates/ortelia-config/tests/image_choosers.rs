//! Tests of the image choosers of `app.json` and of the descriptions that cite them
//! (specification `app-config`, requirements « Sélecteurs déclarés », « Sélecteur d'images
//! vérifié » and « Sélecteur d'un descripteur vérifié »): on a small model where a `Button`
//! designates an `Icon` of the list of the root, and holds the path of a photo.

mod common;

use std::sync::Arc;

use common::{check_with, compile};
use ortelia_config::{
    AppFile, CheckedApp, CitedChooser, ConfigError, DeclarationKind, ImageLibrary, SetId,
};
use ortelia_model::metamodel::Model;
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root",
      "references": [
        { "name": "main", "type": "Icon" },
        { "name": "icons", "type": "Image", "upperBound": -1 },
        { "name": "buttons", "type": "Button", "upperBound": -1 } ] },
    { "name": "Image", "abstract": true,
      "attributes": [ { "name": "id", "type": "String", "lowerBound": 1, "identifier": true } ] },
    { "name": "Icon", "superClass": "Image",
      "attributes": [
        { "name": "file", "type": "String", "lowerBound": 1 },
        { "name": "size", "type": "Int" } ] },
    { "name": "Button",
      "attributes": [
        { "name": "id", "type": "String", "identifier": true },
        { "name": "photo", "type": "String" },
        { "name": "width", "type": "Int" } ],
      "references": [
        { "name": "icon", "type": "Icon", "containment": false },
        { "name": "any", "type": "Image", "containment": false },
        { "name": "next", "type": "Button", "containment": false },
        { "name": "icons", "type": "Icon", "upperBound": -1, "containment": false } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    compile(MODEL)
}

/// An application of root `Root` with the choosers `choosers` and the descriptions `features` of
/// the properties of a button.
fn app(choosers: Value, features: Value) -> Value {
    json!({ "formatVersion": "0.45", "id": "m", "name": "M", "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "m.model.json", "root": "Root" },
        "presentations": { "items": [ { "class": "Button", "features": features } ] },
        "choosers": choosers,
        "window": {} })
}

/// The chooser `icone` of the icons, changed by the keys of `changes`; a null removes a key.
fn chooser(changes: Value) -> Value {
    let mut chooser = json!({ "_type_": "ImageChooser", "id": "icone", "target": "/icons",
        "class": "Icon", "file": "file", "folder": "icons" });
    let object = chooser.as_object_mut().expect("object");
    for (key, value) in changes.as_object().expect("changes") {
        match value {
            Value::Null => object.remove(key),
            value => object.insert(key.clone(), value.clone()),
        };
    }
    chooser
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(app, &model())
}

/// The single error of the check of `app`; its message cites each of `cited`.
fn single_error(app: &Value, cited: &[&str]) -> ConfigError {
    let errors = check(app).expect_err("errors");
    let [error] = &errors[..] else {
        panic!("{errors:?}")
    };
    let message = error.to_string();
    for part in cited {
        assert!(message.contains(part), "{part}: {message}");
    }
    error.clone()
}

/// The single error of an application whose chooser is changed by `changes`.
fn chooser_error(changes: Value, cited: &[&str]) -> ConfigError {
    single_error(&app(json!([chooser(changes)]), json!([])), cited)
}

/// The chooser checked: its list, its class, its attribute and its folder. A tree chooser
/// declared before it does not change its index.
#[test]
fn valid_chooser() {
    let model = model();
    let tree = json!({ "_type_": "TreeChooser", "id": "bouton", "source": "/",
        "selectable": [ { "class": "Button" } ], "result": "Objects" });
    let folder = chooser(json!({ "id": "photo", "folder": "images/photos" }));
    let checked = check(&app(json!([tree, chooser(json!({})), folder]), json!([]))).expect("check");
    assert_eq!(checked.choosers.len(), 1);
    let [icon, photo] = &checked.image_choosers[..] else {
        panic!("two image choosers")
    };
    let icon_class = model.class_id("Icon").expect("Icon");
    let root = model.class(model.class_id("Root").expect("Root"));
    let list = root.reference("icons").expect("icons");
    assert_eq!((&icon.id[..], icon.class), ("icone", icon_class));
    assert_eq!(icon.list(), (&[][..], list));
    assert_eq!(Some(icon.file), model.class(icon_class).attribute("file"));
    assert_eq!(icon.folder, "icons");
    assert_eq!(photo.folder, "images/photos");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenarios « Genre absent » and « Genre inconnu », and each key of an image chooser, all
/// required, and no other.
#[test]
fn kinds_and_keys() {
    let error = |chooser: Value| {
        let app = app(json!([chooser]), json!([]));
        AppFile::parse(&app.to_string())
            .expect_err("refused")
            .to_string()
    };
    let without_kind = error(chooser(json!({ "_type_": null })));
    assert!(without_kind.contains("_type_"), "{without_kind}");
    let unknown = error(chooser(json!({ "_type_": "ListChooser" })));
    assert!(unknown.contains("ListChooser"), "{unknown}");
    for key in ["id", "target", "class", "file", "folder"] {
        let missing = error(chooser(json!({ key: null })));
        assert!(missing.contains(key), "{key}: {missing}");
    }
    let other = error(chooser(json!({ "result": "Path" })));
    assert!(other.contains("result"), "{other}");
}

/// An identifier is unique among the choosers of both kinds.
#[test]
fn duplicate_identifier() {
    let tree = json!({ "_type_": "TreeChooser", "id": "icone", "source": "/",
        "selectable": [ { "class": "Button" } ], "result": "Objects" });
    let app = app(json!([chooser(json!({})), tree]), json!([]));
    let expected = ConfigError::DuplicateChooser {
        chooser: "icone".into(),
    };
    assert_eq!(single_error(&app, &["icone"]), expected);
}

/// Scenario « Liste sur une référence simple », and a class out of the list, abstract or
/// unknown: the checks are those of a creator, the error cites the chooser.
#[test]
fn list_and_class() {
    let error = chooser_error(json!({ "target": "/main" }), &["chooser `icone`", "/main"]);
    let expected = ConfigError::InvalidListTarget {
        kind: DeclarationKind::Chooser,
        name: "icone".into(),
        target: "/main".into(),
    };
    assert_eq!(error, expected);
    let error = chooser_error(json!({ "target": "/images" }), &["icone", "images", "Root"]);
    assert!(matches!(error, ConfigError::UnknownListSegment { .. }));
    let error = chooser_error(json!({ "class": "Button" }), &["icone", "Button", "/icons"]);
    assert!(matches!(error, ConfigError::ClassNotInList { .. }));
    let error = chooser_error(json!({ "class": "Image" }), &["icone", "Image"]);
    assert!(matches!(error, ConfigError::AbstractListClass { .. }));
    let error = chooser_error(json!({ "class": "Icone" }), &["icone", "Icone"]);
    assert!(matches!(error, ConfigError::UnknownListClass { .. }));
}

/// Scenario « Attribut inconnu », an attribute that is not a text, and the identifier, which
/// could not hold the point of a file name.
#[test]
fn file_attribute() {
    for file in ["fichier", "size", "id"] {
        let error = chooser_error(json!({ "file": file }), &["icone", file, "Icon"]);
        let expected = ConfigError::ImageAttribute {
            chooser: "icone".into(),
            file: file.into(),
            class: "Icon".into(),
        };
        assert_eq!(error, expected);
    }
}

/// Scenario « Dossier hors de l'application », and the other paths that are not relative, or not
/// written the same way on every system.
#[test]
fn folder() {
    for folder in [
        "../images",
        "icons/../..",
        "",
        ".",
        "/icons",
        "icons/",
        "icons//a",
        "C:/icons",
        r"icons\a",
    ] {
        let error = chooser_error(json!({ "folder": folder }), &["icone", folder]);
        let expected = ConfigError::ImageFolder {
            chooser: "icone".into(),
            folder: folder.into(),
        };
        assert_eq!(error, expected);
    }
}

/// Scenarios « Bibliothèque inconnue » and « Sans bibliothèque »; the name is the reserved one,
/// prefix included.
#[test]
fn library() {
    let library = |changes: Value| {
        let checked = check(&app(json!([chooser(changes)]), json!([]))).expect("check");
        checked.image_choosers[0].library
    };
    assert_eq!(library(json!({})), None);
    let icons = json!({ "library": "ortelia:icons" });
    assert_eq!(library(icons), Some(ImageLibrary::Icons));
    for name in ["ortelia:photos", "icons", ""] {
        let error = chooser_error(
            json!({ "library": name }),
            &["icone", name, "ortelia:icons"],
        );
        let expected = ConfigError::UnknownImageLibrary {
            chooser: "icone".into(),
            library: name.into(),
        };
        assert_eq!(error, expected);
    }
}

/// A chooser with an error is reported once: a description that cites it adds none.
#[test]
fn description_of_a_wrong_chooser() {
    let features = json!([ { "path": "icon", "chooser": "icone" } ]);
    let app = app(json!([chooser(json!({ "file": "x" }))]), features);
    assert!(matches!(
        single_error(&app, &["icone"]),
        ConfigError::ImageAttribute { .. }
    ));
}

/// A single reference to the class of the chooser or to one of its super classes, and an
/// attribute of type text, can cite it.
#[test]
fn descriptions_that_cite_the_chooser() {
    let model = model();
    let features = json!([ { "path": "icon", "chooser": "icone" },
        { "path": "any", "chooser": "icone" }, { "path": "photo", "chooser": "icone" } ]);
    let checked = check(&app(json!([chooser(json!({}))]), features)).expect("check");
    let button = model.class_id("Button").expect("Button");
    let class = model.class(button);
    for feature in [
        Feature::Reference(class.reference("icon").expect("icon")),
        Feature::Reference(class.reference("any").expect("any")),
        Feature::Attribute(class.attribute("photo").expect("photo")),
    ] {
        let described = checked.feature_of(&model, SetId::DEFAULT, button, feature);
        let Some(CitedChooser::Image(id)) = described.and_then(|f| f.chooser) else {
            panic!("{described:?}")
        };
        assert_eq!(id.index(), 0);
        assert_eq!(checked.image_chooser(id).id, "icone");
    }
}

/// Scenario « Images pour une référence d'une autre classe », and an attribute of another type,
/// a list.
#[test]
fn descriptions_that_cannot_cite_the_chooser() {
    for path in ["next", "width", "icons"] {
        let features = json!([ { "path": path, "chooser": "icone" } ]);
        let app = app(json!([chooser(json!({}))]), features);
        let expected = ConfigError::FeatureChooserMismatch {
            class: "Button".into(),
            path: path.into(),
            chooser: "icone".into(),
        };
        assert_eq!(single_error(&app, &["Button", path, "icone"]), expected);
    }
}

/// An image chooser needs the root its list starts from.
#[test]
fn chooser_without_root() {
    let mut app = app(json!([chooser(json!({}))]), json!([]));
    app["model"] = json!({ "file": "m.model.json" });
    let error = single_error(&app, &["chooser", "icone"]);
    assert!(matches!(error, ConfigError::NoRoot { .. }));
}
