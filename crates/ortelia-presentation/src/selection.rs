//! The selection of a widget of rows, the table or the tree: the objects selected, the anchor
//! of a Shift+click range, and the current row, moved by the arrows.
//!
//! The selection is a set of objects, not of rows: it follows a sort or a fold without
//! computation, and an object hidden (by the filter of a table, under a folded node of a tree)
//! stays selected. The rules only need two operations on the rows shown, given by the widget
//! through [`VisibleRows`]. Each widget builds its event itself: the order of the objects
//! differs (the order of the list for a table, the order of the tree for a tree).

use std::collections::HashSet;

use ortelia_model::store::ObjectId;

/// The rows shown by a widget, as the selection sees them.
//
// A trait object (`&dyn VisibleRows`) rather than a generic parameter, like a Java interface
// passed as a parameter: one compiled version of the selection for both widgets.
pub(crate) trait VisibleRows {
    /// The object of the row at `row`; `None` past the last row.
    fn object_at(&self, row: usize) -> Option<ObjectId>;
    /// The row of `obj`, if it is shown. A walk of the rows: once per gesture, not at each
    /// frame.
    fn row_of(&self, obj: ObjectId) -> Option<usize>;
}

/// The selection of a widget of rows.
#[derive(Debug, Default)]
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
    /// folded node hides the current row.
    pub(crate) fn set_cursor(&mut self, obj: ObjectId) {
        self.cursor = Some(obj);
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
        let row = match self.cursor.and_then(|cursor| rows.row_of(cursor)) {
            None => 0,
            Some(row) if forward => row + 1,
            Some(row) => match row.checked_sub(1) {
                Some(row) => row,
                None => return false,
            },
        };
        match rows.object_at(row) {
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

    /// The selection received from another widget: `objects`, the first of them the anchor and
    /// the current row. Nothing scrolls.
    pub(crate) fn replace(&mut self, objects: Vec<ObjectId>) {
        self.anchor = objects.first().copied();
        self.cursor = self.anchor;
        self.selected = objects.into_iter().collect();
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

    /// Replaces the selection: `true` if it changed.
    fn select(&mut self, selected: HashSet<ObjectId>) -> bool {
        if selected == self.selected {
            return false;
        }
        self.selected = selected;
        true
    }
}
