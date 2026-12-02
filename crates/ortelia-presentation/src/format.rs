//! The text shown for each type of value, in the current language, and the rendering of the
//! date patterns (parsed by `ortelia-config`).
//!
//! Two sets of conventions: French for `fr` (decimal comma, French names, `dd/MM/yyyy`), and
//! English for any other language for now. The names of the months and of the days come from
//! CLDR.

use std::fmt::Write;
use std::sync::LazyLock;

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::Offset;
use ortelia_config::{Align, DatePattern, Field, PatternItem, folded_value_text};
use ortelia_model::document::{OwnedValue, same_value};
use ortelia_model::metamodel::AttrType;
use ortelia_model::value::Value;

/// The conventions of a language for numbers and dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conventions {
    French,
    English,
}

impl Conventions {
    /// The conventions of a language code: French for `fr` and its regional variants (`fr-FR`,
    /// `fr_CA`), English otherwise.
    pub fn of(lang: &str) -> Conventions {
        if crate::language::is_french(lang) {
            Conventions::French
        } else {
            Conventions::English
        }
    }

    /// The default pattern of a date (`with_time` false) or of a date-time.
    pub fn default_pattern(self, with_time: bool) -> &'static DatePattern {
        // Parsed once, at the first use (`LazyLock`, like a static initialised on demand in
        // Java): a date column without a pattern of its own uses it for each cell.
        static PATTERNS: LazyLock<[DatePattern; 4]> = LazyLock::new(|| {
            let parse = |text, with_time| {
                DatePattern::parse(text, with_time).expect("the default patterns are valid")
            };
            [
                parse("dd/MM/yyyy", false),
                parse("dd/MM/yyyy HH:mm:ss", true),
                parse("yyyy-MM-dd", false),
                parse("yyyy-MM-dd HH:mm:ss", true),
            ]
        });
        let index = match self {
            Conventions::French => 0,
            Conventions::English => 2,
        };
        &PATTERNS[index + usize::from(with_time)]
    }

    /// The full names of the months, January first.
    pub fn months(self) -> &'static [&'static str; 12] {
        match self {
            Conventions::French => &[
                "janvier",
                "février",
                "mars",
                "avril",
                "mai",
                "juin",
                "juillet",
                "août",
                "septembre",
                "octobre",
                "novembre",
                "décembre",
            ],
            Conventions::English => &[
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ],
        }
    }

    /// The abbreviated names of the months, January first.
    pub fn short_months(self) -> &'static [&'static str; 12] {
        match self {
            Conventions::French => &[
                "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.",
                "nov.", "déc.",
            ],
            Conventions::English => &[
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
        }
    }

    /// Monday first.
    pub fn weekdays(self) -> &'static [&'static str; 7] {
        match self {
            Conventions::French => &[
                "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
            ],
            Conventions::English => &[
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ],
        }
    }

    /// The abbreviated names of the days, Monday first.
    pub fn short_weekdays(self) -> &'static [&'static str; 7] {
        match self {
            Conventions::French => &["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."],
            Conventions::English => &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        }
    }
}

/// What a cell of a table shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    /// No value.
    Empty,
    Text(String),
    /// A boolean: a check box, not editable.
    Check(bool),
}

impl Cell {
    /// The text of the cell, for the filter: none for an empty cell or a check box.
    pub fn text(&self) -> Option<&str> {
        match self {
            Cell::Text(text) => Some(text),
            Cell::Empty | Cell::Check(_) => None,
        }
    }
}

/// The default alignment of a type: numbers to the right, booleans and dates centred, texts and
/// enums to the left.
pub fn default_align(attr_type: AttrType) -> Align {
    match attr_type {
        AttrType::Int | AttrType::Float => Align::Right,
        AttrType::Boolean | AttrType::Date | AttrType::DateTime => Align::Center,
        AttrType::String | AttrType::Enum(_) => Align::Left,
    }
}

/// The default width of a column of a type, in points.
pub fn default_width(attr_type: AttrType) -> f32 {
    match attr_type {
        AttrType::String => 140.0,
        AttrType::Enum(_) => 120.0,
        AttrType::Int => 70.0,
        AttrType::Float => 80.0,
        AttrType::Boolean => 60.0,
        AttrType::Date => 100.0,
        AttrType::DateTime => 160.0,
    }
}

/// How the values of a column are shown: what the type alone does not tell.
// `PartialEq` without `Eq`: a value described may be an `f64`, and `NaN != NaN`.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueFormat {
    pub conventions: Conventions,
    /// The pattern of a date or date-time column; `None`: the default of the language.
    pub pattern: Option<DatePattern>,
    /// The labels of the literals of an enum column, in the order of the literals.
    pub literals: Vec<String>,
    /// The values shown by a text (the description of the attribute), with their texts in the
    /// language of the format: shown and read before any other formatting. A few entries: a
    /// linear search.
    pub texts: Vec<(OwnedValue, String)>,
}

