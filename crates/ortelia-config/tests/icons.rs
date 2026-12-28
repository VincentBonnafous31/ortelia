//! Tests of the icons of `app.json` (specifications `icons`, `app-config` and
//! `class-presentations`): the declared icons, the section `icon` of a presentation and its
//! check, and the section that applies to a class. The files are read by ortelia-service, not
//! here.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedColumnIcon, CheckedCondition, CompareOp, ConditionError,
    ConditionErrorKind, ConfigError, ConfigWarning, Corner, IconId, SetId, Target,
};
use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::{Model, ModelFile};
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

/// The warnings of the check, without their places.
fn warnings(app: &CheckedApp) -> Vec<ConfigWarning> {
    app.warnings.iter().map(|w| w.what.clone()).collect()
}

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

/// The model of the editor, loaded as Ortelia loads it: `editor.model.json` and the metamodel
/// built into Ortelia, which it imports.
fn metamodel() -> Arc<Model> {
    let text = test_file("../crates/ortelia-service/builtin/design/editor.model.json");
    Arc::new(
        Model::load_texts("editor.model.json", &[("editor.model.json", &text)]).expect("model"),
    )
}

fn presentation<'a>(app: &'a mut Value, class: &str) -> &'a mut Value {
    let presentations = app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations");
    if !presentations.iter().any(|p| p["class"] == class) {
        presentations.push(json!({ "class": class }));
    }
    presentations
        .iter_mut()
        .find(|p| p["class"] == class)
        .expect("presentation")
}

/// Removes the section `icon` of every presentation.
fn without_icon_sections(app: &mut Value) {
    for p in app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
    {
        p.as_object_mut().expect("object").remove("icon");
    }
}

/// The `app.json` of the directory with the icons `annuaire` and `personne`, cited by the
/// presentations of `Annuaire` and `Personne`, as declared by `test-data/annuaire`.
fn directory() -> Value {
    let mut app: Value = serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    without_icon_sections(&mut app);
    app["icons"]["items"] = json!([
        { "id": "annuaire", "file": "icons/annuaire.svg" },
        { "id": "personne", "file": "icons/personne.svg" }
    ]);
    presentation(&mut app, "Annuaire")["icon"] = json!({ "default": "annuaire" });
    presentation(&mut app, "Personne")["icon"] = json!({ "default": "personne" });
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

/// Asserts that `errors` is the single error `expected`, whose message cites each of `cited`.
fn assert_single(errors: &[ConfigError], expected: ConfigError, cited: &[&str]) {
    assert_eq!(errors, [expected]);
    let message = errors[0].to_string();
    for text in cited {
        assert!(message.contains(&format!("`{text}`")), "{message}");
    }
}

/// Scenarios "Icônes de l'annuaire" (`icons`) and "Présentation avec icône seule"
/// (`app-config`): the presentation of `Annuaire` declares a tree and an icon only.
#[test]
fn icons_of_the_directory() {
    let model = directory_model();
    let checked = check_with(&directory(), &model).expect("check");
    let ids: Vec<(&str, &str)> = checked
        .icons
        .iter()
        .map(|i| (i.id.as_str(), i.file.as_str()))
        .collect();
    assert_eq!(
        ids,
        [
            ("annuaire", "icons/annuaire.svg"),
            ("personne", "icons/personne.svg")
        ]
    );
    let annuaire = model.class_id("Annuaire").unwrap();
    let section = checked
        .icon_of(&model, SetId::DEFAULT, annuaire)
        .expect("icon");
    assert_eq!(section.default_icon, Some(IconId(0)));
    assert!(section.rules.is_empty() && section.decorations.is_empty());
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);

    // A presentation that declares only an icon.
    let mut app = directory();
    let p = presentation(&mut app, "Annuaire");
    *p = json!({ "class": "Annuaire", "icon": { "default": "annuaire" } });
    assert!(check_with(&app, &model).is_ok());
}

