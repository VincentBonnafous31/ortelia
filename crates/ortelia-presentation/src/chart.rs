//! The chart view: the values of the objects of a list over time.
//!
//! [`ChartView`] holds the list, the points computed from it and the period shown. The points are
//! computed by [`ChartView::prepare`], once per revision, and only for a chart on the screen.
//! [`ChartRef`] is what the user interface reads: [`ChartRef::plot`] gives the lines, the
//! graduations and the bounds of the axes for the place that the chart has, and
//! [`ChartRef::reading`] the measurement under the pointer. The interface only draws them.
//!
//! The selection (module `selection`) is that of a table whose rows would be the measurements and
//! the gaps, in the order of time.
//!
//! The thresholds (module `thresholds`) and the colours of the points (module `colors`) are computed
//! with the points.
//!
//! The instants are numbers of seconds since 1970, in UTC, exact to a microsecond.

use std::ops::Range;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::tz::Offset;
use ortelia_config::{
    CheckedApp, CheckedChartView, CheckedGap, CheckedSeries, Color, Conversion, SetId,
};
use ortelia_model::document::Document;
use ortelia_model::metamodel::{AttrType, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;

use crate::broker::Event;
use crate::format::{Conventions, ValueFormat, converted_number};
use crate::labels::{LabelLookup, with_unit};
use crate::list_path::ListPath;
use crate::selection::{RowSelection, VisibleRows};
use crate::texts::{Catalog, Message, TextLanguage};
use crate::units::{DataUnit, KnownUnits, name_in};
use colors::ColoredRanks;
use thresholds::{MeasuredIn, Threshold};

mod colors;
mod thresholds;
mod ticks;

pub use thresholds::ThresholdLine;
pub use ticks::Tick;

/// The room of the text of a graduation, in points: of the time, along the axis, and of a value,
/// from one to the next.
const TIME_ROOM: f32 = 90.0;
const VALUE_ROOM: f32 = 36.0;

/// The room of a marker, in points: below it, the measurements are a line without markers.
const MARKER_ROOM: f32 = 14.0;

/// The room of the ring of a measurement selected, in points: one ring for all those of the same
/// square of this side.
const RING_ROOM: f32 = 8.0;

/// The most rings drawn: beyond, they overlap and hide the line; thousands of them would take more
/// time to draw than all the rest.
const MAX_RINGS: usize = 30;

/// The room of a measurement that no line joins, in points, as for a ring.
const SPOT_ROOM: f32 = 2.0;

/// The room of a coloured measurement, in points, as for a ring: less than its size, for their places
/// to be as true as those of the line.
const COLORED_ROOM: f32 = 4.0;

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
    /// A click at the instant `at`, on what [`ChartRef::reading`] tells there; `toggle` for
    /// Ctrl+click, which adds or removes it, `range` for Shift+click, which selects all that is
    /// between the last click and this one. With both, `range` wins.
    Click { at: f64, toggle: bool, range: bool },
    /// A click on the button "Follow selection".
    ToggleFollow,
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

    /// The same length, `by` later.
    fn moved(self, by: f64) -> Interval {
        Interval::new(self.from + by, self.to + by)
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

/// An object that has an instant and no value, where the line stops: a measurement without value,
/// or a gap.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Blank {
    time: f64,
    /// The end of a gap, if it is known.
    end: Option<f64>,
    object: ObjectId,
}

impl Blank {
    /// The band of a gap whose end is known.
    fn band(&self) -> Option<Interval> {
        Some(Interval::new(self.time, self.end?))
    }
}

/// What a chart draws of its list.
#[derive(Debug, Clone, Default, PartialEq)]
struct Curve {
    /// In the order of time.
    points: Vec<Point>,
    /// The points that lines join, in order: each one belongs to a run, alone or not.
    runs: Vec<Range<usize>>,
    /// In the order of time.
    blanks: Vec<Blank>,
    /// From the first point or blank to the last one; `None` without point.
    extent: Option<Interval>,
    /// The points that have a colour of their own, in the order to draw them.
    colored: Vec<ColoredRanks>,
}

/// What the axis of the values is for the measurements drawn.
#[derive(Debug, Clone, Default, PartialEq)]
struct ValueAxis {
    /// The symbol of its unit, and the conversion of the values to it.
    unit: Option<String>,
    conversion: Option<Conversion>,
    /// Near or far, in its unit.
    thresholds: Vec<ThresholdLine>,
}

impl Curve {
    /// The objects with their instants: the points, then the blanks.
    fn dated(&self) -> impl Iterator<Item = (f64, ObjectId)> + '_ {
        let points = self.points.iter().map(|point| (point.time, point.object));
        points.chain((self.blanks.iter()).map(|blank| (blank.time, blank.object)))
    }

    /// The colour of the point `rank`; `None`: that of the line.
    fn color(&self, rank: usize) -> Option<Color> {
        let mut colored = self.colored.iter();
        let own = colored.find(|colored| colored.ranks.binary_search(&rank).is_ok());
        own.map(|colored| colored.color)
    }
}

