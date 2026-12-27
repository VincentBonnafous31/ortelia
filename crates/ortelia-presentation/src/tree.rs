//! The tree view: the objects of the document from a start object, along the containment.
//!
//! The children of a node are the objects of the references that the tree (`tree`) of its class
//! declares, or of its nearest super class that declares one, or else of all its containment
//! references. [`TreeView`] keeps the nodes unfolded as a set of objects, and the list of the
//! visible rows (object, depth, whether the node can be unfolded), computed again only at a new
//! revision of the document or a fold. The labels are computed by [`TreeRef::label`], for the
//! rows the interface asks for, the visible ones only: unfolding a list of 100 000 objects costs
//! a walk of the list, not 100 000 labels.
//!
//! The selection follows the rules of the table (module `selection`) on the rows shown. An
//! object hidden under a folded node stays selected.
//!
//! The rows are read by the interface as a table of one column; the tree with columns will add
//! its cells (`TreeRef::cell`), computed in the same way.

use std::collections::HashSet;

use ortelia_config::{CheckedApp, CheckedTreeView};
use ortelia_model::document::Document;
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Severity;

use crate::broker::Event;
use crate::images::Images;
use crate::labels::LabelLookup;
use crate::object_at_path;
use crate::object_icon::{ObjectIcon, ObjectIcons};
use crate::object_label::ObjectLabels;
use crate::selection::{RowSelection, Selected, VisibleRows};
use crate::validation::ValidationState;
use ortelia_config::CheckedMenuEntry;

/// What the user interface asks of a tree.
#[derive(Debug, Clone, PartialEq)]
pub enum TreeIntent {
    /// A click on the row at `row` (shown, in this frame); `toggle` for Ctrl+click, `range` for
    /// Shift+click, as in a table.
    ClickRow {
        row: usize,
        toggle: bool,
        range: bool,
    },
    /// A click on the triangle of the row at `row`, or a double click on the row: unfolds its
    /// node if folded, folds it otherwise.
    Toggle { row: usize },
    /// The arrow down: the row shown after the current row.
    SelectNext,
    /// The arrow up: the row shown before the current row.
    SelectPrevious,
    /// The arrow left: folds the current row, or selects its parent.
    CollapseOrParent,
    /// The arrow right: unfolds the current row, or selects its first child.
    ExpandOrFirstChild,
    /// A right click on the row at `row` (shown): the row alone if it is not selected, as by a
    /// click; the selection as it is otherwise. The interface opens the context menu.
    ContextClick { row: usize },
    /// A click on the button "Follow selection": makes it active if it is inactive, inactive
    /// otherwise. Neither the selection nor the nodes unfolded change; nothing is sent.
    ToggleFollow,
}

/// A visible row of the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TreeRow {
    obj: ObjectId,
    /// 0 for the start object.
    depth: u32,
    /// `true` if the node has at least one child.
    expandable: bool,
}

/// The rows of a tree, as the selection sees them.
impl VisibleRows for Vec<TreeRow> {
    fn object_at(&self, row: usize) -> Option<ObjectId> {
        self.get(row).map(|r| r.obj)
    }

    fn row_of(&self, obj: ObjectId) -> Option<usize> {
        self.iter().position(|r| r.obj == obj)
    }
}

/// The state and the rows of a tree view.
#[derive(Debug)]
pub struct TreeView {
    id: String,
    /// The single containment references from the root to the start object.
    data: Vec<RefId>,
    /// The child references of each class of the model, by the index of the class.
    children: Vec<Vec<RefId>>,
    labels: ObjectLabels,
    /// The icons of the same classes; they do not depend on the language.
    icons: ObjectIcons,
    expand_levels: u32,
    /// The state of the button "Follow selection": `None` without the button (no
    /// `followSelection`); `Some(true)` while it is active, a selection received unfolds the
    /// parents of its objects and scrolls to them.
    follow: Option<bool>,
    /// The nodes unfolded, by object.
    expanded: HashSet<ObjectId>,
    selection: RowSelection,
    /// The entries of the context menu.
    context_menu: Vec<CheckedMenuEntry>,
    /// The start object whose first levels were unfolded: at the first preparation that found
    /// it, and again for a new start object (the directory replaced, or created after the
    /// opening).
    unfolded_start: Option<ObjectId>,

