//! Tests of the module `pattern`.

use super::*;
use Field::*;

fn field(f: Field) -> PatternItem {
    PatternItem::Field(f)
}

fn text(t: &str) -> PatternItem {
    PatternItem::Literal(t.to_owned())
}

fn items(pattern: &str, with_time: bool) -> Vec<PatternItem> {
    DatePattern::parse(pattern, with_time)
        .unwrap_or_else(|e| panic!("{pattern}: {e}"))
        .items
}

#[test]
fn day_month_year() {
    assert_eq!(
        items("dd/MM/yyyy", false),
        [
            field(Day { padded: true }),
            text("/"),
            field(Month { padded: true }),
            text("/"),
            field(Year4)
        ]
    );
}

/// Pattern of the scenario "Mois en toutes lettres".
#[test]
fn month_in_full() {
    assert_eq!(
        items("d MMMM yyyy", false),
        [
            field(Day { padded: false }),
            text(" "),
            field(MonthFull),
            text(" "),
            field(Year4)
        ]
    );
}

/// Pattern of the scenario "Jour de la semaine et texte entre apostrophes".
#[test]
fn weekday_and_quoted_text() {
    assert_eq!(
        items("EEEE d MMM 'à' HH'h'mm", true),
        [
            field(WeekdayFull),
            text(" "),
            field(Day { padded: false }),
            text(" "),
            field(MonthAbbr),
            text(" à "),
            field(Hour { padded: true }),
            text("h"),
            field(Minute { padded: true })
        ]
    );
}

/// Pattern of the scenario "Microsecondes", and the other fractions.
#[test]
fn fractions_of_seconds() {
    assert_eq!(
        items("HH:mm:ss.SSSSSS", true),
        [
            field(Hour { padded: true }),
            text(":"),
            field(Minute { padded: true }),
            text(":"),
            field(Second { padded: true }),
            text("."),
            field(Fraction { digits: 6 })
        ]
    );
    for digits in 1..=6u8 {
        let pattern = "S".repeat(usize::from(digits));
        assert_eq!(items(&pattern, true), [field(Fraction { digits })]);
    }
}

#[test]
fn other_fields() {
    assert_eq!(
        items("yy M d EEE H m s", true)
            .into_iter()
            .filter(|i| matches!(i, PatternItem::Field(_)))
            .collect::<Vec<_>>(),
        [
            field(Year2),
            field(Month { padded: false }),
            field(Day { padded: false }),
            field(WeekdayAbbr),
            field(Hour { padded: false }),
            field(Minute { padded: false }),
            field(Second { padded: false })
        ]
    );
}

/// `''` gives an apostrophe, outside or inside a quoted text; non-ASCII letters are text.
#[test]
fn apostrophes() {
    assert_eq!(items("''", false), [text("'")]);
    assert_eq!(items("'l''an' yyyy", false), [text("l'an "), field(Year4)]);
    assert_eq!(
        items("d'' é", false),
        [field(Day { padded: false }), text("' é")]
    );
    assert_eq!(items("'yyyy'", false), [text("yyyy")]);
    assert_eq!(items("", false), []);
}

/// Scenario "Lettre inconnue", and runs of a known letter of an unsupported length.
#[test]
fn unknown_letters() {
    assert_eq!(
        DatePattern::parse("dd/MM/yyyy Q", false),
        Err(PatternError::UnknownField("Q".into()))
    );
    for (pattern, run) in [
        ("yyy", "yyy"),
        ("y", "y"),
        ("MMMMM", "MMMMM"),
        ("ddd", "ddd"),
        ("E", "E"),
        ("SSSSSSS", "SSSSSSS"),
        ("a", "a"),
    ] {
        assert_eq!(
            DatePattern::parse(pattern, true),
            Err(PatternError::UnknownField(run.into())),
            "{pattern}"
        );
    }
}

/// An unclosed quoted text.
#[test]
fn unclosed_quote() {
    for pattern in ["'à", "dd 'h''", "'"] {
        assert_eq!(
            DatePattern::parse(pattern, true),
            Err(PatternError::UnclosedQuote),
            "{pattern}"
        );
    }
}

/// Scenario "Heure pour une date": the same pattern is valid for a date-time.
#[test]
fn time_in_a_date() {
    assert_eq!(
        DatePattern::parse("dd/MM/yyyy HH:mm", false),
        Err(PatternError::TimeInDate("HH".into()))
    );
    assert!(DatePattern::parse("dd/MM/yyyy HH:mm", true).is_ok());
    let message = PatternError::TimeInDate("HH".into()).to_string();
    assert!(message.contains("HH"), "{message}");
}

/// The unit of the finest field, wherever it is.
#[test]
fn unit_of_a_pattern() {
    for (text, unit) in [
        ("dd/MM/yyyy", 86_400_000_000),
        ("HH 'h' dd/MM/yyyy", 3_600_000_000),
        ("HH:mm dd/MM/yyyy", 60_000_000),
        ("dd/MM/yyyy HH:mm:ss", 1_000_000),
        ("dd/MM/yyyy HH:mm:ss.SSS", 1_000),
        ("HH:mm:ss.SSSSSS", 1),
        ("'jour'", 86_400_000_000),
    ] {
        let pattern = DatePattern::parse(text, true).expect("a pattern");
        assert_eq!(pattern.unit(), unit, "{text}");
    }
}

/// The day of the pattern of a date-time, wherever the time is.
#[test]
fn part_of_the_day() {
    let parse = |text| DatePattern::parse(text, true).expect("a pattern");
    let part = |text| parse(text).day_part();
    let day = Some(parse("dd/MM/yyyy"));
    for text in ["dd/MM/yyyy HH:mm", "HH:mm:ss 'le' dd/MM/yyyy", "dd/MM/yyyy"] {
        assert_eq!(part(text), day, "{text}");
    }
    assert_eq!(part("dd HH:mm MM/yyyy"), None);
    assert_eq!(part("HH:mm"), None);
}
