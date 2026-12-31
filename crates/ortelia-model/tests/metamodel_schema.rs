//! Guard of the metamodel (specification `config-schemas`, requirement "Métamodèle conforme au
//! schéma des fichiers de modèle"): the metamodel described with itself
//! (`crates/ortelia-model/builtin/metamodel.model.json`) must accept exactly the keys of the model
//! file format, as described by its generated JSON Schema (`schemas/model.schema.json`). The
//! comparison is that of `common::schema`.

mod common;

use common::schema::{self, Pairs, assert_one};
use common::{metamodel_model, repository_file, test_model_file};
use ortelia_model::metamodel::Model;
use ortelia_model::metamodel::file::ClassDef;
use serde_json::Value;

/// The definitions of the schema and the classes of the metamodel that describe them.
const PAIRS: Pairs = Pairs {
    package: "ortelia",
    root: "Model",
    objects: &[
        ("ImportDef", "Import"),
        ("PackageDef", "Package"),
        ("ClassDef", "Class"),
        ("AttributeDef", "Attribute"),
        ("UnitFromDef", "UnitFrom"),
        ("ReferenceDef", "Reference"),
        ("DataTypeDef", "DataType"),
        ("EnumDef", "Enum"),
        ("LiteralDef", "EnumLiteral"),
        ("ConstraintDef", "Constraint"),
        ("AmongDef", "Among"),
        ("InValueDef", "InValue"),
    ],
    families: &[("ConditionDef", "Condition")],
    // A predefined type, that a data type designates: no file declares one.
    not_described: &["BaseType"],
};

fn repository_schema() -> Value {
    serde_json::from_str(&repository_file("schemas/model.schema.json")).expect("JSON")
}

fn differences(schema: &Value, model: &Model) -> Vec<String> {
    schema::differences(schema, model, &PAIRS)
}

/// The metamodel whose class `name` is altered by `change`.
fn metamodel_with(name: &str, change: impl Fn(&mut ClassDef)) -> Model {
    let mut file = test_model_file("../crates/ortelia-model/builtin/metamodel.model.json");
    let mut classes = file.packages[0].classes.iter_mut();
    change(classes.find(|class| class.name == name).expect(name));
    Model::compile(&[file]).expect("compile")
}

/// Scenario "Métamodèle et schéma en accord".
#[test]
fn metamodel_agrees_with_the_schema() {
    let differences = differences(&repository_schema(), &metamodel_model());
    assert!(differences.is_empty(), "{differences:#?}");
}

/// Scenario "Clé ajoutée au format sans le métamodèle".
#[test]
fn key_added_to_the_format_only() {
    let mut schema = repository_schema();
    schema["definitions"]["ClassDef"]["properties"]["description"] =
        serde_json::json!({ "type": ["string", "null"] });
    let differences = differences(&schema, &metamodel_model());
    assert_one(&differences, &["`description`", "`Class`"]);
}

/// Scenario "Clé obligatoire facultative dans le métamodèle", seen from the metamodel: the key
/// `name` of a package is required by the schema, and optional in a modified metamodel.
#[test]
fn required_key_optional_in_the_metamodel() {
    let model = metamodel_with("Package", |class| class.attributes[0].lower_bound = 0);
    let differences = differences(&repository_schema(), &model);
    assert_one(&differences, &["`name`", "Package"]);
}

/// Scenario "Référence non contenante obligatoire".
#[test]
fn required_reference_optional_in_the_metamodel() {
    let model = metamodel_with("Attribute", |class| class.references[0].lower_bound = 0);
    let differences = differences(&repository_schema(), &model);
    assert_one(&differences, &["`type`", "Attribute"]);
}

/// A key that becomes a list, a feature missing from the schema, and a new object definition
/// are reported too.
#[test]
fn other_differences_are_reported() {
    let mut schema = repository_schema();
    schema["definitions"]["EnumLiteral2"] = serde_json::json!({ "type": "object" });
    schema["definitions"]["ConstraintDef"]["properties"]["message"] =
        serde_json::json!({ "type": "array" });
    let unit = schema["definitions"]["AttributeDef"]["properties"]
        .as_object_mut()
        .expect("properties")
        .remove("unit");
    assert!(unit.is_some());
    let differences = differences(&schema, &metamodel_model());
    assert_eq!(differences.len(), 3, "{differences:#?}");
    let all = differences.join("\n");
    for part in ["`EnumLiteral2`", "`message`", "`Attribute.unit`"] {
        assert!(all.contains(part), "{part}: {all}");
    }
}
