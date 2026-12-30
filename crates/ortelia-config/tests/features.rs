//! Tests of the descriptions of the attributes of a class (`features` of a presentation,
//! specifications `app-config` and `class-presentations`): their reading, their check against
//! the model and the labels, and the description that applies to a class.

use std::sync::Arc;

use ortelia_config::{AppFile, CheckedApp, ConfigError, SetId};
use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::{ClassId, Model, ModelFile};
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

fn test_file(path: &str) -> String {
    let path = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn compile(text: &str) -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

fn directory_model() -> Arc<Model> {
    compile(&test_file("annuaire/annuaire.model.json"))
}

/// The `app.json` of the directory, as a JSON value to alter.
fn directory() -> Value {
    serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON")
}

/// The presentation of `class` in `app`.
fn presentation<'a>(app: &'a mut Value, class: &str) -> &'a mut Value {
    app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == class)
        .unwrap_or_else(|| panic!("no presentation of {class}"))
}

/// Adds the text of key `key`: `fr` in French, `en` in English.
fn add_text(app: &mut Value, key: &str, fr: &str, en: &str) {
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    labels.push(json!({ "_type_": "TextLabel", "key": key, "texts": [
        { "lang": "fr", "text": fr }, { "lang": "en", "text": en } ] }));
}

/// The directory whose presentation of `Personne` has the given descriptions, and the key
/// `enfants-aucun` of text `Aucun` in French and `None` in English.
fn with_features(features: Value) -> Value {
    let mut app = directory();
    presentation(&mut app, "Personne")["features"] = features;
    add_text(&mut app, "enfants-aucun", "Aucun", "None");
    app
}

fn check_with(app: &Value, model: &Model) -> Result<CheckedApp, Vec<ConfigError>> {
    AppFile::parse(&app.to_string())
        .expect("parse")
        .check(model)
}

fn errors(app: &Value) -> Vec<ConfigError> {
    check_with(app, &directory_model()).expect_err("errors")
}

/// Asserts that `errors` is the single error `expected`, whose message cites each of `cited`
/// in back quotes.
fn assert_single(errors: &[ConfigError], expected: ConfigError, cited: &[&str]) {
    assert_eq!(errors, [expected]);
    let message = errors[0].to_string();
    for text in cited {
        assert!(message.contains(&format!("`{text}`")), "{text}: {message}");
    }
}

/// Scenario "Présentation avec descripteurs seuls".
#[test]
fn presentation_with_features_only() {
    let model = directory_model();
    let mut app = directory();
    *presentation(&mut app, "Personne") = json!({ "class": "Personne",
        "features": [ { "path": "nom", "editable": false } ] });
    let checked = check_with(&app, &model).expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let feature = &checked.presentations()[&personne].features[0];
    assert_eq!(
        (feature.feature, feature.editable, feature.values.len()),
        (
            Feature::Attribute(model.class(personne).attribute("nom").expect("nom")),
            false,
            0
        )
    );
}

/// Scenario "Liste contenante".
#[test]
fn list_whose_objects_are_not_removed() {
    let model = directory_model();
    let mut app = directory();
    presentation(&mut app, "Annuaire")["features"] =
        json!([ { "path": "personnes", "removable": false } ]);
    let checked = check_with(&app, &model).expect("check");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    let feature = &checked.presentations()[&annuaire].features[0];
    assert!(feature.editable && !feature.removable);
}

/// Scenarios "Attribut" and "Référence contenante simple" of the lists whose objects are not
/// deleted.
#[test]
fn removable_only_for_a_list() {
    for (class, path) in [("Personne", "nom"), ("Racine", "annuaire")] {
        let mut app = directory();
        presentation(&mut app, class)["features"] = json!([ { "path": path, "removable": false } ]);
        assert_single(
            &errors(&app),
            ConfigError::FeatureRemovable {
                class: class.into(),
                path: path.into(),
            },
            &[class, path],
        );
    }
}

