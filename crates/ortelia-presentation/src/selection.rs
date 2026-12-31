//! The selection of a widget of rows, a table, a tree or a chart: the objects selected, the anchor
//! of a Shift+click range, and the current row, moved by the arrows.
//!
//! The selection is a set of objects, not of rows: it follows a sort or a fold without
//! computation, and an object hidden (by the filter of a table, under a folded node of a tree)
//! stays selected. The rules only need two operations on the rows shown, given by the widget
//! through [`VisibleRows`]. The order of the objects of its event is that of the list for a table
//! and for a chart, that of the tree for a tree.

use std::collections::HashSet;

use ortelia_model::metamodel::RefId;
use ortelia_model::store::ObjectId;

use crate::broker::Event;

/// The rows shown by a widget, as the selection sees them.
//
// A trait object (`&dyn VisibleRows`) rather than a generic parameter, like a Java interface
// passed as a parameter: one compiled version of the selection for all the widgets.
pub(crate) trait VisibleRows {
    /// The object of the row at `row`; `None` past the last row.
    fn object_at(&self, row: usize) -> Option<ObjectId>;
    /// The row of `obj`, if it is shown. A walk of the rows: once per gesture, not at each
    /// frame.
    fn row_of(&self, obj: ObjectId) -> Option<usize>;
}

/// A selection, as an action sees it: the selection of a widget, or the object alone that a
/// right click will select. Borrowed, without copy: computed at each frame for the toolbar.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Selected<'a> {
    Set(&'a HashSet<ObjectId>),
    One(ObjectId),
    /// No object, but the list `reference` of `parent`: an intermediate node of a tree.
    List {
        parent: ObjectId,
        reference: RefId,
    },
}

impl Selected<'_> {
    /// The object selected, if there is only one.
    pub(crate) fn single(&self) -> Option<ObjectId> {
        let mut objects = self.iter();
        let first = objects.next()?;
        objects.next().is_none().then_some(first)
    }

    pub(crate) fn contains(&self, obj: ObjectId) -> bool {
        match self {
            Selected::Set(set) => set.contains(&obj),
            Selected::One(one) => *one == obj,
            Selected::List { .. } => false,
        }
    }

    /// `true` if `f` holds for one object at least, without copy.
    pub(crate) fn any(&self, f: impl Fn(ObjectId) -> bool) -> bool {
        match self {
            Selected::Set(set) => set.iter().any(|&obj| f(obj)),
            Selected::One(one) => f(*one),
            Selected::List { .. } => false,
        }
    }

    /// `true` if `f` holds for every object, without copy.
    pub(crate) fn all(&self, f: impl Fn(ObjectId) -> bool) -> bool {
        match self {
            Selected::Set(set) => set.iter().all(|&obj| f(obj)),
            Selected::One(one) => f(*one),
            Selected::List { .. } => true,
        }
    }

    /// The objects, in no order, without copy.
    pub(crate) fn iter(&self) -> impl Iterator<Item = ObjectId> + '_ {
        let (set, one) = match self {
            Selected::Set(set) => (Some(*set), None),
            Selected::One(one) => (None, Some(*one)),
            Selected::List { .. } => (None, None),
        };
        set.into_iter().flatten().copied().chain(one)
    }

    /// The objects, in no order.
    pub(crate) fn objects(&self) -> Vec<ObjectId> {
        match self {
            Selected::Set(set) => set.iter().copied().collect(),
            Selected::One(one) => vec![*one],
            Selected::List { .. } => Vec::new(),
        }
    }
}

/// The selection of a widget of rows.
#[derive(Debug, Clone, Default)]
pub(crate) struct RowSelection {
    /// The objects selected, shown or hidden. A `HashSet`, like a `java.util.HashSet`: "is this
    /// row selected?" in constant time, for each visible row.
    selected: HashSet<ObjectId>,
    /// The object of the last click: the start of a Shift+click range.
    anchor: Option<ObjectId>,
    /// The current row, moved by the arrows.
    cursor: Option<ObjectId>,
    /// Incremented when an arrow moves the cursor: the interface scrolls to it once.
    cursor_moves: u64,
}

