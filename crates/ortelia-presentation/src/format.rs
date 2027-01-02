//! The text shown for each type of value, in the current language, and the rendering of the
//! date patterns (parsed by `ortelia-config`).
//!
//! Two sets of conventions: French for `fr` (decimal comma, French names, `dd/MM/yyyy`), and
//! English for any other language for now. The names of the months and of the days come from
//! CLDR.

use std::borrow::Cow;
use std::fmt::Write;
use std::sync::LazyLock;

use jiff::Timestamp;
use jiff::civil::{Date, DateTime, Time};
use jiff::tz::Offset;
use ortelia_config::{
    Align, Color, Conversion, DatePattern, Field, PatternItem, decimals_like, folded_value_text,
    round_like,
};
use ortelia_model::document::{OwnedValue, same_value};
use ortelia_model::metamodel::{AttrType, Attribute, Coordinate};
use ortelia_model::value::Value;

use crate::units::{DataUnit, ShownUnit};
use dms::Precision;

mod dms;
mod list;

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

    fn decimal_separator(self) -> char {
        match self {
            Conventions::French => ',',
            Conventions::English => '.',
        }
    }

    /// `text`, a number written with a point, with the decimal separator of the language.
    fn of_number(self, text: String) -> String {
        match self {
            Conventions::French => text.replace('.', ","),
            Conventions::English => text,
        }
    }

    /// The text of `number` with `decimals` decimals, zeros included.
    pub(crate) fn fixed_text(self, number: f64, decimals: usize) -> String {
        self.of_number(rounded_text(number, decimals))
    }

    /// The pattern of a date (`with_time` false) or of a date-time in a file, in every language:
    /// `2026-12-31`, `2026-12-31 08:30:00`.
    pub(crate) fn file_pattern(with_time: bool) -> &'static DatePattern {
        // That of the display in English too.
        Conventions::English.default_pattern(with_time)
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

    /// `label`, that of a property of an object whose class has the label `class`:
    /// `Station : Nom`, `Station: Name`.
    pub(crate) fn of_class(self, class: &str, label: &str) -> String {
        match self {
            Conventions::French => format!("{class} : {label}"),
            Conventions::English => format!("{class}: {label}"),
        }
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
    /// A colour: a swatch, then its text.
    Color {
        color: Color,
        text: String,
    },
}

impl Cell {
    /// Its text, that of a boolean given by `boolean`; `None` without value.
    pub(crate) fn described(self, boolean: impl FnOnce(bool) -> Option<String>) -> Option<String> {
        match self {
            Cell::Empty => None,
            Cell::Text(text) | Cell::Color { text, .. } => Some(text),
            Cell::Check(checked) => boolean(checked),
        }
    }

    /// The text of the cell, for the filter: none for an empty cell or a check box.
    pub fn text(&self) -> Option<&str> {
        match self {
            Cell::Text(text) | Cell::Color { text, .. } => Some(text),
            Cell::Empty | Cell::Check(_) => None,
        }
    }
}

/// The default alignment of the values of `attribute`: that of its type, but for a list, which
/// reads as a text.
pub(crate) fn align_of(attribute: &Attribute) -> Align {
    default_align(attribute.single_type().unwrap_or(AttrType::String))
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

/// The default width of a column of geographic coordinates, in points: that of degrees, minutes and
/// seconds.
pub(crate) const COORDINATE_WIDTH: f32 = 120.0;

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
    /// The labels of the literals of an enum column, in the order of the literals; those of
    /// `false` and of `true` for booleans, which a list shows as texts.
    pub literals: Vec<String>,
    /// The values shown by a text (the description of the attribute), with their texts in the
    /// language of the format: shown and read before any other formatting. A few entries: a
    /// linear search.
    pub texts: Vec<(OwnedValue, String)>,
    /// `true` for a text that holds the code of a colour: its cells have a swatch.
    pub is_color: bool,
    /// For numbers shown in another unit than that of the model: how to convert them. The values
    /// described by `texts` are not converted.
    pub conversion: Option<Conversion>,
    /// What the numbers tell if they are geographic coordinates: `conversion` tells whether they are
    /// written in degrees, minutes and seconds.
    pub coordinate: Option<Coordinate>,
    /// The number of decimals of the numbers, zeros included; `None`: those that they need. A
    /// number typed, or written in a file, keeps them all.
    pub decimals: Option<usize>,
}