impl ValueFormat {
    /// The cell of a value, on one line.
    pub fn cell(&self, value: Value<'_>) -> Cell {
        match value {
            Value::Unset => Cell::Empty,
            Value::Bool(b) => Cell::Check(b),
            other => Cell::Text(self.text(other, false)),
        }
    }

    /// The text of a value; with `keep_lines` false, a text on one line (each line break or
    /// tab becomes a space), as in a cell of a table. Empty for an absent value and for a
    /// boolean, which a check box shows.
    pub fn text(&self, value: Value<'_>, keep_lines: bool) -> String {
        if let Some(text) = self.described_text(value) {
            return if keep_lines {
                text.to_owned()
            } else {
                one_line(text)
            };
        }
        match value {
            Value::Unset | Value::Bool(_) => String::new(),
            Value::Str(text) if keep_lines => text.to_owned(),
            Value::Str(text) => one_line(text),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => format_float(f, self.conventions),
            Value::Enum(index) => usize::try_from(index)
                .ok()
                .and_then(|i| self.literals.get(i))
                .cloned()
                .unwrap_or_default(),
            Value::Date(date) => self.date_text(date, None),
            Value::DateTime(instant) => {
                // In UTC, whatever the time zone of the computer.
                let civil = Offset::UTC.to_datetime(instant);
                self.date_text(civil.date(), Some(civil))
            }
        }
    }

    /// The text of `value` if the description of its attribute cites it.
    fn described_text(&self, value: Value<'_>) -> Option<&str> {
        self.texts
            .iter()
            .find(|(described, _)| same_value(&described.as_value(), &value))
            .map(|(_, text)| text.as_str())
    }

    fn date_text(&self, date: Date, time: Option<DateTime>) -> String {
        let pattern = match &self.pattern {
            Some(pattern) => pattern,
            None => self.conventions.default_pattern(time.is_some()),
        };
        render(pattern, self.conventions, date, time)
    }

    /// Reads a text typed for a value of type `attr_type`: the inverse of [`ValueFormat::text`].
    ///
    /// A number, a date or a date-time is read without the spaces around it, and a blank text
    /// removes the value. The text of a value described by the attribute gives this value,
    /// before any other reading. A date is read in the pattern of the format if it is reversible
    /// ([`is_reversible`]), else in the default pattern of the language. A text is taken as is,
    /// and only an empty text removes it. A boolean and an enum are not typed: unreadable.
    pub fn read(&self, attr_type: AttrType, text: &str) -> Read {
        if let AttrType::String = attr_type {
            return if text.is_empty() {
                Read::Empty
            } else {
                Read::Value(OwnedValue::Str(text.to_owned()))
            };
        }
        let text = text.trim();
        if text.is_empty() {
            return Read::Empty;
        }
        // The text of a value described is read first, spaces around and case ignored, as the
        // check of `app.json` compares these texts.
        if !self.texts.is_empty() {
            let folded = folded_value_text(text);
            if let Some((value, _)) = self
                .texts
                .iter()
                .find(|(_, shown)| folded_value_text(shown) == folded)
            {
                return Read::Value(value.clone());
            }
        }
        let value = match attr_type {
            AttrType::Int => read_int(text).map(OwnedValue::Int),
            AttrType::Float => read_float(text, self.conventions).map(OwnedValue::Float),
            AttrType::Date => {
                read_date(self.reading_pattern(false), self.conventions, text).map(|(date, _)| {
                    // A date pattern has no time field: the time read is midnight, ignored.
                    OwnedValue::Date(date)
                })
            }
            AttrType::DateTime => read_date(self.reading_pattern(true), self.conventions, text)
                .and_then(|(date, time)| {
                    Offset::UTC
                        .to_timestamp(DateTime::from_parts(date, time))
                        .ok()
                })
                .map(OwnedValue::DateTime),
            AttrType::String | AttrType::Boolean | AttrType::Enum(_) => None,
        };
        value.map_or(Read::Unreadable, Read::Value)
    }

    /// The pattern a date is read in: the pattern of the format if it is reversible, else the
    /// default of the language.
    fn reading_pattern(&self, with_time: bool) -> &DatePattern {
        match &self.pattern {
            Some(pattern) if is_reversible(pattern, with_time) => pattern,
            _ => self.conventions.default_pattern(with_time),
        }
    }
}

