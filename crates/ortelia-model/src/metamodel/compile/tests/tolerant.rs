//! The tolerant compilation: every error with its site, and the partial model.

use super::*;
use crate::metamodel::Constraint;

/// Compiles one package, tolerantly.
fn partial(json: &str) -> Compiled {
    compile(&[package(json)], &[])
}

/// The position of the declaration at `index` in the single package of a test file.
fn decl(index: usize) -> DeclPath {
    DeclPath {
        file: 0,
        packages: vec![0],
        index,
    }
}

/// Scenario "Deux erreurs dans deux classes".
#[test]
fn two_errors_in_two_classes() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [
                { "name": "A", "attributes": [ { "name": "x", "type": "Entier" } ] },
                { "name": "B", "attributes": [ { "name": "y", "type": "Reel" } ] } ] }"#,
    );
    let messages: Vec<String> = errors_of(&compiled)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages[0].contains('A') && messages[0].contains("Entier"));
    assert!(messages[1].contains('B') && messages[1].contains("Reel"));
}

/// Scenario "Attribut au type inconnu écarté".
#[test]
fn attribute_of_an_unknown_type_left_out() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [ { "name": "Personne", "attributes": [
                { "name": "nom", "type": "String" }, { "name": "age", "type": "Entier" } ] } ] }"#,
    );
    assert_eq!(
        errors_of(&compiled),
        [&ModelError::UnknownType {
            type_name: "Entier".into(),
            class: "Personne".into(),
            feature: "age".into()
        }]
    );
    let model = &compiled.model;
    let person = model.class(model.class_id("Personne").expect("Personne"));
    assert_eq!(names(person), ["nom"]);
}

/// Scenario "Super-classe inconnue ignorée".
#[test]
fn unknown_super_class_ignored() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [ { "name": "Releve", "superClass": "Inconnue",
                "attributes": [ { "name": "valeur", "type": "Float" } ] } ] }"#,
    );
    assert_eq!(
        errors_of(&compiled),
        [&ModelError::UnknownSuperClass {
            class: "Releve".into(),
            super_class: "Inconnue".into()
        }]
    );
    let model = &compiled.model;
    let releve = model.class(model.class_id("Releve").expect("Releve"));
    assert_eq!(releve.super_class(), None);
    assert_eq!(names(releve), ["valeur"]);
}

/// Scenario "Cycle d'héritage coupé".
#[test]
fn inheritance_cycle_broken() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [ { "name": "A", "superClass": "B" },
                                            { "name": "B", "superClass": "A" } ] }"#,
    );
    assert_eq!(
        errors_of(&compiled),
        [&ModelError::InheritanceCycle {
            classes: vec!["A".into(), "B".into(), "A".into()]
        }]
    );
    let model = &compiled.model;
    for name in ["A", "B"] {
        let class = model.class(model.class_id(name).expect(name));
        assert_eq!(class.super_class(), None, "{name}");
    }
    assert!(
        !model
            .class(model.class_id("A").expect("A"))
            .has_subclasses()
    );
}

/// A class whose chain leads into a cycle keeps its super class; the cycle is reported once.
#[test]
fn class_leading_into_a_cycle() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [ { "name": "C", "superClass": "A" },
                                            { "name": "A", "superClass": "B" },
                                            { "name": "B", "superClass": "A" } ] }"#,
    );
    assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
    assert_eq!(compiled.errors[0].site, Site::Class(decl(1)));
    let model = &compiled.model;
    let c = model.class(model.class_id("C").expect("C"));
    assert_eq!(c.super_class(), model.class_id("A"));
}

/// Scenario "Contrainte fautive écartée".
#[test]
fn faulty_constraint_left_out() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [ { "name": "Personne",
                "attributes": [ { "name": "nom", "type": "String" } ],
                "constraints": [
                    { "name": "ageConnu", "condition": { "_type_": "IsSet", "path": "age" } },
                    { "name": "nomConnu", "condition": { "_type_": "IsSet", "path": "nom" } } ] } ] }"#,
    );
    assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
    let message = compiled.errors[0].error.to_string();
    for part in ["Personne", "ageConnu", "age"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    let model = &compiled.model;
    let person = model.class_id("Personne").expect("Personne");
    let constraints: Vec<&str> = model.constraints_of(person).map(Constraint::name).collect();
    assert_eq!(constraints, ["nomConnu"]);
}

