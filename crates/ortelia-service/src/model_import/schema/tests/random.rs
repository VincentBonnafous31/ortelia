//! Schemas at random, each with objects that respect it: the model of a schema of which nothing
//! is left out must read them all.

use fastrand::Rng;
use serde_json::{Map, Value, json};

use super::*;

/// The keys: few, so that they meet.
const KEYS: [&str; 5] = ["a", "b", "c", "d", "e"];
const DEFINITIONS: usize = 8;
const MAX_DEPTH: usize = 6;
/// The only date in the files.
const DATE: &str = "2026-12-28";

fn reference(definition: usize) -> Value {
    json!({ "$ref": format!("#/definitions/D{definition}") })
}

/// Objects that `_type_` tells apart, with names that several places share.
fn told_schema(random: &mut Rng, depth: usize) -> Value {
    let mut names = ["U0", "U1", "U2"];
    random.shuffle(&mut names);
    let alternatives = names[..random.usize(1..4)].iter().map(|name| {
        let mut object = object_schema(random, depth + 1);
        object["properties"]["_type_"] = json!({ "const": name });
        let required = object["required"].as_array_mut().expect("a list");
        required.push(json!("_type_"));
        object
    });
    let alternatives: Vec<Value> = alternatives.collect();
    json!({ "oneOf": alternatives })
}

/// The schema of a value.
fn value_schema(random: &mut Rng, depth: usize) -> Value {
    let any = random.usize(0..DEFINITIONS);
    let mut schema = match random.usize(0..17) {
        0 => json!({ "type": "string" }),
        1 => json!({ "type": "integer", "minimum": 0, "exclusiveMaximum": 3 }),
        2 => json!({ "type": "number" }),
        3 => json!({ "type": "boolean" }),
        4 => json!({ "type": "string", "maxLength": 2 }),
        5 => json!({ "enum": ["x", "y-z", "y_z"] }),
        6 => json!({ "type": "string", "format": "date" }),
        7 => json!({ "type": ["integer", "null"] }),
        8 => json!({ "anyOf": [reference(any), { "type": "null" }] }),
        9 | 10 => json!({ "type": "array", "items": reference(any), "minItems": random.u8(0..2) }),
        11 if depth < 2 => json!({ "type": "array", "items": object_schema(random, depth + 1) }),
        12 if depth < 2 => object_schema(random, depth + 1),
        13 if depth < 2 => told_schema(random, depth),
        14 => {
            let items = [
                json!({ "type": "string" }),
                json!({ "type": "integer" }),
                json!({ "type": "number" }),
                json!({ "type": "string", "maxLength": 2 }),
                json!({ "enum": ["x", "y-z", "y_z"] }),
            ];
            json!({ "type": "array", "items": items[random.usize(0..items.len())],
                "minItems": random.u8(0..2), "maxItems": random.u8(1..4),
                "uniqueItems": random.bool() })
        }
        _ => reference(any),
    };
    if random.u8(0..4) == 0 {
        // The model must accept those that it keeps.
        let defaults = [
            json!(1),
            json!(7),
            json!(1.5),
            json!(true),
            json!("ab"),
            json!("abc"),
            json!("y-z"),
            json!(DATE),
            json!(format!("{DATE}T10:00:00")),
        ];
        schema["default"] = defaults[random.usize(0..defaults.len())].clone();
    }
    if random.u8(0..6) == 0 {
        schema = json!({ "allOf": [schema], "title": "Titre" });
    }
    schema
}

fn object_schema(random: &mut Rng, depth: usize) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for key in KEYS {
        if random.bool() {
            properties.insert(key.to_owned(), value_schema(random, depth));
        }
        if random.u8(0..4) == 0 && properties.contains_key(key) {
            required.push(key);
        }
    }
    json!({ "type": "object", "properties": properties, "required": required })
}

/// The schema of an object, of which some keys may be described only on a condition.
fn conditional_schema(random: &mut Rng, depth: usize) -> Value {
    let mut object = object_schema(random, depth);
    if random.u8(0..4) == 0 {
        object["if"] = json!({ "required": [KEYS[random.usize(0..KEYS.len())]] });
        for branch in ["then", "else"] {
            if random.u8(0..3) > 0 {
                object[branch] = object_schema(random, depth + 1);
            }
        }
    }
    object
}

