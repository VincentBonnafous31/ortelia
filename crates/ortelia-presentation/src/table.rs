//! The table view: the objects of a list of the document, or of several gathered, one row per object.
//!
//! [`TableView`] holds the whole state of a table (order and widths of the columns, sort,
//! filter) and its indexes, computed by [`TableView::prepare`] at each frame, only when what
//! they depend on changed; a table that a tab hides only follows its list. [`TableRef`] is what the user interface reads: the columns, the
//! number of rows, and the cells, computed on demand, row by row, for the visible rows only.
//!
//! The rows are indexed in three stages, each with the parameters it was computed with, like a
//! cache key:
//! 1. `base`: the objects of the list, in the order of the document (revision);
//! 2. `sorted`: positions in `base`, sorted (revision, sort);
//! 3. `rows`: `sorted`, filtered (revision, sort, filter, filters of the columns, prepared filter).
//!
//! The icons and the styles of the cells are computed for the rows asked only, but those whose
//! conditions compare an object to its neighbours: these conditions are evaluated for every row,
//! once per revision (`ListSections::prepare`).
//!
//! The columns are those of each class of the rows (module `columns`): a column has a source per
//! class, and a cell is empty when the class of its row has none.
//!
//! The selection (module `selection`) is a set of objects, not of rows: it follows the sort
//! without computation, and an object hidden by the filter stays selected. Each change of the
//! selection gives an [`Event`], which the broker delivers.

use std::collections::HashSet;

use ortelia_config::{
    Align, CheckedApp, CheckedTableView, ColumnShown, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH,
    RowHeight, SetId, SortOrder, TableDocument, TableOptions,
};
use ortelia_model::condition::reach;
use ortelia_model::document::Document;
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Edits;

use crate::actions::TableList;
use crate::broker::Event;
use crate::cell_style::{CellStyle, ListStyles, RowStyle};
use crate::format::Cell;
use crate::images::Images;
use crate::kept_lists::KeptLists;
use crate::labels::LabelLookup;
use crate::object_icon::{CellIcons, ObjectIcon};
use crate::selection::{RowSelection, Selected, VisibleRows};
use crate::session::{ColumnSession, SortSession, TableSession};
use crate::sort_key::{self, SortKey};
use crate::{Intent, MenuNode};
use ortelia_config::CheckedMenuEntry;

mod columns;
mod export;
mod filters;
mod prepared;

pub use columns::Column;
use columns::{Source, session_name};
use filters::OpenFilter;
pub use filters::{
    Bound, BoundView, FilterContent, FilterIntent, FilterValues, OpenFilterRef, ValueChoice,
};
pub use prepared::PreparedFilter;
use prepared::PreparedFilters;

/// The criteria of a sort: columns and directions, the first one first.
pub(crate) type SortCriteria = Vec<(ColumnShown, SortOrder)>;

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
    /// A change of the filters of the columns.
    Filter(FilterIntent),
    /// The choice of the prepared filter at this place among [`TableRef::prepared_filters`], or of
    /// every row.
    ChooseFilter(Option<usize>),
    /// The column at `from` goes to the position `to` (positions after the move).
    MoveColumn { from: usize, to: usize },
    /// The column at `column` was resized to `width` points.
    ResizeColumn { column: usize, width: f32 },
    /// Shows or hides the column at `choice` among those of [`crate::AppState::column_menu`].
    ShowColumn { choice: usize, shown: bool },
    /// Gives back to the columns the place and the width that the presentation declares, and shows
    /// those that it shows.
    ResetColumns,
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

/// How the cells of a column are placed, in a table of the window or in a table of texts of a form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellLayout {
    pub align: Align,
    /// `true` if the cells keep room for an icon at their left edge, [`CELL_ICON_ROOM`], whether
    /// their row has one or not: their values stay aligned.
    pub icon_room: bool,
    /// `true` if the cells show their icon only, placed by `align`.
    pub hides_value: bool,
}

impl CellLayout {
    /// That of a column whose alignment is `declared`, or else `of_type`, the one of the type of
    /// its values.
    pub(crate) fn new(
        declared: Option<Align>,
        of_type: Align,
        has_icon: bool,
        hides_value: bool,
    ) -> CellLayout {
        let default = match hides_value {
            // An icon alone.
            true => Align::Center,
            false => of_type,
        };
        CellLayout {
            align: declared.unwrap_or(default),
            icon_room: has_icon && !hides_value,
            hides_value,
        }
    }
}

