//! Tests of the module `format`.

use super::*;

fn format(conventions: Conventions, pattern: Option<&str>, with_time: bool) -> ValueFormat {
    ValueFormat {
        conventions,
        pattern: pattern.map(|p| DatePattern::parse(p, with_time).expect("pattern")),
        literals: Vec::new(),
        texts: Vec::new(),
        is_color: false,
        conversion: None,
        coordinate: None,
        decimals: None,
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

/// The format of values of the unit `from` shown in `to`, in French.
fn converted(from: &str, to: &str) -> ValueFormat {
    let catalog = ortelia_config::UnitCatalog::default();
    let find = |name: &str| catalog.find(name).expect("a unit of Ortelia");
    ValueFormat {
        conversion: catalog.conversion(find(from), find(to)),
        ..french()
    }
}

/// Scenarios "Nombre converti" and "Zéro converti".
#[test]
fn converted_numbers() {
    for (value, from, to, expected) in [
        (Value::Float(45.0), "deg", "rad", "0,785398"),
        (Value::Float(1_234_567.8), "m", "cm", "123456780"),
        (Value::Float(273.15), "K", "degC", "0"),
        (Value::Int(1250), "m", "km", "1,25"),
        (Value::Int(-3), "m", "cm", "-300"),
        (Value::Float(1.0 / 3.0), "m", "m", "0,3333333333333333"),
    ] {
        let format = converted(from, to);
        assert_eq!(format.text(value, false), expected, "{from} -> {to}");
        let texts = CsvTexts {
            booleans: ["x", ""],
            decimal: '.',
        };
        assert_eq!(
            format.csv_text(value, None, &texts),
            expected.replace(',', ".")
        );
    }
    let format = converted("m", "km");
    assert_eq!(format.cell(Value::Unset), Cell::Empty);
    assert_eq!(format.cell(Value::Str("12")), text("12"));
}

/// A value described by a text is shown and read by it, whatever the unit.
#[test]
fn described_value_not_converted() {
    let format = ValueFormat {
        texts: vec![(OwnedValue::Int(0), "niveau de la mer".into())],
        ..converted("m", "km")
    };
    assert_eq!(format.text(Value::Int(0), false), "niveau de la mer");
    assert_eq!(
        format.read(AttrType::Int, "Niveau de la mer"),
        Read::Value(OwnedValue::Int(0))
    );
    assert_eq!(format.text(Value::Int(500), false), "0,5");
}

/// What cannot be read, or held by an integer.
#[test]
fn converted_numbers_unreadable() {
    let format = converted("mm", "km");
    assert_eq!(format.read(AttrType::Int, "1 km"), Read::Unreadable);
    assert_eq!(format.read(AttrType::Int, " "), Read::Empty);
    assert_eq!(
        format.read(AttrType::Int, "99999999999999999"),
        Read::Unreadable
    );
    assert_eq!(
        format.read_bound(AttrType::Float, "x", true),
        Read::Unreadable
    );
}

/// A bound as precise as the values shown takes in those shown as it; a shorter one is exact.
#[test]
fn converted_bounds() {
    let read = |format: &ValueFormat, attr_type, text: &str| {
        [false, true].map(|to| match format.read_bound(attr_type, text, to) {
            Read::Value(OwnedValue::Float(number)) => number,
            Read::Value(OwnedValue::Int(number)) => number as f64,
            read => panic!("{read:?}"),
        })
    };
    let km = converted("m", "km");
    assert_eq!(read(&km, AttrType::Int, "1,2"), [1200.0, 1200.0]);
    assert_eq!(read(&km, AttrType::Float, "1,2"), [1200.0, 1200.0]);
    let [from, to] = read(&km, AttrType::Float, "1,23457");
    assert!(from < 1234.567 && 1234.567 < to, "{from} {to}");
    assert!(1234.55 < from && to < 1234.58, "{from} {to}");
    // Rounded to the integers inside.
    let cm = converted("cm", "km");
    assert_eq!(read(&cm, AttrType::Int, "1,23457"), [123_457.0, 123_457.0]);
    let km = converted("mm", "km");
    assert_eq!(
        read(&km, AttrType::Int, "1,23457"),
        [1_234_566.0, 1_234_574.0]
    );
    let [from, to] = read(&converted("km", "m"), AttrType::Float, "123457");
    assert!(from < 123.456_6 && 123.457_4 < to, "{from} {to}");
}

/// A half is rounded away from zero, whatever its binary value; the integers and the large numbers
/// keep their digits.
#[test]
fn rounded_texts() {
    for (number, decimals, expected) in [
        (1.25, 1, "1.3"),
        (-1.25, 1, "-1.3"),
        (1.005, 2, "1.01"),
        (1.015, 2, "1.02"),
        (2.5, 0, "3"),
        (1.249, 1, "1.2"),
        (-0.04, 1, "0.0"),
        (-0.0, 2, "0.00"),
        (1.2, 3, "1.200"),
        (1e15, 1, "1000000000000000.0"),
    ] {
        assert_eq!(rounded_text(number, decimals), expected, "{number}");
    }
}

/// Every integer keeps its digits, beyond those that a decimal holds.
#[test]
fn decimals_of_a_large_integer() {
    let format = ValueFormat {
        decimals: Some(2),
        ..french()
    };
    let value = Value::Int(9_007_199_254_740_993);
    assert_eq!(format.text(value, false), "9007199254740993,00");
    assert_eq!(format.typed_text(value), "9007199254740993");
}
