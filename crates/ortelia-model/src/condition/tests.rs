//! Tests of the conditions (specification `conditions`): their reading, their check against a
//! class, and their evaluation on documents of the metamodel and of the directory, built object
//! by object. The evaluation on the data of `test-data`, read by ortelia-service, is tested by
//! ortelia-presentation.

use jiff::civil::Date;

use super::*;
use crate::document::Document;
use crate::metamodel::{AttrId, Model};
use crate::store::{ObjectId, Position};
use crate::test_support::{
    Meta, Names, compiled, directory_model, lists_model, station_document, texts,
};
use crate::validation::Edits;
use crate::value::{OwnedValue, Value, Values};

// ---------------------------------------------------------------------------------------------
// Reading and check

/// The model of the directory and the metamodel, loaded together: their classes do not clash.
fn model() -> Model {
    // The directory, made to import the metamodel.
    let annuaire = include_str!("../../../../test-data/annuaire/annuaire.model.json").replacen(
        r#""formatVersion": "0.14","#,
        r#""formatVersion": "0.14", "imports": [ { "model": "ortelia:metamodel" } ],"#,
        1,
    );
    Model::load_texts("annuaire.model.json", &[("annuaire.model.json", &annuaire)]).expect("model")
}

fn parse(json: &str) -> Result<ConditionDef, serde_json::Error> {
    serde_json::from_str(json)
}

/// Checks the condition `json` against `class`, at the location `when`.
fn check(model: &Model, class: &str, json: &str) -> Result<CheckedCondition, Vec<ConditionError>> {
    let def = parse(json).expect("condition");
    let class = model.class_id(class).expect("class");
    let mut errors = Vec::new();
    match check_condition(model, class, &def, "when", &mut errors) {
        Some(condition) => {
            assert!(errors.is_empty(), "{errors:?}");
            Ok(condition)
        }
        None => {
            assert!(!errors.is_empty(), "no error for a failed check");
            Err(errors)
        }
    }
}

/// The kinds of the errors of a check that fails, all at the location `when`.
fn kinds(model: &Model, class: &str, json: &str) -> Vec<ConditionErrorKind> {
    let errors = check(model, class, json).expect_err("check fails");
    errors
        .into_iter()
        .map(|error| {
            assert_eq!(error.location, "when");
            error.kind
        })
        .collect()
}

fn s(text: &str) -> String {
    text.to_owned()
}

fn attribute_of(model: &Model, class: &str, name: &str) -> AttrId {
    model
        .class(model.class_id(class).unwrap())
        .attribute(name)
        .unwrap()
}

fn reference_of(model: &Model, class: &str, name: &str) -> RefId {
    model
        .class(model.class_id(class).unwrap())
        .reference(name)
        .unwrap()
}

/// The target of an attribute of the object itself.
fn own(attr: AttrId) -> Target {
    Target {
        via: Vec::new(),
        feature: Feature::Attribute(attr),
    }
}

const MULTIPLE: &str = r#"{ "_type_": "Or", "conditions": [
    { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" },
    { "_type_": "Compare", "path": "upperBound", "op": "GT", "value": "1" } ] }"#;

/// Scenario "Condition lue".
#[test]
fn condition_read() {
    let def = parse(MULTIPLE).expect("condition");
    let compare = |op, value: &str| {
        ConditionDef::Compare(CompareDef {
            path: "upperBound".into(),
            op,
            value: value.into(),
        })
    };
    assert_eq!(
        def,
        ConditionDef::Or(ConditionListDef {
            conditions: vec![compare(CompareOp::Eq, "-1"), compare(CompareOp::Gt, "1")]
        })
    );
    let model = model();
    let upper = attribute_of(&model, "Feature", "upperBound");
    assert_eq!(
        check(&model, "Feature", MULTIPLE),
        Ok(CheckedCondition::Or(vec![
            CheckedCondition::Compare {
                target: own(upper),
                op: CompareOp::Eq,
                value: OwnedValue::Int(-1)
            },
            CheckedCondition::Compare {
                target: own(upper),
                op: CompareOp::Gt,
                value: OwnedValue::Int(1)
            },
        ]))
    );
}

