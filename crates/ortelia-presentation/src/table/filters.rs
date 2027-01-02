//! The filters of a table view by column, as in a spreadsheet: a row is shown if the filter of each
//! column keeps it. A column is filtered by its values, a box for each one, or between two bounds
//! if they are numbers or dates.
//!
//! The filter open is kept here too, with what it proposes: the values that the other filters
//! leave, computed when it opens, then only when they may have changed.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use ortelia_config::{ColumnShown, SortOrder};
use ortelia_model::metamodel::{AttrType, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::{OwnedValue, Value, canonical_text, is_ordered, order, parse_storable};

use super::columns::{Held, Source};
use super::{Column, TableRef, TableView, column_of};
use crate::fold::{FilterWords, fold};
use crate::form::next_number;
use crate::format::{Cell, Read, ValueFormat};
use crate::session::FilterSession;
use crate::sort_key::SortKey;
use crate::units::DataUnit;

/// Up to this number of values, they are all in sight: no text to search them.
const VALUES_WITHOUT_SEARCH: usize = 8;

/// What the user interface asks of the filters of the columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterIntent {
    /// A click on the funnel of the column at `column` (display position): opens its filter, or
    /// closes it.
    Toggle { column: usize },
    /// Closes the filter open.
    Close,
    /// The text that searches the values of the filter open.
    Search(String),
    /// Keeps, or leaves out, the rows of the value at `value` among those listed.
    Keep { value: usize, kept: bool },
    /// The same for all the values listed.
    KeepAll { kept: bool },
    /// The text of a bound of the filter open.
    SetBound { bound: Bound, text: String },
    /// Keeps, or leaves out, the rows without value of a column filtered by bounds.
    KeepAbsent { kept: bool },
    /// Removes the filter open, and closes it.
    Clear,
    /// Removes every filter of the table, that of its text and the prepared one included, and
    /// closes the one open.
    ClearAll,
}

/// An end of what a column keeps, included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    From,
    To,
}

/// The rows that a column keeps. Never one that keeps them all: the column has no filter then.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ColumnFilter {
    Values(KeptValues),
    Bounds(KeptBounds),
}

/// The values kept, in their canonical form (a literal by its name): they depend neither on the
/// language nor on the format of the column. Only the labels of containers depend on the language,
/// whose change removes their filter ([`TableView::relabel`]).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct KeptValues {
    /// `true`: only `values` are kept; `false`: all but them. It matters for a value that the
    /// user did not see, new or hidden by another filter.
    only: bool,
    values: HashSet<String>,
    /// `true`: the rows without value are kept.
    absent: bool,
}

impl KeptValues {
    /// Every value, or none.
    fn all(kept: bool) -> KeptValues {
        KeptValues {
            only: !kept,
            values: HashSet::new(),
            absent: kept,
        }
    }

    /// The filter that it makes: none if it leaves nothing out.
    fn filter(self) -> Option<ColumnFilter> {
        let keeps_all = !self.only && self.values.is_empty() && self.absent;
        (!keeps_all).then_some(ColumnFilter::Values(self))
    }

    fn keeps(&self, value: Option<&str>) -> bool {
        value.map_or(self.absent, |value| {
            self.values.contains(value) == self.only
        })
    }

    fn set(&mut self, value: Option<&str>, kept: bool) {
        match value {
            None => self.absent = kept,
            Some(value) if kept == self.only => {
                self.values.insert(value.to_owned());
            }
            Some(value) => {
                self.values.remove(value);
            }
        }
    }
}

/// The ends of the values kept, both included.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct KeptBounds {
    /// The lower one first, in the order of [`Bound`].
    bounds: [Option<OwnedValue>; 2],
    /// What the user chose for the rows without value; `None`: kept while there is no bound.
    absent: Option<bool>,
    /// For a column that reads its units in the data, the name of the unit of the bounds, the one
    /// shown when they were typed; `None` for values without unit. They leave out the values of
    /// another quantity.
    unit: Option<String>,
}

impl KeptBounds {
    fn has_bound(&self) -> bool {
        self.bounds.iter().any(Option::is_some)
    }

    fn keeps_absent(&self) -> bool {
        self.absent.unwrap_or(!self.has_bound())
    }

