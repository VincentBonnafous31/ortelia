//! A content shown in a tree (widget `ContentTree`, specification `content-tree`): a node per
//! object of its list and of what their classes show under them, the form of the node selected,
//! and the buttons that add, remove and move.
//!
//! Like the rows of a table, the nodes are read in the document until the content changes, then in
//! its draft. What the user folds and selects is not a change: it is kept beside the working copy,
//! by the key of the nodes, which the copy of the content keeps, and by their ranks across Apply,
//! which replaces the objects.
//!
//! The place where a button puts an object is computed by the function that tells whether the
//! button is active: an active button always succeeds.

use std::collections::{HashMap, HashSet};

use ortelia_config::{ChooserId, ChooserSource};
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, ClassId, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Feature, Severity};
use ortelia_model::value::Value;

use super::choosing::Place;
use super::content::{ContentCell, ContentId, ContentPath, GridFor, Owner, in_draft};
use super::looks::RowIcons;
use super::table::{AddButton, Reveal, RevealedRow};
use super::{CellProblems, FormIntent, FormProblemSet, FormRef, FormView, TypingContext};
use crate::chooser::Walker;
use crate::texts::Message;
use crate::tree::{NodeView, is_below};
use crate::validation::most_severe;
use crate::{Intent, menu_bar_copy};

/// What a tree has above its nodes.
#[derive(Debug, Clone)]
pub(super) struct TreeHead {
    pub(super) label: String,
    /// With the button that writes the default menu bar.
    pub(super) menu_bar: bool,
    pub(super) fill: Option<TreeFill>,
}

/// The objects that a tree can lack: one of the class `class` per answer of `chooser`, which its
/// attribute `attribute` receives.
#[derive(Debug, Clone)]
pub(super) struct TreeFill {
    /// The text of the button.
    pub(super) label: String,
    pub(super) class: ClassId,
    pub(super) attribute: AttrId,
    pub(super) chooser: ChooserId,
    pub(super) source: ChooserSource,
}

/// What the user does in a tree of a content.
#[derive(Debug, Clone, PartialEq)]
pub enum TreeAction {
    /// Selects the node of this key; with `reveal`, the interface scrolls to it.
    Select { node: ContentId, reveal: bool },
    /// Folds the node of this key, or unfolds it.
    Toggle(ContentId),
    /// Adds an object of this class, at its place.
    Add(ClassId),
    /// Removes the node selected, with its content.
    Remove,
    /// Moves the node selected one place up (`up`) or down in its list.
    Move { up: bool },
    /// Moves the node selected to the end of the previous one.
    Enter,
    /// Moves the node selected just after one of those that hold it.
    Leave,
    /// Adds the objects that the tree lacks.
    Fill,
    /// Moves the node of this key, with its content, to where the user dropped it.
    Drop { node: ContentId, to: DropPlace },
}

/// The place of a node dropped, named by the key of another node: unlike a rank, a key stays right
/// when the content is copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropPlace {
    /// Just before this node, in its list.
    Before(ContentId),
    /// Just after this node, in its list.
    After(ContentId),
    /// At the end of what this node shows.
    Into(ContentId),
}

/// Where the pointer is among the nodes, as the interface measures it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreePointer {
    /// The row under the pointer.
    pub row: usize,
    /// The height in this row: 0 at its top, 1 at its bottom.
    pub height: f32,
    /// The level whose indent is the nearest one on the left of the pointer.
    pub depth: u32,
}

/// What shows the place of a node held over the tree, on the row under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropMark {
    /// A line above the row, or under it (`below`), from the indent of the level `depth`.
    Line { below: bool, depth: u32 },
    /// A frame around the row, whose node receives the one held.
    Frame,
}

/// The state of a tree that the user sets without changing the working copy.
#[derive(Debug)]
pub(super) struct TreeState {
    path: ContentPath,
    /// The keys of the nodes folded: a node is unfolded at first.
    collapsed: HashSet<ContentId>,
    /// The key of the node selected.
    selected: Option<ContentId>,
    /// The content that held the node selected when the form was last placed: the states of the
    /// tables of its form are kept under it.
    shown: Option<ContentPath>,
}

/// The state of a tree by places, across Apply: a place is the ranks from the content down.
#[derive(Debug)]
pub(super) struct TreePlaces {
    path: ContentPath,
    collapsed: Vec<Vec<usize>>,
    selected: Option<Vec<usize>>,
}

impl TreePlaces {
    pub(super) fn path(&self) -> &ContentPath {
        &self.path
    }
}

/// A visible node.
#[derive(Debug)]
struct TreeNode {
    object: ContentId,
    key: ContentId,
    depth: u32,
    expandable: bool,
    expanded: bool,
    marked: Option<Severity>,
}

/// What is computed of a tree with the layout of the form.
#[derive(Debug)]
pub(super) struct TreeLines {
    pub(super) path: ContentPath,
    /// The visible nodes, depth first.
    nodes: Vec<TreeNode>,
    /// The objects of the content, at any depth, that have a problem.
    pub(super) faulty: Vec<ContentId>,
    /// Its key `fill`, and the answers that no object has yet.
    fill: Option<(TreeFill, Vec<String>)>,
}

/// A tree of the form placed.
pub(super) struct TreeShown {
    pub(super) path: ContentPath,
    /// The object that holds its content.
    pub(super) place: Place,
    /// `true` in a tab that is not the current one: only its problems are read.
    pub(super) hidden: bool,
    pub(super) fill: Option<TreeFill>,
}

/// A node, found in the store that has it now.
pub(super) struct NodeAt<'a> {
    store: &'a Store,
    /// The object that holds the content of the tree.
    holder: ObjectId,
    obj: ObjectId,
    pub(super) object: ContentId,
    /// The path of the list that holds the node.
    pub(super) path: ContentPath,
}

/// The place of `object`, an object of the content of `root`.
fn place_of(root: RefId, object: ContentId) -> Place {
    match object {
        ContentId::Document(obj) => Place::Document(obj),
        ContentId::Draft(obj) => Place::Draft(root, obj),
    }
}

/// Where an object goes: its container, the reference, and its rank there.
type Destination = (ObjectId, RefId, usize);