/// Scenario "Descripteurs valides", and scenario "Clé d'un gabarit et clé du texte d'une valeur"
/// of `labels`: neither the key of a template nor that of the text of a value is reported.
#[test]
fn valid_features() {
    let model = directory_model();
    let mut app = with_features(json!([ { "path": "nombre_enfants",
        "values": [ { "value": "0", "label": "enfants-aucun" } ] } ]));
    presentation(&mut app, "Personne")["label"] = json!({ "text": "libelle-personne" });
    let template = "{prenom} {nom}";
    add_text(&mut app, "libelle-personne", template, template);
    let checked = check_with(&app, &model).expect("check");
    assert_eq!(checked.warnings, []);
    let personne = model.class_id("Personne").expect("Personne");
    let feature = &checked.presentations()[&personne].features[0];
    assert!(feature.editable);
    assert_eq!(
        feature.values,
        [(OwnedValue::Int(0), "enfants-aucun".to_owned())]
    );
}

/// Scenarios "Attribut inconnu", "Attribut décrit deux fois" and "Valeurs d'un texte".
#[test]
fn wrong_features() {
    assert_single(
        &errors(&with_features(json!([ { "path": "prenon" } ]))),
        ConfigError::UnknownFeature {
            class: "Personne".into(),
            path: "prenon".into(),
        },
        &["Personne", "prenon"],
    );
    assert_single(
        &errors(&with_features(
            json!([ { "path": "nom" }, { "path": "nom", "editable": false } ]),
        )),
        ConfigError::DuplicateFeature {
            class: "Personne".into(),
            path: "nom".into(),
        },
        &["Personne", "nom"],
    );
    assert_single(
        &errors(&with_features(json!([ { "path": "nom",
            "values": [ { "value": "x", "label": "enfants-aucun" } ] } ]))),
        ConfigError::FeatureValuesType {
            class: "Personne".into(),
            path: "nom".into(),
        },
        &["Personne", "nom"],
    );
    // Neither for a boolean nor for an enum.
    for path in ["contact_autorise", "situation"] {
        let app = with_features(json!([ { "path": path,
            "values": [ { "value": "true", "label": "enfants-aucun" } ] } ]));
        assert_eq!(errors(&app).len(), 1, "{path}");
    }
}

/// Scenario "Entrée sans attribut".
#[test]
fn entry_without_attribute() {
    let app = with_features(json!([ { "editable": false } ]));
    let message = AppFile::parse(&app.to_string())
        .expect_err("refused")
        .to_string();
    assert!(message.contains("`path`"), "{message}");
}

/// Scenarios "Valeur illisible", "Valeur citée deux fois" and "Date décrite".
#[test]
fn values_described() {
    let values = |path: &str, values: &[&str]| {
        let values: Vec<Value> = values
            .iter()
            .map(|v| json!({ "value": v, "label": "enfants-aucun" }))
            .collect();
        with_features(json!([ { "path": path, "values": values } ]))
    };
    assert_single(
        &errors(&values("nombre_enfants", &["zéro"])),
        ConfigError::InvalidFeatureValue {
            class: "Personne".into(),
            path: "nombre_enfants".into(),
            value: "zéro".into(),
        },
        &["Personne", "nombre_enfants", "zéro"],
    );
    assert_single(
        &errors(&values("nombre_enfants", &["0", "0"])),
        ConfigError::DuplicateFeatureValue {
            class: "Personne".into(),
            path: "nombre_enfants".into(),
            value: "0".into(),
        },
        &["Personne", "nombre_enfants", "0"],
    );
    // A decimal written `1` and `1.0` is the same value.
    assert_eq!(errors(&values("taille", &["1", "1.0"])).len(), 1);
    // Not readable: a comma, a date-time without offset, finer than the microsecond.
    for (path, value) in [
        ("taille", "1,5"),
        ("inscription", "2026-03-12T10:15:00"),
        ("inscription", "2026-03-12T10:15:00.123456789Z"),
        ("date_naissance", "01/01/1900"),
    ] {
        assert_eq!(errors(&values(path, &[value])).len(), 1, "{value}");
    }
    let model = directory_model();
    let checked = check_with(&values("date_naissance", &["1900-01-01"]), &model).expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(
        checked.presentations()[&personne].features[0].values[0].0,
        OwnedValue::Date("1900-01-01".parse().expect("date"))
    );
    check_with(
        &values("inscription", &["2026-03-12T10:15:00+01:00"]),
        &model,
    )
    .expect("a date-time with its offset");
}

