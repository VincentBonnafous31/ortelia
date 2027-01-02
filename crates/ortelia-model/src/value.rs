//! The value of an attribute, as read from or written to a store, and the encoding of dates in
//! the 8 bytes of a store slot.

mod key;
mod list;

pub(crate) use key::ValueKey;
pub use list::Values;
pub(crate) use list::{Codes, encode};

use std::cmp::Ordering;

use jiff::Timestamp;
use jiff::civil::Date;

use crate::metamodel::{AttrType, Model};

/// The value of an attribute.
///
/// The lifetime `'a` ties a borrowed string to the store it comes from: like an internal
/// `const char*`, it must not be used after the store changes, except that here the compiler
/// enforces it (the store cannot be modified while such a value is alive).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value<'a> {
    /// The attribute has no value.
    Unset,
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(&'a str),
    /// Index of the literal in its enum.
    Enum(u32),
    Date(Date),
    /// Always a whole number of microseconds.
    DateTime(Timestamp),
    /// The values of an attribute that has several, each a single value. A list read is never
    /// empty: an attribute without any value is [`Value::Unset`].
    List(Values<'a>),
}

impl<'a> Value<'a> {
    /// The values of the attribute, in their order: those of a list, the single value, or none for
    /// an attribute without a value.
    pub fn each(self) -> impl Iterator<Item = Value<'a>> {
        (0..self.count()).map(move |index| match self {
            Value::List(values) => values.at(index),
            single => single,
        })
    }

    /// `true` if `wanted` is, for one of the values (see [`Value::each`]); `false` without value.
    /// Faster than the iterator, for what reads a value per row.
    #[inline]
    pub fn any(self, mut wanted: impl FnMut(Value<'a>) -> bool) -> bool {
        match self {
            Value::Unset => false,
            Value::List(values) => values.iter().any(wanted),
            single => wanted(single),
        }
    }

    /// The number of values: see [`Value::each`].
    pub fn count(self) -> usize {
        match self {
            Value::Unset => 0,
            Value::List(values) => values.len(),
            _ => 1,
        }
    }

    /// The value, an empty list being the absence of value.
    pub(crate) fn or_unset(self) -> Value<'a> {
        match self {
            Value::List(values) if values.is_empty() => Value::Unset,
            value => value,
        }
    }
}

/// The owned version of a [`Value`]: a text is a `String` rather than a `&str` borrowed from the
/// store, so that the journal outlives the following modifications of the store.
#[derive(Debug, Clone, PartialEq)]
pub enum OwnedValue {
    Unset,
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Enum(u32),
    Date(Date),
    DateTime(Timestamp),
    /// Boxed, as a list does not grow: a `Vec` would make every value of the journal larger.
    List(Box<[OwnedValue]>),
}

impl OwnedValue {
    /// The value borrowed from this one, to compare it with a value read from a store.
    pub fn as_value(&self) -> Value<'_> {
        match self {
            OwnedValue::Unset => Value::Unset,
            OwnedValue::Int(v) => Value::Int(*v),
            OwnedValue::Float(v) => Value::Float(*v),
            OwnedValue::Bool(v) => Value::Bool(*v),
            OwnedValue::Str(text) => Value::Str(text),
            OwnedValue::Enum(v) => Value::Enum(*v),
            OwnedValue::Date(date) => Value::Date(*date),
            OwnedValue::DateTime(instant) => Value::DateTime(*instant),
            OwnedValue::List(values) => Value::List(Values::owned(values)),
        }
    }
}

impl From<Value<'_>> for OwnedValue {
    fn from(value: Value<'_>) -> OwnedValue {
        match value {
            Value::Unset => OwnedValue::Unset,
            Value::Int(v) => OwnedValue::Int(v),
            Value::Float(v) => OwnedValue::Float(v),
            Value::Bool(v) => OwnedValue::Bool(v),
            Value::Str(text) => OwnedValue::Str(text.to_owned()),
            Value::Enum(v) => OwnedValue::Enum(v),
            Value::Date(date) => OwnedValue::Date(date),
            Value::DateTime(instant) => OwnedValue::DateTime(instant),
            Value::List(values) => OwnedValue::List(owned_list(values)),
        }
    }
}

