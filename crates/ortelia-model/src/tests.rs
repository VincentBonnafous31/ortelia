//! Tests of the features of the libraries that the crate relies on.

/// jiff, built without its default features, still parses an RFC 3339 instant with
/// microseconds (task 1.1).
#[test]
fn jiff_parses_a_timestamp_without_default_features() {
    let instant: jiff::Timestamp = "2026-03-12T10:15:00.123456Z".parse().expect("timestamp");
    assert_eq!(instant.as_microsecond(), 1_773_310_500_123_456);
}
