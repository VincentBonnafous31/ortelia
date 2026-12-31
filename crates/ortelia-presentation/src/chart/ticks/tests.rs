//! Tests of the graduations (specification `chart-view`, « Axe du temps gradué » and « Axe des
//! valeurs ajusté »).

use super::*;

fn at(text: &str) -> f64 {
    text.parse::<Timestamp>().expect(text).as_microsecond() as f64 / 1e6
}

fn is_in(shown: Interval, tick: &Tick) -> bool {
    shown.from <= tick.at && tick.at <= shown.to
}

/// The texts of the graduations between two instants, `room` at most.
fn times(from: &str, to: &str, room: usize) -> Vec<String> {
    times_in(from, to, room, false, Conventions::French)
}

fn times_in(from: &str, to: &str, room: usize, days: bool, lang: Conventions) -> Vec<String> {
    let shown = Interval::new(at(from), at(to));
    let ticks = time_ticks(shown, room, days, lang);
    assert!(ticks.len() <= room, "{ticks:?}");
    assert!(ticks.iter().all(|tick| is_in(shown, tick)), "{ticks:?}");
    ticks.into_iter().map(|tick| tick.text).collect()
}

/// Scenario "Une journée".
#[test]
fn a_day() {
    let (from, to) = ("2026-12-31T12:00:00Z", "2027-01-01T12:00:00Z");
    let expected = ["12:00", "18:00", "1 janv. 2027", "06:00", "12:00"];
    assert_eq!(times(from, to, 8), expected);
    let english = times_in(from, to, 8, false, Conventions::English);
    assert_eq!(english[2], "1 Jan 2027");
}

/// Scenario "Une année".
#[test]
fn a_year() {
    assert_eq!(
        times("2026-11-01T00:00:00Z", "2027-03-01T00:00:00Z", 6),
        ["nov.", "déc.", "2027", "févr.", "mars"]
    );
    assert_eq!(
        times("2026-10-15T00:00:00Z", "2027-08-02T00:00:00Z", 6),
        ["2027", "avr.", "juil."]
    );
}

/// From the seconds to the centuries, each at a round instant of UTC.
#[test]
fn every_scale() {
    let day = |from: &str, to: &str, room| {
        times(
            &format!("2026-12-31T{from}Z"),
            &format!("2026-12-31T{to}Z"),
            room,
        )
    };
    assert_eq!(
        day("08:00:00.5", "08:00:03", 5),
        ["08:00:01", "08:00:02", "08:00:03"]
    );
    assert_eq!(
        day("08:59:20", "09:00:40", 7),
        ["08:59:30", "08:59:45", "09:00:00", "09:00:15", "09:00:30"]
    );
    assert_eq!(day("08:59:20", "09:12:00", 5), ["09:00", "09:05", "09:10"]);
    // The Mondays, then the quarters, the years and the centuries.
    assert_eq!(
        times("2026-12-01T00:00:00Z", "2026-12-31T00:00:00Z", 6),
        ["7 déc.", "14 déc.", "21 déc.", "28 déc."]
    );
    assert_eq!(
        times("2024-06-01T00:00:00Z", "2028-06-01T00:00:00Z", 6),
        ["2025", "2026", "2027", "2028"]
    );
    assert_eq!(
        times("1789-07-14T00:00:00Z", "2026-12-31T00:00:00Z", 4),
        ["1800", "1900", "2000"]
    );
}

/// The days of a `Date` have no hour, even close to one another.
#[test]
fn days_without_hour() {
    let (from, to) = ("2026-12-30T00:00:00Z", "2027-01-01T00:00:00Z");
    assert_eq!(
        times_in(from, to, 10, true, Conventions::French),
        ["30 déc.", "31 déc.", "1 janv. 2027"]
    );
}

/// At the ends of the calendar, nothing is lost but the graduations beyond them.
#[test]
fn ends_of_the_calendar() {
    let ticks = times("-009999-01-03T00:00:00Z", "9999-12-30T00:00:00Z", 5);
    assert_eq!(ticks, ["-5000", "0", "5000"]);
}

fn values(from: f64, to: f64, room: usize) -> Vec<String> {
    let shown = Interval::new(from, to);
    let ticks = value_ticks(shown, room, Conventions::French);
    assert!(ticks.iter().all(|tick| is_in(shown, tick)), "{ticks:?}");
    ticks.into_iter().map(|tick| tick.text).collect()
}

/// Scenario "Décimales", and the other steps.
#[test]
fn steps_of_the_values() {
    assert_eq!(values(11.9, 13.1, 3), ["12,0", "12,5", "13,0"]);
    assert_eq!(values(-3.0, 9.0, 4), ["0", "5"]);
    assert_eq!(values(-1.0, 1.0, 4), ["-1,0", "-0,5", "0,0", "0,5", "1,0"]);
    assert_eq!(
        values(990.0, 1032.0, 5),
        ["990", "1000", "1010", "1020", "1030"]
    );
    assert_eq!(values(0.0, 0.07, 4), ["0,00", "0,02", "0,04", "0,06"]);
    // Neither an endless list, nor graduations that are all the same.
    assert_eq!(values(1e17, 1e17 + 64.0, 8), [""; 0]);
    assert_eq!(values(5.0, 5.0, 8), [""; 0]);
}