    fn keeps(&self, value: &Value<'_>) -> bool {
        let [from, to] = &self.bounds;
        let order = |bound: &OwnedValue| match (*value, bound.as_value()) {
            // A bound kept from before a change of unit, which changed how the column compares.
            (Value::Int(value), Value::Float(bound)) => (value as f64).partial_cmp(&bound),
            (Value::Float(value), Value::Int(bound)) => value.partial_cmp(&(bound as f64)),
            (value, bound) => order(&value, &bound),
        };
        from.as_ref()
            .is_none_or(|from| order(from).is_some_and(Ordering::is_ge))
            && to
                .as_ref()
                .is_none_or(|to| order(to).is_some_and(Ordering::is_le))
    }

    /// Brings its bounds, those of the column of `source`, into the unit of name `unit`: as they
    /// are shown in it, or exact as the values of [`Column::any_in`].
    fn convert(&mut self, source: &Source, unit: Option<&str>) {
        let Some(units) = &source.units else {
            return;
        };
        let conversion = (units.unit(self.unit.as_deref())).to(units.unit(unit));
        for bound in self.bounds.iter_mut().flatten() {
            if conversion.is_some()
                && let Some(number) = source.format.complete(conversion, bound.as_value())
            {
                *bound = OwnedValue::Float(number);
            }
        }
        self.unit = unit.map(str::to_owned);
    }

    /// The filter that it makes: none if it keeps every row.
    fn filter(self) -> Option<ColumnFilter> {
        let keeps_all = !self.has_bound() && self.keeps_absent();
        (!keeps_all).then_some(ColumnFilter::Bounds(self))
    }
}

impl Column {
    /// The type of its values if they are filtered by bounds, the same one for all its classes;
    /// `None` if they are filtered one by one.
    pub(super) fn bounded(&self) -> Option<AttrType> {
        let first = &self.sources[0];
        let compared = first.compared_type();
        let is_shared = (self.sources.iter()).all(|source| {
            source.compared_type() == compared && source.units.is_some() == first.units.is_some()
        });
        compared.filter(|&attr_type| is_shared && is_ordered(attr_type))
    }