/// What becomes of a node dropped at a place.
enum Landing {
    Moves(Destination),
    /// It is there already.
    Stays,
    Refused,
}

/// `true` if the list or the single reference `reference` of `parent` accepts one more object of
/// the class `class`.
fn accepts(store: &Store, parent: ObjectId, reference: RefId, class: ClassId) -> bool {
    let model = store.model();
    model.is_subclass_of(class, model.reference(reference).target())
        && !store.is_full(parent, reference)
}

impl FormView {
    /// The objects under the node `obj`, in order.
    fn node_children<'a>(
        &'a self,
        store: &'a Store,
        obj: ObjectId,
    ) -> impl DoubleEndedIterator<Item = ObjectId> + 'a {
        let references = &self.tree_children[store.class_of(obj).index()];
        (references.iter()).flat_map(move |&r| store.children(obj, r).iter().copied())
    }

    /// The nodes that lead to `obj` in the tree of the reference `reference` of `holder`, from the
    /// top: the last one is `obj` if it is a node, else its nearest container that is one. Empty
    /// for an object out of the content.
    pub(super) fn nodes_to(
        &self,
        store: &Store,
        holder: ObjectId,
        reference: RefId,
        obj: ObjectId,
    ) -> Vec<ObjectId> {
        let mut steps = Vec::new();
        let mut current = obj;
        while current != holder {
            let Some((parent, held_in)) = store.container(current) else {
                return Vec::new();
            };
            steps.push((current, held_in));
            current = parent;
        }
        let mut nodes: Vec<ObjectId> = Vec::new();
        for (obj, held_in) in steps.into_iter().rev() {
            let shown = match nodes.last() {
                None => held_in == reference,
                Some(&above) => {
                    self.tree_children[store.class_of(above).index()].contains(&held_in)
                }
            };
            if !shown {
                break;
            }
            nodes.push(obj);
        }
        nodes
    }

    /// Every node of the tree of the reference `reference` of `holder`, folded or not, depth
    /// first.
    pub(super) fn every_node(
        &self,
        store: &Store,
        holder: ObjectId,
        reference: RefId,
    ) -> Vec<ObjectId> {
        let mut stack: Vec<ObjectId> = store.children(holder, reference).to_vec();
        stack.reverse();
        let mut nodes = Vec::new();
        while let Some(obj) = stack.pop() {
            nodes.push(obj);
            stack.extend(self.node_children(store, obj).rev());
        }
        nodes
    }

    fn tree_state(&self, path: &ContentPath) -> Option<&TreeState> {
        self.trees.iter().find(|tree| tree.path == *path)
    }

    fn tree_state_mut(&mut self, path: &ContentPath) -> &mut TreeState {
        let index = (self.trees.iter().position(|t| t.path == *path)).unwrap_or_else(|| {
            self.trees.push(TreeState {
                path: path.clone(),
                collapsed: HashSet::new(),
                selected: None,
                shown: None,
            });
            self.trees.len() - 1
        });
        &mut self.trees[index]
    }

    fn tree_lines(&self, path: &ContentPath) -> Option<&TreeLines> {
        self.tree_lines.iter().find(|lines| lines.path == *path)
    }

    /// The node `object` of the tree of `path`; `None` if it is not one of them, or no longer.
    fn node_at<'a>(
        &'a self,
        store: &'a Store,
        path: &ContentPath,
        object: ContentId,
    ) -> Option<NodeAt<'a>> {
        let object = self.translate(path.root(), object);
        let (_, obj) = self.row_object(store, self.object, path.root(), object)?;
        let (held, holder, _) = self.content_holder(store, path)?;
        let nodes = self.nodes_to(held, holder, path.reference(), obj);
        (nodes.last() == Some(&obj)).then_some(NodeAt {
            store: held,
            holder,
            obj,
            object,
            path: self.path_to(store, path.root(), object)?,
        })
    }

    /// The node selected of the tree of `path`.
    pub(super) fn selected_node<'a>(
        &'a self,
        store: &'a Store,
        path: &ContentPath,
    ) -> Option<NodeAt<'a>> {
        self.node_at(store, path, self.tree_state(path)?.selected?)
    }

    /// The node, or the row, selected whose form holds the content of `path`, the deepest one if a tree is in
    /// the form of a node of another one: the references do not tell two sibling nodes apart.
    pub(super) fn node_above(
        &self,
        store: &Store,
        path: &ContentPath,
    ) -> Option<(ObjectId, usize)> {
        // The rows of a table that shows their form are nodes of a single level.
        let rows = (self.row_tables.iter())
            .map(|table| &table.path)
            .filter(|table| path.is_under(table))
            .filter_map(|table| {
                let (_, obj, _) = self.selected_row_object(store, table)?;
                Some((obj, table.references().len()))
            });
        (self.trees.iter())
            .filter(|tree| path.is_under(&tree.path))
            .filter_map(|tree| self.selected_node(store, &tree.path))
            .filter(|node| path.is_under(&node.path))
            .map(|node| (node.obj, node.path.references().len()))
            .chain(rows)
            .max_by_key(|&(_, length)| length)
    }

    /// The key of the node `object` of the content `root` (see [`super::RowLine::key`]).
    pub(super) fn node_key(&self, root: RefId, object: ContentId) -> ContentId {
        match (object, self.draft(root)) {
            (ContentId::Draft(obj), Some(draft)) => {
                draft.original_of(obj).map_or(object, ContentId::Document)
            }
            _ => object,
        }
    }

    /// Forgets the states of the tables and of the trees in the form of the node selected of the
    /// tree of `path`, or of its row selected: another one may have its contents under the same
    /// paths.
    pub(super) fn forget_under(&mut self, path: &ContentPath) {
        self.tables.retain(|table| !table.path().is_under(path));
        self.trees.retain(|tree| !tree.path.is_under(path));
    }

    /// Selects the node of key `node` of the tree of `path`, or none.
    fn select_node(&mut self, path: &ContentPath, node: Option<ContentId>) {
        if self.tree_state_mut(path).selected != node {
            self.tree_state_mut(path).selected = node;
            self.forget_under(path);
            self.layout_key = None;
        }
    }

    /// Unfolds the nodes above the node `object` of the tree of `path`; `false` if it is not one.
    fn unfold_to(&mut self, store: &Store, path: &ContentPath, object: ContentId) -> bool {
        let Some(node) = self.node_at(store, path, object) else {
            return false;
        };
        let above = self.nodes_to(node.store, node.holder, path.reference(), node.obj);
        let above: Vec<ContentId> = (above[..above.len() - 1].iter())
            .map(|&obj| self.node_key(path.root(), node.object.beside(obj)))
            .collect();
        let state = self.tree_state_mut(path);
        state.collapsed.retain(|key| !above.contains(key));
        true
    }

    /// Unfolds the nodes above the node `object` of the tree of `path`, and scrolls to it.
    fn show_node(&mut self, store: &Store, path: &ContentPath, object: ContentId, added: bool) {
        if !self.unfold_to(store, path, object) {
            return;
        }
        let row = self.node_key(path.root(), self.translate(path.root(), object));
        self.revealed_node = Some(Reveal::new(path.clone(), row, added));
        self.layout_key = None;
    }

    /// Applies `action`, a selection or a fold, to the tree of `path`: neither changes the
    /// working copy, but the text being typed is read before its field goes away.
    pub(super) fn browse_tree(&mut self, path: &ContentPath, action: &TreeAction, store: &Store) {
        match *action {
            TreeAction::Select { node, reveal } => {
                if self.node_at(store, path, node).is_none() {
                    return;
                }
                if self.tree_state(path).and_then(|tree| tree.selected) != Some(node) {
                    self.leave_field(store);
                    self.select_node(path, Some(node));
                }
                if reveal {
                    self.show_node(store, path, node, false);
                }
            }
            TreeAction::Toggle(node) => {
                let Some(folded) = self.node_at(store, path, node) else {
                    return;
                };
                if self
                    .node_children(folded.store, folded.obj)
                    .next()
                    .is_none()
                {
                    return;
                }
                // A selection that the fold hides moves to the node folded.
                let hides = self
                    .selected_node(store, path)
                    .is_some_and(|selected| is_below(folded.store, selected.obj, folded.obj));
                let state = self.tree_state_mut(path);
                if !state.collapsed.remove(&node) {
                    state.collapsed.insert(node);
                    if hides {
                        self.leave_field(store);
                        self.select_node(path, Some(node));
                    }
                }
                self.layout_key = None;
            }
            _ => {}
        }
    }

    /// The place of an object of the class `class` added to the tree of `path`: the first that
    /// accepts it among the end of what the node selected shows, just after this node, then just
    /// after each of those that hold it; the end of the content without selection.
    fn place_for(&self, store: &Store, path: &ContentPath, class: ClassId) -> Option<Destination> {
        let (held, holder, _) = self.content_holder(store, path)?;
        let end = |parent: ObjectId, reference: RefId| {
            let rank = held.children(parent, reference).len();
            accepts(held, parent, reference, class).then_some((parent, reference, rank))
        };
        let Some(node) = self.selected_node(store, path) else {
            return end(holder, path.reference());
        };
        let inside = &self.tree_children[held.class_of(node.obj).index()];
        (inside.iter())
            .find_map(|&reference| end(node.obj, reference))
            .or_else(|| {
                let nodes = self.nodes_to(held, holder, path.reference(), node.obj);
                (nodes.iter().rev()).find_map(|&obj| after(held, obj, class))
            })
    }

    /// Where « Entrer » moves the node selected of the tree of `path`: to the end of the previous
    /// one of its list, or of the last child of this one, and so on.
    fn entered(&self, store: &Store, path: &ContentPath) -> Option<Destination> {
        let node = self.selected_node(store, path)?;
        let (held, class) = (node.store, node.store.class_of(node.obj));
        let (parent, reference, rank) = held.rank_of(node.obj)?;
        let mut into = held.children(parent, reference)[rank.checked_sub(1)?];
        loop {
            let references = &self.tree_children[held.class_of(into).index()];
            let found = (references.iter()).find(|&&r| accepts(held, into, r, class));
            if let Some(&reference) = found {
                return Some((into, reference, held.children(into, reference).len()));
            }
            into = self.node_children(held, into).next_back()?;
        }
    }

    /// Where « Sortir » moves the node selected of the tree of `path`: just after the nearest of
    /// those that hold it whose list accepts it.
    fn left(&self, store: &Store, path: &ContentPath) -> Option<Destination> {
        let node = self.selected_node(store, path)?;
        let class = node.store.class_of(node.obj);
        let nodes = self.nodes_to(node.store, node.holder, path.reference(), node.obj);
        (nodes[..nodes.len() - 1].iter().rev()).find_map(|&obj| after(node.store, obj, class))
    }

    /// The reference of `into` that receives the object `obj` of the same store, if one does. Its own
    /// list, if it has no order, has no other place for it.
    fn receiver(&self, store: &Store, into: ObjectId, obj: ObjectId) -> Option<RefId> {
        let references = &self.tree_children[store.class_of(into).index()];
        (references.iter().copied()).find(|&r| {
            store.can_move_to(obj, into, r)
                && (store.container(obj) != Some((into, r))
                    || store.model().reference(r).is_ordered())
        })
    }

    /// What becomes of the node `node` of the tree of `path`, dropped at `to`.
    fn landing(
        &self,
        store: &Store,
        path: &ContentPath,
        node: &NodeAt<'_>,
        to: DropPlace,
    ) -> Landing {
        let (held, obj) = (node.store, node.obj);
        let (DropPlace::Before(key) | DropPlace::After(key) | DropPlace::Into(key)) = to;
        let Some(target) = self.node_at(store, path, key).map(|target| target.obj) else {
            return Landing::Refused;
        };
        let destination = match to {
            DropPlace::Into(_) => self
                .receiver(held, target, obj)
                .map(|reference| (target, reference, held.children(target, reference).len())),
            DropPlace::Before(_) => held.rank_of(target),
            DropPlace::After(_) => held.rank_of(target).map(|(p, r, rank)| (p, r, rank + 1)),
        };
        let (Some((parent, reference, rank)), Some((from, held_in, current))) =
            (destination, held.rank_of(obj))
        else {
            return Landing::Refused;
        };
        if !held.can_move_to(obj, parent, reference) {
            return Landing::Refused;
        }
        if (parent, reference) != (from, held_in) {
            return Landing::Moves((parent, reference, rank));
        }
        // In its own list, the rank is counted without the node.
        let rank = if rank > current { rank - 1 } else { rank };
        if rank == current {
            Landing::Stays
        } else if held.model().reference(reference).is_ordered() {
            Landing::Moves((parent, reference, rank))
        } else {
            Landing::Refused
        }
    }

    /// `true` if the node selected of the tree of `path` can be removed: there is one, and the
    /// objects of its list are deleted one by one.
    fn can_remove(&self, store: &Store, path: &ContentPath) -> bool {
        (self.selected_node(store, path))
            .is_some_and(|node| !self.kept_lists.holds(node.store, node.obj))
    }

    /// `true` if the node selected of the tree of `path` can move one place up (`up`) or down.
    fn can_move(&self, store: &Store, path: &ContentPath, up: bool) -> bool {
        let Some(node) = self.selected_node(store, path) else {
            return false;
        };
        node.store
            .rank_of(node.obj)
            .is_some_and(|(parent, reference, rank)| {
                let shape = store.model().reference(reference);
                let count = node.store.children(parent, reference).len();
                shape.is_many()
                    && shape.is_ordered()
                    && if up { rank > 0 } else { rank + 1 < count }
            })
    }

    /// Moves the node `object` of the tree of `path` to the rank `rank` of the reference
    /// `reference` of `parent` (`None`: the object shown), and shows it.
    fn move_node(
        &mut self,
        store: &Store,
        path: &ContentPath,
        object: ContentId,
        (parent, reference, rank): (Option<ContentId>, RefId, usize),
    ) {
        self.edit_content(path.root(), Some(object), store, |draft, obj| {
            in_draft(draft, parent)
                .is_some_and(|parent| draft.move_to(obj, parent, reference, rank))
        });
        self.show_node(store, path, object, false);
    }

    /// Applies `action` to the working copy of the tree of `path`. The text being typed was read.
    pub(super) fn change_tree(&mut self, path: &ContentPath, action: &TreeAction, store: &Store) {
        let root = path.root();
        let Some((held, holder, id)) = self.content_holder(store, path) else {
            return;
        };
        // The object shown is the holder of its draft.
        let shown_holder = path.references().len() == 1;
        let container = |obj: ObjectId| (obj != holder || !shown_holder).then(|| id(obj));
        match *action {
            TreeAction::Select { .. } | TreeAction::Toggle(_) => {}
            TreeAction::Add(class) => {
                let Some((parent, reference, rank)) = self.place_for(store, path, class) else {
                    return;
                };
                let parent = container(parent);
                let mut created = None;
                self.edit_content(root, parent, store, |draft, parent| {
                    created = add(draft, parent, reference, class, rank);
                    created.is_some()
                });
                if let Some(created) = created.map(ContentId::Draft) {
                    self.select_node(path, Some(created));
                    self.show_node(store, path, created, true);
                }
            }
            TreeAction::Remove => {
                let Some(node) = self.selected_node(store, path) else {
                    return;
                };
                let Some((parent, reference, rank)) = held.rank_of(node.obj) else {
                    return;
                };
                let siblings = held.children(parent, reference);
                let next = (siblings.get(rank + 1).copied())
                    .or_else(|| rank.checked_sub(1).map(|rank| siblings[rank]))
                    .or((parent != holder).then_some(parent))
                    .map(|obj| self.node_key(root, id(obj)));
                let object = node.object;
                self.edit_content(root, Some(object), store, Draft::remove);
                self.select_node(path, next);
            }
            TreeAction::Move { up } => {
                let Some(object) = self.selected_node(store, path).map(|node| node.object) else {
                    return;
                };
                self.edit_content(root, Some(object), store, |draft, obj| {
                    draft.move_by(obj, up)
                });
                self.show_node(store, path, object, false);
            }
            TreeAction::Enter | TreeAction::Leave => {
                let destination = match action {
                    TreeAction::Enter => self.entered(store, path),
                    _ => self.left(store, path),
                };
                let object = self.selected_node(store, path).map(|node| node.object);
                let (Some((parent, reference, rank)), Some(object)) = (destination, object) else {
                    return;
                };
                let place = (container(parent), reference, rank);
                self.move_node(store, path, object, place);
            }
            TreeAction::Drop { node: key, to } => {
                let Some(node) = self.node_at(store, path, key) else {
                    return;
                };
                let Landing::Moves((parent, reference, rank)) =
                    self.landing(store, path, &node, to)
                else {
                    return;
                };
                let (object, place) = (node.object, (container(parent), reference, rank));
                self.select_node(path, Some(key));
                self.move_node(store, path, object, place);
            }
            TreeAction::Fill => {
                let lines = self.tree_lines(path);
                let Some((fill, missing)) = lines.and_then(|lines| lines.fill.clone()) else {
                    return;
                };
                let Some((parent, reference, rank)) = self.place_for(store, path, fill.class)
                else {
                    return;
                };
                // Read again: a field just left may have one of them now.
                let used = self.names_used(held, holder, path.reference(), &fill);
                let names: Vec<String> = (missing.into_iter())
                    .filter(|name| !used.contains(name.as_str()))
                    .collect();
                let parent = container(parent);
                let view = self.id.clone();
                let mut first = None;
                self.edit_content(root, parent, store, |draft, parent| {
                    for (index, name) in names.iter().enumerate() {
                        let rank = rank + index;
                        let Some(obj) = add(draft, parent, reference, fill.class, rank) else {
                            break;
                        };
                        if let Err(error) = draft.set(obj, fill.attribute, Value::Str(name)) {
                            tracing::warn!(view = %view, %error, "a missing object has no value");
                        }
                        first.get_or_insert(obj);
                    }
                    first.is_some()
                });
                if let Some(first) = first {
                    self.show_node(store, path, ContentId::Draft(first), false);
                }
            }
        }
    }

    /// The values of the attribute of `fill` that the objects of its class have in the tree of the
    /// reference `reference` of `holder`.
    fn names_used<'a>(
        &self,
        store: &'a Store,
        holder: ObjectId,
        reference: RefId,
        fill: &TreeFill,
    ) -> HashSet<&'a str> {
        (self.every_node(store, holder, reference).into_iter())
            .filter(|&obj| {
                store
                    .model()
                    .is_subclass_of(store.class_of(obj), fill.class)
            })
            .filter_map(|obj| match store.get(obj, fill.attribute) {
                Value::Str(name) => Some(name),
                _ => None,
            })
            .collect()
    }

    /// The answers of a single name of the chooser of `fill` that no object of the tree of `path`
    /// has, in the order of the chooser; none without the object where its tree begins.
    fn missing(
        &self,
        store: &Store,
        (path, place): (&ContentPath, Place),
        fill: &TreeFill,
        context: &TypingContext<'_>,
    ) -> Option<Vec<String>> {
        let (held, holder, _) = self.content_holder(store, path)?;
        let source = self.read(store).source_from(place, &fill.source)?;
        let walker = Walker::new(
            context.app,
            store,
            context.choosers,
            fill.chooser,
            context.validation,
        );
        let used = self.names_used(held, holder, path.reference(), fill);
        let mut names: Vec<String> = Vec::new();
        for name in walker.names(source) {
            if !used.contains(name) && !names.iter().any(|other| other == name) {
                names.push(name.to_owned());
            }
        }
        Some(names)
    }

    /// Computes the nodes of `trees`, with the marks of the drafts just computed.
    pub(super) fn compute_trees(
        &mut self,
        store: &Store,
        trees: Vec<TreeShown>,
        marks: &HashMap<(RefId, ObjectId), Severity>,
        context: &TypingContext<'_>,
    ) {
        // What Cancel or the document gave back may have put the node selected under a folded one.
        for TreeShown { path, .. } in &trees {
            if let Some(selected) = self.tree_state(path).and_then(|tree| tree.selected) {
                self.unfold_to(store, path, selected);
            }
        }
        self.tree_lines = (trees.into_iter())
            .filter_map(|tree| self.lines_of_tree(store, tree, marks, context))
            .collect();
    }

    fn lines_of_tree(
        &self,
        store: &Store,
        tree: TreeShown,
        marks: &HashMap<(RefId, ObjectId), Severity>,
        context: &TypingContext<'_>,
    ) -> Option<TreeLines> {
        let (path, validation) = (tree.path, context.validation);
        let root = path.root();
        let (held, holder, id) = self.content_holder(store, &path)?;
        let originals = self.draft(root).map(Draft::originals).unwrap_or_default();
        let collapsed = self.tree_state(&path).map(|tree| &tree.collapsed);
        let mark = |object: ContentId| match object {
            ContentId::Document(obj) => validation.mark(obj),
            ContentId::Draft(obj) => marks.get(&(root, obj)).copied(),
        };
        let faulty = |object: ContentId| match object {
            ContentId::Document(obj) => !validation.of(obj).is_empty(),
            ContentId::Draft(obj) => self.draft_problems.contains_key(&(root, obj)),
        };
        let heads = held.children(holder, path.reference());
        let mut stack: Vec<(ObjectId, u32)> = heads.iter().rev().map(|&obj| (obj, 0)).collect();
        if tree.hidden {
            stack.clear();
        }
        let mut nodes = Vec::new();
        while let Some((obj, depth)) = stack.pop() {
            let object = id(obj);
            let key = (originals.get(&obj)).map_or(object, |&obj| ContentId::Document(obj));
            let expandable = self.node_children(held, obj).next().is_some();
            let expanded = expandable && !collapsed.is_some_and(|keys| keys.contains(&key));
            if expanded {
                // Pushed in reverse, so that the first child is the next one taken.
                let children = self.node_children(held, obj).rev();
                stack.extend(children.map(|child| (child, depth + 1)));
            }
            nodes.push(TreeNode {
                object,
                key,
                depth,
                expandable,
                expanded,
                marked: mark(object),
            });
        }
        let faulty = (heads.iter())
            .filter(|&&head| mark(id(head)).is_some())
            .flat_map(|&head| held.descendants(head))
            .map(id)
            .filter(|&object| faulty(object))
            .collect();
        let fill = (tree.fill.filter(|_| !tree.hidden)).map(|fill| {
            let missing = self.missing(store, (&path, tree.place), &fill, context);
            (fill, missing.unwrap_or_default())
        });
        Some(TreeLines {
            path,
            nodes,
            faulty,
            fill,
        })
    }

    /// The most severe problem of each object of the drafts and of what it holds; those without
    /// any problem are absent.
    pub(super) fn draft_marks(&self) -> HashMap<(RefId, ObjectId), Severity> {
        let mut marks: HashMap<(RefId, ObjectId), Severity> = HashMap::new();
        for (&(field, obj), problems) in &self.draft_problems {
            let own = most_severe(problems.iter().map(|p| p.severity));
            let (Some(draft), Some(own)) = (self.draft(field), own) else {
                continue;
            };
            for obj in crate::tree::ancestors(draft.store(), obj) {
                let mark = marks.entry((field, obj)).or_insert(own);
                *mark = most_severe([*mark, own].into_iter()).unwrap_or(own);
            }
        }
        marks
    }

    /// Before the cells are placed: a node that no longer exists is no longer selected, and the
    /// tables of the form of a node that moved to another list, whose paths changed, are
    /// forgotten.
    pub(super) fn follow_nodes(&mut self, store: &Store) {
        let paths: Vec<ContentPath> = self.trees.iter().map(|tree| tree.path.clone()).collect();
        for path in paths {
            let Some(before) = self.tree_state(&path).map(|tree| tree.shown.clone()) else {
                continue;
            };
            let shown = self.selected_node(store, &path).map(|node| node.path);
            if before.is_some() && shown != before {
                self.forget_under(&path);
            }
            let tree = self.tree_state_mut(&path);
            if shown.is_none() {
                tree.selected = None;
            }
            tree.shown = shown;
        }
    }

    /// Selects, in each table that shows the form of its row and in each tree of the form placed,
    /// the row or the node that shows `obj`, an object of the document received, or that holds it:
    /// `true` if one of them was not selected.
    pub(super) fn select_received(&mut self, store: &Store, obj: ObjectId) -> bool {
        let form = self.read(store);
        let (Some(grid), Some(layout)) = (form.form, form.layout) else {
            return false;
        };
        let found: Vec<(ContentPath, bool)> = (form.cells_shown(grid, layout).iter())
            .filter_map(|shown| shown.content())
            .filter(|(_, cell)| cell.is_tree() || cell.has_row_form())
            .map(|(path, cell)| (path, cell.is_tree()))
            .collect();
        for (path, tree) in found {
            if !tree {
                if self.select_row_received(store, &path, obj) {
                    return true;
                }
                continue;
            }
            let object = self.translate(path.root(), ContentId::Document(obj));
            let node = self
                .row_object(store, self.object, path.root(), object)
                .zip(self.content_holder(store, &path))
                .and_then(|((held, obj), (_, holder, id))| {
                    let nodes = self.nodes_to(held, holder, path.reference(), obj);
                    nodes.last().map(|&node| id(node))
                });
            let Some(node) = node else { continue };
            let key = self.node_key(path.root(), node);
            if self.tree_state(&path).and_then(|tree| tree.selected) != Some(key) {
                self.select_node(&path, Some(key));
                self.show_node(store, &path, node, false);
                return true;
            }
        }
        false
    }

    /// The contents went back to the document: the nodes that only their drafts had are
    /// forgotten.
    pub(super) fn reset_trees(&mut self, of: impl Fn(RefId) -> bool) {
        let added = |key: &ContentId| matches!(key, ContentId::Draft(_));
        for tree in (self.trees.iter_mut()).filter(|tree| of(tree.path.root())) {
            tree.collapsed.retain(|key| !added(key));
            tree.selected.take_if(|key| added(key));
        }
    }

    /// The states of the trees by places, before Apply replaces their objects; given to
    /// [`FormView::restore_tree`] after it.
    pub(super) fn tree_places(&self, store: &Store) -> Vec<TreePlaces> {
        (self.trees.iter())
            .filter_map(|tree| {
                let (held, holder, _) = self.content_holder(store, &tree.path)?;
                let ranks = |&key: &ContentId| {
                    let node = self.node_at(store, &tree.path, key)?;
                    let nodes = self.nodes_to(held, holder, tree.path.reference(), node.obj);
                    let heads = held.children(holder, tree.path.reference());
                    let mut ranks = vec![heads.iter().position(|&obj| obj == nodes[0])?];
                    for pair in nodes.windows(2) {
                        let mut children = self.node_children(held, pair[0]);
                        ranks.push(children.position(|obj| obj == pair[1])?);
                    }
                    Some(ranks)
                };
                Some(TreePlaces {
                    path: tree.path.clone(),
                    collapsed: tree.collapsed.iter().filter_map(ranks).collect(),
                    selected: tree.selected.as_ref().and_then(ranks),
                })
            })
            .collect()
    }

    /// The state of a tree, at the same places after Apply.
    pub(super) fn restore_tree(&mut self, store: &Store, tree: &TreePlaces) {
        let Some((held, holder, id)) = self.content_holder(store, &tree.path) else {
            return;
        };
        let key = |ranks: &Vec<usize>| {
            let (&first, rest) = ranks.split_first()?;
            let head = *held.children(holder, tree.path.reference()).get(first)?;
            (rest.iter())
                .try_fold(head, |obj, &rank| self.node_children(held, obj).nth(rank))
                .map(id)
        };
        let collapsed = tree.collapsed.iter().filter_map(key).collect();
        let selected = tree.selected.as_ref().and_then(key);
        let state = self.tree_state_mut(&tree.path);
        (state.collapsed, state.selected) = (collapsed, selected);
    }
}