// Apart, so that the conversion of a single value is not recursive and can be inlined.
#[inline(never)]
fn owned_list(values: Values<'_>) -> Box<[OwnedValue]> {
    values.iter().map(OwnedValue::from).collect()
}

/// The order of two numbers or two dates of the same type; `None` for any other pair.
/// It is that of the comparisons of a condition.
pub fn order(first: &Value<'_>, second: &Value<'_>) -> Option<Ordering> {
    match (first, second) {
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        // `partial_cmp`: a float may be NaN, which the store and the check refuse.
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
        (Value::Date(a), Value::Date(b)) => Some(a.cmp(b)),
        (Value::DateTime(a), Value::DateTime(b)) => Some(a.cmp(b)),
        _ => None,
    }
}

/// `true` if `value`, a single one, can be held by a store for an attribute of type `attr_type`: of
/// this type, a literal of its enum, an instant not finer than the microsecond.
/// A list is not one: see [`Values`].
pub(crate) fn fits_type(model: &Model, attr_type: AttrType, value: &Value<'_>) -> bool {
    match (attr_type, value) {
        (AttrType::String, Value::Str(_))
        | (AttrType::Int, Value::Int(_))
        | (AttrType::Float, Value::Float(_))
        | (AttrType::Boolean, Value::Bool(_))
        | (AttrType::Date, Value::Date(_)) => true,
        (AttrType::DateTime, Value::DateTime(instant)) => is_whole_microsecond(*instant),
        (AttrType::Enum(id), Value::Enum(literal)) => {
            (*literal as usize) < model.enum_type(id).literals().len()
        }
        _ => false,
    }
}

/// Reads a value written in its canonical form, that of the data files but for a literal
/// ([`parse_written`]), according to the type of its attribute: the text itself for `String`, a
/// number written with a point for `Int` and `Float` (`-1`, `1.5`), `true` or `false` for
/// `Boolean`, an ISO 8601 date for `Date` (`1985-03-12`), an RFC 3339 instant with an offset for
/// `DateTime`, a literal name for an enum.
///
/// `None` if the text cannot be read as a value of this type. A `DateTime` finer than the
/// microsecond is read: the store refuses it, rather than truncating it.
pub fn parse_canonical<'a>(model: &Model, attr_type: AttrType, text: &'a str) -> Option<Value<'a>> {
    match attr_type {
        AttrType::String => Some(Value::Str(text)),
        AttrType::Int => text.parse().ok().map(Value::Int),
        AttrType::Float => text.parse().ok().map(Value::Float),
        AttrType::Boolean => text.parse().ok().map(Value::Bool),
        AttrType::Date => text.parse::<Date>().ok().map(Value::Date),
        // `Timestamp` requires an offset (`Z` or `+01:00`).
        AttrType::DateTime => text.parse::<Timestamp>().ok().map(Value::DateTime),
        AttrType::Enum(id) => model.enum_type(id).literal(text).map(Value::Enum),
    }
}

/// Reads the text of a value in a data file: as [`parse_canonical`], but a literal by its text in
/// the data files, which may not be its name.
pub fn parse_written<'a>(model: &Model, attr_type: AttrType, text: &'a str) -> Option<Value<'a>> {
    match attr_type {
        AttrType::Enum(id) => (model.enum_type(id).literal_of_text(text)).map(Value::Enum),
        _ => parse_canonical(model, attr_type, text),
    }
}

/// The base type whose data-file form `text` is: `Date` or `DateTime`, else `String`.
///
/// Stricter than [`parse_canonical`], which would lose something of the text: a date must be
/// written as Ortelia writes it (a date with a time is not a `Date`), and an instant must fit in
/// a store.
pub fn base_type_of_text(text: &str) -> AttrType {
    // A cheap test first: most texts do not begin like a year.
    if !text.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
        return AttrType::String;
    }
    // By length first, not to read an instant twice: `2026-03-12`, or a sign and six digits for
    // the year.
    if matches!(text.len(), 10 | 13)
        && (text.parse::<Date>()).is_ok_and(|date| date.to_string() == text)
    {
        return AttrType::Date;
    }
    match text.parse::<Timestamp>() {
        Ok(instant) if is_whole_microsecond(instant) => AttrType::DateTime,
        _ => AttrType::String,
    }
}

