//! The table view: the objects of a list of the document, one row per object.
//!
//! [`TableView`] holds the whole state of a table (order and widths of the columns, sort,
//! filter) and its indexes, computed by [`TableView::prepare`] at each frame, only when what
//! they depend on changed. [`TableRef`] is what the user interface reads: the columns, the
//! number of rows, and the cells, computed on demand, row by row, for the visible rows only.
//!
//! The rows are indexed in three stages, each with the parameters it was computed with, like a
//! cache key:
//! 1. `base`: the objects of the list, in the order of the document (revision);
//! 2. `sorted`: positions in `base`, sorted (revision, sort);
//! 3. `rows`: `sorted`, filtered (revision, sort, filter).
//!
//! The icons of the cells are computed for the rows asked only, but those whose conditions
//! compare an object to its neighbours: these conditions are evaluated for every row, once per
//! revision ([`CellIcons::prepare`]).
//!
//! The selection (module `selection`) is a set of objects, not of rows: it follows the sort
//! without computation, and an object hidden by the filter stays selected. Each change of the
//! selection gives an [`Event`], which the broker delivers.

use std::cmp::Ordering;
use std::collections::HashSet;

use ortelia_config::{
    Align, CheckedApp, CheckedColumn, CheckedTableView, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, SetId,
    Shown, SortOrder, TableDocument,
};
use ortelia_model::condition::reach;
use ortelia_model::document::Document;
use ortelia_model::metamodel::{AttrType, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Edits, Feature};
use ortelia_model::value::Value;

use crate::broker::Event;
use crate::fold::{FilterWords, fold, push_cell};
use crate::format::{Cell, Conventions, ValueFormat, default_align, default_width};
use crate::images::Images;
use crate::labels::{LabelLookup, with_unit};
use crate::object_icon::{CellIcons, ObjectIcon};
use crate::selection::{RowSelection, Selected, VisibleRows};
use crate::session::{ColumnSession, SortSession, TableSession};
use crate::shown::link_text;
use ortelia_config::CheckedMenuEntry;

/// The criteria of a sort: attributes and directions, the first one first.
type SortCriteria = Vec<(Shown, SortOrder)>;

/// The room of the icon of a cell, in points, the space before the value included.
pub const CELL_ICON_ROOM: f32 = 20.0;

/// What the user interface asks of a table.
#[derive(Debug, Clone, PartialEq)]
pub enum TableIntent {
    /// A click on the header of the column at `column` (display position); `add` for
    /// Shift+click, which adds the column to the sort or advances it.
    SortBy { column: usize, add: bool },
    /// The new text of the filter.
    SetFilter(String),
    /// The column at `from` goes to the position `to` (positions after the move).
    MoveColumn { from: usize, to: usize },
    /// The column at `column` was resized to `width` points.
    ResizeColumn { column: usize, width: f32 },
    /// A click on the row at `row` (shown, in this frame); `toggle` for Ctrl+click, which adds
    /// or removes the row, `range` for Shift+click, which selects the rows from the anchor.
    /// With both, `range` wins.
    ClickRow {
        row: usize,
        toggle: bool,
        range: bool,
    },
    /// The arrow down: the row shown after the current row.
    SelectNext,
    /// The arrow up: the row shown before the current row.
    SelectPrevious,
    /// A right click on the row at `row` (shown): the row alone if it is not selected, as by a
    /// click; the selection as it is otherwise. The interface opens the context menu.
    ContextClick { row: usize },
    /// A click on the button "Follow selection".
    ToggleFollow,
}

/// A column of a table.
#[derive(Debug, Clone)]
pub struct Column {
    shown: Shown,
    /// The type of the attribute; `None` for a reference, shown as a text.
    attr_type: Option<AttrType>,
    header: String,
    align: Align,
    width: f32,
    format: ValueFormat,
    /// The icons of its cells, if it declares one.
    icons: Option<CellIcons>,
    /// `true`: its cells show their icon only.
    hide_value: bool,
}

impl Column {
    /// The label of the attribute, followed by its unit between parentheses.
    pub fn header(&self) -> &str {
        &self.header
    }

    pub fn align(&self) -> Align {
        self.align
    }

    /// In points.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// `true` if its cells keep room for an icon at their left edge, [`CELL_ICON_ROOM`], whether
    /// their row has one or not: their values stay aligned.
    pub fn has_icon_room(&self) -> bool {
        self.icons.is_some() && !self.hide_value
    }

    /// `true` if its cells show their icon only, placed by [`Column::align`].
    pub fn hides_value(&self) -> bool {
        self.hide_value
    }

    /// `true` if the column can hold text for the filter: not a column of check boxes.
    fn filterable(&self) -> bool {
        self.attr_type != Some(AttrType::Boolean)
    }

    /// The cell of `obj` in this column, formatted now.
    fn cell(&self, store: &Store, obj: ObjectId) -> Cell {
        match self.shown {
            Shown::Attribute(attr) => self.format.cell(store.get(obj, attr)),
            Shown::Link(reference) => {
                link_text(store, obj, reference).map_or(Cell::Empty, Cell::Text)
            }
        }
    }
}

