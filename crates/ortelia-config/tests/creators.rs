//! Tests of the creators of `app.json` and of the descriptions that cite them (specification
//! `app-config`, requirements « Créateurs déclarés », « Liste et classe d'un créateur
//! vérifiées », « Créateur d'un descripteur vérifié » and « Descripteurs de propriété
//! vérifiés »; `labels`, « Libellé manquant d'un créateur »): on a small model where a `Button`
//! designates its `Text`, a `Label` of a list, by a reference, and another one by its key.

mod common;

use std::sync::Arc;

use common::{check_with, compile};
use ortelia_config::{AppFile, CheckedApp, ConfigError, DeclarationKind, SetId};
use ortelia_model::metamodel::Model;
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root",
      "references": [
        { "name": "texts", "type": "Texts" },
        { "name": "buttons", "type": "Button", "upperBound": -1 },
        { "name": "cited", "type": "Text", "upperBound": -1, "containment": false } ] },
    { "name": "Texts",
      "references": [ { "name": "items", "type": "Label", "upperBound": -1 } ] },
    { "name": "Label", "abstract": true },
    { "name": "Keyed", "superClass": "Label", "abstract": true,
      "attributes": [ { "name": "key", "type": "String", "lowerBound": 1, "identifier": true } ] },
    { "name": "Text", "superClass": "Keyed" },
    { "name": "Note", "superClass": "Label",
      "attributes": [ { "name": "text", "type": "String" } ] },
    { "name": "Button",
      "attributes": [
        { "name": "id", "type": "String", "lowerBound": 1, "identifier": true },
        { "name": "message", "type": "String" },
        { "name": "width", "type": "Int" } ],
      "references": [
        { "name": "label", "type": "Text", "containment": false },
        { "name": "any", "type": "Keyed", "containment": false },
        { "name": "next", "type": "Button", "containment": false },
        { "name": "texts", "type": "Text", "upperBound": -1, "containment": false } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    compile(MODEL)
}

/// An application of root `Root` with the creators `creators` and the descriptions `features`
/// of the properties of a button.
fn app(creators: Value, features: Value) -> Value {
    json!({ "formatVersion": "0.45", "id": "m", "name": "M", "icons": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "nouveau-texte",
              "texts": [ { "lang": "fr", "text": "Nouveau texte" } ] } ] },
        "model": { "file": "m.model.json", "root": "Root" },
        "presentations": { "items": [ { "class": "Button", "features": features } ] },
        "presentationSets": [ { "name": "creation" } ],
        "creators": creators,
        "window": {} })
}

/// The creator `texte` of a `Text`, changed by the keys of `changes`; a null removes a key.
fn creator(changes: Value) -> Value {
    let mut creator = json!({ "id": "texte", "label": "nouveau-texte",
        "target": "/texts/items", "class": "Text" });
    let object = creator.as_object_mut().expect("object");
    for (key, value) in changes.as_object().expect("changes") {
        match value {
            Value::Null => object.remove(key),
            value => object.insert(key.clone(), value.clone()),
        };
    }
    creator
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(app, &model())
}

/// The single error of the check of `app`; its message cites each of `cited`.
fn single_error(app: &Value, cited: &[&str]) -> ConfigError {
    let errors = check(app).expect_err("errors");
    let [error] = &errors[..] else {
        panic!("one error: {errors:?}");
    };
    let message = error.to_string();
    for part in cited {
        assert!(message.contains(part), "{part}: {message}");
    }
    error.clone()
}

/// The error of the creator `texte` changed by `changes`.
fn creator_error(changes: Value, cited: &[&str]) -> ConfigError {
    single_error(&app(json!([creator(changes)]), json!([])), cited)
}