/// Scenario "Même texte pour deux valeurs": spaces around and case ignored.
#[test]
fn same_text_for_two_values() {
    let mut app = with_features(json!([ { "path": "nombre_enfants", "values": [
        { "value": "0", "label": "enfants-aucun" },
        { "value": "-1", "label": "enfants-inconnu" } ] } ]));
    add_text(&mut app, "enfants-inconnu", " aucun ", "Unknown");
    assert_single(
        &errors(&app),
        ConfigError::DuplicateValueText {
            class: "Personne".into(),
            path: "nombre_enfants".into(),
            lang: "fr".into(),
        },
        &["Personne", "nombre_enfants", "fr"],
    );
}

// --- The description that applies to a class (specification `class-presentations`) ---

/// A model where `Employe` inherits from `Personne`, and the classes `Personne` and `Employe`.
fn inherited_model() -> (Arc<Model>, ClassId, ClassId) {
    let mut model: Value =
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("JSON");
    model["packages"][0]["classes"]
        .as_array_mut()
        .expect("classes")
        .push(json!({ "name": "Employe", "superClass": "Personne" }));
    let model = compile(&model.to_string());
    let personne = model.class_id("Personne").expect("Personne");
    let employe = model.class_id("Employe").expect("Employe");
    (model, personne, employe)
}

/// The directory checked against the inherited model, with the given presentation of
/// `Employe` beside that of `Personne`, whose descriptions are `features`.
fn inherited(features: Value, employe: Value) -> CheckedApp {
    let (model, ..) = inherited_model();
    let mut app = with_features(features);
    app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
        .push(employe);
    check_with(&app, &model).expect("check")
}

/// Scenario "Entrée héritée malgré une section redéclarée".
#[test]
fn entry_inherited_despite_a_section_declared_again() {
    let (model, personne, employe) = inherited_model();
    let checked = inherited(
        json!([ { "path": "nombre_enfants", "editable": false } ]),
        json!({ "class": "Employe", "features": [ { "path": "taille", "editable": false } ] }),
    );
    let attr = |name| Feature::Attribute(model.class(personne).attribute(name).expect(name));
    let nombre = checked
        .feature_of(&model, SetId::DEFAULT, employe, attr("nombre_enfants"))
        .expect("nombre_enfants");
    assert_eq!(nombre, &checked.presentations()[&personne].features[0]);
    let taille = checked
        .feature_of(&model, SetId::DEFAULT, employe, attr("taille"))
        .expect("taille");
    assert_eq!(taille, &checked.presentations()[&employe].features[0]);
}

/// Scenario "Entrée redéclarée prise en entier".
#[test]
fn entry_declared_again_taken_as_a_whole() {
    let (model, personne, employe) = inherited_model();
    let checked = inherited(
        json!([ { "path": "nombre_enfants", "editable": false } ]),
        json!({ "class": "Employe", "features": [ { "path": "nombre_enfants",
            "values": [ { "value": "0", "label": "enfants-aucun" } ] } ] }),
    );
    let nombre = Feature::Attribute(
        model
            .class(personne)
            .attribute("nombre_enfants")
            .expect("nombre_enfants"),
    );
    let feature = checked
        .feature_of(&model, SetId::DEFAULT, employe, nombre)
        .expect("feature");
    assert!(feature.editable);
    assert_eq!(feature.values.len(), 1);
    assert!(
        !checked
            .feature_of(&model, SetId::DEFAULT, personne, nombre)
            .expect("feature")
            .editable
    );
}

/// Scenario "Attribut non décrit".
#[test]
fn attribute_not_described() {
    let model = directory_model();
    let checked = check_with(&directory(), &model).expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let taille = Feature::Attribute(model.class(personne).attribute("taille").expect("taille"));
    assert_eq!(
        checked.feature_of(&model, SetId::DEFAULT, personne, taille),
        None
    );
}

/// Two values that cite the same key missing in a language are both shown `#key#` there: the
/// same text.
#[test]
fn same_missing_key_for_two_values() {
    let app = with_features(json!([ { "path": "nombre_enfants", "values": [
        { "value": "-1", "label": "enfants-inconnu" },
        { "value": "-2", "label": "enfants-inconnu" } ] } ]));
    let errors = errors(&app);
    let langs: Vec<&str> = errors
        .iter()
        .map(|e| match e {
            ConfigError::DuplicateValueText { lang, .. } => lang.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(langs, ["fr", "en"]);
}