    /// The format in which the bounds of its filter are typed, that of its first class; for units
    /// read in the data, that of the values of the unit of name `unit`.
    fn bound_format(&self, unit: Option<&str>) -> Cow<'_, ValueFormat> {
        let first = &self.sources[0];
        match &first.units {
            None => Cow::Borrowed(&first.format),
            Some(units) => first.format.converted_by(units.unit(unit).conversion()),
        }
    }

    /// `true` if its filter keeps the row of `obj`: one of its values, or the absence of any.
    fn keeps(&self, store: &Store, obj: ObjectId) -> bool {
        let mut is_absent = true;
        match &self.filter {
            None => true,
            Some(ColumnFilter::Values(kept)) => {
                let is_kept = self.any_written(store, obj, |written| {
                    is_absent = false;
                    kept.keeps(Some(&written))
                });
                is_kept || is_absent && kept.absent
            }
            Some(ColumnFilter::Bounds(kept)) if kept.has_bound() => {
                let is_kept = self.any_in(store, obj, kept.unit.as_deref(), |value| {
                    is_absent = false;
                    kept.keeps(&value)
                });
                is_kept.is_some_and(|is_kept| is_kept || is_absent && kept.keeps_absent())
            }
            Some(ColumnFilter::Bounds(kept)) => self.has_value(store, obj) || kept.keeps_absent(),
        }
    }

    /// `true` if `wanted` is, for one of the values of the row of `obj` as [`Source::compared`],
    /// converted into the unit of name `unit` if the units are read in the data, with the digits of a
    /// cell that shows this unit, unless the column declares its decimals: a bound typed as the cell
    /// keeps its row. `None` for values of another quantity.
    fn any_in<'s>(
        &'s self,
        store: &'s Store,
        obj: ObjectId,
        unit: Option<&str>,
        mut wanted: impl FnMut(Value<'s>) -> bool,
    ) -> Option<bool> {
        let Some(source) = self.source(store.class_of(obj)) else {
            return Some(false);
        };
        let Some((Held::Value(value), own)) = source.measured(store, obj) else {
            return Some(false);
        };
        // The classes of a column filtered by bounds all read their units in the data, or none.
        let mut conversion = None;
        if let Some(units) = &source.units {
            let (own, unit) = (own?, units.unit(unit));
            if own.group() != unit.group() {
                return None;
            }
            conversion = own.to(unit);
        }
        let has_unit = source.units.is_some();
        Some(value.any(|value| {
            let value = source.compared(value);
            // The bounds take in the values rounded to the same number.
            let number = (has_unit.then(|| source.format.complete(conversion, value))).flatten();
            wanted(number.map_or(value, Value::Float))
        }))
    }

    /// The name of the unit that shows the first value of the rows of `objects`, `None` without unit
    /// or value, if all their values are of one quantity; else `Err`.
    fn shared_unit(
        &self,
        store: &Store,
        objects: impl Iterator<Item = ObjectId>,
    ) -> Result<Option<String>, Mixed> {
        let valued = |&obj: &ObjectId| self.has_value(store, obj);
        let unit = |obj| self.source(store.class_of(obj))?.unit(store, obj);
        let mut units = objects.filter(valued).filter_map(unit);
        let Some(first) = units.next() else {
            return Ok(None);
        };
        match units.all(|unit| unit.group() == first.group()) {
            true => Ok(first.shown_name().map(str::to_owned)),
            false => Err(Mixed),
        }
    }

    /// `true` if `wanted` is, for one of the values of the row of `obj` in their canonical form;
    /// `false` without value, or for a class that does not have the property.
    fn any_written<'s>(
        &'s self,
        store: &'s Store,
        obj: ObjectId,
        mut wanted: impl FnMut(Cow<'s, str>) -> bool,
    ) -> bool {
        let source = self.source(store.class_of(obj));
        let Some((source, (held, unit))) =
            source.and_then(|source| Some((source, source.measured(store, obj)?)))
        else {
            return false;
        };
        held.any(|held| source.written(store, held, unit).is_some_and(&mut wanted))
    }

    /// `true` if the row of `obj` has a value, or a list of values.
    fn has_value(&self, store: &Store, obj: ObjectId) -> bool {
        let source = self.source(store.class_of(obj));
        let held = source.and_then(|source| source.held(store, obj));
        matches!(held, Some(Held::Value(value)) if value != Value::Unset)
    }

    /// Its filter, for the session state.
    pub(super) fn filter_session(&self) -> Option<FilterSession> {
        Some(match self.filter.as_ref()? {
            ColumnFilter::Values(kept) => {
                // Sorted: the file does not change from one time to the next.
                let mut values: Vec<String> = kept.values.iter().cloned().collect();
                values.sort_unstable();
                let (only, except) = match kept.only {
                    true => (Some(values), None),
                    false => (None, Some(values)),
                };
                FilterSession {
                    only,
                    except,
                    absent: Some(kept.absent),
                    ..FilterSession::default()
                }
            }
            ColumnFilter::Bounds(kept) => {
                let written =
                    |bound: &Option<OwnedValue>| canonical_text(&bound.as_ref()?.as_value());
                let [from, to] = kept.bounds.each_ref().map(written);
                FilterSession {
                    from,
                    to,
                    unit: kept.unit.clone(),
                    absent: kept.absent,
                    ..FilterSession::default()
                }
            }
        })
    }

    /// Restores a filter saved by [`Column::filter_session`]; a filter of the other kind, or a
    /// bound that is not a value of the column, is ignored.
    pub(super) fn restore_filter(&mut self, saved: &FilterSession, model: &Model) {
        let kept_values = |only: bool, values: &[String]| {
            let kept = KeptValues {
                only,
                values: values.iter().cloned().collect(),
                absent: saved.absent.unwrap_or(!only),
            };
            kept.filter()
        };
        self.filter = match (self.bounded(), &saved.only, &saved.except) {
            (None, Some(values), _) => kept_values(true, values),
            (None, None, Some(values)) => kept_values(false, values),
            (Some(attr_type), None, None) => {
                let bound = |text: &Option<String>| {
                    let value = parse_storable(model, attr_type, text.as_deref()?)?;
                    Some(OwnedValue::from(value))
                };
                let kept = KeptBounds {
                    bounds: [bound(&saved.from), bound(&saved.to)],
                    absent: saved.absent,
                    unit: saved.unit.clone(),
                };
                kept.filter()
            }
            _ => None,
        };
    }
}

