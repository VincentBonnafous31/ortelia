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
//! A child declared with `group` puts its objects under an intermediate node, named by the label of
//! the reference. This node is not an object ([`Node`]): the tree keeps it apart from its
//! selection, which is empty while the node is highlighted.
//!
//! The objects of a child declared with `inline` have no row: their own children take their
//! place. The node above another is then the nearest one that has a row.
//!
//! The selection follows the rules of the table (module `selection`) on the rows shown. An
//! object hidden under a folded node stays selected.
//!
//! A tree can have a filter of text (module `filter`), which keeps the nodes above the objects found.
//!
//! The rows are read by the interface as a table of one column; the tree with columns will add
//! its cells (`TreeRef::cell`), computed in the same way.

mod filter;

use std::collections::HashSet;

use ortelia_config::{CheckedApp, CheckedTreeView, IconId, SetId};
use ortelia_model::document::Document;
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Severity;

use crate::broker::Event;
use crate::images::Images;
use crate::kept_lists::KeptLists;
use crate::labels::LabelLookup;
use crate::object_at_path;
use crate::object_icon::{IconImage, ObjectIcon, ObjectIcons};
use crate::object_label::{ObjectLabel, ObjectLabels};
use crate::selection::{RowSelection, Selected, VisibleRows, next_row};
use crate::validation::ValidationState;
use filter::Filter;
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
    /// A click on the button that unfolds every node. The selection does not change.
    ExpandAll,
    /// A click on the button that puts the nodes back as at the opening. The selection does not
    /// change.
    CollapseAll,
    /// The new text of the filter. The selection does not change.
    SetFilter(String),
}

/// A node of the tree: an object, or the intermediate node of one of its references. A plain value,
/// used as a key, like a `record` in Java.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    obj: ObjectId,
    /// The reference whose objects are under this node; `None`: the node of `obj` itself.
    list: Option<RefId>,
}

impl Node {
    fn object(obj: ObjectId) -> Node {
        Node { obj, list: None }
    }

    fn list(obj: ObjectId, reference: RefId) -> Node {
        Node {
            obj,
            list: Some(reference),
        }
    }
}

/// The objects of a reference, among the children of the objects of a class.
#[derive(Debug, Clone)]
struct ChildList {
    reference: RefId,
    /// `true`: they have no row, their own children take their place.
    is_inline: bool,
    /// The intermediate node they are under; `None`: they are right under the object.
    group: Option<Group>,
}

/// An intermediate node.
#[derive(Debug, Clone)]
struct Group {
    /// The name of the reference: finds the node again once the model has changed.
    name: String,
    /// The label of the reference, in the current language.
    label: String,
    icon: Option<IconId>,
}

/// A visible row of the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TreeRow {
    node: Node,
    /// 0 for the start object.
    depth: u32,
    /// `true` if the node has at least one child.
    expandable: bool,
}

/// The rows of a tree, as the selection sees them.
impl VisibleRows for Vec<TreeRow> {
    fn object_at(&self, row: usize) -> Option<ObjectId> {
        let node = self.get(row)?.node;
        node.list.is_none().then_some(node.obj)
    }

    fn row_of(&self, obj: ObjectId) -> Option<usize> {
        self.iter().position(|r| r.node == Node::object(obj))
    }
}

/// The state and the rows of a tree view.
#[derive(Debug)]
pub struct TreeView {
    id: String,
    /// The lists whose objects are not deleted one by one, for the action `Delete`.
    kept_lists: KeptLists,
    /// The single containment references from the root to the start object.
    data: Vec<RefId>,
    /// The child references of each class of the model, by the index of the class; none for a
    /// class whose objects the tree cannot show.
    children: Vec<Vec<ChildList>>,
    labels: ObjectLabels,
    /// The icons of the same classes; they do not depend on the language.
    icons: ObjectIcons,
    expand_levels: u32,
    /// The state of the button "Follow selection": `None` without the button (no
    /// `followSelection`); `Some(true)` while it is active, a selection received unfolds the
    /// parents of its objects and scrolls to them.
    follow: Option<bool>,
    /// The buttons "Expand all" and "Collapse all" declared.
    expand_all: bool,
    collapse_all: bool,
    /// The tree declares a filter.
    has_filter: bool,
    /// The text of the filter, as typed.
    filter_text: String,
    /// The filter; `None` while its text holds no word.
    filter: Option<Filter>,
    /// The nodes that the user unfolded; those of the filter are apart, see [`TreeView::unfolded`].
    expanded: HashSet<Node>,
    selection: RowSelection,
    /// The current row, if it is an intermediate node: the cursor of `selection` is then `None`.
    current_list: Option<Node>,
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
    pub(crate) fn kept_lists(&self) -> &KeptLists {
        &self.kept_lists
    }