/// What a typed text gives.
#[derive(Debug, Clone, PartialEq)]
pub enum Read {
    /// The text is not a value of the type: it is given up.
    Unreadable,
    /// A blank text: the value is removed.
    Empty,
    Value(OwnedValue),
}

/// `true` if a text rendered in `pattern` can be read back to the same date: the pattern has
/// the year on four digits, the month (in digits or in letters) and the day; for a date-time
/// (`with_time`), also the hour and the minutes.
pub fn is_reversible(pattern: &DatePattern, with_time: bool) -> bool {
    let has = |wanted: fn(Field) -> bool| {
        pattern
            .items()
            .iter()
            .any(|item| matches!(item, PatternItem::Field(field) if wanted(*field)))
    };
    let date = has(|f| f == Field::Year4)
        && has(|f| matches!(f, Field::Month { .. } | Field::MonthAbbr | Field::MonthFull))
        && has(|f| matches!(f, Field::Day { .. }));
    let time = !with_time
        || (has(|f| matches!(f, Field::Hour { .. })) && has(|f| matches!(f, Field::Minute { .. })));
    date && time
}

/// An integer: an optional sign, then digits only (no `_`, no separator of thousands), within
/// the bounds of an `i64`.
fn read_int(text: &str) -> Option<i64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // `from_str` accepts the sign itself, and refuses a number out of bounds.
    text.parse().ok()
}

/// A decimal: an optional sign, digits and at most one decimal separator, with one digit at
/// least, without exponent. The separator is the comma or the point in French, the point only
/// in English.
fn read_float(text: &str, conventions: Conventions) -> Option<f64> {
    let body = text.strip_prefix(['+', '-']).unwrap_or(text);
    let is_separator = |c: char| match conventions {
        Conventions::French => c == ',' || c == '.',
        Conventions::English => c == '.',
    };
    let separators = body.chars().filter(|&c| is_separator(c)).count();
    let digits = body.chars().filter(char::is_ascii_digit).count();
    if separators > 1 || digits == 0 || digits + separators != body.chars().count() {
        return None;
    }
    // Rust reads `1.`, `.5` and a sign; the separator becomes a point.
    let value: f64 = text.replace(',', ".").parse().ok()?;
    value.is_finite().then_some(value)
}

/// Reads a date, and a time if the pattern has time fields, field by field: the inverse of
/// [`render`]. A numeric field takes 1 to its number of digits (exactly 4 for `yyyy`); a name
/// of month is a full or abbreviated name of the language, without case or accents, with an
/// optional final point; a name of day is recognised and ignored; a literal text must be there
/// as is. Without a time field, the time is midnight.
fn read_date(pattern: &DatePattern, conventions: Conventions, text: &str) -> Option<(Date, Time)> {
    let mut rest = text;
    let (mut year, mut month, mut day) = (None, None, None);
    let (mut hour, mut minute, mut second, mut nanos) = (0, 0, 0, 0);
    for item in pattern.items() {
        let field = match item {
            PatternItem::Literal(literal) => {
                rest = rest.strip_prefix(literal.as_str())?;
                continue;
            }
            PatternItem::Field(field) => *field,
        };
        match field {
            Field::Year4 => year = Some(take_number(&mut rest, 4, 4)?),
            // `yy` is not reversible: such a pattern is never used for reading.
            Field::Year2 => return None,
            Field::Month { .. } => month = Some(take_number(&mut rest, 1, 2)?),
            Field::MonthAbbr | Field::MonthFull => {
                let index = take_name(&mut rest, conventions.months(), conventions.short_months())?;
                month = Some(i64::try_from(index).ok()? + 1);
            }
            Field::Day { .. } => day = Some(take_number(&mut rest, 1, 2)?),
            Field::WeekdayAbbr | Field::WeekdayFull => {
                take_name(
                    &mut rest,
                    conventions.weekdays(),
                    conventions.short_weekdays(),
                )?;
            }
            Field::Hour { .. } => hour = take_number(&mut rest, 1, 2)?,
            Field::Minute { .. } => minute = take_number(&mut rest, 1, 2)?,
            Field::Second { .. } => second = take_number(&mut rest, 1, 2)?,
            Field::Fraction { .. } => {
                let start = rest;
                let micros = take_number(&mut rest, 1, 6)?;
                // `12` read as a fraction is 0.12 s: the digits are completed to six.
                let read = start.len() - rest.len();
                let scale = 10_i64.pow(u32::try_from(6 - read).ok()?);
                nanos = micros * scale * 1000;
            }
        }
    }
    if !rest.is_empty() {
        return None;
    }
    let date = Date::new(
        i16::try_from(year?).ok()?,
        i8::try_from(month?).ok()?,
        i8::try_from(day?).ok()?,
    )
    .ok()?;
    let time = Time::new(
        i8::try_from(hour).ok()?,
        i8::try_from(minute).ok()?,
        i8::try_from(second).ok()?,
        i32::try_from(nanos).ok()?,
    )
    .ok()?;
    Some((date, time))
}

