//! Tests of the choosers of `app.json` and of the descriptions that cite them (specification
//! `app-config`, requirements « Sélecteurs déclarés », « Source d'un sélecteur vérifiée »,
//! « Classes choisissables vérifiées », « Sélecteur d'un descripteur vérifié » and
//! « Descripteurs de propriété vérifiés »): on a small model shaped like the metamodel, where a
//! `Class` has a `superClass`, an `Attribute` a `type`, and a `Compare` a dotted `path`.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedFeature, ChooserResult, ChooserSource, CitedChooser,
    ConditionErrorKind, ConfigError, Origin, SetId,
};
use ortelia_model::metamodel::{ClassId, Model, ModelFile};
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Package",
      "references": [
        { "name": "main", "type": "Class" },
        { "name": "classes", "type": "Class", "upperBound": -1 },
        { "name": "conditions", "type": "Compare", "upperBound": -1 } ] },
    { "name": "Class",
      "attributes": [
        { "name": "name", "type": "String", "lowerBound": 1, "identifier": true },
        { "name": "abstract", "type": "Boolean" } ],
      "references": [
        { "name": "superClass", "type": "Class", "containment": false },
        { "name": "attributes", "type": "Attribute", "upperBound": -1 } ] },
    { "name": "Attribute",
      "attributes": [ { "name": "name", "type": "String", "lowerBound": 1, "identifier": true } ],
      "references": [
        { "name": "type", "type": "Class", "lowerBound": 1, "containment": false },
        { "name": "uses", "type": "Class", "upperBound": -1, "containment": false } ] },
    { "name": "Compare",
      "attributes": [ { "name": "path", "type": "String" } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile"))
}

fn class(model: &Model, name: &str) -> ClassId {
    model.class_id(name).expect(name)
}

/// An application of root `Package` with the choosers `choosers` and the presentations
/// `presentations`.
fn app(choosers: Value, presentations: Value) -> Value {
    json!({ "formatVersion": "0.45", "id": "m", "name": "M", "icons": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "m.model.json", "root": "Package" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json", "target": "/classes" } ],
        "presentations": { "items": presentations },
        "presentationSets": [ { "name": "choix" } ],
        "choosers": choosers,
        "window": { "content": { "_type_": "View", "id": "v",
            "widget": { "_type_": "Table", "data": "/classes" } } } })
}

/// A chooser of the classes, of answer `Objects`.
fn classes_chooser(id: &str) -> Value {
    json!({ "_type_": "TreeChooser", "id": id, "source": "/", "selectable": [ { "class": "Class" } ],
        "result": "Objects" })
}

/// A chooser of the attributes, of answer `Path`.
fn path_chooser(id: &str) -> Value {
    json!({ "_type_": "TreeChooser", "id": id, "source": "..", "selectable": [ { "class": "Attribute" } ],
        "result": "Path" })
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    let file = AppFile::parse(&app.to_string()).unwrap_or_else(|e| panic!("{e}"));
    file.check(&model())
}

/// The single error of the check of `app`; its message cites each of `cited`.
fn single_error(app: &Value, cited: &[&str]) -> ConfigError {
    let errors = check(app).expect_err("errors");
    assert_eq!(errors.len(), 1, "{errors:?}");
    let error = errors.into_iter().next().expect("error");
    let message = error.to_string();
    for part in cited {
        assert!(message.contains(part), "{part}: {message}");
    }
    error
}

/// The identifier of the tree chooser that the description `feature` cites.
fn tree_chooser<'a>(checked: &'a CheckedApp, feature: &CheckedFeature) -> &'a str {
    match feature.chooser {
        Some(CitedChooser::Tree(id)) => &checked.chooser(id).id,
        other => panic!("{other:?}"),
    }
}

