//! Guard of the metamodel (specification `config-schemas`, requirement "Métamodèle conforme au
//! schéma des fichiers de modèle"): the metamodel described with itself
//! (`crates/ortelia-model/builtin/metamodel.model.json`) must accept exactly the keys of the model file
//! format, as described by its generated JSON Schema (`schemas/model.schema.json`). The classes
//! that describe no key of the format, `BaseType` in the metamodel and those of the editor
//! (`editor.model.json`), are paired with no definition of the schema: they are not compared.
//!
//! The versioned schema is read rather than generated: schemars is only built for `xtask`, and
//! `cargo xtask gen-schemas --check` already guarantees that the file matches the serde types.

mod common;

use common::{example_file, metamodel_model, repository_file};
use ortelia_model::metamodel::Model;
use serde_json::Value;

/// Each object definition of the schema and the class of the metamodel that describes it. `None`
/// is the root of the schema (the whole file). The kinds of conditions, written inside the
/// definition `ConditionDef`, are paired by their `_type_` (see [`condition_kinds`]).
const PAIRS: [(Option<&str>, &str); 12] = [
    (None, "Model"),
    (Some("ImportDef"), "Import"),
    (Some("PackageDef"), "Package"),
    (Some("ClassDef"), "Class"),
    (Some("AttributeDef"), "Attribute"),
    (Some("ReferenceDef"), "Reference"),
    (Some("DataTypeDef"), "DataType"),
    (Some("EnumDef"), "Enum"),
    (Some("LiteralDef"), "EnumLiteral"),
    (Some("ConstraintDef"), "Constraint"),
    (Some("AmongDef"), "Among"),
    (Some("InValueDef"), "InValue"),
];

/// The class that every kind of condition extends.
const CONDITION: &str = "Condition";

/// The kinds of conditions of the schema: each object of the `oneOf` of `ConditionDef`, and
/// the value of its key `_type_`, which is also the name of its class in the metamodel.
fn condition_kinds(schema: &Value) -> Vec<(String, &Value)> {
    schema["definitions"]["ConditionDef"]["oneOf"]
        .as_array()
        .expect("oneOf of ConditionDef")
        .iter()
        .map(|kind| {
            let name = kind["properties"]["_type_"]["const"]
                .as_str()
                .or_else(|| kind["properties"]["_type_"]["enum"][0].as_str())
                .expect("_type_ of a condition");
            (name.to_owned(), kind)
        })
        .collect()
}

fn repository_schema() -> Value {
    serde_json::from_str(&repository_file("schemas/model.schema.json")).expect("JSON")
}

/// Whether the schema of a key is a list: `"type": "array"`, or `["array", "null"]`.
fn is_array(key_schema: &Value) -> bool {
    match &key_schema["type"] {
        Value::String(name) => name == "array",
        Value::Array(names) => names.iter().any(|name| name == "array"),
        _ => false,
    }
}