impl<'s> Held<'s> {
    /// `true` if `wanted` is, for what is read, value by value for a list.
    #[inline]
    fn any(self, mut wanted: impl FnMut(Held<'s>) -> bool) -> bool {
        match self {
            Held::Value(value) => value.any(|value| wanted(Held::Value(value))),
            text => wanted(text),
        }
    }
}

impl Source {
    /// `held`, single or a value of a list, in its canonical form; `None` for an empty text, which
    /// shows nothing. `unit`: see [`Source::unit`].
    fn written<'s>(
        &self,
        store: &'s Store,
        held: Held<'s>,
        unit: Option<DataUnit<'_>>,
    ) -> Option<Cow<'s, str>> {
        let value = match held {
            Held::Value(value) => self.compared(value),
            Held::Text(text) => return Some(Cow::Owned(text)),
        };
        let written = match (value, self.attr_type) {
            (Value::Str(text), _) => (!text.is_empty()).then_some(Cow::Borrowed(text)),
            (Value::Enum(literal), Some(AttrType::Enum(id))) => {
                let literals = store.model().enum_type(id).literals();
                (literals.get(usize::try_from(literal).ok()?)).map(|name| name.as_str().into())
            }
            (value, _) => canonical_text(&value).map(Cow::Owned),
        }?;
        // The same number in two units is two values.
        Some(match unit.and_then(DataUnit::name) {
            Some(unit) => Cow::Owned(format!("{written} {unit}")),
            None => written,
        })
    }
}

/// The filter open: that of one column.
#[derive(Debug)]
pub(super) struct OpenFilter {
    column: ColumnShown,
    /// See [`OpenFilterRef::opening`].
    opening: u64,
    /// The text that searches the values.
    search: String,
    /// The bounds as they are typed, the lower one first.
    typed: [String; 2],
    /// `None`: computed by the next [`TableView::prepare`].
    content: Option<Content>,
    /// `true` if every value found is kept, `false` if none is, `None` in between.
    all: Option<bool>,
}

/// What a filter proposes, from the rows that the others keep.
#[derive(Debug)]
enum Content {
    Values(ListedValues),
    /// The values are of several quantities: no bound fits them all.
    Mixed,
    Bounds {
        /// The name of the unit of the bounds, if the units are read in the data.
        unit: Option<String>,
        /// The least and the greatest value, as they would be typed; empty without value.
        extremes: [String; 2],
        /// The number of rows without value.
        absent: usize,
    },
}

/// See [`Content::Mixed`].
struct Mixed;

/// The values that a filter lists.
#[derive(Debug)]
struct ListedValues {
    values: Vec<Listed>,
    /// The places in `values` of those that the search finds.
    found: Vec<usize>,
    /// `true`: these are all the values of the column, no other filter hides one.
    complete: bool,
}

/// A value listed by a filter.
#[derive(Debug)]
struct Listed {
    /// See [`KeptValues`].
    written: Option<String>,
    cell: Cell,
    /// Its text folded, for the search.
    folded: String,
    /// The number of its rows.
    count: usize,
}

impl OpenFilter {
    fn new(column: &Column) -> OpenFilter {
        let kept = column.kept_bounds();
        let format = column.bound_format(kept.unit.as_deref());
        let typed = |bound: Option<OwnedValue>, to: bool| {
            (bound.zip(column.bounded())).map_or_else(String::new, |(bound, attr_type)| {
                format.bound_text(attr_type, bound.as_value(), to)
            })
        };
        let [from, to] = kept.bounds;
        OpenFilter {
            column: column.shown,
            opening: next_number(),
            search: String::new(),
            typed: [typed(from, false), typed(to, true)],
            content: None,
            all: None,
        }
    }

    /// Finds the values that `search` gives, by the rule of the filter of text.
    fn find(&mut self) {
        if let Some(Content::Values(listed)) = &mut self.content {
            let words = FilterWords::new(&self.search);
            let is_found = |&place: &usize| words.all_in(&listed.values[place].folded);
            listed.found = (0..listed.values.len()).filter(is_found).collect();
        }
    }

