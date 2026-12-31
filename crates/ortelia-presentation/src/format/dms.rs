//! The geographic coordinates in degrees, minutes and seconds: `48°26'39,12" N`, written and read.
//!
//! Functions without state: the format of a value ([`super::ValueFormat`]) calls them for the
//! coordinates whose unit shown is `dms`. Their numbers are in decimal degrees.

use std::fmt::Write;

use ortelia_model::metamodel::Coordinate;

use super::{Conventions, read_float};

/// The seconds of a degree.
const SECONDS: f64 = 3600.0;

/// The noise of the computation of a number of seconds, relative to it.
const NOISE: f64 = 1e-12;

/// The decimals of the seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Precision {
    /// This number at most, without useless zeros.
    UpTo(usize),
    /// This number, zeros included.
    Exactly(usize),
}

impl Precision {
    /// That of a coordinate shown, for the decimals of degrees that its format declares: at least as
    /// precise as them.
    pub(super) fn shown(decimals: Option<usize>) -> Precision {
        match decimals {
            Some(decimals) => Precision::Exactly(decimals.saturating_sub(3)),
            None => Precision::UpTo(2),
        }
    }

    /// That of a coordinate being typed: 3 mm on the ground.
    pub(super) const COMPLETE: Precision = Precision::UpTo(4);

    pub(super) fn decimals(self) -> usize {
        match self {
            Precision::UpTo(decimals) | Precision::Exactly(decimals) => decimals,
        }
    }

    /// The step between two values written, in degrees.
    pub(super) fn step(self) -> f64 {
        super::decimal_step(self.decimals()) / SECONDS
    }
}

/// `degrees`, a value of `coordinate`: `None` if it is not finite, or out of all proportion.
pub(super) fn text(
    degrees: f64,
    coordinate: Coordinate,
    conventions: Conventions,
    precision: Precision,
) -> Option<String> {
    let mut decimals = precision.decimals();
    // The steps of the last decimal, as an integer: rounded before it is cut, never 60 seconds.
    // At most 7 decimals: 10 of a degree.
    let scale = 10_u64.pow(decimals as u32);
    let steps = degrees.abs() * SECONDS * scale as f64;
    // Below, exact as an `f64`, hence as an integer.
    if steps.is_nan() || steps >= 9e15 {
        return None;
    }
    // A half that the computation gives just under itself is rounded up; never a visible change.
    let steps = (steps + (steps * NOISE).min(1e-3)).round() as u64;
    let (whole, mut fraction) = (steps / scale, steps % scale);
    if matches!(precision, Precision::UpTo(_)) {
        while decimals > 0 && fraction % 10 == 0 {
            fraction /= 10;
            decimals -= 1;
        }
    }
    let hemisphere = match (coordinate, degrees < 0.0 && steps > 0) {
        (Coordinate::Latitude, false) => 'N',
        (Coordinate::Latitude, true) => 'S',
        (Coordinate::Longitude, false) => 'E',
        (Coordinate::Longitude, true) => 'W',
    };
    // Thousands of them for the filter of a table: a single text, never copied.
    let mut text = String::with_capacity(24);
    let (degrees, minutes, seconds) = (whole / 3600, whole / 60 % 60, whole % 60);
    write!(text, "{degrees}°{minutes:02}'{seconds:02}").ok()?;
    if decimals > 0 {
        let separator = conventions.decimal_separator();
        write!(text, "{separator}{fraction:0decimals$}").ok()?;
    }
    write!(text, "\" {hemisphere}").ok()?;
    Some(text)
}

/// A coordinate read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Typed {
    pub(super) degrees: f64,
    /// The number of decimals of its seconds; `None` without seconds.
    pub(super) second_decimals: Option<usize>,
}

/// The marks that may follow the degrees, the minutes and the seconds. The longest ones first.
const MARKS: [&[&str]; 3] = [&["°", "º"], &["'", "’", "′"], &["\"", "''", "”", "″"]];

/// Reads `text`: degrees, degrees and minutes, or the three of them, with their marks or separated
/// by spaces, the last number alone having decimals. The hemisphere is given by its letter, before or
/// after, or by a sign. `None` if it is unreadable.
pub(super) fn read(text: &str, coordinate: Coordinate, conventions: Conventions) -> Option<Typed> {
    let text = text.trim();
    let is_letter = |c: &char| c.is_alphabetic() && *c != 'º';
    let (mut rest, letter) = if let Some(letter) = text.chars().next_back().filter(is_letter) {
        (&text[..text.len() - letter.len_utf8()], Some(letter))
    } else if let Some(letter) = text.chars().next().filter(is_letter) {
        (&text[letter.len_utf8()..], Some(letter))
    } else {
        (text, None)
    };
    rest = rest.trim();
    let is_negative = match letter {
        Some(letter) => is_negative_side(letter, coordinate)?,
        None => {
            let unsigned = rest.strip_prefix(['+', '-']);
            let is_negative = rest.starts_with('-');
            rest = unsigned.unwrap_or(rest).trim_start();
            is_negative
        }
    };
    let mut degrees = 0.0;
    let mut second_decimals = None;
    let mut has_decimals = false;
    let mut count = 0;
    while !rest.is_empty() {
        // Nothing follows the seconds, nor a number with decimals.
        let marks = MARKS.get(count).filter(|_| !has_decimals)?;
        let end = rest.find(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ','));
        let (number, after) = rest.split_at(end.unwrap_or(rest.len()));
        let decimals = number.split_once(['.', ',']).map(|(_, after)| after.len());
        let value = read_float(number, conventions)?;
        if count > 0 && value >= 60.0 {
            return None;
        }
        degrees += value / [1.0, 60.0, SECONDS][count];
        has_decimals = decimals.is_some();
        if count == 2 {
            second_decimals = Some(decimals.unwrap_or(0));
        }
        let unmarked = after.trim_start();
        let mark = marks.iter().find_map(|mark| unmarked.strip_prefix(mark));
        rest = mark.unwrap_or(unmarked).trim_start();
        count += 1;
    }
    (count > 0).then_some(Typed {
        degrees: if is_negative { -degrees } else { degrees },
        second_decimals,
    })
}

/// `true` for the letter of the south or of the west, in English or in French; `None` for one that is
/// not a side of `coordinate`.
fn is_negative_side(letter: char, coordinate: Coordinate) -> Option<bool> {
    match (coordinate, letter.to_ascii_uppercase()) {
        (Coordinate::Latitude, 'N') | (Coordinate::Longitude, 'E') => Some(false),
        (Coordinate::Latitude, 'S') | (Coordinate::Longitude, 'W' | 'O') => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