/// A definition extends, or has for alternatives, only those that follow it, but holds any.
fn definition(random: &mut Rng, index: usize) -> Value {
    let mut object = conditional_schema(random, 0);
    if index % 2 == 1 {
        // Named by `_type_`, as an alternative.
        object["properties"]["_type_"] = json!({ "const": format!("T{index}") });
        let required = object["required"].as_array_mut().expect("a list");
        required.push(json!("_type_"));
    }
    match random.usize(0..6) {
        0 | 1 if index + 1 < DEFINITIONS => {
            let above = random.usize(index + 1..DEFINITIONS);
            for key in KEYS {
                // Without its type, if the definition above gives it.
                if random.u8(0..6) == 0 {
                    object["properties"][key] = json!({ "maxLength": 2 });
                }
            }
            if random.u8(0..3) == 0 {
                let other = random.usize(index + 1..DEFINITIONS);
                json!({ "allOf": [reference(above), reference(other), object] })
            } else {
                json!({ "allOf": [reference(above), object] })
            }
        }
        2 | 3 if index.is_multiple_of(2) => {
            let mut alternatives: Vec<usize> = (index + 1..DEFINITIONS).step_by(2).collect();
            random.shuffle(&mut alternatives);
            alternatives.truncate(random.usize(1..4));
            let alternatives: Vec<Value> = alternatives.into_iter().map(reference).collect();
            if random.bool() {
                object["oneOf"] = json!(alternatives);
                object
            } else {
                json!({ "oneOf": alternatives })
            }
        }
        4 if index.is_multiple_of(2) => {
            let alternatives = [object, conditional_schema(random, 1)];
            json!({ "anyOf": alternatives })
        }
        _ => object,
    }
}

fn target<'s>(root: &'s Value, schema: &'s Value) -> Option<&'s Value> {
    let reference = schema.get("$ref")?.as_str()?;
    root.pointer(reference.trim_start_matches('#'))
}

/// A value for `schema`, which may not respect it: the keys of all that describes it.
fn value(random: &mut Rng, root: &Value, schema: &Value, depth: usize) -> Value {
    if let Some(target) = target(root, schema) {
        return value(random, root, target, depth);
    }
    let mut merged = Value::Null;
    let mut merge = |new: Value| match (&mut merged, new) {
        (Value::Object(all), Value::Object(new)) => {
            for (key, value) in new {
                all.entry(key).or_insert(value);
            }
        }
        (all, new) => *all = new,
    };
    for member in schema["allOf"].as_array().into_iter().flatten() {
        merge(value(random, root, member, depth));
    }
    for keyword in ["oneOf", "anyOf"] {
        if let Some(alternative) = schema[keyword]
            .as_array()
            .and_then(|all| random.choice(all))
        {
            merge(value(random, root, alternative, depth));
        }
    }
    if let Some(branch) = schema.get(if random.bool() { "then" } else { "else" }) {
        merge(value(random, root, branch, depth));
    }
    let own = if let Some(values) = schema["enum"].as_array() {
        random.choice(values).cloned().unwrap_or_default()
    } else if let Some(value) = schema.get("const") {
        value.clone()
    } else {
        let name = match &schema["type"] {
            Value::Array(names) => random.choice(names).and_then(Value::as_str),
            name => name.as_str(),
        };
        match name {
            Some("string") if schema.get("format").is_some() => json!(DATE),
            Some("string") => json!(["", "u", "uvw"][random.usize(0..3)]),
            Some("integer") => json!(random.i32(-1..4)),
            Some("number") => json!(f64::from(random.i32(-3..4)) / 2.0),
            Some("boolean") => json!(random.bool()),
            Some("array") => {
                let count = if depth < MAX_DEPTH {
                    random.usize(0..3)
                } else {
                    0
                };
                let items = (0..count).map(|_| value(random, root, &schema["items"], depth + 1));
                items.collect()
            }
            Some("object") => {
                let mut object = Map::new();
                let properties = schema["properties"].as_object().into_iter().flatten();
                for (key, property) in properties {
                    let is_required = schema["required"]
                        .as_array()
                        .is_some_and(|required| required.iter().any(|name| name == key));
                    if is_required || depth < MAX_DEPTH && random.bool() {
                        if depth > 2 * MAX_DEPTH {
                            // An object that must hold itself: no file respects it.
                            continue;
                        }
                        let value = value(random, root, property, depth + 1);
                        object.insert(key.clone(), value);
                    }
                }
                Value::Object(object)
            }
            _ => return merged,
        }
    };
    merge(own);
    merged
}

