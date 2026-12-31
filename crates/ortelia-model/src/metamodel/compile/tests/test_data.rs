//! The models of `test-data`, the metamodel first.

use super::*;
use crate::metamodel::Attribute;
use crate::value::OwnedValue;

/// Scenario "Modèle de l'annuaire".
#[test]
fn directory_model() {
    let model = Model::compile(&[test_file("annuaire/annuaire.model.json")]).expect("compile");
    let class = |name| model.class(model.class_id(name).expect(name));
    let (root, directory, person) = (class("Racine"), class("Annuaire"), class("Personne"));

    let annuaire = model.reference(root.reference("annuaire").expect("annuaire"));
    assert!(!annuaire.is_many());
    assert_eq!(annuaire.target(), directory.id());
    let persons = model.reference(directory.reference("personnes").expect("personnes"));
    assert!(persons.is_many());
    assert_eq!(persons.target(), person.id());

    assert_eq!(
        names(person),
        [
            "nom",
            "prenom",
            "date_naissance",
            "nombre_enfants",
            "taille",
            "contact_autorise",
            "situation",
            "inscription",
            "notes"
        ]
    );
    let types: Vec<String> = person
        .attributes()
        .iter()
        .map(|a| model.type_name(a.attr_type()).to_owned())
        .collect();
    assert_eq!(
        types,
        [
            "String",
            "String",
            "Date",
            "Int",
            "Float",
            "Boolean",
            "SituationFamiliale",
            "DateTime",
            // `TexteLong` is derived from String, and stored as one.
            "String"
        ]
    );
    let AttrType::Enum(situation) = person.attributes()[6].attr_type() else {
        panic!("situation is not an enum");
    };
    assert_eq!(
        model.enum_type(situation).literals(),
        ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"]
    );
    // The data type `TexteLong` is the one declared for `notes`.
    let file = test_file("annuaire/annuaire.model.json");
    let notes = &file.packages[0].classes[2].attributes[8];
    assert_eq!(
        (notes.name.as_str(), notes.type_name.as_str()),
        ("notes", "TexteLong")
    );
    assert_eq!(file.packages[0].data_types[0].base_type, "String");
}

/// Scenario "Valeur par défaut égale à la version lue": a model created in the editor gets
/// the version of the format Ortelia reads. Fails at the next change of format until the
/// metamodel follows.
#[test]
fn metamodel_default_format_version() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile the metamodel");
    let class = model.class(model.class_id("Model").expect("Model"));
    let attr = class.attribute("formatVersion").expect("formatVersion");
    assert_eq!(
        model.default_value(attr),
        Some(&OwnedValue::Str(
            crate::metamodel::MODEL_FORMAT_VERSION.to_owned()
        ))
    );
}

/// Scenario "Compilation du métamodèle".
#[test]
fn metamodel_compiles() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile the metamodel");
    let classes: Vec<&str> = model.classes().iter().map(Class::name).collect();
    assert_eq!(
        classes,
        [
            "Model",
            "Import",
            "Package",
            "ModelElement",
            "Class",
            "Feature",
            "Attribute",
            "UnitFrom",
            "Reference",
            "Type",
            "DataType",
            "Enum",
            "EnumLiteral",
            "BaseType",
            "Constraint",
            "Condition",
            "Compare",
            "In",
            "IsSet",
            "CompareAttributes",
            "InstanceOf",
            "Unique",
            "Among",
            "InValue",
            "Cycle",
            "And",
            "Or",
            "Not"
        ]
    );
    let abstract_classes: Vec<&str> = model
        .classes()
        .iter()
        .filter(|class| class.is_abstract())
        .map(Class::name)
        .collect();
    assert_eq!(
        abstract_classes,
        ["ModelElement", "Feature", "Type", "Condition"]
    );
    let id = |name: &str| model.class_id(name).expect(name);
    assert_eq!(model.class(id("BaseType")).super_class(), Some(id("Type")));
}