/// Scenario "Nouveaux genres lus".
#[test]
fn new_kinds_read() {
    assert_eq!(
        parse(r#"{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }"#)
            .expect("compare attributes"),
        ConditionDef::CompareAttributes(CompareAttributesDef {
            path: s("lowerBound"),
            op: CompareOp::Le,
            other: s("upperBound"),
        })
    );
    assert_eq!(
        parse(r#"{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }"#)
            .expect("instance of"),
        ConditionDef::InstanceOf(InstanceOfDef {
            path: Some(s("type")),
            class: s("Enum"),
        })
    );
    assert_eq!(
        parse(
            r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }"#
        )
        .expect("unique"),
        ConditionDef::Unique(UniqueDef {
            path: s("name"),
            among: ["classes", "enums", "dataTypes"]
                .map(|name| AmongDef { reference: s(name) })
                .to_vec(),
        })
    );
    assert_eq!(
        parse(r#"{ "_type_": "Cycle", "path": "superClass" }"#).expect("cycle"),
        ConditionDef::Cycle(CycleDef {
            path: s("superClass")
        })
    );
    // The optional keys.
    assert_eq!(
        parse(r#"{ "_type_": "InstanceOf", "class": "Type" }"#).expect("instance of"),
        ConditionDef::InstanceOf(InstanceOfDef {
            path: None,
            class: s("Type"),
        })
    );
    assert_eq!(
        parse(r#"{ "_type_": "Unique", "path": "name" }"#).expect("unique"),
        ConditionDef::Unique(UniqueDef {
            path: s("name"),
            among: Vec::new(),
        })
    );
    let error =
        parse(r#"{ "_type_": "Cycle", "path": "superClass", "max": 3 }"#).expect_err("unknown key");
    assert!(error.to_string().contains("max"), "{error}");
}

/// Scenario "Genre inconnu".
#[test]
fn unknown_kind() {
    let error = parse(r#"{ "_type_": "Matches", "path": "nom" }"#).expect_err("unknown");
    assert!(error.to_string().contains("Matches"), "{error}");
}

/// The other keys of a condition: `Not`, `IsSet`, an unknown operator.
#[test]
fn not_and_is_set_read() {
    assert_eq!(
        parse(r#"{ "_type_": "Not", "condition": { "_type_": "IsSet", "path": "notes" } }"#)
            .expect("condition"),
        ConditionDef::Not(NotDef {
            condition: Box::new(ConditionDef::IsSet(IsSetDef {
                path: "notes".into()
            }))
        })
    );
    let error = parse(r#"{ "_type_": "Compare", "path": "nom", "op": "LIKE", "value": "a" }"#)
        .expect_err("operator");
    assert!(error.to_string().contains("LIKE"), "{error}");
}

/// Scenario "Attribut inconnu".
#[test]
fn unknown_attribute() {
    let model = model();
    let kinds = kinds(
        &model,
        "Feature",
        r#"{ "_type_": "Compare", "path": "upperBond", "op": "EQ", "value": "-1" }"#,
    );
    assert_eq!(
        kinds,
        vec![ConditionErrorKind::UnknownSegment {
            path: s("upperBond"),
            segment: s("upperBond"),
            class: s("Feature"),
        }]
    );
    let message = kinds[0].to_string();
    assert!(
        message.contains("upperBond") && message.contains("Feature"),
        "{message}"
    );
}

/// Scenario "Valeur illisible".
#[test]
fn unreadable_value() {
    assert_eq!(
        kinds(
            &model(),
            "Feature",
            r#"{ "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "beaucoup" }"#,
        ),
        vec![ConditionErrorKind::InvalidValue {
            path: s("upperBound"),
            value: s("beaucoup"),
        }]
    );
}

/// Scenario "Ordre sur un texte".
#[test]
fn order_on_a_text() {
    let model = model();
    assert_eq!(
        kinds(
            &model,
            "Personne",
            r#"{ "_type_": "Compare", "path": "nom", "op": "LT", "value": "M" }"#,
        ),
        vec![ConditionErrorKind::OperatorNotAllowed {
            path: s("nom"),
            op: s("LT"),
        }]
    );
    // An order on a boolean or an enum is refused as well; on a date it is accepted.
    for (path, value) in [("contact_autorise", "true"), ("situation", "MARIE")] {
        let json = format!(
            r#"{{ "_type_": "Compare", "path": "{path}", "op": "GE", "value": "{value}" }}"#
        );
        assert!(check(&model, "Personne", &json).is_err(), "{path}");
    }
    let date =
        r#"{ "_type_": "Compare", "path": "date_naissance", "op": "LT", "value": "1980-01-01" }"#;
    assert!(check(&model, "Personne", date).is_ok());
}

/// Scenario "Littéral d'un énuméré".
#[test]
fn enum_literal() {
    let model = model();
    let condition = check(
        &model,
        "Personne",
        r#"{ "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" }"#,
    )
    .expect("literal");
    assert!(matches!(
        condition,
        CheckedCondition::Compare {
            value: OwnedValue::Enum(1),
            ..
        }
    ));
    // An unknown literal is an unreadable value.
    assert!(
        check(
            &model,
            "Personne",
            r#"{ "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIEE" }"#,
        )
        .is_err()
    );
}

/// Scenario "Liste vide".
#[test]
fn empty_list() {
    let kinds = kinds(
        &model(),
        "Personne",
        r#"{ "_type_": "And", "conditions": [] }"#,
    );
    assert_eq!(
        kinds,
        vec![ConditionErrorKind::EmptyList { kind: s("And") }]
    );
    assert!(kinds[0].to_string().contains("`And`"));
}

/// Scenario "Référence renseignée", and the references that a test of presence or a comparison
/// refuses.
#[test]
fn references_in_a_condition() {
    let model = model();
    assert_eq!(
        check(
            &model,
            "Class",
            r#"{ "_type_": "IsSet", "path": "superClass" }"#
        ),
        Ok(CheckedCondition::IsSet(Target {
            via: Vec::new(),
            feature: Feature::Reference(reference_of(&model, "Class", "superClass")),
        }))
    );
    // A containment reference has no value to test; a reference is not compared.
    assert_eq!(
        kinds(
            &model,
            "Class",
            r#"{ "_type_": "IsSet", "path": "attributes" }"#
        ),
        vec![ConditionErrorKind::ContainmentNotSet {
            path: s("attributes")
        }]
    );
    assert_eq!(
        kinds(
            &model,
            "Class",
            r#"{ "_type_": "Compare", "path": "superClass", "op": "EQ", "value": "A" }"#
        ),
        vec![ConditionErrorKind::NotAnAttribute {
            path: s("superClass")
        }]
    );
}

/// Every error of a combination is reported, each at its location.
#[test]
fn errors_located_in_a_combination() {
    let errors = check(
        &model(),
        "Personne",
        r#"{ "_type_": "Or", "conditions": [
            { "_type_": "IsSet", "path": "non" },
            { "_type_": "Not", "condition": { "_type_": "Or", "conditions": [] } } ] }"#,
    )
    .expect_err("errors");
    assert_eq!(
        errors,
        vec![
            ConditionError {
                location: s("when.conditions[0]"),
                kind: ConditionErrorKind::UnknownSegment {
                    path: s("non"),
                    segment: s("non"),
                    class: s("Personne"),
                },
            },
            ConditionError {
                location: s("when.conditions[1].condition"),
                kind: ConditionErrorKind::EmptyList { kind: s("Or") },
            },
        ]
    );
}

/// Scenario "Erreur située dans la condition".
#[test]
fn error_located_in_a_rule() {
    let model = model();
    let def = parse(
        r#"{ "_type_": "Or", "conditions": [
            { "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" },
            { "_type_": "Compare", "path": "upperBond", "op": "GT", "value": "1" } ] }"#,
    )
    .expect("condition");
    let mut errors = Vec::new();
    let checked = check_condition(
        &model,
        model.class_id("Feature").unwrap(),
        &def,
        "icon.rules[0].when",
        &mut errors,
    );
    assert!(checked.is_none());
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].location, "icon.rules[0].when.conditions[1]");
    let text = errors[0].to_string();
    assert!(
        text.contains("upperBond")
            && text.contains("Feature")
            && text.contains("icon.rules[0].when.conditions[1]"),
        "{text}"
    );
}

/// Scenarios "Maillon inconnu" and "Liste dans un chemin", and a path resolved.
#[test]
fn paths_checked() {
    let model = model();
    assert_eq!(
        check(
            &model,
            "Class",
            r#"{ "_type_": "Compare", "path": "superClass.abstract", "op": "EQ", "value": "true" }"#
        ),
        Ok(CheckedCondition::Compare {
            target: Target {
                via: vec![reference_of(&model, "Class", "superClass")],
                feature: Feature::Attribute(attribute_of(&model, "Class", "abstract")),
            },
            op: CompareOp::Eq,
            value: OwnedValue::Bool(true),
        })
    );
    // The unknown segment is cited with the class the path reached: `Type`, not `Attribute`.
    assert_eq!(
        kinds(
            &model,
            "Attribute",
            r#"{ "_type_": "Compare", "path": "type.nom", "op": "EQ", "value": "x" }"#
        ),
        vec![ConditionErrorKind::UnknownSegment {
            path: s("type.nom"),
            segment: s("nom"),
            class: s("Type"),
        }]
    );
    assert_eq!(
        kinds(
            &model,
            "Attribute",
            r#"{ "_type_": "IsSet", "path": "tipe.name" }"#
        ),
        vec![ConditionErrorKind::UnknownSegment {
            path: s("tipe.name"),
            segment: s("tipe"),
            class: s("Attribute"),
        }]
    );
    assert_eq!(
        kinds(
            &model,
            "Class",
            r#"{ "_type_": "Compare", "path": "attributes.name", "op": "EQ", "value": "x" }"#
        ),
        vec![ConditionErrorKind::ListInPath {
            path: s("attributes.name"),
            segment: s("attributes"),
        }]
    );
    // A path through two references; a multiple containment reference at the end.
    assert!(
        check(
            &model,
            "Class",
            r#"{ "_type_": "IsSet", "path": "superClass.superClass.name" }"#
        )
        .is_ok()
    );
    assert!(
        check(
            &model,
            "Racine",
            r#"{ "_type_": "IsSet", "path": "annuaire.personnes" }"#
        )
        .is_err()
    );
}

/// Requirement "Comparaison de deux attributs": scenario "Types différents", and its other
/// checks.
#[test]
fn compare_attributes_checked() {
    let model = model();
    assert_eq!(
        check(
            &model,
            "Feature",
            r#"{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }"#
        ),
        Ok(CheckedCondition::CompareAttributes {
            path: own(attribute_of(&model, "Feature", "lowerBound")),
            op: CompareOp::Le,
            other: own(attribute_of(&model, "Feature", "upperBound")),
        })
    );
    let kinds_of = |json: &str| kinds(&model, "Feature", json);
    assert_eq!(
        kinds_of(
            r#"{ "_type_": "CompareAttributes", "path": "name", "op": "EQ", "other": "upperBound" }"#
        ),
        vec![ConditionErrorKind::DifferentTypes {
            path: s("name"),
            other: s("upperBound"),
        }]
    );
    let message = ConditionErrorKind::DifferentTypes {
        path: s("name"),
        other: s("upperBound"),
    }
    .to_string();
    assert!(message.contains("name") && message.contains("upperBound"));
    assert_eq!(
        kinds_of(
            r#"{ "_type_": "CompareAttributes", "path": "name", "op": "LT", "other": "name" }"#
        ),
        vec![ConditionErrorKind::OperatorNotAllowed {
            path: s("name"),
            op: s("LT"),
        }]
    );
    // Both paths are checked.
    assert_eq!(
        kinds_of(
            r#"{ "_type_": "CompareAttributes", "path": "lower", "op": "LE", "other": "upper" }"#
        )
        .len(),
        2
    );
    assert_eq!(
        kinds(
            &model,
            "Attribute",
            r#"{ "_type_": "CompareAttributes", "path": "type", "op": "EQ", "other": "name" }"#
        ),
        vec![ConditionErrorKind::NotAnAttribute { path: s("type") }]
    );
}

/// Requirement "Test de la classe d'un objet": scenario "Classe inconnue", and its other checks.
#[test]
fn instance_of_checked() {
    let model = model();
    assert_eq!(
        check(
            &model,
            "Attribute",
            r#"{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }"#
        ),
        Ok(CheckedCondition::InstanceOf {
            via: vec![reference_of(&model, "Attribute", "type")],
            class: model.class_id("Enum").unwrap(),
        })
    );
    assert_eq!(
        check(
            &model,
            "Type",
            r#"{ "_type_": "InstanceOf", "class": "Enum" }"#
        ),
        Ok(CheckedCondition::InstanceOf {
            via: Vec::new(),
            class: model.class_id("Enum").unwrap(),
        })
    );
    assert_eq!(
        kinds(
            &model,
            "Type",
            r#"{ "_type_": "InstanceOf", "class": "Enumere" }"#
        ),
        vec![ConditionErrorKind::UnknownClass {
            class: s("Enumere")
        }]
    );
    for path in ["name", "attributes"] {
        let json = format!(r#"{{ "_type_": "InstanceOf", "path": "{path}", "class": "Type" }}"#);
        assert_eq!(
            kinds(&model, "Class", &json),
            vec![ConditionErrorKind::NotASingleReference { path: s(path) }]
        );
    }
}

/// The class of an `InstanceOf` named by the rule of qualified names (specification
/// `qualified-names`, "Noms de la configuration"): a qualified name is found, a homonym is
/// ambiguous.
#[test]
fn instance_of_a_qualified_class() {
    let text = r#"{ "formatVersion": "0.14", "packages": [
        { "name": "a", "classes": [ { "name": "Racine" }, { "name": "Personne" } ] },
        { "name": "b", "classes": [ { "name": "Personne" } ] } ] }"#;
    let model = Model::load_texts("m.model.json", &[("m.model.json", text)]).expect("model");
    let b = model.find_class("b.Personne").expect("b.Personne");
    assert_eq!(
        check(
            &model,
            "Racine",
            r#"{ "_type_": "InstanceOf", "class": "b.Personne" }"#
        ),
        Ok(CheckedCondition::InstanceOf {
            via: Vec::new(),
            class: b,
        })
    );
    assert_eq!(
        kinds(
            &model,
            "Racine",
            r#"{ "_type_": "InstanceOf", "class": "Personne" }"#
        ),
        vec![ConditionErrorKind::AmbiguousClass {
            class: s("Personne"),
            candidates: vec![s("a.Personne"), s("b.Personne")],
        }]
    );
}

/// Requirement "Unicité parmi les voisins": scenario "Référence de voisinage inconnue", and its
/// other checks.
/// The old form of `among`, a list of names, is refused: each element is an object.
#[test]
fn among_of_names_refused() {
    assert!(
        parse(r#"{ "_type_": "Unique", "path": "name", "among": ["classes", "enums"] }"#).is_err()
    );
}

#[test]
fn unique_checked() {
    let model = model();
    assert_eq!(
        check(
            &model,
            "Class",
            r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }"#
        ),
        Ok(CheckedCondition::Unique {
            attr: s("name"),
            among: vec![s("classes"), s("enums"), s("dataTypes")],
        })
    );
    assert_eq!(
        kinds(
            &model,
            "Class",
            r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "types" }] }"#
        ),
        vec![ConditionErrorKind::UnknownSibling { name: s("types") }]
    );
    // `attributes` is a containment reference of `Class`, but a class cannot contain a class.
    assert_eq!(
        kinds(
            &model,
            "Class",
            r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "attributes" }] }"#
        ),
        vec![ConditionErrorKind::UnknownSibling {
            name: s("attributes")
        }]
    );
    assert_eq!(
        kinds(
            &model,
            "Class",
            r#"{ "_type_": "Unique", "path": "superClass" }"#
        ),
        vec![ConditionErrorKind::NotAnAttribute {
            path: s("superClass")
        }]
    );
    assert_eq!(
        kinds(&model, "Class", r#"{ "_type_": "Unique", "path": "nom" }"#),
        vec![ConditionErrorKind::UnknownSegment {
            path: s("nom"),
            segment: s("nom"),
            class: s("Class"),
        }]
    );
}

