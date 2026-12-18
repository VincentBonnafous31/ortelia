//! The comparison of a model that describes a file format with the JSON Schema of this format
//! (specification `config-schemas`): the metamodel with `schemas/model.schema.json`, and the
//! model of the configuration with `schemas/app.schema.json`.
//!
//! Each object of the schema has its class, with exactly its keys, inherited ones included, and
//! each enumeration its enum, with the same values. The versioned schemas are read rather than
//! generated: schemars is only built for `xtask`, and `cargo xtask gen-schemas --check` already
//! guarantees that the files match the serde types.

use std::collections::{BTreeSet, HashMap};

use ortelia_model::metamodel::{AttrId, AttrType, ClassId, EnumId, Model};
use ortelia_model::value::OwnedValue;
use serde_json::{Value, json};

/// How the definitions of a schema are named in the model.
pub struct Pairs<'a> {
    /// The full name of the package of the model: each of its concrete classes describes an
    /// object of the schema, and each of its enums an enumeration.
    pub package: &'a str,
    /// The class that describes the whole file.
    pub root: &'a str,
    /// Each object definition of the schema and its class.
    pub objects: &'a [(&'a str, &'a str)],
    /// Each polymorphic definition (a `oneOf` of objects told apart by `_type_`) and the super
    /// class of its kinds. The value of `_type_` is the name of the class of the kind. An enum
    /// has the name of its definition.
    pub families: &'a [(&'a str, &'a str)],
    /// The classes of the package that describe no object of the schema.
    pub not_described: &'a [&'a str],
}

/// What the schema says of the value of a key.
#[derive(Debug, PartialEq)]
enum KeyType<'a> {
    /// `string`, `integer`, `number` or `boolean`.
    Simple(&'a str),
    /// A value of the definition of this name.
    Definition(&'a str),
}

/// The differences between the schema and the model, one sentence each, which names the key and
/// the class; empty when they agree.
pub fn differences(schema: &Value, model: &Model, pairs: &Pairs) -> Vec<String> {
    let mut comparison = Comparison {
        model,
        classes: HashMap::new(),
        enums: HashMap::new(),
        described: BTreeSet::new(),
        found: Vec::new(),
    };
    comparison.compare(schema, pairs);
    comparison.found
}

struct Comparison<'a> {
    model: &'a Model,
    /// The class of each object definition, and the super class of each polymorphic one.
    classes: HashMap<&'a str, ClassId>,
    enums: HashMap<&'a str, EnumId>,
    /// The full names of the classes compared.
    described: BTreeSet<String>,
    found: Vec<String>,
}

impl<'a> Comparison<'a> {
    fn compare(&mut self, schema: &'a Value, pairs: &Pairs<'a>) {
        let definitions = schema["definitions"].as_object().expect("definitions");
        // The class of every definition first: a key designates any of them.
        for &(definition, class) in pairs.objects.iter().chain(pairs.families) {
            assert!(definitions.contains_key(definition), "{definition}");
            match self.model.class_id(class) {
                Some(id) => {
                    self.classes.insert(definition, id);
                }
                None => self.found.push(format!("no class `{class}` in the model")),
            }
        }
        for (name, definition) in definitions {
            if let Some(values) = enumeration(definition) {
                self.enumeration(name, &values);
            }
        }

        let root = self.model.class_id(pairs.root).expect(pairs.root);
        self.object(schema, root);
        let is_family = |name: &str| pairs.families.iter().any(|(family, _)| *family == name);
        for (name, definition) in definitions {
            if enumeration(definition).is_some() {
                continue;
            }
            match self.classes.get(name.as_str()) {
                Some(&family) if is_family(name) => self.family(family, definition),
                Some(&class) => self.object(definition, class),
                None => self.found.push(format!(
                    "definition `{name}` of the schema has no class in the model"
                )),
            }
        }
        self.left_over(pairs);
    }

    /// The enum of the enumeration `name`, of values `values`.
    fn enumeration(&mut self, name: &'a str, values: &BTreeSet<&str>) {
        let Some(id) = self.model.enum_id(name) else {
            self.found.push(format!("no enum `{name}` in the model"));
            return;
        };
        self.enums.insert(name, id);
        let literals = self.model.enum_type(id).literals().iter();
        let literals: BTreeSet<&str> = literals.map(String::as_str).collect();
        for value in values.difference(&literals) {
            self.found.push(format!(
                "value `{value}` of the schema is not a literal of enum `{name}`"
            ));
        }
        for literal in literals.difference(values) {
            self.found.push(format!(
                "literal `{name}.{literal}` is not a value of the schema"
            ));
        }
    }