/// The choosers checked: set, source, selectable classes with their condition, and answer.
#[test]
fn valid_choosers() {
    let model = model();
    let app = app(
        json!([
            { "_type_": "TreeChooser", "id": "classe", "presentations": "choix", "source": "/main",
              "selectable": [ { "class": "Class",
                  "when": { "_type_": "IsSet", "path": "name" } } ],
              "result": "Objects" },
            path_chooser("chemin"),
            { "_type_": "TreeChooser", "id": "ici", "source": ".", "selectable": [ { "class": "Attribute" } ],
              "result": "Path" },
            classes_chooser("racine") ]),
        json!([]),
    );
    let checked = check(&app).expect("check");
    let [classe, chemin, ici, racine] = &checked.choosers[..] else {
        panic!("four choosers")
    };
    let main = model.class(class(&model, "Package")).reference("main");
    assert_eq!(
        (&classe.id[..], classe.set, &classe.source, classe.result),
        (
            "classe",
            checked.set_id("choix").expect("choix"),
            &ChooserSource::Absolute(vec![main.expect("main")]),
            ChooserResult::Objects
        )
    );
    assert_eq!(classe.selectable.len(), 1);
    assert_eq!(classe.selectable[0].0, class(&model, "Class"));
    assert!(classe.selectable[0].1.is_some());
    assert_eq!(
        (chemin.set, &chemin.source, chemin.result),
        (
            SetId::DEFAULT,
            &ChooserSource::Container,
            ChooserResult::Path
        )
    );
    assert_eq!(ici.source, ChooserSource::Shown);
    assert_eq!(racine.source, ChooserSource::Absolute(Vec::new()));
}

/// Scenario « Identifiant en double »: reported once, the first chooser standing.
#[test]
fn duplicate_identifier() {
    let app = app(
        json!([
            classes_chooser("classe"),
            classes_chooser("classe"),
            classes_chooser("classe")
        ]),
        json!([]),
    );
    assert_eq!(
        single_error(&app, &["classe"]),
        ConfigError::DuplicateChooser {
            chooser: "classe".into()
        }
    );
}

/// Scenario « Forme de réponse inconnue ».
#[test]
fn unknown_result() {
    let mut chooser = classes_chooser("classe");
    chooser["result"] = json!("Text");
    let error = AppFile::parse(&app(json!([chooser]), json!([])).to_string())
        .expect_err("refused")
        .to_string();
    assert!(error.contains("Text"), "{error}");
}

/// Scenario « Source vers une liste », on the directory: `personnes` is a list.
#[test]
fn source_to_a_list() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../test-data/annuaire/");
    let read = |name: &str| std::fs::read_to_string(format!("{root}{name}")).expect(name);
    let model = Model::compile(&[ModelFile::parse(&read("annuaire.model.json")).expect("parse")])
        .expect("compile");
    let mut app: Value = serde_json::from_str(&read("app.json")).expect("JSON");
    app["choosers"] = json!([ { "_type_": "TreeChooser", "id": "personne", "source": "/annuaire/personnes",
        "selectable": [ { "class": "Personne" } ], "result": "Objects" } ]);
    let errors = AppFile::parse(&app.to_string())
        .expect("parse")
        .check(&model)
        .expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::ChooserSourceList {
            chooser: "personne".into(),
            segment: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(message.contains("list"), "{message}");
}

/// Scenario « Source relative inconnue », and the other wrong sources: an unknown segment, a
/// non-containment reference.
#[test]
fn wrong_sources() {
    let with_source = |source: &str| {
        let mut chooser = classes_chooser("classe");
        chooser["source"] = json!(source);
        app(json!([chooser]), json!([]))
    };
    assert_eq!(
        single_error(&with_source("../.."), &["classe", "../.."]),
        ConfigError::InvalidChooserSource {
            chooser: "classe".into(),
            source: "../..".into()
        }
    );
    assert_eq!(
        single_error(
            &with_source("/principal"),
            &["classe", "principal", "Package"]
        ),
        ConfigError::UnknownChooserSourceSegment {
            chooser: "classe".into(),
            segment: "principal".into(),
            class: "Package".into()
        }
    );
    assert!(matches!(
        single_error(&with_source("/main/superClass"), &["superClass"]),
        ConfigError::NotContainment { .. }
    ));
}

/// A chooser of answer `DataPath`, with these origins.
fn origins_app(origins: Value) -> Value {
    let mut chooser = path_chooser("chemin");
    chooser.as_object_mut().expect("object").remove("source");
    chooser["origins"] = origins;
    chooser["result"] = json!("DataPath");
    app(json!([chooser]), json!([]))
}

