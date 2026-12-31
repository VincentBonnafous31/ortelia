//! The constraints and their conditions.

use super::*;
use crate::metamodel::Constraint;
use crate::metamodel::file::Severity;

/// A package with the abstract class `Feature` (bounds), declaring `constraints`, and its
/// subclass `Attribute`, declaring `own`.
fn bounded(constraints: &str, own: &str) -> String {
    format!(
        r#"{{ "name": "p", "classes": [
                {{ "name": "Feature", "abstract": true, "attributes": [
                    {{ "name": "lowerBound", "type": "Int" }},
                    {{ "name": "upperBound", "type": "Int" }} ],
                  "constraints": [ {constraints} ] }},
                {{ "name": "Attribute", "superClass": "Feature", "constraints": [ {own} ] }} ] }}"#
    )
}

const BOUNDS: &str = r#"{ "name": "bornes",
        "message": "contrainte-bornes",
        "condition": { "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE",
                       "other": "upperBound" } }"#;

/// Scenarios "Contrainte lue" and "Sévérité absente", and the constraint inherited.
#[test]
fn constraint_compiled() {
    let model = compile_one(&bounded(BOUNDS, "")).expect("compile");
    let feature = model.class_id("Feature").expect("Feature");
    let attribute = model.class_id("Attribute").expect("Attribute");
    let constraints: Vec<&Constraint> = model.constraints_of(feature).collect();
    assert_eq!(constraints.len(), 1);
    let bounds = constraints[0];
    assert_eq!(bounds.name(), "bornes");
    assert_eq!(bounds.class(), feature);
    assert_eq!(bounds.severity(), Severity::Error);
    assert_eq!(bounds.message(), Some("contrainte-bornes"));
    let lower = model
        .class(feature)
        .attribute("lowerBound")
        .expect("lowerBound");
    let upper = model
        .class(feature)
        .attribute("upperBound")
        .expect("upperBound");
    assert_eq!(
        &**bounds.features(),
        [Feature::Attribute(lower), Feature::Attribute(upper)]
    );
    assert!(!bounds.is_global());
    let inherited: Vec<&str> = model
        .constraints_of(attribute)
        .map(Constraint::name)
        .collect();
    assert_eq!(inherited, ["bornes"]);
    assert_eq!(model.constraints().len(), 1);
}

/// The constraints of a class follow those of its super classes, each in its order.
#[test]
fn inherited_constraints_first() {
    let own = r#"{ "name": "a", "condition": { "_type_": "IsSet", "path": "lowerBound" } },
                     { "name": "b", "severity": "WARNING",
                       "condition": { "_type_": "Unique", "path": "lowerBound" } }"#;
    let model = compile_one(&bounded(BOUNDS, own)).expect("compile");
    let attribute = model.class_id("Attribute").expect("Attribute");
    let names: Vec<&str> = model
        .constraints_of(attribute)
        .map(Constraint::name)
        .collect();
    assert_eq!(names, ["bornes", "a", "b"]);
    let b = model.constraints_of(attribute).last().expect("b");
    assert_eq!(b.severity(), Severity::Warning);
    assert!(b.is_global(), "a Unique reads the neighbours");
    let lower = model
        .class(attribute)
        .attribute("lowerBound")
        .expect("lowerBound");
    assert_eq!(&**b.features(), [Feature::Attribute(lower)]);
}

/// Scenario "Attribut inconnu dans la condition": the error names the class, the constraint
/// and the attribute, in the file of the class.
#[test]
fn unknown_attribute_in_a_condition() {
    let constraint = BOUNDS.replace(r#""other": "upperBound""#, r#""other": "upperBond""#);
    let error = compile_one(&bounded(&constraint, "")).expect_err("upperBond");
    let ModelError::Constraint {
        class,
        constraint,
        error,
    } = &error
    else {
        panic!("{error:?}");
    };
    assert_eq!((class.as_str(), constraint.as_str()), ("Feature", "bornes"));
    assert_eq!(error.location, "condition");
    let text = error.to_string();
    assert!(text.contains("upperBond"), "{text}");
    let text = format!(
        r#"{{ "formatVersion": "0.13", "packages": [ {} ] }}"#,
        bounded(&BOUNDS.replace("upperBound\"", "upperBond\""), "")
    );
    let errors =
        Model::load_texts("a.model.json", &[("a.model.json", &text)]).expect_err("upperBond");
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0].to_string();
    for part in ["a.model.json", "Feature", "bornes", "upperBond"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// Scenario "Erreur dans une condition imbriquée".
#[test]
fn error_in_a_nested_condition() {
    let constraint = r#"{ "name": "bornes", "condition": { "_type_": "Or", "conditions": [
            { "_type_": "IsSet", "path": "lowerBound" },
            { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "beaucoup" } ] } }"#;
    let error = compile_one(&bounded(constraint, "")).expect_err("beaucoup");
    let ModelError::Constraint { error, .. } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(error.location, "condition.conditions[1]");
    assert!(error.to_string().contains("beaucoup"), "{error}");
}