/// What the pointer shows of a chart.
enum Pointed {
    /// The rank of a point.
    Point(usize),
    /// A gap, with its band.
    Gap(Interval, ObjectId),
}

/// The objects of a chart in the order of time: its rows, for the selection.
struct TimeRows(Vec<ObjectId>);

impl VisibleRows for TimeRows {
    fn object_at(&self, row: usize) -> Option<ObjectId> {
        self.0.get(row).copied()
    }

    fn row_of(&self, obj: ObjectId) -> Option<usize> {
        self.0.iter().position(|&other| other == obj)
    }
}

/// What is selected of a curve: the ranks of its points and of its blanks, in order.
#[derive(Debug)]
struct Marked {
    points: Vec<usize>,
    blanks: Vec<usize>,
}

/// The state of a chart view.
#[derive(Debug)]
pub struct ChartView {
    path: ListPath,
    series: CheckedSeries,
    gaps: Vec<CheckedGap>,
    /// With their labels.
    thresholds: Vec<Threshold>,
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
    /// The units of the catalogue; `None` for a chart that is never drawn.
    known_units: Option<Arc<KnownUnits>>,

    /// The period that the user chose; `None`: all of them.
    period: Option<Interval>,

    selection: RowSelection,
    /// The revision for which the selection was last freed from the objects removed.
    checked: Option<u64>,
    /// The button "Follow selection"; `None` without the button.
    follow: Option<bool>,
    /// The moves of the current row of the selection that the period followed.
    revealed: u64,
    /// What is selected of `curve`; `None` once one of them changed.
    marked: Option<Marked>,

    /// The one of `curve` and of `axis`.
    revision: Option<u64>,
    curve: Curve,
    axis: ValueAxis,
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
        let [series] = &view.series[..] else {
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
            series: series.clone(),
            gaps: view.gaps.clone(),
            thresholds: view.thresholds.iter().map(Threshold::new).collect(),
            has_days: model.attribute(series.x).attr_type() == AttrType::Date,
            axis_names,
            label: String::new(),
            times: ValueFormat::plain(Conventions::English),
            values: ValueFormat::plain(Conventions::English),
            known_units: None,
            period: None,
            selection: RowSelection::default(),
            checked: None,
            follow: view.follow_selection,
            revealed: 0,
            marked: None,
            revision: None,
            curve: Curve::default(),
            axis: ValueAxis::default(),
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
        let CheckedSeries { class, x, y, .. } = self.series;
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
        self.known_units = lookup.number_units(y);
        for threshold in &mut self.thresholds {
            threshold.relabel(lookup);
        }
        // The values are in the unit shown.
        self.revision = None;
    }