/// Scenario "Imports d'un modèle": `Model.imports`, before `packages`, holds `Import`
/// objects whose `model` is a required `String`.
#[test]
fn metamodel_describes_the_imports() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile the metamodel");
    let id = |name: &str| model.class_id(name).expect(name);
    let class = model.class(id("Model"));
    let names: Vec<&str> = class.references().iter().map(|r| r.name()).collect();
    assert_eq!(names, ["imports", "packages"]);
    let imports = &class.references()[0];
    assert!(imports.is_containment());
    assert_eq!(imports.target(), id("Import"));
    assert_eq!(imports.upper_bound(), None);
    let model_attr = model
        .class(id("Import"))
        .attribute("model")
        .expect("Import.model");
    let attr = model.attribute(model_attr);
    assert_eq!(attr.attr_type(), AttrType::String);
    assert!(attr.is_required());
}

/// Scenarios "Propriétés de `bornes`", "Chemin à travers une référence" and "Propriété
/// héritée": the features of the constraints of the metamodel, by name.
#[test]
fn features_of_the_metamodel_constraints() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile the metamodel");
    let features_of = |class_name: &str, constraint: &str| -> Vec<String> {
        let class = model.class(model.class_id(class_name).expect(class_name));
        let constraint = model
            .constraints_of(class.id())
            .find(|c| c.name() == constraint)
            .expect(constraint);
        constraint
            .features()
            .iter()
            .map(|feature| match *feature {
                Feature::Attribute(attr) => model.attribute(attr).name().to_owned(),
                Feature::Reference(reference) => model.reference(reference).name().to_owned(),
            })
            .collect()
    };
    assert_eq!(
        features_of("Feature", "bornes"),
        ["lowerBound", "upperBound"]
    );
    assert_eq!(
        features_of("DataType", "facetteMotif"),
        ["pattern", "baseType"]
    );
    assert_eq!(
        features_of("Attribute", "identifiantObligatoire"),
        ["lowerBound", "identifier"]
    );
    assert_eq!(features_of("Class", "cycleHeritage"), ["superClass"]);
    assert_eq!(features_of("Package", "packageUnique"), ["name"]);
}

/// Scenario "Contrainte et conditions".
#[test]
fn constraint_and_conditions() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile the metamodel");
    let id = |name: &str| model.class_id(name).expect(name);
    let constraint = model.class(id("Constraint"));
    let attributes: Vec<&str> = constraint
        .attributes()
        .iter()
        .map(Attribute::name)
        .collect();
    assert_eq!(attributes, ["name", "severity", "message"]);
    assert!(
        model
            .attribute(constraint.attribute("name").expect("name"))
            .is_required()
    );
    assert_eq!(
        model
            .attribute(constraint.attribute("severity").expect("severity"))
            .attr_type(),
        AttrType::Enum(model.enum_id("Severity").expect("Severity"))
    );
    let condition = model.reference(constraint.reference("condition").expect("condition"));
    assert!(condition.is_containment() && !condition.is_many() && condition.is_required());
    assert_eq!(condition.target(), id("Condition"));
    assert!(model.class(id("Condition")).is_abstract());
    for kind in [
        "Compare",
        "In",
        "IsSet",
        "CompareAttributes",
        "InstanceOf",
        "Unique",
        "Cycle",
        "And",
        "Or",
        "Not",
    ] {
        assert!(model.is_subclass_of(id(kind), id("Condition")), "{kind}");
    }
    let instance_of = model.class(id("InstanceOf"));
    let class = model.reference(instance_of.reference("class").expect("class"));
    assert!(!class.is_containment() && class.is_required());
    assert_eq!(class.target(), id("Class"));
    let unique = model.class(id("Unique"));
    let among = model.reference(unique.reference("among").expect("among"));
    assert!(among.is_containment() && among.is_many());
    assert_eq!(among.target(), id("Among"));
    let reference = model
        .class(id("Among"))
        .attribute("reference")
        .expect("reference");
    assert!(model.attribute(reference).is_required());
    let in_class = model.class(id("In"));
    let path = in_class.attribute("path").expect("path");
    assert!(model.attribute(path).is_required());
    let values = model.reference(in_class.reference("values").expect("values"));
    assert!(values.is_containment() && values.is_many() && values.is_required());
    assert_eq!(values.target(), id("InValue"));
    let value = model
        .class(id("InValue"))
        .attribute("value")
        .expect("value");
    assert!(model.attribute(value).is_required());
    let op = model.class(id("Compare")).attribute("op").expect("op");
    let compare_op = model.enum_id("CompareOp").expect("CompareOp");
    assert_eq!(model.attribute(op).attr_type(), AttrType::Enum(compare_op));
    let literals: Vec<&str> = model
        .enum_type(compare_op)
        .literals()
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(
        literals,
        [
            "EQ",
            "NE",
            "LT",
            "LE",
            "GT",
            "GE",
            "CONTAINS",
            "STARTS_WITH"
        ]
    );
    // The same names and order as the operators of the conditions.
    assert_eq!(
        literals,
        crate::condition::CompareOp::ALL.map(crate::condition::CompareOp::name)
    );
}