/// Scenario « Origine valide »: with and without path.
#[test]
fn valid_origins() {
    let model = model();
    let origins = json!([ { "class": "Attribute", "path": "type.superClass" },
        { "class": "Class" } ]);
    let checked = check(&origins_app(origins)).expect("check");
    let reference = |owner: &str, name: &str| {
        let owner = model.class(class(&model, owner));
        owner.reference(name).expect("reference")
    };
    let path = vec![
        reference("Attribute", "type"),
        reference("Class", "superClass"),
    ];
    let origin = |name: &str, path| Origin {
        class: class(&model, name),
        path,
    };
    let expected = vec![origin("Attribute", path), origin("Class", Vec::new())];
    assert_eq!(checked.choosers[0].source, ChooserSource::Origins(expected));
    assert_eq!(checked.choosers[0].result, ChooserResult::DataPath);
}

/// Scenarios « Chemin d'origine à travers une liste », « Classe d'origine inconnue » and
/// « Source et origines », and the other errors of the origins.
#[test]
fn wrong_origins() {
    let error = |origins: Value, cited: &[&str]| single_error(&origins_app(origins), cited);
    assert!(matches!(
        error(
            json!([ { "class": "Class", "path": "attributes" } ]),
            &["chemin", "attributes"]
        ),
        ConfigError::ChooserSourceList { .. }
    ));
    assert!(matches!(
        error(json!([ { "class": "Classe" } ]), &["chemin", "Classe"]),
        ConfigError::UnknownOriginClass { .. }
    ));
    assert!(matches!(
        error(
            json!([ { "class": "Class", "path": "parent" } ]),
            &["chemin", "parent"]
        ),
        ConfigError::UnknownChooserSourceSegment { .. }
    ));
    assert!(matches!(
        error(
            json!([ { "class": "Class" }, { "class": "Class" } ]),
            &["chemin", "Class"]
        ),
        ConfigError::DuplicateOrigin { .. }
    ));
    assert!(matches!(
        error(json!([]), &["chemin"]),
        ConfigError::ChooserStart { .. }
    ));
    let mut both = origins_app(json!([ { "class": "Class" } ]));
    both["choosers"][0]["source"] = json!("..");
    assert!(matches!(
        single_error(&both, &["chemin"]),
        ConfigError::ChooserStart { .. }
    ));
}

/// Scenarios « Classe inconnue » and « Condition sur une propriété absente », and the other
/// errors of a chooser: an unknown set, no selectable class.
#[test]
fn wrong_choosers() {
    let with = |key: &str, value: Value| {
        let mut chooser = classes_chooser("classe");
        chooser[key] = value;
        app(json!([chooser]), json!([]))
    };
    assert_eq!(
        single_error(
            &with("selectable", json!([ { "class": "Atribute" } ])),
            &["classe", "Atribute"]
        ),
        ConfigError::UnknownSelectableClass {
            chooser: "classe".into(),
            class: "Atribute".into()
        }
    );
    let error = single_error(
        &with(
            "selectable",
            json!([ { "class": "Attribute",
                "when": { "_type_": "IsSet", "path": "containment" } } ]),
        ),
        &["classe", "Attribute", "selectable[0].when", "containment"],
    );
    let ConfigError::ChooserCondition { error, .. } = error else {
        panic!("{error:?}")
    };
    assert_eq!(error.location, "selectable[0].when");
    assert!(matches!(
        error.kind,
        ConditionErrorKind::UnknownSegment { .. }
    ));
    assert_eq!(
        single_error(
            &with("presentations", json!("compact")),
            &["classe", "compact"]
        ),
        ConfigError::UnknownChooserSet {
            chooser: "classe".into(),
            set: "compact".into()
        }
    );
    assert_eq!(
        single_error(&with("selectable", json!([])), &["classe"]),
        ConfigError::NoSelectableClass {
            chooser: "classe".into()
        }
    );
}

/// Scenario « Référence avec un sélecteur », and a text attribute with a `Path` chooser: each
/// description found with its chooser.
#[test]
fn descriptions_with_a_chooser() {
    let model = model();
    let app = app(
        json!([classes_chooser("classe"), path_chooser("chemin")]),
        json!([
            { "class": "Class", "features": [ { "path": "superClass", "chooser": "classe" } ] },
            { "class": "Compare", "features": [ { "path": "path", "chooser": "chemin" } ] } ]),
    );
    let checked = check(&app).expect("check");
    let class_id = class(&model, "Class");
    let super_class = model.class(class_id).reference("superClass").expect("ref");
    let feature = checked
        .feature_of(
            &model,
            SetId::DEFAULT,
            class_id,
            Feature::Reference(super_class),
        )
        .expect("superClass");
    assert_eq!(tree_chooser(&checked, feature), "classe");
    assert!(feature.editable && feature.values.is_empty());
    let compare = class(&model, "Compare");
    let path = model.class(compare).attribute("path").expect("path");
    let feature = checked
        .feature_of(&model, SetId::DEFAULT, compare, Feature::Attribute(path))
        .expect("path");
    assert_eq!(tree_chooser(&checked, feature), "chemin");
}