    // --- Rows ---
    /// The revision of the document of `start`.
    revision: Option<u64>,
    /// The start object, for `revision`; `None` if an object of the path is missing.
    start: Option<ObjectId>,
    /// The visible rows, depth first.
    rows: Vec<TreeRow>,

    /// The number of computations of the rows, for the tests.
    #[cfg(test)]
    row_computations: usize,
    /// The number of labels computed by `label`, for the tests (see `TableView`).
    #[cfg(test)]
    computed_labels: std::cell::Cell<usize>,
    /// The events the tree sent, from `prepare` and `apply`, for the tests.
    #[cfg(test)]
    pub(crate) sent: Vec<Event>,
}

impl TreeView {
    /// The tree of the tree view `view` of `app`. The labels of the classes whose objects it
    /// can show are looked up in the language of `lookup`, as by [`TreeView::relabel`].
    pub fn new(
        app: &CheckedApp,
        view: &CheckedTreeView,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> TreeView {
        let children: Vec<Vec<RefId>> = model
            .classes()
            .iter()
            .map(|class| app.tree_children(model, view.set, class.id()))
            .collect();
        let classes = reachable_classes(model, [view.class], |class| {
            let refs = &children[class.index()];
            refs.iter()
                .map(|&r| (model.reference(r).target(), true))
                .collect()
        });
        TreeView {
            id: view.id.clone(),
            data: view.data.clone(),
            icons: ObjectIcons::new(app, model, view.set, &classes),
            labels: ObjectLabels::new(app, model, view.set, classes, lookup),
            children,
            expand_levels: view.expand_levels,
            follow: view.follow_selection,
            expanded: HashSet::new(),
            selection: RowSelection::default(),
            context_menu: view.context_menu.clone(),
            unfolded_start: None,
            revision: None,
            start: None,
            rows: Vec::new(),
            #[cfg(test)]
            row_computations: 0,
            #[cfg(test)]
            computed_labels: std::cell::Cell::new(0),
            #[cfg(test)]
            sent: Vec::new(),
        }
    }

    /// The labels of the objects in the language of `lookup`. The nodes unfolded and the
    /// selection stay.
    pub fn relabel(&mut self, app: &CheckedApp, model: &Model, lookup: &mut LabelLookup<'_>) {
        self.labels.relabel(app, model, lookup);
    }

    /// The identifier of the view.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Brings the rows up to date. At a new revision, the objects removed from the document
    /// leave the nodes unfolded and the selection: the event of the new selection, if it
    /// changed.
    pub fn prepare(&mut self, document: &Document) -> Option<Event> {
        let store = document.store();
        let mut event = None;
        if self.revision != Some(document.revision()) {
            self.revision = Some(document.revision());
            self.start = object_at_path(document.store(), &self.data);
            self.expanded.retain(|&obj| store.is_alive(obj));
            if let Some(start) = self.start
                && self.unfolded_start != Some(start)
            {
                self.unfold_first_levels(store, start);
                self.unfolded_start = Some(start);
            }
            // Alive, and still under the children declared: they change with the configuration.
            let mut selection = std::mem::take(&mut self.selection);
            let changed = selection.retain_alive(&|obj| self.can_show(store, obj));
            self.selection = selection;
            if changed {
                event = Some(self.selection_event(store));
            }
            self.compute_rows(store);
        }
        self.record(&event);
        event
    }

    /// The visible rows: a walk, depth first, of the nodes unfolded only, with an explicit stack
    /// rather than a recursive function. A model can be deep, and the call stack of Rust, like
    /// that of C++, does not grow on demand. Called at a new revision and at each fold.
    fn compute_rows(&mut self, store: &Store) {
        #[cfg(test)]
        {
            self.row_computations += 1;
        }
        // Built apart, then put in place: `children_of` borrows `self` while the rows grow.
        let mut rows = Vec::new();
        // The start object may have been removed by a transaction not prepared yet.
        let start = self.start.filter(|&obj| store.is_alive(obj));
        let mut stack: Vec<(ObjectId, u32)> = start.map(|obj| (obj, 0)).into_iter().collect();
        while let Some((obj, depth)) = stack.pop() {
            let expandable = self.children_of(store, obj).next().is_some();
            rows.push(TreeRow {
                obj,
                depth,
                expandable,
            });
            if expandable && self.expanded.contains(&obj) {
                // Pushed in reverse, so that the first child is the next one taken.
                stack.extend(
                    self.children_of(store, obj)
                        .rev()
                        .map(|child| (child, depth + 1)),
                );
            }
        }
        self.rows = rows;
    }

    /// A branch of the document was replaced (Nouveau, Ouvrir, Recharger on a source): at the
    /// next revision, the first levels from the start object are unfolded again, as at the
    /// opening, so that the new objects of the branch show their content.
    pub(crate) fn branch_replaced(&mut self) {
        self.unfolded_start = None;
    }

    /// Unfolds the nodes of the first `expand_levels` levels that have children, from `start`.
    /// The nodes of the last of these levels are not pushed: a list of 100 000 leaves is not
    /// walked.
    fn unfold_first_levels(&mut self, store: &Store, start: ObjectId) {
        if self.expand_levels == 0 {
            return;
        }
        let mut stack: Vec<(ObjectId, u32)> = vec![(start, 0)];
        while let Some((obj, depth)) = stack.pop() {
            if self.children_of(store, obj).next().is_none() {
                continue;
            }
            self.expanded.insert(obj);
            if depth + 1 < self.expand_levels {
                stack.extend(self.children_of(store, obj).map(|child| (child, depth + 1)));
            }
        }
    }

    /// The children of `obj`, in their order.
    // An iterator, not a `Vec`: nothing is allocated, and `.rev()` walks the children from the
    // last, like a `ListIterator` from the end in Java.
    fn children_of<'a>(
        &'a self,
        store: &'a Store,
        obj: ObjectId,
    ) -> impl DoubleEndedIterator<Item = ObjectId> + 'a {
        self.children[store.class_of(obj).index()]
            .iter()
            .flat_map(move |&reference| store.children(obj, reference).iter().copied())
    }

    /// Applies an intent of the user interface: the rows follow at once after a fold. The
    /// event of the new selection, if the intent changed it.
    pub fn apply(&mut self, intent: TreeIntent, store: &Store) -> Option<Event> {
        let changed = match intent {
            TreeIntent::ClickRow { row, toggle, range } => {
                self.selection.click(&self.rows, row, toggle, range)
            }
            TreeIntent::SelectNext => self.selection.step(&self.rows, true),
            TreeIntent::SelectPrevious => self.selection.step(&self.rows, false),
            TreeIntent::ContextClick { row } => self.selection.context_click(&self.rows, row),
            TreeIntent::Toggle { row } => {
                if let Some(&row) = self.rows.get(row) {
                    self.toggle(store, row);
                }
                false
            }
            TreeIntent::CollapseOrParent => self.collapse_or_parent(store),
            TreeIntent::ExpandOrFirstChild => self.expand_or_first_child(store),
            TreeIntent::ToggleFollow => {
                if let Some(follow) = &mut self.follow {
                    *follow = !*follow;
                }
                false
            }
        };
        let event = changed.then(|| self.selection_event(store));
        self.record(&event);
        event
    }

    /// Unfolds the node of `row` if it is folded, folds it otherwise; nothing for a leaf. A
    /// fold that hides the current row makes the node the current row. Never an event.
    fn toggle(&mut self, store: &Store, row: TreeRow) {
        if !row.expandable {
            return;
        }
        if self.expanded.remove(&row.obj) {
            if let Some(cursor) = self.selection.cursor()
                && is_below(store, cursor, row.obj)
            {
                self.selection.set_cursor(row.obj);
            }
        } else {
            self.expanded.insert(row.obj);
        }
        self.compute_rows(store);
    }

    /// The row of the current row, if it is shown.
    fn cursor_row(&self) -> Option<(usize, TreeRow)> {
        let row = self.rows.row_of(self.selection.cursor()?)?;
        Some((row, self.rows[row]))
    }

    /// `true` if the node of `row` is shown unfolded: it has children, and is unfolded.
    fn is_unfolded(&self, row: TreeRow) -> bool {
        row.expandable && self.expanded.contains(&row.obj)
    }

    /// The arrow left: folds the current row if it is unfolded, else selects its parent alone;
    /// nothing for the start node. `true` if the selection changed.
    fn collapse_or_parent(&mut self, store: &Store) -> bool {
        let Some((_, row)) = self.cursor_row() else {
            return false;
        };
        if self.is_unfolded(row) {
            self.toggle(store, row);
            return false;
        }
        match store.container(row.obj) {
            // The parent of a row shown is shown.
            Some((parent, _)) if row.depth > 0 => self.selection.select_only(parent),
            _ => false,
        }
    }

    /// The arrow right: unfolds the current row if it is folded, else selects its first child
    /// alone, the next row. `true` if the selection changed.
    fn expand_or_first_child(&mut self, store: &Store) -> bool {
        let Some((index, row)) = self.cursor_row() else {
            return false;
        };
        if !row.expandable {
            return false;
        }
        if !self.is_unfolded(row) {
            self.toggle(store, row);
            return false;
        }
        match self.rows.get(index + 1) {
            Some(child) => self.selection.select_only(child.obj),
            None => false,
        }
    }

    /// The event of the selection: its objects in the order of the tree, depth first, folded
    /// nodes included. One object or none as it is; otherwise a walk of the tree, which stops
    /// at the last object selected: in O(n), once per change.
    fn selection_event(&self, store: &Store) -> Event {
        let selected = self.selection.selected();
        if selected.len() <= 1 {
            return Event::select(selected.iter().copied().collect());
        }
        let mut objects = Vec::with_capacity(selected.len());
        let mut stack: Vec<ObjectId> = self.start.into_iter().collect();
        while let Some(obj) = stack.pop() {
            if selected.contains(&obj) {
                objects.push(obj);
                if objects.len() == selected.len() {
                    break;
                }
            }
            // Pushed in reverse, so that the first child is the next one taken.
            stack.extend(self.children_of(store, obj).rev());
        }
        Event::select(objects)
    }

    /// Applies an event received from another widget. Without the following of the selection,
    /// or while its button is inactive: the selection becomes the objects of the event that the
    /// tree can show, folded or not, the first of them the anchor and the current row; nothing
    /// unfolds, nothing scrolls. While it is active, see [`TreeView::receive_followed`]. Nothing
    /// is ever sent back.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) {
        if self.follow == Some(true) {
            self.receive_followed(event, store);
            return;
        }
        let objects: Vec<ObjectId> = event
            .objects
            .iter()
            .copied()
            .filter(|&obj| self.can_show(store, obj))
            .collect();
        self.selection.replace(objects);
    }

    /// Applies an event received while the following of the selection is active: each object
    /// the tree cannot show is replaced by its nearest ancestor that it can show (an object
    /// without one is left out), each once, in the order received; the nodes above each of them
    /// unfold, up to the start object; they become the selection, the first of them the anchor
    /// and the current row, to which the interface scrolls.
    fn receive_followed(&mut self, event: &Event, store: &Store) {
        // The order of the event is kept by `objects`; `seen` makes the check of a double
        // constant, a selection holding up to every row of a table.
        let mut objects: Vec<ObjectId> = Vec::new();
        let mut seen: HashSet<ObjectId> = HashSet::new();
        for &obj in &event.objects {
            if !store.is_alive(obj) {
                continue;
            }
            let shown = ancestors(store, obj).find(|&a| self.can_show(store, a));
            if let Some(shown) = shown
                && seen.insert(shown)
            {
                objects.push(shown);
            }
        }
        let start = self.start;
        let mut unfolded = false;
        for &obj in &objects {
            // The containers of `obj` up to the start object, which the tree shows: `obj` is
            // reached from it.
            for parent in ancestors(store, obj).skip(1) {
                unfolded |= self.expanded.insert(parent);
                if Some(parent) == start {
                    break;
                }
            }
        }
        self.selection.replace_and_reveal(objects);
        // The rows change only if a node was unfolded.
        if unfolded {
            self.compute_rows(store);
        }
    }

    /// Takes the nodes unfolded and the selection of `old`, the same tree before the model of
    /// the application changed, by the `image` of their objects.
    pub(crate) fn carry(&mut self, old: &TreeView, image: &dyn Fn(ObjectId) -> Option<ObjectId>) {
        self.expanded = old.expanded.iter().filter_map(|&obj| image(obj)).collect();
        self.unfolded_start = old.unfolded_start.and_then(image);
        self.selection = old.selection.carried(image);
    }

    /// The state of the button "Follow selection"; `None` without the button.
    pub(crate) fn follow(&self) -> Option<bool> {
        self.follow
    }

    /// Restores the state of the button "Follow selection" saved in the session state: only
    /// for a tree that has the button.
    pub(crate) fn restore_follow(&mut self, follow: bool) {
        if self.follow.is_some() {
            self.follow = Some(follow);
        }
    }

    /// `true` if `obj` is the start object, or is reached from it by children: each step up to
    /// the start object goes through a child reference of the class of the parent. In
    /// O(depth).
    fn can_show(&self, store: &Store, obj: ObjectId) -> bool {
        let Some(start) = self.start else {
            return false;
        };
        if !store.is_alive(obj) {
            return false;
        }
        let mut current = obj;
        while current != start {
            let Some((parent, reference)) = store.container(current) else {
                return false;
            };
            if !self.children[store.class_of(parent).index()].contains(&reference) {
                return false;
            }
            current = parent;
        }
        true
    }

    // --- Actions (module `actions`) ---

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
        let obj = row.and_then(|row| self.rows.object_at(row));
        self.selection.after_context_click(obj)
    }

    /// The objects selected, in the order of the tree, depth first.
    pub(crate) fn ordered_selection(&self, store: &Store) -> Vec<ObjectId> {
        self.selection_event(store).objects
    }

    /// Unfolds the node of `obj`, just created: the rows follow at the next revision.
    pub(crate) fn unfold(&mut self, obj: ObjectId) {
        self.expanded.insert(obj);
    }

    /// An object was created under `parent` by an action of the tree: `parent` and its ancestors
    /// unfold (`parent` may be a selected object under a folded node), and the object becomes the
    /// selection, which scrolls to it. The event of the selection.
    pub(crate) fn created(&mut self, store: &Store, parent: ObjectId, obj: ObjectId) -> Event {
        self.expanded.extend(ancestors(store, parent));
        self.selection.set_only(Some(obj))
    }

    /// The object that takes the place of the objects `deleted`, before their deletion. From the
    /// last of them in the order of the tree: its first next sibling that stays, else its last
    /// previous sibling that stays, else its nearest ancestor that stays. An object stays if
    /// neither it nor one of its ancestors is deleted.
    pub(crate) fn replacement(
        &self,
        deleted: &HashSet<ObjectId>,
        store: &Store,
    ) -> Option<ObjectId> {
        let last = self
            .ordered_selection(store)
            .into_iter()
            .rfind(|obj| deleted.contains(obj))?;
        let stays = |obj: ObjectId| ancestors(store, obj).all(|a| !deleted.contains(&a));
        let (parent, _) = store.container(last)?;
        let siblings: Vec<ObjectId> = self.children_of(store, parent).collect();
        let position = siblings.iter().position(|&s| s == last)?;
        siblings[position + 1..]
            .iter()
            .copied()
            .find(|&s| stays(s))
            .or_else(|| {
                siblings[..position]
                    .iter()
                    .rev()
                    .copied()
                    .find(|&s| stays(s))
            })
            // The nearest ancestor that stays: the start object at worst, never deleted by the
            // tree, unless it is deleted itself.
            .or_else(|| ancestors(store, parent).find(|&a| stays(a)))
    }

    /// Selects `obj` alone, or nothing, after a deletion. The event of the selection.
    pub(crate) fn select_after_deletion(&mut self, obj: Option<ObjectId>) -> Event {
        self.selection.set_only(obj)
    }

    /// The tree, as the user interface reads it.
    pub fn read<'a>(&'a self, document: &'a Document) -> TreeRef<'a> {
        TreeRef {
            tree: self,
            store: document.store(),
            validation: None,
            modified: &[],
            images: None,
        }
    }

    /// Keeps the event sent, for the tests; nothing otherwise.
    fn record(&mut self, event: &Option<Event>) {
        #[cfg(test)]
        self.sent.extend(event.iter().cloned());
        #[cfg(not(test))]
        let _ = event;
    }

    /// The number of computations of the rows, for the tests.
    #[cfg(test)]
    pub(crate) fn row_computations(&self) -> usize {
        self.row_computations
    }

    /// The number of labels computed, for the tests.
    #[cfg(test)]
    pub(crate) fn computed_labels(&self) -> usize {
        self.computed_labels.get()
    }
}

