//! Tests of the module `report`.

use super::*;

fn row(implementation: &str, mode: &str, measure: Measure) -> Row {
    Row {
        implementation: implementation.into(),
        mode: mode.into(),
        measure: Some(measure),
    }
}

#[test]
fn line_round_trip() {
    let measure = Measure::new("C1", "temps de chargement", "ms", Some(12.5));
    assert_eq!(Measure::from_line(&measure.to_line()), Some(measure));
    let unavailable = Measure::new("M1", "pic de mémoire", "Mio", None);
    assert_eq!(
        Measure::from_line(&unavailable.to_line()),
        Some(unavailable)
    );
    assert_eq!(Measure::from_line("anything else"), None);
}

#[test]
fn report_from_rows() {
    let rows = vec![
        row(
            "v0",
            "stream",
            Measure::new("A1", "lecture au hasard", "ns", Some(3.21)),
        ),
        row(
            "store",
            "stream",
            Measure::new("C1", "temps de chargement", "ms", Some(1234.5)),
        ),
        row(
            "v0",
            "stream",
            Measure::new("C1", "temps de chargement", "ms", Some(987.0)),
        ),
        row(
            "store",
            "stream",
            Measure::new("M2r", "rapport", "×", Some(1.5)),
        ),
        row(
            "store",
            "stream",
            Measure::new("M2", "mémoire", "Mio", Some(150.0)),
        ),
    ];
    let text = markdown("reseau.json", &rows);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "## reseau.json");
    assert_eq!(
        lines[4],
        "| C1 | temps de chargement | Store | flux | 1234 | ms |"
    );
    assert_eq!(
        lines[5],
        "| C1 | temps de chargement | V0 (serde_json::Value) | flux | 987 | ms |"
    );
    assert!(lines[6].starts_with("| M2 |") && lines[7].starts_with("| M2r |"));
    assert_eq!(
        lines[8],
        "| A1 | lecture au hasard | V0 (serde_json::Value) | flux | 3.21 | ns |"
    );
    assert_eq!(lines.len(), 9);
}

#[test]
fn small_values_keep_three_digits() {
    assert_eq!(format_value(1234.5), "1234");
    assert_eq!(format_value(12.5), "12.5");
    assert_eq!(format_value(0.0183), "0.0183");
    assert_eq!(format_value(0.0004), "0.000400");
}

/// Scenario "Mémoire indisponible".
#[test]
fn report_with_memory_unavailable() {
    let rows = vec![
        row(
            "store",
            "stream",
            Measure::new("M1", "pic de mémoire", "Mio", None),
        ),
        row(
            "store",
            "stream",
            Measure::new("C1", "temps de chargement", "ms", Some(5.0)),
        ),
        Row {
            implementation: "v0".into(),
            mode: "buffer".into(),
            measure: None,
        },
    ];
    let text = markdown("f", &rows);
    assert!(
        text.contains("| M1 | pic de mémoire | Store | flux | non disponible | Mio |"),
        "{text}"
    );
    assert!(text.contains("| C1 | temps de chargement | Store | flux | 5 | ms |"));
    assert!(text.contains("| — | cas en échec | V0 (serde_json::Value) | tampon | échec | |"));
}