/// The place just after `obj` in its list, if this list accepts an object of the class `class`.
fn after(store: &Store, obj: ObjectId, class: ClassId) -> Option<Destination> {
    let (parent, reference, rank) = store.rank_of(obj)?;
    accepts(store, parent, reference, class).then_some((parent, reference, rank + 1))
}

/// Creates an object of the class `class` at the rank `rank` of the reference `reference` of
/// `parent`.
fn add(
    draft: &mut Draft,
    parent: ObjectId,
    reference: RefId,
    class: ClassId,
    rank: usize,
) -> Option<ObjectId> {
    let created = draft.create(parent, reference, class)?;
    draft.move_to(created, parent, reference, rank);
    Some(created)
}

/// A tree of a content, as the interface draws it.
pub struct ContentTree<'a> {
    form: FormRef<'a>,
    path: ContentPath,
    nodes: &'a [TreeNode],
    icons: Option<RowIcons<'a>>,
    selected: Option<ContentId>,
}

/// An arrow pressed in a tree of a content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeArrow {
    Up,
    Down,
    /// Folds the node selected, or selects the one that holds it.
    Left,
    /// Unfolds the node selected, or selects the first one under it.
    Right,
}

/// The buttons of a tree of a content. An intent `None`: the button is disabled.
#[derive(Debug)]
pub struct TreeButtons<'a> {
    /// One entry per class that has a place, with its label; a disabled one if there is none.
    pub add: Vec<AddButton<'a>>,
    /// Disabled too for a node of a list whose objects are not deleted one by one.
    pub remove: Option<Intent>,
    /// Moves the node selected up, then down.
    pub moves: [Option<Intent>; 2],
    /// Moves the node selected into the previous one, then out of the one that holds it.
    pub nest: [Option<Intent>; 2],
    /// The button that adds the missing objects, if the tree has one: its text and its intent.
    pub fill: Option<(&'a str, Option<Intent>)>,
    /// The button that writes the default menu bar, above that of the window only.
    pub menu_bar: Option<MenuBarButton>,
}