/// Scenario "Propriété inconnue": a path of the condition that names nothing of the class.
#[test]
fn unknown_feature() {
    let constraint = BOUNDS.replace(r#""path": "lowerBound""#, r#""path": "lowBound""#);
    let error = compile_one(&bounded(&constraint, "")).expect_err("lowBound");
    let ModelError::Constraint {
        class,
        constraint,
        error,
    } = &error
    else {
        panic!("{error:?}");
    };
    assert_eq!((class.as_str(), constraint.as_str()), ("Feature", "bornes"));
    assert!(format!("{error}").contains("lowBound"), "{error}");
}

/// Scenario "Ancienne clé `feature`": refused at the reading, as any unknown key.
#[test]
fn old_feature_key_refused() {
    let constraint = BOUNDS.replace(
        r#""name": "bornes","#,
        r#""name": "bornes", "feature": "lowerBound","#,
    );
    let json = format!(
        r#"{{ "formatVersion": "0.13", "packages": [ {} ] }}"#,
        bounded(&constraint, "")
    );
    let error = ModelFile::parse(&json).expect_err("feature");
    assert!(error.to_string().contains("feature"), "{error}");
}

/// Scenario "Chemins de chaque genre de condition": the first segment of each path, at any
/// depth, each once, in the order of the class; a path through a reference gives it.
#[test]
fn features_of_every_kind_of_condition() {
    let model = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "Feature", "abstract": true, "attributes": [
                    { "name": "lowerBound", "type": "Int" },
                    { "name": "upperBound", "type": "Int" } ] },
                { "name": "Attribute", "superClass": "Feature",
                  "attributes": [ { "name": "name", "type": "String", "identifier": true,
                                    "lowerBound": 1 },
                                  { "name": "identifier", "type": "Boolean" } ],
                  "references": [ { "name": "type", "type": "Attribute", "containment": false } ],
                  "constraints": [ { "name": "tout", "condition": { "_type_": "Or", "conditions": [
                      { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "identifier" } },
                      { "_type_": "And", "conditions": [
                          { "_type_": "Compare", "path": "type.lowerBound", "op": "EQ", "value": "1" },
                          { "_type_": "Unique", "path": "name" } ] },
                      { "_type_": "CompareAttributes", "path": "upperBound", "op": "GE",
                        "other": "lowerBound" } ] } } ] } ] }"#,
    )
    .expect("compile");
    let attribute = model.class_id("Attribute").expect("Attribute");
    let class = model.class(attribute);
    let tout = model
        .constraints_of(attribute)
        .find(|c| c.name() == "tout")
        .expect("tout");
    let names: Vec<&str> = tout
        .features()
        .iter()
        .map(|feature| match *feature {
            Feature::Attribute(attr) => class.attributes()[attr.index()].name(),
            Feature::Reference(reference) => class.references()[reference.index()].name(),
        })
        .collect();
    assert_eq!(
        names,
        ["lowerBound", "upperBound", "name", "identifier", "type"]
    );
}

/// Scenario "Condition sans chemin": an `InstanceOf` of the object itself reads nothing.
#[test]
fn condition_without_a_path() {
    let own = r#"{ "name": "instance",
                       "condition": { "_type_": "InstanceOf", "class": "Attribute" } }"#;
    let model = compile_one(&bounded(BOUNDS, own)).expect("compile");
    let attribute = model.class_id("Attribute").expect("Attribute");
    let instance = model
        .constraints_of(attribute)
        .find(|c| c.name() == "instance")
        .expect("instance");
    assert!(instance.features().is_empty());
}

/// Scenario "Nom repris par une sous-classe".
#[test]
fn constraint_name_taken_again_by_a_subclass() {
    let error = compile_one(&bounded(BOUNDS, BOUNDS)).expect_err("bornes twice");
    assert_eq!(
        error,
        ModelError::DuplicateConstraint {
            class: "Attribute".into(),
            constraint: "bornes".into(),
        }
    );
}
