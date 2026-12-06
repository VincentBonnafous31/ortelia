//! The evaluation of the structured conditions of `app.json` on an object (specification
//! `conditions`): the icon of an object, later the visible or editable fields, the filters and
//! the styles.
//!
//! A condition was checked by ortelia-config when the application opened: its attributes are
//! those of the class of the object, its values are of their types, and its orders compare only
//! numbers and dates. Evaluating it reads values from the store, with neither a lookup of a name
//! nor an allocation.

use std::cmp::Ordering;

use ortelia_config::{CheckedCondition, CompareOp, Shown};
use ortelia_model::document::{OwnedValue, same_value};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

/// `true` if `condition` holds for `obj`, with its current values in `store`.
pub(crate) fn holds(condition: &CheckedCondition, store: &Store, obj: ObjectId) -> bool {
    match condition {
        CheckedCondition::Compare { attr, op, value } => {
            compare(&store.get(obj, *attr), *op, value)
        }
        CheckedCondition::IsSet(Shown::Attribute(attr)) => {
            !matches!(store.get(obj, *attr), Value::Unset)
        }
        // A link, or an identifier kept by an unresolved reference.
        CheckedCondition::IsSet(Shown::Link(reference)) => store.has_links(obj, *reference),
        // `all` and `any` stop at the first term that decides, like `&&` and `||`.
        CheckedCondition::And(conditions) => conditions.iter().all(|c| holds(c, store, obj)),
        CheckedCondition::Or(conditions) => conditions.iter().any(|c| holds(c, store, obj)),
        CheckedCondition::Not(condition) => !holds(condition, store, obj),
    }
}

/// `true` if the comparison of the stored value `stored` to `expected` by `op` holds. A value
/// absent makes every comparison false, `NE` included. Equality is that of the document
/// (`same_value`); an order compares numbers and dates only, the others being refused by the
/// check.
fn compare(stored: &Value<'_>, op: CompareOp, expected: &OwnedValue) -> bool {
    if matches!(stored, Value::Unset) {
        return false;
    }
    let ordering = || order(stored, expected);
    match op {
        CompareOp::Eq => same_value(stored, &expected.as_value()),
        CompareOp::Ne => !same_value(stored, &expected.as_value()),
        CompareOp::Lt => ordering() == Some(Ordering::Less),
        CompareOp::Le => matches!(ordering(), Some(Ordering::Less | Ordering::Equal)),
        CompareOp::Gt => ordering() == Some(Ordering::Greater),
        CompareOp::Ge => matches!(ordering(), Some(Ordering::Greater | Ordering::Equal)),
    }
}

/// The order of `stored` with respect to `expected`, two numbers or two dates of the same
/// attribute; `None` for any other pair.
fn order(stored: &Value<'_>, expected: &OwnedValue) -> Option<Ordering> {
    match (stored, expected) {
        (Value::Int(a), OwnedValue::Int(b)) => Some(a.cmp(b)),
        // `partial_cmp`: a float may be NaN, which the store and the check refuse.
        (Value::Float(a), OwnedValue::Float(b)) => a.partial_cmp(b),
        (Value::Date(a), OwnedValue::Date(b)) => Some(a.cmp(b)),
        (Value::DateTime(a), OwnedValue::DateTime(b)) => Some(a.cmp(b)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