    /// The tree of the tree view `view` of `app`. The labels of the classes whose objects it
    /// can show are looked up in the language of `lookup`, as by [`TreeView::relabel`].
    pub fn new(
        app: &CheckedApp,
        view: &CheckedTreeView,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> TreeView {
        let mut children: Vec<Vec<ChildList>> = model
            .classes()
            .iter()
            .map(|class| child_lists(app, model, view.set, class.id()))
            .collect();
        let reached = |has_rows: &dyn Fn(&ChildList) -> bool| {
            reachable_classes(model, [view.class], |class| {
                let lists = children[class.index()].iter();
                lists
                    .map(|child| (model.reference(child.reference).target(), has_rows(child)))
                    .collect()
            })
        };
        // Those with rows, and those on the way to them too.
        let classes = reached(&|child| !child.is_inline);
        let on_the_way = reached(&|_| true);
        for (class, lists) in model.classes().iter().zip(&mut children) {
            if !on_the_way.contains(&class.id()) {
                lists.clear();
            }
        }
        label_groups(&mut children, model, lookup);
        TreeView {
            id: view.id.clone(),
            kept_lists: KeptLists::new(app, model, view.set),
            data: view.data.clone(),
            icons: ObjectIcons::new(app, model, view.set, &classes),
            labels: ObjectLabels::new(app, model, view.set, classes, lookup),
            children,
            expand_levels: view.expand_levels,
            follow: view.follow_selection,
            expand_all: view.expand_all,
            collapse_all: view.collapse_all,
            has_filter: view.filter,
            filter_text: String::new(),
            filter: None,
            expanded: HashSet::new(),
            selection: RowSelection::default(),
            current_list: None,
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
        label_groups(&mut self.children, model, lookup);
        if let Some(filter) = &mut self.filter {
            filter.forget_labels();
        }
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
        let is_new = self.revision != Some(document.revision());
        if is_new {
            self.revision = Some(document.revision());
            self.start = object_at_path(document.store(), &self.data);
            self.expanded.retain(|node| store.is_alive(node.obj));
            if let Some(filter) = &mut self.filter {
                filter.unfolded.retain(|node| store.is_alive(node.obj));
                filter.forget_labels();
            }
            if let Some(start) = self.start
                && self.unfolded_start != Some(start)
            {
                let first = self.first_levels(store, start, self.expand_levels);
                self.expanded.extend(first);
                self.unfolded_start = Some(start);
            }
            // Alive, and still under the children declared: they change with the configuration.
            let mut selection = std::mem::take(&mut self.selection);
            let changed = selection.retain_alive(&|obj| self.can_show(store, obj));
            self.selection = selection;
            self.current_list = (self.current_list).filter(|node| self.reaches(store, node.obj));
            if changed {
                event = Some(self.selection_event(store));
            }
        }
        // Stale at the same revision: the language changed.
        if is_new || self.filter.as_ref().is_some_and(Filter::is_stale) {
            self.search_again(store);
            self.compute_rows(store);
        }
        self.record(&event);
        event
    }

    /// The visible rows: a walk, depth first, of the nodes unfolded and kept by the filter only, with an explicit stack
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
        let filter = self.filter.as_ref();
        let is_kept = |node: Node| filter.is_none_or(|filter| filter.keeps(node));
        let start = start.map(Node::object).filter(|&node| is_kept(node));
        // With each node, `true` if everything below the node above it is kept.
        let mut stack: Vec<(Node, u32, bool)> =
            start.map(|node| (node, 0, false)).into_iter().collect();
        while let Some((node, depth, is_below_found)) = stack.pop() {
            let keeps_all = is_below_found || filter.is_none_or(|filter| filter.is_found(node));
            let shows = |child: &Node| keeps_all || is_kept(*child);
            let expandable = self.children_of(store, node).any(|child| shows(&child));
            rows.push(TreeRow {
                node,
                depth,
                expandable,
            });
            if expandable && self.unfolded().contains(&node) {
                // Pushed in reverse, so that the first child is the next one taken.
                stack.extend(
                    self.children_of(store, node)
                        .rev()
                        .filter(shows)
                        .map(|child| (child, depth + 1, keeps_all)),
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

    /// The nodes of the first `levels` levels that have children, from `start`.
    /// The nodes of the last of these levels are not pushed: a list of 100 000 leaves is not
    /// walked.
    fn first_levels(&self, store: &Store, start: ObjectId, levels: u32) -> HashSet<Node> {
        let mut first = HashSet::new();
        if levels == 0 {
            return first;
        }
        let mut stack: Vec<(Node, u32)> = vec![(Node::object(start), 0)];
        while let Some((node, depth)) = stack.pop() {
            if self.children_of(store, node).next().is_none() {
                continue;
            }
            first.insert(node);
            if depth + 1 < levels {
                stack.extend(
                    self.children_of(store, node)
                        .map(|child| (child, depth + 1)),
                );
            }
        }
        first
    }

    /// The children of `node`, in their order: the objects of its list for an intermediate node;
    /// for an object, the objects of each of its references, or their intermediate node.
    // An iterator, not a `Vec`: nothing is allocated, and `.rev()` walks the children from the
    // last, like a `ListIterator` from the end in Java.
    fn children_of<'a>(
        &'a self,
        store: &'a Store,
        node: Node,
    ) -> impl DoubleEndedIterator<Item = Node> + 'a {
        let Node { obj, list } = node;
        let lists = self.children[store.class_of(obj).index()].iter();
        lists
            .filter(move |child| list.is_none_or(|reference| child.reference == reference))
            .flat_map(move |child| {
                // An object shows the intermediate node of a list, this node the objects.
                let is_grouped = list.is_none() && child.group.is_some();
                let group = is_grouped.then(|| Node::list(obj, child.reference));
                let objects = (!is_grouped).then(|| self.objects_of(store, obj, child));
                group.into_iter().chain(objects.into_iter().flatten())
            })
    }

    /// The nodes of the objects of the list `child` of `obj`, or those that take their place.
    fn objects_of<'a>(
        &'a self,
        store: &'a Store,
        obj: ObjectId,
        child: &'a ChildList,
    ) -> impl DoubleEndedIterator<Item = Node> + 'a {
        let objects = store.children(obj, child.reference).iter();
        objects.flat_map(move |&obj| {
            let node = Node::object(obj);
            let content = child.is_inline.then(|| self.content_of(store, node));
            let row = (!child.is_inline).then_some(node);
            row.into_iter().chain(content.into_iter().flatten())
        })
    }

    /// The children of `node`, which has no row. Boxed: the type of an iterator cannot hold itself,
    /// as a class of C++ cannot have a member of its own type.
    fn content_of<'a>(
        &'a self,
        store: &'a Store,
        node: Node,
    ) -> Box<dyn DoubleEndedIterator<Item = Node> + 'a> {
        Box::new(self.children_of(store, node))
    }

    /// The child `reference` of the objects of the class of `parent`; `None` if the tree does not
    /// show it.
    fn child_list(&self, store: &Store, parent: ObjectId, reference: RefId) -> Option<&ChildList> {
        let lists = &self.children[store.class_of(parent).index()];
        lists.iter().find(|child| child.reference == reference)
    }

    /// `true` if `obj` has no row, its children taking its place; never the start object.
    fn is_inline(&self, store: &Store, obj: ObjectId) -> bool {
        self.start != Some(obj)
            && (store.container(obj))
                .and_then(|(parent, reference)| self.child_list(store, parent, reference))
                .is_some_and(|child| child.is_inline)
    }

    /// The node right above `node`, under a folded node or not; `None` for the root.
    fn parent_of(&self, store: &Store, node: Node) -> Option<Node> {
        let mut above = match node.list {
            Some(_) => Node::object(node.obj),
            None => self.holder_of(store, node.obj)?,
        };
        // Past the objects without row.
        while above.list.is_none() && self.is_inline(store, above.obj) {
            above = self.holder_of(store, above.obj)?;
        }
        Some(above)
    }

    /// The node right above the object `obj`, with a row or not.
    fn holder_of(&self, store: &Store, obj: ObjectId) -> Option<Node> {
        let (parent, reference) = store.container(obj)?;
        let child = self.child_list(store, parent, reference);
        Some(match child.and_then(|child| child.group.as_ref()) {
            Some(_) => Node::list(parent, reference),
            None => Node::object(parent),
        })
    }

    /// The nodes above `node`, the nearest first, up to the root.
    fn nodes_above<'a>(&'a self, store: &'a Store, node: Node) -> impl Iterator<Item = Node> + 'a {
        std::iter::successors(self.parent_of(store, node), |&n| self.parent_of(store, n))
    }

    /// Applies an intent of the user interface: the rows follow at once after a fold. The
    /// event of the new selection, if the intent changed it.
    pub fn apply(&mut self, intent: TreeIntent, store: &Store) -> Option<Event> {
        let changed = match intent {
            TreeIntent::ClickRow { row, toggle, range } => match self.list_at(row) {
                Some(list) => self.select_list(list, false),
                None => self.selection.click(&self.rows, row, toggle, range),
            },
            TreeIntent::SelectNext => self.step(true),
            TreeIntent::SelectPrevious => self.step(false),
            TreeIntent::ContextClick { row } => match self.list_at(row) {
                Some(list) => self.select_list(list, false),
                None => self.selection.context_click(&self.rows, row),
            },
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
            TreeIntent::ExpandAll => {
                self.unfold_levels(store, u32::MAX);
                false
            }
            TreeIntent::CollapseAll => {
                self.fold_as_opened(store);
                false
            }
            TreeIntent::SetFilter(text) => {
                self.set_filter(store, text);
                false
            }
        };
        // The current row is an object again.
        if self.selection.cursor().is_some() {
            self.current_list = None;
        }
        let event = changed.then(|| self.selection_event(store));
        self.record(&event);
        event
    }

    /// The intermediate node of the row at `row`; `None` for an object.
    fn list_at(&self, row: usize) -> Option<Node> {
        let node = self.rows.get(row)?.node;
        node.list.is_some().then_some(node)
    }

    /// Makes the intermediate node `list` the current row, and empties the selection. With
    /// `scroll`, reached by an arrow, the interface scrolls to it. `true` if the selection changed.
    fn select_list(&mut self, list: Node, scroll: bool) -> bool {
        self.current_list = Some(list);
        self.selection.select_none(scroll)
    }

    /// Selects `node` alone, reached by an arrow. `true` if the selection changed.
    fn select_node(&mut self, node: Node) -> bool {
        match node.list {
            Some(_) => self.select_list(node, true),
            None => self.selection.select_only(node.obj),
        }
    }

    /// An arrow up or down, as in a table. `true` if the selection changed.
    fn step(&mut self, forward: bool) -> bool {
        let row = next_row(self.cursor_row().map(|(row, _)| row), forward);
        match row.and_then(|row| self.rows.get(row)) {
            Some(&row) => self.select_node(row.node),
            None => false,
        }
    }

    /// The intermediate node highlighted: the current row, while no object is selected.
    fn selected_list(&self) -> Option<Node> {
        self.current_list
            .filter(|_| self.selection.selected().is_empty())
    }

    /// Unfolds the node of `row` if it is folded, folds it otherwise; nothing for a leaf. A
    /// fold that hides the current row makes the node the current row; one that the filter hides
    /// stays, for when the filter is cleared. Never an event.
    fn toggle(&mut self, store: &Store, row: TreeRow) {
        if !row.expandable {
            return;
        }
        if self.unfolded_mut().remove(&row.node) {
            if let Some(cursor) = self.cursor_node()
                && self.is_kept(store, cursor)
                && self.nodes_above(store, cursor).any(|n| n == row.node)
            {
                self.set_cursor_node(row.node);
            }
        } else {
            self.unfolded_mut().insert(row.node);
        }
        self.compute_rows(store);
    }

    /// Unfolds the first `levels` levels, and them only.
    fn unfold_levels(&mut self, store: &Store, levels: u32) {
        // A new set rather than `clear`, which would keep the memory of a whole tree unfolded.
        *self.unfolded_mut() = (self.start.filter(|&obj| store.is_alive(obj)))
            .map(|start| self.first_levels(store, start, levels))
            .unwrap_or_default();
        self.compute_rows(store);
    }

    /// Unfolds the first levels only, as at the opening, or as the filter did. If the current row is hidden, its nearest
    /// ancestor shown becomes the current row. Never an event.
    fn fold_as_opened(&mut self, store: &Store) {
        if self.filter.is_some() {
            self.unfold_leading();
            self.compute_rows(store);
        } else {
            self.unfold_levels(store, self.expand_levels);
        }
        let kept = self.cursor_node().filter(|&n| self.is_kept(store, n));
        let Some(mut node) = kept else {
            return;
        };
        // The farthest ancestor folded, up to the start object: the only one of them shown.
        let start = self.start.map(Node::object);
        let mut folded = None;
        while Some(node) != start {
            let Some(above) = self.parent_of(store, node) else {
                return;
            };
            if !self.unfolded().contains(&above) {
                folded = Some(above);
            }
            node = above;
        }
        if let Some(node) = folded {
            self.set_cursor_node(node);
        }
    }

    /// Makes `node` the current row, without changing the selection.
    fn set_cursor_node(&mut self, node: Node) {
        let is_list = node.list.is_some();
        self.current_list = is_list.then_some(node);
        self.selection.set_cursor((!is_list).then_some(node.obj));
    }

    /// The node of the current row, shown or not.
    fn cursor_node(&self) -> Option<Node> {
        self.current_list
            .or_else(|| self.selection.cursor().map(Node::object))
    }

    /// The row of the current row, if it is shown.
    fn cursor_row(&self) -> Option<(usize, TreeRow)> {
        let node = self.cursor_node()?;
        let row = self.rows.iter().position(|r| r.node == node)?;
        Some((row, self.rows[row]))
    }

    /// `true` if the node of `row` is shown unfolded: it has children, and is unfolded.
    fn is_unfolded(&self, row: TreeRow) -> bool {
        row.expandable && self.unfolded().contains(&row.node)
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
        match self.parent_of(store, row.node) {
            // The parent of a row shown is shown.
            Some(parent) if row.depth > 0 => self.select_node(parent),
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
            Some(&child) => self.select_node(child.node),
            None => false,
        }
    }

    /// The event of the selection: its objects in the order of the tree, depth first, folded
    /// nodes included. One object or none as it is; otherwise a walk of the tree, which stops
    /// at the last object selected: in O(n), once per change.
    pub(crate) fn selection_event(&self, store: &Store) -> Event {
        let selected = self.selection.selected();
        if selected.len() <= 1 {
            return Event::select(selected.iter().copied().collect());
        }
        let mut objects = Vec::with_capacity(selected.len());
        let mut stack: Vec<Node> = self.start.map(Node::object).into_iter().collect();
        while let Some(node) = stack.pop() {
            if node.list.is_none() && selected.contains(&node.obj) {
                objects.push(node.obj);
                if objects.len() == selected.len() {
                    break;
                }
            }
            // Pushed in reverse, so that the first child is the next one taken.
            stack.extend(self.children_of(store, node).rev());
        }
        Event::select(objects)
    }

    /// Applies an event received from another widget. Without the following of the selection,
    /// or while its button is inactive: the selection becomes the objects of the event that the
    /// tree can show, folded or not, the first of them the anchor and the current row; nothing
    /// unfolds, nothing scrolls. While it is active, see [`TreeView::receive_followed`]. Nothing
    /// is ever sent back. `true` if the tree shows one of the objects received, itself and not
    /// an ancestor.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
        self.current_list = None;
        if self.follow == Some(true) {
            return self.receive_followed(event, store);
        }
        let objects: Vec<ObjectId> = event
            .objects
            .iter()
            .copied()
            .filter(|&obj| self.can_show(store, obj))
            .collect();
        let shows = !objects.is_empty();
        self.selection.replace(objects);
        shows
    }

    /// The interface scrolls to the current row, once: the tree was hidden when it received it.
    pub(crate) fn reveal_current(&mut self) {
        self.selection.reveal_cursor();
    }

    /// Applies an event received while the following of the selection is active: each object
    /// the tree cannot show is replaced by its nearest ancestor that it can show (an object
    /// without one is left out), each once, in the order received; the nodes above each of them
    /// unfold, up to the start object; they become the selection, the first of them the anchor
    /// and the current row, to which the interface scrolls.
    fn receive_followed(&mut self, event: &Event, store: &Store) -> bool {
        // The order of the event is kept by `objects`; `seen` makes the check of a double
        // constant, a selection holding up to every row of a table.
        let mut objects: Vec<ObjectId> = Vec::new();
        let mut seen: HashSet<ObjectId> = HashSet::new();
        let mut shows = false;
        for &obj in &event.objects {
            if !store.is_alive(obj) {
                continue;
            }
            let shown = ancestors(store, obj).find(|&a| self.can_show(store, a));
            shows |= shown == Some(obj);
            if let Some(shown) = shown
                && seen.insert(shown)
            {
                objects.push(shown);
            }
        }
        let mut unfolded = false;
        for &obj in &objects {
            unfolded |= self.unfold_above(store, Node::object(obj));
        }
        self.selection.replace_and_reveal(objects);
        // The rows change only if a node was unfolded.
        if unfolded {
            self.compute_rows(store);
        }
        shows
    }

    /// Takes the nodes unfolded and the selection of `old`, the same tree before the model of
    /// the application changed, by the `image` of their objects.
    /// An intermediate node is found again by the name of its reference.
    pub(crate) fn carry(
        &mut self,
        old: &TreeView,
        store: &Store,
        image: &dyn Fn(ObjectId) -> Option<ObjectId>,
    ) {
        let image_of = |node: &Node| {
            let obj = image(node.obj)?;
            let Some(list) = node.list else {
                return Some(Node::object(obj));
            };
            // A reference belongs to one class: its name is the same wherever it is found.
            let old_group = (old.children.iter().flatten())
                .find(|child| child.reference == list)
                .and_then(|child| child.group.as_ref())?;
            let lists = &self.children[store.class_of(obj).index()];
            let same = |child: &&ChildList| {
                (child.group.as_ref()).is_some_and(|group| group.name == old_group.name)
            };
            Some(Node::list(obj, lists.iter().find(same)?.reference))
        };
        let expanded = old.expanded.iter().filter_map(image_of).collect();
        let current_list = old.current_list.as_ref().and_then(image_of);
        let filter = old.filter.as_ref().filter(|_| self.has_filter);
        let filter = filter.map(|filter| filter.carried(image_of));
        self.expanded = expanded;
        self.filter = filter;
        if self.has_filter {
            self.filter_text.clone_from(&old.filter_text);
        }
        self.current_list = current_list;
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

    /// `true` if `obj` has a row, under a folded node or not. In O(depth).
    fn can_show(&self, store: &Store, obj: ObjectId) -> bool {
        self.reaches(store, obj) && !self.is_inline(store, obj)
    }

    /// `true` if `obj` is the start object, or is reached from it by children: each step up to
    /// the start object goes through a child reference of the class of the parent. In
    /// O(depth).
    fn reaches(&self, store: &Store, obj: ObjectId) -> bool {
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
            if self.child_list(store, parent, reference).is_none() {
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
        match self.selected_list().and_then(list_selected) {
            Some(list) => list,
            None => self.selection.current(),
        }
    }

    /// The selection that a right click on the row `row` (shown) will give; `None` for a click
    /// outside the rows: the selection as it is.
    pub(crate) fn selected_after_context_click(&self, row: Option<usize>) -> Selected<'_> {
        let Some(row) = row else {
            return self.selected();
        };
        match self.list_at(row).and_then(list_selected) {
            Some(list) => list,
            None => self.selection.after_context_click(self.rows.object_at(row)),
        }
    }

    /// The objects selected, in the order of the tree, depth first.
    pub(crate) fn ordered_selection(&self, store: &Store) -> Vec<ObjectId> {
        self.selection_event(store).objects
    }

    /// Unfolds the node of `obj`, just created: the rows follow at the next revision.
    pub(crate) fn unfold(&mut self, obj: ObjectId) {
        self.unfold_node(Node::object(obj));
    }

    /// The object `obj` was created by an action of the tree: the nodes above it unfold (its parent
    /// may be a selected object under a folded node), the filter is cleared, and it becomes the selection, which scrolls
    /// to it. The event of the selection.
    pub(crate) fn created(&mut self, store: &Store, obj: ObjectId) -> Event {
        self.filter = None;
        self.filter_text.clear();
        self.unfold_above(store, Node::object(obj));
        self.current_list = None;
        self.selection.set_only(Some(obj))
    }

    /// The object that takes the place of the objects `deleted`, before their deletion. From the
    /// last of them in the order of the tree: its first next sibling that stays, else its last
    /// previous sibling that stays, else its nearest ancestor that stays. An object stays if
    /// neither it nor one of its ancestors is deleted; a sibling hidden by the filter does not count.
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
        let siblings: Vec<ObjectId> = self
            .children_of(store, self.parent_of(store, Node::object(last))?)
            .filter(|node| node.list.is_none())
            .map(|node| node.obj)
            .filter(|&obj| obj == last || self.is_kept(store, Node::object(obj)))
            .collect();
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
            .or_else(|| {
                let above = self.nodes_above(store, Node::object(last));
                (above
                    .filter(|node| node.list.is_none())
                    .map(|node| node.obj))
                .find(|&a| stays(a))
            })
    }

    /// Selects `obj` alone, or nothing, after a deletion. The event of the selection.
    pub(crate) fn select_after_deletion(&mut self, obj: Option<ObjectId>) -> Event {
        self.current_list = None;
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

/// The children of the objects of `class` in a tree of the set `set`. The labels of the intermediate
/// nodes are still empty: see [`label_groups`].
fn child_lists(app: &CheckedApp, model: &Model, set: SetId, class: ClassId) -> Vec<ChildList> {
    let links = app.tree_links(model, set, class).into_iter();
    links
        .map(|(reference, child)| {
            let group = child.filter(|child| child.group).map(|child| Group {
                name: model.reference(reference).name().to_owned(),
                label: String::new(),
                icon: child.icon,
            });
            ChildList {
                reference,
                is_inline: child.is_some_and(|child| child.inline),
                group,
            }
        })
        .collect()
}

/// Gives the intermediate nodes of `children`, by class, the label of their reference in the
/// language of `lookup`.
fn label_groups(children: &mut [Vec<ChildList>], model: &Model, lookup: &mut LabelLookup<'_>) {
    for (class, lists) in model.classes().iter().zip(children) {
        for child in lists {
            if let Some(group) = &mut child.group {
                group.label = lookup.reference(class.id(), child.reference);
            }
        }
    }
}

/// The intermediate node `node`, as an action sees it; `None` for an object.
fn list_selected(node: Node) -> Option<Selected<'static>> {
    let reference = node.list?;
    Some(Selected::List {
        parent: node.obj,
        reference,
    })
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
    pub label: ObjectLabel,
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
        let (row, state) = self.tree.rows.get(row).zip(self.validation)?;
        match row.node.list {
            Some(list) => state.mark_of_list(row.node.obj, list),
            None => state.mark(row.node.obj),
        }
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

    /// `true` with the button "Expand all", which gives [`TreeIntent::ExpandAll`].
    pub fn has_expand_all(&self) -> bool {
        self.tree.expand_all
    }

    /// `true` with the button "Collapse all", which gives [`TreeIntent::CollapseAll`].
    pub fn has_collapse_all(&self) -> bool {
        self.tree.collapse_all
    }

    /// The text of the filter; `None` for a tree without filter.
    pub fn filter(&self) -> Option<&'a str> {
        self.tree.has_filter.then_some(&self.tree.filter_text)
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

    /// The text of the label of the row `row` (see [`NodeView::label`]); empty past the last row.
    pub fn label(&self, row: usize) -> String {
        self.object_label(row).text().to_owned()
    }

    /// The label of the object of the row `row`, computed now, preceded by `* ` for an object
    /// that holds the branch of a modified source, and followed by the name of its file for a
    /// model imported.
    fn object_label(&self, row: usize) -> ObjectLabel {
        let Some(r) = self.tree.rows.get(row) else {
            return ObjectLabel::default();
        };
        if let Some(group) = self.group(r.node) {
            return ObjectLabel::plain(group.label.clone());
        }
        let obj = r.node.obj;
        #[cfg(test)]
        self.tree
            .computed_labels
            .set(self.tree.computed_labels.get() + 1);
        let label = with_entry_name(
            self.tree.labels.label(self.store, obj),
            (self.images).and_then(|images| images.context.imported_entry_name(obj)),
        );
        // Common to both languages, like the asterisk of the title: a few objects at most.
        if self.modified.contains(&obj) {
            let mut marked = ObjectLabel::plain("* ".to_owned());
            marked.append(label);
            marked
        } else {
            label
        }
    }

    /// The icon of the object of the row `row` and its decorations, computed now; `None` without
    /// an icon nor a decoration, or past the last row.
    pub fn icon(&self, row: usize) -> Option<ObjectIcon> {
        let node = self.tree.rows.get(row)?.node;
        if let Some(group) = self.group(node) {
            return group.icon.map(|icon| ObjectIcon {
                icon: Some(IconImage::Declared(icon)),
                decorations: Vec::new(),
            });
        }
        self.tree.icons.icon(self.store, node.obj, self.images)
    }

    /// The intermediate node `node`; `None` for an object.
    fn group(&self, node: Node) -> Option<&'a Group> {
        let child = (self.tree).child_list(self.store, node.obj, node.list?)?;
        child.group.as_ref()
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
            label: self.object_label(row),
            selected: self.is_selected(row),
        })
    }

    /// The object of the row `row`; `None` for an intermediate node, and past the last row.
    pub fn object(&self, row: usize) -> Option<ObjectId> {
        self.tree.rows.object_at(row)
    }

    /// `true` if the row `row` is highlighted: its object is selected, or it is the intermediate
    /// node selected.
    pub fn is_selected(&self, row: usize) -> bool {
        match self.tree.list_at(row) {
            Some(list) => self.tree.selected_list() == Some(list),
            None => self
                .object(row)
                .is_some_and(|obj| self.tree.selection.contains(obj)),
        }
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
pub(crate) fn with_entry_name(mut label: ObjectLabel, name: Option<&str>) -> ObjectLabel {
    if let Some(name) = name {
        label.append(ObjectLabel::plain(format!(" ({name})")));
    }
    label
}

/// `obj`, then its container, up to the root.
pub(crate) fn ancestors(store: &Store, obj: ObjectId) -> impl Iterator<Item = ObjectId> + '_ {
    std::iter::successors(Some(obj), |&o| store.container(o).map(|(parent, _)| parent))
}

/// The nearest container of `obj` of the class `class` or of one of its subclasses.
#[inline]
pub(crate) fn nearest_container(store: &Store, obj: ObjectId, class: ClassId) -> Option<ObjectId> {
    ancestors(store, obj)
        .skip(1)
        .find(|&above| store.model().is_subclass_of(store.class_of(above), class))
}

#[cfg(test)]
mod filter_tests;
#[cfg(test)]
mod group_tests;
#[cfg(test)]
mod inline_tests;
#[cfg(test)]
pub(crate) mod selection_tests;
#[cfg(test)]
mod tab_tests;
#[cfg(test)]
pub(crate) mod tests;
