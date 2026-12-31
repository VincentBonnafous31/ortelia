//! Tests of the sets of presentations (`presentationSets`, specifications `app-config` and
//! `class-presentations`): their names and parents, the lookup of a section in a set then in
//! its parents, the set of a widget, and the children of a tree in a set.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedElement, CheckedLabel, CheckedView, ConfigError, SetId, Shown,
};
use ortelia_model::metamodel::{ClassId, Model, ModelFile};
use ortelia_model::validation::Feature;
use serde_json::{Value, json};

/// A model where `Employe` inherits from `Personne`, and an `Annuaire` designates its `doyen`.
const MODEL: &str = r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [ { "name": "annuaire", "type": "Annuaire" } ] },
    { "name": "Annuaire", "references": [
        { "name": "personnes", "type": "Personne", "upperBound": -1 },
        { "name": "doyen", "type": "Personne", "containment": false } ] },
    { "name": "Personne", "attributes": [
        { "name": "nom", "type": "String", "identifier": true } ] },
    { "name": "Employe", "superClass": "Personne",
      "attributes": [ { "name": "matricule", "type": "Int" } ] } ] } ] }"#;

fn model() -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(MODEL).expect("parse")]).expect("compile"))
}

/// An application with the given default presentations and sets, and a table of the persons.
fn app(presentations: Value, sets: Value) -> Value {
    json!({ "formatVersion": "0.66", "id": "a", "name": "A", "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
                       "target": "/" } ],
        "presentations": { "items": presentations },
        "presentationSets": sets,
        "window": { "content": { "_type_": "View", "id": "v",
            "widget": { "_type_": "Table", "data": "/annuaire/personnes" } } } })
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    let file = AppFile::parse(&app.to_string()).unwrap_or_else(|e| panic!("{e}"));
    file.check(&model())
}

/// The errors of the check of `app`; the message of the first one cites each of `cited`.
fn errors(app: &Value, cited: &[&str]) -> Vec<ConfigError> {
    let errors = check(app).expect_err("errors");
    let message = errors[0].to_string();
    for part in cited {
        assert!(message.contains(part), "{part}: {message}");
    }
    errors
}

fn class(model: &Model, name: &str) -> ClassId {
    model.class_id(name).expect(name)
}

/// The paths of the fields of a form, in their order.
fn fields(model: &Model, elements: &[CheckedElement]) -> Vec<String> {
    elements
        .iter()
        .filter_map(|element| match element {
            CheckedElement::Field(field) => Some(match field.shown {
                Shown::Attribute(attr) => model.attribute(attr).name().to_owned(),
                Shown::Link(reference) => model.reference(reference).name().to_owned(),
            }),
            _ => None,
        })
        .collect()
}

/// A form of the single field `path`.
fn form(path: &str) -> Value {
    json!({ "elements": [ { "_type_": "Field", "path": path } ] })
}

/// Scenario « Parent inconnu ».
#[test]
fn unknown_parent() {
    let app = app(
        json!([]),
        json!([ { "name": "compact", "extends": "court" } ]),
    );
    assert_eq!(
        errors(&app, &["`compact`", "`court`"]),
        [ConfigError::UnknownParentSet {
            set: "compact".into(),
            parent: "court".into()
        }]
    );
}

/// Scenario « Cycle de parents »: reported once, from its first set; a set that extends a set of
/// the cycle is not in it.
#[test]
fn cycle_of_parents() {
    let app = app(
        json!([]),
        json!([ { "name": "c", "extends": "a" }, { "name": "a", "extends": "b" },
                { "name": "b", "extends": "a" } ]),
    );
    assert_eq!(
        errors(&app, &["a -> b -> a"]),
        [ConfigError::PresentationSetCycle {
            sets: vec!["a".into(), "b".into(), "a".into()]
        }]
    );
    // A set that extends itself.
    let app = self::app(json!([]), json!([ { "name": "a", "extends": "a" } ]));
    assert_eq!(
        errors(&app, &["a -> a"]),
        [ConfigError::PresentationSetCycle {
            sets: vec!["a".into(), "a".into()]
        }]
    );
}