/// The button that writes the default menu bar; disabled without intent.
#[derive(Debug)]
pub struct MenuBarButton {
    pub intent: Option<Intent>,
}

/// What a tree of a content shows under its nodes.
pub enum TreeDetail<'a> {
    /// No node is selected: a text that invites to select one.
    Invite(String),
    /// The node, or the row, selected.
    Object {
        object: ContentId,
        /// Stable when the content is copied (see [`super::RowLine::key`]).
        key: ContentId,
        /// The label of its class, beside a table that accepts several.
        title: Option<&'a str>,
        /// Its form, whose cells are placed by [`super::FormLayout::object`].
        form: Box<FormRef<'a>>,
    },
}

impl ContentTree<'_> {
    /// The number of nodes shown.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The node of the row `row`, its label and its icon computed now from the working copy.
    pub fn node(&mut self, row: usize) -> Option<NodeView> {
        let node = self.nodes.get(row)?;
        let owner = Owner::Row {
            field: self.path.root(),
            object: node.object,
        };
        let names = self.form.view.names.as_ref();
        let label = (self.form.owned(owner).target().zip(names))
            .map(|((store, obj), names)| names.labels.label(store, obj));
        Some(NodeView {
            depth: node.depth,
            expandable: node.expandable,
            expanded: node.expanded,
            icon: (self.icons.as_mut()).and_then(|icons| icons.icon_of(node.object, node.key)),
            marked: node.marked,
            label: label.unwrap_or_default(),
            selected: self.selected == Some(node.key),
        })
    }

    /// The row of the node selected.
    pub fn selected_row(&self) -> Option<usize> {
        self.row_of(self.selected?)
    }

    /// The row of the node of key `key`, if it is visible.
    pub fn row_of(&self, key: ContentId) -> Option<usize> {
        self.nodes.iter().position(|node| node.key == key)
    }

    /// `true` if the nodes can be moved: not in a source in read-only mode.
    pub fn movable(&self) -> bool {
        self.form.content_editable()
    }

    /// The key of the node of the row `row`, by which the interface names the node held.
    pub fn key(&self, row: usize) -> Option<ContentId> {
        self.nodes.get(row).map(|node| node.key)
    }

    /// The place that the pointer designates for the node of key `held`: what shows it, and the
    /// intent of a drop there. `None`: no place, nothing is shown and a drop does nothing.
    pub fn drop_place(&self, held: ContentId, at: TreePointer) -> Option<(DropMark, Intent)> {
        if !self.movable() {
            return None;
        }
        let (view, store) = (self.form.view, self.form.store);
        let dragged = view.node_at(store, &self.path, held)?;
        let node = self.nodes.get(at.row)?;
        let landing = |to| view.landing(store, &self.path, &dragged, to);
        let place = |mark, to| {
            let drop = TreeAction::Drop { node: held, to };
            matches!(landing(to), Landing::Moves(_)).then(|| (mark, self.intent(drop)))
        };

        let target = view.node_at(store, &self.path, node.key)?;
        let receives = (view.receiver(target.store, target.obj, dragged.obj)).is_some();
        let (top, bottom) = if receives { (0.25, 0.75) } else { (0.5, 0.5) };
        let line = |below, depth| DropMark::Line { below, depth };
        if at.height < top {
            return place(line(false, node.depth), DropPlace::Before(node.key));
        }
        if at.height < bottom {
            return place(DropMark::Frame, DropPlace::Into(node.key));
        }
        let next = self.nodes.get(at.row + 1);
        if let Some(child) = next.filter(|next| next.depth > node.depth) {
            return place(line(true, child.depth), DropPlace::Before(child.key));
        }

        // The node and those that hold it whose last visible row is this one, from the deepest:
        // one place per level, all at the same height.
        let highest = next.map_or(0, |next| next.depth);
        let mut ends = vec![node];
        for above in self.nodes[..at.row].iter().rev() {
            let depth = ends[ends.len() - 1].depth;
            if depth == highest {
                break;
            }
            if above.depth < depth {
                ends.push(above);
            }
        }
        // The level of the pointer, or the nearest one that suits the node: towards the root
        // first. The current place of the node stops the search: a small move keeps it there.
        let level = (ends.iter().position(|end| end.depth <= at.depth)).unwrap_or(ends.len() - 1);
        for end in ends[level..].iter().chain(ends[..level].iter().rev()) {
            let to = DropPlace::After(end.key);
            match landing(to) {
                Landing::Refused => {}
                Landing::Stays => return None,
                Landing::Moves(_) => return place(line(true, end.depth), to),
            }
        }
        None
    }

    fn intent(&self, action: TreeAction) -> Intent {
        self.form.tree_intent(&self.path, action)
    }

    fn select(&self, row: usize, reveal: bool) -> Option<Intent> {
        let node = self.nodes.get(row)?.key;
        Some(self.intent(TreeAction::Select { node, reveal }))
    }

    /// The intent of a click on the row `row`.
    pub fn select_intent(&self, row: usize) -> Option<Intent> {
        self.select(row, false)
    }

    /// The intent of a click on the triangle of the row `row`, or of a double click on it; `None`
    /// for a node without children.
    pub fn toggle_intent(&self, row: usize) -> Option<Intent> {
        let node = self.nodes.get(row).filter(|node| node.expandable)?;
        Some(self.intent(TreeAction::Toggle(node.key)))
    }

    /// The intent of an arrow; `None` if it does nothing.
    pub fn arrow_intent(&self, arrow: TreeArrow) -> Option<Intent> {
        let Some(row) = self.selected_row() else {
            // As in a tree of the window: the first move selects the first row.
            let vertical = matches!(arrow, TreeArrow::Up | TreeArrow::Down);
            return vertical.then(|| self.select(0, true)).flatten();
        };
        let node = &self.nodes[row];
        match arrow {
            TreeArrow::Up => self.select(row.checked_sub(1)?, true),
            TreeArrow::Down => self.select(row + 1, true),
            TreeArrow::Left if node.expanded => self.toggle_intent(row),
            TreeArrow::Left => {
                let above = self.nodes[..row].iter();
                self.select(
                    above
                        .rev()
                        .position(|n| n.depth < node.depth)
                        .map(|n| row - 1 - n)?,
                    true,
                )
            }
            TreeArrow::Right if !node.expandable => None,
            TreeArrow::Right if node.expanded => self.select(row + 1, true),
            TreeArrow::Right => self.toggle_intent(row),
        }
    }

    /// The row to show, once per number: that of an object added, moved or received, or reached by
    /// an arrow.
    pub fn revealed(&self) -> Option<RevealedRow> {
        let reveal = (self.form.view.revealed_node.as_ref()).filter(|r| r.path == self.path)?;
        Some(RevealedRow {
            count: reveal.count,
            row: self.row_of(reveal.row),
            added: reveal.added,
        })
    }
}