/// A cell of a table, as the interface draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellView {
    /// The icon of the row in this column.
    pub icon: Option<ObjectIcon>,
    /// The value shown; `Empty` in a column that hides its values.
    pub value: Cell,
    /// The text of the value that the column hides: the tooltip of the cell, and the name of its
    /// icon. `None` for a value shown or absent.
    pub hidden: Option<String>,
}

/// The state and the indexes of a table view.
#[derive(Debug)]
pub struct TableView {
    id: String,
    /// The document shown: that of the application, or that of the problems, whose model gives
    /// `class`, `data` and the columns.
    document: TableDocument,
    /// The class shown: the labels of the attributes are those of this class.
    class: ClassId,
    /// The set of presentations of its columns and of the texts of its values.
    set: SetId,
    /// The class of the object received from which `data` starts; `None` for the root.
    from: Option<ClassId>,
    /// The object from which `data` starts, given by the last event received; always `None`
    /// without `from`.
    start: Option<ObjectId>,
    /// The containment references from there to the list (all single but the last).
    data: Vec<RefId>,
    /// The state of the button "Follow selection"; `None` without the button.
    follow: Option<bool>,
    /// In the order shown.
    columns: Vec<Column>,
    /// The criteria, by attribute rather than position: moving a column does not change them.
    sort: SortCriteria,
    filter: String,
    /// Incremented at each move of a column: tells the interface that the columns changed
    /// places (egui keeps the widths by position).
    layout: u64,
    /// See [`crate::AppState::generation`].
    generation: u64,

    /// The objects selected, shown or hidden by the filter, the anchor and the current row.
    selection: RowSelection,
    /// The entries of the toolbar and of the context menu.
    toolbar: Vec<CheckedMenuEntry>,
    context_menu: Vec<CheckedMenuEntry>,

    // --- Indexes ---
    revision: Option<u64>,
    base: Vec<ObjectId>,
    /// The object that holds the list, and the reference of the list, for `revision`; `None`
    /// if an intermediate object is missing. An object is in the list if its container is
    /// this one: checked without going through the list.
    holder: Option<(ObjectId, RefId)>,
    /// The folded keys of the text columns of the sort, by position in `base`; `None` for an
    /// absent value. For `revision`.
    text_keys: Vec<(Shown, Vec<Option<Box<str>>>)>,
    /// The folded text of each row, for the filter; prepared at the first filter, for
    /// `revision`.
    filter_texts: Option<Vec<String>>,
    sorted: Vec<u32>,
    /// The criteria of `sorted`; `None` after a change of revision.
    sorted_for: Option<SortCriteria>,
    rows: Vec<u32>,
    /// The filter of `rows`; `None` after a new sort.
    rows_for: Option<String>,

    /// The number of computations of `rows`, for the tests.
    #[cfg(test)]
    row_computations: usize,
    /// The number of cells formatted by `cell`, for the tests. A `Cell` (interior mutability,
    /// like a `mutable` member in C++): `cell` only gets `&self`.
    #[cfg(test)]
    formatted_cells: std::cell::Cell<usize>,
    /// The number of icons prepared for every row, for the tests.
    #[cfg(test)]
    icon_computations: usize,
}