/// Scenario « Nom en double ».
#[test]
fn duplicate_name() {
    let app = app(
        json!([]),
        json!([ { "name": "compact" }, { "name": "compact" }, { "name": "compact" } ]),
    );
    assert_eq!(
        errors(&app, &["`compact`"]),
        [ConfigError::DuplicatePresentationSet {
            set: "compact".into()
        }]
    );
}

/// Scenario « Même classe dans deux jeux »: one presentation per class and per set.
#[test]
fn same_class_in_two_sets() {
    let model = model();
    let personne = class(&model, "Personne");
    let app = app(
        json!([ { "class": "Personne", "form": form("nom") } ]),
        json!([ { "name": "compact", "presentations": [
            { "class": "Personne", "label": { "path": "nom" } } ] } ]),
    );
    let checked = check(&app).expect("check");
    let compact = checked.set_id("compact").expect("compact");
    assert_eq!(checked.set(compact).name.as_deref(), Some("compact"));
    assert_eq!(checked.set(compact).parent, Some(SetId::DEFAULT));
    assert!(checked.set(compact).presentations[&personne].form.is_none());
    assert!(checked.presentations()[&personne].label.is_none());

    let app = self::app(
        json!([]),
        json!([ { "name": "compact", "presentations": [
            { "class": "Personne" }, { "class": "Personne" } ] } ]),
    );
    assert_eq!(
        errors(&app, &["`compact`", "`Personne`"]),
        [ConfigError::InSet {
            set: "compact".into(),
            error: Box::new(ConfigError::DuplicatePresentation {
                class: "Personne".into()
            }),
        }]
    );
}

/// Any error in a presentation of a named set names the set: here, a child of a tree unknown in
/// the set `compact`, as in the default set.
#[test]
fn error_in_a_named_set() {
    let app = self::app(
        json!([]),
        json!([ { "name": "compact", "presentations": [
            { "class": "Annuaire", "tree": { "children": [ { "path": "persones" } ] } } ] } ]),
    );
    let errors = errors(&app, &["`compact`", "`Annuaire`", "`persones`"]);
    assert!(
        matches!(
            &errors[..],
            [ConfigError::InSet { set, error }]
                if set == "compact" && matches!(**error, ConfigError::UnknownTreeChild { .. })
        ),
        "{errors:?}"
    );
}

/// Scenario « Jeu avant classe »: in the set `compact`, the form of `Personne` hides that of
/// `Employe` in the default set.
#[test]
fn set_before_class() {
    let model = model();
    let employe = class(&model, "Employe");
    let app = app(
        json!([ { "class": "Employe", "form": form("matricule") } ]),
        json!([ { "name": "compact", "presentations": [
            { "class": "Personne", "form": form("nom") } ] } ]),
    );
    let checked = check(&app).expect("check");
    let compact = checked.set_id("compact").expect("compact");
    let in_compact = checked.form_of(&model, compact, employe).expect("form");
    assert_eq!(fields(&model, &in_compact.elements), ["nom"]);
    let by_default = checked
        .form_of(&model, SetId::DEFAULT, employe)
        .expect("form");
    assert_eq!(fields(&model, &by_default.elements), ["matricule"]);
}

/// Scenarios « Section prise au jeu parent » and « Descripteur pris au jeu parent ».
#[test]
fn section_and_description_from_the_parent_set() {
    let model = model();
    let personne = class(&model, "Personne");
    let attr = model.class(personne).attribute("nom").expect("nom");
    let nom = Feature::Attribute(attr);
    let app = app(
        json!([ { "class": "Personne", "label": { "path": "nom" },
                  "features": [ { "path": "nom", "editable": false } ] } ]),
        json!([ { "name": "compact", "presentations": [
            { "class": "Personne", "form": form("nom") } ] } ]),
    );
    let checked = check(&app).expect("check");
    let compact = checked.set_id("compact").expect("compact");
    assert_eq!(
        checked.label_of(&model, compact, personne),
        Some(&CheckedLabel::Value(Shown::Attribute(attr)))
    );
    let feature = checked
        .feature_of(&model, compact, personne, nom)
        .expect("feature");
    assert!(!feature.editable);
    // The subclass finds them too, through the chain of the sets.
    let employe = class(&model, "Employe");
    assert!(checked.label_of(&model, compact, employe).is_some());
    assert!(checked.feature_of(&model, compact, employe, nom).is_some());
}