/// The significant digits of a number shown in another unit than its own: those of a measurement,
/// without the endless decimals of a conversion.
const SHOWN_DIGITS: i32 = 6;

/// What the values of a CSV file have of their own.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CsvTexts<'a> {
    /// The texts of `true` and of `false`.
    pub(crate) booleans: [&'a str; 2],
    /// What separates the decimals of a number.
    pub(crate) decimal: char,
}

impl ValueFormat {
    /// The format of values without option, in the language of `conventions`.
    pub(crate) fn plain(conventions: Conventions) -> ValueFormat {
        ValueFormat {
            conventions,
            pattern: None,
            literals: Vec::new(),
            texts: Vec::new(),
            is_color: false,
            conversion: None,
            coordinate: None,
            decimals: None,
        }
    }

    /// The text of `value` for a spreadsheet, its lines kept: a date in the only form that all of
    /// them read, `2026-12-31` or `2026-12-31 08:30:00`, in UTC.
    /// `conversion`: that of the unit of this value, if it is read in the data.
    pub(crate) fn csv_text(
        &self,
        value: Value<'_>,
        conversion: Option<Conversion>,
        texts: &CsvTexts<'_>,
    ) -> String {
        if let Value::List(list) = value {
            let conversion = conversion.or(self.conversion);
            return self.whole_list_text(list, conversion, |value| {
                self.csv_text(value, conversion, texts)
            });
        }
        if let Some(text) = self.described_text(value) {
            return text.to_owned();
        }
        let of_number = |number: f64| number.to_string().replace('.', &texts.decimal.to_string());
        if let Some(conversion) = conversion.or(self.conversion)
            && let Some(number) = self.complete(Some(conversion), value)
        {
            return of_number(number);
        }
        match value {
            Value::Bool(true) => texts.booleans[0].to_owned(),
            Value::Bool(false) => texts.booleans[1].to_owned(),
            Value::Float(number) => of_number(number),
            _ => {
                let with_time = matches!(value, Value::DateTime(_));
                self.text_in(Conventions::file_pattern(with_time), value, true)
            }
        }
    }

    /// The coordinate of the values that `conversion` gives in degrees, minutes and seconds.
    fn dms(&self, conversion: Option<Conversion>) -> Option<Coordinate> {
        let is_dms = conversion.is_some_and(Conversion::is_dms);
        self.coordinate.filter(|_| is_dms)
    }

    /// `true` if a cell shows fewer decimals than a number being typed.
    pub(crate) fn is_rounded(&self) -> bool {
        self.decimals.is_some() || self.dms(self.conversion).is_some()
    }

    /// The number of `value` converted by `conversion`, without the rounding of the decimals: with
    /// as many digits as a cell shows, unless the format declares its decimals, or for degrees,
    /// minutes and seconds, whose number is that of the degrees. `None` for another value.
    pub(crate) fn complete(&self, conversion: Option<Conversion>, value: Value<'_>) -> Option<f64> {
        let number = converted_number(value, conversion)?;
        Some(match (conversion, self.decimals) {
            (Some(_), None) if self.dms(conversion).is_none() => shown_number(number),
            _ => number,
        })
    }