impl TableView {
    /// The table of the table view `view` of `app`: the columns of the table of the class shown
    /// (or of its nearest super class that declares one), or else its attributes. The labels
    /// are looked up by [`TableView::relabel`], as at a change of language.
    pub fn new(
        app: &CheckedApp,
        view: &CheckedTableView,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> TableView {
        let class = view.class;
        // The document of the problems has no presentation: its columns are those of Ortelia.
        let declared = match view.document {
            TableDocument::App => app.table_of(model, view.set, class),
            TableDocument::Problems => None,
        };
        let (defs, sort) = match declared {
            Some(table) => (table.columns.clone(), table.sort.clone()),
            // Deduced from the model: the attributes, inherited ones first.
            None => (
                model
                    .class(class)
                    .attributes()
                    .iter()
                    .map(|a| CheckedColumn {
                        icon: None,
                        hide_value: false,
                        shown: Shown::Attribute(a.id()),
                        width: None,
                        align: None,
                        format: None,
                    })
                    .collect(),
                Vec::new(),
            ),
        };
        let columns = (defs.into_iter())
            .map(|mut spec| {
                let icons = (spec.icon.take())
                    .map(|icon| CellIcons::new(app, model, view.set, class, icon));
                column(model, spec, icons)
            })
            .collect();
        let mut table = TableView {
            id: view.id.clone(),
            document: view.document,
            class,
            set: view.set,
            from: view.from,
            start: None,
            data: view.data.clone(),
            follow: view.follow_selection,
            columns,
            sort,
            filter: String::new(),
            layout: 0,
            generation: 0,
            selection: RowSelection::default(),
            toolbar: view.toolbar.clone(),
            context_menu: view.context_menu.clone(),
            revision: None,
            base: Vec::new(),
            holder: None,
            text_keys: Vec::new(),
            filter_texts: None,
            sorted: Vec::new(),
            sorted_for: None,
            rows: Vec::new(),
            rows_for: None,
            #[cfg(test)]
            row_computations: 0,
            #[cfg(test)]
            formatted_cells: std::cell::Cell::new(0),
            #[cfg(test)]
            icon_computations: 0,
        };
        table.relabel(app, model, lookup);
        table
    }

    /// Computes the texts of the columns in the language of `lookup`: the headers, the labels
    /// of the literals, the texts of the values described and the conventions of the values.
    /// The columns keep their place, width and alignment; the sort, the filter and the
    /// selection stay. The texts of the filter are prepared again in the new language, at the
    /// next `prepare`; the sort does not depend on the language (folded raw values, literals in
    /// the order of the model, stored values rather than their texts).
    pub fn relabel(&mut self, app: &CheckedApp, model: &Model, lookup: &mut LabelLookup<'_>) {
        let conventions = Conventions::of(lookup.lang());
        for column in &mut self.columns {
            let label = lookup.shown(self.class, column.shown);
            column.header = match column.shown {
                Shown::Attribute(attr) => {
                    column.format.literals = lookup.literals(model.attribute(attr).attr_type());
                    let feature = match self.document {
                        TableDocument::App => {
                            app.feature_of(model, self.set, self.class, Feature::Attribute(attr))
                        }
                        TableDocument::Problems => None,
                    };
                    column.format.texts = lookup.value_texts(feature);
                    with_unit(label, model.attribute(attr).unit())
                }
                Shown::Link(_) => label,
            };
            column.format.conventions = conventions;
        }
        self.filter_texts = None;
        self.rows_for = None;
    }

    /// Brings the indexes up to date: only what depends on a changed revision, sort or filter
    /// is computed again. The objects no longer in the list leave the selection: the event of
    /// the new selection, if it changed.
    pub fn prepare(&mut self, document: &Document) -> Option<Event> {
        let revision = document.revision();
        let store = document.store();
        let mut event = None;
        if self.revision != Some(revision) {
            self.holder = self.find_holder(store);
            self.base = (self.holder)
                .map(|(parent, list)| store.children(parent, list).to_vec())
                .unwrap_or_default();
            self.revision = Some(revision);
            self.text_keys.clear();
            self.filter_texts = None;
            self.sorted_for = None;
            self.choose_icons(store);
            event = self.forget_removed(store);
        }
        // Each stage compares its key in place, and clears the key of the next one when it
        // computes again: nothing is cloned in a frame where nothing changed.
        if self.sorted_for.as_ref() != Some(&self.sort) {
            self.sort_rows(store);
            self.sorted_for = Some(self.sort.clone());
            self.rows_for = None;
        }
        if self.rows_for.as_ref() != Some(&self.filter) {
            self.filter_rows(store);
            self.rows_for = Some(self.filter.clone());
            #[cfg(test)]
            {
                self.row_computations += 1;
            }
        }
        event
    }

    /// Evaluates for every row the icons whose conditions compare an object to its neighbours.
    fn choose_icons(&mut self, store: &Store) {
        for icons in (self.columns.iter_mut()).filter_map(|column| column.icons.as_mut()) {
            icons.prepare(store, &self.base);
            #[cfg(test)]
            {
                self.icon_computations += usize::from(icons.is_prepared());
            }
        }
    }

    /// Keeps in the selection, the anchor and the cursor only the objects still in the list:
    /// in O(k) for k objects selected. The event of the new selection, if it changed.
    fn forget_removed(&mut self, store: &Store) -> Option<Event> {
        let holder = self.holder;
        let changed = self
            .selection
            .retain_alive(&|obj| in_list(store, holder, obj));
        changed.then(|| self.selection_event())
    }

    /// Applies an intent of the user interface. The indexes follow at the next `prepare`. The
    /// event of the new selection, if the intent changed it.
    pub fn apply(&mut self, intent: TableIntent) -> Option<Event> {
        // The rows shown, borrowed apart from the selection, which changes.
        let rows = TableRows {
            base: &self.base,
            rows: &self.rows,
        };
        let changed = match intent {
            TableIntent::ClickRow { row, toggle, range } => {
                self.selection.click(&rows, row, toggle, range)
            }
            TableIntent::SelectNext => self.selection.step(&rows, true),
            TableIntent::SelectPrevious => self.selection.step(&rows, false),
            TableIntent::ContextClick { row } => self.selection.context_click(&rows, row),
            TableIntent::SortBy { column, add } => {
                if let Some(shown) = self.columns.get(column).map(|c| c.shown) {
                    self.sort_by(shown, add);
                }
                false
            }
            TableIntent::SetFilter(text) => {
                self.filter = text;
                false
            }
            TableIntent::MoveColumn { from, to } => {
                if from < self.columns.len() && from != to {
                    let column = self.columns.remove(from);
                    let to = to.min(self.columns.len());
                    self.columns.insert(to, column);
                    self.layout += 1;
                }
                false
            }
            TableIntent::ResizeColumn { column, width } => {
                if let Some(column) = self.columns.get_mut(column) {
                    column.width = bounded_width(width);
                }
                false
            }
            // The rows stay until the next event.
            TableIntent::ToggleFollow => {
                self.follow = self.follow.map(|active| !active);
                false
            }
        };
        changed.then(|| self.selection_event())
    }

    /// The event of the selection: its objects in the order of the list of the document, which
    /// depends neither on the sort nor on the filter. In O(n), once per change.
    pub(crate) fn selection_event(&self) -> Event {
        let selected = self.selection.selected();
        // One object or none, the common case (click, arrow): no walk of the list to order them.
        if selected.len() <= 1 {
            return Event::select(selected.iter().copied().collect());
        }
        Event::select(
            self.base
                .iter()
                .copied()
                .filter(|obj| selected.contains(obj))
                .collect(),
        )
    }

    /// Applies an event received from another widget: a table whose list is that of an object
    /// received (`from`) shows the list of the objects of the event; the selection becomes those
    /// that are in the list, hidden by the filter or not, and the first of them the anchor and the
    /// current row, to which the interface scrolls if the table follows the selection. Nothing is
    /// sent back. `true` if the table shows one of the objects received, or its list.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
        if self.from.is_some() {
            self.start_from(self.common_start(event, store), store);
        }
        let objects: Vec<ObjectId> = event
            .objects
            .iter()
            .copied()
            .filter(|&obj| in_list(store, self.holder, obj))
            .collect();
        let shows = !objects.is_empty() || (self.from.is_some() && self.holder.is_some());
        if self.follow == Some(true) {
            self.selection.replace_and_reveal(objects);
        } else {
            self.selection.replace(objects);
        }
        shows
    }

