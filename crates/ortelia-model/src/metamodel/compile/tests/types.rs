//! The types of the attributes: base types, enums, data types and their facets.

use super::*;

/// Scenario "Attribut d'un type de base".
#[test]
fn attribute_of_a_base_type() {
    let model = compile_one(
        r#"{ "name": "p", "classes": [ { "name": "Station",
                "attributes": [ { "name": "altitude", "type": "Int" } ] } ] }"#,
    )
    .expect("compile");
    let station = model.class(model.class_id("Station").expect("Station"));
    let altitude = station.attribute("altitude").expect("altitude");
    assert_eq!(model.attribute(altitude).attr_type(), AttrType::Int);
}

/// Scenario "Type inconnu".
#[test]
fn unknown_type() {
    let error = compile_one(
        r#"{ "name": "p", "classes": [ { "name": "Station",
                "attributes": [ { "name": "altitude", "type": "Entier" } ] } ] }"#,
    )
    .expect_err("unknown type");
    assert_eq!(
        error,
        ModelError::UnknownType {
            type_name: "Entier".into(),
            class: "Station".into(),
            feature: "altitude".into()
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("Entier") && message.contains("altitude"),
        "{message}"
    );
}

/// Scenario "Littéraux d'un énuméré".
#[test]
fn enum_literals() {
    let model = compile_one(
        r#"{ "name": "p", "enums": [ { "name": "Qualite", "literals": [
                { "name": "BONNE" }, { "name": "DOUTEUSE" }, { "name": "FAUSSE" } ] } ],
                "classes": [ { "name": "Releve", "attributes": [ { "name": "qualite", "type": "Qualite" } ] } ] }"#,
    )
    .expect("compile");
    let releve = model.class(model.class_id("Releve").expect("Releve"));
    let AttrType::Enum(id) = releve.attributes()[0].attr_type() else {
        panic!("not an enum");
    };
    assert_eq!(
        model.enum_type(id).literals(),
        ["BONNE", "DOUTEUSE", "FAUSSE"]
    );
    assert_eq!(model.enum_type(id).literal("FAUSSE"), Some(2));
}

/// Scenario "Type dérivé d'un type de base".
#[test]
fn derived_type_is_stored_as_its_base_type() {
    let model = compile_one(
        r#"{ "name": "p",
                "dataTypes": [ { "name": "Identifier", "baseType": "String" },
                               { "name": "Note", "baseType": "Int" } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "id", "type": "Identifier" }, { "name": "note", "type": "Note" } ] } ] }"#,
    )
    .expect("compile");
    let a = model.class(model.class_id("A").expect("A"));
    assert_eq!(a.attributes()[0].attr_type(), AttrType::String);
    assert_eq!(a.attributes()[1].attr_type(), AttrType::Int);
}

/// The error of a data type whose base type `base_type` is not a base type, declared in
/// `package` (which declares `CodeCourt`).
fn base_type_error(package: &str, base_type: &str) -> ModelError {
    let error = compile_one(package).expect_err("not a base type");
    assert_eq!(
        error,
        ModelError::DataTypeBase {
            name: "CodeCourt".into(),
            base_type: base_type.into()
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("CodeCourt") && message.contains(base_type),
        "{message}"
    );
    error
}

/// Scenario "Type dérivé d'un type de données".
#[test]
fn derived_from_a_data_type() {
    base_type_error(
        r#"{ "name": "p", "dataTypes": [
                { "name": "Code", "baseType": "String" },
                { "name": "CodeCourt", "baseType": "Code" } ] }"#,
        "Code",
    );
}

/// Scenario "Type dérivé d'un énuméré".
#[test]
fn derived_from_an_enum() {
    base_type_error(
        r#"{ "name": "p",
                "enums": [ { "name": "Qualite", "literals": [ { "name": "BONNE" } ] } ],
                "dataTypes": [ { "name": "CodeCourt", "baseType": "Qualite" } ] }"#,
        "Qualite",
    );
}

/// Scenario "Type de base inconnu d'un type inutilisé".
#[test]
fn unknown_base_type_of_an_unused_type() {
    base_type_error(
        r#"{ "name": "p", "dataTypes": [ { "name": "CodeCourt", "baseType": "Texte" } ] }"#,
        "Texte",
    );
}