    /// The box of all the values found, after a change of `filter`, that of the column.
    fn count_kept(&mut self, filter: Option<&ColumnFilter>) {
        if let Some(Content::Values(ListedValues { values, found, .. })) = &self.content {
            let kept = |&&place: &&usize| keeps_value(filter, &values[place]);
            let kept = found.iter().filter(kept).count();
            self.all = match kept {
                0 => Some(false),
                kept if kept == found.len() => Some(true),
                _ => None,
            };
        }
    }
}

/// `true` if `filter`, that of a column filtered by its values, keeps `value`.
fn keeps_value(filter: Option<&ColumnFilter>, value: &Listed) -> bool {
    match filter {
        Some(ColumnFilter::Values(kept)) => kept.keeps(value.written.as_deref()),
        _ => true,
    }
}

/// What the filter of `column` proposes for the rows of `objects`, which are all of them if it is
/// `complete`.
fn content(
    column: &Column,
    store: &Store,
    objects: impl Iterator<Item = ObjectId> + Clone,
    complete: bool,
) -> Content {
    if column.bounded().is_none() {
        return Content::Values(ListedValues {
            values: listed(column, store, objects),
            found: Vec::new(),
            complete,
        });
    }
    let kept = column.kept_bounds();
    let unit = match &column.sources[0].units {
        // The quantity of the bounds stays what it is, whatever the other filters leave.
        Some(units) if kept.has_bound() => {
            let shown = units.unit(kept.unit.as_deref()).shown_name();
            shown.map(str::to_owned)
        }
        Some(_) => match column.shared_unit(store, objects.clone()) {
            Ok(unit) => unit,
            Err(Mixed) => return Content::Mixed,
        },
        None => None,
    };
    let format = column.bound_format(unit.as_deref());
    let mut extremes: [Option<Value<'_>>; 2] = [None, None];
    let mut absent = 0;
    for obj in objects {
        let mut is_absent = true;
        let read = column.any_in(store, obj, unit.as_deref(), |value| {
            is_absent = false;
            for (extreme, wanted) in extremes.iter_mut().zip([Ordering::Less, Ordering::Greater]) {
                if extreme.is_none_or(|extreme| order(&value, &extreme) == Some(wanted)) {
                    *extreme = Some(value);
                }
            }
            // To the last one.
            false
        });
        absent += usize::from(read.is_some() && is_absent);
    }
    // Rounded as in the cells: typed as such, they keep their rows.
    let typed = |value: Option<Value<'_>>| {
        value.map(|value| match format.is_rounded() {
            true => format.text(value, false),
            false => format.typed_text(value),
        })
    };
    Content::Bounds {
        extremes: extremes.map(|value| typed(value).unwrap_or_default()),
        absent,
        unit,
    }
}

/// The values of `column` in the rows of `objects`, each one once, in the order of its sort. Those
/// of a list count one by one.
fn listed(column: &Column, store: &Store, objects: impl Iterator<Item = ObjectId>) -> Vec<Listed> {
    let mut found = Found::default();
    for obj in objects {
        let mut is_absent = true;
        if let Some(source) = column.source(store.class_of(obj))
            && let Some((held, unit)) = source.measured(store, obj)
        {
            held.any(|held| {
                // An empty text is an absent value here: it shows nothing.
                if let Some(written) = source.written(store, held.clone(), unit) {
                    is_absent = false;
                    found.count(obj, Some(written), || {
                        (source.key_of(&held, unit), source.cell_of(held, unit))
                    });
                }
                // To the last one.
                false
            });
        }
        if is_absent {
            found.count(obj, None, || (SortKey::Absent, Cell::Empty));
        }
    }
    let mut listed = found.listed;
    listed.sort_by(|a, b| a.key.compare(&b.key, SortOrder::Asc));
    listed.into_iter().map(|found| found.value).collect()
}

/// The values found in the rows, while they are counted.
#[derive(Default)]
struct Found<'s> {
    places: HashMap<Option<Cow<'s, str>>, usize>,
    listed: Vec<FoundValue<'s>>,
}

struct FoundValue<'s> {
    key: SortKey<'s>,
    value: Listed,
    /// The last row counted: a list may hold a value twice.
    last: ObjectId,
}