/// Scenario "Littéraux contenus par leur énuméré".
#[test]
fn literals_are_contained_by_their_enum() {
    let file = test_file("../crates/ortelia-model/builtin/metamodel.model.json");
    let model = Model::compile(std::slice::from_ref(&file)).expect("compile");
    let id = |name: &str| model.class_id(name).expect(name);
    let enum_class = model.class(id("Enum"));
    assert_eq!(enum_class.super_class(), Some(id("Type")));
    assert!(!model.is_subclass_of(id("Enum"), id("DataType")));
    let literals = model.reference(enum_class.reference("literals").expect("literals"));
    assert!(literals.is_many());
    assert_eq!(literals.target(), id("EnumLiteral"));
    // `name` is required, and declared as an `Identifier` (a data type stored as a String).
    let literal = model.class(id("EnumLiteral"));
    let name = model.attribute(literal.attribute("name").expect("name"));
    assert!(name.is_required());
    assert_eq!(name.attr_type(), AttrType::String);
    let text = model.attribute(literal.attribute("literal").expect("literal"));
    assert!(!text.is_required());
    assert_eq!(text.attr_type(), AttrType::String);
    let declared = file.packages[0]
        .classes
        .iter()
        .find(|class| class.name == "ModelElement")
        .expect("ModelElement");
    assert_eq!(declared.attributes[0].type_name, "Identifier");
}

/// Scenarios "Valeur par défaut" and "Valeur héritée" (`metamodel`, qualified names).
#[test]
fn qualified_classes() {
    let model = Model::compile(&[test_file("annuaire/annuaire.model.json")]).expect("compile");
    assert!(model.classes().iter().all(|class| !class.is_qualified()));
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile");
    let qualified: Vec<&str> = (model.classes().iter())
        .filter(|class| class.is_qualified())
        .map(|class| class.name())
        .collect();
    assert_eq!(
        qualified,
        ["Feature", "Attribute", "Reference", "EnumLiteral"]
    );
    // A subclass cannot come back on it.
    let model = compile_one(
        r#"{ "name": "p", "classes": [
                { "name": "B", "superClass": "A", "qualified": false },
                { "name": "A", "qualified": true }, { "name": "C" } ] }"#,
    )
    .expect("compile");
    let qualified = |name| {
        model
            .class(model.class_id(name).expect(name))
            .is_qualified()
    };
    assert!(qualified("A") && qualified("B") && !qualified("C"));
}

/// Scenario "Héritage des éléments".
#[test]
fn model_elements_of_the_metamodel() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile");
    let id = |name: &str| model.class_id(name).expect(name);
    let element = id("ModelElement");
    assert!(model.class(element).is_abstract());
    let is_element = |name: &str| model.is_subclass_of(id(name), element);
    for name in ["Class", "Feature", "Attribute", "Reference", "EnumLiteral"] {
        assert!(is_element(name), "{name}");
        // The name stays the first attribute: the first key of a file written.
        assert_eq!(model.class(id(name)).attributes()[0].name(), "name");
    }
    for name in ["Package", "Type", "Enum", "DataType", "BaseType"] {
        assert!(!is_element(name), "{name}");
    }
}

