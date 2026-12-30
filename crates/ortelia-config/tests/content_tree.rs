//! Tests of the widget `ContentTree` of a content (specification `app-config`): its reference, the
//! children of the classes that it reaches, and its key `fill`.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedContentWidget, CheckedElement, ConfigError, ContentRefusal,
    FillFault,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

/// A page of blocks: a text, or a box that contains blocks and designates one.
const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [ { "name": "page", "type": "Page" } ] },
    { "name": "Page", "attributes": [ { "name": "titre", "type": "String" } ],
      "references": [ { "name": "blocs", "type": "Bloc", "upperBound": -1 },
                      { "name": "formes", "type": "Forme", "upperBound": -1 } ] },
    { "name": "Bloc", "abstract": true, "attributes": [
        { "name": "id", "type": "String", "identifier": true } ] },
    { "name": "Texte", "superClass": "Bloc", "attributes": [
        { "name": "chemin", "type": "String" }, { "name": "rang", "type": "Int" } ] },
    { "name": "Boite", "superClass": "Bloc", "references": [
        { "name": "blocs", "type": "Bloc", "upperBound": -1 },
        { "name": "voisin", "type": "Bloc", "containment": false } ] },
    { "name": "Forme", "abstract": true } ] } ] }"#;

/// An application whose form view reads the presentations `presentations`.
fn app(presentations: Value) -> Value {
    json!({ "formatVersion": "0.60", "id": "a", "name": "A", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "manquants",
              "texts": [ { "lang": "fr", "text": "Manquants" } ] } ] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "choosers": [
            { "_type_": "TreeChooser", "id": "chemin", "source": ".", "result": "Path",
              "selectable": [ { "class": "Bloc" } ] },
            { "_type_": "TreeChooser", "id": "objets", "source": ".", "result": "Objects",
              "selectable": [ { "class": "Bloc" } ] } ],
        "presentations": { "items": presentations },
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Form" } } } })
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    let model = Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile");
    AppFile::parse(&app.to_string())
        .unwrap_or_else(|e| panic!("{e}"))
        .check(&Arc::new(model))
}

fn tree(path: &str) -> Value {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentTree" } })
}

fn form(class: &str, element: Value) -> Value {
    json!({ "class": class, "form": { "elements": [ element ] } })
}

/// The form of `Page` with a tree of its blocks, whose key `fill` has `key` set to `value`.
fn filled(key: &str, value: &str) -> Value {
    let mut field = tree("blocs");
    field["widget"]["fill"] = json!({ "label": "manquants", "class": "Texte",
        "attribute": "chemin", "chooser": "chemin" });
    field["widget"]["fill"][key] = json!(value);
    app(json!([form("Page", field)]))
}

/// Scenario "Liste de contenance": `Boite` contains itself.
#[test]
fn tree_of_a_list() {
    let checked = check(&app(json!([form("Page", tree("blocs"))]))).expect("accepted");
    let form = checked.presentations().values().next().expect("one");
    let elements = &form.form.as_ref().expect("form").elements;
    assert!(
        matches!(&elements[..], [CheckedElement::Content(content)]
            if content.widget == (CheckedContentWidget::Tree { fill: None, menu_bar: false })),
        "{elements:?}"
    );
}

/// Scenario "Référence simple", and a list that no concrete class suits.
#[test]
fn contents_that_have_no_tree() {
    for (class, path, reason) in [
        ("Racine", "page", ContentRefusal::NotAList),
        ("Page", "formes", ContentRefusal::NoClass),
    ] {
        let errors = check(&app(json!([form(class, tree(path))]))).expect_err("refused");
        assert_eq!(
            errors,
            [ConfigError::ContentTarget {
                class: class.into(),
                location: "form.elements[0]".into(),
                path: path.into(),
                widget: "ContentTree",
                reason
            }]
        );
    }
}

/// Scenario "Arbre pour un attribut", and a non-containment reference.
#[test]
fn tree_of_a_value() {
    for (class, path) in [("Page", "titre"), ("Boite", "voisin")] {
        let errors = check(&app(json!([form(class, tree(path))]))).expect_err("refused");
        let message = errors[0].to_string();
        assert!(
            message.contains(path) && message.contains("`ContentTree`"),
            "{message}"
        );
    }
}

/// Scenario "Enfants à travers une référence": in the set that the view reads only.
#[test]
fn children_through_a_reference() {
    let children = json!({ "class": "Boite", "tree": { "children": [ { "path": "voisin" } ] } });
    let page = form("Page", tree("blocs"));
    let errors = check(&app(json!([page, children]))).expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::ContentTreeChild {
            class: "Page".into(),
            location: "form.elements[0]".into(),
            path: "blocs".into(),
            child: "Boite.voisin".into(),
        }]
    );
    let mut other = app(json!([page]));
    other["presentationSets"] = json!([ { "name": "choix", "presentations": [ children ] } ]);
    check(&other).expect("no view reads this set");
}

#[test]
fn missing_objects() {
    let checked = check(&filled("label", "manquants")).expect("accepted");
    let form = checked.presentations().values().next().expect("one");
    let elements = &form.form.as_ref().expect("form").elements;
    let [CheckedElement::Content(content)] = &elements[..] else {
        panic!("{elements:?}")
    };
    let CheckedContentWidget::Tree {
        fill: Some(fill), ..
    } = &content.widget
    else {
        panic!("{content:?}")
    };
    assert_eq!(fill.label, "manquants");
    assert_eq!(checked.chooser(fill.chooser).id, "chemin");
}

/// Scenarios "Classe hors de l'arbre", "Sélecteur d'objets" and "Attribut qui n'est pas un
/// texte", and the names that designate nothing.
#[test]
fn faults_of_the_missing_objects() {
    let class = |class: &str| FillFault::ClassNotShown {
        class: class.into(),
    };
    for (key, value, fault) in [
        (
            "class",
            "Page",
            FillFault::Attribute {
                attribute: "Page.chemin".into(),
            },
        ),
        (
            "class",
            "Inconnue",
            FillFault::UnknownClass {
                class: "Inconnue".into(),
            },
        ),
        (
            "attribute",
            "rang",
            FillFault::Attribute {
                attribute: "Texte.rang".into(),
            },
        ),
        (
            "chooser",
            "x",
            FillFault::UnknownChooser {
                chooser: "x".into(),
            },
        ),
        (
            "chooser",
            "objets",
            FillFault::ChooserResult {
                chooser: "objets".into(),
            },
        ),
    ] {
        let errors = check(&filled(key, value)).expect_err("refused");
        assert_eq!(
            errors,
            [ConfigError::ContentFill {
                class: "Page".into(),
                location: "form.elements[0]".into(),
                path: "blocs".into(),
                fault
            }]
        );
    }
    // Classes that have the attribute: one out of the tree, and an abstract one.
    for (name, attribute) in [("Page", "titre"), ("Bloc", "id")] {
        let mut app = filled("class", name);
        app["presentations"]["items"][0]["form"]["elements"][0]["widget"]["fill"]["attribute"] =
            json!(attribute);
        let errors = check(&app).expect_err("refused");
        assert!(
            matches!(&errors[..], [ConfigError::ContentFill { fault, .. }] if *fault == class(name)),
            "{errors:?}"
        );
        assert!(errors[0].to_string().contains("`fill.class`"));
    }
}
