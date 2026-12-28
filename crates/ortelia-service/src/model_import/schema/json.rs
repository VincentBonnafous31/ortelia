//! A JSON text kept whole, the keys of its objects in the order of the file.
//!
//! `serde_json::Value` sorts them, unless its feature `preserve_order` is on: `schemars` turns it
//! on for `xtask` only, so the order of the properties would depend on the way of compiling.

use std::fmt;

use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Number;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Json {
    Null,
    Bool(bool),
    Number(Number),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The value of `key`, if this is an object that has it: the last one if the key is repeated,
    /// as JSON readers do.
    pub(super) fn get(&self, key: &str) -> Option<&Json> {
        self.entry(key).map(|(_, value)| value)
    }

    /// [`Json::get`], with the key as this object holds it.
    pub(super) fn entry(&self, key: &str) -> Option<&(String, Json)> {
        let mut entries = self.entries().iter().rev();
        entries.find(|(known, _)| known == key)
    }

    /// The elements of the list `key`; none without it.
    pub(super) fn items_of(&self, key: &str) -> &[Json] {
        self.get(key).map(Json::items).unwrap_or_default()
    }

    /// The keys and the values of the object `key`; none without it.
    pub(super) fn entries_of(&self, key: &str) -> &[(String, Json)] {
        self.get(key).map(Json::entries).unwrap_or_default()
    }

    /// The keys and the values of an object; none for another value.
    pub(super) fn entries(&self) -> &[(String, Json)] {
        match self {
            Json::Object(entries) => entries,
            _ => &[],
        }
    }

    /// The elements of a list; none for another value.
    pub(super) fn items(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }

    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    pub(super) fn number(&self) -> Option<f64> {
        match self {
            Json::Number(number) => number.as_f64(),
            _ => None,
        }
    }

    pub(super) fn is_true(&self) -> bool {
        matches!(self, Json::Bool(true))
    }

    pub(super) fn is_object(&self) -> bool {
        matches!(self, Json::Object(_))
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Json, D::Error> {
        deserializer.deserialize_any(JsonVisitor)
    }
}

struct JsonVisitor;

impl<'de> Visitor<'de> for JsonVisitor {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Json, E> {
        Ok(Json::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Json, E> {
        Ok(Json::Number(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Json, E> {
        Ok(Json::Number(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Json, E> {
        Ok(Number::from_f64(value).map_or(Json::Null, Json::Number))
    }

    fn visit_str<E>(self, text: &str) -> Result<Json, E> {
        Ok(Json::Text(text.to_owned()))
    }

    fn visit_string<E>(self, text: String) -> Result<Json, E> {
        Ok(Json::Text(text))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Json::List(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry()? {
            entries.push(entry);
        }
        Ok(Json::Object(entries))
    }
}

/// `true` if `text` is a JSON Schema: its root says so (`$schema`), or, without this key,
/// describes an object. `false` for a text that is not JSON: the reading of the data tells the
/// error.
pub(in crate::model_import) fn is_schema(text: &[u8]) -> bool {
    serde_json::from_slice::<Look>(text).is_ok_and(|look| match look.schema {
        Some(schema) => schema.contains("json-schema.org"),
        None => look.is_object && look.has_properties,
    })
}

/// What the root of a file shows of a schema.
#[derive(Default)]
struct Look {
    /// The value of `$schema`: empty if it is not a text.
    schema: Option<String>,
    /// `"type": "object"`.
    is_object: bool,
    /// `properties` holds an object.
    has_properties: bool,
}

impl<'de> Deserialize<'de> for Look {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Look, D::Error> {
        deserializer.deserialize_map(LookVisitor)
    }
}

struct LookVisitor;

impl<'de> Visitor<'de> for LookVisitor {
    type Value = Look;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Look, A::Error> {
        let mut look = Look::default();
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "$schema" => {
                    let value: Json = map.next_value()?;
                    look.schema = Some(value.text().unwrap_or_default().to_owned());
                }
                "type" => look.is_object = map.next_value::<Json>()?.text() == Some("object"),
                "properties" => look.has_properties = map.next_value::<Json>()?.is_object(),
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(look)
    }
}