/// Takes `min` to `max` ASCII digits at the start of `rest`, as many as there are.
fn take_number(rest: &mut &str, min: usize, max: usize) -> Option<i64> {
    let count = rest
        .bytes()
        .take(max)
        .take_while(u8::is_ascii_digit)
        .count();
    if count < min {
        return None;
    }
    let (digits, after) = rest.split_at(count);
    *rest = after;
    digits.parse().ok()
}

/// Takes at the start of `rest` the longest name of `full` or `short`, compared after
/// [`fold`](crate::fold::fold), then an optional point. Returns the index of the name.
fn take_name(rest: &mut &str, full: &[&str], short: &[&str]) -> Option<usize> {
    let names: Vec<(usize, String)> = full
        .iter()
        .chain(short)
        .enumerate()
        .map(|(i, name)| {
            (
                i % full.len(),
                crate::fold::fold(name.trim_end_matches('.')),
            )
        })
        .collect();
    // Each start of `rest` that ends on a character, longest first: the input may have more
    // characters than the name (a decomposed accent), and a full name must win over its
    // abbreviation (`mars` over `mar.`).
    let ends = rest
        .char_indices()
        .map(|(i, _)| i)
        .skip(1)
        .chain([rest.len()]);
    let mut found = None;
    for end in ends.take(20) {
        let folded = crate::fold::fold(&rest[..end]);
        if let Some((index, _)) = names.iter().find(|(_, name)| *name == folded) {
            found = Some((*index, end));
        }
    }
    let (index, end) = found?;
    *rest = &rest[end..];
    *rest = rest.strip_prefix('.').unwrap_or(rest);
    Some(index)
}

/// A text on one line: each line break or tab becomes a space (`\r\n` gives one space).
pub(crate) fn one_line(text: &str) -> String {
    if !text.contains(['\n', '\r', '\t']) {
        return text.to_owned();
    }
    text.replace("\r\n", " ").replace(['\n', '\r', '\t'], " ")
}

/// A float with the fewest digits that represent it exactly, without exponent: Rust's `Display`
/// of `f64` does just that (`1.68`, `2`, `0.0000001`). The decimal separator follows the
/// language.
fn format_float(value: f64, conventions: Conventions) -> String {
    let text = value.to_string();
    match conventions {
        Conventions::French => text.replace('.', ","),
        Conventions::English => text,
    }
}