/// A creator checked: its list, its class, its set and the key of its title.
#[test]
fn valid_creator() {
    let model = model();
    let app = app(
        json!([
            creator(json!({})),
            creator(json!({ "id": "avec-jeu", "presentations": "creation" }))
        ]),
        json!([]),
    );
    let checked = check(&app).expect("check");
    let [text, with_set] = &checked.creators[..] else {
        panic!("two creators")
    };
    let (holder, list) = text.list();
    let names: Vec<&str> = (holder.iter().chain([&list]))
        .map(|&r| model.reference(r).name())
        .collect();
    assert_eq!(names, ["texts", "items"]);
    assert_eq!(model.class(text.class).name(), "Text");
    assert_eq!(
        (&text.label[..], text.set),
        ("nouveau-texte", SetId::DEFAULT)
    );
    assert_eq!(with_set.set, checked.set_id("creation").expect("creation"));
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Scenario « Application sans créateur ».
#[test]
fn no_creator() {
    let mut app = app(json!([]), json!([]));
    app["labels"]["items"] = json!([]);
    app.as_object_mut().expect("object").remove("creators");
    assert!(check(&app).expect("check").creators.is_empty());
}

/// Each key but `presentations` is required.
#[test]
fn required_keys() {
    for key in ["id", "label", "target", "class"] {
        let app = app(json!([creator(json!({ key: null }))]), json!([]));
        let error = AppFile::parse(&app.to_string()).expect_err(key);
        assert!(error.to_string().contains(key), "{key}: {error}");
    }
}

/// Scenario « Identifiant en double »: reported once, the first creator standing.
#[test]
fn duplicate_identifier() {
    let same = || creator(json!({}));
    let app = app(json!([same(), same(), same()]), json!([]));
    let expected = ConfigError::DuplicateCreator {
        creator: "texte".into(),
    };
    assert_eq!(single_error(&app, &["texte"]), expected);
}

/// Scenario « Jeu inconnu ».
#[test]
fn unknown_set() {
    let error = creator_error(
        json!({ "presentations": "creations" }),
        &["texte", "creations"],
    );
    assert!(matches!(error, ConfigError::UnknownCreatorSet { .. }));
}

/// Scenario « Liste sur une référence simple », and the other paths that lead to no list.
#[test]
fn target_that_is_no_list() {
    for target in ["/texts", "/", "texts/items", "/buttons/label"] {
        let error = creator_error(json!({ "target": target }), &["texte", target]);
        let invalid = matches!(error, ConfigError::InvalidListTarget { .. });
        assert!(invalid, "{target}: {error:?}");
    }
    let error = creator_error(json!({ "target": "/texts/textes" }), &["texte", "textes"]);
    assert!(matches!(error, ConfigError::UnknownListSegment { .. }));
    let error = creator_error(json!({ "target": "/cited" }), &["cited"]);
    assert!(matches!(error, ConfigError::NotContainment { .. }));
}

/// Scenarios « Classe hors de la liste », « Classe abstraite » and « Classe sans identifiant »,
/// and a class that the model does not have.
#[test]
fn class_that_cannot_be_created() {
    let error = |class: &str| creator_error(json!({ "class": class }), &["texte", class]);
    let not_in_list = error("Button");
    assert!(matches!(not_in_list, ConfigError::ClassNotInList { .. }));
    let is_abstract = error("Label");
    assert!(matches!(is_abstract, ConfigError::AbstractListClass { .. }));
    let no_identifier = error("Note");
    let expected = ConfigError::ListClassWithoutIdentifier {
        kind: DeclarationKind::Creator,
        name: "texte".into(),
        class: "Note".into(),
    };
    assert_eq!(no_identifier, expected);
    let unknown = error("Texte");
    assert!(matches!(unknown, ConfigError::UnknownListClass { .. }));
}

/// Scenario « Contenu en lignes dans la boîte »: the form deduced of the class, or the one
/// declared in the set of the creator, shows a content in rows; a declared one without it is
/// accepted.
#[test]
fn form_that_the_dialog_cannot_show() {
    let model = MODEL.replace(
        r#"{ "name": "Text", "superClass": "Keyed" }"#,
        r#"{ "name": "Text", "superClass": "Keyed", "references": [
            { "name": "notes", "type": "Note", "upperBound": -1 } ] }"#,
    );
    assert_ne!(model, MODEL);
    let model = compile(&model);
    let check = |elements: Option<Value>| {
        let mut app = app(
            json!([creator(json!({ "presentations": "creation" }))]),
            json!([]),
        );
        if let Some(elements) = elements {
            app["presentationSets"][0]["presentations"] =
                json!([ { "class": "Text", "form": { "elements": elements } } ]);
        }
        check_with(&app, &model).map(|_| ())
    };
    let refused = Err(vec![ConfigError::CreatorRowContent {
        creator: "texte".into(),
        content: "Text.notes".into(),
    }]);
    assert_eq!(check(None), refused);
    let field = |path: &str| json!({ "_type_": "Field", "path": path });
    assert_eq!(check(Some(json!([field("key"), field("notes")]))), refused);
    assert_eq!(check(Some(json!([field("key")]))), Ok(()));
}

/// Scenario « Référence avec un créateur »: a reference to the class or to a super class of it,
/// and an attribute of type text.
#[test]
fn descriptions_that_cite_a_creator() {
    let model = model();
    let cites = |path: &str| json!({ "path": path, "creator": "texte" });
    let app = app(
        json!([creator(json!({}))]),
        json!([cites("label"), cites("any"), cites("message")]),
    );
    let checked = check(&app).expect("check");
    let button = model.class_id("Button").expect("Button");
    let creator_of = |feature: Feature| {
        let described = checked.feature_of(&model, SetId::DEFAULT, button, feature)?;
        described.creator.map(|c| &checked.creator(c).id[..])
    };
    let class = model.class(button);
    let reference = |name: &str| Feature::Reference(class.reference(name).expect(name));
    let attribute = |name: &str| Feature::Attribute(class.attribute(name).expect(name));
    for feature in [reference("label"), reference("any"), attribute("message")] {
        assert_eq!(creator_of(feature), Some("texte"));
    }
    assert_eq!(creator_of(reference("next")), None);
    assert_eq!(creator_of(attribute("id")), None);
}

/// Scenarios « Créateur inconnu », « Créateur d'une autre classe » and « Attribut entier », and
/// a list of references.
#[test]
fn descriptions_that_cannot_cite_the_creator() {
    let error = |path: &str, creator_id: &str| {
        let features = json!([{ "path": path, "creator": creator_id }]);
        let app = app(json!([creator(json!({}))]), features);
        single_error(&app, &["Button", path, creator_id])
    };
    let unknown = error("label", "textes");
    assert!(matches!(unknown, ConfigError::UnknownFeatureCreator { .. }));
    for path in ["next", "width", "texts"] {
        let error = error(path, "texte");
        let mismatch = matches!(error, ConfigError::FeatureCreatorMismatch { .. });
        assert!(mismatch, "{path}: {error:?}");
    }
}

/// A reference described by a creator still has neither `editable` nor `values`.
#[test]
fn reference_with_a_creator_and_editable() {
    let features = json!([{ "path": "label", "creator": "texte", "editable": false }]);
    let error = single_error(&app(json!([creator(json!({}))]), features), &["label"]);
    assert!(matches!(error, ConfigError::FeatureReference { .. }));
}

/// A creator needs the root its list starts from.
#[test]
fn creator_without_root() {
    let mut app = app(json!([creator(json!({}))]), json!([]));
    app["model"] = json!({ "file": "m.model.json" });
    let error = single_error(&app, &["creator", "texte"]);
    assert!(matches!(error, ConfigError::NoRoot { .. }));
}
