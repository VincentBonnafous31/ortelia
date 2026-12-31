//! The chart view: the values of the objects of a list over time.
//!
//! [`ChartView`] holds the list, the points computed from it and the period shown. The points are
//! computed by [`ChartView::prepare`], once per revision, and only for a chart on the screen.
//! [`ChartRef`] is what the user interface reads: [`ChartRef::plot`] gives the lines, the
//! graduations and the bounds of the axes for the place that the chart has, and
//! [`ChartRef::reading`] the measurement under the pointer. The interface only draws them.
//!
//! The instants are numbers of seconds since 1970, in UTC, exact to a microsecond.

use std::collections::HashSet;
use std::ops::Range;

use jiff::Timestamp;
use jiff::tz::Offset;
use ortelia_config::{CheckedApp, CheckedChartView, CheckedGap, CheckedSeries, Conversion, SetId};
use ortelia_model::document::Document;
use ortelia_model::metamodel::{AttrType, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;

use crate::broker::Event;
use crate::format::{Conventions, ValueFormat, converted_number};
use crate::labels::{LabelLookup, with_unit};
use crate::list_path::ListPath;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::units::{Symbols, UnitSource};

mod ticks;

pub use ticks::Tick;

/// The room of the text of a graduation, in points: of the time, along the axis, and of a value,
/// from one to the next.
const TIME_ROOM: f32 = 90.0;
const VALUE_ROOM: f32 = 36.0;

/// The room of a marker, in points: below it, the measurements are a line without markers.
const MARKER_ROOM: f32 = 14.0;

/// The shortest period shown, in seconds.
const SHORTEST: f64 = 1.0;

/// The share of the period, and of the range of the values, left empty on each side.
const TIME_MARGIN: f64 = 0.02;
const VALUE_MARGIN: f64 = 0.08;

/// What the user interface asks of a chart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChartIntent {
    /// Shows a period `factor` times shorter, in which the instant `around` keeps its place: the
    /// wheel of the mouse.
    Zoom { around: f64, factor: f64 },
    /// Shows the period `by` seconds later: a drag.
    Move { by: f64 },
    /// Shows every measurement: a double click.
    ShowAll,
}

/// An interval of an axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub from: f64,
    pub to: f64,
}

impl Interval {
    pub(crate) fn new(from: f64, to: f64) -> Interval {
        Interval { from, to }
    }

    pub fn length(self) -> f64 {
        self.to - self.from
    }

    /// The least one that contains both.
    fn with(self, other: Interval) -> Interval {
        Interval::new(self.from.min(other.from), self.to.max(other.to))
    }

    /// Longer by `margin` on each side.
    fn widened(self, margin: f64) -> Interval {
        Interval::new(self.from - margin, self.to + margin)
    }

    /// At least [`SHORTEST`], around the same middle.
    fn lengthened(self) -> Interval {
        self.widened(((SHORTEST - self.length()) / 2.0).max(0.0))
    }

    /// Moved, or shortened, to stay in `limits`.
    fn within(self, limits: Interval) -> Interval {
        let length = self.length().min(limits.length());
        let from = self.from.max(limits.from).min(limits.to - length);
        Interval::new(from, from + length)
    }
}

/// A measurement.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    time: f64,
    /// In the unit of the axis.
    value: f64,
    object: ObjectId,
}

/// What a chart draws of its list.
#[derive(Debug, Clone, Default, PartialEq)]
struct Curve {
    /// In the order of time.
    points: Vec<Point>,
    /// The points that lines join, in order: each one belongs to a run, alone or not.
    runs: Vec<Range<usize>>,
    /// The gaps whose end is known, in the order of their beginnings.
    gaps: Vec<Interval>,
    /// From the first measurement or gap to the last one; `None` without measurement.
    extent: Option<Interval>,
    /// The symbol of the unit of the axis, and the conversion of the values to it.
    unit: Option<String>,
    conversion: Option<Conversion>,
}

/// The state of a chart view.
#[derive(Debug)]
pub struct ChartView {
    path: ListPath,
    series: CheckedSeries,
    gaps: Vec<CheckedGap>,
    /// The series has days, without hour.
    has_days: bool,
    /// The names of what places the points in time: the class received, the list and the date. By
    /// names, for they are compared with those of another model.
    axis_names: Vec<String>,

    // --- Texts, in the language and the units in force ---
    /// The label of the value.
    label: String,
    times: ValueFormat,
    values: ValueFormat,
    /// The symbols of the unit of the values, if it is not read in the data.
    symbols: Symbols,
    /// The units of the values, if they are read in the data.
    units: Option<UnitSource>,