    /// The kinds of a polymorphic definition, subclasses of `family`.
    fn family(&mut self, family: ClassId, definition: &'a Value) {
        for kind in definition["oneOf"].as_array().expect("oneOf") {
            let name = kind["properties"]["_type_"]["const"]
                .as_str()
                .expect("_type_ of a kind");
            let Some(class) = self.model.class_id(name) else {
                self.found.push(format!("no class `{name}` in the model"));
                continue;
            };
            if !self.model.is_subclass_of(class, family) {
                let family = self.model.class_name(family);
                self.found
                    .push(format!("class `{name}` does not extend `{family}`"));
            }
            self.object(kind, class);
        }
    }

    /// Compares the keys of an object of the schema with the features of its class.
    fn object(&mut self, object: &'a Value, class_id: ClassId) {
        let model = self.model;
        let class = model.class(class_id);
        let class_name = class.name();
        self.described.insert(model.full_name(class_id));
        let properties = object["properties"].as_object().expect("properties");
        let required: Vec<&str> = object["required"]
            .as_array()
            .map(|keys| keys.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        for (key, key_schema) in properties {
            // The kind of an object is its class, not a feature.
            if key == "_type_" {
                continue;
            }
            let is_list = is_list(key_schema);
            let key_type = key_type(key_schema);
            // A list of lower bound 0 may be absent, like an empty one.
            let lower_bound = if let Some(id) = class.attribute(key) {
                let attribute = model.attribute(id);
                if is_list {
                    self.found.push(format!(
                        "key `{key}` is a list, but `{class_name}.{key}` is an attribute"
                    ));
                } else if !self.same_value(&key_type, attribute.attr_type()) {
                    self.found.push(format!(
                        "key `{key}` is of type {key_type:?}, but `{class_name}.{key}` of type \
                         {:?}",
                        attribute.attr_type()
                    ));
                }
                self.default_value(id, key_schema);
                attribute.is_required()
            } else if let Some(id) = class.reference(key) {
                let reference = model.reference(id);
                if is_list != reference.is_many() {
                    let list = if is_list { "a list" } else { "not a list" };
                    self.found.push(format!(
                        "key `{key}` is {list}, unlike reference `{class_name}.{key}`"
                    ));
                }
                // An object contained is of the definition of the target; an object designated is
                // written by its name.
                let target = reference.target();
                let same = match key_type {
                    KeyType::Definition(name) => {
                        reference.is_containment() && self.classes.get(name) == Some(&target)
                    }
                    KeyType::Simple(name) => !reference.is_containment() && name == "string",
                };
                if !same {
                    self.found.push(format!(
                        "key `{key}` is of type {key_type:?}, but reference \
                         `{class_name}.{key}` has the target `{}`",
                        model.class_name(target)
                    ));
                }
                reference.is_required()
            } else {
                self.found.push(format!(
                    "key `{key}` of the schema is not a feature of class `{class_name}`"
                ));
                continue;
            };
            let is_required = required.contains(&key.as_str());
            if is_required != lower_bound {
                let presence = if is_required { "required" } else { "optional" };
                self.found.push(format!(
                    "key `{key}` is {presence}, but `{class_name}.{key}` has a lower bound of {}",
                    u8::from(lower_bound)
                ));
            }
        }
        let attributes = class.attributes().iter().map(|a| a.name());
        let references = class.references().iter().map(|r| r.name());
        for feature in attributes.chain(references) {
            if !properties.contains_key(feature) {
                self.found.push(format!(
                    "feature `{class_name}.{feature}` is not a key of the schema"
                ));
            }
        }
    }

    /// Compares the default value of the attribute `id` with that of its key. A default value
    /// that the schema does not give (`null`: an optional key) is not compared.
    fn default_value(&mut self, id: AttrId, key_schema: &Value) {
        let expected = &key_schema["default"];
        if expected.is_null() {
            return;
        }
        let attribute = self.model.attribute(id);
        let found = match self.model.default_value(id) {
            Some(OwnedValue::Str(text)) => json!(text),
            Some(OwnedValue::Int(number)) => json!(number),
            Some(OwnedValue::Float(number)) => json!(number),
            Some(OwnedValue::Bool(value)) => json!(value),
            Some(OwnedValue::Enum(index)) => match attribute.attr_type() {
                AttrType::Enum(id) => json!(self.model.enum_type(id).literals()[*index as usize]),
                _ => Value::Null,
            },
            _ => Value::Null,
        };
        // `1` and `1.0` are the same number.
        let same = found == *expected || (found.is_f64() && found.as_f64() == expected.as_f64());
        if !same {
            self.found.push(format!(
                "the default value of key `{}` is {expected}, but {found} in the model",
                attribute.name()
            ));
        }
    }

    /// `true` if a key of type `key_type` holds the values of an attribute of type `attr_type`.
    fn same_value(&self, key_type: &KeyType, attr_type: AttrType) -> bool {
        match (key_type, attr_type) {
            (KeyType::Definition(name), AttrType::Enum(id)) => self.enums.get(name) == Some(&id),
            (KeyType::Simple(name), AttrType::String) => *name == "string",
            (KeyType::Simple(name), AttrType::Int) => *name == "integer",
            (KeyType::Simple(name), AttrType::Float) => *name == "number",
            (KeyType::Simple(name), AttrType::Boolean) => *name == "boolean",
            _ => false,
        }
    }

    /// The concrete classes and the enums of the package that describe nothing of the schema.
    fn left_over(&mut self, pairs: &Pairs) {
        // The own name of an element declared directly in the package.
        let in_package = |full_name: &str| {
            let name = full_name.strip_prefix(pairs.package)?.strip_prefix('.')?;
            (!name.contains('.')).then(|| name.to_owned())
        };
        for class in self.model.classes() {
            let full_name = self.model.full_name(class.id());
            if let Some(name) = in_package(&full_name)
                && !class.is_abstract()
                && !self.described.contains(&full_name)
                && !pairs.not_described.contains(&name.as_str())
            {
                self.found
                    .push(format!("class `{name}` describes no object of the schema"));
            }
        }
        for (id, _) in self.model.enums() {
            if let Some(name) = in_package(&self.model.enum_full_name(id))
                && !self.enums.values().any(|&paired| paired == id)
            {
                self.found.push(format!(
                    "enum `{name}` describes no enumeration of the schema"
                ));
            }
        }
    }
}

/// The values of an enumeration: the texts of `enum`, or of a `oneOf` whose branches are each an
/// `enum` or a `const`; `None` for another definition.
fn enumeration(definition: &Value) -> Option<BTreeSet<&str>> {
    let Some(branches) = definition["oneOf"].as_array() else {
        return values(definition);
    };
    let mut all = BTreeSet::new();
    for branch in branches {
        all.extend(values(branch)?);
    }
    Some(all)
}

fn values(schema: &Value) -> Option<BTreeSet<&str>> {
    match (&schema["enum"], &schema["const"]) {
        (Value::Array(values), _) => values.iter().map(Value::as_str).collect(),
        (_, Value::String(value)) => Some(BTreeSet::from([value.as_str()])),
        _ => None,
    }
}

fn is_list(key_schema: &Value) -> bool {
    type_name(key_schema) == Some("array")
}

/// The type of a key, `null` (an optional key) left out: `"string"`, or `["string", "null"]`.
fn type_name(schema: &Value) -> Option<&str> {
    match &schema["type"] {
        Value::String(name) => Some(name),
        Value::Array(names) => names
            .iter()
            .filter_map(Value::as_str)
            .find(|name| *name != "null"),
        _ => None,
    }
}

/// The type of the value of a key, or of the elements of a list. A definition is cited directly,
/// beside `null` (`anyOf`) or beside a default value (`allOf`).
fn key_type(key_schema: &Value) -> KeyType<'_> {
    let schema = if is_list(key_schema) {
        &key_schema["items"]
    } else {
        key_schema
    };
    let cited = [
        &schema["$ref"],
        &schema["anyOf"][0]["$ref"],
        &schema["allOf"][0]["$ref"],
    ];
    if let Some(reference) = cited.into_iter().find_map(Value::as_str) {
        let name = reference.strip_prefix("#/definitions/");
        return KeyType::Definition(name.expect("a definition of the schema"));
    }
    KeyType::Simple(type_name(schema).unwrap_or("any"))
}

/// One difference, which cites each of `cited`.
pub fn assert_one(differences: &[String], cited: &[&str]) {
    assert_eq!(differences.len(), 1, "{differences:#?}");
    for part in cited {
        assert!(differences[0].contains(part), "{part}: {}", differences[0]);
    }
}