/// Renders a pattern for a date, and for its time if it is a date-time.
fn render(
    pattern: &DatePattern,
    conventions: Conventions,
    date: Date,
    time: Option<DateTime>,
) -> String {
    let mut out = String::new();
    // `write!` into a `String` cannot fail: its result is ignored with `let _`.
    let padded = |out: &mut String, value: i64, pad: bool| {
        let _ = if pad {
            write!(out, "{value:02}")
        } else {
            write!(out, "{value}")
        };
    };
    let month = usize::try_from(date.month() - 1).unwrap_or(0);
    let weekday = usize::try_from(date.weekday().to_monday_zero_offset()).unwrap_or(0);
    for item in pattern.items() {
        let field = match item {
            PatternItem::Literal(text) => {
                out.push_str(text);
                continue;
            }
            PatternItem::Field(field) => *field,
        };
        match field {
            Field::Year2 => padded(&mut out, i64::from(date.year()).rem_euclid(100), true),
            Field::Year4 => {
                let _ = write!(out, "{:04}", date.year());
            }
            Field::Month { padded: pad } => padded(&mut out, i64::from(date.month()), pad),
            Field::MonthAbbr => out.push_str(conventions.short_months()[month]),
            Field::MonthFull => out.push_str(conventions.months()[month]),
            Field::Day { padded: pad } => padded(&mut out, i64::from(date.day()), pad),
            Field::WeekdayAbbr => out.push_str(conventions.short_weekdays()[weekday]),
            Field::WeekdayFull => out.push_str(conventions.weekdays()[weekday]),
            // A date has no time fields: the check of `app.json` refuses them.
            Field::Hour { padded: pad } => {
                padded(&mut out, time.map_or(0, |t| i64::from(t.hour())), pad)
            }
            Field::Minute { padded: pad } => {
                padded(&mut out, time.map_or(0, |t| i64::from(t.minute())), pad)
            }
            Field::Second { padded: pad } => {
                padded(&mut out, time.map_or(0, |t| i64::from(t.second())), pad)
            }
            Field::Fraction { digits } => {
                // The fraction is truncated, as LDML does: the first `digits` of the six
                // digits of the microseconds.
                let micros = time.map_or(0, |t| t.subsec_nanosecond() / 1000);
                let six = format!("{micros:06}");
                out.push_str(&six[..usize::from(digits).min(6)]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format(conventions: Conventions, pattern: Option<&str>, with_time: bool) -> ValueFormat {
        ValueFormat {
            conventions,
            pattern: pattern.map(|p| DatePattern::parse(p, with_time).expect("pattern")),
            literals: Vec::new(),
            texts: Vec::new(),
        }
    }

    fn french() -> ValueFormat {
        format(Conventions::French, None, false)
    }

    fn english() -> ValueFormat {
        format(Conventions::English, None, false)
    }

    fn text(text: &str) -> Cell {
        Cell::Text(text.to_owned())
    }

    fn date(text: &str) -> Value<'static> {
        Value::Date(text.parse().expect("date"))
    }

    fn instant(text: &str) -> Value<'static> {
        Value::DateTime(text.parse().expect("instant"))
    }

    /// Scenario "Notes absentes": an absent value of any type is an empty cell.
    #[test]
    fn absent_value() {
        assert_eq!(french().cell(Value::Unset), Cell::Empty);
        assert_eq!(Cell::Empty.text(), None);
    }

    /// Scenario "Texte sur plusieurs lignes", and tabs.
    #[test]
    fn texts_on_one_line() {
        assert_eq!(
            french().cell(Value::Str("Ligne 1\nLigne 2")),
            text("Ligne 1 Ligne 2")
        );
        assert_eq!(french().cell(Value::Str("a\r\nb\tc")), text("a b c"));
        assert_eq!(french().cell(Value::Str("Dupont")), text("Dupont"));
    }

    /// The text of a value, with its line breaks kept (a text area) or not.
    #[test]
    fn texts_that_keep_their_lines() {
        let value = Value::Str("Ligne 1\nLigne 2");
        assert_eq!(french().text(value, true), "Ligne 1\nLigne 2");
        assert_eq!(french().text(value, false), "Ligne 1 Ligne 2");
        // The other types are shown as in a cell; an absent value and a boolean have no text.
        assert_eq!(french().text(Value::Float(1.68), true), "1,68");
        assert_eq!(french().text(Value::Unset, true), "");
        assert_eq!(french().text(Value::Bool(true), false), "");
    }

    /// Scenarios "Taille en français", "Taille en anglais" and "Grand entier".
    #[test]
    fn numbers() {
        assert_eq!(french().cell(Value::Float(1.68)), text("1,68"));
        assert_eq!(english().cell(Value::Float(1.68)), text("1.68"));
        assert_eq!(french().cell(Value::Int(1_234_567)), text("1234567"));
        assert_eq!(french().cell(Value::Int(-42)), text("-42"));
        // The fewest digits, without exponent.
        assert_eq!(english().cell(Value::Float(2.0)), text("2"));
        assert_eq!(english().cell(Value::Float(1e-7)), text("0.0000001"));
        assert_eq!(english().cell(Value::Float(1.7)), text("1.7"));
    }

    /// Scenario "Contact autorisé": a check box, without text for the filter.
    #[test]
    fn booleans() {
        assert_eq!(french().cell(Value::Bool(true)), Cell::Check(true));
        assert_eq!(Cell::Check(true).text(), None);
    }

    /// Scenario "Situation avec libellé": the label of the literal, given by the column.
    #[test]
    fn enums() {
        let format = ValueFormat {
            literals: vec!["Célibataire".into(), "Marié(e)".into()],
            ..french()
        };
        assert_eq!(format.cell(Value::Enum(1)), text("Marié(e)"));
    }

    /// Scenarios "Date de naissance" and "Inscription en UTC", and the English defaults.
    #[test]
    fn default_dates() {
        assert_eq!(french().cell(date("1985-03-12")), text("12/03/1985"));
        assert_eq!(english().cell(date("1985-03-12")), text("1985-03-12"));
        let registered = instant("2024-01-15T09:30:00Z");
        assert_eq!(french().cell(registered), text("15/01/2024 09:30:00"));
        assert_eq!(english().cell(registered), text("2024-01-15 09:30:00"));
        // An instant given with an offset is shown in UTC.
        assert_eq!(
            french().cell(instant("2024-01-15T23:30:00-02:00")),
            text("16/01/2024 01:30:00")
        );
    }

    /// Scenarios "Mois en toutes lettres" and "Même motif en anglais".
    #[test]
    fn month_in_full() {
        let value = date("1985-03-12");
        let pattern = Some("d MMMM yyyy");
        assert_eq!(
            format(Conventions::French, pattern, false).cell(value),
            text("12 mars 1985")
        );
        assert_eq!(
            format(Conventions::English, pattern, false).cell(value),
            text("12 March 1985")
        );
    }

    /// Scenario "Jour de la semaine et texte entre apostrophes".
    #[test]
    fn weekday_and_quoted_text() {
        let format = format(Conventions::French, Some("EEEE d MMM 'à' HH'h'mm"), true);
        assert_eq!(
            format.cell(instant("2024-01-15T09:30:00Z")),
            text("lundi 15 janv. à 09h30")
        );
        let format = ValueFormat {
            conventions: Conventions::English,
            ..format
        };
        assert_eq!(
            format.cell(instant("2024-01-15T09:30:00Z")),
            text("Monday 15 Jan à 09h30")
        );
    }

    /// Scenario "Microsecondes", and a truncated fraction.
    #[test]
    fn microseconds() {
        let value = instant("2026-11-23T10:15:30.123456Z");
        assert_eq!(
            format(Conventions::French, Some("HH:mm:ss.SSSSSS"), true).cell(value),
            text("10:15:30.123456")
        );
        assert_eq!(
            format(Conventions::French, Some("s.SSS"), true).cell(value),
            text("30.123")
        );
    }

    /// The other fields, with and without padding, and the abbreviated days.
    #[test]
    fn other_fields() {
        let value = instant("2005-07-03T04:05:06Z");
        assert_eq!(
            format(Conventions::French, Some("yy M d H m s EEE"), true).cell(value),
            text("05 7 3 4 5 6 dim.")
        );
        assert_eq!(
            format(Conventions::English, Some("EEE, MMM d yyyy"), true).cell(value),
            text("Sun, Jul 3 2005")
        );
    }

    /// Scenario "Alignements de l'annuaire", by type; and the default widths.
    #[test]
    fn default_alignments_and_widths() {
        assert_eq!(default_align(AttrType::Int), Align::Right);
        assert_eq!(default_align(AttrType::Float), Align::Right);
        assert_eq!(default_align(AttrType::Boolean), Align::Center);
        assert_eq!(default_align(AttrType::Date), Align::Center);
        assert_eq!(default_align(AttrType::DateTime), Align::Center);
        assert_eq!(default_align(AttrType::String), Align::Left);
        assert_eq!(default_width(AttrType::String), 140.0);
        assert_eq!(default_width(AttrType::DateTime), 160.0);
    }

    fn read_value(format: &ValueFormat, attr_type: AttrType, typed: &str) -> Read {
        format.read(attr_type, typed)
    }

    fn date_value(text: &str) -> Read {
        Read::Value(OwnedValue::Date(text.parse().expect("date")))
    }

    fn instant_value(text: &str) -> Read {
        Read::Value(OwnedValue::DateTime(text.parse().expect("instant")))
    }

    /// Scenarios "Entier saisi", "Décimal pour un entier" and "Entier trop grand".
    #[test]
    fn integers_read() {
        let read = |typed| read_value(&french(), AttrType::Int, typed);
        assert_eq!(read(" 3 "), Read::Value(OwnedValue::Int(3)));
        assert_eq!(read("-42"), Read::Value(OwnedValue::Int(-42)));
        assert_eq!(read("+7"), Read::Value(OwnedValue::Int(7)));
        assert_eq!(read("2,5"), Read::Unreadable);
        assert_eq!(read("99999999999999999999"), Read::Unreadable);
        assert_eq!(read("1_000"), Read::Unreadable);
        assert_eq!(read("+-1"), Read::Unreadable);
        assert_eq!(read("-"), Read::Unreadable);
        assert_eq!(read("abc"), Read::Unreadable);
    }

    /// Scenarios "Virgule en français", "Point en français", "Virgule en anglais" and
    /// "Exposant refusé".
    #[test]
    fn decimals_read() {
        let fr = |typed| read_value(&french(), AttrType::Float, typed);
        let en = |typed| read_value(&english(), AttrType::Float, typed);
        assert_eq!(fr("1,75"), Read::Value(OwnedValue::Float(1.75)));
        assert_eq!(fr("1.75"), Read::Value(OwnedValue::Float(1.75)));
        assert_eq!(en("1.75"), Read::Value(OwnedValue::Float(1.75)));
        assert_eq!(en("1,75"), Read::Unreadable);
        assert_eq!(fr("1e3"), Read::Unreadable);
        assert_eq!(fr("1,7,5"), Read::Unreadable);
        assert_eq!(fr("1 000"), Read::Unreadable);
        assert_eq!(fr(","), Read::Unreadable);
        assert_eq!(fr("-,5"), Read::Value(OwnedValue::Float(-0.5)));
        assert_eq!(fr("2"), Read::Value(OwnedValue::Float(2.0)));
        // No value that JSON cannot hold: neither `NaN` nor an infinity reaches the copy.
        assert_eq!(fr("inf"), Read::Unreadable);
        assert_eq!(en("NaN"), Read::Unreadable);
        assert_eq!(en(&format!("{}.0", "9".repeat(400))), Read::Unreadable);
    }

    /// The values described: shown by their text, and read from it first, spaces around and
    /// case ignored; the other values formatted and read as usual.
    #[test]
    fn values_described() {
        let format = ValueFormat {
            texts: vec![
                (OwnedValue::Int(-1), "*".into()),
                (OwnedValue::Int(0), "Aucun".into()),
            ],
            ..french()
        };
        assert_eq!(format.cell(Value::Int(-1)), text("*"));
        assert_eq!(format.cell(Value::Int(0)), text("Aucun"));
        assert_eq!(format.cell(Value::Int(2)), text("2"));
        assert_eq!(format.cell(Value::Unset), Cell::Empty);
        for typed in ["*", " * ", "aucun", " AUCUN "] {
            let expected = if typed.contains('*') { -1 } else { 0 };
            assert_eq!(
                format.read(AttrType::Int, typed),
                Read::Value(OwnedValue::Int(expected)),
                "{typed}"
            );
        }
        assert_eq!(
            format.read(AttrType::Int, "-1"),
            Read::Value(OwnedValue::Int(-1))
        );
        assert_eq!(format.read(AttrType::Int, " "), Read::Empty);
        assert_eq!(format.read(AttrType::Int, "aucune"), Read::Unreadable);
        // A decimal described: compared bit for bit, as the document does.
        let format = ValueFormat {
            texts: vec![(OwnedValue::Float(-1.0), "inconnue".into())],
            ..french()
        };
        assert_eq!(format.cell(Value::Float(-1.0)), text("inconnue"));
        assert_eq!(format.cell(Value::Float(-1.5)), text("-1,5"));
        // A text of several lines is put on one line in a cell, and kept in a text area.
        let format = ValueFormat {
            texts: vec![(OwnedValue::Int(-1), "sans\nlimite".into())],
            ..french()
        };
        assert_eq!(format.cell(Value::Int(-1)), text("sans limite"));
        assert_eq!(format.text(Value::Int(-1), true), "sans\nlimite");
    }

    /// Scenario "Taille vidée", and the other types.
    #[test]
    fn blank_texts() {
        assert_eq!(read_value(&french(), AttrType::Float, "  "), Read::Empty);
        assert_eq!(read_value(&french(), AttrType::Int, ""), Read::Empty);
        assert_eq!(read_value(&french(), AttrType::Date, " "), Read::Empty);
        assert_eq!(read_value(&french(), AttrType::DateTime, ""), Read::Empty);
        // A text is taken as is: only an empty text removes it.
        assert_eq!(read_value(&french(), AttrType::String, ""), Read::Empty);
        assert_eq!(
            read_value(&french(), AttrType::String, " a "),
            Read::Value(OwnedValue::Str(" a ".into()))
        );
        assert_eq!(
            read_value(&french(), AttrType::Boolean, "vrai"),
            Read::Unreadable
        );
    }

    /// Scenarios "Motif de l'annuaire" and "Année sur deux chiffres", and the other patterns.
    #[test]
    fn reversible_patterns() {
        let reversible = |text, with_time| {
            is_reversible(
                &DatePattern::parse(text, with_time).expect("pattern"),
                with_time,
            )
        };
        assert!(reversible("d MMMM yyyy", false));
        assert!(reversible("dd/MM/yyyy", false));
        assert!(reversible("EEE d MMM yyyy", false));
        assert!(!reversible("dd/MM/yy", false));
        assert!(!reversible("MMMM yyyy", false));
        assert!(reversible("dd/MM/yyyy H'h'mm", true));
        assert!(!reversible("dd/MM/yyyy HH", true));
        assert!(!reversible("dd/MM/yyyy", true));
        // The default patterns are reversible.
        for conventions in [Conventions::French, Conventions::English] {
            for with_time in [false, true] {
                assert!(is_reversible(
                    conventions.default_pattern(with_time),
                    with_time
                ));
            }
        }
        let format = format(Conventions::French, Some("dd/MM/yy"), false);
        assert_eq!(
            read_value(&format, AttrType::Date, "12/03/85"),
            Read::Unreadable
        );
        assert_eq!(
            read_value(&format, AttrType::Date, "12/03/1985"),
            date_value("1985-03-12")
        );
    }

    /// Scenarios "Mois en lettres", "Mois sans accent", "Chiffres non complétés", "Séparateur
    /// différent" and "Date qui n'existe pas".
    #[test]
    fn dates_read() {
        let in_full = format(Conventions::French, Some("d MMMM yyyy"), false);
        let read = |format: &ValueFormat, typed| read_value(format, AttrType::Date, typed);
        assert_eq!(read(&in_full, "3 AVRIL 1990"), date_value("1990-04-03"));
        assert_eq!(read(&in_full, "1 fevrier 1990"), date_value("1990-02-01"));
        assert_eq!(read(&in_full, " 12 mars 1985 "), date_value("1985-03-12"));
        // An abbreviated name, with or without its point; a decomposed accent.
        assert_eq!(read(&in_full, "1 févr. 1990"), date_value("1990-02-01"));
        assert_eq!(read(&in_full, "1 fevr 1990"), date_value("1990-02-01"));
        assert_eq!(
            read(&in_full, "1 de\u{301}cembre 1990"),
            date_value("1990-12-01")
        );
        assert_eq!(read(&in_full, "1 avrill 1990"), Read::Unreadable);
        assert_eq!(read(&french(), "3/4/1990"), date_value("1990-04-03"));
        assert_eq!(read(&french(), "03-04-1990"), Read::Unreadable);
        assert_eq!(read(&french(), "31/02/1990"), Read::Unreadable);
        assert_eq!(read(&french(), "12/03/85"), Read::Unreadable);
        assert_eq!(read(&french(), "12/03/1985x"), Read::Unreadable);
        assert_eq!(read(&english(), "1985-03-12"), date_value("1985-03-12"));
        // A name of day is recognised and ignored, even if it is not the day of the date.
        let with_day = format(Conventions::English, Some("EEE, MMM d yyyy"), false);
        assert_eq!(read(&with_day, "mon, Jul 3 2005"), date_value("2005-07-03"));
        assert_eq!(read(&with_day, "Xyz, Jul 3 2005"), Read::Unreadable);
    }

    /// Scenarios "Inscription en français", "Motif sans secondes" and "Heure hors bornes".
    #[test]
    fn date_times_read() {
        let fr = format(Conventions::French, None, true);
        let read = |format: &ValueFormat, typed| read_value(format, AttrType::DateTime, typed);
        assert_eq!(
            read(&fr, "20/01/2024 08:15:00"),
            instant_value("2024-01-20T08:15:00Z")
        );
        let short = format(Conventions::French, Some("dd/MM/yyyy H'h'mm"), true);
        assert_eq!(
            read(&short, "20/01/2024 8h15"),
            instant_value("2024-01-20T08:15:00Z")
        );
        assert_eq!(read(&fr, "20/01/2024 24:00:00"), Read::Unreadable);
        assert_eq!(read(&fr, "20/01/2024 08:60:00"), Read::Unreadable);
        assert_eq!(read(&fr, "20/01/2024"), Read::Unreadable);
        let micros = format(Conventions::French, Some("yyyy-MM-dd HH:mm:ss.SSS"), true);
        assert_eq!(
            read(&micros, "2026-11-23 10:15:30.12"),
            instant_value("2026-11-23T10:15:30.12Z")
        );
    }

    /// A date-time rendered then read back in each default pattern gives the same value.
    #[test]
    fn date_times_round_trip() {
        let instant: jiff::Timestamp = "2024-01-15T09:30:07Z".parse().expect("instant");
        for conventions in [Conventions::French, Conventions::English] {
            let format = format(conventions, None, true);
            let text = format.text(Value::DateTime(instant), false);
            assert_eq!(
                format.read(AttrType::DateTime, &text),
                Read::Value(OwnedValue::DateTime(instant)),
                "{text}"
            );
            let date: Date = "1985-03-12".parse().expect("date");
            let format = ValueFormat {
                pattern: None,
                ..format
            };
            let text = format.text(Value::Date(date), false);
            assert_eq!(
                format.read(AttrType::Date, &text),
                Read::Value(OwnedValue::Date(date))
            );
        }
    }

    #[test]
    fn conventions_of_languages() {
        assert_eq!(Conventions::of("fr"), Conventions::French);
        assert_eq!(Conventions::of("fr-CA"), Conventions::French);
        assert_eq!(Conventions::of("fr_FR"), Conventions::French);
        assert_eq!(Conventions::of("fra"), Conventions::English);
        assert_eq!(Conventions::of("en"), Conventions::English);
        assert_eq!(Conventions::of("de"), Conventions::English);
    }
}