/// A cell of a table, as the interface draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellView {
    /// The icon of the row in this column.
    pub icon: Option<ObjectIcon>,
    /// The value shown; `Empty` if the cell hides it.
    pub value: Cell,
    /// The text of the value that the cell hides: the tooltip of the cell, and the name of its
    /// icon. `None` for a value shown or absent.
    pub hidden: Option<String>,
}

impl CellView {
    /// The cell of the value `value`, which only gives its text if the column `hides_value`; that
    /// of a boolean is given by `boolean`.
    pub(crate) fn new(
        icon: Option<ObjectIcon>,
        value: Cell,
        hides_value: bool,
        boolean: impl FnOnce(bool) -> Option<String>,
    ) -> CellView {
        let (value, hidden) = match hides_value {
            true => (Cell::Empty, value.described(boolean)),
            false => (value, None),
        };
        CellView {
            icon,
            value,
            hidden,
        }
    }
}

/// The state and the indexes of a table view.
#[derive(Debug)]
pub struct TableView {
    id: String,
    /// The document shown: that of the application, or that of the problems, whose model gives
    /// `data` and the columns.
    document: TableDocument,
    /// The language of its texts.
    lang: String,
    /// The set of presentations of its columns and of the texts of its values; `None` for the
    /// document of the problems, which has no presentation.
    set: Option<SetId>,
    /// The lists whose objects are not deleted one by one, for the action `Delete`.
    kept_lists: KeptLists,
    /// The class of the object received from which `data` starts; `None` for the root.
    from: Option<ClassId>,
    /// The object from which `data` starts, given by the last event received; always `None`
    /// without `from`.
    start: Option<ObjectId>,
    /// The containment references from there to the list. Each list crossed before the last one
    /// gathers those of its objects.
    data: Vec<RefId>,
    /// The state of the button "Follow selection"; `None` without the button.
    follow: Option<bool>,
    /// What it has around its rows.
    options: TableOptions,
    /// The icons of the objects of the rows, before the first column; `None` without this option.
    row_icons: Option<CellIcons>,
    /// The styles of its rows.
    row_styles: ListStyles,
    /// In their order, those that are not shown included: the positions of the intents and of
    /// [`TableRef`] are among those shown.
    columns: Vec<Column>,
    /// The criteria, by attribute rather than position: moving a column does not change them.
    sort: SortCriteria,
    filter: String,
    prepared: PreparedFilters,
    /// The filter of the column that the user opened.
    open_filter: Option<OpenFilter>,
    /// Incremented when a column moves, appears or disappears: tells the interface that the columns
    /// changed places (egui keeps the widths by position).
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
    /// The object from which `data` starts, for `revision`: the root, or `start` while it is of
    /// the right class. An object is in the list if `data` goes from this one to it: checked
    /// without going through the list.
    origin: Option<ObjectId>,
    /// The list where its actions create objects: the only one, for `revision`, or that of the
    /// selection if `data` gathers several.
    list: TableList,
    /// The folded texts of the columns of the sort that have texts, by position in `base`; `None`
    /// for a text absent, or a row that shows none. For `revision`.
    text_keys: Vec<(ColumnShown, Vec<Option<Box<str>>>)>,
    /// The folded text of each row, for the filter; prepared at the first filter, for
    /// `revision`.
    filter_texts: Option<Vec<String>>,
    sorted: Vec<u32>,
    /// The criteria of `sorted`; `None` after a change of revision.
    sorted_for: Option<SortCriteria>,
    rows: Vec<u32>,
    /// The filter of `rows`; `None` after a new sort, a change of the filter of a column, or the
    /// choice of a prepared filter.
    rows_for: Option<String>,

    /// The number of computations of `rows`, for the tests.
    #[cfg(test)]
    row_computations: usize,
    /// The number of cells formatted by `cell`, for the tests. A `Cell` (interior mutability,
    /// like a `mutable` member in C++): `cell` only gets `&self`.
    #[cfg(test)]
    formatted_cells: std::cell::Cell<usize>,
    /// The number of icons and of styles evaluated for every row, for the tests.
    #[cfg(test)]
    list_evaluations: usize,
}