    /// The object from which the lists of all the objects of `event` start; `None` if one has no
    /// such object, or if they differ.
    fn common_start(&self, event: &Event, store: &Store) -> Option<ObjectId> {
        let mut starts = event.objects.iter().map(|&obj| self.start_of(store, obj));
        let first = starts.next()??;
        starts.all(|start| start == Some(first)).then_some(first)
    }

    /// The object from which starts the list to show for `obj`: itself if it is of the class
    /// `from`, else the one whose list holds it, up the path of the table.
    fn start_of(&self, store: &Store, obj: ObjectId) -> Option<ObjectId> {
        if self.is_start(store, obj) {
            return Some(obj);
        }
        let mut start = Some(obj).filter(|&obj| store.is_alive(obj))?;
        for &reference in self.data.iter().rev() {
            let (container, held_by) = store.container(start)?;
            start = (held_by == reference).then_some(container)?;
        }
        self.is_start(store, start).then_some(start)
    }

    /// `true` if `data` can start from `obj`: alive, and of the class `from`.
    fn is_start(&self, store: &Store, obj: ObjectId) -> bool {
        self.from.is_some_and(|from| {
            store.is_alive(obj) && store.model().is_subclass_of(store.class_of(obj), from)
        })
    }

    /// Shows the list of `start`. The indexes, positions in the former list, are emptied at once,
    /// and computed again by the next `prepare`.
    fn start_from(&mut self, start: Option<ObjectId>, store: &Store) {
        if start == self.start {
            return;
        }
        self.start = start;
        self.holder = self.find_holder(store);
        self.base.clear();
        self.sorted.clear();
        self.rows.clear();
        self.revision = None;
    }

    /// The object that holds the list, with the reference of the list; `None` if there is no
    /// object to start from, or if an intermediate object is missing.
    fn find_holder(&self, store: &Store) -> Option<(ObjectId, RefId)> {
        let start = match self.from {
            None => store.root()?,
            // The configuration may have changed since the event: the class is checked again.
            Some(_) => self.start.filter(|&obj| self.is_start(store, obj))?,
        };
        let (&list, intermediates) = self.data.split_last()?;
        Some((reach(store, start, intermediates, &Edits::default())?, list))
    }

    /// `true` if the list is that of an object received, and none gave one.
    pub(crate) fn waits_for_start(&self) -> bool {
        self.from.is_some() && self.start.is_none()
    }

    /// The interface scrolls to the current row, once: the table was hidden when it received it.
    pub(crate) fn reveal_current(&mut self) {
        self.selection.reveal_cursor();
    }

