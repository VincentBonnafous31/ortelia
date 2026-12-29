//! Tests of the module `file`.

use super::*;

fn test_file(path: &str) -> String {
    let full = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

#[test]
fn reads_the_directory_model() {
    let file = ModelFile::parse(&test_file("annuaire/annuaire.model.json")).expect("parse");
    let package = &file.packages[0];
    assert_eq!(package.classes.len(), 3);
    // `Racine.annuaire` is a single reference, `Annuaire.personnes` a list.
    assert_eq!(package.classes[0].references[0].upper_bound, 1);
    assert_eq!(package.classes[1].references[0].upper_bound, -1);
    assert_eq!(package.classes[2].attributes[4].unit.as_deref(), Some("m"));
    assert_eq!(package.enums[0].literals.len(), 5);
}

/// Scenario "Contenance par défaut", read from the file.
#[test]
fn references_contain_by_default() {
    let file = ModelFile::parse(&test_file("annuaire/annuaire.model.json")).expect("parse");
    let package = &file.packages[0];
    assert!(package.classes[0].references[0].containment);
    assert!(package.classes[1].references[0].containment);
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "references": [
                { "name": "r", "type": "A", "containment": false } ] } ] } ] }"#;
    let file = ModelFile::parse(text).expect("parse");
    assert!(!file.packages[0].classes[0].references[0].containment);
}

/// The key `ordered` of a reference, `true` by default.
#[test]
fn references_ordered_by_default() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "references": [
                { "name": "r", "type": "A", "upperBound": -1 },
                { "name": "s", "type": "A", "upperBound": -1, "ordered": false } ] } ] } ] }"#;
    let file = ModelFile::parse(text).expect("parse");
    let references = &file.packages[0].classes[0].references;
    assert!(references[0].ordered);
    assert!(!references[1].ordered);
}

/// Scenario "Clé `refersTo`": the key of format 0.2 is unknown.
#[test]
fn refers_to_is_rejected() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "attributes": [
                { "name": "a", "type": "String", "refersTo": "A" } ] } ] } ] }"#;
    let error = ModelFile::parse(text).expect_err("refersTo");
    assert!(error.to_string().contains("refersTo"), "{error}");
}

/// Scenario "Clé inconnue dans un fichier de modèle".
#[test]
fn misspelt_key_is_rejected_and_named() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "atributes": [] } ] } ] }"#;
    let error = ModelFile::parse(text).expect_err("unknown key");
    assert!(error.to_string().contains("atributes"), "{error}");
}

/// Scenario "Énuméré avec un type de base".
#[test]
fn enum_with_a_base_type_is_rejected() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "enums": [
            { "name": "E", "baseType": "String", "literals": [] } ] } ] }"#;
    let error = ModelFile::parse(text).expect_err("baseType");
    assert!(error.to_string().contains("`baseType`"), "{error}");
}

/// The literals of an enum are objects, and optional.
#[test]
fn literals_are_objects() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "enums": [
            { "name": "E", "literals": [ { "name": "A" }, { "name": "B" } ] },
            { "name": "Empty" } ] } ] }"#;
    let file = ModelFile::parse(text).expect("parse");
    let enums = &file.packages[0].enums;
    let names: Vec<&str> = enums[0].literals.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
    assert!(enums[1].literals.is_empty());
}

/// Scenario "Sévérité inconnue", and the three severities allowed.
#[test]
fn severity_of_a_constraint() {
    let constraint = |severity: &str| {
        format!(
            r#"{{ "formatVersion": "0.10", "packages": [ {{ "name": "p", "classes": [
                {{ "name": "A", "constraints": [
                    {{ "name": "c", "severity": "{severity}",
                       "condition": {{ "_type_": "IsSet", "path": "a" }} }} ] }} ] }} ] }}"#
        )
    };
    for (text, severity) in [
        ("ERROR", Severity::Error),
        ("WARNING", Severity::Warning),
        ("INFO", Severity::Info),
    ] {
        let file = ModelFile::parse(&constraint(text)).expect(text);
        let read = file.packages[0].classes[0].constraints[0].severity;
        assert_eq!(read, Some(severity));
    }
    let error = ModelFile::parse(&constraint("FATAL")).expect_err("FATAL");
    assert!(error.to_string().contains("FATAL"), "{error}");
}

/// Scenario "Ancienne clé `expression`": the text expression of format 0.3 is refused.
#[test]
fn expression_is_rejected() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "constraints": [ { "name": "c", "expression": "true",
                "condition": { "_type_": "IsSet", "path": "a" } } ] } ] } ] }"#;
    let error = ModelFile::parse(text).expect_err("expression");
    assert!(error.to_string().contains("expression"), "{error}");
}

/// Scenario "Contrainte sans condition".
#[test]
fn constraint_without_condition_is_rejected() {
    let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "constraints": [ { "name": "c" } ] } ] } ] }"#;
    let error = ModelFile::parse(text).expect_err("condition");
    assert!(error.to_string().contains("condition"), "{error}");
}

/// Scenarios "Import du métamodèle" (read from the text of the editor's model once it imports
/// the metamodel) and "Fichier sans imports".
#[test]
fn imports_are_read() {
    let text = r#"{ "formatVersion": "0.10", "imports": [ { "model": "ortelia:metamodel" } ] }"#;
    let file = ModelFile::parse(text).expect("parse");
    assert_eq!(
        file.imports,
        [ImportDef {
            model: "ortelia:metamodel".into()
        }]
    );
    let file = ModelFile::parse(&test_file("annuaire/annuaire.model.json")).expect("parse");
    assert!(file.imports.is_empty());
}

/// Scenario "Clé inconnue dans un import".
#[test]
fn unknown_key_of_an_import_is_rejected() {
    let text = r#"{ "formatVersion": "0.10", "imports": [ { "modele": "rh.model.json" } ] }"#;
    let error = ModelFile::parse(text).expect_err("unknown key");
    assert!(error.to_string().contains("modele"), "{error}");
}