/// Scenario « Référence non modifiable », and a reference without chooser or with values: a
/// reference has only its chooser.
#[test]
fn reference_with_more_than_a_chooser() {
    for entry in [
        json!({ "path": "superClass", "editable": false, "chooser": "classe" }),
        json!({ "path": "superClass" }),
        json!({ "path": "superClass", "chooser": "classe",
            "values": [ { "value": "0", "label": "x" } ] }),
    ] {
        let app = app(
            json!([classes_chooser("classe")]),
            json!([ { "class": "Class", "features": [entry] } ]),
        );
        assert_eq!(
            single_error(&app, &["Class", "superClass"]),
            ConfigError::FeatureReference {
                class: "Class".into(),
                path: "superClass".into()
            }
        );
    }
}

/// Scenario « Sélecteur inconnu ».
#[test]
fn unknown_chooser() {
    let app = app(
        json!([]),
        json!([ { "class": "Compare", "features": [ { "path": "path", "chooser": "chemin" } ] } ]),
    );
    assert_eq!(
        single_error(&app, &["Compare", "path", "chemin"]),
        ConfigError::UnknownFeatureChooser {
            class: "Compare".into(),
            path: "path".into(),
            chooser: "chemin".into()
        }
    );
}

/// Scenarios « Chemin pour une référence » and « Classe choisie hors de la cible », and the other
/// answers that do not fit: a `Path` for an attribute that is not a text, an `Objects` for an
/// attribute, a list of references or a containment reference.
#[test]
fn answers_that_do_not_fit() {
    let attribute = json!({ "_type_": "TreeChooser", "id": "attribut", "source": "/",
        "selectable": [ { "class": "Attribute" } ], "result": "Objects" });
    let choosers = json!([
        path_chooser("chemin-attribut"),
        attribute,
        classes_chooser("classe")
    ]);
    for (class, path, chooser) in [
        ("Class", "superClass", "chemin-attribut"),
        ("Class", "superClass", "attribut"),
        ("Class", "abstract", "chemin-attribut"),
        ("Class", "name", "classe"),
        ("Attribute", "uses", "classe"),
        ("Package", "main", "classe"),
    ] {
        let app = app(
            choosers.clone(),
            json!([ { "class": class, "features": [ { "path": path, "chooser": chooser } ] } ]),
        );
        assert_eq!(
            single_error(&app, &[class, path, chooser]),
            ConfigError::FeatureChooserMismatch {
                class: class.into(),
                path: path.into(),
                chooser: chooser.into()
            },
            "{class}.{path}"
        );
    }
}

/// A subclass of the target can be chosen; a chooser with an error of its own is not reported
/// again by the description that cites it.
#[test]
fn subclass_and_chooser_with_an_error() {
    let model = model();
    let app = app(
        json!([ { "_type_": "TreeChooser", "id": "attribut", "source": "/", "selectable": [ { "class": "Atribute" } ],
            "result": "Objects" } ]),
        json!([ { "class": "Attribute", "features": [ { "path": "type", "chooser": "attribut" } ] } ]),
    );
    assert!(matches!(
        single_error(&app, &["Atribute"]),
        ConfigError::UnknownSelectableClass { .. }
    ));
    // `type` targets `Class`: a chooser of the classes fits.
    let app = self::app(
        json!([classes_chooser("classe")]),
        json!([ { "class": "Attribute", "features": [ { "path": "type", "chooser": "classe" } ] } ]),
    );
    let checked = check(&app).expect("check");
    let attribute = class(&model, "Attribute");
    let r#type = model.class(attribute).reference("type").expect("type");
    assert!(
        checked
            .feature_of(
                &model,
                SetId::DEFAULT,
                attribute,
                Feature::Reference(r#type)
            )
            .is_some()
    );
}
