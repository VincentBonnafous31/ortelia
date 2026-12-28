//! The non-containment references and the identifiers that they need.

use super::*;

/// A small model with a non-containment reference `type` of `Attribute` to the abstract
/// class `Type`, identified by `name`, an `Identifier` derived from `String`.
const LINKS: &str = r#"{ "name": "p",
        "classes": [
            { "name": "Attribute", "references": [
                { "name": "type", "type": "Type", "lowerBound": 1, "containment": false } ] },
            { "name": "Type", "abstract": true, "attributes": [
                { "name": "name", "type": "Identifier", "lowerBound": 1, "identifier": true } ] },
            { "name": "DataType", "superClass": "Type" },
            { "name": "Other", "attributes": [ { "name": "name", "type": "String" } ] } ],
        "dataTypes": [ { "name": "Identifier", "baseType": "String" } ] }"#;

/// Scenario "Référence non contenante".
#[test]
fn non_containment_reference() {
    let model = compile_one(LINKS).expect("compile");
    let class = |name| model.class(model.class_id(name).expect(name));
    let reference = model.reference(class("Attribute").reference("type").expect("type"));
    assert!(!reference.is_containment());
    assert_eq!(reference.target(), class("Type").id());
    assert!(model.has_links());
    let name = class("Type").identifier().expect("identifier");
    assert_eq!(model.attribute(name).name(), "name");
    assert!(model.attribute(name).is_identifier());
    // The identifier is inherited.
    assert_eq!(class("DataType").identifier(), Some(name));
    // The target and its subclass may be designated, the others not.
    assert!(model.is_designable(class("Type").id()));
    assert!(model.is_designable(class("DataType").id()));
    assert!(!model.is_designable(class("Attribute").id()));
    assert!(!model.is_designable(class("Other").id()));
}

/// Scenario "Contenance par défaut".
#[test]
fn references_contain_by_default() {
    let model = Model::compile(&[test_file("annuaire/annuaire.model.json")]).expect("compile");
    for (class, reference) in [("Racine", "annuaire"), ("Annuaire", "personnes")] {
        let class = model.class(model.class_id(class).expect(class));
        let reference = model.reference(class.reference(reference).expect("reference"));
        assert!(reference.is_containment());
    }
    assert!(!model.has_links());
}

/// Scenario "Ordre par défaut".
#[test]
fn references_ordered_by_default() {
    let model = Model::compile(&[test_file("annuaire/annuaire.model.json")]).expect("compile");
    let directory = model.class(model.class_id("Annuaire").expect("Annuaire"));
    let persons = model.reference(directory.reference("personnes").expect("personnes"));
    assert!(persons.is_ordered());
}

/// Scenario "Liste non ordonnée": the compiled model says so.
#[test]
fn unordered_list() {
    let model = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "Texte", "references": [
                    { "name": "mots", "type": "Mot", "upperBound": -1, "ordered": false } ] },
                { "name": "Mot", "attributes": [ { "name": "valeur", "type": "String" } ] } ] }"#,
    )
    .expect("compile");
    let text = model.class(model.class_id("Texte").expect("Texte"));
    let words = model.reference(text.reference("mots").expect("mots"));
    assert!(!words.is_ordered());
}

/// Scenario "Cible sans identifiant".
#[test]
fn target_without_identifier() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "Station", "references": [
                    { "name": "mesure", "type": "Mesure", "containment": false } ] },
                { "name": "Mesure" } ] }"#,
    )
    .expect_err("no identifier");
    assert_eq!(
        error,
        ModelError::TargetWithoutIdentifier {
            class: "Station".into(),
            reference: "mesure".into(),
            target: "Mesure".into()
        }
    );
}

/// Scenario "Identifiant qui n'est pas un texte".
#[test]
fn identifier_that_is_not_a_text() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "Station", "references": [
                    { "name": "capteur", "type": "Capteur", "containment": false } ] },
                { "name": "Capteur", "attributes": [
                    { "name": "numero", "type": "Int", "identifier": true } ] } ] }"#,
    )
    .expect_err("not a text");
    assert_eq!(
        error,
        ModelError::IdentifierNotText {
            reference: "Station.capteur".into(),
            target: "Capteur".into(),
            attribute: "numero".into()
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("numero") && message.contains("Capteur"),
        "{message}"
    );
}

/// A class has at most one identifier attribute, inherited ones included.
#[test]
fn two_identifiers() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "A", "attributes": [
                    { "name": "code", "type": "String", "identifier": true } ] },
                { "name": "B", "superClass": "A", "attributes": [
                    { "name": "nom", "type": "String", "identifier": true } ] } ] }"#,
    )
    .expect_err("two identifiers");
    assert_eq!(
        error,
        ModelError::DuplicateIdentifier {
            class: "B".into(),
            first: "code".into(),
            second: "nom".into()
        }
    );
}