    /// The rows shown, for the selection.
    fn shown(&self) -> TableRows<'_> {
        TableRows {
            base: &self.base,
            rows: &self.rows,
        }
    }

    /// A click (`add` false) sorts on this column alone; Shift+click (`add` true) adds it at the
    /// end of the sort. Clicks on a sorted column cycle ascending, descending, no sort.
    fn sort_by(&mut self, attr: Shown, add: bool) {
        let position = self.sort.iter().position(|&(a, _)| a == attr);
        let next = next_order(position.map(|p| self.sort[p].1));
        if !add {
            self.sort = next.map(|order| vec![(attr, order)]).unwrap_or_default();
            return;
        }
        match (position, next) {
            (None, Some(order)) => self.sort.push((attr, order)),
            (Some(p), Some(order)) => self.sort[p].1 = order,
            (Some(p), None) => {
                self.sort.remove(p);
            }
            (None, None) => {}
        }
    }

    /// The layout of the table, for the session state: the columns in the order shown with
    /// their width, the sort and the filter. Columns and criteria are named by the name of
    /// their attribute.
    pub fn session(&self, model: &Model) -> TableSession {
        let name = |shown: Shown| shown.name(model).to_owned();
        TableSession {
            columns: self
                .columns
                .iter()
                .map(|c| ColumnSession {
                    path: name(c.shown),
                    width: Some(c.width),
                })
                .collect(),
            sort: Some(
                self.sort
                    .iter()
                    .map(|&(attr, order)| SortSession {
                        path: name(attr),
                        order,
                    })
                    .collect(),
            ),
            filter: self.filter.clone(),
            follow_selection: self.follow,
        }
    }

    /// Restores a layout saved by [`TableView::session`], once, just after `new`. `app.json`
    /// may have changed since: the saved columns and criteria that name no column of the table,
    /// or one already seen, are ignored; the columns of the table that `saved` does not name
    /// follow the others, in the order of the presentation, with their width.
    pub fn restore(&mut self, saved: &TableSession, model: &Model) {
        // A linear search by name: fewer than a hundred columns.
        let find = |columns: &[Column], path: &str| {
            columns.iter().position(|c| c.shown.name(model) == path)
        };

        // The columns not placed yet stay in `rest`, in their order.
        let mut rest = std::mem::take(&mut self.columns);
        for column in &saved.columns {
            if let Some(position) = find(&rest, &column.path) {
                let mut placed = rest.remove(position);
                if let Some(width) = column.width.filter(|w| w.is_finite()) {
                    placed.width = bounded_width(width);
                }
                self.columns.push(placed);
            }
        }
        self.columns.append(&mut rest);

        if let Some(sort) = &saved.sort {
            self.sort.clear();
            for criterion in sort {
                if let Some(position) = find(&self.columns, &criterion.path) {
                    let attr = self.columns[position].shown;
                    if !self.sort.iter().any(|&(a, _)| a == attr) {
                        self.sort.push((attr, criterion.order));
                    }
                }
            }
        }
        self.filter = saved.filter.clone();
        // Only for a table that has the button.
        self.follow = (self.follow).map(|declared| saved.follow_selection.unwrap_or(declared));
        // The indexes are computed by the first `prepare`, as at any opening; `layout` stays:
        // egui has not kept any width yet.
    }

    /// The number of computations of the rows, for the tests.
    #[cfg(test)]
    pub(crate) fn row_computations(&self) -> usize {
        self.row_computations
    }

    /// The identifier of the view.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The document shown.
    pub(crate) fn document(&self) -> TableDocument {
        self.document
    }

    /// Replaces the selection, the anchor and the current row by their images in a document
    /// rebuilt (the document of the problems), found again by `image`; an object without image
    /// leaves the selection. No event: a rebuild sends nothing.
    pub(crate) fn remap(&mut self, image: &dyn Fn(ObjectId) -> Option<ObjectId>) {
        self.selection.remap(image);
    }

    /// Takes the selection of `old`, the same table before the model or the configuration of the
    /// application changed, and the object from which its list starts, by the `image` of their
    /// objects.
    pub(crate) fn carry(&mut self, old: &TableView, image: &dyn Fn(ObjectId) -> Option<ObjectId>) {
        // The problems are those of another model: none of them stays selected.
        if self.document == TableDocument::App {
            self.selection = old.selection.carried(image);
            self.start = (self.from.and(old.start)).and_then(image);
        }
    }

    /// The generation of the application that the table was built for: part of its layout.
    pub(crate) fn set_generation(&mut self, generation: u64) {
        self.generation = generation;
    }

    /// The table, as the user interface reads it.
    pub fn read<'a>(&'a self, document: &'a Document) -> TableRef<'a> {
        TableRef {
            table: self,
            store: document.store(),
            images: None,
            booleans: None,
        }
    }

    // --- Actions (module `actions`) ---

    /// The object that holds the list, and the reference of the list.
    pub(crate) fn holder(&self) -> Option<(ObjectId, RefId)> {
        self.holder
    }

    /// The entries of the toolbar.
    pub(crate) fn toolbar(&self) -> &[CheckedMenuEntry] {
        &self.toolbar
    }

    /// The entries of the context menu.
    pub(crate) fn context_menu(&self) -> &[CheckedMenuEntry] {
        &self.context_menu
    }

    /// The selection, as an action sees it.
    pub(crate) fn selected(&self) -> Selected<'_> {
        self.selection.current()
    }

    /// The selection that a right click on the row `row` (shown) will give; `None` for a click
    /// outside the rows: the selection as it is.
    pub(crate) fn selected_after_context_click(&self, row: Option<usize>) -> Selected<'_> {
        let obj = row.and_then(|row| self.shown().object_at(row));
        self.selection.after_context_click(obj)
    }

    /// An object was created in the list by an action of the table: the filter is cleared, so
    /// that its row is shown, and it becomes the selection, which scrolls to it. The event of
    /// the selection.
    pub(crate) fn created(&mut self, obj: ObjectId) -> Event {
        self.filter.clear();
        self.selection.set_only(Some(obj))
    }

    /// The object that takes the place of the objects `deleted`, before their deletion: the
    /// first row shown after the last row deleted, else the last row shown before it, else none.
    /// In O(rows shown).
    pub(crate) fn replacement(&self, deleted: &HashSet<ObjectId>) -> Option<ObjectId> {
        let shown = self.shown();
        let last = (0..self.rows.len()).rev().find(|&row| {
            shown
                .object_at(row)
                .is_some_and(|obj| deleted.contains(&obj))
        })?;
        let kept = |row: usize| shown.object_at(row).filter(|obj| !deleted.contains(obj));
        (last + 1..self.rows.len())
            .find_map(kept)
            .or_else(|| (0..last).rev().find_map(kept))
    }

    /// Selects `obj` alone, or nothing, after a deletion. The event of the selection.
    pub(crate) fn select_after_deletion(&mut self, obj: Option<ObjectId>) -> Event {
        self.selection.set_only(obj)
    }

    fn sort_rows(&mut self, store: &Store) {
        // `u32` positions: half the memory of `usize` for 100 000 rows.
        let mut order: Vec<u32> = (0..self.base.len())
            .map(|i| u32::try_from(i).expect("fewer than 2^32 rows"))
            .collect();
        if self.sort.is_empty() {
            self.sorted = order;
            return;
        }
        // The folded keys of the text columns, computed once per revision.
        for &(shown, _) in &self.sort {
            // A reference is sorted by its text, the identifiers of its targets.
            let is_text = match shown {
                Shown::Attribute(attr) => {
                    store.model().attribute(attr).attr_type() == AttrType::String
                }
                Shown::Link(_) => true,
            };
            if is_text && !self.text_keys.iter().any(|(a, _)| *a == shown) {
                let keys = self
                    .base
                    .iter()
                    .map(|&obj| match shown {
                        Shown::Attribute(attr) => match store.get(obj, attr) {
                            Value::Str(text) => Some(fold(text).into_boxed_str()),
                            _ => None,
                        },
                        Shown::Link(reference) => link_text(store, obj, reference)
                            .map(|text| fold(&text).into_boxed_str()),
                    })
                    .collect();
                self.text_keys.push((shown, keys));
            }
        }
        let criteria: Vec<Criterion<'_>> = self
            .sort
            .iter()
            .map(|&(attr, order)| Criterion {
                attr,
                descending: order == SortOrder::Desc,
                text_keys: self
                    .text_keys
                    .iter()
                    .find(|(a, _)| *a == attr)
                    .map(|(_, keys)| keys.as_slice()),
            })
            .collect();
        let base = &self.base;
        // `sort_by` is stable (a merge sort): at equality, the order of the list is kept.
        order.sort_by(|&a, &b| {
            criteria
                .iter()
                .map(|criterion| criterion.compare(store, base, a as usize, b as usize))
                .find(|o| o.is_ne())
                .unwrap_or(Ordering::Equal)
        });
        self.sorted = order;
    }

    fn filter_rows(&mut self, store: &Store) {
        let words = FilterWords::new(&self.filter);
        if words.is_empty() {
            self.rows = self.sorted.clone();
            return;
        }
        // The text of every row, prepared at the first filter of a revision.
        let texts = self.filter_texts.get_or_insert_with(|| {
            self.base
                .iter()
                .map(|&obj| {
                    let mut text = String::new();
                    for column in self.columns.iter().filter(|c| c.filterable()) {
                        push_cell(column.cell(store, obj).text().unwrap_or(""), &mut text);
                    }
                    text
                })
                .collect()
        });
        self.rows = self
            .sorted
            .iter()
            .copied()
            .filter(|&i| words.all_in(&texts[i as usize]))
            .collect();
    }
}

