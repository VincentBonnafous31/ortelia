//! Tests of the non-containment references in `app.json` (specification `app-config`,
//! requirements « Référence non contenante montrée par une présentation » and « Contenance
//! exigée », and `conditions`): on a small model shaped like the metamodel, where a `Class` has
//! a `superClass` and an `Attribute` a `type`, both non-containment references to a class, and
//! the classes it `uses`, a list of non-containment references.

mod common;

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedCondition, CheckedElement, CheckedLabel, CheckedPiece,
    CheckedWidget, ConditionError, ConditionErrorKind, ConfigError, Shown, Target,
};
use ortelia_model::metamodel::{Model, ModelFile};
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
    { "name": "Package", "references": [
        { "name": "classes", "type": "Class", "upperBound": -1 } ] },
    { "name": "Class",
      "attributes": [
        { "name": "name", "type": "String", "lowerBound": 1, "identifier": true },
        { "name": "abstract", "type": "Boolean" } ],
      "references": [
        { "name": "superClass", "type": "Class", "containment": false },
        { "name": "attributes", "type": "Attribute", "upperBound": -1 } ] },
    { "name": "Attribute",
      "attributes": [ { "name": "name", "type": "String", "lowerBound": 1 } ],
      "references": [
        { "name": "type", "type": "Class", "lowerBound": 1, "containment": false },
        { "name": "uses", "type": "Class", "upperBound": -1, "containment": false } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile"))
}

/// An application of root `Package`, with a source of the classes, a table of the classes, and
/// the labels of the template `libelle-attribut`.
fn app() -> Value {
    json!({ "formatVersion": "0.73", "id": "m", "name": "M", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [{ "code": "fr" }], "items": [
            { "_type_": "TextLabel", "key": "libelle-attribut", "texts": [
                { "lang": "fr", "text": "Attribut {name} : {type}" } ] } ] },
        "model": { "file": "m.model.json", "root": "Package" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json", "target": "/classes" } ],
        "presentations": { "items": [] },
        "window": { "content": { "_type_": "View", "id": "v",
            "widget": { "_type_": "Table", "data": "/classes" } } } })
}

/// The presentation of `class` in `app`, created if absent.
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

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    let file = AppFile::parse(&app.to_string()).unwrap_or_else(|e| panic!("{e}"));
    file.check(&model())
}

/// The single error of the check of `app`; its message cites each of `cited`.
fn single_error(app: &Value, cited: &[&str]) -> ConfigError {
    common::single_error(check(app), cited)
}

