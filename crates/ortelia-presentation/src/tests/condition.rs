//! Tests of the conditions on the data of an application (specification `conditions`): the model
//! editor, whose data are `annuaire.model.json` and the base types, read by ortelia-service.
//! The conditions are checked and evaluated by ortelia-model, which tests them on documents
//! built object by object.

use ortelia_model::condition::{CheckedCondition, ConditionDef, check_condition, holds};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;

use crate::test_support::test_data;

fn editor() -> AppContext {
    AppContext::open_design(&test_data().join("annuaire/annuaire.model.json"), None)
        .expect("model editor")
}

/// The condition `json`, checked against `class` of the model of the editor.
fn condition(store: &Store, class: &str, json: &str) -> CheckedCondition {
    let model = store.model();
    let def: ConditionDef = serde_json::from_str(json).expect("condition");
    let mut errors = Vec::new();
    check_condition(
        model,
        model.class_id(class).expect("class"),
        &def,
        "when",
        &mut errors,
    )
    .unwrap_or_else(|| panic!("{errors:?}"))
}

/// The object of class `class`, or of one of its subclasses, whose `name` is `name`; the first
/// in the order of the document.
fn named(store: &Store, root: ObjectId, class: &str, name: &str) -> ObjectId {
    let model = store.model();
    let class = model.class_id(class).expect("class");
    store
        .descendants(root)
        .into_iter()
        .find(|&obj| {
            let obj_class = store.class_of(obj);
            model.is_subclass_of(obj_class, class)
                && model
                    .class(obj_class)
                    .attribute("name")
                    .is_some_and(|attr| store.get(obj, attr) == Value::Str(name))
        })
        .unwrap_or_else(|| panic!("no {name}"))
}

fn results(store: &Store, condition: &CheckedCondition, objs: &[ObjectId]) -> Vec<bool> {
    objs.iter()
        .map(|&obj| holds(condition, store, obj, &Edits::default()))
        .collect()
}

/// Scenarios "Type d'un attribut" and "Sous-classe": `situation` is of type
/// `SituationFamiliale`, an enum, and `nom` of type `String`, a base type of the read-only
/// source.
#[test]
fn class_of_the_designated_object() {
    let context = editor();
    let (store, root) = (context.document().store(), context.document().root());
    let situation = named(store, root, "Attribute", "situation");
    let nom = named(store, root, "Attribute", "nom");
    let enum_type = condition(
        store,
        "Attribute",
        r#"{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }"#,
    );
    assert_eq!(results(store, &enum_type, &[situation, nom]), [true, false]);
    let is_type = condition(
        store,
        "Type",
        r#"{ "_type_": "InstanceOf", "class": "Type" }"#,
    );
    let types = [
        named(store, root, "Type", "SituationFamiliale"),
        named(store, root, "Type", "String"),
    ];
    assert_eq!(results(store, &is_type, &types), [true, true]);
}

/// The names of the package of the directory are unique among its classes, enums and data
/// types; none of its classes is its own super class, nor has an abstract super class.
#[test]
fn package_of_the_directory() {
    let context = editor();
    let (store, root) = (context.document().store(), context.document().root());
    let classes: Vec<ObjectId> = ["Racine", "Annuaire", "Personne"]
        .iter()
        .map(|name| named(store, root, "Class", name))
        .collect();
    let unique = condition(
        store,
        "Class",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }"#,
    );
    assert_eq!(results(store, &unique, &classes), [true, true, true]);
    let cycle = condition(
        store,
        "Class",
        r#"{ "_type_": "Cycle", "path": "superClass" }"#,
    );
    assert_eq!(results(store, &cycle, &classes), [false, false, false]);
    let abstract_super = condition(
        store,
        "Class",
        r#"{ "_type_": "Compare", "path": "superClass.abstract", "op": "EQ", "value": "true" }"#,
    );
    assert_eq!(
        results(store, &abstract_super, &classes),
        [false, false, false]
    );
    // The base types are unique in their list, which `among` does not name.
    let base_type = condition(
        store,
        "BaseType",
        r#"{ "_type_": "Unique", "path": "name" }"#,
    );
    let string = named(store, root, "BaseType", "String");
    assert_eq!(results(store, &base_type, &[string]), [true]);
}