/// Scenario "Classe en double".
#[test]
fn duplicate_class_keeps_the_first() {
    let first = package(
        r#"{ "name": "a", "classes": [ { "name": "Point",
                "attributes": [ { "name": "x", "type": "Int" } ] } ] }"#,
    );
    // The same package in a second file: the same full name.
    let second = package(r#"{ "name": "a", "classes": [ { "name": "Point" } ] }"#);
    let compiled = compile(&[first, second], &[]);
    assert_eq!(
        errors_of(&compiled),
        [&ModelError::DuplicateClass {
            name: "a.Point".into()
        }]
    );
    assert_eq!(
        compiled.errors[0].site,
        Site::Class(DeclPath {
            file: 1,
            packages: vec![0],
            index: 0
        })
    );
    let model = &compiled.model;
    let point = model.class(model.class_id("Point").expect("Point"));
    assert_eq!(point.id(), ClassId(0));
    assert_eq!(names(point), ["x"]);
}

/// Scenario "Pas d'erreur en cascade".
#[test]
fn no_cascade() {
    let compiled = partial(
        r#"{ "name": "p", "classes": [
                { "name": "Releve", "superClass": "Inconnue" },
                { "name": "Station", "references": [
                    { "name": "releves", "type": "Releve", "upperBound": -1 } ] } ] }"#,
    );
    assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
    // A faulty data type: its error only, not one per attribute of that type.
    let compiled = partial(
        r#"{ "name": "p", "dataTypes": [ { "name": "Code", "baseType": "Texte" } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "a", "type": "Code" }, { "name": "b", "type": "Code" } ] } ] }"#,
    );
    assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
    let model = &compiled.model;
    assert!(model.class(ClassId(0)).attributes().is_empty());
    // A second identifier loses its role: the subclass does not report it again.
    let compiled = partial(
        r#"{ "name": "p", "classes": [
                { "name": "A", "attributes": [
                    { "name": "code", "type": "String", "identifier": true },
                    { "name": "nom", "type": "String", "identifier": true } ] },
                { "name": "B", "superClass": "A" } ] }"#,
    );
    assert_eq!(compiled.errors.len(), 1, "{:?}", compiled.errors);
    let model = &compiled.model;
    let code = model.class(ClassId(0)).attribute("code");
    assert_eq!(model.class(ClassId(1)).identifier(), code);
}

/// Invalid bounds give way to the default ones; an invalid default value and an invalid
/// pattern are ignored; a duplicate feature, literal or constraint is left out.
#[test]
fn faulty_elements_in_the_partial_model() {
    let compiled = partial(
        r#"{ "name": "p",
                "dataTypes": [ { "name": "Code", "baseType": "String", "pattern": "[A-Z",
                                 "maxLength": 3 } ],
                "enums": [ { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ],
                "classes": [ { "name": "A",
                    "attributes": [
                        { "name": "n", "type": "Int", "lowerBound": 2, "defaultValue": "deux" },
                        { "name": "n", "type": "String" },
                        { "name": "c", "type": "Code" } ],
                    "references": [ { "name": "r", "type": "A", "lowerBound": 3, "upperBound": 2 } ],
                    "constraints": [
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "n" } },
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "c" } } ] } ] }"#,
    );
    assert_eq!(compiled.errors.len(), 7, "{:#?}", compiled.errors);
    let model = &compiled.model;
    let a = model.class(ClassId(0));
    assert_eq!(names(a), ["n", "c"]);
    let n = model.attribute(a.attribute("n").expect("n"));
    assert!(!n.is_required());
    assert_eq!(n.attr_type(), AttrType::Int);
    assert_eq!(model.default_value(n.id()), None);
    let code = model
        .attribute(a.attribute("c").expect("c"))
        .facets()
        .expect("facets");
    assert_eq!(
        (code.pattern().is_none(), code.max_length()),
        (true, Some(3))
    );
    let r = model.reference(a.reference("r").expect("r"));
    assert_eq!((r.lower_bound(), r.is_many()), (0, false));
    assert_eq!(model.enum_type(EnumId(0)).literals(), ["X"]);
    assert_eq!(model.constraints().len(), 1);
}