/// A reference is shown wherever an attribute is: a label, a template, a column, a field with
/// its default widget, with `ComboBox` and with `TextField` (scenario « Liste ou texte pour une
/// référence simple »), a condition `IsSet` (scenario « Référence renseignée » of `conditions`,
/// and the template of the editor in a test model). A list of references is a text by default.
#[test]
fn reference_shown_by_a_presentation() {
    let mut app = app();
    *presentation(&mut app, "Class") = json!({ "class": "Class",
        "label": { "path": "superClass" },
        "table": { "columns": [ { "path": "name" }, { "path": "superClass" } ],
                   "sort": [ { "path": "superClass" } ] },
        "form": { "elements": [
            { "_type_": "Field", "path": "superClass" },
            { "_type_": "Field", "path": "superClass", "widget": { "_type_": "ComboBox" } },
            { "_type_": "Field", "path": "superClass", "widget": { "_type_": "TextField" } } ] },
        "icon": { "rules": [ { "when": { "_type_": "IsSet", "path": "superClass" },
                               "icon": "classe" } ] } });
    *presentation(&mut app, "Attribute") = json!({ "class": "Attribute",
        "label": { "text": "libelle-attribut" },
        "form": { "elements": [ { "_type_": "Field", "path": "uses" } ] } });
    app["icons"]["items"] = json!([ { "id": "classe", "file": "classe.svg" } ]);
    let checked = check(&app).unwrap_or_else(|e| panic!("{e:?}"));

    let model = model();
    let class = model.class_id("Class").expect("Class");
    let attribute = model.class_id("Attribute").expect("Attribute");
    let super_class = Shown::Link(
        model
            .class(class)
            .reference("superClass")
            .expect("superClass"),
    );
    let r#type = Shown::Link(model.class(attribute).reference("type").expect("type"));
    let presentation = &checked.presentations()[&class];
    assert_eq!(presentation.label, Some(CheckedLabel::Value(super_class)));
    let table = presentation.table.as_ref().expect("table");
    assert_eq!(table.columns[1].shown, super_class.into());
    assert_eq!(table.sort[0].0, super_class.into());
    let widgets = |class| {
        let form = checked.presentations()[&class].form.as_ref().expect("form");
        form.elements
            .iter()
            .map(|element| match element {
                CheckedElement::Field(field) => (field.shown, field.widget.clone()),
                _ => panic!("a field"),
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        widgets(class),
        [
            (super_class, CheckedWidget::ComboBox),
            (super_class, CheckedWidget::ComboBox),
            (super_class, CheckedWidget::TextField)
        ]
    );
    let uses = Shown::Link(model.class(attribute).reference("uses").expect("uses"));
    assert_eq!(widgets(attribute), [(uses, CheckedWidget::TextField)]);
    let icon = presentation.icon.as_ref().expect("icon");
    let Shown::Link(super_class_ref) = super_class else {
        panic!("a link");
    };
    assert_eq!(
        icon.rules[0].0,
        CheckedCondition::IsSet(Target {
            via: Vec::new(),
            feature: Feature::Reference(super_class_ref),
        })
    );
    let Some(CheckedLabel::Template(template)) = &checked.presentations()[&attribute].label else {
        panic!("a template");
    };
    let parts = template.by_language[0].as_ref().expect("text");
    assert_eq!(parts[0].pieces[3], CheckedPiece::Value(r#type));
}

/// Scenario « Case pour une référence ».
#[test]
fn check_box_for_a_reference() {
    let mut app = app();
    presentation(&mut app, "Class")["form"] = json!({ "elements": [
        { "_type_": "Field", "path": "superClass", "widget": { "_type_": "CheckBox" } } ] });
    let error = single_error(&app, &["superClass", "CheckBox"]);
    assert!(
        matches!(error, ConfigError::WidgetMismatch { .. }),
        "{error:?}"
    );
}

/// Scenario « Liste pour une référence multiple ».
#[test]
fn combo_box_for_a_list_of_references() {
    let mut app = app();
    presentation(&mut app, "Attribute")["form"] = json!({ "elements": [
        { "_type_": "Field", "path": "uses", "widget": { "_type_": "ComboBox" } } ] });
    let error = single_error(&app, &["uses", "ComboBox"]);
    assert!(
        matches!(error, ConfigError::WidgetMismatch { .. }),
        "{error:?}"
    );
}

/// Scenario « Descripteur d'une référence ».
#[test]
fn feature_of_a_reference() {
    let mut app = app();
    presentation(&mut app, "Class")["features"] =
        json!([ { "path": "superClass", "editable": false } ]);
    assert_eq!(
        single_error(&app, &["Class", "superClass"]),
        ConfigError::FeatureReference {
            class: "Class".into(),
            path: "superClass".into()
        }
    );
}

/// Scenario « Cible qui traverse une référence non contenante », with the root `Class`.
#[test]
fn target_through_a_non_containment_reference() {
    let mut app = app();
    app["model"]["root"] = json!("Class");
    app["sources"][0]["target"] = json!("/superClass");
    app["window"]["content"]["widget"]["data"] = json!("/attributes");
    assert_eq!(
        single_error(&app, &["superClass"]),
        ConfigError::NotContainment {
            class: "Class".into(),
            reference: "superClass".into()
        }
    );
}

/// The data of a view cannot go through a non-containment reference either.
#[test]
fn data_through_a_non_containment_reference() {
    let mut app = app();
    app["model"]["root"] = json!("Class");
    app["sources"][0]["target"] = json!("/attributes");
    app["window"]["content"]["widget"]["data"] = json!("/superClass/attributes");
    assert_eq!(
        single_error(&app, &["superClass"]),
        ConfigError::NotContainment {
            class: "Class".into(),
            reference: "superClass".into()
        }
    );
}

/// Scenario « Enfant d'arbre non contenant »: the presentation of `Attribute` is read by a tree
/// view of the window.
#[test]
fn non_containment_tree_child() {
    let mut app = app();
    app["window"]["content"]["widget"] = json!({ "_type_": "Tree", "data": "/" });
    presentation(&mut app, "Attribute")["tree"] = json!({ "children": [ { "path": "type" } ] });
    assert_eq!(
        single_error(&app, &["`v`", "Attribute", "type"]),
        ConfigError::WindowTreeChild {
            view: "v".into(),
            class: "Attribute".into(),
            path: "type".into()
        }
    );
}

/// Scenario « Enfant non contenant dans un jeu de choix », in the default set: a presentation
/// that no tree view of the window reads may follow a non-containment reference.
#[test]
fn non_containment_tree_child_without_tree_view() {
    let mut app = app();
    presentation(&mut app, "Attribute")["tree"] = json!({ "children": [ { "path": "type" } ] });
    check(&app).expect("no tree view");
}

/// Scenario « Héritage déroulé » (`app-config`): a child through a non-containment reference,
/// whose objects give way to their children, in a presentation no tree view reads.
#[test]
fn inherited_properties_unrolled() {
    let mut app = app();
    presentation(&mut app, "Class")["tree"] = json!({ "children": [
        { "path": "superClass", "inline": true }, { "path": "attributes" } ] });
    let checked = check(&app).expect("check");
    let model = model();
    let class = model.class_id("Class").expect("Class");
    let children = checked.presentations()[&class].tree.as_ref().expect("tree");
    let reference = |name| model.class(class).reference(name).expect(name);
    assert_eq!(children[0].links, [reference("superClass")]);
    assert!(children[0].inline);
    assert_eq!(children[1].links, [reference("attributes")]);
    assert!(!children[1].inline);
}

/// Scenarios « Classe d'un enfant » and « Classe étrangère à l'enfant »: the class of a child is
/// that of the objects of its path, or a subclass; a tree of the window has none.
#[test]
fn class_of_a_tree_child() {
    let mut app = app();
    presentation(&mut app, "Package")["tree"] =
        json!({ "children": [ { "path": "classes", "class": "Class" } ] });
    let checked = check(&app).expect("check");
    let model = model();
    let id = |name| model.class_id(name).expect(name);
    let children = checked.presentations()[&id("Package")].tree.as_ref();
    assert_eq!(children.expect("tree")[0].class, Some(id("Class")));

    app["window"]["content"]["widget"] = json!({ "_type_": "Tree", "data": "/" });
    assert_eq!(
        single_error(&app, &["`v`", "`Package`", "`classes`"]),
        ConfigError::WindowTreeChild {
            view: "v".into(),
            class: "Package".into(),
            path: "classes".into()
        }
    );

    app["window"]["content"]["widget"] = json!({ "_type_": "Table", "data": "/classes" });
    for only in ["Attribute", "Inconnue"] {
        presentation(&mut app, "Package")["tree"]["children"][0]["class"] = json!(only);
        assert_eq!(
            single_error(&app, &["`Package`", "`classes`", only]),
            ConfigError::TreeChildClass {
                class: "Package".into(),
                path: "classes".into(),
                only: only.into(),
                target: "Class".into()
            }
        );
    }
}

/// Scenario « Icône d'un nœud intermédiaire inconnue »; and an intermediate node in a tree of
/// the window.
#[test]
fn intermediate_node_of_a_tree_child() {
    let mut app = app();
    app["window"]["content"]["widget"] = json!({ "_type_": "Tree", "data": "/" });
    app["icons"] = json!({ "items": [ { "id": "classe", "file": "classe.svg" } ] });
    presentation(&mut app, "Package")["tree"] =
        json!({ "children": [ { "path": "classes", "group": true, "icon": "classe" } ] });
    let checked = check(&app).expect("check");
    let package = model().class_id("Package").expect("Package");
    let children = checked.presentations()[&package].tree.as_ref();
    let child = &children.expect("tree")[0];
    assert!(child.group);
    assert_eq!(checked.icons[child.icon.expect("icon").0].id, "classe");

    presentation(&mut app, "Package")["tree"]["children"][0]["icon"] = json!("gare");
    let errors = check(&app).expect_err("unknown icon");
    assert!(
        errors.contains(&ConfigError::UnknownIcon {
            class: "Package".into(),
            location: "tree.children[0]".into(),
            icon: "gare".into()
        }),
        "{errors:?}"
    );
}

/// Scenario « Contenance déroulée ».
#[test]
fn contained_objects_unrolled_in_a_tree_of_the_window() {
    let mut app = app();
    app["window"]["content"]["widget"] = json!({ "_type_": "Tree", "data": "/" });
    presentation(&mut app, "Package")["tree"] =
        json!({ "children": [ { "path": "classes", "inline": true, "group": true } ] });
    check(&app).unwrap_or_else(|errors| panic!("{errors:?}"));
}

/// Scenario « Héritage déroulé dans l'arbre de la fenêtre »: the same child, in a presentation
/// that a tree view of the window reads, is refused; so is a child with a condition.
#[test]
fn inherited_properties_unrolled_in_a_tree_of_the_window() {
    let mut app = app();
    app["window"]["content"]["widget"] = json!({ "_type_": "Tree", "data": "/" });
    presentation(&mut app, "Class")["tree"] =
        json!({ "children": [ { "path": "superClass", "inline": true } ] });
    assert_eq!(
        single_error(&app, &["`v`", "`Class`", "`superClass`"]),
        ConfigError::WindowTreeChild {
            view: "v".into(),
            class: "Class".into(),
            path: "superClass".into()
        }
    );
    presentation(&mut app, "Class")["tree"] = json!({ "children": [ { "path": "attributes",
        "when": { "_type_": "IsSet", "path": "superClass" } } ] });
    assert_eq!(
        single_error(&app, &["`attributes`"]),
        ConfigError::WindowTreeChild {
            view: "v".into(),
            class: "Class".into(),
            path: "attributes".into()
        }
    );
    // A path of two links, even of containment references.
    presentation(&mut app, "Package")["tree"] =
        json!({ "children": [ { "path": "classes.attributes" } ] });
    presentation(&mut app, "Class")["tree"] = json!({ "children": [] });
    single_error(&app, &["`classes.attributes`"]);
}

/// Scenario « Condition sur une propriété absente » of a child of a tree: its error is located
/// in the child.
#[test]
fn condition_of_a_tree_child_on_an_absent_property() {
    let mut app = app();
    presentation(&mut app, "Attribute")["tree"] = json!({ "children": [ { "path": "type",
        "when": { "_type_": "IsSet", "path": "unit" } } ] });
    assert_eq!(
        single_error(&app, &["Attribute", "unit", "tree.children[0].when"]),
        ConfigError::Condition {
            class: "Attribute".into(),
            error: ConditionError {
                location: "tree.children[0].when".into(),
                kind: ConditionErrorKind::UnknownSegment {
                    path: "unit".into(),
                    segment: "unit".into(),
                    class: "Attribute".into()
                },
            },
        }
    );
}

/// A creation in a non-containment reference is refused.
#[test]
fn creation_in_a_non_containment_reference() {
    let mut app = app();
    app["actions"]["items"] = json!([ { "_type_": "Create", "id": "a", "label": "action-a",
                               "owner": "Class", "reference": "superClass" } ]);
    assert_eq!(
        single_error(&app, &["Class", "superClass"]),
        ConfigError::NotContainment {
            class: "Class".into(),
            reference: "superClass".into()
        }
    );
}

/// Scenario « Comparaison d'une référence ».
#[test]
fn comparison_of_a_reference() {
    let mut app = app();
    app["icons"]["items"] = json!([ { "id": "classe", "file": "classe.svg" } ]);
    presentation(&mut app, "Class")["icon"] = json!({ "rules": [
        { "when": { "_type_": "Compare", "path": "superClass", "op": "EQ", "value": "Feature" },
          "icon": "classe" } ] });
    assert_eq!(
        single_error(&app, &["superClass"]),
        ConfigError::Condition {
            class: "Class".into(),
            error: ConditionError {
                location: "icon.rules[0].when".into(),
                kind: ConditionErrorKind::NotAnAttribute {
                    path: "superClass".into()
                },
            },
        }
    );
}

/// Scenarios « Sources de l'éditeur » and « Gabarit de l'éditeur »: the `app.json` of the application of design
/// is checked against the metamodel and the classes of the editor; its template
/// `libelle-attribut` cites `{type}`, a non-containment reference of `Attribute`.
#[test]
fn application_of_the_editor() {
    let design_file = |path: &str| {
        let path = format!(
            "{}/../ortelia-service/builtin/design/{path}",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    };
    // Loaded as Ortelia loads it: with the metamodel built into Ortelia, which it imports.
    let text = design_file("editor.model.json");
    let model = Arc::new(
        Model::load_texts("editor.model.json", &[("editor.model.json", &text)]).expect("model"),
    );
    let file = AppFile::parse(&design_file("app.json")).unwrap_or_else(|e| panic!("{e}"));
    let checked = file.check(&model).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let sources: Vec<(&str, bool)> = checked
        .sources
        .iter()
        .map(|s| (s.id.as_str(), s.read_only))
        .collect();
    assert_eq!(
        sources,
        [
            ("modele", false),
            ("types-de-base", true),
            ("unites", true),
            ("application", false)
        ]
    );
    // The source of the imported models follows `modele`.
    let imports = &checked.model_imports;
    assert_eq!(imports.len(), 1);
    assert_eq!(imports[0].id, "modeles-importes");
    assert_eq!(checked.sources[imports[0].of].id, "modele");
}

/// Scenario « Clé du message d'une contrainte » (`labels`): the key of the message of a
/// constraint of the model is free; a key that nothing cites still gives a warning.
#[test]
fn key_of_the_message_of_a_constraint() {
    let text = MODEL.replace(
        r#"{ "name": "abstract", "type": "Boolean" } ],"#,
        r#"{ "name": "abstract", "type": "Boolean" } ],
      "constraints": [ { "name": "cycleHeritage", "message": "contrainte-cycle-heritage",
        "condition": { "_type_": "Not", "condition": { "_type_": "Cycle", "path": "superClass" } } } ],"#,
    );
    let model =
        Arc::new(Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile"));
    let mut app = app();
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    for key in ["contrainte-cycle-heritage", "contrainte-cycle-heritag"] {
        labels.push(json!({ "_type_": "TextLabel", "key": key, "texts": [
            { "lang": "fr", "text": "La classe hérite d'elle-même." } ] }));
    }
    let file = AppFile::parse(&app.to_string()).unwrap_or_else(|e| panic!("{e}"));
    let checked = file.check(&model).unwrap_or_else(|e| panic!("{e:?}"));
    let warnings: Vec<String> = checked.warnings.iter().map(ToString::to_string).collect();
    assert!(
        !warnings
            .iter()
            .any(|w| w.contains("contrainte-cycle-heritage`")),
        "{warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("contrainte-cycle-heritag`")),
        "{warnings:?}"
    );
}