impl<'s> Found<'s> {
    /// Counts the row of `obj` among those of the value `written`, whose key and cell `shown` gives.
    fn count(
        &mut self,
        obj: ObjectId,
        written: Option<Cow<'s, str>>,
        shown: impl FnOnce() -> (SortKey<'s>, Cell),
    ) {
        if let Some(&place) = self.places.get(&written) {
            let found = &mut self.listed[place];
            found.value.count += usize::from(found.last != obj);
            found.last = obj;
            return;
        }
        let (key, cell) = shown();
        let value = Listed {
            written: written.as_deref().map(str::to_owned),
            folded: cell.text().map(fold).unwrap_or_default(),
            cell,
            count: 1,
        };
        self.places.insert(written, self.listed.len());
        self.listed.push(FoundValue {
            key,
            value,
            last: obj,
        });
    }
}

impl TableView {
    /// Applies `intent`; nothing for a table whose columns are not filtered.
    pub(super) fn apply_filter(&mut self, intent: FilterIntent) {
        if !self.options.column_filter {
            return;
        }
        match intent {
            FilterIntent::Toggle { column } => {
                let former = self.open_filter.take().map(|open| open.column);
                let column = self.shown_columns().nth(column);
                let opened = column.filter(|column| Some(column.shown) != former);
                self.open_filter = opened.map(OpenFilter::new);
            }
            FilterIntent::Close => self.open_filter = None,
            FilterIntent::ClearAll => self.clear_filters(),
            FilterIntent::Clear => {
                self.change_open_filter(intent);
                self.open_filter = None;
            }
            intent => self.change_open_filter(intent),
        }
    }

    /// Removes every filter, that of the text and the prepared one included, and closes the one
    /// open.
    pub(super) fn clear_filters(&mut self) {
        self.filter.clear();
        self.prepared.choose(None);
        for column in &mut self.columns {
            column.filter = None;
        }
        self.open_filter = None;
        self.rows_for = None;
    }

    /// Applies an intent of the filter open to its column.
    fn change_open_filter(&mut self, intent: FilterIntent) {
        let Some(open) = &mut self.open_filter else {
            return;
        };
        let Some(column) = self.columns.iter_mut().find(|c| c.shown == open.column) else {
            return;
        };
        match (intent, &open.content) {
            // The rows stay the same.
            (FilterIntent::Search(text), _) => {
                open.search = text;
                open.find();
                open.count_kept(column.filter.as_ref());
                return;
            }
            // Without search, those that another filter hides too.
            (FilterIntent::KeepAll { kept }, Some(Content::Values { .. }))
                if FilterWords::new(&open.search).is_empty() =>
            {
                column.filter = KeptValues::all(kept).filter();
            }
            (FilterIntent::KeepAll { kept }, Some(Content::Values(listed))) => {
                column.keep_values(listed, &listed.found, kept);
            }
            (FilterIntent::Keep { value, kept }, Some(Content::Values(listed))) => {
                let changed = listed.found.get(value..=value).unwrap_or_default();
                column.keep_values(listed, changed, kept);
            }
            (FilterIntent::SetBound { bound, text }, content) => {
                let Some(attr_type) = column.bounded() else {
                    return;
                };
                let unit = match content {
                    Some(Content::Bounds { unit, .. }) => unit,
                    // The unit of the bounds is not known.
                    _ if column.sources[0].units.is_some() => return,
                    _ => &None,
                };
                let format = column.bound_format(unit.as_deref());
                let read = format.read_bound(attr_type, &text, bound == Bound::To);
                let mut kept = column.kept_bounds();
                kept.convert(&column.sources[0], unit.as_deref());
                kept.bounds[bound as usize] = match read {
                    Read::Value(value) => Some(value),
                    Read::Empty | Read::Unreadable => None,
                };
                column.filter = kept.filter();
                open.typed[bound as usize] = text;
            }
            (FilterIntent::KeepAbsent { kept }, Some(Content::Bounds { .. })) => {
                let mut bounds = column.kept_bounds();
                bounds.absent = Some(kept);
                column.filter = bounds.filter();
            }
            (FilterIntent::Clear, _) => column.filter = None,
            _ => return,
        }
        open.count_kept(column.filter.as_ref());
        self.rows_for = None;
    }

    /// The columns that have a filter, but for the column `but`.
    fn filtered_columns(&self, but: Option<ColumnShown>) -> impl Iterator<Item = &Column> {
        let filtered = move |c: &&Column| c.filter.is_some() && Some(c.shown) != but;
        self.columns.iter().filter(filtered)
    }