    /// The period that the user chose; `None`: all of them.
    period: Option<Interval>,

    /// The one of `curve`.
    revision: Option<u64>,
    curve: Curve,
    /// The number of computations of `curve`, for the tests.
    #[cfg(test)]
    computations: usize,
}

impl ChartView {
    /// The chart of the view `view` of `app`. The labels are looked up by [`ChartView::relabel`], as
    /// at a change of language.
    pub(crate) fn new(
        app: &CheckedApp,
        view: &CheckedChartView,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> ChartView {
        let &[series] = &view.series[..] else {
            unreachable!("one series, checked by ortelia-config")
        };
        let lists = view.data.iter().map(|&list| model.reference(list).name());
        let axis_names = (view.from.map(|class| model.class(class).name()).into_iter())
            .chain(lists)
            .chain([model.attribute(series.x).name()])
            .map(str::to_owned)
            .collect();
        let mut chart = ChartView {
            path: ListPath::new(view.from, &view.data),
            series,
            gaps: view.gaps.clone(),
            has_days: model.attribute(series.x).attr_type() == AttrType::Date,
            axis_names,
            label: String::new(),
            times: ValueFormat::plain(Conventions::English),
            values: ValueFormat::plain(Conventions::English),
            symbols: Symbols::default(),
            units: None,
            period: None,
            revision: None,
            curve: Curve::default(),
            #[cfg(test)]
            computations: 0,
        };
        chart.relabel(app, model, lookup);
        chart
    }

    /// Takes the texts in the language and the units of `lookup`.
    pub(crate) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) {
        let CheckedSeries { class, x, y } = self.series;
        let conventions = Conventions::of(lookup.lang());
        let mut texts = |attr| {
            let feature = Feature::Attribute(attr);
            lookup.value_texts(app.feature_of(model, SetId::DEFAULT, class, feature))
        };
        (self.times.texts, self.values.texts) = (texts(x), texts(y));
        (self.times.conventions, self.values.conventions) = (conventions, conventions);
        self.label = lookup.attribute(class, y);
        let unit = lookup.unit(Feature::Attribute(y), None);
        self.values.conversion = unit.conversion;
        self.values.coordinate = unit.coordinate;
        self.symbols = unit.symbols();
        self.units = lookup.unit_source(Feature::Attribute(y));
        // The values are in the unit shown.
        self.revision = None;
    }

    /// Brings the chart up to date with the document; hidden by a tab, only the object that it
    /// starts from.
    pub(crate) fn prepare(&mut self, document: &Document, is_shown: bool) {
        self.path.locate(document.store());
        let revision = Some(document.revision());
        if is_shown && self.revision != revision {
            self.curve = self.computed(document.store());
            self.revision = revision;
            #[cfg(test)]
            {
                self.computations += 1;
            }
        }
    }

    /// The points of the list, the runs that they make and the gaps.
    fn computed(&self, store: &Store) -> Curve {
        let model = store.model();
        let CheckedSeries { class, x, y } = self.series;
        let mut measured: Vec<(f64, ObjectId)> = Vec::new();
        // The instants after which the line stops.
        let mut breaks: Vec<f64> = Vec::new();
        let mut gaps: Vec<Interval> = Vec::new();
        for obj in self.path.gather(store) {
            let of = store.class_of(obj);
            if model.is_subclass_of(of, class)
                && let Some(time) = seconds(store.get(obj, x))
            {
                measured.push((time, obj));
            }
            let declared = self
                .gaps
                .iter()
                .find(|gap| model.is_subclass_of(of, gap.class));
            if let Some(gap) = declared
                && let Some(start) = seconds(store.get(obj, gap.start))
            {
                breaks.push(start);
                let end = gap.end.and_then(|end| seconds(store.get(obj, end)));
                gaps.extend(
                    end.filter(|&end| end > start)
                        .map(|end| Interval::new(start, end)),
                );
            }
        }
        // Stable: two measurements of an instant keep the order of the list.
        measured.sort_by(|(a, _), (b, _)| a.total_cmp(b));

        // Read on a container, the unit is the same for all the objects of the list.
        let read = (self.units.as_ref().zip(measured.first()))
            .map(|(units, &(_, first))| units.of(store, first).shown());
        let unit = read.unwrap_or_else(|| self.symbols.with(self.values.conversion));
        let value = |obj| {
            converted_number(store.get(obj, y), unit.conversion).filter(|value| value.is_finite())
        };
        let mut points = Vec::with_capacity(measured.len());
        for (time, object) in measured {
            match value(object) {
                Some(value) => points.push(Point {
                    time,
                    value,
                    object,
                }),
                None => breaks.push(time),
            }
        }
        breaks.sort_by(f64::total_cmp);
        gaps.sort_by(|a, b| a.from.total_cmp(&b.from));
        Curve {
            runs: runs(&points, &breaks),
            extent: extent(&points, &gaps),
            points,
            gaps,
            unit: unit.suffix().map(str::to_owned),
            conversion: unit.conversion,
        }
    }