/// The rows shown by a table: positions in the objects of the list. Its own type, borrowed
/// from the fields of the table, so that the selection of the table can change while it is
/// borrowed.
struct TableRows<'a> {
    base: &'a [ObjectId],
    rows: &'a [u32],
}

impl VisibleRows for TableRows<'_> {
    fn object_at(&self, row: usize) -> Option<ObjectId> {
        let &position = self.rows.get(row)?;
        Some(self.base[position as usize])
    }

    fn row_of(&self, obj: ObjectId) -> Option<usize> {
        self.rows
            .iter()
            .position(|&position| self.base[position as usize] == obj)
    }
}

/// The sort of a column after a click on its header: ascending, descending, none.
pub(crate) fn next_order(order: Option<SortOrder>) -> Option<SortOrder> {
    match order {
        None => Some(SortOrder::Asc),
        Some(SortOrder::Asc) => Some(SortOrder::Desc),
        Some(SortOrder::Desc) => None,
    }
}

/// The arrow that a header shows for a sort.
pub(crate) fn sort_arrow(order: SortOrder) -> &'static str {
    match order {
        SortOrder::Asc => "⏶",
        SortOrder::Desc => "⏷",
    }
}

/// A width of a column, kept within the bounds of `app.json`: a width kept here can be
/// written there.
fn bounded_width(width: f32) -> f32 {
    width.clamp(MIN_COLUMN_WIDTH as f32, MAX_COLUMN_WIDTH as f32)
}

