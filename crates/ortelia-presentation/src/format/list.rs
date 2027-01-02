//! The text of a list of values: those of its values, in their order, on one line.

use std::borrow::Cow;

use ortelia_config::Conversion;
use ortelia_model::value::{Value, Values};

use super::ValueFormat;
use crate::fold::push_cell;
use crate::shown::LINK_SEPARATOR;
use crate::units::DataUnit;

/// The most values of a list that a cell, a field or a label shows. A longer text would not be read,
/// and would be costly to lay out at each frame.
const SHOWN_VALUES: usize = 100;

impl ValueFormat {
    /// The text of `list` as it is shown: that which `text_of` gives to its first values.
    pub(super) fn list_text(
        &self,
        list: Values<'_>,
        text_of: impl Fn(Value<'_>) -> String,
    ) -> String {
        let separator = self.separator(list, self.conversion);
        let shown = list.iter().take(SHOWN_VALUES);
        let mut text = joined(shown.map(|value| self.one_text(value, &text_of)), separator);
        if list.len() > SHOWN_VALUES {
            text.push_str(separator);
            text.push('…');
        }
        text
    }

    /// Adds to `row`, the text of a row prepared for a filter, the values that the cell of `value`
    /// leaves out: those of a long list. `unit`: that of its numbers, if the data give it.
    pub(crate) fn push_left_out(
        &self,
        value: Value<'_>,
        unit: Option<DataUnit<'_>>,
        row: &mut String,
    ) {
        if value.count() <= SHOWN_VALUES {
            return;
        }
        let format = match unit {
            Some(unit) => self.converted_by(unit.conversion()),
            None => Cow::Borrowed(self),
        };
        for value in value.each().skip(SHOWN_VALUES) {
            let text = format.one_text(value, |value| format.text(value, false));
            push_cell(&text, row);
        }
    }

    /// The text of a value of a list: that which `text_of` gives, but for a boolean, which has no
    /// box there.
    fn one_text(&self, value: Value<'_>, text_of: impl Fn(Value<'_>) -> String) -> String {
        match value {
            Value::Bool(flag) if self.described_text(value).is_none() => {
                let label = self.literals.get(usize::from(flag));
                label.cloned().unwrap_or_else(|| flag.to_string())
            }
            value => text_of(value),
        }
    }

    /// The text of the whole `list`, for a file.
    pub(super) fn whole_list_text(
        &self,
        list: Values<'_>,
        conversion: Option<Conversion>,
        text_of: impl Fn(Value<'_>) -> String,
    ) -> String {
        joined(list.iter().map(text_of), self.separator(list, conversion))
    }

    /// What separates the values of `list`: a comma, unless it may separate their decimals.
    fn separator(&self, list: Values<'_>, conversion: Option<Conversion>) -> &'static str {
        let has_decimals = match list.iter().next() {
            Some(Value::Float(_)) => true,
            Some(Value::Int(_)) => conversion.is_some() || self.decimals.is_some_and(|d| d > 0),
            _ => false,
        };
        if has_decimals { "; " } else { LINK_SEPARATOR }
    }

    /// `true` if the description of its attribute gives its text to `value`, or to each value of
    /// this list: it shows no unit.
    pub(super) fn is_described(&self, value: Value<'_>) -> bool {
        match value {
            Value::List(list) => list.iter().all(|value| self.is_described(value)),
            value => self.described_text(value).is_some(),
        }
    }
}

fn joined(texts: impl Iterator<Item = String>, separator: &str) -> String {
    texts.collect::<Vec<_>>().join(separator)
}