/// Scenario « Jeu dérivé d'un jeu nommé »: a section is searched in the set, then in its
/// parent, then in the default set.
#[test]
fn set_derived_from_a_named_set() {
    let model = model();
    let personne = class(&model, "Personne");
    let app = app(
        json!([ { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] } } ]),
        json!([ { "name": "derive", "extends": "base", "presentations": [
                    { "class": "Personne", "form": form("nom") } ] },
                { "name": "base", "presentations": [
                    { "class": "Personne", "label": { "path": "nom" } } ] } ]),
    );
    let checked = check(&app).expect("check");
    let (base, derived) = (
        checked.set_id("base").expect("base"),
        checked.set_id("derive").expect("derive"),
    );
    assert_eq!(checked.set(derived).parent, Some(base));
    assert_eq!(checked.set(base).parent, Some(SetId::DEFAULT));
    assert!(checked.form_of(&model, derived, personne).is_some());
    assert!(checked.form_of(&model, base, personne).is_none());
    assert!(checked.label_of(&model, derived, personne).is_some());
    assert!(checked.table_of(&model, derived, personne).is_some());
    assert!(checked.label_of(&model, SetId::DEFAULT, personne).is_none());
}

/// Scenario « Jeu inconnu », then the set of a widget, resolved in the view checked.
#[test]
fn set_of_a_widget() {
    let mut app = app(json!([]), json!([ { "name": "court" } ]));
    app["window"]["content"] = json!({ "_type_": "View", "id": "proprietes",
        "widget": { "_type_": "Form", "presentations": "compact" } });
    assert_eq!(
        errors(&app, &["`proprietes`", "`compact`"]),
        [ConfigError::UnknownWidgetSet {
            view: "proprietes".into(),
            set: "compact".into()
        }]
    );
    app["window"]["content"]["widget"]["presentations"] = json!("court");
    let checked = check(&app).expect("check");
    let court = checked.set_id("court").expect("court");
    assert!(matches!(
        checked.window.views()[0],
        CheckedView::Form { set, .. } if *set == court
    ));
    // A table and a tree too.
    app["window"]["content"]["widget"] =
        json!({ "_type_": "Table", "data": "/annuaire/personnes", "presentations": "court" });
    let checked = check(&app).expect("check");
    assert_eq!(checked.window.table_views()[0].set, court);
    app["window"]["content"]["widget"] =
        json!({ "_type_": "Tree", "data": "/", "presentations": "court" });
    let checked = check(&app).expect("check");
    assert_eq!(checked.window.tree_views()[0].set, court);
}

/// Scenarios « Enfant non contenant dans un jeu de choix » and « Héritage déroulé dans un jeu
/// de choix »: a child through a non-containment reference, in a set no tree view uses, is
/// accepted; in the set of a tree view, or in one of its parents, it is refused.
#[test]
fn tree_children_in_a_set() {
    let child = json!([ { "class": "Annuaire", "tree": { "children": [
        { "path": "doyen", "inline": true } ] } } ]);
    let tree = |set: Option<&str>| {
        let mut widget = json!({ "_type_": "Tree", "data": "/" });
        if let Some(set) = set {
            widget["presentations"] = json!(set);
        }
        json!({ "_type_": "View", "id": "arbre", "widget": widget })
    };
    let mut app = app(
        json!([]),
        json!([ { "name": "choix", "presentations": child },
                { "name": "fenetre" } ]),
    );
    app["window"]["content"] = tree(None);
    check(&app).expect("no tree view uses `choix`");
    app["window"]["content"] = tree(Some("fenetre"));
    check(&app).expect("`fenetre` does not extend `choix`");
    app["window"]["content"] = tree(Some("choix"));
    let refused = ConfigError::WindowTreeChild {
        view: "arbre".into(),
        class: "Annuaire".into(),
        path: "doyen".into(),
    };
    // In the set `choix`, which the error names.
    assert_eq!(
        errors(&app, &["`choix`", "`arbre`", "`Annuaire`", "`doyen`"]),
        [ConfigError::InSet {
            set: "choix".into(),
            error: Box::new(refused.clone()),
        }]
    );
    // In the default set, the parent of `fenetre`.
    let mut app = self::app(child, json!([ { "name": "fenetre" } ]));
    app["window"]["content"] = tree(Some("fenetre"));
    assert_eq!(errors(&app, &[]), [refused]);
}