/// The differences between the schema of the model files and the metamodel, one sentence each,
/// which names the key and the class; empty when they agree.
fn differences(schema: &Value, model: &Model) -> Vec<String> {
    let mut found = Vec::new();
    let definitions = schema["definitions"].as_object().expect("definitions");
    // A new object definition of the format must be paired with a class. The other definitions
    // describe values (the enum `Severity`), not objects.
    for (name, definition) in definitions {
        let paired = PAIRS.iter().any(|(pair, _)| *pair == Some(name.as_str()));
        if definition["type"] == "object" && !paired {
            found.push(format!(
                "definition `{name}` of the schema has no class in the metamodel"
            ));
        }
    }
    let mut compared: Vec<(&Value, String)> = PAIRS
        .iter()
        .map(|(definition, class_name)| {
            let object = match definition {
                None => schema,
                Some(name) => &definitions[*name],
            };
            (object, (*class_name).to_owned())
        })
        .collect();
    for (kind, object) in condition_kinds(schema) {
        match model.class_id(&kind) {
            Some(id) if model.is_subclass_of(id, model.class_id(CONDITION).expect(CONDITION)) => {}
            Some(_) => found.push(format!("class `{kind}` does not extend `{CONDITION}`")),
            None => {}
        }
        compared.push((object, kind));
    }
    for (object, class_name) in &compared {
        let class_name = class_name.as_str();
        let Some(class_id) = model.class_id(class_name) else {
            found.push(format!("no class `{class_name}` in the metamodel"));
            continue;
        };
        let class = model.class(class_id);
        let properties = object["properties"].as_object().expect("properties");
        let required: Vec<&str> = object["required"]
            .as_array()
            .map(|keys| keys.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        for (key, key_schema) in properties {
            // The kind of a condition is its class, not a feature.
            if key == "_type_" {
                continue;
            }
            let is_required = required.contains(&key.as_str());
            let is_list = is_array(key_schema);
            if let Some(id) = class.attribute(key) {
                if is_list {
                    found.push(format!(
                        "key `{key}` is a list, but `{class_name}.{key}` is an attribute"
                    ));
                }
                let lower_bound = if model.attribute(id).is_required() {
                    1
                } else {
                    0
                };
                if is_required != (lower_bound == 1) {
                    let presence = if is_required { "required" } else { "optional" };
                    found.push(format!(
                        "key `{key}` is {presence}, but `{class_name}.{key}` has a lower bound \
                         of {lower_bound}"
                    ));
                }
            } else if let Some(id) = class.reference(key) {
                let is_many = model.reference(id).is_many();
                if is_list != is_many {
                    let list = if is_list { "a list" } else { "not a list" };
                    let kind = if is_many { "multiple" } else { "single" };
                    found.push(format!(
                        "key `{key}` is {list}, but reference `{class_name}.{key}` is {kind}"
                    ));
                }
                // A reference is required as an attribute is, by its lower bound: a list of lower
                // bound 0 may be absent, like an empty one; the condition of a constraint, or the
                // conditions of an `And`, may not.
                let must_be_required = model.reference(id).is_required();
                if is_required != must_be_required {
                    let (presence, other) = if is_required {
                        ("required", "not")
                    } else {
                        ("optional", "required")
                    };
                    found.push(format!(
                        "key `{key}` is {presence}, but reference `{class_name}.{key}` is {other}"
                    ));
                }
            } else {
                found.push(format!(
                    "key `{key}` of the schema is not a feature of class `{class_name}`"
                ));
            }
        }
        let features = class
            .attributes()
            .iter()
            .map(|a| a.name())
            .chain(class.references().iter().map(|r| r.name()));
        for feature in features {
            if !properties.contains_key(feature) {
                found.push(format!(
                    "feature `{class_name}.{feature}` is not a key of the schema"
                ));
            }
        }
    }
    found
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
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert!(
        differences[0].contains("`description`") && differences[0].contains("`Class`"),
        "{}",
        differences[0]
    );
}

/// Scenario "Clé obligatoire facultative dans le métamodèle", seen from the metamodel: the key
/// `name` of a package is required by the schema, and optional in a modified metamodel.
#[test]
fn required_key_optional_in_the_metamodel() {
    let mut file = example_file("../crates/ortelia-model/builtin/metamodel.model.json");
    let package = file.packages[0]
        .classes
        .iter_mut()
        .find(|class| class.name == "Package")
        .expect("Package");
    package.attributes[0].lower_bound = 0;
    let model = Model::compile(&[file]).expect("compile");
    let differences = differences(&repository_schema(), &model);
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert!(
        differences[0].contains("`name`") && differences[0].contains("Package"),
        "{}",
        differences[0]
    );
}

/// Scenario "Référence non contenante obligatoire".
#[test]
fn required_reference_optional_in_the_metamodel() {
    let mut file = example_file("../crates/ortelia-model/builtin/metamodel.model.json");
    let attribute = file.packages[0]
        .classes
        .iter_mut()
        .find(|class| class.name == "Attribute")
        .expect("Attribute");
    attribute.references[0].lower_bound = 0;
    let model = Model::compile(&[file]).expect("compile");
    let differences = differences(&repository_schema(), &model);
    assert_eq!(differences.len(), 1, "{differences:#?}");
    assert!(
        differences[0].contains("`type`") && differences[0].contains("Attribute"),
        "{}",
        differences[0]
    );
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