impl TableView {
    /// The table of the table view `view` of `app`: the columns of the table of each class of its
    /// rows (or of its nearest super class that declares one), or else its attributes. The labels
    /// are looked up by [`TableView::relabel`], as at a change of language.
    pub fn new(
        app: &CheckedApp,
        view: &CheckedTableView,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> TableView {
        let set = (view.document == TableDocument::App).then_some(view.set);
        let section = set.and_then(|set| app.list_table(model, set, view.class));
        let options = match set {
            Some(_) => section.map(|table| table.options).unwrap_or_default(),
            // The problems.
            None => TableOptions {
                filter: true,
                counter: true,
                ..TableOptions::default()
            },
        };
        let (columns, sort) =
            columns::columns_of(app, model, set, view.class, options.column_choice);
        let prepared = section.map(|table| PreparedFilters::new(&table.prepared_filters));
        let row_icons = (set.filter(|_| options.object_icon))
            .map(|set| CellIcons::of_objects(app, model, set, view.class));
        let row_styles = ListStyles::of_rows(app, model, set, view.class);
        let mut table = TableView {
            id: view.id.clone(),
            document: view.document,
            lang: String::new(),
            set,
            kept_lists: set
                .map(|set| KeptLists::new(app, model, set))
                .unwrap_or_default(),
            from: view.from,
            start: None,
            data: view.data.clone(),
            follow: view.follow_selection,
            options,
            row_icons,
            row_styles,
            columns,
            sort,
            filter: String::new(),
            prepared: prepared.unwrap_or_default(),
            open_filter: None,
            layout: 0,
            generation: 0,
            selection: RowSelection::default(),
            toolbar: view.toolbar.clone(),
            context_menu: view.context_menu.clone(),
            revision: None,
            base: Vec::new(),
            origin: None,
            list: match view.is_gathered(model) {
                true => TableList::OfSelection,
                false => TableList::Only(None),
            },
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
            list_evaluations: 0,
        };
        table.relabel(app, model, lookup);
        table
    }

    /// Computes the texts of the columns in the language and the units of `lookup`: the headers, the labels
    /// of the literals, the texts of the values described and the conventions of the values.
    /// The columns keep their place, width and alignment; the sort, the filters and the
    /// selection stay, but for the filter of a column of labels, which keeps texts of the former
    /// language. The filter open is closed: its texts are those of the former language. The
    /// texts of the filter are prepared again in the new language, at the next `prepare`; the sort
    /// too if a column shows labels, or if the units change how one compares: otherwise it depends
    /// on neither (folded raw values, literals in the order of the model, stored values rather than
    /// their texts).
    pub fn relabel(&mut self, app: &CheckedApp, model: &Model, lookup: &mut LabelLookup<'_>) {
        for column in &mut self.columns {
            if column.relabel(app, model, self.set, lookup) {
                self.sorted_for = None;
            }
        }
        self.prepared.relabel(lookup);
        self.open_filter = None;
        self.filter_texts = None;
        self.rows_for = None;
        // Not for a change of unit: the labels keep that of the model.
        if self.lang == lookup.lang() {
            return;
        }
        lookup.lang().clone_into(&mut self.lang);
        for column in self.columns.iter_mut().filter(|c| c.shows_labels()) {
            column.filter = None;
            self.text_keys.clear();
            self.sorted_for = None;
        }
    }

    /// Brings the indexes up to date: only what depends on a changed revision, sort or filter
    /// is computed again. The objects no longer in the list leave the selection: the event of
    /// the new selection, if it changed.
    pub fn prepare(&mut self, document: &Document) -> Option<Event> {
        let event = self.follow(document);
        self.arrange(document.store());
        event
    }

    /// The part of [`TableView::prepare`] that a table needs even hidden: its list, and the
    /// selection of the objects still in it. At a new revision, the rows shown, positions in the
    /// former list, are emptied until [`TableView::arrange`].
    pub(crate) fn follow(&mut self, document: &Document) -> Option<Event> {
        let revision = document.revision();
        let store = document.store();
        if self.revision == Some(revision) {
            return None;
        }
        self.locate(store);
        self.base = (self.origin)
            .map(|origin| gather(store, origin, &self.data))
            .unwrap_or_default();
        self.revision = Some(revision);
        self.text_keys.clear();
        self.filter_texts = None;
        self.prepared.forget_answers();
        self.forget_open_content();
        self.sorted.clear();
        self.sorted_for = None;
        self.rows.clear();
        self.forget_removed(store)
    }

    /// The other part, for a table shown: its icons, its styles and its rows, sorted and filtered,
    /// for the list of the last [`TableView::follow`].
    fn arrange(&mut self, store: &Store) {
        // The first time for this list.
        if self.sorted_for.is_none() {
            self.prepare_looks(store);
        }
        // Each stage compares its key in place, and clears the key of the next one when it
        // computes again: nothing is cloned in a frame where nothing changed.
        if self.sorted_for.as_ref() != Some(&self.sort) {
            self.sort_rows(store);
            self.sorted_for = Some(self.sort.clone());
            self.rows_for = None;
        }
        if self.rows_for.as_ref() != Some(&self.filter) {
            self.rows = self.kept_rows(store, None);
            self.rows_for = Some(self.filter.clone());
            #[cfg(test)]
            {
                self.row_computations += 1;
            }
        }
        self.fill_open_filter(store);
    }

    /// Evaluates for every row the icons and the styles whose conditions compare an object to its
    /// neighbours.
    fn prepare_looks(&mut self, store: &Store) {
        let columns = (self.columns.iter_mut()).filter_map(|column| column.icons.as_mut());
        for icons in columns.chain(&mut self.row_icons) {
            icons.prepare(store, &self.base);
            #[cfg(test)]
            {
                self.list_evaluations += usize::from(icons.is_prepared());
            }
        }
        let columns = self.columns.iter_mut().map(|column| &mut column.styles);
        for styles in columns.chain([&mut self.row_styles]) {
            styles.prepare(store, &self.base);
            #[cfg(test)]
            {
                self.list_evaluations += usize::from(styles.is_prepared());
            }
        }
    }

    /// Keeps in the selection, the anchor and the cursor only the objects still in the list:
    /// in O(k) for k objects selected. The event of the new selection, if it changed.
    fn forget_removed(&mut self, store: &Store) -> Option<Event> {
        let (origin, data) = (self.origin, &self.data);
        let changed = self
            .selection
            .retain_alive(&|obj| in_list(store, origin, data, obj));
        changed.then(|| self.selection_event())
    }

    /// Applies an intent of the user interface; nothing for a change that the options of the table
    /// do not allow. The indexes follow at the next `prepare`. The event of the new selection, if
    /// the intent changed it.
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
                if let Some(place) = self.place_of(column).filter(|_| self.options.sortable) {
                    self.sort_by(self.columns[place].shown, add);
                }
                false
            }
            TableIntent::SetFilter(text) => {
                self.filter = text;
                self.forget_open_content();
                false
            }
            TableIntent::Filter(intent) => {
                self.apply_filter(intent);
                false
            }
            TableIntent::ChooseFilter(place) => {
                if self.prepared.choose(place) {
                    self.rows_for = None;
                    self.forget_open_content();
                }
                false
            }
            TableIntent::MoveColumn { from, to } => {
                let places = (self.place_of(from), self.place_of(to));
                if self.options.movable
                    && from != to
                    && let (Some(from), Some(to)) = places
                {
                    // Past the column that was there, whatever is hidden between them.
                    let column = self.columns.remove(from);
                    self.columns.insert(to, column);
                    self.layout += 1;
                }
                false
            }
            TableIntent::ResizeColumn { column, width } => {
                if let Some(place) = self.place_of(column).filter(|_| self.options.resizable) {
                    self.columns[place].width = bounded_width(width);
                }
                false
            }
            TableIntent::ShowColumn { choice, shown } => {
                let column = self.columns.get(choice);
                if self.options.column_choice && column.is_some_and(|c| self.is_changeable(c)) {
                    self.show_column(choice, shown);
                }
                false
            }
            TableIntent::ResetColumns => {
                if self.options.column_choice {
                    self.reset_columns();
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

    /// The columns shown, in their order.
    fn shown_columns(&self) -> impl Iterator<Item = &Column> {
        self.columns.iter().filter(|column| column.visible)
    }

    /// The place among all the columns of the one at `position` among those shown.
    fn place_of(&self, position: usize) -> Option<usize> {
        let mut shown = (0..self.columns.len()).filter(|&place| self.columns[place].visible);
        shown.nth(position)
    }

    /// `false` for the only column shown: without any header, no column could come back.
    fn is_changeable(&self, column: &Column) -> bool {
        !column.visible || self.shown_columns().nth(1).is_some()
    }

    /// The entries of the menu of the columns: a box for each one, then `reset`. None if the user
    /// does not choose them.
    pub(crate) fn column_nodes<'a>(&'a self, reset: &'a str) -> Vec<MenuNode<'a>> {
        if !self.options.column_choice {
            return Vec::new();
        }
        let item = |label, enabled, checked, intent| MenuNode::Item {
            label,
            shortcut: None,
            enabled,
            intent: Intent::table(&self.id, intent),
            checked,
        };
        let boxes = self.columns.iter().enumerate().map(|(choice, column)| {
            let shown = !column.visible;
            let intent = TableIntent::ShowColumn { choice, shown };
            let checked = Some(column.visible);
            item(column.header(), self.is_changeable(column), checked, intent)
        });
        let reset = item(reset, true, None, TableIntent::ResetColumns);
        boxes.chain([MenuNode::Separator, reset]).collect()
    }

    /// Shows or hides the column at `place`. Hidden, it leaves the filter and loses its own, and
    /// leaves the sort too if the user can change it: no header would tell that the rows follow it,
    /// nor remove it.
    fn show_column(&mut self, place: usize, shown: bool) {
        let column = &mut self.columns[place];
        if column.visible == shown {
            return;
        }
        column.visible = shown;
        column.filter = None;
        self.open_filter = None;
        let property = column.shown;
        if !shown && self.options.sortable {
            self.sort.retain(|&(sorted, _)| sorted != property);
            self.text_keys.retain(|&(sorted, _)| sorted != property);
        }
        self.filter_texts = None;
        self.rows_for = None;
        self.layout += 1;
    }

    fn reset_columns(&mut self) {
        for place in 0..self.columns.len() {
            let declared = self.columns[place].declared;
            self.columns[place].width = declared.width;
            self.show_column(place, declared.visible);
        }
        self.columns.sort_by_key(|column| column.declared.place);
        self.layout += 1;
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
            .filter(|&obj| in_list(store, self.origin, &self.data, obj))
            .collect();
        let shows = !objects.is_empty() || (self.from.is_some() && self.shows_list());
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
        origin_of(store, &self.data, obj).filter(|&start| self.is_start(store, start))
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
        self.locate(store);
        self.base.clear();
        self.sorted.clear();
        self.rows.clear();
        self.revision = None;
    }

    /// Finds the object from which `data` starts, and the one that holds the list if there is
    /// only one.
    fn locate(&mut self, store: &Store) {
        self.origin = match self.from {
            None => store.root(),
            // The configuration may have changed since the event: the class is checked again.
            Some(_) => self.start.filter(|&obj| self.is_start(store, obj)),
        };
        if let TableList::Only(only) = &mut self.list {
            let (origin, data) = (self.origin, &self.data);
            *only = data.split_last().and_then(|(&list, intermediates)| {
                let holder = reach(store, origin?, intermediates, &Edits::default())?;
                Some((holder, list))
            });
        }
    }

    /// `true` if there is a list to show, even empty.
    fn shows_list(&self) -> bool {
        match self.list {
            TableList::Only(list) => list.is_some(),
            TableList::OfSelection => self.origin.is_some(),
        }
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
    fn sort_by(&mut self, attr: ColumnShown, add: bool) {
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

    /// The layout of the table, for the session state: the columns in their order with their width,
    /// those that the user showed or hid, and their filters; the sort, the filter of text and the
    /// prepared filter.
    pub fn session(&self, model: &Model) -> TableSession {
        TableSession {
            columns: self
                .columns
                .iter()
                .map(|c| ColumnSession {
                    name: session_name(c.shown, model),
                    width: Some(c.width),
                    hidden: (c.visible != c.declared.visible).then_some(!c.visible),
                    filter: c.filter_session(),
                })
                .collect(),
            sort: Some(
                self.sort
                    .iter()
                    .map(|&(shown, order)| SortSession {
                        name: session_name(shown, model),
                        order,
                    })
                    .collect(),
            ),
            filter: self.filter.clone(),
            prepared_filter: self.prepared.session(),
            follow_selection: self.follow,
            unkept: !self.options.keep_settings,
        }
    }

    /// `true` if the session state keeps its layout from one opening to the next.
    pub(crate) fn keeps_settings(&self) -> bool {
        self.options.keep_settings
    }

    /// Restores a layout saved by [`TableView::session`], once, just after `new`. `app.json`
    /// may have changed since: the saved columns and criteria that name no column of the table,
    /// or one already seen, are ignored; the columns of the table that `saved` does not name
    /// follow the others, in the order of the presentation, with their width. What the table no
    /// longer lets change is ignored too, for it would stay for ever: a filter without its text
    /// would hide rows.
    pub fn restore(&mut self, saved: &TableSession, model: &Model) {
        // Linear searches by name: fewer than a hundred columns.
        let place = |column: &Column| {
            let name = session_name(column.shown, model);
            saved.columns.iter().position(|saved| saved.name == name)
        };
        for column in &mut self.columns {
            let Some(saved) = place(column).map(|place| &saved.columns[place]) else {
                continue;
            };
            let width = saved.width.filter(|w| w.is_finite());
            if let Some(width) = width.filter(|_| self.options.resizable) {
                column.width = bounded_width(width);
            }
            if let Some(hidden) = saved.hidden.filter(|_| self.options.column_choice) {
                column.visible = !hidden;
            }
            let filter = (saved.filter.as_ref()).filter(|_| self.options.column_filter);
            if let Some(filter) = filter.filter(|_| column.visible) {
                column.restore_filter(filter, model);
            }
        }
        // Those that were shown may have disappeared.
        if self.shown_columns().next().is_none() {
            for column in &mut self.columns {
                column.visible = column.declared.visible;
            }
        }
        if self.options.movable {
            // Stable: the columns not saved follow the others, in their order.
            (self.columns).sort_by_key(|column| place(column).unwrap_or(usize::MAX));
        }

        if let Some(sort) = saved.sort.as_ref().filter(|_| self.options.sortable) {
            let declared = std::mem::take(&mut self.sort);
            let sorts = |sort: &SortCriteria, attr| sort.iter().any(|&(a, _)| a == attr);
            for criterion in sort {
                let named = |column: &&Column| session_name(column.shown, model) == criterion.name;
                if let Some(column) = self.columns.iter().find(named) {
                    // Only the presentation sorts by a hidden column.
                    let allowed = column.visible || sorts(&declared, column.shown);
                    if allowed && !sorts(&self.sort, column.shown) {
                        self.sort.push((column.shown, criterion.order));
                    }
                }
            }
        }
        if self.options.filter {
            self.filter.clone_from(&saved.filter);
        }
        self.prepared.restore(saved.prepared_filter.as_deref());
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

    pub(crate) fn kept_lists(&self) -> &KeptLists {
        &self.kept_lists
    }

    /// The list where its actions create objects.
    pub(crate) fn creation_list(&self) -> TableList {
        self.list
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

    /// An object was created in the list by an action of the table: the filters are cleared, so
    /// that its row is shown, and it becomes the selection, which scrolls to it. The event of
    /// the selection.
    pub(crate) fn created(&mut self, obj: ObjectId) -> Event {
        self.clear_filters();
        self.selection.set_only(Some(obj))
    }

    /// The object that takes the place of the objects `deleted`, before their deletion: the
    /// first row shown after the last row deleted, else the last row shown before it, else none.
    /// In O(rows shown).
    pub(crate) fn replacement(
        &mut self,
        deleted: &HashSet<ObjectId>,
        store: &Store,
    ) -> Option<ObjectId> {
        // Hidden by a tab, it may not have its rows.
        self.arrange(store);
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
        let mut rows = sort_key::positions(self.base.len());
        if self.sort.is_empty() {
            self.sorted = rows;
            return;
        }
        // The folded texts, computed once per revision.
        for &(shown, _) in &self.sort {
            if !self.text_keys.iter().any(|(a, _)| *a == shown)
                && let Some(column) = column_of(&self.columns, shown)
                && column.sources.iter().any(Source::is_text)
            {
                let text =
                    |&obj: &ObjectId| (column.source(store.class_of(obj))?).folded_text(store, obj);
                self.text_keys
                    .push((shown, self.base.iter().map(text).collect()));
            }
        }
        let criteria: Vec<(Vec<SortKey<'_>>, SortOrder)> = (self.sort.iter())
            .filter_map(|&(shown, order)| {
                let column = column_of(&self.columns, shown)?;
                let texts = self.text_keys.iter().find(|(a, _)| *a == shown);
                let key = |(row, &obj): (usize, &ObjectId)| {
                    if let Some(text) = texts.and_then(|(_, texts)| texts[row].as_deref()) {
                        return SortKey::Text(text.into());
                    }
                    (column.source(store.class_of(obj)))
                        .map_or(SortKey::Absent, |source| source.sort_key(store, obj))
                };
                Some((self.base.iter().enumerate().map(key).collect(), order))
            })
            .collect();
        sort_key::sort_rows(&mut rows, &criteria);
        self.sorted = rows;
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

/// The first sort of a list: the first one of `sorts` of which a criterion has a column, that
/// `column` gives; its criteria without column are left out.
pub(crate) fn first_sort<'s, C>(
    sorts: impl Iterator<Item = &'s SortCriteria>,
    column: impl Fn(ColumnShown) -> Option<C>,
) -> Vec<(C, SortOrder)> {
    sorts
        .map(|sort| {
            (sort.iter())
                .filter_map(|&(shown, order)| Some((column(shown)?, order)))
                .collect::<Vec<_>>()
        })
        .find(|criteria| !criteria.is_empty())
        .unwrap_or_default()
}

/// What the header of a column shows for its criterion of `sort`, the first one that
/// `is_column` accepts: `⏶` (ascending) or `⏷`, followed by its rank if there are several.
pub(crate) fn sort_indicator<C>(
    sort: &[(C, SortOrder)],
    is_column: impl Fn(&C) -> bool,
) -> Option<String> {
    let rank = sort.iter().position(|(column, _)| is_column(column))?;
    let arrow = match sort[rank].1 {
        SortOrder::Asc => "⏶",
        SortOrder::Desc => "⏷",
    };
    Some(match sort.len() {
        1 => arrow.to_owned(),
        _ => format!("{arrow} {}", rank + 1),
    })
}

/// The number of rows of a table: `3 / 10`, for 3 of its 10 rows, or `10` for a table that is not
/// `filtered`, which shows them all.
pub(crate) fn counter(filtered: bool, shown: usize, total: usize) -> String {
    match filtered {
        true => format!("{shown} / {total}"),
        false => total.to_string(),
    }
}

/// A width of a column, kept within the bounds of `app.json`: a width kept here can be
/// written there.
fn bounded_width(width: f32) -> f32 {
    width.clamp(MIN_COLUMN_WIDTH as f32, MAX_COLUMN_WIDTH as f32)
}

/// The objects at the end of the path `data` from `origin`: those of the first object of a list
/// crossed, then those of the next one.
fn gather(store: &Store, origin: ObjectId, data: &[RefId]) -> Vec<ObjectId> {
    data.iter().fold(vec![origin], |level, &reference| {
        let contents = level.iter().flat_map(|&obj| store.children(obj, reference));
        contents.copied().collect()
    })
}

/// The object from which the path `data` reaches `obj`, alive; `None` if none does. A step per
/// reference, even for a list of 100 000 objects.
fn origin_of(store: &Store, data: &[RefId], obj: ObjectId) -> Option<ObjectId> {
    let mut origin = Some(obj).filter(|&obj| store.is_alive(obj))?;
    for &reference in data.iter().rev() {
        let (container, held_by) = store.container(origin)?;
        origin = (held_by == reference).then_some(container)?;
    }
    Some(origin)
}

/// `true` if `obj` is at the end of the path `data` from `origin`. An identifier is never reused:
/// a removed object cannot be mistaken for another one.
fn in_list(store: &Store, origin: Option<ObjectId>, data: &[RefId], obj: ObjectId) -> bool {
    origin.is_some() && origin_of(store, data, obj) == origin
}

/// The column of the property `shown`, as the sort names it.
fn column_of(columns: &[Column], shown: ColumnShown) -> Option<&Column> {
    columns.iter().find(|column| column.shown == shown)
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
    /// The texts of `true` and of `false`, for a boolean that a cell hides.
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

    /// The columns shown, in their order.
    pub fn columns(&self) -> Vec<&'a Column> {
        self.table.shown_columns().collect()
    }

    /// `true` if a click on a header sorts.
    pub fn is_sortable(&self) -> bool {
        self.table.options.sortable
    }

    /// `true` if the user changes the width of the columns.
    pub fn is_resizable(&self) -> bool {
        self.table.options.resizable
    }

    /// `true` if the user changes the order of the columns.
    pub fn is_movable(&self) -> bool {
        self.table.options.movable
    }

    /// The indicator of the sort of the column at `column`: `⏶` (ascending) or `⏷`, followed
    /// by its rank when several columns are sorted; `None` if it is not sorted.
    pub fn sort_indicator(&self, column: usize) -> Option<String> {
        let attr = self.table.shown_columns().nth(column)?.shown;
        sort_indicator(&self.table.sort, |&a| a == attr)
    }

    /// `true` if it shows the headers of its columns.
    pub fn has_header(&self) -> bool {
        self.table.options.header
    }

    /// `true` if one row out of two is tinted.
    pub fn is_striped(&self) -> bool {
        self.table.options.striped
    }

    /// The height of its rows, the same for all.
    pub fn row_height(&self) -> RowHeight {
        self.table.options.row_height
    }

    /// `true` if its rows begin with the icon of their object, before the first column (see
    /// [`TableRef::row_icon`]).
    pub fn has_row_icons(&self) -> bool {
        self.table.row_icons.is_some()
    }

    /// The icon of the object of the row `row` (shown); `None` if its class gives it none.
    pub fn row_icon(&self, row: usize) -> Option<ObjectIcon> {
        let (obj, position) = self.placed(row)?;
        (self.table.row_icons.as_ref()?).icon(self.store, obj, position, self.images)
    }

    /// The style of the row `row` (shown), selected or not: that of the place of its icon, and
    /// what [`TableRef::cell_style`] completes.
    pub fn row_style(&self, row: usize) -> RowStyle {
        let own = self.placed(row).and_then(|(obj, position)| {
            let styles = &self.table.row_styles;
            styles.style(self.store, obj, position)
        });
        RowStyle::new(own, self.is_selected(row))
    }

    /// The style of the cell at the row `row` (shown), whose style is `style`, and the column
    /// `column`.
    pub fn cell_style(&self, row: usize, column: usize, style: RowStyle) -> CellStyle {
        let own = self.placed(row).and_then(|(obj, position)| {
            let styles = &self.table.shown_columns().nth(column)?.styles;
            styles.style(self.store, obj, position)
        });
        style.of_cell(own)
    }

    /// The object of the row `row` (shown), with its position in the list.
    fn placed(&self, row: usize) -> Option<(ObjectId, usize)> {
        let position = *self.table.rows.get(row)? as usize;
        Some((self.table.base[position], position))
    }

    /// The number of rows shown.
    pub fn row_count(&self) -> usize {
        self.table.rows.len()
    }

    /// The number of objects of the list.
    pub fn total_count(&self) -> usize {
        self.table.base.len()
    }

    /// The counter of its rows, `3 / 10`, or `10` without filter; `None` without counter.
    pub fn counter(&self) -> Option<String> {
        let options = self.table.options;
        let filtered =
            options.filter || options.column_filter || !self.prepared_filters().is_empty();
        (options.counter).then(|| counter(filtered, self.row_count(), self.total_count()))
    }

    /// The cell at the row `row` (shown) and the column `column`, formatted now, with its icon.
    pub fn cell(&self, row: usize, column: usize) -> CellView {
        let empty = CellView {
            icon: None,
            value: Cell::Empty,
            hidden: None,
        };
        let (Some((obj, position)), Some(column)) =
            (self.placed(row), self.table.shown_columns().nth(column))
        else {
            return empty;
        };
        #[cfg(test)]
        self.table
            .formatted_cells
            .set(self.table.formatted_cells.get() + 1);
        let Some(source) = column.source(self.store.class_of(obj)) else {
            return empty;
        };
        let icon = (column.icons.as_ref())
            .and_then(|icons| icons.icon(self.store, obj, position, self.images));
        let value = source.cell(self.store, obj);
        CellView::new(icon, value, source.hide_value, |checked| {
            self.boolean(checked)
        })
    }

    /// The tooltip of the cell of `row` in the column at `column` (display position): the value
    /// that it hides, or, for a number converted or rounded, its complete value and that of the
    /// model. Computed for the cell under the pointer alone.
    pub fn cell_hint(&self, row: usize, column: usize) -> Option<String> {
        let (obj, _) = self.placed(row)?;
        let source = (self.table.shown_columns().nth(column)?).source(self.store.class_of(obj))?;
        (source.hint(self.store, obj)).or_else(|| self.cell(row, column).hidden)
    }

    /// The text of the value `cell`; `None` without value.
    fn text(&self, cell: Cell) -> Option<String> {
        cell.described(|checked| self.boolean(checked))
    }

    fn boolean(&self, checked: bool) -> Option<String> {
        let [yes, no] = self.booleans?;
        Some(if checked { yes } else { no }.to_owned())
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

    /// The text of the filter; `None` for a table without filter.
    pub fn filter(&self) -> Option<&'a str> {
        (self.table.options.filter).then_some(self.table.filter.as_str())
    }

    /// The prepared filters that the user chooses among, in their order; none for most tables.
    pub fn prepared_filters(&self) -> &'a [PreparedFilter] {
        self.table.prepared.all()
    }

    /// The place of the prepared filter chosen; `None`: every row.
    pub fn chosen_filter(&self) -> Option<usize> {
        self.table.prepared.chosen()
    }

    /// `true` if each of its headers has a funnel, which filters its column.
    pub fn has_column_filters(&self) -> bool {
        self.table.options.column_filter
    }

    /// `true` if the column at `column` is filtered.
    pub fn is_filtered(&self, column: usize) -> bool {
        let column = self.table.shown_columns().nth(column);
        column.is_some_and(|column| column.filter.is_some())
    }

    /// The filter of a column that the user opened.
    pub fn open_filter(&self) -> Option<OpenFilterRef<'a>> {
        OpenFilterRef::of(*self)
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
mod choice_tests;
#[cfg(test)]
mod class_tests;
#[cfg(test)]
mod gathered_tests;
#[cfg(test)]
mod hidden_tests;
#[cfg(test)]
mod icon_tests;
#[cfg(test)]
mod received_tests;
#[cfg(test)]
mod selection_tests;
#[cfg(test)]
mod style_tests;
#[cfg(test)]
mod tests;