/// `true` if `value` respects `schema`.
fn respects(root: &Value, value: &Value, schema: &Value) -> bool {
    if let Some(target) = target(root, schema) {
        return respects(root, value, target);
    }
    let is_type = |name: &Value| match name.as_str() {
        Some("null") => value.is_null(),
        Some("boolean") => value.is_boolean(),
        Some("integer") => value.is_i64() || value.is_u64(),
        Some("number") => value.is_number(),
        Some("string") => value.is_string(),
        Some("array") => value.is_array(),
        _ => value.is_object(),
    };
    let list = |keyword: &str| schema[keyword].as_array();
    let number = |keyword: &str| schema[keyword].as_f64();
    let length = value.as_str().map(|text| text.chars().count() as f64);
    let count = value.as_array().map(|items| items.len() as f64);
    // An object follows an alternative that describes all the keys that the others describe.
    let has_key = |s: &Value, key: &str| s["properties"].get(key).is_some();
    let describes = |s: &Value, key: &str| {
        let s = target(root, s).unwrap_or(s);
        s.get("properties").is_none() || [s, &s["then"], &s["else"]].iter().any(|s| has_key(s, key))
    };
    let keys = || value.as_object().into_iter().flatten().map(|(key, _)| key);
    let is_whole = |s: &Value, all: &[Value]| {
        keys().all(|key| describes(s, key) || !all.iter().any(|other| describes(other, key)))
    };
    // As for a condition.
    let follows_branch = || {
        let Some(condition) = schema.get("if") else {
            return true;
        };
        let branches = [&schema["then"], &schema["else"]];
        let branch = branches[usize::from(!respects(root, value, condition))];
        (branch.is_null() || respects(root, value, branch))
            && keys().all(|key| {
                has_key(schema, key)
                    || has_key(branch, key)
                    || !branches.iter().any(|other| has_key(other, key))
            })
    };
    let one_of = |keyword| {
        let all = list(keyword);
        all.is_none_or(|all| {
            all.iter()
                .any(|s| is_whole(s, all) && respects(root, value, s))
        })
    };
    (match &schema["type"] {
        Value::Null => true,
        Value::Array(names) => names.iter().any(is_type),
        name => is_type(name),
    }) && list("enum").is_none_or(|values| values.contains(value))
        && schema.get("const").is_none_or(|only| only == value)
        && list("allOf").is_none_or(|all| all.iter().all(|s| respects(root, value, s)))
        && (schema.get("format").is_none() || value == DATE)
        && one_of("oneOf")
        && one_of("anyOf")
        && follows_branch()
        && value
            .as_f64()
            .zip(number("minimum"))
            .is_none_or(|(n, min)| n >= min)
        && value
            .as_f64()
            .zip(number("exclusiveMaximum"))
            .is_none_or(|(n, max)| n < max)
        && length
            .zip(number("maxLength"))
            .is_none_or(|(length, max)| length <= max)
        && count
            .zip(number("minItems"))
            .is_none_or(|(count, min)| count >= min)
        && count
            .zip(number("maxItems"))
            .is_none_or(|(count, max)| count <= max)
        && (schema["uniqueItems"] != true || are_different(value))
        && value.as_array().is_none_or(|items| {
            let item = schema.get("items");
            item.is_none_or(|item| items.iter().all(|value| respects(root, value, item)))
        })
        && value.as_object().is_none_or(|object| {
            let has = |name: &Value| name.as_str().is_some_and(|name| object.contains_key(name));
            list("required").is_none_or(|names| names.iter().all(has))
                && object.iter().all(|(key, value)| {
                    let property = schema["properties"].get(key);
                    property.is_none_or(|property| respects(root, value, property))
                })
        })
}

/// `true` if the elements of a list are all different: 1 and 1.0 are the same number.
fn are_different(list: &Value) -> bool {
    let items = list.as_array().into_iter().flatten();
    let keys = items.map(|item| {
        item.as_f64()
            .map_or(item.to_string(), |number| number.to_string())
    });
    let mut keys: Vec<String> = keys.collect();
    let count = keys.len();
    keys.sort_unstable();
    keys.dedup();
    keys.len() == count
}

#[test]
fn models_read_the_files_that_respect_the_schema() {
    let mut whole = 0;
    let mut read = 0;
    for seed in 0..600 {
        let mut random = Rng::with_seed(seed);
        let mut schema = object_schema(&mut random, 0);
        schema["$schema"] = json!("http://json-schema.org/draft-07/schema#");
        // An object without property would be no root.
        schema["properties"]["nom"] = json!({ "type": "string" });
        for index in 0..DEFINITIONS {
            schema["definitions"][format!("D{index}")] = definition(&mut random, index);
        }
        let imported = import(&schema.to_string());
        if !imported.dropped.is_empty() {
            continue;
        }
        whole += 1;
        let model = compile(&imported);
        for _ in 0..8 {
            let file = value(&mut random, &schema, &schema, 0);
            if respects(&schema, &file, &schema) {
                read += 1;
                let result = std::panic::catch_unwind(|| {
                    reads_with(&model, &imported, &file.to_string());
                });
                assert!(
                    result.is_ok(),
                    "seed {seed}: {schema}\n{file}\n{:#?}",
                    imported.draft()
                );
            }
        }
    }
    assert!(
        whole > 200 && read > 1000,
        "{whole} models read {read} files"
    );
}