/// Requirement "Cycle d'une référence": scenario "Cycle impossible", and its other checks.
#[test]
fn cycle_checked() {
    let model = model();
    assert_eq!(
        check(
            &model,
            "Class",
            r#"{ "_type_": "Cycle", "path": "superClass" }"#
        ),
        Ok(CheckedCondition::Cycle {
            via: vec![reference_of(&model, "Class", "superClass")],
        })
    );
    assert_eq!(
        kinds(
            &model,
            "Attribute",
            r#"{ "_type_": "Cycle", "path": "type" }"#
        ),
        vec![ConditionErrorKind::CycleImpossible { path: s("type") }]
    );
    assert_eq!(
        kinds(&model, "Class", r#"{ "_type_": "Cycle", "path": "name" }"#),
        vec![ConditionErrorKind::NotASingleReference { path: s("name") }]
    );
}

/// Each kind of error has its message for the user, which cites what the file gives.
#[test]
fn messages_cite_the_file() {
    let message = ConditionErrorKind::UnknownSegment {
        path: s("type.nom"),
        segment: s("nom"),
        class: s("Type"),
    }
    .user_message();
    assert_eq!(message.id, "condition-unknown-segment");
    let names: Vec<_> = message.args.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["path", "segment", "class"]);
}

// ---------------------------------------------------------------------------------------------
// Evaluation

impl Meta {
    /// Checks `json` against `class` of the metamodel.
    fn condition(&self, class: &str, json: &str) -> CheckedCondition {
        let mut errors = Vec::new();
        let condition = check_condition(
            &self.n.model,
            self.n.class(class),
            &parse(json).expect("parse"),
            "when",
            &mut errors,
        );
        condition.unwrap_or_else(|| panic!("{errors:?}"))
    }

    /// The result of `condition` on each object, with the document only.
    fn results(&self, condition: &CheckedCondition, objs: &[ObjectId]) -> Vec<bool> {
        objs.iter()
            .map(|&obj| holds(condition, self.store(), obj, &Edits::default()))
            .collect()
    }
}

/// Scenario "Égalité d'un entier".
#[test]
fn integer_equality() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let objs = [
        meta.attribute(class, Some(0), Some(-1), None),
        meta.attribute(class, Some(0), Some(1), None),
    ];
    let condition = meta.condition(
        "Feature",
        r#"{ "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "-1" }"#,
    );
    assert_eq!(meta.results(&condition, &objs), [true, false]);
}

/// Scenario "Ordre d'un entier", and the other operators.
#[test]
fn integer_order() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let objs: Vec<ObjectId> = [5, 1, -1]
        .iter()
        .map(|&upper| meta.attribute(class, Some(0), Some(upper), None))
        .collect();
    let results = |op: &str| {
        let json = format!(
            r#"{{ "_type_": "Compare", "path": "upperBound", "op": "{op}", "value": "1" }}"#
        );
        meta.results(&meta.condition("Feature", &json), &objs)
    };
    assert_eq!(results("GT"), [true, false, false]);
    assert_eq!(results("GE"), [true, true, false]);
    assert_eq!(results("LT"), [false, false, true]);
    assert_eq!(results("LE"), [false, true, true]);
    assert_eq!(results("NE"), [true, false, true]);
}

/// Scenario "Combinaisons", for the `Or` of two bounds.
#[test]
fn combination_of_bounds() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let objs: Vec<ObjectId> = [-1, 3, 1]
        .iter()
        .map(|&upper| meta.attribute(class, Some(0), Some(upper), None))
        .collect();
    let condition = meta.condition("Feature", MULTIPLE);
    assert_eq!(meta.results(&condition, &objs), [true, true, false]);
}