/// A column whose cells have the icons `icons`, without its texts: [`TableView::relabel`] gives
/// them.
fn column(model: &Model, spec: CheckedColumn, icons: Option<CellIcons>) -> Column {
    let attr_type = spec
        .shown
        .attribute()
        .map(|attr| model.attribute(attr).attr_type());
    // A reference has the alignment and the width of a text.
    let like = attr_type.unwrap_or(AttrType::String);
    let align = match spec.hide_value {
        // An icon alone.
        true => Align::Center,
        false => default_align(like),
    };
    let icon_room = match &icons {
        Some(_) if !spec.hide_value => CELL_ICON_ROOM,
        _ => 0.0,
    };
    Column {
        shown: spec.shown,
        attr_type,
        header: String::new(),
        align: spec.align.unwrap_or(align),
        // At most 2 000 points (checked): exact as a float.
        width: (spec.width).map_or(default_width(like) + icon_room, |w| w as f32),
        icons,
        hide_value: spec.hide_value,
        format: ValueFormat {
            conventions: Conventions::English,
            // `None`: the default pattern of the language, chosen by the format.
            pattern: spec.format,
            literals: Vec::new(),
            texts: Vec::new(),
        },
    }
}

/// `true` if `obj` is in the list held by `holder`: alive, and contained by it. In O(1), even
/// for a list of 100 000 objects. An identifier is never reused: a removed object cannot be
/// mistaken for another one.
fn in_list(store: &Store, holder: Option<(ObjectId, RefId)>, obj: ObjectId) -> bool {
    holder.is_some() && store.is_alive(obj) && store.container(obj) == holder
}

/// A criterion of the sort, ready to compare two rows.
struct Criterion<'a> {
    /// An attribute, when the column has no folded keys (a reference always has them).
    attr: Shown,
    descending: bool,
    /// The folded keys, for a text column.
    text_keys: Option<&'a [Option<Box<str>>]>,
}

impl Criterion<'_> {
    /// Compares the rows at the positions `a` and `b` of `base`: absent values last, whatever
    /// the direction.
    fn compare(&self, store: &Store, base: &[ObjectId], a: usize, b: usize) -> Ordering {
        let ordering = match self.text_keys {
            Some(keys) => match (&keys[a], &keys[b]) {
                (Some(x), Some(y)) => x.cmp(y),
                (x, y) => return absent_last(x.is_none(), y.is_none()),
            },
            None => {
                let Shown::Attribute(attr) = self.attr else {
                    unreachable!("a reference is sorted by its folded keys")
                };
                let (x, y) = (store.get(base[a], attr), store.get(base[b], attr));
                if x == Value::Unset || y == Value::Unset {
                    return absent_last(x == Value::Unset, y == Value::Unset);
                }
                value_order(&x, &y)
            }
        };
        if self.descending {
            ordering.reverse()
        } else {
            ordering
        }
    }
}

/// The natural order of two values of one attribute, neither absent; the texts are compared by
/// their folded keys instead.
pub(crate) fn value_order(x: &Value<'_>, y: &Value<'_>) -> Ordering {
    match (x, y) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Float(x), Value::Float(y)) => x.total_cmp(y),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Enum(x), Value::Enum(y)) => x.cmp(y),
        (Value::Date(x), Value::Date(y)) => x.cmp(y),
        (Value::DateTime(x), Value::DateTime(y)) => x.cmp(y),
        // Two values of one attribute have the same type.
        _ => Ordering::Equal,
    }
}

/// The order of two values of which one at least is absent: the absent one last.
pub(crate) fn absent_last(a_absent: bool, b_absent: bool) -> Ordering {
    match (a_absent, b_absent) {
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => Ordering::Equal,
    }
}