/// `true` if `ancestor` contains `obj`, at any depth, and is not `obj` itself.
pub(crate) fn is_below(store: &Store, obj: ObjectId, ancestor: ObjectId) -> bool {
    let mut current = obj;
    while let Some((parent, _)) = store.container(current) {
        if parent == ancestor {
            return true;
        }
        current = parent;
    }
    false
}

/// The concrete classes whose objects a tree can show, in the order found: from the classes of
/// `starts`, the classes that `targets` gives for each class reached, with all their
/// subclasses. Computed on the model, not on the data; shared by the tree of a view and the
/// tree of a choice dialog.
///
/// `targets(class)` gives the classes the children of an object of `class` reach, each with
/// `false` if they are put in line: such an object has no row, but its own children do.
pub(crate) fn reachable_classes(
    model: &Model,
    starts: impl IntoIterator<Item = ClassId>,
    targets: impl Fn(ClassId) -> Vec<(ClassId, bool)>,
) -> Vec<ClassId> {
    let count = model.classes().len();
    // The classes with rows, in the order found; and by class, whether its children were looked
    // at and whether it has rows.
    let mut reached: Vec<ClassId> = Vec::new();
    let mut walked = vec![false; count];
    let mut shown = vec![false; count];
    let mut pending: Vec<(ClassId, bool)> = starts.into_iter().map(|c| (c, true)).collect();
    while let Some((declared, has_rows)) = pending.pop() {
        // The declared type, and every class that inherits from it, in the order of the model.
        for class in model.classes().iter().map(|c| c.id()) {
            if !model.is_subclass_of(class, declared) {
                continue;
            }
            if has_rows && !shown[class.index()] {
                shown[class.index()] = true;
                reached.push(class);
            }
            if !walked[class.index()] {
                walked[class.index()] = true;
                pending.extend(targets(class));
            }
        }
    }
    reached.retain(|&class| !model.class(class).is_abstract());
    reached
}