/// A document of the directory with one person, `Dupont`, born on 1985-03-12, married, who
/// accepts to be contacted, of first name `Marie`, with notes; and a second person born on
/// 1975-06-01.
fn directory() -> (Document, Names, ObjectId, ObjectId) {
    let model = directory_model();
    let n = Names::new(&model);
    let mut document = Document::new(model.clone(), n.class("Racine")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let annuaire = edit
        .create_child(
            root,
            n.reference("Racine", "annuaire"),
            Position::End,
            n.class("Annuaire"),
        )
        .expect("annuaire");
    let personnes = n.reference("Annuaire", "personnes");
    let mut person = |name: &str, born: Date| {
        let obj = edit
            .create_child(annuaire, personnes, Position::End, n.class("Personne"))
            .expect("person");
        edit.set(obj, n.attr("Personne", "nom"), Value::Str(name))
            .expect("nom");
        edit.set(obj, n.attr("Personne", "date_naissance"), Value::Date(born))
            .expect("date");
        obj
    };
    let dupont = person("Dupont", Date::constant(1985, 3, 12));
    let moreau = person("Moreau", Date::constant(1975, 6, 1));
    for (attr, value) in [
        ("prenom", Value::Str("Marie")),
        ("notes", Value::Str("Rencontrée au salon")),
        ("situation", Value::Enum(1)),
        ("contact_autorise", Value::Bool(true)),
    ] {
        edit.set(dupont, n.attr("Personne", attr), value)
            .expect(attr);
    }
    drop(edit);
    (document, n, dupont, moreau)
}

/// Checks `json` against `Personne`.
fn person_condition(n: &Names, json: &str) -> CheckedCondition {
    let mut errors = Vec::new();
    check_condition(
        &n.model,
        n.class("Personne"),
        &parse(json).expect("parse"),
        "when",
        &mut errors,
    )
    .unwrap_or_else(|| panic!("{errors:?}"))
}

fn holds_on(document: &Document, condition: &CheckedCondition, obj: ObjectId) -> bool {
    holds(condition, document.store(), obj, &Edits::default())
}

/// Scenario "Ordre d'une date".
#[test]
fn date_order() {
    let (document, n, dupont, moreau) = directory();
    let condition = person_condition(
        &n,
        r#"{ "_type_": "Compare", "path": "date_naissance", "op": "LT", "value": "1980-01-01" }"#,
    );
    assert!(holds_on(&document, &condition, moreau));
    assert!(!holds_on(&document, &condition, dupont));
}

/// Scenario "Valeur absente": Moreau has no first name.
#[test]
fn absent_value() {
    let (document, n, _, moreau) = directory();
    let not_anne = person_condition(
        &n,
        r#"{ "_type_": "Compare", "path": "prenom", "op": "NE", "value": "Anne" }"#,
    );
    let is_set = person_condition(&n, r#"{ "_type_": "IsSet", "path": "prenom" }"#);
    assert!(!holds_on(&document, &not_anne, moreau));
    assert!(!holds_on(&document, &is_set, moreau));
    assert!(holds_on(
        &document,
        &CheckedCondition::Not(Box::new(is_set)),
        moreau
    ));
}

/// Scenario "Littéral et booléen", and a text.
#[test]
fn literal_and_boolean() {
    let (document, n, dupont, _) = directory();
    for json in [
        r#"{ "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" }"#,
        r#"{ "_type_": "Compare", "path": "contact_autorise", "op": "EQ", "value": "true" }"#,
        r#"{ "_type_": "Compare", "path": "prenom", "op": "EQ", "value": "Marie" }"#,
        r#"{ "_type_": "Compare", "path": "prenom", "op": "NE", "value": "Anne" }"#,
    ] {
        assert!(
            holds_on(&document, &person_condition(&n, json), dupont),
            "{json}"
        );
    }
}

/// Scenario "Combinaisons", for the `And` of a first name and no notes.
#[test]
fn combination_of_presences() {
    let (mut document, n, dupont, _) = directory();
    let notes = n.attr("Personne", "notes");
    document
        .edit()
        .set(dupont, notes, Value::Unset)
        .expect("unset");
    let both = person_condition(
        &n,
        r#"{ "_type_": "And", "conditions": [
            { "_type_": "IsSet", "path": "prenom" },
            { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "notes" } } ] }"#,
    );
    assert!(holds_on(&document, &both, dupont));
}

/// Scenario "Super-classe renseignée", on classes built here.
#[test]
fn super_class_set() {
    let mut meta = Meta::new();
    let (named, attribute, class, orphan) = (
        meta.class("NamedElement"),
        meta.class("Attribute"),
        meta.class("Class"),
        meta.class("Orphan"),
    );
    meta.set_super(attribute, Some(named));
    let lost = meta.class("Lost");
    meta.set_super(orphan, Some(lost));
    meta.delete(lost);
    let condition = meta.condition("Class", r#"{ "_type_": "IsSet", "path": "superClass" }"#);
    assert_eq!(
        meta.results(&condition, &[attribute, class, orphan]),
        [true, false, true]
    );
}

/// Scenarios "Attribut de l'objet désigné" and "Maillon non résolu".
#[test]
fn path_through_a_reference() {
    let mut meta = Meta::new();
    let (abstract_super, concrete_super) = (meta.abstract_class("Type"), meta.class("Base"));
    let (a, b, c) = (meta.class("A"), meta.class("B"), meta.class("C"));
    meta.set_super(a, Some(abstract_super));
    meta.set_super(b, Some(concrete_super));
    let abstract_attr = meta.n.attr("Class", "abstract");
    meta.document
        .edit()
        .set(concrete_super, abstract_attr, Value::Bool(false))
        .expect("not abstract");
    let condition = meta.condition(
        "Class",
        r#"{ "_type_": "Compare", "path": "superClass.abstract", "op": "EQ", "value": "true" }"#,
    );
    assert_eq!(meta.results(&condition, &[a, b, c]), [true, false, false]);

    // A super class not resolved: the path has no value.
    let lost = meta.class("Lost");
    meta.set_super(c, Some(lost));
    meta.delete(lost);
    let named = meta.condition(
        "Class",
        r#"{ "_type_": "IsSet", "path": "superClass.name" }"#,
    );
    assert_eq!(meta.results(&named, &[a, c]), [true, false]);
    let not_abstract = meta.condition(
        "Class",
        r#"{ "_type_": "Compare", "path": "superClass.abstract", "op": "EQ", "value": "false" }"#,
    );
    assert_eq!(meta.results(&not_abstract, &[b, c]), [true, false]);
}

/// A path through a single containment reference reads its only child; without a child, the
/// path has no value.
#[test]
fn path_through_a_containment() {
    let (mut document, n, _, _) = directory();
    let root = document.root();
    let condition = {
        let mut errors = Vec::new();
        check_condition(
            &n.model,
            n.class("Racine"),
            &parse(r#"{ "_type_": "IsSet", "path": "annuaire.personnes" }"#).unwrap(),
            "when",
            &mut errors,
        )
    };
    // A multiple containment reference has no value to test.
    assert!(condition.is_none());
    let mut errors = Vec::new();
    let instance = check_condition(
        &n.model,
        n.class("Racine"),
        &parse(r#"{ "_type_": "InstanceOf", "path": "annuaire", "class": "Annuaire" }"#).unwrap(),
        "when",
        &mut errors,
    )
    .expect("instance of");
    assert!(holds_on(&document, &instance, root));
    let annuaire = document
        .store()
        .children(root, n.reference("Racine", "annuaire"))[0];
    document.edit().delete(annuaire).expect("delete");
    assert!(!holds_on(&document, &instance, root));
}

/// Scenarios "Bornes cohérentes" and "Attribut sans valeur".
#[test]
fn bounds_compared() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let objs: Vec<ObjectId> = [(Some(0), 1), (Some(1), 1), (Some(2), 1), (None, 1)]
        .iter()
        .map(|&(lower, upper)| meta.attribute(class, lower, Some(upper), None))
        .collect();
    let condition = meta.condition(
        "Feature",
        r#"{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }"#,
    );
    assert_eq!(meta.results(&condition, &objs), [true, true, false, false]);
    let different = meta.condition(
        "Feature",
        r#"{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "NE", "other": "upperBound" }"#,
    );
    assert_eq!(meta.results(&different, &objs), [true, false, true, false]);
}

/// Scenarios "Type d'un attribut" and "Sous-classe".
#[test]
fn instance_of() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let situation_type = meta.in_package("enums", "Enum", "SituationFamiliale");
    let text_type = meta.in_package("dataTypes", "DataType", "Texte");
    let situation = meta.attribute(class, Some(0), Some(1), Some(situation_type));
    let nom = meta.attribute(class, Some(1), Some(1), Some(text_type));
    let untyped = meta.attribute(class, Some(0), Some(1), None);
    let enum_type = meta.condition(
        "Attribute",
        r#"{ "_type_": "InstanceOf", "path": "type", "class": "Enum" }"#,
    );
    assert_eq!(
        meta.results(&enum_type, &[situation, nom, untyped]),
        [true, false, false]
    );
    let is_type = meta.condition("Type", r#"{ "_type_": "InstanceOf", "class": "Type" }"#);
    assert_eq!(
        meta.results(&is_type, &[situation_type, text_type]),
        [true, true]
    );
    let is_enum = meta.condition("Type", r#"{ "_type_": "InstanceOf", "class": "Enum" }"#);
    assert_eq!(
        meta.results(&is_enum, &[situation_type, text_type]),
        [true, false]
    );
}

/// Scenario "Nom unique dans un package".
#[test]
fn unique_in_a_package() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let enum_type = meta.in_package("enums", "Enum", "Personne");
    let annuaire = meta.class("Annuaire");
    let data_type = meta.in_package("dataTypes", "DataType", "Code");
    let condition_class = meta.condition(
        "Class",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }"#,
    );
    assert_eq!(
        meta.results(&condition_class, &[class, annuaire]),
        [false, true]
    );
    let condition_type = meta.condition(
        "Type",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }"#,
    );
    assert_eq!(
        meta.results(&condition_type, &[enum_type, data_type]),
        [false, true]
    );
    // Among the classes only, the enum is not a neighbour.
    let classes_only = meta.condition(
        "Class",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }] }"#,
    );
    assert_eq!(meta.results(&classes_only, &[class]), [true]);
}