/// The site and the key of each error: the declaration in cause, by its position, and the
/// key of the file; in the order of the passes.
#[test]
fn sites_of_the_errors() {
    let compiled = partial(
        r#"{ "name": "p",
                "packages": [ { "name": "q", "classes": [
                    { "name": "Q", "superClass": "Inconnue" } ] } ],
                "dataTypes": [ { "name": "Code", "baseType": "Texte" },
                               { "name": "Motif", "baseType": "String", "pattern": "[" },
                               { "name": "Code", "baseType": "String" } ],
                "enums": [ { "name": "E", "literals": [ { "name": "X" }, { "name": "X" } ] } ],
                "classes": [
                    { "name": "A",
                      "attributes": [
                        { "name": "id", "type": "Int", "identifier": true },
                        { "name": "id", "type": "String" },
                        { "name": "t", "type": "Inconnu" },
                        { "name": "m", "type": "String", "upperBound": -1, "defaultValue": "x" },
                        { "name": "b", "type": "String", "lowerBound": -1 },
                        { "name": "d", "type": "Int", "defaultValue": "x" },
                        { "name": "id2", "type": "String", "identifier": true } ],
                      "references": [
                        { "name": "s", "type": "S", "containment": false },
                        { "name": "a", "type": "A", "containment": false },
                        { "name": "u", "type": "A", "upperBound": 0 } ],
                      "constraints": [
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "id" } },
                        { "name": "k", "condition": { "_type_": "IsSet", "path": "id" } },
                        { "name": "n", "condition": { "_type_": "And", "conditions": [
                            { "_type_": "IsSet", "path": "id" },
                            { "_type_": "Not", "condition":
                                { "_type_": "CompareAttributes", "path": "id", "op": "EQ",
                                  "other": "inconnu" } } ] } },
                        { "name": "v", "condition": { "_type_": "Compare", "path": "d",
                                                      "op": "LT", "value": "x" } } ] },
                    { "name": "S" },
                    { "name": "A" } ] }"#,
    );
    // The name of the variant of each error.
    let found: Vec<(Site, Option<&str>, String)> = compiled
        .errors
        .iter()
        .map(|error| {
            let debug = format!("{:?}", error.error);
            let kind = debug
                .split([' ', '{'])
                .next()
                .unwrap_or_default()
                .to_owned();
            (error.site.clone(), error.key, kind)
        })
        .collect();
    let feature = |list, index| Site::Feature {
        class: decl(0),
        list,
        index,
    };
    let attribute = |index| feature(FeatureList::Attributes, index);
    let reference = |index| feature(FeatureList::References, index);
    let condition = |constraint, location: &str| Site::Condition {
        class: decl(0),
        constraint,
        location: location.to_owned(),
    };
    let nested = Site::Class(DeclPath {
        file: 0,
        packages: vec![0, 0],
        index: 0,
    });
    let expected = [
        (Site::Class(decl(2)), "name", "DuplicateClass"),
        (Site::DataType(decl(2)), "name", "DuplicateType"),
        (Site::DataType(decl(0)), "baseType", "DataTypeBase"),
        (Site::DataType(decl(1)), "pattern", "InvalidPattern"),
        (nested, "superClass", "UnknownSuperClass"),
        (attribute(1), "name", "DuplicateFeature"),
        (attribute(2), "type", "UnknownType"),
        (attribute(4), "lowerBound", "InvalidBounds"),
        (attribute(6), "identifier", "DuplicateIdentifier"),
        (reference(2), "upperBound", "InvalidBounds"),
        (reference(0), "type", "TargetWithoutIdentifier"),
        (reference(1), "type", "IdentifierNotText"),
        (
            Site::Literal {
                enumeration: decl(0),
                index: 1,
            },
            "name",
            "DuplicateLiteral",
        ),
        (
            Site::Constraint {
                class: decl(0),
                index: 1,
            },
            "name",
            "DuplicateConstraint",
        ),
        (
            condition(2, "condition.conditions[1].condition"),
            "other",
            "Constraint",
        ),
        (condition(3, "condition"), "value", "Constraint"),
        (attribute(3), "defaultValue", "ListDefaultValue"),
        (attribute(5), "defaultValue", "InvalidDefaultValue"),
    ];
    let expected: Vec<(Site, Option<&str>, String)> = expected
        .into_iter()
        .map(|(site, key, kind)| (site, Some(key), kind.to_owned()))
        .collect();
    assert_eq!(found, expected);
}

/// A model too large stops the compilation: one error, about the whole model.
#[test]
fn too_large() {
    let classes: Vec<String> = (0..=MAX_DECLARATIONS)
        .map(|i| format!(r#"{{ "name": "C{i}" }}"#))
        .collect();
    let compiled = partial(&format!(
        r#"{{ "name": "p", "classes": [ {} ] }}"#,
        classes.join(",")
    ));
    assert_eq!(compiled.errors.len(), 1);
    assert_eq!(compiled.errors[0].site, Site::Model);
    assert!(compiled.model.classes().is_empty());
}

/// The steps of a location, and the condition they lead to.
#[test]
fn locations_of_the_conditions() {
    assert_eq!(
        location_steps("condition.conditions[1].condition"),
        Some(vec![
            ("condition", None),
            ("conditions", Some(1)),
            ("condition", None)
        ])
    );
    assert_eq!(location_steps("condition.conditions[x]"), None);
}
