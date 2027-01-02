//! Tests of the module `value`.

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

/// A list gives its values, in their order, whoever holds them; a single value is the only one.
#[test]
fn values_of_a_list() {
    let owned = vec![OwnedValue::Int(2), OwnedValue::Int(1), OwnedValue::Int(2)];
    let list = Value::List(Values::owned(&owned));
    let values: Vec<Value<'_>> = list.each().collect();
    assert_eq!(values, [Value::Int(2), Value::Int(1), Value::Int(2)]);
    assert_eq!(
        OwnedValue::from(list),
        OwnedValue::List(owned.clone().into())
    );
    assert_eq!(format!("{list:?}"), "List([Int(2), Int(1), Int(2)])");
    assert_eq!(
        Value::Str("a").each().collect::<Vec<_>>(),
        [Value::Str("a")]
    );
    assert_eq!(Value::Unset.each().count(), 0);
    assert_eq!(Value::List(Values::owned(&[])).or_unset(), Value::Unset);
}

/// A list makes neither the values read nor those of the journal larger than a text does.
#[test]
fn size_of_the_values() {
    assert_eq!(size_of::<Value<'_>>(), 24);
    assert_eq!(size_of::<OwnedValue>(), 24);
}