impl RowSelection {
    /// The objects selected, in no order.
    pub(crate) fn selected(&self) -> &HashSet<ObjectId> {
        &self.selected
    }

    pub(crate) fn contains(&self, obj: ObjectId) -> bool {
        self.selected.contains(&obj)
    }

    pub(crate) fn cursor(&self) -> Option<ObjectId> {
        self.cursor
    }

    /// The start of a Shift+click range, for the tests.
    #[cfg(test)]
    pub(crate) fn anchor(&self) -> Option<ObjectId> {
        self.anchor
    }

    /// Moves the current row without changing the selection nor scrolling: a tree whose
    /// folded node hides the current row. `None`: the current row is not an object.
    pub(crate) fn set_cursor(&mut self, obj: Option<ObjectId>) {
        self.cursor = obj;
    }

    /// The interface scrolls to the current row, once, if there is one.
    pub(crate) fn reveal_cursor(&mut self) {
        self.cursor_moves += u64::from(self.cursor.is_some());
    }

    /// Selects nothing: the current row is not an object. With `scroll`, reached by an arrow, the
    /// interface scrolls to it. `true` if the selection changed.
    pub(crate) fn select_none(&mut self, scroll: bool) -> bool {
        self.anchor = None;
        self.cursor = None;
        self.cursor_moves += u64::from(scroll);
        self.select(HashSet::new())
    }

    pub(crate) fn cursor_moves(&self) -> u64 {
        self.cursor_moves
    }

    /// A click on the row at `row`: the row alone; with `toggle`, the row added or removed;
    /// with `range`, the rows shown from the anchor to it, or the row alone without anchor
    /// shown. With both, `range` wins. `true` if the selection changed.
    pub(crate) fn click(
        &mut self,
        rows: &dyn VisibleRows,
        row: usize,
        toggle: bool,
        range: bool,
    ) -> bool {
        let Some(obj) = rows.object_at(row) else {
            return false;
        };
        // The row of the anchor, searched only for a Shift+click: a walk of the rows.
        let anchor_row = if range {
            self.anchor.and_then(|anchor| rows.row_of(anchor))
        } else {
            None
        };
        let selected = match anchor_row {
            Some(anchor_row) => {
                // The anchor stays: a second Shift+click starts from it again.
                self.cursor = Some(obj);
                let (first, last) = (anchor_row.min(row), anchor_row.max(row));
                (first..=last).filter_map(|r| rows.object_at(r)).collect()
            }
            _ if toggle && !range => {
                self.anchor = Some(obj);
                self.cursor = Some(obj);
                let mut selected = self.selected.clone();
                if !selected.remove(&obj) {
                    selected.insert(obj);
                }
                selected
            }
            _ => {
                self.anchor = Some(obj);
                self.cursor = Some(obj);
                HashSet::from([obj])
            }
        };
        self.select(selected)
    }

    /// An arrow up or down: the row shown after (`forward`) or before the cursor, alone; the
    /// first row if the cursor is not shown. Nothing at the end of the rows. `true` if the
    /// selection changed.
    pub(crate) fn step(&mut self, rows: &dyn VisibleRows, forward: bool) -> bool {
        let current = self.cursor.and_then(|cursor| rows.row_of(cursor));
        match next_row(current, forward).and_then(|row| rows.object_at(row)) {
            Some(obj) => self.select_only(obj),
            None => false,
        }
    }

    /// Selects `obj` alone, reached by an arrow: it becomes the anchor and the current row, and
    /// the interface scrolls to it. `true` if the selection changed.
    pub(crate) fn select_only(&mut self, obj: ObjectId) -> bool {
        self.anchor = Some(obj);
        self.cursor = Some(obj);
        self.cursor_moves += 1;
        self.select(HashSet::from([obj]))
    }

    /// The event of the selection: its objects in the order of `list`, which gives all those of the
    /// widget. Not asked for one object or none, the common case (click, arrow).
    pub(crate) fn event(&self, list: impl FnOnce() -> Vec<ObjectId>) -> Event {
        if self.selected.len() <= 1 {
            return Event::select(self.selected.iter().copied().collect());
        }
        let list = list().into_iter();
        Event::select(list.filter(|obj| self.selected.contains(obj)).collect())
    }

