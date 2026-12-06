//! The descriptions of the attributes of a class (`features` of a presentation), in the manner
//! of the property descriptors of EMF.Edit: whether the field of an attribute can be edited, and
//! the stored values shown by a text (`-1` shown `*`).
//!
//! A value is written in the form of the data files and read by
//! [`parse_canonical`](ortelia_model::value::parse_canonical), the reading of the builder: one
//! definition of the canonical form.

use ortelia_model::document::{OwnedValue, same_value};
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model};
use ortelia_model::value::{Value, is_whole_microsecond, parse_canonical};

use crate::app::{ConfigError, FeatureDef};
use crate::labels::Labels;

/// The description of an attribute, checked.
// `PartialEq` without `Eq`: a value may be an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedFeature {
    pub attr: AttrId,
    /// `false`: the field of the attribute is disabled in every form of the class.
    pub editable: bool,
    /// The values shown by a text: the value, and the key of its text. Each value once.
    pub values: Vec<(OwnedValue, String)>,
}

/// A text of a value as the reading of a typed text compares it: without the spaces around it,
/// and in lower case. Shared with the presentation layer, which reads a typed text in the same
/// way.
pub fn folded_value_text(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Checks the descriptions of the attributes of `class`: each an attribute of the class,
/// described once; values only for an integer, a decimal, a date or a date-time, each readable
/// and cited once, with distinct texts in each language. Every error is reported; an entry with
/// an error is left out.
pub(crate) fn check_features(
    model: &Model,
    class: ClassId,
    defs: &[FeatureDef],
    languages: &[String],
    labels: &Labels,
    errors: &mut Vec<ConfigError>,
) -> Vec<CheckedFeature> {
    let class_name = || model.class(class).name().to_owned();
    let mut features = Vec::new();
    // The attributes met so far, with or without error, to report a second entry once.
    let mut described: Vec<AttrId> = Vec::new();
    for def in defs {
        let path = || def.path.clone();
        let Some(attr) = model.class(class).attribute(&def.path) else {
            let reference = model.class(class).reference(&def.path);
            if reference.is_some() {
                errors.push(ConfigError::FeatureReference {
                    class: class_name(),
                    path: path(),
                });
                continue;
            }
            errors.push(ConfigError::UnknownFeature {
                class: class_name(),
                path: path(),
            });
            continue;
        };
        if described.contains(&attr) {
            errors.push(ConfigError::DuplicateFeature {
                class: class_name(),
                path: path(),
            });
            continue;
        }
        described.push(attr);
        let error_count = errors.len();
        let attr_type = model.attribute(attr).attr_type();
        let accepts_values = is_ordered(attr_type);
        if !def.values.is_empty() && !accepts_values {
            errors.push(ConfigError::FeatureValuesType {
                class: class_name(),
                path: path(),
            });
            continue;
        }
        let mut values: Vec<(OwnedValue, String)> = Vec::new();
        for value_def in &def.values {
            let value = parse_storable(model, attr_type, &value_def.value);
            let Some(value) = value else {
                errors.push(ConfigError::InvalidFeatureValue {
                    class: class_name(),
                    path: path(),
                    value: value_def.value.clone(),
                });
                continue;
            };
            if values
                .iter()
                .any(|(v, _)| same_value(&v.as_value(), &value))
            {
                errors.push(ConfigError::DuplicateFeatureValue {
                    class: class_name(),
                    path: path(),
                    value: value_def.value.clone(),
                });
                continue;
            }
            values.push((OwnedValue::from(value), value_def.label.clone()));
        }
        // In each language, two values with the same text would make typing it ambiguous. A
        // text missing in a language is shown `#key#` there (the form of `LabelLookup::key` in
        // ortelia-presentation, which this layer cannot call): two values that cite the same
        // missing key have the same text too.
        for lang in languages {
            let mut texts: Vec<String> = Vec::new();
            for (_, key) in &values {
                let text = match labels.text(lang, key) {
                    Some(text) => folded_value_text(text),
                    None => folded_value_text(&format!("#{key}#")),
                };
                if texts.contains(&text) {
                    errors.push(ConfigError::DuplicateValueText {
                        class: class_name(),
                        path: path(),
                        lang: lang.clone(),
                    });
                    break;
                }
                texts.push(text);
            }
        }
        if errors.len() == error_count {
            features.push(CheckedFeature {
                attr,
                editable: def.editable.unwrap_or(true),
                values,
            });
        }
    }
    features
}

/// `true` for the types whose values are ordered: numbers and dates. Their values can be
/// described by a text, and compared by an order in a condition.
pub(crate) fn is_ordered(attr_type: AttrType) -> bool {
    matches!(
        attr_type,
        AttrType::Int | AttrType::Float | AttrType::Date | AttrType::DateTime
    )
}

/// The value of type `attr_type` written `text` in the form of the data files, if a stored
/// value can equal it: a float that is not finite, or a date-time finer than the microsecond,
/// cannot be held by a data file, and is refused.
pub(crate) fn parse_storable<'a>(
    model: &Model,
    attr_type: AttrType,
    text: &'a str,
) -> Option<Value<'a>> {
    parse_canonical(model, attr_type, text).filter(|value| match value {
        Value::Float(f) => f.is_finite(),
        Value::DateTime(instant) => is_whole_microsecond(*instant),
        _ => true,
    })
}