/// Scenario "Références par nom".
#[test]
fn references_by_name() {
    let model = Model::compile(&[test_file(
        "../crates/ortelia-model/builtin/metamodel.model.json",
    )])
    .expect("compile");
    let id = |name: &str| model.class_id(name).expect(name);
    let reference = |class: &str, name: &str| {
        let class = model.class(id(class));
        model.reference(class.reference(name).expect(name))
    };
    for (class, name, target, required) in [
        ("Class", "superClass", "Class", false),
        ("Attribute", "type", "Type", true),
        ("Reference", "type", "Class", true),
        ("DataType", "baseType", "BaseType", true),
    ] {
        let r = reference(class, name);
        assert!(!r.is_containment() && !r.is_many(), "{class}.{name}");
        assert_eq!(
            (r.target(), r.is_required()),
            (id(target), required),
            "{class}.{name}"
        );
    }
    let containment = model.class(id("Reference")).attribute("containment");
    assert!(containment.is_some_and(|a| model.attribute(a).attr_type() == AttrType::Boolean));
    assert!(model.class(id("Attribute")).attribute("refersTo").is_none());
    // Scenario "Ordre dans le métamodèle".
    let ordered = model
        .class(id("Reference"))
        .attribute("ordered")
        .expect("ordered");
    assert_eq!(model.attribute(ordered).attr_type(), AttrType::Boolean);
    assert_eq!(model.default_value(ordered), Some(&OwnedValue::Bool(true)));
}

/// Scenario "Classes de l'éditeur", and the base types of the editor: `base-types.json`
/// names the base types that the compilation knows, in the same order. `BaseType` comes
/// from the metamodel, not from `editor.model.json`.
#[test]
fn classes_of_the_editor() {
    let model = Model::compile(&[
        test_file("../crates/ortelia-model/builtin/metamodel.model.json"),
        test_file("../crates/ortelia-model/builtin/app.model.json"),
        test_file("../crates/ortelia-service/builtin/design/editor.model.json"),
    ])
    .expect("compile");
    let id = |name: &str| model.class_id(name).expect(name);
    let reference = |class: &str, name: &str| {
        let class = model.class(id(class));
        model.reference(class.reference(name).expect(name))
    };
    for (class, name, target, many) in [
        ("Workspace", "model", "Model", false),
        ("Workspace", "application", "Application", false),
        ("Workspace", "baseTypes", "BaseTypes", false),
        ("BaseTypes", "types", "BaseType", true),
    ] {
        let r = reference(class, name);
        assert!(r.is_containment(), "{class}.{name}");
        assert_eq!(
            (r.target(), r.is_many()),
            (id(target), many),
            "{class}.{name}"
        );
    }
    assert_eq!(model.class(id("BaseType")).super_class(), Some(id("Type")));
    let editor = test_file("../crates/ortelia-service/builtin/design/editor.model.json");
    assert!(
        editor.packages[0]
            .classes
            .iter()
            .all(|class| class.name != "BaseType"),
        "BaseType declared by editor.model.json"
    );

    let path = format!(
        "{}/../ortelia-service/builtin/design/base-types.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("base-types.json");
    let types: Vec<serde_json::Value> = serde_json::from_str(&text).expect("JSON");
    let names: Vec<&str> = types
        .iter()
        .map(|t| t["name"].as_str().expect("name"))
        .collect();
    let known: Vec<&str> = BASE_TYPES.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, known);
}

/// Scenario "Modèle réparti sur deux fichiers".
#[test]
fn model_split_over_two_files() {
    let first = package(
        r#"{ "name": "a", "classes": [ { "name": "Base",
                "attributes": [ { "name": "code", "type": "String" } ] } ] }"#,
    );
    let second = package(
        r#"{ "name": "b", "classes": [ { "name": "Derived", "superClass": "Base",
                "attributes": [ { "name": "size", "type": "Int" } ] } ] }"#,
    );
    let model = Model::compile(&[first, second]).expect("compile");
    let derived = model.class(model.class_id("Derived").expect("Derived"));
    assert_eq!(names(derived), ["code", "size"]);
}