impl<'a> FormRef<'a> {
    fn tree_intent(&self, path: &ContentPath, action: TreeAction) -> Intent {
        self.intent(FormIntent::Tree {
            path: path.clone(),
            action,
        })
    }

    /// The nodes of `cell`, a content shown in a tree; empty without object.
    pub fn content_tree(&self, cell: &ContentCell) -> ContentTree<'a> {
        let path = self.content_path(cell);
        let lines = self.object.and_then(|_| self.view.tree_lines(&path));
        ContentTree {
            form: *self,
            nodes: lines.map_or(&[], |lines| &lines.nodes),
            icons: self.icons_of(path.root()),
            selected: self.view.tree_state(&path).and_then(|tree| tree.selected),
            path,
        }
    }

    /// The buttons of the tree of `cell`: all disabled in a source in read-only mode; `None`
    /// without object.
    pub fn tree_buttons(&self, cell: &'a ContentCell) -> Option<TreeButtons<'a>> {
        self.object?;
        let (view, store, path) = (self.view, self.store, self.content_path(cell));
        let editable = self.content_editable();
        let intent = |action: TreeAction, active: bool| {
            (editable && active).then(|| self.tree_intent(&path, action))
        };
        let classes = (view.tree_classes.iter())
            .find(|(reference, _)| *reference == path.reference())
            .map_or(&[][..], |(_, classes)| classes);
        let placed: Vec<&(ClassId, String)> = (classes.iter())
            .filter(|(class, _)| view.place_for(store, &path, *class).is_some())
            .collect();
        let head = cell.tree_head()?;
        let menu_bar = head.menu_bar.then(|| {
            // A bar of the working copy counts among its changes.
            let active = editable && !self.modified() && menu_bar_copy::applies(store);
            MenuBarButton {
                intent: active.then_some(Intent::WriteMenuBar),
            }
        });
        let fill = head.fill.as_ref().map(|fill| {
            let lines = view.tree_lines(&path).and_then(|lines| lines.fill.as_ref());
            let lacks = lines.is_some_and(|(_, missing)| !missing.is_empty())
                && view.place_for(store, &path, fill.class).is_some();
            (fill.label.as_str(), intent(TreeAction::Fill, lacks))
        });
        let mut add: Vec<AddButton<'a>> = (placed.iter())
            .map(|(class, label)| AddButton {
                class: (placed.len() > 1).then_some(label.as_str()),
                intent: intent(TreeAction::Add(*class), true),
            })
            .collect();
        if add.is_empty() {
            add.push(AddButton {
                class: None,
                intent: None,
            });
        }
        Some(TreeButtons {
            add,
            remove: intent(TreeAction::Remove, view.can_remove(store, &path)),
            moves: [true, false]
                .map(|up| intent(TreeAction::Move { up }, view.can_move(store, &path, up))),
            nest: [
                intent(TreeAction::Enter, view.entered(store, &path).is_some()),
                intent(TreeAction::Leave, view.left(store, &path).is_some()),
            ],
            fill,
            menu_bar,
        })
    }

    /// The form of the node selected of the tree of `cell`, or a text that invites to select one;
    /// `None` for a tree without form ([`ContentCell::has_node_form`]), or empty.
    pub fn tree_detail(&self, cell: &ContentCell) -> Option<TreeDetail<'a>> {
        let place = cell.grid_for().filter(|_| cell.is_tree())?;
        let path = self.content_path(cell);
        self.object?;
        if self.view.tree_lines(&path)?.nodes.is_empty() {
            return None;
        }
        let Some(node) = self.view.selected_node(self.store, &path) else {
            let (catalog, language) = self.texts?;
            return Some(TreeDetail::Invite(
                catalog.text(language, &Message::SelectNode),
            ));
        };
        let class = node.store.class_of(node.obj);
        Some(self.object_under(path.root(), node.object, class, place, None))
    }

    /// The form `place` of the object `object` of the content `root`, of class `class`, and its
    /// title: beside the tree or the table where it is selected.
    pub(super) fn object_under(
        &self,
        root: RefId,
        object: ContentId,
        class: ClassId,
        place: GridFor,
        title: Option<&'a str>,
    ) -> TreeDetail<'a> {
        let form = FormRef {
            form: self.view.object_grid(class, place),
            layout: None,
            ..self.owned(Owner::Row {
                field: root,
                object,
            })
        };
        TreeDetail::Object {
            object,
            key: self.view.node_key(root, object),
            title,
            form: Box::new(form),
        }
    }

    /// The object whose form the cell `cell`, of path `path`, shows, for the object at `place`:
    /// that of the single reference, the row selected of a table that shows its form, or the node
    /// selected of a tree; with the content that holds it.
    pub(super) fn object_in(
        &self,
        cell: &ContentCell,
        path: &ContentPath,
        place: Option<Place>,
    ) -> Option<(Place, ContentPath)> {
        let place = place?;
        if cell.is_form() {
            return Some((self.step(place, cell.reference())?, path.clone()));
        }
        if cell.has_row_form() {
            // The state is that of the table of this object, not of the same one in the form of
            // another object.
            let (held, obj, row) = self.view.selected_row_object(self.store, path)?;
            let holds = match path.references() {
                // Its copy has another holder than the object of the document.
                [_] => self.is_shown(place),
                _ => held.container(obj) == Some((self.at(place).1, cell.reference())),
            };
            return holds.then(|| (place_of(path.root(), row), path.clone()));
        }
        if !cell.has_node_form() {
            return None;
        }
        let node = self.view.selected_node(self.store, path)?;
        // The state is that of the tree of the object shown, not of the same one in the form of
        // another object.
        let holds = match path.references() {
            [_] => self.is_shown(place),
            _ => place.content_id() == node.object.beside(node.holder),
        };
        holds.then(|| (place_of(path.root(), node.object), node.path))
    }
}

impl FormProblemSet<'_> {
    /// The problems about the content of `cell` as a whole: they go on its tree.
    pub fn tree(&self, cell: &ContentCell) -> Option<CellProblems> {
        self.matching(|p| p.is_about(Feature::Reference(cell.reference())))
    }
}
