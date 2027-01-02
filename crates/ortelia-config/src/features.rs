//! The descriptions of the properties of a class (`features` of a presentation), in the manner
//! of the property descriptors of EMF.Edit: whether the field of an attribute can be edited, the
//! stored values shown by a text (`-1` shown `*`), the chooser whose dialog gives the value of the
//! field, and the creator whose dialog creates the object that the field designates. A reference is
//! described only by its chooser and its creator.
//!
//! A value is written in its canonical form, read by
//! [`parse_canonical`](ortelia_model::value::parse_canonical) as a default value of a model.

use ortelia_model::document::{OwnedValue, same_value};
use ortelia_model::metamodel::ClassId;
use ortelia_model::validation::Feature;
use ortelia_model::value::{is_ordered, parse_storable};

use crate::app::FeatureDef;
use crate::check::PresentationScope;
use crate::chooser::CitedChooser;
use crate::creator::{self, CreatorId};
use crate::error::ConfigError;
use crate::location::Errors;

/// The description of a property, checked.
// `PartialEq` without `Eq`: a value may be an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedFeature {
    /// The property described: an attribute, or a reference.
    pub feature: Feature,
    /// `false`: the field of the attribute is disabled in every form of the class. Always
    /// `true` for a reference.
    pub editable: bool,
    /// `false`: the objects of the list are not deleted one by one. Always `true` but for a
    /// containment reference with several objects.
    pub removable: bool,
    /// The values shown by a text: the value, and the key of its text. Each value once; none
    /// for a reference.
    pub values: Vec<(OwnedValue, String)>,
    /// The chooser whose dialog the button of the field opens.
    pub chooser: Option<CitedChooser>,
    /// The creator whose dialog the second button of the field opens.
    pub creator: Option<CreatorId>,
}

/// A text of a value as the reading of a typed text compares it: without the spaces around it,
/// and in lower case. Shared with the presentation layer, which reads a typed text in the same
/// way.
pub fn folded_value_text(text: &str) -> String {
    text.trim().to_lowercase()
}