    /// Brings the chart up to date with the document; hidden by a tab, only the object that it
    /// starts from and its selection. The event of the new selection, if objects removed left it.
    pub(crate) fn prepare(&mut self, document: &Document, is_shown: bool) -> Option<Event> {
        let store = document.store();
        self.path.locate(store);
        let revision = Some(document.revision());
        let mut event = None;
        if self.checked != revision {
            self.checked = revision;
            let path = &self.path;
            if (self.selection).retain_alive(&|obj| path.holds(store, obj)) {
                event = Some(self.selection_event(store));
            }
        }
        if !is_shown {
            return event;
        }
        if self.revision != revision {
            (self.curve, self.axis) = self.computed(store);
            self.revision = revision;
            self.marked = None;
            #[cfg(test)]
            {
                self.computations += 1;
            }
        }
        if self.marked.is_none() {
            self.marked = Some(self.marks());
        }
        self.follow_current();
        event
    }

    /// Finds what is selected of the curve.
    fn marks(&self) -> Marked {
        let Curve { points, blanks, .. } = &self.curve;
        Marked {
            points: (0..points.len())
                .filter(|&rank| self.selection.contains(points[rank].object))
                .collect(),
            blanks: (0..blanks.len())
                .filter(|&rank| self.selection.contains(blanks[rank].object))
                .collect(),
        }
    }

    /// Moves the period just enough to show the instant of the current row of the selection, once
    /// for each time that the selection asks to show it.
    fn follow_current(&mut self) {
        let moves = self.selection.cursor_moves();
        if moves == self.revealed {
            return;
        }
        self.revealed = moves;
        let Some(cursor) = self.selection.cursor() else {
            return;
        };
        let time = (self.curve.dated()).find_map(|(time, obj)| (obj == cursor).then_some(time));
        if let Some(time) = time {
            self.show(|shown| {
                shown.moved((time - shown.from).min(0.0) + (time - shown.to).max(0.0))
            });
        }
    }

