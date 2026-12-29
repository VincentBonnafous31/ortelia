//! The filter of a tree view: the objects whose label holds every word typed, with the nodes
//! above them, and what they contain.
//!
//! While a filter is active, the tree is folded and unfolded in a set of the filter,
//! [`Filter::unfolded`], which starts with the nodes above the objects found: the nodes that the
//! user unfolded before are left as they are, for when the filter is cleared.

use std::collections::HashSet;

use ortelia_model::store::{ObjectId, Store};

use super::{Node, TreeView};
use crate::fold::{FilterWords, fold};

/// An active filter: its text holds one word at least.
#[derive(Debug, Default)]
pub(super) struct Filter {
    /// The nodes unfolded while the filter is active.
    pub(super) unfolded: HashSet<Node>,
    /// The nodes of the whole tree, prepared at the first filter; `None` once the document or the
    /// language has changed.
    searched: Option<Vec<Searched>>,
    /// The objects found.
    found: HashSet<Node>,
    /// The nodes above the objects found, up to the start object; empty if none is found.
    pub(super) leading: HashSet<Node>,
}

/// A node, as the filter searches it.
#[derive(Debug)]
struct Searched {
    node: Node,
    /// The position of the node above; the start object, the first one, gives its own.
    above: usize,
    /// The folded label; empty for a node that is not searched: the start object, which would keep
    /// the whole tree, and the intermediate nodes, named alike under every object.
    label: String,
}

impl Filter {
    /// The filter of a tree rebuilt, which searches its new nodes at the next preparation.
    pub(super) fn carried(&self, image_of: impl Fn(&Node) -> Option<Node>) -> Filter {
        Filter {
            unfolded: self.unfolded.iter().filter_map(&image_of).collect(),
            leading: self.leading.iter().filter_map(&image_of).collect(),
            ..Filter::default()
        }
    }

    /// `true` if `node` is found, or leads to an object found.
    pub(super) fn keeps(&self, node: Node) -> bool {
        self.is_found(node) || self.leading.contains(&node)
    }

    /// `true` if `node` is found: everything below it is kept.
    pub(super) fn is_found(&self, node: Node) -> bool {
        self.found.contains(&node)
    }

    /// The labels have changed: prepared again by the next search.
    pub(super) fn forget_labels(&mut self) {
        self.searched = None;
    }

    pub(super) fn is_stale(&self) -> bool {
        self.searched.is_none()
    }

    /// Finds the objects whose label holds every word of `words`, among the nodes prepared.
    fn search(&mut self, words: &FilterWords) {
        let searched = self.searched.as_deref().unwrap_or_default();
        self.found = HashSet::new();
        self.leading = HashSet::new();
        for found in searched.iter().filter(|s| words.all_in(&s.label)) {
            self.found.insert(found.node);
            // Up to the start object, or to a node already reached from another object found.
            let mut above = found.above;
            while self.leading.insert(searched[above].node) {
                above = searched[above].above;
            }
        }
    }
}

impl TreeView {
    /// Changes the text of the filter: the rows follow at once. Never an event: an object hidden
    /// stays selected.
    pub(super) fn set_filter(&mut self, store: &Store, text: String) {
        if !self.has_filter {
            return;
        }
        let is_empty = FilterWords::new(&text).is_empty();
        self.filter_text = text;
        if is_empty {
            self.clear_filter(store);
        } else {
            self.filter.get_or_insert_with(Filter::default);
            self.search(store);
            self.unfold_leading();
        }
        self.compute_rows(store);
    }

    /// The nodes unfolded before the filter show again. The current row, if the filter showed it,
    /// stays shown, and the interface scrolls to it.
    fn clear_filter(&mut self, store: &Store) {
        let shown = self.cursor_row().map(|(_, row)| row.node);
        if self.filter.take().is_some()
            && let Some(cursor) = shown
        {
            self.unfold_above(store, cursor);
            self.selection.reveal_cursor();
        }
    }

    /// Unfolds the nodes that lead to the objects found, and them only.
    pub(super) fn unfold_leading(&mut self) {
        if let Some(filter) = &mut self.filter {
            filter.unfolded.clone_from(&filter.leading);
        }
    }

    /// Searches again after a change of the document or of the language: the nodes that did not lead
    /// to an object found unfold, the others stay as the user left them.
    pub(super) fn search_again(&mut self, store: &Store) {
        let Some(filter) = &mut self.filter else {
            return;
        };
        let known = std::mem::take(&mut filter.leading);
        self.search(store);
        if let Some(filter) = &mut self.filter {
            (filter.unfolded).extend(filter.leading.difference(&known).copied());
        }
    }

    fn search(&mut self, store: &Store) {
        let is_stale = self.filter.as_ref().is_some_and(Filter::is_stale);
        let searched = is_stale.then(|| self.searched_nodes(store));
        if let Some(filter) = &mut self.filter {
            filter.searched = searched.or_else(|| filter.searched.take());
            filter.search(&FilterWords::new(&self.filter_text));
        }
    }

    /// The nodes of the whole tree, folded or not, each after the node above it.
    fn searched_nodes(&self, store: &Store) -> Vec<Searched> {
        let mut searched = Vec::new();
        let start = self.start.filter(|&obj| store.is_alive(obj));
        let mut stack: Vec<(Node, usize)> = start
            .map(|obj| (Node::object(obj), 0))
            .into_iter()
            .collect();
        while let Some((node, above)) = stack.pop() {
            let position = searched.len();
            let is_searched = position > 0 && node.list.is_none();
            let label = is_searched.then(|| fold(&self.labels.text(store, node.obj)));
            searched.push(Searched {
                node,
                above,
                label: label.unwrap_or_default(),
            });
            stack.extend(self.children_of(store, node).map(|child| (child, position)));
        }
        searched
    }

    /// `true` if the filter keeps the object `obj`, under a folded node or not; always without
    /// filter.
    pub(super) fn is_kept(&self, store: &Store, obj: ObjectId) -> bool {
        let node = Node::object(obj);
        self.filter.as_ref().is_none_or(|filter| {
            filter.keeps(node) || self.nodes_above(store, node).any(|n| filter.is_found(n))
        })
    }

    /// The nodes unfolded, as the rows show them.
    pub(super) fn unfolded(&self) -> &HashSet<Node> {
        (self.filter.as_ref()).map_or(&self.expanded, |filter| &filter.unfolded)
    }

    pub(super) fn unfolded_mut(&mut self) -> &mut HashSet<Node> {
        (self.filter.as_mut()).map_or(&mut self.expanded, |filter| &mut filter.unfolded)
    }

    /// Unfolds `node`, for now and for when the filter is cleared. `true` if it was folded.
    pub(super) fn unfold_node(&mut self, node: Node) -> bool {
        let was_folded = self.expanded.insert(node);
        match &mut self.filter {
            Some(filter) => filter.unfolded.insert(node),
            None => was_folded,
        }
    }

    /// Unfolds the nodes above `node`, up to the start object, which the tree shows. `true` if one of
    /// them was folded.
    pub(super) fn unfold_above(&mut self, store: &Store, node: Node) -> bool {
        let start = self.start.map(Node::object);
        let mut unfolded = false;
        let mut above = self.parent_of(store, node);
        while let Some(node) = above {
            unfolded |= self.unfold_node(node);
            above = (self.parent_of(store, node)).filter(|_| Some(node) != start);
        }
        unfolded
    }
}