    /// The text of the number of `value`, converted by `conversion` and rounded to the decimals of
    /// the format; `None` for another value.
    fn number_text(&self, conversion: Option<Conversion>, value: Value<'_>) -> Option<String> {
        if let Some(coordinate) = self.dms(conversion) {
            let precision = Precision::shown(self.decimals);
            let degrees = converted_number(value, conversion)?;
            return dms::text(degrees, coordinate, self.conventions, precision);
        }
        let Some(decimals) = self.decimals else {
            return self.complete_text(conversion, value);
        };
        let text = match (value, conversion) {
            // Exact, however large.
            (Value::Int(number), None) if decimals == 0 => number.to_string(),
            (Value::Int(number), None) => format!("{number}.{:0<decimals$}", ""),
            _ => rounded_text(self.complete(conversion, value)?, decimals),
        };
        Some(self.conventions.of_number(text))
    }

    /// [`ValueFormat::number_text`] with all its decimals.
    fn complete_text(&self, conversion: Option<Conversion>, value: Value<'_>) -> Option<String> {
        if let Some(coordinate) = self.dms(conversion) {
            let degrees = converted_number(value, conversion)?;
            return dms::text(degrees, coordinate, self.conventions, Precision::COMPLETE);
        }
        match (value, conversion) {
            (Value::Int(number), None) => Some(number.to_string()),
            _ => {
                let number = self.complete(conversion, value)?;
                Some(format_float(number, self.conventions))
            }
        }
    }

    /// What the tooltip of `value` tells, if it is not shown as it is: the number with all its
    /// decimals, then, if `conversion` converts it, that of the model. `symbols`: those of the unit
    /// shown and of that of the model.
    pub(crate) fn hint(&self, value: Value<'_>, unit: ShownUnit<'_>) -> Option<String> {
        let conversion = unit.conversion;
        if self.described_text(value).is_some() {
            return None;
        }
        let number = converted_number(value, conversion)?;
        let is_rounded = (self.decimals).is_some_and(|d| rounded_to(number, d) != number);
        if conversion.is_none() && !is_rounded {
            return None;
        }
        let complete = match self.dms(conversion) {
            Some(_) => self.complete_text(conversion, value)?,
            None => format_float(number, self.conventions),
        };
        let complete = with_unit(complete, unit.suffix());
        if conversion.is_none() {
            return Some(complete);
        }
        let of_model = with_unit(self.complete_text(None, value)?, unit.own);
        Some(format!("{complete} ({of_model})"))
    }

    /// The cell of a value, on one line.
    pub fn cell(&self, value: Value<'_>) -> Cell {
        match value {
            Value::Unset => Cell::Empty,
            Value::Bool(b) => Cell::Check(b),
            Value::Str(code) if self.is_color => {
                let text = self.text(value, false);
                match Color::from_css(code) {
                    Some(color) => Cell::Color { color, text },
                    None => Cell::Text(text),
                }
            }
            other => Cell::Text(self.text(other, false)),
        }
    }