/// Scenarios "Voisins de la même liste" and "Valeur absente".
#[test]
fn unique_in_a_list() {
    let mut meta = Meta::new();
    let enum_type = meta.in_package("enums", "Enum", "Situation");
    let maries = [
        meta.literal(enum_type, Some("MARIE")),
        meta.literal(enum_type, Some("MARIE")),
    ];
    let other = meta.literal(enum_type, Some("VEUF"));
    let unnamed = [meta.literal(enum_type, None), meta.literal(enum_type, None)];
    let condition = meta.condition("EnumLiteral", r#"{ "_type_": "Unique", "path": "name" }"#);
    assert_eq!(meta.results(&condition, &maries), [false, false]);
    assert_eq!(meta.results(&condition, &[other]), [true]);
    assert_eq!(meta.results(&condition, &unnamed), [true, true]);
    // An object without a container has no neighbour.
    let root = meta.document.root();
    let version = meta.n.attr("Model", "formatVersion");
    meta.document
        .edit()
        .set(root, version, Value::Str("0.3"))
        .expect("version");
    let package_condition = meta.condition(
        "Model",
        r#"{ "_type_": "Unique", "path": "formatVersion" }"#,
    );
    assert_eq!(meta.results(&package_condition, &[root]), [true]);
}

/// Scenarios "Classe super-classe d'elle-même" and "Cycle qui ne passe pas par l'objet".
#[test]
fn cycles() {
    let mut meta = Meta::new();
    let (a, b, c, d) = (
        meta.class("A"),
        meta.class("B"),
        meta.class("C"),
        meta.class("D"),
    );
    let (named, attribute) = (meta.class("NamedElement"), meta.class("Attribute"));
    meta.set_super(a, Some(a));
    meta.set_super(b, Some(c));
    meta.set_super(c, Some(b));
    meta.set_super(d, Some(b));
    meta.set_super(attribute, Some(named));
    let condition = meta.condition("Class", r#"{ "_type_": "Cycle", "path": "superClass" }"#);
    assert_eq!(
        meta.results(&condition, &[a, b, c, d, attribute, named]),
        [true, true, true, false, false, false]
    );
}

/// Scenario "Bornes saisies".
#[test]
fn bounds_typed_in_a_working_copy() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let attribute = meta.attribute(class, Some(0), Some(1), None);
    let condition = meta.condition(
        "Feature",
        r#"{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }"#,
    );
    let lower = meta.n.attr("Feature", "lowerBound");
    let values = [(lower, OwnedValue::Int(2))];
    let edits = Edits {
        values: &values,
        links: &[],
    };
    assert!(!holds(&condition, meta.store(), attribute, &edits));
    assert!(holds(
        &condition,
        meta.store(),
        attribute,
        &Edits::default()
    ));
    // A value removed in the copy.
    let values = [(lower, OwnedValue::Unset)];
    let edits = Edits {
        values: &values,
        links: &[],
    };
    assert!(!holds(&condition, meta.store(), attribute, &edits));
}

/// Scenario "Super-classe choisie", and the other readings of a link of the working copy.
#[test]
fn super_class_chosen_in_a_working_copy() {
    let mut meta = Meta::new();
    let (a, b) = (meta.class("A"), meta.abstract_class("B"));
    meta.set_super(b, Some(a));
    let super_class = meta.n.reference("Class", "superClass");
    let cycle = meta.condition("Class", r#"{ "_type_": "Cycle", "path": "superClass" }"#);
    let is_set = meta.condition("Class", r#"{ "_type_": "IsSet", "path": "superClass" }"#);
    let abstract_super = meta.condition(
        "Class",
        r#"{ "_type_": "Compare", "path": "superClass.abstract", "op": "EQ", "value": "true" }"#,
    );
    let store = meta.store();
    let none = Edits::default();
    assert!(!holds(&cycle, store, a, &none));
    assert!(!holds(&is_set, store, a, &none));

    // The copy of A chooses A: a cycle; it chooses B: a cycle through B, whose super class is A
    // in the document, and an abstract super class.
    for (chosen, expected_cycle) in [(a, true), (b, true)] {
        let links = [(super_class, Some(chosen))];
        let edits = Edits {
            values: &[],
            links: &links,
        };
        assert_eq!(holds(&cycle, store, a, &edits), expected_cycle);
        assert!(holds(&is_set, store, a, &edits));
    }
    let links = [(super_class, Some(b))];
    let edits = Edits {
        values: &[],
        links: &links,
    };
    assert!(holds(&abstract_super, store, a, &edits));
    // The copy of B empties its super class.
    let links = [(super_class, None)];
    let edits = Edits {
        values: &[],
        links: &links,
    };
    assert!(holds(&is_set, store, b, &none));
    assert!(!holds(&is_set, store, b, &edits));
}

/// An attribute in the middle of a path is cited as such, not as an unknown segment.
#[test]
fn attribute_in_a_path() {
    assert_eq!(
        kinds(
            &model(),
            "Class",
            r#"{ "_type_": "IsSet", "path": "name.x" }"#
        ),
        vec![ConditionErrorKind::AttributeInPath {
            path: s("name.x"),
            segment: s("name"),
        }]
    );
}

/// A cycle through a reference whose target is a super class of the class of the condition:
/// the walk reaches an object of a sibling class, which has no such reference, and stops there.
///
/// A model of its own: in the metamodel, no reference designates a super class of its class.
/// A `Link` designates its `next` `Node`, which may be a `Leaf`, without `next`.
#[test]
fn cycle_through_a_super_class() {
    let text = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [ { "name": "nodes", "type": "Node", "upperBound": -1 } ] },
        { "name": "Node", "abstract": true, "attributes": [
            { "name": "name", "type": "String", "identifier": true } ] },
        { "name": "Link", "superClass": "Node", "references": [
            { "name": "next", "type": "Node", "containment": false } ] },
        { "name": "Leaf", "superClass": "Node" } ] } ] }"#;
    let file = crate::metamodel::ModelFile::parse(text).expect("parse");
    let n = Names::new(&std::sync::Arc::new(
        Model::compile(&[file]).expect("model"),
    ));
    let mut document = Document::new(n.model.clone(), n.class("Root")).expect("document");
    let root = document.root();
    let mut edit = document.edit();
    let mut node = |class: &str, name: &str| {
        let obj = edit
            .create_child(
                root,
                n.reference("Root", "nodes"),
                Position::End,
                n.class(class),
            )
            .expect(class);
        edit.set(obj, n.attr("Node", "name"), Value::Str(name))
            .expect("name");
        obj
    };
    let (to_leaf, leaf, to_itself) = (node("Link", "a"), node("Leaf", "b"), node("Link", "c"));
    let next = n.reference("Link", "next");
    edit.set_link(to_leaf, next, Some(leaf)).expect("leaf");
    edit.set_link(to_itself, next, Some(to_itself))
        .expect("itself");
    drop(edit);
    let condition =
        check(&n.model, "Link", r#"{ "_type_": "Cycle", "path": "next" }"#).expect("cycle");
    assert!(!holds_on(&document, &condition, to_leaf));
    assert!(holds_on(&document, &condition, to_itself));
}