/// Scenario "Application sans icône".
#[test]
fn no_icon() {
    let mut app = directory();
    without_icon_sections(&mut app);
    app["icons"] = json!({});
    let checked = check_with(&app, &directory_model()).expect("check");
    assert!(checked.icons.is_empty() && checked.warnings.is_empty());
}

/// Scenario "Identifiant en double".
#[test]
fn duplicate_identifier() {
    let mut app = directory();
    app["icons"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "personne", "file": "icons/autre.svg" }));
    assert_single(
        &errors(&app),
        ConfigError::DuplicateIcon {
            icon: "personne".into(),
        },
        &["personne"],
    );
}

/// Scenario "Icône inconnue".
#[test]
fn unknown_icon() {
    let mut app = directory();
    presentation(&mut app, "Personne")["icon"] = json!({ "default": "persone" });
    let errors = errors(&app);
    // `personne` is no longer cited: a warning, not an error.
    assert_single(
        &errors,
        ConfigError::UnknownIcon {
            class: "Personne".into(),
            location: "icon.default".into(),
            icon: "persone".into(),
        },
        &["persone", "Personne"],
    );
}

/// Scenario "Icône inutilisée".
#[test]
fn unused_icon() {
    let mut app = directory();
    app["icons"]["items"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "station", "file": "icons/station.svg" }));
    let checked = check_with(&app, &directory_model()).expect("check");
    assert_eq!(
        warnings(&checked),
        [ConfigWarning::UnusedIcon {
            icon: "station".into()
        }]
    );
    assert!(checked.warnings[0].to_string().contains("`station`"));
}

/// The model editor without its sections `icon`, with the icons `ids`.
fn model_editor(ids: &[&str]) -> Value {
    let mut app: Value = serde_json::from_str(&test_file(
        "../crates/ortelia-service/builtin/design/app.json",
    ))
    .expect("JSON");
    without_icon_sections(&mut app);
    app["icons"]["items"] = ids
        .iter()
        .map(|id| json!({ "id": id, "file": format!("icons/{id}.svg") }))
        .collect();
    app
}

/// Scenario "Section de l'éditeur".
#[test]
fn section_of_the_editor() {
    let model = metamodel();
    let mut app = model_editor(&["classe", "classe-abstraite"]);
    presentation(&mut app, "Class")["icon"] = json!({
        "default": "classe",
        "rules": [ { "when": { "_type_": "Compare", "path": "abstract", "op": "EQ", "value": "true" },
                     "icon": "classe-abstraite" } ]
    });
    let checked = check_with(&app, &model).expect("check");
    let class = model.class_id("Class").unwrap();
    let abstract_attr = model.class(class).attribute("abstract").unwrap();
    let section = checked
        .icon_of(&model, SetId::DEFAULT, class)
        .expect("icon");
    assert_eq!(section.default_icon, Some(IconId(0)));
    assert_eq!(
        section.rules,
        [(
            CheckedCondition::Compare {
                target: Target {
                    via: Vec::new(),
                    feature: Feature::Attribute(abstract_attr),
                },
                op: CompareOp::Eq,
                value: OwnedValue::Bool(true)
            },
            IconId(1)
        )]
    );
}