    /// This format, for values that `conversion` converts to be shown.
    pub(crate) fn converted_by(&self, conversion: Option<Conversion>) -> Cow<'_, ValueFormat> {
        match conversion == self.conversion {
            true => Cow::Borrowed(self),
            false => Cow::Owned(ValueFormat {
                conversion,
                ..self.clone()
            }),
        }
    }

    /// The cell of a value whose unit `unit` is read in the data: converted, and followed by the
    /// symbol of the unit shown.
    pub(crate) fn cell_with(&self, value: Value<'_>, unit: DataUnit<'_>) -> Cell {
        if let Value::List(_) = value {
            let format = self.converted_by(unit.conversion());
            return Cell::Text(format.text_in_unit(value, unit.symbol()));
        }
        if self.described_text(value).is_some() {
            return self.cell(value);
        }
        let cell = match self.number_text(unit.conversion(), value) {
            Some(text) => Cell::Text(text),
            None => self.cell(value),
        };
        match (cell, unit.symbol()) {
            (Cell::Text(text), Some(symbol)) => Cell::Text(format!("{text} {symbol}")),
            (cell, _) => cell,
        }
    }

    /// The text of a value whose unit is that of the model, followed by `symbol`, that of the unit
    /// shown.
    pub(crate) fn text_in_unit(&self, value: Value<'_>, symbol: Option<&str>) -> String {
        let symbol = symbol.filter(|_| !self.is_described(value));
        with_unit(self.text(value, false), symbol)
    }

    /// [`ValueFormat::cell`], a date being written in `pattern`, if there is one.
    pub(crate) fn cell_in(&self, pattern: Option<&DatePattern>, value: Value<'_>) -> Cell {
        match (pattern, value) {
            (Some(pattern), Value::Date(_) | Value::DateTime(_) | Value::List(_)) => {
                Cell::Text(self.text_in(pattern, value, false))
            }
            _ => self.cell(value),
        }
    }

    /// The text of a value; with `keep_lines` false, a text on one line (each line break or
    /// tab becomes a space), as in a cell of a table. Empty for an absent value and for a
    /// boolean, which a check box shows.
    pub fn text(&self, value: Value<'_>, keep_lines: bool) -> String {
        if let Value::List(list) = value {
            return self.list_text(list, |value| self.text(value, keep_lines));
        }
        let with_time = matches!(value, Value::DateTime(_));
        let default = || self.conventions.default_pattern(with_time);
        let pattern = self.pattern.as_ref().unwrap_or_else(default);
        if self.is_rounded()
            && self.described_text(value).is_none()
            && let Some(text) = self.number_text(self.conversion, value)
        {
            return text;
        }
        self.text_in(pattern, value, keep_lines)
    }

    /// The text of `value` as it is typed: read back by [`ValueFormat::read`], whatever the pattern
    /// of the format, a number with all its decimals.
    pub fn typed_text(&self, value: Value<'_>) -> String {
        if let Value::List(list) = value {
            return self.list_text(list, |value| self.typed_text(value));
        }
        let with_time = matches!(value, Value::DateTime(_));
        self.text_in(self.reading_pattern(with_time), value, false)
    }

    /// [`ValueFormat::text`], a date being written in `pattern`, and a number with all its
    /// decimals.
    fn text_in(&self, pattern: &DatePattern, value: Value<'_>, keep_lines: bool) -> String {
        if let Some(text) = self.described_text(value) {
            return if keep_lines {
                text.to_owned()
            } else {
                one_line(text)
            };
        }
        if let Some(text) = self.complete_text(self.conversion, value) {
            return text;
        }
        match value {
            // The numbers are written above.
            Value::Unset | Value::Bool(_) | Value::Int(_) | Value::Float(_) => String::new(),
            Value::Str(text) if keep_lines => text.to_owned(),
            Value::Str(text) => one_line(text),
            Value::Enum(index) => usize::try_from(index)
                .ok()
                .and_then(|i| self.literals.get(i))
                .cloned()
                .unwrap_or_default(),
            Value::Date(date) => render(pattern, self.conventions, date, None),
            Value::DateTime(instant) => {
                // In UTC, whatever the time zone of the computer.
                let civil = Offset::UTC.to_datetime(instant);
                render(pattern, self.conventions, civil.date(), Some(civil))
            }
            Value::List(list) => {
                self.list_text(list, |value| self.text_in(pattern, value, keep_lines))
            }
        }
    }

    /// Reads `text`, a number in the unit shown, as a value of type `attr_type` in the unit of the
    /// model.
    fn read_converted(
        &self,
        conversion: Conversion,
        attr_type: AttrType,
        text: &str,
    ) -> Option<OwnedValue> {
        let number = conversion.inverse().convert(self.read_number(text)?);
        match attr_type {
            AttrType::Int => nearest_int(number.round()).map(OwnedValue::Int),
            _ => number.is_finite().then_some(OwnedValue::Float(number)),
        }
    }

    /// The number of `text`, in the unit shown: that of the degrees of a coordinate.
    fn read_number(&self, text: &str) -> Option<f64> {
        match self.dms(self.conversion) {
            Some(coordinate) => Some(dms::read(text, coordinate, self.conventions)?.degrees),
            None => read_float(text, self.conventions),
        }
    }

    /// The text `text` of an integer, without the zeros that [`ValueFormat::decimals`] adds.
    fn without_zeros<'t>(&self, text: &'t str) -> &'t str {
        let separators: &[char] = match self.conventions {
            Conventions::French => &[',', '.'],
            Conventions::English => &['.'],
        };
        match text.split_once(separators) {
            Some((whole, zeros)) if self.decimals.is_some() && zeros.bytes().all(|b| b == b'0') => {
                whole
            }
            _ => text,
        }
    }

    /// The text of `value` if the description of its attribute cites it.
    fn described_text(&self, value: Value<'_>) -> Option<&str> {
        self.texts
            .iter()
            .find(|(described, _)| same_value(&described.as_value(), &value))
            .map(|(_, text)| text.as_str())
    }

    /// The value described by `text`, spaces around and case ignored, as the check of `app.json`
    /// compares these texts.
    fn described_value(&self, text: &str) -> Option<&OwnedValue> {
        if self.texts.is_empty() {
            return None;
        }
        let folded = folded_value_text(text);
        (self.texts.iter())
            .find(|(_, shown)| folded_value_text(shown) == folded)
            .map(|(value, _)| value)
    }

    /// Reads a text typed for a value of type `attr_type`: the inverse of [`ValueFormat::text`].
    ///
    /// A number, a date or a date-time is read without the spaces around it, and a blank text
    /// removes the value. The text of a value described by the attribute gives this value,
    /// before any other reading. A date is read in the pattern of the format if it is reversible
    /// ([`is_reversible`]), else in the default pattern of the language. A text is taken as is,
    /// and only an empty text removes it. A boolean and an enum are not typed: unreadable. A number
    /// is read in the unit shown, and an integer is rounded to the nearest one in that of the
    /// model.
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
        if let Some(value) = self.described_value(text) {
            return Read::Value(value.clone());
        }
        if let (Some(conversion), AttrType::Int | AttrType::Float) = (self.conversion, attr_type) {
            return self
                .read_converted(conversion, attr_type, text)
                .map_or(Read::Unreadable, Read::Value);
        }
        let value = match attr_type {
            AttrType::Int => read_int(self.without_zeros(text)).map(OwnedValue::Int),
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

    /// Reads a text typed for a bound of values of type `attr_type`, as [`ValueFormat::read`]; a
    /// date-time may be given by its day alone, in the format of the column or in that of the
    /// language. The upper bound (`to`) of a date-time is the last instant written as it: the end
    /// of its day, of its minute or of its second. A number typed as the values are shown,
    /// converted or rounded, takes in all those shown as it.
    pub fn read_bound(&self, attr_type: AttrType, text: &str, to: bool) -> Read {
        let typed = text.trim();
        if typed.is_empty() || self.described_value(typed).is_some() {
            return self.read(attr_type, text);
        }
        match (attr_type, self.conversion) {
            (AttrType::DateTime, _) => {}
            (AttrType::Int | AttrType::Float, conversion)
                if conversion.is_some() || self.decimals.is_some() =>
            {
                let bound = self.read_number(typed).and_then(|number| {
                    let half = self.half_step(typed, number);
                    let bound = number + if to { half } else { -half };
                    model_bound(conversion, attr_type, bound, to)
                });
                return bound.map_or(Read::Unreadable, Read::Value);
            }
            _ => return self.read(attr_type, text),
        }
        let pattern = self.reading_pattern(true);
        let day = pattern.day_part();
        let day_of_language = self.conventions.default_pattern(false);
        let bound = |pattern: &DatePattern| {
            let (date, time) = read_date(pattern, self.conventions, typed)?;
            let instant = DateTime::from_parts(date, time);
            let instant = Offset::UTC.to_timestamp(instant).ok()?;
            if !to {
                return Some(instant);
            }
            let unit = pattern.unit();
            let micros = instant.as_microsecond();
            Timestamp::from_microsecond(micros - micros.rem_euclid(unit) + unit - 1).ok()
        };
        ([Some(pattern), day.as_ref(), Some(day_of_language)].into_iter())
            .flatten()
            .find_map(bound)
            .map_or(Read::Unreadable, |i| Read::Value(OwnedValue::DateTime(i)))
    }

    /// How far from `number`, a bound typed as `typed`, the values shown as it may be. A bound that
    /// is not written as they are is exact.
    fn half_step(&self, typed: &str, number: f64) -> f64 {
        if let Some(coordinate) = self.dms(self.conversion) {
            let typed = dms::read(typed, coordinate, self.conventions);
            let precision = Precision::shown(self.decimals);
            let is_shown = (typed.and_then(|typed| typed.second_decimals))
                .is_some_and(|decimals| decimals <= precision.decimals());
            return if is_shown {
                0.500_001 * precision.step()
            } else {
                0.0
            };
        }
        let Some(decimals) = self.decimals else {
            // A number with as many digits as those shown may be a value rounded.
            let shorter = round_like(number, number, SHOWN_DIGITS - 1);
            let is_rounded = shown_number(number) == number
                && (shorter != number || number.abs() >= 10_f64.powi(SHOWN_DIGITS - 1));
            // The half itself may be shown as the next number.
            return if is_rounded {
                0.499_99 * shown_step(number)
            } else {
                0.0
            };
        };
        let typed_decimals = (typed.split_once([',', '.'])).map_or(0, |(_, after)| after.len());
        // The half itself may be shown as this number: rather too many rows than one too few.
        if typed_decimals == decimals {
            0.500_001 * decimal_step(decimals)
        } else {
            0.0
        }
    }

    /// The text of `bound`, a bound of values of type `attr_type`, as it may be typed: with the
    /// decimals of the format if it is then read as the same bound.
    pub(crate) fn bound_text(&self, attr_type: AttrType, bound: Value<'_>, to: bool) -> String {
        let complete = self.typed_text(bound);
        let Some(number) = converted_number(bound, self.conversion) else {
            return complete;
        };
        // The bound is half a step away from the number typed.
        let typed = |step: f64| number + if to { -0.5 * step } else { 0.5 * step };
        let rounded = match (self.dms(self.conversion), self.decimals) {
            (Some(coordinate), decimals) => {
                let precision = Precision::shown(decimals);
                let degrees = typed(precision.step());
                dms::text(degrees, coordinate, self.conventions, precision).unwrap_or_default()
            }
            (None, Some(decimals)) => {
                let number = rounded_to(typed(decimal_step(decimals)), decimals);
                self.conventions.of_number(rounded_text(number, decimals))
            }
            (None, None) => return complete,
        };
        match self.read_bound(attr_type, &rounded, to) {
            Read::Value(read) if read.as_value() == bound => rounded,
            _ => complete,
        }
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

/// The number `value` converted by `conversion`, not rounded, whatever its type; `None` for a value
/// that is not a number.
#[inline]
pub(crate) fn converted_number(value: Value<'_>, conversion: Option<Conversion>) -> Option<f64> {
    let number = match value {
        // Exact up to 2^53: far beyond the digits shown.
        Value::Int(number) => number as f64,
        Value::Float(number) => number,
        _ => return None,
    };
    Some(conversion.map_or(number, |conversion| conversion.convert(number)))
}

/// `number`, converted, as it is shown: rounded, but for its integer part.
fn shown_number(number: f64) -> f64 {
    round_like(number, number, SHOWN_DIGITS)
}

/// `number` rounded to `decimals` decimals; never `-0`.
fn rounded_to(number: f64, decimals: usize) -> f64 {
    rounded_text(number, decimals).parse().unwrap_or(number)
}

/// The text of `number` rounded to `decimals` decimals, with a point: a half is rounded away from
/// zero, as one does by hand, and nothing has the sign of a zero.
fn rounded_text(number: f64, decimals: usize) -> String {
    let written = number.to_string();
    let is_half = (written.split_once('.'))
        .is_some_and(|(_, after)| after.len() == decimals + 1 && after.ends_with('5'));
    // The formatting rounds the exact value, just under or over the half that is written, and an
    // exact half to the even digit: the next number leaves no doubt.
    let number = match (is_half, number > 0.0) {
        (false, _) => number,
        (true, true) => number.next_up(),
        (true, false) => number.next_down(),
    };
    let text = format!("{number:.decimals$}");
    match text.strip_prefix('-') {
        Some(zero) if zero.bytes().all(|digit| matches!(digit, b'0' | b'.')) => zero.to_owned(),
        _ => text,
    }
}

/// The step between two numbers shown as large as `number`.
fn shown_step(number: f64) -> f64 {
    decimal_step(decimals_like(number, SHOWN_DIGITS))
}

/// The step between two numbers of `decimals` decimals.
fn decimal_step(decimals: usize) -> f64 {
    10_f64.powi(-i32::try_from(decimals).unwrap_or(0))
}

/// `text`, a number, followed by the symbol of its unit, if it has one.
fn with_unit(text: String, symbol: Option<&str>) -> String {
    match symbol {
        Some(symbol) => format!("{text} {symbol}"),
        None => text,
    }
}

/// The bound `bound` of the model, the greatest value if `is_max`, else the least one, as a message
/// quotes it in `unit`: rounded to the side that is accepted when it is typed.
pub(crate) fn quoted_bound(
    unit: ShownUnit<'_>,
    bound: f64,
    is_max: bool,
    conventions: Conventions,
) -> String {
    let Some(conversion) = unit.conversion else {
        return with_unit(format_float(bound, conventions), unit.suffix());
    };
    // The next number written, one `step` away, if it is out of the bound once it is typed.
    let accepted = |quoted: f64, step: f64| {
        let typed = conversion.inverse().convert(quoted);
        if is_max && typed > bound {
            quoted - step
        } else if !is_max && typed < bound {
            quoted + step
        } else {
            quoted
        }
    };
    let converted = conversion.convert(bound);
    if let Some(coordinate) = unit.coordinate.filter(|_| conversion.is_dms()) {
        let precision = Precision::shown(None);
        let step = precision.step();
        let quoted = accepted((converted / step).round() * step, step);
        if let Some(text) = dms::text(quoted, coordinate, conventions, precision) {
            return text;
        }
    }
    let quoted = shown_number(converted);
    let quoted = shown_number(accepted(quoted, shown_step(quoted)));
    with_unit(format_float(quoted, conventions), unit.suffix())
}

/// An integer held by an `f64`; `None` beyond the integers that it holds exactly.
fn nearest_int(number: f64) -> Option<i64> {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    // Within the bounds: the conversion only drops a fraction.
    (number.abs() <= EXACT).then_some(number as i64)
}

/// The bound `bound`, in the unit shown, as a value of type `attr_type` in that of the model; `to`:
/// the upper one.
fn model_bound(
    conversion: Option<Conversion>,
    attr_type: AttrType,
    bound: f64,
    to: bool,
) -> Option<OwnedValue> {
    let bound = conversion.map_or(bound, |conversion| conversion.inverse().convert(bound));
    match attr_type {
        AttrType::Int if to => nearest_int(bound.floor()).map(OwnedValue::Int),
        AttrType::Int => nearest_int(bound.ceil()).map(OwnedValue::Int),
        _ => bound.is_finite().then_some(OwnedValue::Float(bound)),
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
    conventions.of_number(value.to_string())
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
mod tests;