    /// The points of the list, the runs that they make, what interrupts them and their colours; and
    /// their axis.
    fn computed(&self, store: &Store) -> (Curve, ValueAxis) {
        let model = store.model();
        let CheckedSeries {
            class,
            x,
            y,
            ref style,
        } = self.series;
        let mut measured: Vec<(f64, ObjectId)> = Vec::new();
        let mut blanks: Vec<Blank> = Vec::new();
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
                let end = gap.end.and_then(|end| seconds(store.get(obj, end)));
                blanks.push(Blank {
                    time: start,
                    end: end.filter(|&end| end > start),
                    object: obj,
                });
            }
        }
        // Stable: two measurements of an instant keep the order of the list.
        measured.sort_by(|(a, _), (b, _)| a.total_cmp(b));

        // Read on a container, the unit is the same for all the objects of the list.
        let first = measured.first().map(|&(_, first)| first);
        let name = match model.attribute(y).unit_from() {
            Some(from) => first.and_then(|first| name_in(store, first, from)),
            None => model.attribute(y).unit(),
        };
        let known = self.known_units.as_deref();
        let own = known.map_or_else(DataUnit::default, |known| known.unit(name));
        let unit = own.shown();
        let thresholds = first.zip(known).map(|(first, known)| {
            let format = &self.values;
            let measured_in = MeasuredIn { own, known, format };
            measured_in.lines(&self.thresholds, store, first)
        });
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
                None => blanks.push(Blank {
                    time,
                    end: None,
                    object,
                }),
            }
        }
        blanks.sort_by(|a, b| a.time.total_cmp(&b.time));
        let objects = points.iter().map(|point| point.object);
        let colored = (style.as_ref()).map(|style| colors::colored(style, store, objects));
        let curve = Curve {
            colored: colored.unwrap_or_default(),
            runs: runs(&points, &blanks),
            extent: extent(&points, &blanks),
            points,
            blanks,
        };
        let axis = ValueAxis {
            unit: unit.suffix().map(str::to_owned),
            conversion: unit.conversion,
            thresholds: thresholds.unwrap_or_default(),
        };
        (curve, axis)
    }

    /// Applies an event received from another widget: a chart whose list is that of an object
    /// received shows that of the objects of the event, all its period again; the selection becomes
    /// those that are in the list, and the period follows the first of them if the chart follows
    /// the selection. `true` if the chart shows one of them, or the list of one of them.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
        if self.path.receive(event, store) {
            self.period = None;
            self.revision = None;
            self.curve = Curve::default();
            self.axis = ValueAxis::default();
        }
        let objects: Vec<ObjectId> = (event.objects.iter().copied())
            .filter(|&obj| self.path.holds(store, obj))
            .collect();
        let shows = !objects.is_empty()
            || (self.path.is_given_by(event) && self.path.holder(store).is_some());
        if self.follow == Some(true) {
            self.selection.replace_and_reveal(objects);
        } else {
            self.selection.replace(objects);
        }
        self.marked = None;
        shows
    }

    /// The period follows the current row of the selection, once: the chart was hidden when it
    /// received it.
    pub(crate) fn reveal_current(&mut self) {
        self.selection.reveal_cursor();
    }

    /// The event of the selection: its objects in the order of the list of the document.
    pub(crate) fn selection_event(&self, store: &Store) -> Event {
        self.selection.event(|| self.path.gather(store))
    }

    /// What the pointer shows at the instant `time` of the period.
    fn pointed(&self, time: f64) -> Option<Pointed> {
        let Curve { points, blanks, .. } = &self.curve;
        let gap = blanks.iter().find_map(|blank| {
            let band = blank.band()?;
            (band.from < time && time < band.to).then_some(Pointed::Gap(band, blank.object))
        });
        if gap.is_some() {
            return gap;
        }
        let shown = points_in(points, self.axis()?);
        let after = points.partition_point(|point| point.time < time);
        let near = after.saturating_sub(1).max(shown.start)..(after + 1).min(shown.end);
        let distance = |rank: usize| (points[rank].time - time).abs();
        // The first one if both are as near.
        let nearest = near.min_by(|&a, &b| distance(a).total_cmp(&distance(b)))?;
        Some(Pointed::Point(nearest))
    }

    /// The objects of the curve, in the order of time.
    fn rows(&self) -> TimeRows {
        let mut rows: Vec<(f64, ObjectId)> = self.curve.dated().collect();
        // Two lists already in order: a merge.
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        TimeRows(rows.into_iter().map(|(_, object)| object).collect())
    }

    pub(crate) fn follow(&self) -> Option<bool> {
        self.follow
    }

    /// Restores the state of the button "Follow selection" saved in the session state: only for a
    /// chart that has the button.
    pub(crate) fn restore_follow(&mut self, follow: bool) {
        self.follow = self.follow.map(|_| follow);
    }

    /// The object received whose list the chart shows, if it shows one.
    pub(crate) fn list_of(&self) -> Option<ObjectId> {
        self.path.start()
    }

    /// `true` if the list is that of an object received, and none gave one.
    pub(crate) fn waits_for_start(&self) -> bool {
        self.path.waits_for_start()
    }

    /// Applies an intent of the user interface. The event of the new selection, if the intent
    /// changed it.
    pub(crate) fn apply(&mut self, intent: ChartIntent, store: &Store) -> Option<Event> {
        match intent {
            ChartIntent::ShowAll => self.period = None,
            ChartIntent::Move { by } => self.show(|shown| shown.moved(by)),
            ChartIntent::Zoom { around, factor } => self.show(|shown| {
                let length = (shown.length() / factor).max(SHORTEST);
                let before = (around - shown.from) / shown.length() * length;
                Interval::new(around - before, around - before + length)
            }),
            ChartIntent::Click { at, toggle, range } => {
                let object = match self.pointed(at)? {
                    Pointed::Point(rank) => self.curve.points[rank].object,
                    Pointed::Gap(_, object) => object,
                };
                let rows = self.rows();
                let row = rows.row_of(object)?;
                if self.selection.click(&rows, row, toggle, range) {
                    self.marked = None;
                    return Some(self.selection_event(store));
                }
            }
            ChartIntent::ToggleFollow => self.follow = self.follow.map(|active| !active),
        }
        None
    }

    /// Shows the period that `asked` gives from that shown, within that of all the measurements.
    fn show(&mut self, asked: impl FnOnce(Interval) -> Interval) {
        let (Some(extent), Some(shown)) = (self.extent(), self.shown()) else {
            return;
        };
        let asked = asked(shown);
        // Neither a wrong factor nor an endless move.
        if asked.from.is_finite() && asked.length() > 0.0 {
            let asked = asked.within(extent);
            self.period = (asked.length() < extent.length()).then_some(asked);
        }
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
    /// configuration of the application changed, starts, and its selection, by the `image` of their
    /// objects in `store`; and its period, that of the same instants of the same object.
    pub(crate) fn carry(
        &mut self,
        old: &ChartView,
        store: &Store,
        image: &dyn Fn(ObjectId) -> Option<ObjectId>,
    ) {
        self.selection = old.selection.carried(image);
        self.revealed = old.revealed;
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

/// From the first of `points` or of `blanks` to the last one; `None` without point.
fn extent(points: &[Point], blanks: &[Blank]) -> Option<Interval> {
    let points = Interval::new(points.first()?.time, points.last()?.time);
    let blanks = (blanks.iter()).map(|b| Interval::new(b.time, b.end.unwrap_or(b.time)));
    Some(blanks.fold(points, Interval::with))
}

/// The runs of `points` that lines join: the line stops between two points if one of `blanks`, in
/// order, is at the first one or after it, and before the second one.
fn runs(points: &[Point], blanks: &[Blank]) -> Vec<Range<usize>> {
    let mut runs = Vec::new();
    let mut breaks = blanks.iter().map(|blank| blank.time).peekable();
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
    /// The measurements that have a colour of their own, over the markers: in the order to draw them,
    /// one for each place of the screen.
    pub colored: Vec<ColoredPoints>,
    /// The thresholds that the axis reaches.
    pub thresholds: Vec<ThresholdLine>,
    /// The gaps of the period.
    pub gaps: Vec<Interval>,
    pub selected: SelectedMarks,
    pub time_ticks: Vec<Tick>,
    pub value_ticks: Vec<Tick>,
}

/// Measurements of the same colour.
#[derive(Debug, Clone, PartialEq)]
pub struct ColoredPoints {
    pub color: Color,
    pub points: Vec<[f64; 2]>,
}

/// What is selected in the period shown.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectedMarks {
    /// The measurements, one for each place that a ring needs.
    pub points: Vec<[f64; 2]>,
    /// `true` for a dot on each of them: too many for a ring.
    pub is_crowded: bool,
    /// The gaps whose end is known.
    pub gaps: Vec<Interval>,
    /// The instants of what has neither value nor end.
    pub instants: Vec<f64>,
}

/// What a chart tells at an instant.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The place of the nearest measurement; `None` in a gap.
    pub at: Option<[f64; 2]>,
    /// The colour of this measurement; `None`: that of the line.
    pub color: Option<Color>,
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
        with_unit(self.chart.label.clone(), self.chart.axis.unit.as_deref())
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
            points,
            runs,
            blanks,
            ..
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
        let lines_across = &self.chart.axis.thresholds;
        let values = thresholds::extended(values, lines_across);
        let conventions = self.chart.values.conventions;
        let room = |size: f32, room: f32| (size / room).max(2.0) as usize;
        let place = |point: &Point| [point.time, point.value];
        let screen = Screen {
            time,
            values,
            width,
            height,
        };
        let markers = if visible.len() as f32 * MARKER_ROOM <= width {
            points[visible.clone()].iter().map(place).collect()
        } else {
            screen.spread(alone.map(|rank| &points[rank]), SPOT_ROOM)
        };
        let colored = self.chart.curve.colored.iter().map(|colored| {
            let ranks = &colored.ranks;
            let from = ranks.partition_point(|&rank| rank < visible.start);
            let to = ranks.partition_point(|&rank| rank < visible.end);
            let shown = ranks[from..to].iter().map(|&rank| &points[rank]);
            ColoredPoints {
                color: colored.color,
                points: screen.spread(shown, COLORED_ROOM),
            }
        });
        let is_shown = |band: &Interval| band.from < time.to && time.from < band.to;
        let mut selected = SelectedMarks::default();
        if let Some(marked) = &self.chart.marked {
            let ranks = marked.points.iter().filter(|rank| visible.contains(rank));
            selected.points = screen.spread(ranks.map(|&rank| &points[rank]), RING_ROOM);
            selected.is_crowded = selected.points.len() > MAX_RINGS;
            for blank in marked.blanks.iter().map(|&rank| &blanks[rank]) {
                match blank.band() {
                    Some(band) if is_shown(&band) => selected.gaps.push(band),
                    None if time.from <= blank.time && blank.time <= time.to => {
                        selected.instants.push(blank.time);
                    }
                    _ => {}
                }
            }
            // Those of the same place of the screen are drawn once.
            let least = time.length() / f64::from(width.max(1.0));
            selected.instants.dedup_by(|b, a| *b - *a < least);
        }
        Some(Plot {
            time,
            values,
            lines: (lines.iter())
                .map(|line| line.iter().map(place).collect())
                .collect(),
            markers,
            colored: colored
                .filter(|colored| !colored.points.is_empty())
                .collect(),
            thresholds: (lines_across.iter())
                .filter(|line| (values.from..=values.to).contains(&line.value))
                .cloned()
                .collect(),
            gaps: (blanks.iter().filter_map(Blank::band))
                .filter(is_shown)
                .collect(),
            selected,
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
        Some(match self.chart.pointed(time)? {
            Pointed::Gap(band, _) => Reading {
                at: None,
                color: None,
                value: self.no_value(),
                time: self.period_text(band),
            },
            Pointed::Point(rank) => {
                let point = &self.chart.curve.points[rank];
                Reading {
                    at: Some([point.time, point.value]),
                    color: self.chart.curve.color(rank),
                    value: self.value_text(point.object),
                    time: self.time_text(point.time),
                }
            }
        })
    }

    /// The state of the button "Follow selection", for a chart that has it.
    pub fn follow(&self) -> Option<bool> {
        self.chart.follow
    }

    /// The value of `obj` as a cell of a table writes it, always with its unit.
    fn value_text(&self, obj: ObjectId) -> String {
        let ChartView {
            series,
            values,
            axis,
            ..
        } = self.chart;
        let value = self.store.get(obj, series.y);
        let values = values.converted_by(axis.conversion);
        values.text_in_unit(value, axis.unit.as_deref())
    }
}

/// The plot on the screen: its axes, and its size in points.
struct Screen {
    time: Interval,
    values: Interval,
    width: f32,
    height: f32,
}

impl Screen {
    /// The places of `points`, in the order of time: one for each square of side `room`, however
    /// many they are.
    fn spread<'a>(&self, points: impl Iterator<Item = &'a Point>, room: f32) -> Vec<[f64; 2]> {
        let share = |range: Interval, at: f64, size: f32| {
            ((at - range.from) / range.length() * f64::from(size / room)) as usize
        };
        // The squares taken in the column of the last point: time never comes back to another one.
        let mut column = 0;
        let mut taken = vec![false; (self.height / room) as usize + 1];
        let mut places = Vec::new();
        for point in points {
            let at = share(self.time, point.time, self.width);
            if at != column {
                column = at;
                taken.fill(false);
            }
            let row = share(self.values, point.value, self.height).min(taken.len() - 1);
            if !std::mem::replace(&mut taken[row], true) {
                places.push([point.time, point.value]);
            }
        }
        places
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
mod selection_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod threshold_tests;
