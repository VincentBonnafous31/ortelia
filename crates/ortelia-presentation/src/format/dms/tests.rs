//! Tests of the coordinates in degrees, minutes and seconds (specification `units`).

use super::*;
use Conventions::{English, French};
use Coordinate::{Latitude, Longitude};

fn shown(degrees: f64, coordinate: Coordinate) -> String {
    text(degrees, coordinate, French, Precision::shown(None)).expect("finite")
}

/// Scenarios "Longitude ouest", "Zéros" and "Arrondi des secondes".
#[test]
fn written() {
    for (degrees, coordinate, expected) in [
        (48.4442, Latitude, "48°26'39,12\" N"),
        (-4.4122, Longitude, "4°24'43,92\" W"),
        (-4.085, Longitude, "4°05'06\" W"),
        (47.999_999_99, Latitude, "48°00'00\" N"),
        (-33.5, Latitude, "33°30'00\" S"),
        (179.5, Longitude, "179°30'00\" E"),
        (0.0, Latitude, "0°00'00\" N"),
        (-0.000_000_1, Longitude, "0°00'00\" E"),
        // Out of the bounds of a latitude: the validation tells it.
        (95.0, Latitude, "95°00'00\" N"),
    ] {
        assert_eq!(shown(degrees, coordinate), expected);
    }
    let english = text(48.4442, Latitude, English, Precision::shown(None));
    assert_eq!(english.as_deref(), Some("48°26'39.12\" N"));
    for degrees in [f64::NAN, f64::INFINITY, 1e300] {
        assert_eq!(text(degrees, Latitude, French, Precision::COMPLETE), None);
    }
}

/// Requirement "Précision des secondes".
#[test]
fn precision() {
    let with = |decimals| text(48.5, Latitude, French, Precision::shown(Some(decimals)));
    assert_eq!(with(0).as_deref(), Some("48°30'00\" N"));
    assert_eq!(with(3).as_deref(), Some("48°30'00\" N"));
    assert_eq!(with(4).as_deref(), Some("48°30'00,0\" N"));
    assert_eq!(with(6).as_deref(), Some("48°30'00,000\" N"));
    assert_eq!(with(10).as_deref(), Some("48°30'00,0000000\" N"));
    // Halves of a hundredth of a second.
    for (seconds, expected) in [(12.345, "12,35"), (59.995, "00"), (0.005, "00,01")] {
        let shown = shown(seconds / 3600.0, Latitude);
        assert!(
            shown.ends_with(&format!("'{expected}\" N")),
            "{seconds}: {shown}"
        );
    }
    let complete = text(48.444_212_3, Latitude, French, Precision::COMPLETE);
    assert_eq!(complete.as_deref(), Some("48°26'39,1643\" N"));
}

/// Requirement "Saisie d'une coordonnée": the ways to write a coordinate.
#[test]
fn read_ways() {
    let near = |text: &str, coordinate, expected: f64| {
        let typed = read(text, coordinate, French).unwrap_or_else(|| panic!("{text}"));
        assert!(
            (typed.degrees - expected).abs() < 1e-11,
            "{text}: {typed:?}"
        );
    };
    for text in [
        "48°26'39,12\" N",
        "48°26'39.12\"n",
        "48° 26' 39,12''",
        "48 26 39,12 N",
        "N 48°26′39,12″",
        "+48º26’39,12”",
        " 48,4442 ",
        "48,4442° N",
    ] {
        near(text, Latitude, 48.4442);
    }
    for text in [
        "4°24'43,92\" W",
        "4 24 43,92 o",
        "-4,4122",
        "- 4°24'43,92\"",
    ] {
        near(text, Longitude, -4.4122);
    }
    near("48°30' S", Latitude, -48.5);
    near("48°30,5'", Latitude, 48.0 + 30.5 / 60.0);
    near("7 e", Longitude, 7.0);
}

/// Scenarios "Minutes impossibles" and "Mauvais hémisphère", and the other faults.
#[test]
fn unreadable() {
    for text in [
        "",
        "N",
        "°",
        "48°75' N",
        "48°26'60\"",
        "48°26' E",
        "-48°26' N",
        "48,5°26'",
        "48°26,5'3\"",
        "48°39\"",
        "26' N",
        "48'26\"",
        "48°26'39\"5",
        "48 26 39 12",
        "abc",
        "48°-26'",
        "N48N",
        "4_8",
    ] {
        assert_eq!(read(text, Latitude, French), None, "{text}");
    }
    assert_eq!(read("48,4442", Latitude, English), None);
}

/// The decimals of the seconds, for the bounds.
#[test]
fn decimals_of_the_seconds() {
    let decimals = |text| read(text, Latitude, French).expect(text).second_decimals;
    assert_eq!(decimals("48°26'39,12\" N"), Some(2));
    assert_eq!(decimals("48°26'39\" N"), Some(0));
    assert_eq!(decimals("48°26' N"), None);
    assert_eq!(decimals("48,4442"), None);
}