    /// Selects `obj` alone, or nothing, after an action (the object created, or the one that
    /// takes the place of the objects deleted): the interface scrolls to it. Unlike
    /// [`RowSelection::select_only`], the widget sends the selection even if it did not change.
    /// The event of the selection, to send.
    pub(crate) fn set_only(&mut self, obj: Option<ObjectId>) -> Event {
        self.anchor = obj;
        self.cursor = obj;
        self.cursor_moves += 1;
        self.selected = obj.into_iter().collect();
        Event::select(obj.into_iter().collect())
    }

    /// A right click on the row at `row`: the row alone if it is not selected, as by a click;
    /// the selection as it is otherwise. `true` if the selection changed.
    pub(crate) fn context_click(&mut self, rows: &dyn VisibleRows, row: usize) -> bool {
        match rows.object_at(row) {
            Some(obj) if !self.selected.contains(&obj) => self.click(rows, row, false, false),
            _ => false,
        }
    }

    /// The selection that a right click on the object `obj` gives: `obj` alone if it is not
    /// selected, else the selection as it is.
    pub(crate) fn after_context_click(&self, obj: Option<ObjectId>) -> Selected<'_> {
        match obj {
            Some(obj) if !self.selected.contains(&obj) => Selected::One(obj),
            _ => Selected::Set(&self.selected),
        }
    }

    /// The selection as it is.
    pub(crate) fn current(&self) -> Selected<'_> {
        Selected::Set(&self.selected)
    }

    /// The selection received from another widget: `objects`, the first of them the anchor and
    /// the current row. Nothing scrolls.
    pub(crate) fn replace(&mut self, objects: Vec<ObjectId>) {
        self.anchor = objects.first().copied();
        self.cursor = self.anchor;
        self.selected = objects.into_iter().collect();
    }

    /// The selection received by a widget that follows it: `objects`, the first of them the anchor
    /// and the current row, to which the widget scrolls once.
    pub(crate) fn replace_and_reveal(&mut self, objects: Vec<ObjectId>) {
        self.replace(objects);
        self.cursor_moves += 1;
    }

    /// Keeps in the selection, the anchor and the cursor only the objects for which `kept` is
    /// true: in O(k) for k objects selected. `true` if the selection changed.
    pub(crate) fn retain_alive(&mut self, kept: &dyn Fn(ObjectId) -> bool) -> bool {
        self.anchor = self.anchor.filter(|&obj| kept(obj));
        self.cursor = self.cursor.filter(|&obj| kept(obj));
        let count = self.selected.len();
        self.selected.retain(|&obj| kept(obj));
        self.selected.len() != count
    }

    /// Replaces each object of the selection, the anchor and the current row by its image by
    /// `image`, or removes it if it has none: the objects of a document rebuilt, found again by
    /// their keys. Nothing scrolls, and no event follows.
    pub(crate) fn remap(&mut self, image: &dyn Fn(ObjectId) -> Option<ObjectId>) {
        self.anchor = self.anchor.and_then(image);
        self.cursor = self.cursor.and_then(image);
        self.selected = self.selected.iter().filter_map(|&obj| image(obj)).collect();
    }

    /// The selection of a widget built again for a document converted: each object replaced as
    /// by [`RowSelection::remap`], the number of the moves kept, so that nothing scrolls.
    pub(crate) fn carried(&self, image: &dyn Fn(ObjectId) -> Option<ObjectId>) -> RowSelection {
        let mut carried = self.clone();
        carried.remap(image);
        carried
    }

    /// Replaces the selection: `true` if it changed.
    fn select(&mut self, selected: HashSet<ObjectId>) -> bool {
        if selected == self.selected {
            return false;
        }
        self.selected = selected;
        true
    }
}

/// The row an arrow up or down reaches from the current row `current`: the first one if it is not
/// shown; `None` above the first row. The row may be past the last one.
pub(crate) fn next_row(current: Option<usize>, forward: bool) -> Option<usize> {
    match current {
        None => Some(0),
        Some(row) if forward => Some(row + 1),
        Some(row) => row.checked_sub(1),
    }
}
