//! The graduations of the axes of a chart: at round instants for the time, at round numbers for the
//! values, with their texts.

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;

use super::Interval;
use crate::format::Conventions;

/// A graduation of an axis.
#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    /// Its place on the axis: seconds since 1970 for the time.
    pub at: f64,
    pub text: String,
}

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// In months.
const YEAR: i32 = 12;

/// The interval between two graduations of the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimeStep {
    /// Up to a week, from a Monday at midnight.
    Seconds(i64),
    /// From a month of January.
    Months(i32),
}

/// From the smallest one.
const TIME_STEPS: [TimeStep; 30] = [
    TimeStep::Seconds(1),
    TimeStep::Seconds(5),
    TimeStep::Seconds(15),
    TimeStep::Seconds(30),
    TimeStep::Seconds(MINUTE),
    TimeStep::Seconds(5 * MINUTE),
    TimeStep::Seconds(15 * MINUTE),
    TimeStep::Seconds(30 * MINUTE),
    TimeStep::Seconds(HOUR),
    TimeStep::Seconds(3 * HOUR),
    TimeStep::Seconds(6 * HOUR),
    TimeStep::Seconds(12 * HOUR),
    TimeStep::Seconds(DAY),
    TimeStep::Seconds(2 * DAY),
    TimeStep::Seconds(7 * DAY),
    TimeStep::Months(1),
    TimeStep::Months(3),
    TimeStep::Months(6),
    TimeStep::Months(YEAR),
    TimeStep::Months(2 * YEAR),
    TimeStep::Months(5 * YEAR),
    TimeStep::Months(10 * YEAR),
    TimeStep::Months(20 * YEAR),
    TimeStep::Months(50 * YEAR),
    TimeStep::Months(100 * YEAR),
    TimeStep::Months(200 * YEAR),
    TimeStep::Months(500 * YEAR),
    TimeStep::Months(1000 * YEAR),
    TimeStep::Months(2000 * YEAR),
    LONGEST,
];
const LONGEST: TimeStep = TimeStep::Months(5000 * YEAR);

impl TimeStep {
    /// The least number of seconds between two graduations.
    fn seconds(self) -> i64 {
        match self {
            TimeStep::Seconds(seconds) => seconds,
            TimeStep::Months(months) => {
                (i64::from(months / YEAR) * 365 + i64::from(months % YEAR) * 28) * DAY
            }
        }
    }

    /// The graduation at `second` (since 1970), or the first one after it.
    fn first_from(self, second: i64) -> Option<i64> {
        match self {
            TimeStep::Seconds(step) => {
                // 1970-01-05 was a Monday.
                let monday = 4 * DAY;
                let before = monday + (second - monday).div_euclid(step) * step;
                Some(before + if before < second { step } else { 0 })
            }
            TimeStep::Months(step) => {
                let before = month_rank(second)?.div_euclid(step) * step;
                // The first one may be before the calendar.
                (month_start(before).filter(|&start| start >= second))
                    .or_else(|| month_start(before + step))
            }
        }
    }

    /// The graduation after the one at `second`; `None` after the last year of the calendar.
    fn next(self, second: i64) -> Option<i64> {
        match self {
            TimeStep::Seconds(step) => Some(second + step),
            TimeStep::Months(step) => month_start(month_rank(second)? + step),
        }
    }

    /// The text of the graduation at `second`.
    fn text(self, second: i64, conventions: Conventions) -> Option<String> {
        let (day, [hour, minute, second]) = civil(second)?;
        let month = conventions.short_months()[usize::from(day.month().unsigned_abs()) - 1];
        let year = day.year();
        let day_text = || match (day.month(), day.day()) {
            (1, 1) => format!("1 {month} {year}"),
            (_, day) => format!("{day} {month}"),
        };
        Some(match self {
            TimeStep::Seconds(_) if [hour, minute, second] == [0; 3] => day_text(),
            TimeStep::Seconds(step) if step < MINUTE => {
                format!("{hour:02}:{minute:02}:{second:02}")
            }
            TimeStep::Seconds(_) => format!("{hour:02}:{minute:02}"),
            TimeStep::Months(_) if day.month() != 1 => month.to_owned(),
            TimeStep::Months(_) => year.to_string(),
        })
    }
}

/// The day of an instant in seconds since 1970, in UTC, and its hour, minute and second; `None` out
/// of the calendar.
fn civil(second: i64) -> Option<(Date, [i8; 3])> {
    let instant = Offset::UTC.to_datetime(Timestamp::from_second(second).ok()?);
    let time = [instant.hour(), instant.minute(), instant.second()];
    Some((instant.date(), time))
}

/// The rank of the month of an instant, from January of the year 0.
fn month_rank(second: i64) -> Option<i32> {
    let day = civil(second)?.0;
    Some(i32::from(day.year()) * 12 + i32::from(day.month()) - 1)
}

/// The instant of the beginning of the month of rank `rank`; `None` out of the calendar.
fn month_start(rank: i32) -> Option<i64> {
    let year = i16::try_from(rank.div_euclid(12)).ok()?;
    let month = i8::try_from(rank.rem_euclid(12)).ok()? + 1;
    let day = Date::new(year, month, 1).ok()?;
    let midnight = Offset::UTC.to_timestamp(day.at(0, 0, 0, 0)).ok()?;
    Some(midnight.as_second())
}

/// The graduations of the time in `shown`, `room` at most: at midnight or later units of the
/// calendar only if `days`.
pub(super) fn time_ticks(
    shown: Interval,
    room: usize,
    days: bool,
    conventions: Conventions,
) -> Vec<Tick> {
    let intervals = room.saturating_sub(1).max(1) as f64;
    let step = (TIME_STEPS.iter())
        .filter(|step| !days || step.seconds() >= DAY)
        .find(|step| step.seconds() as f64 * intervals >= shown.length())
        .copied()
        .unwrap_or(LONGEST);
    // Within i64: an instant of the calendar.
    let mut next = step.first_from(shown.from.ceil() as i64);
    let mut ticks = Vec::new();
    while let Some(second) = next.filter(|&second| second as f64 <= shown.to) {
        if let Some(text) = step.text(second, conventions) {
            ticks.push(Tick {
                at: second as f64,
                text,
            });
        }
        next = step.next(second);
    }
    ticks
}

/// The graduations of the values in `shown`, some `room` at most: 1, 2 or 5 times a power of ten
/// apart, with the decimals of this step.
pub(super) fn value_ticks(shown: Interval, room: usize, conventions: Conventions) -> Vec<Tick> {
    let least = shown.length() / room.max(1) as f64;
    let power = least.log10().floor();
    if !power.is_finite() {
        return Vec::new();
    }
    let exponent = power as i32;
    let (factor, exponent) = [1.0, 2.0, 5.0]
        .into_iter()
        .find(|factor| factor * 10_f64.powi(exponent) >= least)
        .map_or((1.0, exponent + 1), |factor| (factor, exponent));
    let step = factor * 10_f64.powi(exponent);
    let decimals = usize::try_from(-exponent).unwrap_or(0);
    let (first, last) = ((shown.from / step).ceil(), (shown.to / step).floor());
    // Beyond the integers that a number holds, the graduations would all be the same.
    if first.abs().max(last.abs()) > 9e15 {
        return Vec::new();
    }
    (first as i64..=last as i64)
        .map(|rank| {
            let at = rank as f64 * step;
            let text = conventions.fixed_text(at, decimals);
            Tick { at, text }
        })
        .collect()
}

#[cfg(test)]
mod tests;