/// `Unique` compares only attributes of the same type: two enums store their literals by index.
#[test]
fn unique_among_attributes_of_other_types() {
    let text = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p",
        "enums": [
            { "name": "E1", "literals": [ { "name": "A" } ] },
            { "name": "E2", "literals": [ { "name": "B" } ] } ],
        "classes": [
            { "name": "Root", "references": [
                { "name": "items", "type": "Item", "upperBound": -1 } ] },
            { "name": "Item", "abstract": true },
            { "name": "One", "superClass": "Item", "attributes": [ { "name": "kind", "type": "E1" } ] },
            { "name": "Two", "superClass": "Item", "attributes": [ { "name": "kind", "type": "E2" } ] } ] } ] }"#;
    let model = std::sync::Arc::new(
        Model::compile(&[crate::metamodel::ModelFile::parse(text).expect("parse")])
            .expect("compile"),
    );
    let n = Names::new(&model);
    let mut document = Document::new(model.clone(), n.class("Root")).expect("document");
    let root = document.root();
    let items = n.reference("Root", "items");
    let mut edit = document.edit();
    let one = edit
        .create_child(root, items, Position::End, n.class("One"))
        .expect("one");
    let two = edit
        .create_child(root, items, Position::End, n.class("Two"))
        .expect("two");
    edit.set(one, n.attr("One", "kind"), Value::Enum(0))
        .expect("kind");
    edit.set(two, n.attr("Two", "kind"), Value::Enum(0))
        .expect("kind");
    drop(edit);
    let mut errors = Vec::new();
    let condition = check_condition(
        &model,
        n.class("One"),
        &parse(r#"{ "_type_": "Unique", "path": "kind" }"#).unwrap(),
        "when",
        &mut errors,
    )
    .expect("unique");
    assert!(holds(&condition, document.store(), one, &Edits::default()));
}

/// An evaluator counts the neighbours of a container once: in a package of 10 000 classes of
/// distinct names but one, the duplicate is found by a single count.
#[test]
fn unique_counted_once_per_container() {
    let mut meta = Meta::new();
    let classes: Vec<ObjectId> = (0..10_000)
        .map(|index| meta.class(&format!("C{index}")))
        .collect();
    let duplicate = meta.class("C42");
    let condition = meta.condition(
        "Class",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }, { "reference": "dataTypes" }] }"#,
    );
    let mut evaluator = Evaluator::new(meta.store());
    let failing: Vec<ObjectId> = classes
        .iter()
        .chain([&duplicate])
        .copied()
        .filter(|&class| !evaluator.holds(&condition, class, &Edits::default()))
        .collect();
    assert_eq!(failing, [classes[42], duplicate]);
    assert_eq!(evaluator.counted(), 1);
}

/// The answers kept are those of single evaluations, whatever the references compared, and serve
/// the next evaluators; a value of a working copy is compared itself.
#[test]
fn unique_answers_kept() {
    let mut meta = Meta::new();
    let classes = ["A", "B", "A", "C"].map(|name| meta.class(name));
    let conditions = [
        r#"{ "_type_": "Unique", "path": "name" }"#,
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "enums" }] }"#,
        // Not the list of the classes: none of them is counted.
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "enums" }] }"#,
    ]
    .map(|condition| meta.condition("Class", condition));
    let answers = UniqueAnswers::default();
    for _ in 0..2 {
        for condition in &conditions {
            let mut kept = Evaluator::keeping(meta.store(), &answers);
            for class in classes {
                assert_eq!(
                    kept.holds(condition, class, &Edits::default()),
                    holds(condition, meta.store(), class, &Edits::default())
                );
            }
        }
        assert_eq!(answers.counted(), conditions.len());
    }

    let name = meta.n.attr("Class", "name");
    let unique_as = |text: &str| {
        let values = [(name, crate::document::OwnedValue::Str(text.into()))];
        let edits = Edits {
            values: &values,
            ..Edits::default()
        };
        Evaluator::keeping(meta.store(), &answers).holds(&conditions[0], classes[1], &edits)
    };
    assert!(!unique_as("C"));
    assert!(unique_as("D"));
}

/// With a working copy, the object is compared to its neighbours with its new value, and not
/// to its own stored value.
#[test]
fn unique_with_a_working_copy() {
    let mut meta = Meta::new();
    let personne = meta.class("Personne");
    meta.class("Annuaire");
    let condition = meta.condition(
        "Class",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }] }"#,
    );
    let name = meta.n.attr("Class", "name");
    let holds_with = |text: &'static str| {
        let values = [(name, crate::document::OwnedValue::Str(text.into()))];
        let edits = Edits {
            values: &values,
            ..Edits::default()
        };
        holds(&condition, meta.store(), personne, &edits)
    };
    assert!(
        holds_with("Personne"),
        "its own stored value is no neighbour"
    );
    assert!(!holds_with("Annuaire"));
    assert!(holds_with("Lieu"));
}

/// A reference named twice in `among` counts its children once.
#[test]
fn unique_among_a_reference_named_twice() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    meta.class("Annuaire");
    let condition = meta.condition(
        "Class",
        r#"{ "_type_": "Unique", "path": "name", "among": [{ "reference": "classes" }, { "reference": "classes" }] }"#,
    );
    assert_eq!(meta.results(&condition, &[class]), [true]);
}

// ---------------------------------------------------------------------------------------------
// Operators allowed by type, text operators and `In` (change `comparaisons-typees`)

/// The kinds of the errors of a check of `json` against `Personne` of the directory.
fn person_kinds(json: &str) -> Vec<ConditionErrorKind> {
    kinds(&model(), "Personne", json)
}

/// Scenarios "Contient sur un entier", "Différent d'un booléen" and "Différent d'un littéral".
#[test]
fn operators_refused_by_type() {
    for (path, op, value) in [
        ("nombre_enfants", "CONTAINS", "2"),
        ("contact_autorise", "NE", "true"),
        ("situation", "LT", "MARIE"),
    ] {
        let json = format!(
            r#"{{ "_type_": "Compare", "path": "{path}", "op": "{op}", "value": "{value}" }}"#
        );
        let kinds = person_kinds(&json);
        assert_eq!(
            kinds,
            vec![ConditionErrorKind::OperatorNotAllowed {
                path: s(path),
                op: s(op),
            }]
        );
        let message = kinds[0].to_string();
        assert!(message.contains(op) && message.contains(path), "{message}");
    }
    let model = model();
    let ne_literal =
        r#"{ "_type_": "Compare", "path": "situation", "op": "NE", "value": "MARIE" }"#;
    assert!(check(&model, "Personne", ne_literal).is_ok());
}

/// Scenario "Ordre de deux booléens".
#[test]
fn order_of_two_booleans() {
    assert_eq!(
        kinds(
            &model(),
            "Attribute",
            r#"{ "_type_": "CompareAttributes", "path": "identifier", "op": "LT", "other": "identifier" }"#,
        ),
        vec![ConditionErrorKind::OperatorNotAllowed {
            path: s("identifier"),
            op: s("LT"),
        }]
    );
}