/// A table, as the user interface reads it: the state of the table and the store of its
/// values. Prepared by [`TableView::prepare`] for this frame.
#[derive(Clone, Copy)]
pub struct TableRef<'a> {
    table: &'a TableView,
    store: &'a Store,
    /// The images of the files that its objects designate; `None` for the document of the
    /// problems, whose objects designate none.
    images: Option<Images<'a>>,
    /// The texts of `true` and of `false`, for a boolean that a column hides.
    booleans: Option<[&'a str; 2]>,
}

impl<'a> TableRef<'a> {
    /// The same table, with the images of the objects that it shows.
    pub(crate) fn images(self, images: Images<'a>) -> TableRef<'a> {
        TableRef {
            images: Some(images),
            ..self
        }
    }

    /// The same table, with the texts of `true` and of `false`.
    pub(crate) fn booleans(self, booleans: [&'a str; 2]) -> TableRef<'a> {
        TableRef {
            booleans: Some(booleans),
            ..self
        }
    }

    /// The identifier of the view: a key for the state the interface keeps.
    pub fn id(&self) -> &'a str {
        &self.table.id
    }

    /// The columns, in the order shown.
    pub fn columns(&self) -> &'a [Column] {
        &self.table.columns
    }

    /// The indicator of the sort of the column at `column`: `⏶` (ascending) or `⏷`, followed
    /// by its rank when several columns are sorted; `None` if it is not sorted.
    pub fn sort_indicator(&self, column: usize) -> Option<String> {
        let attr = self.table.columns.get(column)?.shown;
        let sort = &self.table.sort;
        let rank = sort.iter().position(|&(a, _)| a == attr)?;
        let arrow = sort_arrow(sort[rank].1);
        Some(if sort.len() > 1 {
            format!("{arrow} {}", rank + 1)
        } else {
            arrow.to_string()
        })
    }

    /// The number of rows shown.
    pub fn row_count(&self) -> usize {
        self.table.rows.len()
    }

    /// The number of objects of the list.
    pub fn total_count(&self) -> usize {
        self.table.base.len()
    }

    /// The counter of the rows shown: `3 / 10`.
    pub fn counter(&self) -> String {
        format!("{} / {}", self.row_count(), self.total_count())
    }

    /// The cell at the row `row` (shown) and the column `column`, formatted now, with its icon.
    pub fn cell(&self, row: usize, column: usize) -> CellView {
        let (Some(&position), Some(column)) =
            (self.table.rows.get(row), self.table.columns.get(column))
        else {
            return CellView {
                icon: None,
                value: Cell::Empty,
                hidden: None,
            };
        };
        #[cfg(test)]
        self.table
            .formatted_cells
            .set(self.table.formatted_cells.get() + 1);
        let position = position as usize;
        let obj = self.table.base[position];
        let icon = (column.icons.as_ref())
            .and_then(|icons| icons.icon(self.store, obj, position, self.images));
        let value = column.cell(self.store, obj);
        let (value, hidden) = if column.hide_value {
            (Cell::Empty, self.text(value))
        } else {
            (value, None)
        };
        CellView {
            icon,
            value,
            hidden,
        }
    }

    /// The text of the value `cell`; `None` without value.
    fn text(&self, cell: Cell) -> Option<String> {
        match cell {
            Cell::Empty => None,
            Cell::Text(text) => Some(text),
            Cell::Check(checked) => {
                let [yes, no] = self.booleans?;
                Some(if checked { yes } else { no }.to_owned())
            }
        }
    }

    /// The object of the row `row` (shown); `None` past the last row.
    pub fn object(&self, row: usize) -> Option<ObjectId> {
        self.table.shown().object_at(row)
    }

    /// The state of the button "Follow selection": `true` while it is active, `None` without the
    /// button. A click on it gives [`TableIntent::ToggleFollow`].
    pub fn follow(&self) -> Option<bool> {
        self.table.follow
    }

    /// The text of the filter.
    pub fn filter(&self) -> &'a str {
        &self.table.filter
    }

    /// The layout, to be compared: changes when columns change places, and when the design mode
    /// builds the table again.
    pub fn layout(&self) -> (u64, u64) {
        (self.table.generation, self.table.layout)
    }

    /// `true` if the object of the row `row` (shown) is selected: the row is highlighted.
    pub fn is_selected(&self, row: usize) -> bool {
        self.object(row)
            .is_some_and(|obj| self.table.selection.contains(obj))
    }

    /// The number of the moves of the current row by the arrows: when it changes, the interface
    /// scrolls to [`TableRef::cursor_row`], once.
    pub fn cursor_moves(&self) -> u64 {
        self.table.selection.cursor_moves()
    }

    /// The row shown of the current row; `None` without current row, or if the filter hides it.
    /// A walk of the rows: asked only when `cursor_moves` changed.
    pub fn cursor_row(&self) -> Option<usize> {
        self.table.shown().row_of(self.table.selection.cursor()?)
    }
}

#[cfg(test)]
mod icon_tests;
#[cfg(test)]
mod received_tests;
#[cfg(test)]
mod selection_tests;
#[cfg(test)]
mod tests;
