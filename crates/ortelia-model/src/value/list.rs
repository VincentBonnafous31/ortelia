//! The values of an attribute that has several.
//!
//! A store keeps them as a table of codes of 8 bytes, without their type, which is that of the
//! attribute: a list of 10 numbers takes 80 bytes, and not 10 slots. [`Values`] is the view that
//! reads them, whether a store or an [`OwnedValue`] holds them.

use std::fmt;

use super::{
    OwnedValue, Value, decode_date, decode_datetime, encode_date, encode_datetime, fits_type,
};
use crate::metamodel::{AttrType, Model};
use crate::strings::{StrRef, StringArena};

/// The values of a list as a store keeps them, 8 bytes each: the integer, the bits of the float,
/// the reference of the text in the arena, the index of the literal, or the code of the date.
#[derive(Debug, Default)]
pub(crate) struct Codes(Box<[u64]>);

impl FromIterator<u64> for Codes {
    fn from_iter<I: IntoIterator<Item = u64>>(codes: I) -> Codes {
        Codes(codes.into_iter().collect())
    }
}

impl Codes {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Moves the references of a list of texts, whose arena was absorbed by another (see
    /// [`StrRef::shifted`]).
    pub(crate) fn shift_texts(&mut self, offset: usize) {
        for code in &mut self.0 {
            *code = StrRef::from_code(*code).shifted(offset).code();
        }
    }
}

/// The code of `value`, one value of a list; its text, if it is one, is added to `strings`.
///
/// # Panics
/// If `value` is no single value: a programming error, as the store checks the values first.
pub(crate) fn encode(value: Value<'_>, strings: &mut StringArena) -> u64 {
    match value {
        Value::Int(number) => number.cast_unsigned(),
        Value::Float(number) => number.to_bits(),
        Value::Bool(flag) => u64::from(flag),
        Value::Str(text) => strings.push(text).code(),
        Value::Enum(index) => u64::from(index),
        Value::Date(date) => encode_date(date).cast_unsigned(),
        Value::DateTime(instant) => encode_datetime(instant).cast_unsigned(),
        Value::Unset | Value::List(_) => panic!("not a single value"),
    }
}

/// The value of type `attr_type` whose code is `code` (see [`encode`]).
fn decode(code: u64, attr_type: AttrType, strings: &StringArena) -> Value<'_> {
    match attr_type {
        AttrType::String => Value::Str(strings.get(StrRef::from_code(code))),
        AttrType::Int => Value::Int(code.cast_signed()),
        AttrType::Float => Value::Float(f64::from_bits(code)),
        AttrType::Boolean => Value::Bool(code != 0),
        AttrType::Date => Value::Date(decode_date(code.cast_signed())),
        AttrType::DateTime => Value::DateTime(decode_datetime(code.cast_signed())),
        // Encoded from the `u32` of a literal: nothing is cut.
        AttrType::Enum(_) => Value::Enum(code as u32),
    }
}

/// The values of an attribute that has several, in their order: a view, copied like a pointer,
/// of a list that a store or an [`OwnedValue`] holds.
#[derive(Clone, Copy)]
pub struct Values<'a>(List<'a>);

#[derive(Clone, Copy)]
enum List<'a> {
    Stored {
        // A reference to the list, and not its slice: 8 bytes instead of 16, so that a list does
        // not make every `Value` larger.
        codes: &'a Codes,
        strings: &'a StringArena,
        attr_type: AttrType,
    },
    Owned(&'a [OwnedValue]),
}

impl<'a> Values<'a> {
    /// The list `codes` of a store, for an attribute of type `attr_type`.
    pub(crate) fn stored(
        codes: &'a Codes,
        attr_type: AttrType,
        strings: &'a StringArena,
    ) -> Values<'a> {
        Values(List::Stored {
            codes,
            strings,
            attr_type,
        })
    }

    /// The list `values`, each a single value.
    pub fn owned(values: &'a [OwnedValue]) -> Values<'a> {
        Values(List::Owned(values))
    }

    pub fn len(self) -> usize {
        match self.0 {
            List::Stored { codes, .. } => codes.0.len(),
            List::Owned(values) => values.len(),
        }
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The value at `index`, from 0.
    ///
    /// # Panics
    /// If `index` is past the end.
    pub fn at(self, index: usize) -> Value<'a> {
        match self.0 {
            List::Stored {
                codes,
                strings,
                attr_type,
            } => decode(codes.0[index], attr_type, strings),
            List::Owned(values) => values[index].as_value(),
        }
    }

    /// The values, in their order, each decoded when it is read.
    pub fn iter(self) -> impl Iterator<Item = Value<'a>> {
        (0..self.len()).map(move |index| self.at(index))
    }

    /// `true` if every value is a single value of type `attr_type` (see [`fits_type`]).
    pub(crate) fn fit_type(self, model: &Model, attr_type: AttrType) -> bool {
        self.iter().all(|value| fits_type(model, attr_type, &value))
    }
}

/// The same values, in the same order, wherever they are held.
impl PartialEq for Values<'_> {
    fn eq(&self, other: &Values<'_>) -> bool {
        self.iter().eq(other.iter())
    }
}

/// The values, as the `Debug` of a `Vec` writes them.
impl fmt::Debug for Values<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