/// Scenario "Facette du type Identifier".
#[test]
fn identifier_facet() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile");
    let class = model.class(model.class_id("Class").expect("Class"));
    let name = model.attribute(class.attribute("name").expect("name"));
    assert_eq!(name.attr_type(), AttrType::String);
    let facets = name.facets().expect("facets");
    let pattern = facets.pattern().map(regex::Regex::as_str);
    assert_eq!(pattern, Some("^[A-Za-z_][A-Za-z0-9_]*$"));
    // The attributes of a same data type share its facets.
    let package = model.class(model.class_id("Package").expect("Package"));
    let package_name = model.attribute(package.attribute("name").expect("name"));
    assert!(std::ptr::eq(
        name.facets().expect("class"),
        package_name.facets().expect("package")
    ));
}

/// Requirement "Unité d'un type de donnée".
#[test]
fn unit_of_a_data_type() {
    let model = compile_one(
        r#"{ "name": "p",
                "dataTypes": [ { "name": "Temperature", "baseType": "Float", "unit": "degC" } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "mini", "type": "Temperature" },
                    { "name": "maxi", "type": "Temperature", "unit": "K" },
                    { "name": "libre", "type": "Float" } ] } ] }"#,
    )
    .expect("compile");
    let a = model.class(model.class_id("A").expect("A"));
    let units: Vec<_> = a.attributes().iter().map(Attribute::unit).collect();
    assert_eq!(units, [Some("degC"), Some("K"), None]);
}

/// Scenario "Facettes d'un type de donnée".
#[test]
fn facets_of_a_data_type() {
    let model = compile_one(
        r#"{ "name": "p",
                "dataTypes": [
                    { "name": "Code", "baseType": "String", "minLength": 2, "maxLength": 4,
                      "pattern": "^[A-Z]" },
                    { "name": "Note", "baseType": "Int", "min": 0, "max": 20 } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "code", "type": "Code" }, { "name": "note", "type": "Note" } ] } ] }"#,
    )
    .expect("compile");
    let a = model.class(model.class_id("A").expect("A"));
    let code = a.attributes()[0].facets().expect("code");
    assert_eq!((code.min_length(), code.max_length()), (Some(2), Some(4)));
    assert_eq!(code.pattern().map(regex::Regex::as_str), Some("^[A-Z]"));
    let note = a.attributes()[1].facets().expect("note");
    assert_eq!((note.min(), note.max()), (Some(0.0), Some(20.0)));
    assert_eq!(a.attributes()[1].attr_type(), AttrType::Int);
}

/// Scenario "Facettes d'un type dérivé d'un type dérivé": refused, nothing is merged.
#[test]
fn facets_of_a_derived_derived_type() {
    base_type_error(
        r#"{ "name": "p", "dataTypes": [
                { "name": "Code", "baseType": "String", "minLength": 2 },
                { "name": "CodeCourt", "baseType": "Code", "maxLength": 3 } ],
                "classes": [ { "name": "A", "attributes": [
                    { "name": "court", "type": "CodeCourt" } ] } ] }"#,
        "Code",
    );
}

/// Scenario "Attribut d'un type de base", for the facets; a data type without facet gives
/// none either.
#[test]
fn base_type_has_no_facet() {
    let model = Model::compile(&[test_file("annuaire/annuaire.model.json")]).expect("compile");
    let person = model.class(model.class_id("Personne").expect("Personne"));
    for attribute in person.attributes() {
        assert!(attribute.facets().is_none(), "{}", attribute.name());
    }
}

/// Scenario "Motif invalide".
#[test]
fn invalid_pattern() {
    let error = compile_one(
        r#"{ "name": "p", "dataTypes": [ { "name": "Code", "baseType": "String", "pattern": "[A-Z" } ] }"#,
    )
    .expect_err("invalid pattern");
    assert_eq!(
        error,
        ModelError::InvalidPattern {
            data_type: "Code".into(),
            pattern: "[A-Z".into()
        }
    );
    assert!(error.to_string().contains("Code"), "{error}");
}