/// The table of the operators allowed by type, in the order of the enum.
#[test]
fn operators_allowed() {
    let model = compiled(
        r#""enums": [ { "name": "Niveau", "literals": [ { "name": "JAUNE" } ] } ],
           "classes": [ { "name": "Station", "attributes": [
            { "name": "nom", "type": "String" }, { "name": "rang", "type": "Int" },
            { "name": "altitude", "type": "Float" }, { "name": "ouverture", "type": "Date" },
            { "name": "releve", "type": "DateTime" }, { "name": "active", "type": "Boolean" },
            { "name": "niveau", "type": "Niveau" },
            { "name": "tags", "type": "String", "upperBound": -1 },
            { "name": "seuils", "type": "Float", "upperBound": -1 },
            { "name": "options", "type": "Boolean", "upperBound": 2 } ] } ]"#,
    );
    let names = |attribute| {
        let attribute = model.attribute(attribute_of(&model, "Station", attribute));
        CompareOp::allowed(attribute)
            .map(CompareOp::name)
            .collect::<Vec<_>>()
    };
    assert_eq!(names("nom"), ["EQ", "NE", "CONTAINS", "STARTS_WITH"]);
    for ordered in ["rang", "altitude", "ouverture", "releve"] {
        assert_eq!(names(ordered), ["EQ", "NE", "LT", "LE", "GT", "GE"]);
    }
    assert_eq!(names("active"), ["EQ"]);
    assert_eq!(names("niveau"), ["EQ", "NE"]);
    // Whatever the type, a list is only asked whether it has a value.
    for list in ["tags", "seuils", "options"] {
        assert_eq!(names(list), ["CONTAINS"]);
    }
    for op in CompareOp::ALL {
        assert_eq!(CompareOp::by_name(op.name()), Some(op));
    }
    assert_eq!(CompareOp::by_name("STARTSWITH"), None);
}

