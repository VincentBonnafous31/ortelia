//! A colour, as the styles of `app.json` and the library of icons write it: `#2f7fd6`.

use std::fmt;

/// A colour, without transparency: red, green, blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub [u8; 3]);

impl Color {
    pub const BLACK: Color = Color([0x00, 0x00, 0x00]);
    pub const WHITE: Color = Color([0xff, 0xff, 0xff]);

    /// The colour of code `code` as in CSS: `#`, then six hexadecimal digits, in any case.
    pub fn from_css(code: &str) -> Option<Color> {
        Color::from_digits(code.strip_prefix('#')?)
    }

    /// The colour of a code typed by the user: with or without `#`, spaces around it left out.
    pub fn parse(code: &str) -> Option<Color> {
        let code = code.trim();
        Color::from_digits(code.strip_prefix('#').unwrap_or(code))
    }

    fn from_digits(digits: &str) -> Option<Color> {
        // `from_str_radix` would accept a sign.
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let code = u32::from_str_radix(digits, 16).ok()?;
        let [_, red, green, blue] = code.to_be_bytes();
        Some(Color([red, green, blue]))
    }

    /// This colour mixed with `other`, whose part is `share`, from 0 to 1.
    pub fn mixed(self, other: Color, share: f64) -> Color {
        let part = |a: u8, b: u8| byte(f64::from(a) * (1.0 - share) + f64::from(b) * share);
        let ([r, g, b], [other_r, other_g, other_b]) = (self.0, other.0);
        Color([part(r, other_r), part(g, other_g), part(b, other_b)])
    }

    /// The contrast of two colours by the formula of WCAG 2: from 1, the same, to 21.
    pub fn contrast(self, other: Color) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The colour of a text on this background: black or white, the easier to read.
    pub fn readable_text(self) -> Color {
        // Its contrast with black is `light / 0.05`, and with white `1.05 / light`.
        let light = self.luminance() + 0.05;
        match light * light >= 1.05 * 0.05 {
            true => Color::BLACK,
            false => Color::WHITE,
        }
    }

    fn luminance(self) -> f64 {
        let [red, green, blue] = self.0.map(|part| {
            let part = f64::from(part) / 255.0;
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }
}

/// The byte nearest to `part`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Clamped first.
fn byte(part: f64) -> u8 {
    part.round().clamp(0.0, 255.0) as u8
}

/// The code of the colour, as in CSS: `#2f7fd6`.
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.0;
        write!(f, "#{red:02x}{green:02x}{blue:02x}")
    }
}

#[cfg(test)]
mod tests;
