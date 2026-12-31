//! The thresholds of a chart: their level in the unit of the axis, their text, and the axis that
//! extends as far as them.
//!
//! The unit of the measurements may be read in the data: whether a threshold measures the same
//! quantity is then only known here, sensor by sensor.

use ortelia_config::{CheckedThreshold, Color, ThresholdLevel};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use super::colors::color_of;
use super::{Interval, VALUE_MARGIN};
use crate::format::{ValueFormat, converted_number};
use crate::labels::LabelLookup;
use crate::tree::nearest_container;
use crate::units::{DataUnit, KnownUnits, name_in};

/// How many times longer the axis may become for the thresholds: the curve keeps half of the height.
const MOST_EXTENDED: f64 = 2.0;

/// A line drawn across a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct ThresholdLine {
    /// Its place on the axis of the values.
    pub value: f64,
    /// « Gel 0 °C ».
    pub text: String,
    /// That of its style; `None`: that of the theme.
    pub color: Option<Color>,
}

/// A threshold of the configuration.
#[derive(Debug, Clone)]
pub(super) struct Threshold {
    level: ThresholdLevel,
    color: Option<Color>,
    /// In the current language.
    label: String,
}

impl Threshold {
    /// Its label is looked up by [`Threshold::relabel`].
    pub(super) fn new(declared: &CheckedThreshold) -> Threshold {
        Threshold {
            level: declared.level.clone(),
            color: declared.style.and_then(color_of),
            label: String::new(),
        }
    }

    pub(super) fn relabel(&mut self, lookup: &mut LabelLookup<'_>) {
        self.label = match &self.level {
            ThresholdLevel::Fixed { label, .. } => lookup.key(label),
            &ThresholdLevel::Attribute { of, attr } => lookup.attribute(of, attr),
        };
    }

    /// Its value and the name of its unit, for the measurement `measured` and its neighbours;
    /// `None` if no object gives it. Without unit, the value is in that of the measurements.
    fn read<'s>(
        &'s self,
        store: &'s Store,
        measured: ObjectId,
    ) -> Option<(Value<'s>, Option<&'s str>)> {
        match &self.level {
            ThresholdLevel::Fixed { value, unit, .. } => {
                Some((Value::Float(*value), unit.as_deref()))
            }
            &ThresholdLevel::Attribute { of, attr } => {
                let giver = nearest_container(store, measured, of)?;
                let attribute = store.model().attribute(attr);
                let unit = match attribute.unit_from() {
                    Some(from) => name_in(store, giver, from),
                    None => attribute.unit(),
                };
                Some((store.get(giver, attr), unit))
            }
        }
    }
}

/// The unit of the measurements of a curve.
pub(super) struct MeasuredIn<'a> {
    /// In the data, or in the model.
    pub(super) own: DataUnit<'a>,
    /// Those of the catalogue, among which that of a threshold is looked up.
    pub(super) known: &'a KnownUnits,
    /// How the values are written.
    pub(super) format: &'a ValueFormat,
}

impl MeasuredIn<'_> {
    /// The lines of `thresholds` for the measurement `measured` and its neighbours: not those that
    /// have no value, or whose unit does not measure the same quantity.
    pub(super) fn lines(
        &self,
        thresholds: &[Threshold],
        store: &Store,
        measured: ObjectId,
    ) -> Vec<ThresholdLine> {
        let shown = self.own.shown();
        let line = |threshold: &Threshold| {
            let (read, unit) = threshold.read(store, measured)?;
            let unit = unit.map_or(self.own, |name| self.known.unit(Some(name)));
            if unit.group() != self.own.group() {
                return None;
            }
            let to_own = unit.to(self.own);
            let value = Value::Float(converted_number(read, to_own)?);
            let on_axis = converted_number(value, shown.conversion)?;
            // The last conversion is that of the format, which rounds what it converts.
            let (written, conversion) = match shown.conversion {
                None => (read, to_own),
                to_shown => (value, to_shown),
            };
            let format = self.format.converted_by(conversion);
            let text = format.text_in_unit(written, shown.suffix());
            on_axis.is_finite().then(|| ThresholdLine {
                value: on_axis,
                text: format!("{} {text}", threshold.label),
                color: threshold.color,
            })
        };
        thresholds.iter().filter_map(line).collect()
    }
}

/// The axis `alone`, that of the values of a curve, extended as far as the lines that leave it half
/// of the height at least: the nearest first, for a far one not to take the place of a near one.
pub(super) fn extended(alone: Interval, lines: &[ThresholdLine]) -> Interval {
    let margin = alone.length() * VALUE_MARGIN;
    let distance = |value: f64| (alone.from - value).max(value - alone.to).max(0.0);
    let mut values: Vec<f64> = lines.iter().map(|line| line.value).collect();
    values.sort_by(|&a, &b| distance(a).total_cmp(&distance(b)));
    values.into_iter().fold(alone, |axis, value| {
        let with = axis.with(Interval::new(value - margin, value + margin));
        if with.length() <= MOST_EXTENDED * alone.length() {
            with
        } else {
            axis
        }
    })
}