    /// `true` if a filter is active, that of the text and the prepared one included, but for that
    /// of the column `but`.
    fn is_filtered_but(&self, but: Option<ColumnShown>) -> bool {
        !FilterWords::new(&self.filter).is_empty()
            || self.prepared.chosen().is_some()
            || self.filtered_columns(but).next().is_some()
    }

    /// The rows sorted that the filters keep, but for that of the column `but`.
    pub(super) fn kept_rows(&mut self, store: &Store, but: Option<ColumnShown>) -> Vec<u32> {
        if !self.is_filtered_but(but) {
            return self.sorted.clone();
        }
        let words = FilterWords::new(&self.filter);
        // The text of every row, prepared at the first filter of a revision.
        if !words.is_empty() && self.filter_texts.is_none() {
            self.filter_texts = Some(self.row_texts(store));
        }
        self.prepared.prepare(store, &self.base);
        let answers = self.prepared.answers();
        let texts = self.filter_texts.as_deref().filter(|_| !words.is_empty());
        let columns: Vec<&Column> = self.filtered_columns(but).collect();
        let kept = |&row: &u32| {
            let row = row as usize;
            answers.is_none_or(|answers| answers[row])
                && texts.is_none_or(|texts| words.all_in(&texts[row]))
                && columns
                    .iter()
                    .all(|column| column.keeps(store, self.base[row]))
        };
        self.sorted.iter().copied().filter(kept).collect()
    }

    /// The text that the columns shown give to each object of the list.
    fn row_texts(&self, store: &Store) -> Vec<String> {
        let text = |&obj: &ObjectId| {
            let mut text = String::new();
            let class = store.class_of(obj);
            let sources = self
                .shown_columns()
                .filter_map(|column| column.source(class));
            for source in sources {
                source.push_searched(store, obj, &mut text);
            }
            text
        };
        self.base.iter().map(text).collect()
    }

    /// Computes what the filter open proposes, if it is not known.
    pub(super) fn fill_open_filter(&mut self, store: &Store) {
        let Some(shown) = (self.open_filter.as_ref())
            .filter(|open| open.content.is_none())
            .map(|open| open.column)
        else {
            return;
        };
        // Those of the table, but for the filter of this column.
        let is_filtered = self.filtered_columns(None).any(|c| c.shown == shown);
        let others = is_filtered.then(|| self.kept_rows(store, Some(shown)));
        let (Some(open), Some(column)) = (&mut self.open_filter, column_of(&self.columns, shown))
        else {
            return;
        };
        let rows = others.as_ref().unwrap_or(&self.rows);
        let objects = rows.iter().map(|&row| self.base[row as usize]);
        let complete = rows.len() == self.base.len();
        open.content = Some(content(column, store, objects, complete));
        open.find();
        open.count_kept(column.filter.as_ref());
    }

    /// The filter open proposes again what the other filters leave: they, or the data, changed.
    pub(super) fn forget_open_content(&mut self) {
        if let Some(open) = &mut self.open_filter {
            open.content = None;
        }
    }
}

impl Column {
    /// Keeps, or leaves out, the values of `listed` at the places `changed`.
    fn keep_values(&mut self, listed: &ListedValues, changed: &[usize], kept: bool) {
        let mut filter = match self.filter.take() {
            Some(ColumnFilter::Values(kept)) => kept,
            _ => KeptValues::all(true),
        };
        for &place in changed {
            filter.set(listed.values[place].written.as_deref(), kept);
        }
        // Each value kept one by one: the same as no filter.
        let mut values = listed.values.iter();
        let keeps_all =
            listed.complete && values.all(|value| filter.keeps(value.written.as_deref()));
        self.filter = filter.filter().filter(|_| !keeps_all);
    }

    /// The bounds of its filter; none without filter.
    fn kept_bounds(&self) -> KeptBounds {
        match &self.filter {
            Some(ColumnFilter::Bounds(kept)) => kept.clone(),
            _ => KeptBounds::default(),
        }
    }
}

/// The filter open of a table, as the user interface draws it under the header of its column.
#[derive(Clone, Copy)]
pub struct OpenFilterRef<'a> {
    table: TableRef<'a>,
    column: &'a Column,
    /// The position of the column among those shown.
    position: usize,
    open: &'a OpenFilter,
    content: &'a Content,
}