/// The value of type `attr_type` written `text` in the form of the data files, if a stored
/// value can equal it: a float that is not finite, or a date-time finer than the microsecond,
/// cannot be held by a data file, and is refused.
pub fn parse_storable<'a>(model: &Model, attr_type: AttrType, text: &'a str) -> Option<Value<'a>> {
    parse_canonical(model, attr_type, text).filter(is_storable)
}

/// `true` if a data file can hold `value`: see [`parse_storable`].
pub(crate) fn is_storable(value: &Value<'_>) -> bool {
    match value {
        Value::Float(f) => f.is_finite(),
        Value::DateTime(instant) => is_whole_microsecond(*instant),
        Value::List(values) => values.iter().all(|value| is_storable(&value)),
        _ => true,
    }
}

/// The text of a value of a base type in the form of the data files, as [`parse_canonical`]
/// reads it back; `None` for an absent value, a literal, whose name its enum gives, or a list,
/// whose values are written one by one.
pub fn canonical_text(value: &Value<'_>) -> Option<String> {
    Some(match value {
        Value::Unset | Value::Enum(_) | Value::List(_) => return None,
        Value::Int(number) => number.to_string(),
        // `Display` writes the shortest text that reads back as the same `f64`, with a point.
        Value::Float(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        Value::Str(text) => (*text).to_owned(),
        Value::Date(date) => date.to_string(),
        Value::DateTime(instant) => instant.to_string(),
    })
}

/// `true` for the types whose values are ordered: numbers and dates. Their values can be
/// described by a text (descriptions of attributes), and compared by an order in a condition.
pub fn is_ordered(attr_type: AttrType) -> bool {
    matches!(
        attr_type,
        AttrType::Int | AttrType::Float | AttrType::Date | AttrType::DateTime
    )
}

/// Encodes a date as `year × 512 + month × 32 + day`.
///
/// The integer keeps the chronological order, negative years included (`month × 32 + day` is
/// below 512), and decodes without any calendar computation.
pub fn encode_date(date: Date) -> i64 {
    i64::from(date.year()) * 512 + i64::from(date.month()) * 32 + i64::from(date.day())
}

/// Decodes a date encoded by [`encode_date`].
///
/// # Panics
/// If `code` was not produced by [`encode_date`]: a store only decodes what it encoded.
pub fn decode_date(code: i64) -> Date {
    // Euclidean division keeps the remainder positive for negative years, so that
    // -1 × 512 + 100 decodes back to year -1 and remainder 100.
    let year = code.div_euclid(512);
    let rest = code.rem_euclid(512);
    let (month, day) = (rest / 32, rest % 32);
    let (Ok(year), Ok(month), Ok(day)) =
        (i16::try_from(year), i8::try_from(month), i8::try_from(day))
    else {
        panic!("invalid date code {code}");
    };
    Date::new(year, month, day).unwrap_or_else(|_| panic!("invalid date code {code}"))
}

/// `true` if an instant is a whole number of microseconds, so that it can be stored exactly.
pub fn is_whole_microsecond(instant: Timestamp) -> bool {
    instant.subsec_nanosecond() % 1000 == 0
}

/// Encodes an instant as a number of microseconds since 1970-01-01T00:00:00Z.
pub fn encode_datetime(instant: Timestamp) -> i64 {
    instant.as_microsecond()
}

/// Decodes an instant encoded by [`encode_datetime`].
///
/// # Panics
/// If `code` is out of the range of [`Timestamp`]: a store only decodes what it encoded.
pub fn decode_datetime(code: i64) -> Timestamp {
    Timestamp::from_microsecond(code).unwrap_or_else(|_| panic!("invalid instant code {code}"))
}

#[cfg(test)]
mod tests;
