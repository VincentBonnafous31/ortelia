//! A value as the key of a table.

use jiff::Timestamp;
use jiff::civil::Date;

use super::Value;

/// A single value as the key of a table: equal keys for the values that
/// [`same_value`](crate::document::same_value) finds equal (a float by its bits, as `f64` has no
/// `Hash`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ValueKey<'s> {
    Int(i64),
    Float(u64),
    Bool(bool),
    Str(&'s str),
    Enum(u32),
    Date(Date),
    DateTime(Timestamp),
}

impl<'s> ValueKey<'s> {
    /// `None` for an absent value, and for a list, which is no single value.
    pub(crate) fn of(value: Value<'s>) -> Option<ValueKey<'s>> {
        Some(match value {
            Value::Unset | Value::List(_) => return None,
            Value::Int(number) => ValueKey::Int(number),
            Value::Float(number) => ValueKey::Float(number.to_bits()),
            Value::Bool(flag) => ValueKey::Bool(flag),
            Value::Str(text) => ValueKey::Str(text),
            Value::Enum(index) => ValueKey::Enum(index),
            Value::Date(date) => ValueKey::Date(date),
            Value::DateTime(instant) => ValueKey::DateTime(instant),
        })
    }
}