    /// Applies an event received from another widget: a chart whose list is that of an object
    /// received shows that of the objects of the event, all its period again. `true` if the chart
    /// shows the list of one of them.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
        if self.path.receive(event, store) {
            self.period = None;
            self.revision = None;
            self.curve = Curve::default();
        }
        (self.path.is_received() && self.path.holder(store).is_some())
            || (event.objects.iter()).any(|&obj| self.path.holds(store, obj))
    }

    /// `true` if the list is that of an object received, and none gave one.
    pub(crate) fn waits_for_start(&self) -> bool {
        self.path.waits_for_start()
    }

    pub(crate) fn apply(&mut self, intent: ChartIntent) {
        let (Some(extent), Some(shown)) = (self.extent(), self.shown()) else {
            return;
        };
        let asked = match intent {
            ChartIntent::ShowAll => extent,
            ChartIntent::Move { by } => Interval::new(shown.from + by, shown.to + by),
            ChartIntent::Zoom { around, factor } => {
                let length = (shown.length() / factor).max(SHORTEST);
                let before = (around - shown.from) / shown.length() * length;
                Interval::new(around - before, around - before + length)
            }
        };
        // Neither a wrong factor nor an endless move.
        if !(asked.from.is_finite() && asked.length() > 0.0) {
            return;
        }
        let asked = asked.within(extent);
        self.period = (asked.length() < extent.length()).then_some(asked);
    }

    /// The period of all the measurements; `None` without measurement.
    fn extent(&self) -> Option<Interval> {
        self.curve.extent.map(Interval::lengthened)
    }

    /// The period shown.
    fn shown(&self) -> Option<Interval> {
        let extent = self.extent()?;
        // The measurements may have changed since the user chose it.
        Some(self.period.map_or(extent, |period| period.within(extent)))
    }

    /// That of the axis: with a margin.
    fn axis(&self) -> Option<Interval> {
        let shown = self.shown()?;
        Some(shown.widened(shown.length() * TIME_MARGIN))
    }

    /// Takes the object from which the list of `old`, the chart of the view before the model or the
    /// configuration of the application changed, starts, by the `image` of their objects in
    /// `store`; and its period, that of the same instants of the same object.
    pub(crate) fn carry(
        &mut self,
        old: &ChartView,
        store: &Store,
        image: &dyn Fn(ObjectId) -> Option<ObjectId>,
    ) {
        let is_same = self.path.carry(&old.path, store, image);
        self.period = (old.period).filter(|_| is_same && self.axis_names == old.axis_names);
    }

    /// The chart, as the user interface reads it.
    pub(crate) fn read<'a>(
        &'a self,
        store: &'a Store,
        catalog: &'a Catalog,
        language: TextLanguage,
    ) -> ChartRef<'a> {
        ChartRef {
            chart: self,
            store,
            catalog,
            language,
        }
    }
}

/// From the first of `points` or of `gaps` to the last one; `None` without point.
fn extent(points: &[Point], gaps: &[Interval]) -> Option<Interval> {
    let points = Interval::new(points.first()?.time, points.last()?.time);
    Some(gaps.iter().fold(points, |all, &gap| all.with(gap)))
}

/// The runs of `points` that lines join: the line stops between two points if one of `breaks`, in
/// order, is at the first one or after it, and before the second one.
fn runs(points: &[Point], breaks: &[f64]) -> Vec<Range<usize>> {
    let mut runs = Vec::new();
    let mut breaks = breaks.iter().copied().peekable();
    let mut start = 0;
    for next in 1..points.len() {
        let (before, after) = (points[next - 1].time, points[next].time);
        while breaks.next_if(|&at| at < before).is_some() {}
        if breaks.next_if(|&at| at < after).is_some() {
            runs.push(start..next);
            start = next;
        }
    }
    if start < points.len() {
        runs.push(start..points.len());
    }
    runs
}

/// The instant of a date, at midnight, or of a date-time.
fn seconds(value: Value<'_>) -> Option<f64> {
    let instant = match value {
        Value::Date(day) => Offset::UTC.to_timestamp(day.at(0, 0, 0, 0)).ok()?,
        Value::DateTime(instant) => instant,
        _ => return None,
    };
    // Exact up to the year 2255, and to some microseconds beyond.
    Some(instant.as_microsecond() as f64 / 1e6)
}