/// What a filter proposes.
pub enum FilterContent<'a> {
    Values(FilterValues<'a>),
    /// The values are of several quantities: the other filters must first leave one of them.
    Mixed,
    Bounds {
        /// The lower one first.
        bounds: [BoundView<'a>; 2],
        /// The symbol of their unit, if the header of the column does not show it.
        unit: Option<&'a str>,
        absent: ValueChoice,
    },
}

/// The values that a filter lists: those that its search finds.
#[derive(Clone, Copy)]
pub struct FilterValues<'a> {
    filter: OpenFilterRef<'a>,
    listed: &'a ListedValues,
}

/// A value listed, with its box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueChoice {
    /// The text of the value; `None` for the rows without value.
    pub label: Option<String>,
    /// The number of its rows.
    pub count: usize,
    pub kept: bool,
}

/// The field of a bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundView<'a> {
    pub bound: Bound,
    pub text: &'a str,
    /// What an empty field shows: the least, or the greatest value.
    pub hint: &'a str,
    /// `true` if the text is not a value of the column: it bounds nothing.
    pub unreadable: bool,
}

impl<'a> OpenFilterRef<'a> {
    pub(super) fn of(table: TableRef<'a>) -> Option<OpenFilterRef<'a>> {
        let open = table.table.open_filter.as_ref()?;
        let mut shown = table.table.shown_columns().enumerate();
        let (position, column) = shown.find(|(_, column)| column.shown == open.column)?;
        Some(OpenFilterRef {
            table,
            column,
            position,
            open,
            content: open.content.as_ref()?,
        })
    }

    /// The position of its column among those shown.
    pub fn column(&self) -> usize {
        self.position
    }

    /// A number that differs at each filter opened: its first field then takes the focus.
    pub fn opening(&self) -> u64 {
        self.open.opening
    }

    /// `true` if its column is filtered.
    pub fn is_active(&self) -> bool {
        self.column.filter.is_some()
    }

    /// `true` if another filter of the table is active, that of its text and the prepared one
    /// included.
    pub fn has_others(&self) -> bool {
        self.table.table.is_filtered_but(Some(self.open.column))
    }

    pub fn content(&self) -> FilterContent<'a> {
        match self.content {
            Content::Values(listed) => FilterContent::Values(FilterValues {
                filter: *self,
                listed,
            }),
            Content::Mixed => FilterContent::Mixed,
            Content::Bounds {
                extremes,
                absent,
                unit,
            } => {
                let kept = self.column.kept_bounds();
                let view = |bound: Bound| {
                    let text = self.open.typed[bound as usize].as_str();
                    BoundView {
                        bound,
                        text,
                        hint: &extremes[bound as usize],
                        unreadable: kept.bounds[bound as usize].is_none()
                            && !text.trim().is_empty(),
                    }
                };
                FilterContent::Bounds {
                    bounds: [view(Bound::From), view(Bound::To)],
                    unit: (self.column.sources[0].units.as_ref())
                        .and_then(|units| units.unit(unit.as_deref()).symbol()),
                    absent: ValueChoice {
                        label: None,
                        count: *absent,
                        kept: kept.keeps_absent(),
                    },
                }
            }
        }
    }
}

impl<'a> FilterValues<'a> {
    /// The text that searches the values; `None` for a few values, all in sight.
    pub fn search(&self) -> Option<&'a str> {
        let search = self.filter.open.search.as_str();
        let is_shown = self.listed.values.len() > VALUES_WITHOUT_SEARCH || !search.is_empty();
        is_shown.then_some(search)
    }

    /// The box of all the values listed: `None` if some are kept and some are not.
    pub fn all(&self) -> Option<bool> {
        self.filter.open.all
    }

    /// The number of values listed.
    pub fn count(&self) -> usize {
        self.listed.found.len()
    }

    /// The value at `place` among those listed; `None` past the last one.
    pub fn value(&self, place: usize) -> Option<ValueChoice> {
        let value = &self.listed.values[*self.listed.found.get(place)?];
        Some(ValueChoice {
            label: self.filter.table.text(value.cell.clone()),
            count: value.count,
            kept: keeps_value(self.filter.column.filter.as_ref(), value),
        })
    }
}

#[cfg(test)]
pub(super) mod tests;
