//! The structured conditions of `app.json`: a comparison of an attribute to a value, a value
//! present, and their combinations by `And`, `Or` and `Not`. They are objects chosen by
//! `_type_`, not expressions in a text, so that the design mode can edit them with forms.
//!
//! A condition is about the objects of one class, that of the presentation that declares it. It
//! is checked once, when the application opens: the attributes are resolved and the values read
//! by [`parse_canonical`], so that evaluating it (in ortelia-presentation) is neither a lookup of
//! a name nor a reading of a text.

use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::{AttrId, ClassId, Model};
use serde::Deserialize;

use crate::app::ConfigError;
use crate::features::{is_ordered, parse_storable};
use crate::shown::{Shown, resolve_shown};

/// A condition on an object, chosen by `_type_`.
// `Box` for `Not`: an enum is stored by value, and a type that contains itself directly would
// have an infinite size; a `Box` is an owning pointer, like a `std::unique_ptr` in C++. The
// `Vec` of `And` and `Or` is already an indirection.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ConditionDef {
    /// True if the attribute has a value, and its comparison to `value` holds. An attribute
    /// without a value makes every comparison false, `NE` included.
    Compare(CompareDef),
    /// True if the attribute has a value.
    IsSet(IsSetDef),
    /// True if all its conditions hold.
    And(ConditionListDef),
    /// True if at least one of its conditions holds.
    Or(ConditionListDef),
    /// True if its condition does not hold.
    Not(NotDef),
}

/// A comparison of an attribute to a value.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct CompareDef {
    /// The name of an attribute of the class, inherited ones included.
    pub path: String,
    /// The comparison. `LT`, `LE`, `GT` and `GE` only for an integer, a decimal, a date or a
    /// date-time.
    pub op: CompareOp,
    /// The value, in the form of the data files: a number written with a point (`-1`, `1.5`),
    /// `true` or `false`, a date `yyyy-MM-dd`, a date-time RFC 3339 with its offset, the name of
    /// an enum literal, or the text itself.
    pub value: String,
}

/// A test of the presence of a value.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct IsSetDef {
    /// The name of an attribute of the class, inherited ones included.
    pub path: String,
}

/// The conditions of an `And` or an `Or`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ConditionListDef {
    /// At least one condition.
    pub conditions: Vec<ConditionDef>,
}

/// The condition that a `Not` negates.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NotDef {
    pub condition: Box<ConditionDef>,
}

/// The operator of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "UPPERCASE")]
pub enum CompareOp {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Less than.
    Lt,
    /// Less than or equal.
    Le,
    /// Greater than.
    Gt,
    /// Greater than or equal.
    Ge,
}

impl CompareOp {
    /// The name of the operator in `app.json`.
    pub fn name(self) -> &'static str {
        match self {
            CompareOp::Eq => "EQ",
            CompareOp::Ne => "NE",
            CompareOp::Lt => "LT",
            CompareOp::Le => "LE",
            CompareOp::Gt => "GT",
            CompareOp::Ge => "GE",
        }
    }

    /// `true` for an operator that needs an order: `LT`, `LE`, `GT`, `GE`.
    pub fn is_order(self) -> bool {
        !matches!(self, CompareOp::Eq | CompareOp::Ne)
    }
}

/// A condition, checked against its class.
// `PartialEq` without `Eq`: a value may be an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckedCondition {
    /// The value is never `OwnedValue::Unset`, and is of the type of the attribute.
    Compare {
        attr: AttrId,
        op: CompareOp,
        value: OwnedValue,
    },
    /// An attribute has a value, or a non-containment reference designates at least one
    /// object (or keeps an identifier).
    IsSet(Shown),
    /// At least one condition.
    And(Vec<CheckedCondition>),
    /// At least one condition.
    Or(Vec<CheckedCondition>),
    Not(Box<CheckedCondition>),
}

/// Checks `def` against `class`; `location` names it in the errors (`icon.rules[0].when`).
/// Every error is reported; `None` if there is one.
pub(crate) fn check_condition(
    model: &Model,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedCondition> {
    let class_name = || model.class(class).name().to_owned();
    // The attribute or the non-containment reference `path` of the class, or an error.
    let shown = |path: &str, errors: &mut Vec<ConfigError>| {
        let shown = resolve_shown(model, class, path);
        if shown.is_none() {
            errors.push(ConfigError::UnknownConditionAttribute {
                class: class_name(),
                location: location.to_owned(),
                path: path.to_owned(),
            });
        }
        shown
    };
    match def {
        ConditionDef::Compare(compare) => {
            let attr = match shown(&compare.path, errors)? {
                Shown::Attribute(attr) => attr,
                Shown::Link(_) => {
                    errors.push(ConfigError::ConditionReference {
                        class: class_name(),
                        location: location.to_owned(),
                        path: compare.path.clone(),
                    });
                    return None;
                }
            };
            let attr_type = model.attribute(attr).attr_type();
            if compare.op.is_order() && !is_ordered(attr_type) {
                errors.push(ConfigError::UnorderedComparison {
                    class: class_name(),
                    location: location.to_owned(),
                    path: compare.path.clone(),
                    op: compare.op.name().to_owned(),
                });
                return None;
            }
            // A value that no stored value can equal is refused, as for the values of the
            // descriptions of attributes.
            let value = parse_storable(model, attr_type, &compare.value);
            let Some(value) = value else {
                errors.push(ConfigError::InvalidConditionValue {
                    class: class_name(),
                    location: location.to_owned(),
                    path: compare.path.clone(),
                    value: compare.value.clone(),
                });
                return None;
            };
            Some(CheckedCondition::Compare {
                attr,
                op: compare.op,
                value: OwnedValue::from(value),
            })
        }
        ConditionDef::IsSet(is_set) => shown(&is_set.path, errors).map(CheckedCondition::IsSet),
        ConditionDef::And(list) => {
            check_list(model, class, list, "And", location, errors).map(CheckedCondition::And)
        }
        ConditionDef::Or(list) => {
            check_list(model, class, list, "Or", location, errors).map(CheckedCondition::Or)
        }
        ConditionDef::Not(not) => check_condition(
            model,
            class,
            &not.condition,
            &format!("{location}.condition"),
            errors,
        )
        .map(|condition| CheckedCondition::Not(Box::new(condition))),
    }
}

/// Checks the conditions of an `And` or an `Or` (`kind`): at least one, each checked.
fn check_list(
    model: &Model,
    class: ClassId,
    list: &ConditionListDef,
    kind: &str,
    location: &str,
    errors: &mut Vec<ConfigError>,
) -> Option<Vec<CheckedCondition>> {
    if list.conditions.is_empty() {
        errors.push(ConfigError::EmptyConditionList {
            class: model.class(class).name().to_owned(),
            location: location.to_owned(),
            kind: kind.to_owned(),
        });
        return None;
    }
    // Every condition is checked, even after an error, to report all of them.
    let checked: Vec<Option<CheckedCondition>> = list
        .conditions
        .iter()
        .enumerate()
        .map(|(i, def)| {
            check_condition(
                model,
                class,
                def,
                &format!("{location}.conditions[{i}]"),
                errors,
            )
        })
        .collect();
    // `collect` into an `Option<Vec<_>>` is `None` as soon as one element is `None`.
    checked.into_iter().collect()
}

#[cfg(test)]
mod tests;
