//! The default values.

use super::*;
use crate::metamodel::AttrId;
use crate::value::OwnedValue;

/// Scenario "Valeurs de chaque type".
#[test]
fn default_value_of_each_type() {
    let model = person(
        r#"{ "name": "nom", "type": "String", "defaultValue": "Inconnu" },
               { "name": "enfants", "type": "Int", "defaultValue": "2" },
               { "name": "taille", "type": "Float", "defaultValue": "1.75" },
               { "name": "contact", "type": "Boolean", "defaultValue": "true" },
               { "name": "naissance", "type": "Date", "defaultValue": "2000-01-01" },
               { "name": "inscription", "type": "DateTime", "defaultValue": "2026-01-01T08:00:00Z" },
               { "name": "situation", "type": "SituationFamiliale", "defaultValue": "MARIE" },
               { "name": "code", "type": "Code", "defaultValue": "AB" }"#,
    )
    .expect("compile");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    let default = |name: &str| {
        let attr = person.attribute(name).expect(name);
        model.default_value(attr).cloned()
    };
    assert_eq!(default("nom"), Some(OwnedValue::Str("Inconnu".into())));
    assert_eq!(default("enfants"), Some(OwnedValue::Int(2)));
    assert_eq!(default("taille"), Some(OwnedValue::Float(1.75)));
    assert_eq!(default("contact"), Some(OwnedValue::Bool(true)));
    assert_eq!(
        default("naissance"),
        Some(OwnedValue::Date(jiff::civil::date(2000, 1, 1)))
    );
    assert_eq!(
        default("inscription"),
        Some(OwnedValue::DateTime(
            "2026-01-01T08:00:00Z".parse().expect("instant")
        ))
    );
    assert_eq!(default("situation"), Some(OwnedValue::Enum(1)));
    assert_eq!(default("code"), Some(OwnedValue::Str("AB".into())));
}

/// Scenario "Attribut sans valeur par défaut", and the defaults of a class, inherited ones
/// included, in the order of the attributes.
#[test]
fn defaults_of_a_class() {
    let model = person(
        r#"{ "name": "nom", "type": "String" },
               { "name": "contact", "type": "Boolean", "defaultValue": "true" },
               { "name": "enfants", "type": "Int", "defaultValue": "0" }"#,
    )
    .expect("compile");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    assert_eq!(
        model.default_value(person.attribute("nom").expect("nom")),
        None
    );
    let employee = model.class_id("Employe").expect("Employe");
    let defaults: Vec<(AttrId, OwnedValue)> = model
        .defaults_of(employee)
        .map(|(attr, value)| (attr, value.clone()))
        .collect();
    assert_eq!(
        defaults,
        [
            (
                person.attribute("contact").expect("contact"),
                OwnedValue::Bool(true)
            ),
            (
                person.attribute("enfants").expect("enfants"),
                OwnedValue::Int(0)
            ),
        ]
    );
}

fn invalid_default(attribute: &str, value: &str, type_name: &str) -> ModelError {
    ModelError::InvalidDefaultValue {
        class: "Personne".into(),
        attribute: attribute.into(),
        value: value.into(),
        type_name: type_name.into(),
    }
}

/// Scenarios "Nombre illisible", "Littéral inconnu" and "Facette non respectée", and the
/// values a store would not keep.
#[test]
fn invalid_default_values() {
    for (attribute, type_name, value) in [
        ("nombre_enfants", "Int", "deux"),
        ("nombre_enfants", "Int", "2.5"),
        ("situation", "SituationFamiliale", "INCONNU"),
        ("code", "Code", "abcd"),
        ("note", "Note", "21"),
        ("contact", "Boolean", "oui"),
        ("naissance", "Date", "01/01/2000"),
        ("taille", "Float", "NaN"),
        ("inscription", "DateTime", "2026-01-01T08:00:00.0000001Z"),
    ] {
        let error = person(&format!(
            r#"{{ "name": "{attribute}", "type": "{type_name}", "defaultValue": "{value}" }}"#
        ))
        .expect_err(value);
        assert_eq!(
            error,
            invalid_default(attribute, value, type_name),
            "{value}"
        );
        let message = error.to_string();
        for part in ["Personne", attribute, value, type_name] {
            assert!(message.contains(part), "{part}: {message}");
        }
    }
}