/// A row of a tree as the interface draws it, shared by the tree of a view and the tree of the
/// choice dialog: the indent of its depth, its triangle, its icon and its mark, its label, and
/// whether it is highlighted.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeView {
    /// 0 for the start object.
    pub depth: u32,
    /// `true` if the node has children: it shows a triangle.
    pub expandable: bool,
    /// `true` if the node is unfolded: its children follow it.
    pub expanded: bool,
    pub icon: Option<ObjectIcon>,
    /// The most severe problem of its branch, painted on its icon.
    pub marked: Option<Severity>,
    pub label: String,
    pub selected: bool,
}

/// A tree, as the user interface reads it: the state of the tree and the store of its values.
/// Prepared by [`TreeView::prepare`] for this frame.
#[derive(Clone, Copy)]
pub struct TreeRef<'a> {
    tree: &'a TreeView,
    store: &'a Store,
    /// The problems of the document; `None`: no row is marked.
    validation: Option<&'a ValidationState>,
    /// The objects that hold the branch of a modified source: their labels start with `* `.
    modified: &'a [ObjectId],
    /// The images of the objects, and the application, for the names of the files of the models
    /// imported; `None`: neither.
    images: Option<Images<'a>>,
}

impl<'a> TreeRef<'a> {
    /// The same tree, whose rows are marked from the problems of `state`.
    pub(crate) fn validation(self, state: &'a ValidationState) -> TreeRef<'a> {
        TreeRef {
            validation: Some(state),
            ..self
        }
    }

    /// The same tree, whose labels of the objects `holders` start with `* `: they hold the
    /// branch of a modified source.
    pub(crate) fn modified(self, holders: &'a [ObjectId]) -> TreeRef<'a> {
        TreeRef {
            modified: holders,
            ..self
        }
    }

    /// The same tree, with the images of the objects, and whose labels of the models imported end
    /// with the name of their file.
    pub(crate) fn images(self, images: Images<'a>) -> TreeRef<'a> {
        TreeRef {
            images: Some(images),
            ..self
        }
    }

    /// The most severe problem of the object of the row `row` and its descendants, folded or
    /// not: the mark its icon carries; `None` without problem in its branch.
    pub fn marked(&self, row: usize) -> Option<Severity> {
        let (obj, state) = self.object(row).zip(self.validation)?;
        state.mark(obj)
    }

    /// The identifier of the view: a key for the state the interface keeps.
    pub fn id(&self) -> &'a str {
        &self.tree.id
    }

    /// The button "Follow selection": `Some(true)` active, `Some(false)` inactive; `None`
    /// without the button. A click on it gives [`TreeIntent::ToggleFollow`].
    pub fn follow(&self) -> Option<bool> {
        self.tree.follow
    }

    /// The number of rows shown.
    pub fn row_count(&self) -> usize {
        self.tree.rows.len()
    }

    /// The depth of the row `row`: 0 for the start object.
    pub fn depth(&self, row: usize) -> u32 {
        self.tree.rows.get(row).map_or(0, |r| r.depth)
    }

    /// `true` if the node of the row `row` has children: it shows a triangle.
    pub fn expandable(&self, row: usize) -> bool {
        self.tree.rows.get(row).is_some_and(|r| r.expandable)
    }

    /// `true` if the node of the row `row` is unfolded: its children follow it.
    pub fn expanded(&self, row: usize) -> bool {
        self.tree
            .rows
            .get(row)
            .is_some_and(|&r| self.tree.is_unfolded(r))
    }

    /// The label of the object of the row `row`, computed now, preceded by `* ` for an object
    /// that holds the branch of a modified source, and followed by the name of its file for a
    /// model imported.
    pub fn label(&self, row: usize) -> String {
        let Some(r) = self.tree.rows.get(row) else {
            return String::new();
        };
        #[cfg(test)]
        self.tree
            .computed_labels
            .set(self.tree.computed_labels.get() + 1);
        let label = with_entry_name(
            self.tree.labels.text(self.store, r.obj),
            (self.images).and_then(|images| images.context.imported_entry_name(r.obj)),
        );
        // Common to both languages, like the asterisk of the title: a few objects at most.
        if self.modified.contains(&r.obj) {
            format!("* {label}")
        } else {
            label
        }
    }

    /// The icon of the object of the row `row` and its decorations, computed now; `None` without
    /// an icon nor a decoration, or past the last row.
    pub fn icon(&self, row: usize) -> Option<ObjectIcon> {
        let r = self.tree.rows.get(row)?;
        self.tree.icons.icon(self.store, r.obj, self.images)
    }

    /// The row `row` as the interface draws it, its label and icon computed now; `None` past
    /// the last row.
    pub fn node(&self, row: usize) -> Option<NodeView> {
        self.tree.rows.get(row)?;
        Some(NodeView {
            depth: self.depth(row),
            expandable: self.expandable(row),
            expanded: self.expanded(row),
            icon: self.icon(row),
            marked: self.marked(row),
            label: self.label(row),
            selected: self.is_selected(row),
        })
    }

    /// The object of the row `row`; `None` past the last row.
    pub fn object(&self, row: usize) -> Option<ObjectId> {
        self.tree.rows.object_at(row)
    }

    /// `true` if the object of the row `row` is selected: the row is highlighted.
    pub fn is_selected(&self, row: usize) -> bool {
        self.object(row)
            .is_some_and(|obj| self.tree.selection.contains(obj))
    }

    /// The number of the moves of the current row by the arrows: when it changes, the interface
    /// scrolls to [`TreeRef::cursor_row`], once.
    pub fn cursor_moves(&self) -> u64 {
        self.tree.selection.cursor_moves()
    }

    /// The row of the current row; `None` without current row, or if a folded node hides it.
    pub fn cursor_row(&self) -> Option<usize> {
        self.tree.cursor_row().map(|(row, _)| row)
    }
}

/// The label of an object followed by the name of the file it was read from, if it is a model
/// imported (`Modèle (ortelia:metamodel)`): common to both languages, like the `* ` of a
/// modified source.
pub(crate) fn with_entry_name(label: String, name: Option<&str>) -> String {
    match name {
        Some(name) => format!("{label} ({name})"),
        None => label,
    }
}

/// `obj`, then its container, up to the root.
pub(crate) fn ancestors(store: &Store, obj: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    std::iter::successors(Some(obj), |&o| store.container(o).map(|(parent, _)| parent))
}

#[cfg(test)]
mod selection_tests;
#[cfg(test)]
pub(crate) mod tests;
