//! The value of an attribute, as read from or written to a store, and the encoding of dates in
//! the 8 bytes of a store slot.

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
        }
    }
}

/// Reads a value written in its canonical form, that of the data files but for a literal
/// ([`parse_written`]), according to the type of its attribute: the text itself for `String`, a number written with a point for `Int`
/// and `Float` (`-1`, `1.5`), `true` or `false` for `Boolean`, an ISO 8601 date for `Date`
/// (`1985-03-12`), an RFC 3339 instant with an offset for `DateTime`, a literal name for an enum.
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
        _ => true,
    }
}

/// The text of a value of a base type in the form of the data files, as [`parse_canonical`]
/// reads it back; `None` for an absent value, or a literal, whose name its enum gives.
pub fn canonical_text(value: &Value<'_>) -> Option<String> {
    Some(match value {
        Value::Unset | Value::Enum(_) => return None,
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
mod tests {
    use super::*;
    use crate::test_support::{Names, directory_model};

    #[test]
    fn base_types_of_texts() {
        for (text, expected) in [
            ("2026-03-12", AttrType::Date),
            ("2026-03-12T10:00:00Z", AttrType::DateTime),
            ("2026-03-12T10:00:00+01:00", AttrType::DateTime),
            ("2026-03-12T10:00:00", AttrType::String),
            ("2026-03-12T10:00:00.123456789Z", AttrType::String),
            ("-000044-03-15", AttrType::Date),
            ("2026-02-30", AttrType::String),
            ("20260312", AttrType::String),
            ("12", AttrType::String),
            ("", AttrType::String),
        ] {
            assert_eq!(base_type_of_text(text), expected, "{text}");
        }
    }

    fn date(text: &str) -> Date {
        text.parse().expect("date")
    }

    fn instant(text: &str) -> Timestamp {
        text.parse().expect("instant")
    }

    /// Reads `text` as a value of the attribute `Personne.<attr>` of the directory.
    fn canonical<'a>(names: &Names, attr: &str, text: &'a str) -> Option<Value<'a>> {
        let attr_type = names
            .model
            .attribute(names.attr("Personne", attr))
            .attr_type();
        parse_canonical(&names.model, attr_type, text)
    }

    #[test]
    fn canonical_values_of_each_type() {
        let names = Names::new(&directory_model());
        assert_eq!(
            canonical(&names, "nom", "Dupont"),
            Some(Value::Str("Dupont"))
        );
        // A data type keeps the reading of its base type.
        assert_eq!(canonical(&names, "notes", "a\nb"), Some(Value::Str("a\nb")));
        assert_eq!(
            canonical(&names, "nombre_enfants", "-1"),
            Some(Value::Int(-1))
        );
        assert_eq!(canonical(&names, "taille", "1.5"), Some(Value::Float(1.5)));
        assert_eq!(canonical(&names, "taille", "2"), Some(Value::Float(2.0)));
        assert_eq!(
            canonical(&names, "contact_autorise", "true"),
            Some(Value::Bool(true))
        );
        assert_eq!(
            canonical(&names, "date_naissance", "1985-03-12"),
            Some(Value::Date(date("1985-03-12")))
        );
        assert_eq!(
            canonical(&names, "inscription", "2026-03-12T10:15:00+01:00"),
            Some(Value::DateTime(instant("2026-03-12T09:15:00Z")))
        );
        assert_eq!(
            canonical(&names, "situation", "MARIE"),
            Some(Value::Enum(1))
        );
    }

    #[test]
    fn unreadable_canonical_values() {
        let names = Names::new(&directory_model());
        assert_eq!(canonical(&names, "nombre_enfants", "zéro"), None);
        assert_eq!(canonical(&names, "nombre_enfants", "1.5"), None);
        // The canonical form has a point, never a comma.
        assert_eq!(canonical(&names, "taille", "1,5"), None);
        assert_eq!(canonical(&names, "contact_autorise", "oui"), None);
        assert_eq!(canonical(&names, "date_naissance", "12/03/1985"), None);
        // An instant without an offset is ambiguous.
        assert_eq!(
            canonical(&names, "inscription", "2026-03-12T10:15:00"),
            None
        );
        assert_eq!(canonical(&names, "situation", "Marié(e)"), None);
    }

    #[test]
    fn dates_round_trip() {
        for text in [
            "1985-03-12",
            "2026-12-31",
            "0000-01-01",
            "-000044-03-15",
            "-009999-01-01",
            "9999-12-31",
        ] {
            assert_eq!(decode_date(encode_date(date(text))), date(text), "{text}");
        }
    }

    #[test]
    fn date_codes_keep_the_chronological_order() {
        let dates = [
            "-009999-01-01",
            "-000044-03-15",
            "-000001-12-31",
            "0000-01-01",
            "0001-01-01",
            "1985-03-12",
            "1985-03-13",
            "1985-04-01",
            "9999-12-31",
        ];
        let codes: Vec<i64> = dates.iter().map(|t| encode_date(date(t))).collect();
        assert!(codes.windows(2).all(|w| w[0] < w[1]), "{codes:?}");
    }

    #[test]
    fn instants_round_trip() {
        for text in [
            "2026-03-12T10:15:00.123456Z",
            "1970-01-01T00:00:00Z",
            "1969-12-31T23:59:59.999999Z",
            "-000044-03-15T12:00:00.000001Z",
        ] {
            let value = instant(text);
            assert!(is_whole_microsecond(value), "{text}");
            assert_eq!(decode_datetime(encode_datetime(value)), value, "{text}");
        }
    }

    #[test]
    fn instant_codes_keep_the_chronological_order() {
        let instants = [
            "-000044-03-15T12:00:00Z",
            "1969-12-31T23:59:59.999999Z",
            "1970-01-01T00:00:00Z",
            "2026-03-12T10:15:00.123456Z",
            "2026-03-12T10:15:00.123457Z",
        ];
        let codes: Vec<i64> = instants
            .iter()
            .map(|t| encode_datetime(instant(t)))
            .collect();
        assert!(codes.windows(2).all(|w| w[0] < w[1]), "{codes:?}");
    }

    #[test]
    fn nanoseconds_are_not_whole_microseconds() {
        assert!(!is_whole_microsecond(instant(
            "2026-03-12T10:15:00.123456789Z"
        )));
        assert!(!is_whole_microsecond(instant(
            "1969-12-31T23:59:59.999999999Z"
        )));
    }
}