/// What the interface draws of a chart, in its place.
#[derive(Debug, Clone, PartialEq)]
pub struct Plot {
    /// The bounds of the axes.
    pub time: Interval,
    pub values: Interval,
    /// The points of each line, `[time, value]`: those of the period, and one more at each end.
    pub lines: Vec<Vec<[f64; 2]>>,
    /// The measurements to mark: all of them if they have room, else those that no line joins.
    pub markers: Vec<[f64; 2]>,
    /// The gaps of the period.
    pub gaps: Vec<Interval>,
    pub time_ticks: Vec<Tick>,
    pub value_ticks: Vec<Tick>,
}

/// What a chart tells at an instant.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The place of the nearest measurement; `None` in a gap.
    pub at: Option<[f64; 2]>,
    /// Its value with its unit, or that there is none.
    pub value: String,
    /// Its instant, or the period of the gap.
    pub time: String,
}

/// A chart, as the user interface reads it. Prepared by [`ChartView::prepare`] for this frame.
#[derive(Clone, Copy)]
pub struct ChartRef<'a> {
    chart: &'a ChartView,
    store: &'a Store,
    catalog: &'a Catalog,
    language: TextLanguage,
}

impl ChartRef<'_> {
    /// `true` without measurement: the interface shows [`ChartRef::no_value`] instead of the axes.
    pub fn is_empty(&self) -> bool {
        self.chart.curve.points.is_empty()
    }

    /// « Aucune valeur ».
    pub fn no_value(&self) -> String {
        self.catalog.text(self.language, &Message::NoValue)
    }

    /// The label of the value, with its unit.
    pub fn title(&self) -> String {
        with_unit(self.chart.label.clone(), self.chart.curve.unit.as_deref())
    }

    /// The period shown, among the measurements; empty without measurement.
    pub fn period(&self) -> String {
        let (Some(shown), Some(measured)) = (self.chart.shown(), self.chart.curve.extent) else {
            return String::new();
        };
        // Not the margin given to a single instant.
        self.period_text(Interval::new(
            shown.from.max(measured.from),
            shown.to.min(measured.to),
        ))
    }

    fn period_text(&self, period: Interval) -> String {
        let (from, to) = (self.time_text(period.from), self.time_text(period.to));
        if from == to {
            return from;
        }
        format!("{from} – {to}")
    }

    /// `time` as a cell of a table writes an instant.
    fn time_text(&self, time: f64) -> String {
        let Ok(instant) = Timestamp::from_microsecond((time * 1e6).round() as i64) else {
            return String::new();
        };
        let value = match self.chart.has_days {
            true => Value::Date(Offset::UTC.to_datetime(instant).date()),
            false => Value::DateTime(instant),
        };
        self.chart.times.text(value, false)
    }

    /// The name of the chart, for a screen reader: its value, its period and the number of its
    /// measurements there.
    pub fn name(&self) -> String {
        let curve = &self.chart.curve;
        let count = (self.chart.shown()).map_or(0, |shown| points_in(&curve.points, shown).len());
        let (value, period) = (&self.title(), &self.period());
        let name = Message::ChartName {
            value,
            period,
            count,
        };
        self.catalog.text(self.language, &name)
    }

    /// What to draw in `width` by `height` points; `None` without measurement.
    pub fn plot(&self, width: f32, height: f32) -> Option<Plot> {
        let Curve {
            points, runs, gaps, ..
        } = &self.chart.curve;
        let time = self.chart.axis()?;
        let visible = points_in(points, time);
        // One more point on each side, towards which the lines go.
        let near = visible.start.saturating_sub(1)..(visible.end + 1).min(points.len());

        let first = runs.partition_point(|run| run.end <= near.start);
        let lines: Vec<&[Point]> = (runs[first..].iter())
            .take_while(|run| run.start < near.end)
            .map(|run| &points[run.start.max(near.start)..run.end.min(near.end)])
            .filter(|line| line.len() > 1)
            .collect();
        let alone = (runs[first..].iter())
            .take_while(|run| run.start < visible.end)
            .filter(|run| run.len() == 1 && visible.contains(&run.start))
            .map(|run| run.start);

        let values = values_of(&lines, alone.clone().map(|at| points[at].value), time)
            // Between two measurements that no line joins.
            .or_else(|| range_of(points.iter().map(|point| point.value)))?;
        let conventions = self.chart.values.conventions;
        let room = |size: f32, room: f32| (size / room).max(2.0) as usize;
        let place = |point: &Point| [point.time, point.value];
        let markers = if visible.len() as f32 * MARKER_ROOM <= width {
            points[visible].iter().map(place).collect()
        } else {
            let cell = |[at, value]: [f64; 2]| {
                let share = |range: Interval, at: f64, size: f32| {
                    ((at - range.from) / range.length() * f64::from(size) / 2.0) as i32
                };
                (share(time, at, width), share(values, value, height))
            };
            // Once for each spot of the screen, however many they are.
            let mut spots = HashSet::new();
            (alone.map(|at| place(&points[at])))
                .filter(|&marker| spots.insert(cell(marker)))
                .collect()
        };
        Some(Plot {
            time,
            values,
            lines: (lines.iter())
                .map(|line| line.iter().map(place).collect())
                .collect(),
            markers,
            gaps: (gaps.iter().copied())
                .filter(|gap| gap.from < time.to && time.from < gap.to)
                .collect(),
            time_ticks: ticks::time_ticks(
                time,
                room(width, TIME_ROOM),
                self.chart.has_days,
                conventions,
            ),
            value_ticks: ticks::value_ticks(values, room(height, VALUE_ROOM), conventions),
        })
    }

    /// What the chart tells at the instant `time` of the period: the gap there, else the nearest
    /// measurement of the period; `None` if the period has none.
    pub fn reading(&self, time: f64) -> Option<Reading> {
        let curve = &self.chart.curve;
        let gap = (curve.gaps.iter()).find(|gap| gap.from < time && time < gap.to);
        if let Some(&gap) = gap {
            return Some(Reading {
                at: None,
                value: self.no_value(),
                time: self.period_text(gap),
            });
        }
        let points = &curve.points[points_in(&curve.points, self.chart.axis()?)];
        let after = points.partition_point(|point| point.time < time);
        let near = &points[after.saturating_sub(1)..(after + 1).min(points.len())];
        // The first one if both are as near.
        let nearest =
            (near.iter()).min_by(|a, b| (a.time - time).abs().total_cmp(&(b.time - time).abs()))?;
        Some(Reading {
            at: Some([nearest.time, nearest.value]),
            value: self.value_text(nearest.object),
            time: self.time_text(nearest.time),
        })
    }

    /// The value of `obj` as a cell of a table writes it, always with its unit.
    fn value_text(&self, obj: ObjectId) -> String {
        let ChartView {
            series,
            values,
            curve,
            ..
        } = self.chart;
        let value = self.store.get(obj, series.y);
        let values = values.converted_by(curve.conversion);
        values.text_in_unit(value, curve.unit.as_deref())
    }
}

