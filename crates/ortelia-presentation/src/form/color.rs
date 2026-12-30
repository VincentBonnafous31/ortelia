//! A colour field: the colour of its swatch, and the choice of another one. Its text is typed as
//! that of a text field.

use ortelia_config::Color;
use ortelia_model::document::OwnedValue;
use ortelia_model::value::Value;

use super::cells::FieldCell;
use super::{FormIntent, FormRef};
use crate::Intent;

impl FormRef<'_> {
    /// The colour of `field` in the copy; `None` without value, or for a text that is not the code
    /// of a colour.
    pub fn color(&self, field: &FieldCell) -> Option<Color> {
        match self.copy_value(field.attr) {
            Value::Str(code) => Color::from_css(code),
            _ => None,
        }
    }

    /// `true` if `field` has a value in the copy, even a text that is not a colour.
    pub fn has_value(&self, field: &FieldCell) -> bool {
        !matches!(self.copy_value(field.attr), Value::Unset)
    }

    /// The intent of a cursor moved to `color`, over `field`: as a text being typed, it counts for
    /// the form once the field is left ([`FormRef::commit_intent`]).
    pub fn color_moved_intent(&self, field: &FieldCell, color: Color) -> Intent {
        self.type_intent(field, color.to_string())
    }

    /// The intent of the choice of a colour for `field`; `None` removes the value.
    pub fn color_intent(&self, field: &FieldCell, color: Option<Color>) -> Intent {
        let value = color.map_or(OwnedValue::Unset, |color| {
            OwnedValue::Str(color.to_string())
        });
        self.intent(FormIntent::Set {
            attr: field.attr,
            value,
        })
    }
}
