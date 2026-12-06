//! Tests of the reading and the check of the conditions (specification `conditions`).

use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::{Model, NamedModelFile};

use super::*;

/// The model of the annuaire and the metamodel, loaded together: their classes do not clash.
fn model() -> Model {
    let files = [
        (
            "annuaire.model.json",
            include_str!("../../../../examples/annuaire/annuaire.model.json"),
        ),
        (
            "metamodel.model.json",
            include_str!("../../../../examples/model-editor/metamodel.model.json"),
        ),
    ];
    let files: Vec<NamedModelFile> = files
        .iter()
        .map(|(name, text)| NamedModelFile {
            name: (*name).to_owned(),
            text: (*text).to_owned(),
        })
        .collect();
    Model::load(&files).expect("model")
}

fn parse(json: &str) -> Result<ConditionDef, serde_json::Error> {
    serde_json::from_str(json)
}

/// Checks the condition `json` against `class`.
fn check(model: &Model, class: &str, json: &str) -> Result<CheckedCondition, Vec<ConfigError>> {
    let def = parse(json).expect("condition");
    let class = model.class_id(class).expect("class");
    let mut errors = Vec::new();
    match check_condition(model, class, &def, "when", &mut errors) {
        Some(condition) => {
            assert!(errors.is_empty(), "{errors:?}");
            Ok(condition)
        }
        None => Err(errors),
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
    let upper = model
        .class(model.class_id("Feature").unwrap())
        .attribute("upperBound")
        .unwrap();
    assert_eq!(
        check(&model, "Feature", MULTIPLE),
        Ok(CheckedCondition::Or(vec![
            CheckedCondition::Compare {
                attr: upper,
                op: CompareOp::Eq,
                value: OwnedValue::Int(-1)
            },
            CheckedCondition::Compare {
                attr: upper,
                op: CompareOp::Gt,
                value: OwnedValue::Int(1)
            },
        ]))
    );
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
    let errors = check(
        &model(),
        "Feature",
        r#"{ "_type_": "Compare", "path": "upperBond", "op": "EQ", "value": "-1" }"#,
    )
    .expect_err("unknown");
    assert_eq!(
        errors,
        vec![ConfigError::UnknownConditionAttribute {
            class: "Feature".into(),
            location: "when".into(),
            path: "upperBond".into(),
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("upperBond") && message.contains("Feature"),
        "{message}"
    );
}

/// Scenario "Valeur illisible".
#[test]
fn unreadable_value() {
    let errors = check(
        &model(),
        "Feature",
        r#"{ "_type_": "Compare", "path": "upperBound", "op": "EQ", "value": "beaucoup" }"#,
    )
    .expect_err("unreadable");
    assert_eq!(
        errors,
        vec![ConfigError::InvalidConditionValue {
            class: "Feature".into(),
            location: "when".into(),
            path: "upperBound".into(),
            value: "beaucoup".into(),
        }]
    );
}

/// Scenario "Ordre sur un texte".
#[test]
fn order_on_a_text() {
    let errors = check(
        &model(),
        "Personne",
        r#"{ "_type_": "Compare", "path": "nom", "op": "LT", "value": "M" }"#,
    )
    .expect_err("order");
    assert_eq!(
        errors,
        vec![ConfigError::UnorderedComparison {
            class: "Personne".into(),
            location: "when".into(),
            path: "nom".into(),
            op: "LT".into(),
        }]
    );
    // An order on a boolean or an enum is refused as well; on a date it is accepted.
    for (path, value) in [("contact_autorise", "true"), ("situation", "MARIE")] {
        let json = format!(
            r#"{{ "_type_": "Compare", "path": "{path}", "op": "GE", "value": "{value}" }}"#
        );
        assert!(check(&model(), "Personne", &json).is_err(), "{path}");
    }
    let date =
        r#"{ "_type_": "Compare", "path": "date_naissance", "op": "LT", "value": "1980-01-01" }"#;
    assert!(check(&model(), "Personne", date).is_ok());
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
    let errors = check(
        &model(),
        "Personne",
        r#"{ "_type_": "And", "conditions": [] }"#,
    )
    .expect_err("empty");
    assert_eq!(
        errors,
        vec![ConfigError::EmptyConditionList {
            class: "Personne".into(),
            location: "when".into(),
            kind: "And".into(),
        }]
    );
    assert!(errors[0].to_string().contains("`And`"));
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
            ConfigError::UnknownConditionAttribute {
                class: "Personne".into(),
                location: "when.conditions[0]".into(),
                path: "non".into(),
            },
            ConfigError::EmptyConditionList {
                class: "Personne".into(),
                location: "when.conditions[1].condition".into(),
                kind: "Or".into(),
            },
        ]
    );
}