/// Scenarios "Opérateurs de texte lus" and "Contient sur un type de donnée texte".
#[test]
fn text_operators_read() {
    let compare = |op| {
        ConditionDef::Compare(CompareDef {
            path: s("nom"),
            op,
            value: s("on"),
        })
    };
    assert_eq!(
        parse(r#"{ "_type_": "Compare", "path": "nom", "op": "CONTAINS", "value": "on" }"#)
            .expect("contains"),
        compare(CompareOp::Contains)
    );
    assert_eq!(
        parse(r#"{ "_type_": "Compare", "path": "nom", "op": "STARTS_WITH", "value": "on" }"#)
            .expect("starts with"),
        compare(CompareOp::StartsWith)
    );
    let model = model();
    let notes = r#"{ "_type_": "Compare", "path": "notes", "op": "CONTAINS", "value": "urgent" }"#;
    assert!(check(&model, "Personne", notes).is_ok());
}

/// Scenarios "Texte qui contient" and "Texte qui commence par un autre".
#[test]
fn text_contains_and_starts_with() {
    let (mut document, n, dupont, moreau) = directory();
    for (json, expected) in [
        (
            r#"{ "_type_": "Compare", "path": "nom", "op": "CONTAINS", "value": "pon" }"#,
            true,
        ),
        (
            r#"{ "_type_": "Compare", "path": "nom", "op": "CONTAINS", "value": "PON" }"#,
            false,
        ),
        (
            r#"{ "_type_": "Compare", "path": "nom", "op": "STARTS_WITH", "value": "Du" }"#,
            true,
        ),
        (
            r#"{ "_type_": "Compare", "path": "nom", "op": "STARTS_WITH", "value": "pont" }"#,
            false,
        ),
    ] {
        assert_eq!(
            holds_on(&document, &person_condition(&n, json), dupont),
            expected,
            "{json}"
        );
    }
    let starts = person_condition(
        &n,
        r#"{ "_type_": "CompareAttributes", "path": "nom", "op": "STARTS_WITH", "other": "prenom" }"#,
    );
    let mut edit = document.edit();
    edit.set(
        moreau,
        n.attr("Personne", "nom"),
        Value::Str("Marie-Claire"),
    )
    .expect("nom");
    edit.set(moreau, n.attr("Personne", "prenom"), Value::Str("Marie"))
        .expect("prenom");
    edit.set(dupont, n.attr("Personne", "prenom"), Value::Str("Jean"))
        .expect("prenom");
    drop(edit);
    assert!(holds_on(&document, &starts, moreau));
    assert!(!holds_on(&document, &starts, dupont));
}

const IN_SITUATION: &str = r#"{ "_type_": "In", "path": "situation", "values": [{ "value": "MARIE" }, { "value": "PACSE" }] }"#;

/// Scenarios "Valeur parmi lue" and "Valeurs d'un In en textes refusées".
#[test]
fn in_read() {
    assert_eq!(
        parse(IN_SITUATION).expect("in"),
        ConditionDef::In(InDef {
            path: s("situation"),
            values: vec![
                InValueDef { value: s("MARIE") },
                InValueDef { value: s("PACSE") },
            ],
        })
    );
    assert!(
        parse(r#"{ "_type_": "In", "path": "situation", "values": ["MARIE", "PACSE"] }"#).is_err()
    );
}

/// Scenarios "Valeur parmi des décimaux" and "Valeur parmi une liste vide", and the other types
/// that an `In` refuses or accepts.
#[test]
fn in_checked() {
    let kinds =
        person_kinds(r#"{ "_type_": "In", "path": "taille", "values": [{ "value": "1.80" }] }"#);
    assert_eq!(
        kinds,
        vec![ConditionErrorKind::InNotAllowed { path: s("taille") }]
    );
    let message = kinds[0].to_string();
    assert!(
        message.contains("`In`") && message.contains("taille"),
        "{message}"
    );
    assert_eq!(
        person_kinds(
            r#"{ "_type_": "In", "path": "contact_autorise", "values": [{ "value": "true" }] }"#
        ),
        vec![ConditionErrorKind::InNotAllowed {
            path: s("contact_autorise")
        }]
    );
    let kinds = person_kinds(r#"{ "_type_": "In", "path": "situation", "values": [] }"#);
    assert_eq!(kinds, vec![ConditionErrorKind::EmptyList { kind: s("In") }]);
    assert!(kinds[0].to_string().contains("`In`"));
    let model = model();
    for json in [
        IN_SITUATION,
        r#"{ "_type_": "In", "path": "nom", "values": [{ "value": "Dupont" }] }"#,
        r#"{ "_type_": "In", "path": "nombre_enfants", "values": [{ "value": "1" }, { "value": "2" }] }"#,
        r#"{ "_type_": "In", "path": "date_naissance", "values": [{ "value": "1985-03-12" }] }"#,
    ] {
        assert!(check(&model, "Personne", json).is_ok(), "{json}");
    }
}

/// Scenario "Valeur illisible dans une liste": the error is located in the faulty value.
#[test]
fn unreadable_value_in_a_list() {
    let errors = check(
        &model(),
        "Personne",
        r#"{ "_type_": "In", "path": "nombre_enfants", "values": [{ "value": "1" }, { "value": "deux" }] }"#,
    )
    .expect_err("unreadable");
    assert_eq!(
        errors,
        vec![ConditionError {
            location: s("when.values[1]"),
            kind: ConditionErrorKind::InvalidValue {
                path: s("nombre_enfants"),
                value: s("deux"),
            },
        }]
    );
}

/// Scenario "Valeur parmi des littéraux", with the working copy of a form.
#[test]
fn in_literals() {
    let (mut document, n, dupont, moreau) = directory();
    let condition = person_condition(&n, IN_SITUATION);
    // Moreau has no situation.
    assert!(holds_on(&document, &condition, dupont));
    assert!(!holds_on(&document, &condition, moreau));
    let situation = n.attr("Personne", "situation");
    // `CELIBATAIRE` is the first literal.
    document
        .edit()
        .set(moreau, situation, Value::Enum(0))
        .expect("situation");
    assert!(!holds_on(&document, &condition, moreau));
    let values = [(situation, OwnedValue::Enum(2))];
    let edits = Edits {
        values: &values,
        links: &[],
    };
    assert!(holds(&condition, document.store(), moreau, &edits));
}

/// Scenario "Attribut et type désignés par un chemin".
#[test]
fn attribute_resolved() {
    use crate::metamodel::AttrType;
    let model = model();
    let personne = model.class_id("Personne").expect("Personne");
    let situation = resolve_attribute(&model, personne, "situation").expect("situation");
    assert_eq!(
        situation.attribute,
        attribute_of(&model, "Personne", "situation")
    );
    assert!(situation.references.is_empty());
    let AttrType::Enum(literals) = situation.attr_type else {
        panic!("{situation:?}");
    };
    assert_eq!(model.enum_type(literals).name(), "SituationFamiliale");
    assert_eq!(
        resolve_attribute(&model, personne, "notes")
            .expect("notes")
            .attr_type,
        AttrType::String
    );
    let class = model.class_id("Class").expect("Class");
    let abstract_super = resolve_attribute(&model, class, "superClass.abstract").expect("abstract");
    assert_eq!(
        abstract_super.references,
        [reference_of(&model, "Class", "superClass")]
    );
    assert_eq!(
        abstract_super.attribute,
        attribute_of(&model, "Class", "abstract")
    );
    assert_eq!(abstract_super.attr_type, AttrType::Boolean);
    assert_eq!(
        resolve_attribute(&model, class, "attributes.name"),
        Err(ConditionErrorKind::ListInPath {
            path: s("attributes.name"),
            segment: s("attributes"),
        })
    );
}

/// Scenarios "Comparaison et sa négation" and "Terme qui décide": a constraint is only violated
/// by an answer false, and a comparison without a value has none.
#[test]
fn constraint_without_answer() {
    let mut meta = Meta::new();
    let class = meta.class("Personne");
    let obj = meta.attribute(class, None, Some(1), None);
    let compare = r#"{ "_type_": "CompareAttributes", "path": "lowerBound", "op": "LE", "other": "upperBound" }"#;
    let is_set = r#"{ "_type_": "IsSet", "path": "lowerBound" }"#;
    let not = |term: &str| format!(r#"{{ "_type_": "Not", "condition": {term} }}"#);
    let both =
        |kind: &str| format!(r#"{{ "_type_": "{kind}", "conditions": [ {compare}, {is_set} ] }}"#);
    let violated = |json: &str| {
        let condition = meta.condition("Feature", json);
        is_violated(&condition, meta.store(), obj, &Edits::default())
    };
    assert!(!violated(compare));
    assert!(!violated(&not(compare)));
    assert!(violated(&both("And")));
    assert!(!violated(&not(&both("And"))));
    assert!(!violated(&both("Or")));
    assert!(!violated(&not(&both("Or"))));
    // The terms of one attribute, the target of a path, and the class of an object absent.
    for json in [
        r#"{ "_type_": "Compare", "path": "lowerBound", "op": "EQ", "value": "1" }"#,
        r#"{ "_type_": "In", "path": "lowerBound", "values": [{ "value": "1" }] }"#,
    ] {
        assert!(!violated(json) && !violated(&not(json)), "{json}");
    }
    for json in [
        r#"{ "_type_": "Compare", "path": "type.name", "op": "EQ", "value": "Int" }"#,
        r#"{ "_type_": "InstanceOf", "path": "type", "class": "BaseType" }"#,
    ] {
        for json in [json.to_owned(), not(json)] {
            let condition = meta.condition("Attribute", &json);
            let edits = Edits::default();
            assert!(
                !is_violated(&condition, meta.store(), obj, &edits),
                "{json}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Lists of values

/// Whether the condition `json` holds for a station whose attribute `attr` has the values `list`,
/// read in the store, then in a working copy.
fn holds_for(json: &str, attr: &str, list: &[OwnedValue]) -> bool {
    let condition = check(&lists_model(), "Station", json).expect("condition");
    let (mut document, n, station) = station_document("Station");
    let attr = n.attr("Station", attr);
    (document.edit())
        .set(station, attr, Value::List(Values::owned(list)))
        .expect("list");
    let value = match list {
        [] => OwnedValue::Unset,
        _ => OwnedValue::List(list.into()),
    };
    let edits = Edits {
        values: &[(attr, value)],
        ..Edits::default()
    };
    let answer = holds(&condition, document.store(), station, &Edits::default());
    // The station has no value any more, but in its copy.
    (document.edit())
        .set(station, attr, Value::Unset)
        .expect("no value");
    assert_eq!(holds(&condition, document.store(), station, &edits), answer);
    answer
}

/// Scenarios "Contient une valeur", "Contient un nombre", "Une valeur parmi" and "Liste
/// renseignée".
#[test]
fn conditions_on_a_list() {
    let contains = r#"{ "_type_": "Compare", "path": "tags", "op": "CONTAINS", "value": "vent" }"#;
    assert!(holds_for(contains, "tags", &texts(&["cote", "vent"])));
    assert!(!holds_for(contains, "tags", &texts(&["ventilateur"])));
    assert!(!holds_for(contains, "tags", &[]));

    let number = r#"{ "_type_": "Compare", "path": "seuils", "op": "CONTAINS", "value": "2" }"#;
    let seuils = [OwnedValue::Float(1.5), OwnedValue::Float(2.0)];
    assert!(holds_for(number, "seuils", &seuils));
    assert!(!holds_for(number, "seuils", &seuils[..1]));

    let among = r#"{ "_type_": "In", "path": "niveaux", "values": [
        { "value": "ORANGE" }, { "value": "ROUGE" } ] }"#;
    let niveaux = [OwnedValue::Enum(0), OwnedValue::Enum(1)];
    assert!(holds_for(among, "niveaux", &niveaux));
    assert!(!holds_for(among, "niveaux", &niveaux[..1]));

    let is_set = r#"{ "_type_": "IsSet", "path": "tags" }"#;
    assert!(holds_for(is_set, "tags", &texts(&[""])));
    assert!(!holds_for(is_set, "tags", &[]));
}

/// Scenarios "Égalité refusée" and "Comparaison de deux attributs"; a `Unique`, an `In` of a type
/// that it refuses, and a value that is not of the type of the list.
#[test]
fn conditions_refused_on_a_list() {
    let model = lists_model();
    let list = |op: &str| {
        kinds(
            &model,
            "Station",
            &format!(r#"{{ "_type_": "Compare", "path": "tags", "op": "{op}", "value": "vent" }}"#),
        )
    };
    for op in ["EQ", "NE", "STARTS_WITH"] {
        let (path, op) = (s("tags"), s(op));
        assert_eq!(
            list(&op),
            [ConditionErrorKind::OperatorOnList {
                path,
                op: op.clone()
            }]
        );
    }
    let not_allowed = |path: &str, kind: &str| {
        let (path, kind) = (s(path), s(kind));
        [ConditionErrorKind::ListNotAllowed { path, kind }]
    };
    for (path, other) in [("seuils", "altitude"), ("altitude", "seuils")] {
        let json = format!(
            r#"{{ "_type_": "CompareAttributes", "path": "{path}", "op": "LT", "other": "{other}" }}"#
        );
        assert_eq!(
            kinds(&model, "Station", &json),
            not_allowed("seuils", "CompareAttributes")
        );
    }
    assert_eq!(
        kinds(
            &model,
            "Station",
            r#"{ "_type_": "Unique", "path": "tags" }"#
        ),
        not_allowed("tags", "Unique")
    );
    let json = r#"{ "_type_": "In", "path": "seuils", "values": [ { "value": "2" } ] }"#;
    assert_eq!(
        kinds(&model, "Station", json),
        [ConditionErrorKind::InNotAllowed { path: s("seuils") }]
    );
    let json = r#"{ "_type_": "Compare", "path": "codes", "op": "CONTAINS", "value": "vent" }"#;
    assert_eq!(
        kinds(&model, "Station", json),
        [ConditionErrorKind::InvalidValue {
            path: s("codes"),
            value: s("vent")
        }]
    );
}
