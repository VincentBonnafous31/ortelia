//! The date patterns of the columns: a subset of the LDML patterns (Unicode Technical Standard
//! #35), parsed when `app.json` is checked. The presentation layer renders them, with the names
//! of the months and days of the current language.
//!
//! A pattern is a sequence of fields (runs of one letter: `dd`, `MMMM`) and of literal texts.
//! Any ASCII letter is reserved for the fields: a letter outside the supported fields is an
//! error. A text between apostrophes is copied as is, and `''` gives an apostrophe.

use std::fmt;

/// A field of a date pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// `yy`: the last two digits of the year.
    Year2,
    /// `yyyy`: the year, on four digits at least.
    Year4,
    /// `M`, `MM`: the number of the month, with `MM` on two digits.
    Month { padded: bool },
    /// `MMM`: the abbreviated name of the month.
    MonthAbbr,
    /// `MMMM`: the full name of the month.
    MonthFull,
    /// `d`, `dd`: the day of the month.
    Day { padded: bool },
    /// `EEE`: the abbreviated name of the day of the week.
    WeekdayAbbr,
    /// `EEEE`: the full name of the day of the week.
    WeekdayFull,
    /// `H`, `HH`: the hour, 0 to 23.
    Hour { padded: bool },
    /// `m`, `mm`: the minute.
    Minute { padded: bool },
    /// `s`, `ss`: the second.
    Second { padded: bool },
    /// `S` to `SSSSSS`: the first 1 to 6 digits of the fraction of the second.
    Fraction { digits: u8 },
}

impl Field {
    /// `true` for the fields of the time of day, refused in the pattern of a date.
    pub fn is_time(self) -> bool {
        matches!(
            self,
            Field::Hour { .. }
                | Field::Minute { .. }
                | Field::Second { .. }
                | Field::Fraction { .. }
        )
    }

    /// The field written as a run of `count` letters `letter`, if it is supported.
    fn from_run(letter: char, count: usize) -> Option<Field> {
        let field = match (letter, count) {
            ('y', 2) => Field::Year2,
            ('y', 4) => Field::Year4,
            ('M', 1 | 2) => Field::Month { padded: count == 2 },
            ('M', 3) => Field::MonthAbbr,
            ('M', 4) => Field::MonthFull,
            ('d', 1 | 2) => Field::Day { padded: count == 2 },
            ('E', 3) => Field::WeekdayAbbr,
            ('E', 4) => Field::WeekdayFull,
            ('H', 1 | 2) => Field::Hour { padded: count == 2 },
            ('m', 1 | 2) => Field::Minute { padded: count == 2 },
            ('s', 1 | 2) => Field::Second { padded: count == 2 },
            // The guard keeps `count` within 1..=6, which fits in a u8.
            ('S', 1..=6) => Field::Fraction {
                digits: count as u8,
            },
            _ => return None,
        };
        Some(field)
    }
}

/// An element of a date pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternItem {
    Field(Field),
    /// A text copied as is.
    Literal(String),
}

/// A date pattern, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePattern {
    items: Vec<PatternItem>,
}

/// Why a date pattern is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternError {
    /// A run of letters that is not a supported field: `Q`, `yyy`, `EEEEE`.
    UnknownField(String),
    /// An apostrophe opens a text that no apostrophe closes.
    UnclosedQuote,
    /// A field of the time of day (`HH`, `mm`…) in the pattern of a date.
    TimeInDate(String),
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatternError::UnknownField(run) => write!(f, "unknown field `{run}`"),
            PatternError::UnclosedQuote => f.write_str("unclosed quote"),
            PatternError::TimeInDate(run) => {
                write!(f, "field `{run}` is a time, and the value is a date")
            }
        }
    }
}

impl DatePattern {
    /// Parses a pattern, for a date (`with_time` false: no time field) or a date-time.
    pub fn parse(text: &str, with_time: bool) -> Result<DatePattern, PatternError> {
        let mut items = Vec::new();
        // The literal text being read, pushed as one item before the next field.
        let mut literal = String::new();
        // A `Peekable` iterator, like a reader with a look-ahead of one character.
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' {
                // `''` outside a quoted text: an apostrophe.
                if chars.next_if_eq(&'\'').is_some() {
                    literal.push('\'');
                    continue;
                }
                // A quoted text, up to the closing apostrophe; `''` inside it is an apostrophe.
                loop {
                    match chars.next() {
                        None => return Err(PatternError::UnclosedQuote),
                        Some('\'') if chars.next_if_eq(&'\'').is_some() => literal.push('\''),
                        Some('\'') => break,
                        Some(other) => literal.push(other),
                    }
                }
            } else if c.is_ascii_alphabetic() {
                let mut count = 1;
                while chars.next_if_eq(&c).is_some() {
                    count += 1;
                }
                let run = c.to_string().repeat(count);
                let field =
                    Field::from_run(c, count).ok_or(PatternError::UnknownField(run.clone()))?;
                if field.is_time() && !with_time {
                    return Err(PatternError::TimeInDate(run));
                }
                if !literal.is_empty() {
                    items.push(PatternItem::Literal(std::mem::take(&mut literal)));
                }
                items.push(PatternItem::Field(field));
            } else {
                literal.push(c);
            }
        }
        if !literal.is_empty() {
            items.push(PatternItem::Literal(literal));
        }
        Ok(DatePattern { items })
    }

    /// The part of the pattern of a date-time that gives its day, from its first field to its last
    /// one; `None` without such a field, or if a field of the time is between them.
    pub fn day_part(&self) -> Option<DatePattern> {
        let is_day = |item: &PatternItem| matches!(item, PatternItem::Field(f) if !f.is_time());
        let is_time = |item: &PatternItem| matches!(item, PatternItem::Field(f) if f.is_time());
        let first = self.items.iter().position(is_day)?;
        let last = self.items.iter().rposition(is_day)?;
        let items = self.items[first..=last].to_vec();
        (!items.iter().any(is_time)).then_some(DatePattern { items })
    }

    /// What the pattern can tell apart, in microseconds: the unit of its finest field, a day
    /// without a field of the time.
    pub fn unit(&self) -> i64 {
        const DAY: i64 = 24 * 3_600_000_000;
        let unit = |item: &PatternItem| match item {
            PatternItem::Field(Field::Hour { .. }) => 3_600_000_000,
            PatternItem::Field(Field::Minute { .. }) => 60_000_000,
            PatternItem::Field(Field::Second { .. }) => 1_000_000,
            PatternItem::Field(Field::Fraction { digits }) => {
                10_i64.pow(6_u32.saturating_sub(u32::from(*digits)))
            }
            _ => DAY,
        };
        self.items.iter().map(unit).min().unwrap_or(DAY)
    }

    /// The fields and literal texts, in their order.
    pub fn items(&self) -> &[PatternItem] {
        &self.items
    }
}

#[cfg(test)]
mod tests;