/// A decoration: its corner, `bottomRight` by default; the condition of the editor.
#[test]
fn decorations_and_corners() {
    let model = metamodel();
    let mut app = model_editor(&["attribut", "multiple", "obligatoire"]);
    presentation(&mut app, "Attribute")["icon"] = json!({
        "default": "attribut",
        "decorations": [
            { "when": { "_type_": "Or", "conditions": [
                { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" },
                { "_type_": "Compare", "path": "upperBound", "op": "GT", "value": "1" } ] },
              "icon": "multiple" },
            { "when": { "_type_": "Compare", "path": "lowerBound", "op": "GE", "value": "1" },
              "icon": "obligatoire", "corner": "topLeft" }
        ]
    });
    let checked = check_with(&app, &model).expect("check");
    let section = checked
        .icon_of(&model, SetId::DEFAULT, model.class_id("Attribute").unwrap())
        .expect("icon");
    let corners: Vec<(IconId, Corner)> = section
        .decorations
        .iter()
        .map(|d| (d.icon, d.corner))
        .collect();
    assert_eq!(
        corners,
        [
            (IconId(1), Corner::BottomRight),
            (IconId(2), Corner::TopLeft)
        ]
    );
}

/// Scenario "Coin inconnu".
#[test]
fn unknown_corner() {
    let mut app = directory();
    presentation(&mut app, "Personne")["icon"] = json!({
        "decorations": [ { "when": { "_type_": "IsSet", "path": "notes" }, "icon": "personne",
                           "corner": "middle" } ]
    });
    let error = AppFile::parse(&app.to_string()).expect_err("corner");
    assert!(error.to_string().contains("middle"), "{error}");
}

/// Scenario "Section vide".
#[test]
fn empty_section() {
    let mut app = directory();
    presentation(&mut app, "Personne")["icon"] = json!({});
    let errors = errors(&app);
    assert_eq!(
        errors,
        [ConfigError::EmptyIconSection {
            class: "Personne".into()
        }]
    );
    assert!(errors[0].to_string().contains("`Personne`"));
}

/// Scenarios "Image seule" and "Attribut qui n'est pas un texte": the image of each object, read
/// in an attribute of type text, alone in its section.
#[test]
fn image_of_the_object() {
    let model = directory_model();
    let class = model.class_id("Personne").expect("Personne");
    let mut app = directory();
    presentation(&mut app, "Personne")["icon"] = json!({ "image": "notes" });
    let checked = check_with(&app, &model).expect("check");
    let section = checked
        .icon_of(&model, SetId::DEFAULT, class)
        .expect("icon");
    let notes = model.class(class).attribute("notes").expect("notes");
    assert_eq!(section.image, Some((Vec::new(), notes)));
    assert_eq!(section.default_icon, None);
    for path in ["date_naissance", "photo", "notes.x"] {
        presentation(&mut app, "Personne")["icon"] = json!({ "image": path });
        let expected = ConfigError::IconImage {
            class: "Personne".into(),
            location: "icon.image".into(),
            path: path.into(),
        };
        let errors = errors(&app);
        assert_eq!(errors, [expected]);
        assert!(errors[0].to_string().contains(path), "{}", errors[0]);
    }
}

/// The path of the image goes through the references of the object, contained or not.
#[test]
fn image_through_a_reference() {
    let model = metamodel();
    let mut app: Value = serde_json::from_str(&test_file(
        "../crates/ortelia-service/builtin/design/app.json",
    ))
    .expect("JSON");
    presentation(&mut app, "Attribute")["icon"] = json!({ "image": "type.name" });
    let checked = (AppFile::parse(&app.to_string()).expect("parse"))
        .check(&model)
        .expect("check");
    let attribute = model.class_id("Attribute").expect("Attribute");
    let section = checked.icon_of(&model, SetId::DEFAULT, attribute);
    let (via, _) = (section.and_then(|s| s.image.clone())).expect("image");
    assert_eq!(
        via,
        [model.class(attribute).reference("type").expect("type")]
    );
}

/// The icon of a rule and the conditions are checked, each error at its location.
#[test]
fn rules_checked() {
    let mut app = directory();
    presentation(&mut app, "Personne")["icon"] = json!({
        "default": "personne",
        "rules": [ { "when": { "_type_": "IsSet", "path": "non" }, "icon": "inconnue" } ]
    });
    assert_eq!(
        errors(&app),
        [
            ConfigError::UnknownIcon {
                class: "Personne".into(),
                location: "icon.rules[0]".into(),
                icon: "inconnue".into(),
            },
            ConfigError::Condition {
                class: "Personne".into(),
                error: ConditionError {
                    location: "icon.rules[0].when".into(),
                    kind: ConditionErrorKind::UnknownSegment {
                        path: "non".into(),
                        segment: "non".into(),
                        class: "Personne".into(),
                    },
                },
            },
        ]
    );
}

/// A model where `Employe` inherits from `Personne`.
fn inherited_model() -> Arc<Model> {
    let mut model: Value =
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("JSON");
    model["packages"][0]["classes"]
        .as_array_mut()
        .expect("classes")
        .push(json!({ "name": "Employe", "superClass": "Personne" }));
    compile(&model.to_string())
}

/// Scenario "Icône héritée" (`class-presentations`): `Employe` declares only a table.
#[test]
fn icon_inherited() {
    let model = inherited_model();
    let mut app = directory();
    presentation(&mut app, "Employe")["table"] = json!({ "columns": [ { "path": "nom" } ] });
    let checked = check_with(&app, &model).expect("check");
    let employe = model.class_id("Employe").unwrap();
    let personne = model.class_id("Personne").unwrap();
    assert_eq!(
        checked.icon_of(&model, SetId::DEFAULT, employe),
        checked.presentations()[&personne].icon.as_ref()
    );
    assert_eq!(
        checked
            .icon_of(&model, SetId::DEFAULT, employe)
            .unwrap()
            .default_icon,
        Some(IconId(1))
    );
}

/// Scenario "Icône redéclarée en entier" (`class-presentations`): the section of `Employe`
/// replaces that of `Personne`, decorations included.
#[test]
fn icon_declared_again_as_a_whole() {
    let model = inherited_model();
    let mut app = directory();
    presentation(&mut app, "Personne")["icon"] = json!({
        "default": "personne",
        "decorations": [ { "when": { "_type_": "IsSet", "path": "notes" }, "icon": "annuaire" } ]
    });
    presentation(&mut app, "Employe")["icon"] = json!({ "default": "annuaire" });
    let checked = check_with(&app, &model).expect("check");
    let section = checked
        .icon_of(&model, SetId::DEFAULT, model.class_id("Employe").unwrap())
        .expect("icon");
    assert_eq!(section.default_icon, Some(IconId(0)));
    assert!(section.decorations.is_empty());
}

/// The `app.json` of the directory whose column `path` of `Personne` has also the keys `keys`.
fn with_column(path: &str, keys: &Value) -> Value {
    let mut app = directory();
    let columns = presentation(&mut app, "Personne")["table"]["columns"].as_array_mut();
    let column = (columns.expect("columns").iter_mut())
        .find(|column| column["path"] == path)
        .expect("column");
    (column.as_object_mut().expect("object")).extend(keys.as_object().expect("keys").clone());
    app
}

/// A condition on the status of a person.
fn married(path: &str) -> Value {
    json!({ "_type_": "Compare", "path": path, "op": "EQ", "value": "MARIE" })
}

/// Scenarios « Icônes selon des conditions » (`app-config`) and « Icône citée par une colonne »
/// (`icons`): a rule without default; an icon that only a column cites is used.
#[test]
fn icons_of_a_column() {
    let model = directory_model();
    let icon = json!({ "_type_": "ConditionalIcon",
        "rules": [{ "when": married("situation"), "icon": "mariage" }] });
    let mut app = with_column("situation", &json!({ "icon": icon, "hideValue": true }));
    (app["icons"]["items"].as_array_mut().expect("icons"))
        .push(json!({ "id": "mariage", "file": "icons/mariage.svg" }));
    let checked = check_with(&app, &model).expect("check");
    assert_eq!(warnings(&checked), []);
    let class = model.class_id("Personne").expect("Personne");
    let table = (checked.table_of(&model, SetId::DEFAULT, class)).expect("table");
    let shown = |column: &&ortelia_config::CheckedColumn| column.icon.is_some();
    let columns: Vec<_> = table.columns.iter().filter(shown).collect();
    let [column] = columns[..] else {
        panic!("{columns:?}");
    };
    assert!(column.hide_value);
    let Some(CheckedColumnIcon::Conditional(section)) = &column.icon else {
        panic!("{:?}", column.icon);
    };
    assert_eq!((section.rules.len(), section.default_icon), (1, None));

    // The icon of the object, without another key.
    let app = with_column("nom", &json!({ "icon": { "_type_": "ObjectIcon" } }));
    let checked = check_with(&app, &model).expect("check");
    let table = (checked.table_of(&model, SetId::DEFAULT, class)).expect("table");
    assert_eq!(table.columns[0].icon, Some(CheckedColumnIcon::Object));
    assert!(!table.columns[0].hide_value);
}

/// Scenarios « Icône inconnue », « Condition fausse de forme », « Aucune icône déclarée » and
/// « Colonne vide », with the place of each error.
#[test]
fn errors_of_the_icon_of_a_column() {
    let check = |keys: Value| {
        // The third presentation, and its first column.
        let app = with_column("nom", &keys);
        assert_eq!(app["presentations"]["items"][2]["class"], "Personne");
        let found = (AppFile::parse(&app.to_string()).expect("parse"))
            .check_located(&directory_model())
            .expect_err("errors");
        let [error] = &found[..] else {
            panic!("{found:?}");
        };
        (error.what.clone(), error.at.to_string())
    };
    let class = || "Personne".to_owned();
    let conditional = |mut keys: Value| {
        keys["_type_"] = json!("ConditionalIcon");
        json!({ "icon": keys })
    };

    let (error, at) = check(conditional(json!({ "default": "persone" })));
    let location = "table.columns[0].icon.default".to_owned();
    let icon = "persone".to_owned();
    assert_eq!(
        error,
        ConfigError::UnknownIcon {
            class: class(),
            location,
            icon
        }
    );
    assert_eq!(at, "presentations.items[2].table.columns[0].icon.default");

    let rule = json!({ "when": married("prenon"), "icon": "personne" });
    let (error, at) = check(conditional(json!({ "rules": [rule] })));
    assert!(error.to_string().contains("`prenon`"), "{error}");
    let place = "presentations.items[2].table.columns[0].icon.rules[0].when.path";
    assert_eq!(at, place);

    let (error, at) = check(conditional(json!({ "image": "date_naissance" })));
    assert!(matches!(error, ConfigError::IconImage { .. }), "{error}");
    assert_eq!(at, "presentations.items[2].table.columns[0].icon.image");

    let (class, path) = (class(), "nom".to_owned());
    let (error, at) = check(conditional(json!({})));
    assert!(
        error.to_string().contains("`Personne`: column `nom`"),
        "{error}"
    );
    assert_eq!(
        error,
        ConfigError::EmptyColumnIcon {
            class: class.clone(),
            path: path.clone()
        }
    );
    assert_eq!(at, "presentations.items[2].table.columns[0].icon");

    let (error, at) = check(json!({ "hideValue": true }));
    assert_eq!(error, ConfigError::HiddenColumn { class, path });
    assert_eq!(at, "presentations.items[2].table.columns[0].hideValue");
}

/// Scenario « Genre inconnu », and a key of an icon of the object.
#[test]
fn unknown_kind_of_icon_of_a_column() {
    let error = |icon: Value| {
        let app = with_column("nom", &json!({ "icon": icon }));
        (AppFile::parse(&app.to_string()).expect_err("refused")).to_string()
    };
    let unknown = error(json!({ "_type_": "Image" }));
    assert!(unknown.contains("Image"), "{unknown}");
    let key = error(json!({ "_type_": "ObjectIcon", "default": "personne" }));
    assert!(key.contains("default"), "{key}");
}
