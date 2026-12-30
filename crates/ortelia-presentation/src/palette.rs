//! The palette of a colour field (specification `color-field`): the colours of the library of
//! icons, each with a light and a dark tint, then four neutral ones, named in the current
//! language.

use ortelia_config::Color;
use ortelia_service::library::COLORS;

use crate::texts::{Catalog, Message, TextLanguage};

/// The part of white in a light tint, and that of black in a dark one: a text, black on the
/// former and white on the latter, is easy to read.
const LIGHT: f64 = 0.7;
const DARK: f64 = 0.4;

/// The neutral colours, by the identifiers of their names.
const NEUTRALS: [(&str, Color); 4] = [
    ("white", Color::WHITE),
    ("silver", Color([0xc0, 0xc0, 0xc0])),
    ("charcoal", Color([0x40, 0x40, 0x40])),
    ("black", Color::BLACK),
];

/// A colour of the palette, with its name in the current language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedColor {
    pub name: String,
    pub color: Color,
}

/// The colours offered by a colour field, in rows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Palette {
    rows: [Vec<NamedColor>; 4],
}

/// The place of the colours of the library, as they are, among the rows.
const PLAIN_ROW: usize = 1;

impl Palette {
    pub(crate) fn new(catalog: &Catalog, language: TextLanguage) -> Palette {
        let text = |message: Message<'_>| catalog.text(language, &message);
        let named = |colors: &[(&str, Color)]| -> Vec<NamedColor> {
            (colors.iter())
                .map(|&(id, color)| NamedColor {
                    name: text(Message::ColorName { id }),
                    color,
                })
                .collect()
        };
        let plain = named(&COLORS);
        let tint = |other: Color, share: f64, name: fn(&str) -> Message<'_>| -> Vec<NamedColor> {
            (plain.iter())
                .map(|plain| NamedColor {
                    name: text(name(&plain.name)),
                    color: plain.color.mixed(other, share),
                })
                .collect()
        };
        let light = tint(Color::WHITE, LIGHT, |name| Message::ColorLight { name });
        let dark = tint(Color::BLACK, DARK, |name| Message::ColorDark { name });
        Palette {
            rows: [light, plain, dark, named(&NEUTRALS)],
        }
    }

    pub fn rows(&self) -> &[Vec<NamedColor>] {
        &self.rows
    }

    /// The colours of the library of icons, in its order.
    pub(crate) fn plain(&self) -> &[NamedColor] {
        &self.rows[PLAIN_ROW]
    }
}

#[cfg(test)]
mod tests;