/// Checks the descriptions of the properties of `class`: each an attribute of the class, or a
/// reference described only by its chooser, its creator and `removable`, described once; values only for an integer, a
/// decimal, a date or a date-time, each readable and cited once, with distinct texts in each
/// language; a chooser and a creator declared, whose answer fits the property. Every error is reported; an
/// entry with an error is left out.
pub(crate) fn check_features(
    scope: &PresentationScope<'_>,
    class: ClassId,
    defs: &[FeatureDef],
    errors: &mut Errors<'_>,
) -> Vec<CheckedFeature> {
    let &PresentationScope {
        model,
        languages,
        labels,
        choosers,
        creators,
        ..
    } = scope;
    let class_name = || model.class(class).name().to_owned();
    let mut features = Vec::new();
    // The properties met so far, with or without error, to report a second entry once.
    let mut described: Vec<Feature> = Vec::new();
    for (index, def) in defs.iter().enumerate() {
        let errors = &mut errors.at(&format!("features[{index}]"));
        let path = || def.path.clone();
        let feature = match (
            model.class(class).attribute(&def.path),
            model.class(class).reference(&def.path),
        ) {
            (Some(attr), _) => Feature::Attribute(attr),
            (None, Some(reference)) => Feature::Reference(reference),
            (None, None) => {
                errors.push(
                    "path",
                    ConfigError::UnknownFeature {
                        class: class_name(),
                        path: path(),
                    },
                );
                continue;
            }
        };
        if described.contains(&feature) {
            errors.push(
                "path",
                ConfigError::DuplicateFeature {
                    class: class_name(),
                    path: path(),
                },
            );
            continue;
        }
        described.push(feature);
        let error_count = errors.len();
        let is_list =
            matches!(feature, Feature::Attribute(attr) if model.attribute(attr).is_many());
        // A list is shown by its text: a field does not change it.
        let single_keys = [
            ("editable", def.editable.is_some()),
            ("chooser", def.chooser.is_some()),
            ("creator", def.creator.is_some()),
        ];
        for (key, is_given) in single_keys {
            if is_list && is_given {
                errors.push(
                    key,
                    ConfigError::FeatureList {
                        class: class_name(),
                        path: path(),
                        key: key.to_owned(),
                    },
                );
            }
        }
        let chooser = choosers.cited(
            def.chooser.as_deref().filter(|_| !is_list),
            errors,
            model,
            feature,
            |chooser| ConfigError::UnknownFeatureChooser {
                class: class_name(),
                path: path(),
                chooser,
            },
            |chooser| ConfigError::FeatureChooserMismatch {
                class: class_name(),
                path: path(),
                chooser,
            },
        );
        let creator = creators
            .cited(
                def.creator.as_deref().filter(|_| !is_list),
                "creator",
                errors,
                |checked| creator::fits(checked, model, feature),
                |creator| ConfigError::UnknownFeatureCreator {
                    class: class_name(),
                    path: path(),
                    creator,
                },
                |creator| ConfigError::FeatureCreatorMismatch {
                    class: class_name(),
                    path: path(),
                    creator,
                },
            )
            .map(CreatorId);
        let removes_objects = match feature {
            Feature::Attribute(_) => false,
            Feature::Reference(reference) => {
                let reference = model.reference(reference);
                reference.is_containment() && reference.is_many()
            }
        };
        if def.removable.is_some() && !removes_objects {
            errors.push(
                "removable",
                ConfigError::FeatureRemovable {
                    class: class_name(),
                    path: path(),
                },
            );
        }
        let attr = match feature {
            Feature::Attribute(attr) => attr,
            // A reference has only its chooser, its creator and `removable`.
            Feature::Reference(_) => {
                let describes_nothing =
                    def.chooser.is_none() && def.creator.is_none() && def.removable.is_none();
                if describes_nothing || def.editable.is_some() || !def.values.is_empty() {
                    errors.push(
                        "path",
                        ConfigError::FeatureReference {
                            class: class_name(),
                            path: path(),
                        },
                    );
                }
                if errors.len() == error_count {
                    features.push(CheckedFeature {
                        feature,
                        editable: true,
                        removable: def.removable.unwrap_or(true),
                        values: Vec::new(),
                        chooser,
                        creator,
                    });
                }
                continue;
            }
        };
        let attr_type = model.attribute(attr).attr_type();
        let accepts_values = is_ordered(attr_type);
        if !def.values.is_empty() && !accepts_values {
            errors.push(
                "values",
                ConfigError::FeatureValuesType {
                    class: class_name(),
                    path: path(),
                },
            );
            continue;
        }
        let mut values: Vec<(OwnedValue, String)> = Vec::new();
        // The index of each value kept among those declared.
        let mut positions: Vec<usize> = Vec::new();
        for (position, value_def) in def.values.iter().enumerate() {
            let errors = &mut errors.at(&format!("values[{position}]"));
            let value = parse_storable(model, attr_type, &value_def.value);
            let Some(value) = value else {
                errors.push(
                    "value",
                    ConfigError::InvalidFeatureValue {
                        class: class_name(),
                        path: path(),
                        value: value_def.value.clone(),
                    },
                );
                continue;
            };
            if values
                .iter()
                .any(|(v, _)| same_value(&v.as_value(), &value))
            {
                errors.push(
                    "value",
                    ConfigError::DuplicateFeatureValue {
                        class: class_name(),
                        path: path(),
                        value: value_def.value.clone(),
                    },
                );
                continue;
            }
            values.push((OwnedValue::from(value), value_def.label.clone()));
            positions.push(position);
        }
        // In each language, two values with the same text would make typing it ambiguous. A
        // text missing in a language is shown `#key#` there (the form of `LabelLookup::key` in
        // ortelia-presentation, which this layer cannot call): two values that cite the same
        // missing key have the same text too.
        for lang in languages {
            let mut texts: Vec<String> = Vec::new();
            for ((_, key), position) in values.iter().zip(&positions) {
                let text = match labels.text(lang, key) {
                    Some(text) => folded_value_text(text),
                    None => folded_value_text(&format!("#{key}#")),
                };
                if texts.contains(&text) {
                    let errors = &mut errors.at(&format!("values[{position}]"));
                    errors.push(
                        "label",
                        ConfigError::DuplicateValueText {
                            class: class_name(),
                            path: path(),
                            lang: lang.clone(),
                        },
                    );
                    break;
                }
                texts.push(text);
            }
        }
        if errors.len() == error_count {
            features.push(CheckedFeature {
                feature,
                editable: def.editable.unwrap_or(true),
                removable: true,
                values,
                chooser,
                creator,
            });
        }
    }
    features
}
