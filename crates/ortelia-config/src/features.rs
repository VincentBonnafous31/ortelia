//! The descriptions of the properties of a class (`features` of a presentation), in the manner
//! of the property descriptors of EMF.Edit: whether the field of an attribute can be edited, the
//! stored values shown by a text (`-1` shown `*`), and the chooser whose dialog gives the value
//! of the field. A reference is described only by its chooser.
//!
//! A value is written in the form of the data files and read by
//! [`parse_canonical`](ortelia_model::value::parse_canonical), the reading of the builder: one
//! definition of the canonical form.

use ortelia_model::document::{OwnedValue, same_value};
use ortelia_model::metamodel::{ClassId, Model};
use ortelia_model::validation::Feature;
use ortelia_model::value::{is_ordered, parse_storable};

use crate::app::{ConfigError, FeatureDef};
use crate::chooser::{ChooserId, Choosers, fits};
use crate::labels::Labels;

/// The description of a property, checked.
// `PartialEq` without `Eq`: a value may be an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedFeature {
    /// The property described: an attribute, or a reference.
    pub feature: Feature,
    /// `false`: the field of the attribute is disabled in every form of the class. Always
    /// `true` for a reference.
    pub editable: bool,
    /// The values shown by a text: the value, and the key of its text. Each value once; none
    /// for a reference.
    pub values: Vec<(OwnedValue, String)>,
    /// The chooser whose dialog the button of the field opens.
    pub chooser: Option<ChooserId>,
}

/// A text of a value as the reading of a typed text compares it: without the spaces around it,
/// and in lower case. Shared with the presentation layer, which reads a typed text in the same
/// way.
pub fn folded_value_text(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Checks the descriptions of the properties of `class`: each an attribute of the class, or a
/// reference described only by its chooser, described once; values only for an integer, a
/// decimal, a date or a date-time, each readable and cited once, with distinct texts in each
/// language; a chooser declared, whose answer fits the property. Every error is reported; an
/// entry with an error is left out.
pub(crate) fn check_features(
    model: &Model,
    class: ClassId,
    defs: &[FeatureDef],
    languages: &[String],
    labels: &Labels,
    choosers: &Choosers,
    errors: &mut Vec<ConfigError>,
) -> Vec<CheckedFeature> {
    let class_name = || model.class(class).name().to_owned();
    let mut features = Vec::new();
    // The properties met so far, with or without error, to report a second entry once.
    let mut described: Vec<Feature> = Vec::new();
    for def in defs {
        let path = || def.path.clone();
        let feature = match (
            model.class(class).attribute(&def.path),
            model.class(class).reference(&def.path),
        ) {
            (Some(attr), _) => Feature::Attribute(attr),
            (None, Some(reference)) => Feature::Reference(reference),
            (None, None) => {
                errors.push(ConfigError::UnknownFeature {
                    class: class_name(),
                    path: path(),
                });
                continue;
            }
        };
        if described.contains(&feature) {
            errors.push(ConfigError::DuplicateFeature {
                class: class_name(),
                path: path(),
            });
            continue;
        }
        described.push(feature);
        let error_count = errors.len();
        let chooser = match &def.chooser {
            None => None,
            Some(id) => match choosers.find(id) {
                Err(()) => {
                    errors.push(ConfigError::UnknownFeatureChooser {
                        class: class_name(),
                        path: path(),
                        chooser: id.clone(),
                    });
                    None
                }
                // An error of the chooser itself, already reported: the check fails anyway.
                Ok(None) => None,
                Ok(Some((chooser, checked))) => {
                    if !fits(checked, model, feature) {
                        errors.push(ConfigError::FeatureChooserMismatch {
                            class: class_name(),
                            path: path(),
                            chooser: id.clone(),
                        });
                    }
                    Some(chooser)
                }
            },
        };
        let attr = match feature {
            Feature::Attribute(attr) => attr,
            // A reference has only its chooser.
            Feature::Reference(_) => {
                if def.chooser.is_none() || def.editable.is_some() || !def.values.is_empty() {
                    errors.push(ConfigError::FeatureReference {
                        class: class_name(),
                        path: path(),
                    });
                }
                if errors.len() == error_count {
                    features.push(CheckedFeature {
                        feature,
                        editable: true,
                        values: Vec::new(),
                        chooser,
                    });
                }
                continue;
            }
        };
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
                feature,
                editable: def.editable.unwrap_or(true),
                values,
                chooser,
            });
        }
    }
    features
}