/// The ranks of the points, in the order of time, that `period` contains.
fn points_in(points: &[Point], period: Interval) -> Range<usize> {
    points.partition_point(|point| point.time < period.from)
        ..points.partition_point(|point| point.time <= period.to)
}

/// The range of the values that `time` shows, with a margin: those of `lines`, up to where they
/// enter it and leave it, and `alone`. `None` if there is none.
fn values_of(
    lines: &[&[Point]],
    alone: impl Iterator<Item = f64>,
    time: Interval,
) -> Option<Interval> {
    let at_edge = |a: &Point, b: &Point, edge: f64| {
        a.value + (b.value - a.value) * ((edge - a.time) / (b.time - a.time))
    };
    let of_line = |line: &&[Point]| {
        let line: &[Point] = line;
        let enters = match line {
            [a, b, ..] if a.time < time.from => Some(at_edge(a, b, time.from)),
            _ => None,
        };
        let leaves = match line {
            [.., a, b] if b.time > time.to => Some(at_edge(a, b, time.to)),
            _ => None,
        };
        let inside = line[points_in(line, time)].iter().map(|point| point.value);
        range_of(inside.chain(enters).chain(leaves))
    };
    let lines = lines.iter().filter_map(of_line);
    let range = (lines.chain(range_of(alone))).reduce(Interval::with)?;
    let length = range.length();
    let largest = range.from.abs().max(range.to.abs());
    let margin = if length > largest * 1e-9 {
        length * VALUE_MARGIN
    } else if largest > 0.0 {
        // The same value everywhere.
        largest * 0.05
    } else {
        1.0
    };
    Some(range.widened(margin))
}

fn range_of(values: impl Iterator<Item = f64>) -> Option<Interval> {
    values
        .map(|value| Interval::new(value, value))
        .reduce(Interval::with)
}

#[cfg(test)]
pub(crate) mod tests;
