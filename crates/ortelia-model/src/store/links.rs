//! The non-containment references of a store: their resolution, once every source is read, and
//! what the deletion of their targets makes of them.
//!
//! A child module of `store`, so it sees the private fields of [`Store`].

use std::collections::{HashMap, HashSet};

use super::{Link, LinkRef, ObjectId, Slot, Store, StoreError, check_class};
use crate::builder::{DataPath, PathSegment};
use crate::metamodel::{ClassId, RefId};
use crate::value::Value;

/// A non-containment reference left unresolved by [`Store::resolve_links`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedLink {
    /// The object that holds the reference.
    pub obj: ObjectId,
    pub reference: RefId,
    /// The position of the identifier in a list; 0 for a single reference.
    pub position: usize,
    /// The identifier read, which no object, or several, carry. A value of the data: never in
    /// the log.
    pub identifier: String,
    pub kind: UnresolvedKind,
}

/// Why an identifier was not resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnresolvedKind {
    /// No object of the target class, or of its subclasses, has this identifier.
    NotFound,
    /// Several objects have it.
    Ambiguous,
}

/// The non-containment references that designate objects about to be deleted, found by
/// [`Store::referrers`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Referrers {
    /// The objects that the deletion removes, their descendants included, that a reference can
    /// designate: the targets to take away from the references found
    /// ([`Edit::delete_many_clearing`](crate::document::Edit::delete_many_clearing)). Empty when
    /// nothing is looked for: a model without non-containment references, or no object to
    /// delete that one can designate.
    pub targets: HashSet<ObjectId>,
    /// Each reference, once, that designates at least one object of `targets`, held by an
    /// object that the deletion does not remove: in the order of the document (a depth-first
    /// walk from the root), then in the order of the references of its class.
    pub found: Vec<(ObjectId, RefId)>,
}

/// The objects that carry an identifier, for one target class.
#[derive(Clone, Copy)]
enum Candidates {
    One(ObjectId),
    Several,
}

impl Store {
    /// Resolves every unresolved non-containment reference: its identifier is looked for among
    /// the living objects of its target class and of the subclasses, by their identifier
    /// attribute. An identifier carried by a single object becomes a link to it; the others
    /// stay unresolved, and are returned, in the order of the objects.
    ///
    /// Does nothing for a model without non-containment references.
    pub(crate) fn resolve_links(&mut self) -> Vec<UnresolvedLink> {
        if !self.model.has_links() {
            return Vec::new();
        }
        let index = self.identifier_index();
        let mut unresolved = Vec::new();
        // The changes are collected first, then applied: the identifiers are read from the
        // arena while the slots would change.
        let mut singles: Vec<(ObjectId, usize, ObjectId)> = Vec::new();
        let mut in_lists: Vec<(u32, usize, ObjectId)> = Vec::new();
        for (obj, reference, slot_index) in self.link_slots() {
            let target_class = self.model.reference(reference).target();
            let mut resolve = |text, position| {
                let identifier: &str = self.strings.get(text);
                match index.get(&(target_class, identifier)) {
                    Some(Candidates::One(target)) => Some(*target),
                    found => {
                        unresolved.push(UnresolvedLink {
                            obj,
                            reference,
                            position,
                            identifier: identifier.to_owned(),
                            kind: match found {
                                Some(_) => UnresolvedKind::Ambiguous,
                                None => UnresolvedKind::NotFound,
                            },
                        });
                        None
                    }
                }
            };
            match self.entry(obj).slots[slot_index] {
                Slot::Unresolved(text) => {
                    if let Some(target) = resolve(text, 0) {
                        singles.push((obj, slot_index, target));
                    }
                }
                Slot::Links(Some(list)) => {
                    for (position, link) in self.link_lists[list as usize].iter().enumerate() {
                        if let Link::Unresolved(text) = *link
                            && let Some(target) = resolve(text, position)
                        {
                            in_lists.push((list, position, target));
                        }
                    }
                }
                _ => {}
            }
        }
        for (obj, slot_index, target) in singles {
            self.entry_mut(obj).slots[slot_index] = Slot::Link(target);
        }
        for (list, position, target) in in_lists {
            self.link_lists[list as usize][position] = Link::Object(target);
        }
        unresolved
    }

    /// For each class that a non-containment reference targets, the objects that carry each
    /// identifier: the living objects of the class and of its subclasses.
    fn identifier_index(&self) -> HashMap<(ClassId, &str), Candidates> {
        let model = &self.model;
        let mut targets: Vec<ClassId> = model
            .classes()
            .iter()
            .flat_map(|c| c.references())
            .filter(|r| !r.is_containment())
            .map(|r| r.target())
            .collect();
        targets.sort();
        targets.dedup();
        let mut index = HashMap::new();
        for (position, entry) in self.objects.iter().enumerate() {
            let Some(entry) = entry else { continue };
            if !model.is_designable(entry.class) {
                continue;
            }
            let obj = ObjectId::from_index(position);
            let Some(text) = self.identifier_of(obj) else {
                continue;
            };
            for &target in &targets {
                if model.is_subclass_of(entry.class, target) {
                    index
                        .entry((target, text))
                        .and_modify(|found| *found = Candidates::Several)
                        .or_insert(Candidates::One(obj));
                }
            }
        }
        index
    }

    /// Every non-containment reference of every living object: the object, the reference and
    /// the index of its slot.
    fn link_slots(&self) -> Vec<(ObjectId, RefId, usize)> {
        let mut found = Vec::new();
        for (position, entry) in self.objects.iter().enumerate() {
            let Some(entry) = entry else { continue };
            for reference in self.model.class(entry.class).references() {
                if !reference.is_containment() {
                    let slot = self.ref_slot(entry.class, reference.id());
                    found.push((ObjectId::from_index(position), reference.id(), slot));
                }
            }
        }
        found
    }
}

impl Store {
    /// Before the deletion of `heads` and their descendants: every link of another object to
    /// one of them becomes an unresolved reference, with the identifier of its target at this
    /// moment, so that nothing is lost when the file is written. A link to an object without
    /// identifier is removed.
    ///
    /// Costs nothing unless a deleted object may be designated: deleting persons of a
    /// directory, whose model has no non-containment reference, walks nothing more.
    pub(super) fn unlink_deleted(&mut self, heads: &[ObjectId]) {
        if !self.model.has_links() {
            return;
        }
        let deleted: HashMap<ObjectId, Option<String>> = self
            .designable_descendants(heads)
            .into_iter()
            .map(|obj| (obj, self.identifier_of(obj).map(str::to_owned)))
            .collect();
        if deleted.is_empty() {
            return;
        }
        for (obj, _, slot_index) in self.link_slots() {
            match self.entry(obj).slots[slot_index] {
                Slot::Link(target) => {
                    if let Some(identifier) = deleted.get(&target) {
                        let slot = match identifier {
                            Some(text) => Slot::Unresolved(self.strings.push(text)),
                            None => Slot::NoLink,
                        };
                        self.entry_mut(obj).slots[slot_index] = slot;
                    }
                }
                Slot::Links(Some(list)) => {
                    let links = std::mem::take(&mut self.link_lists[list as usize]);
                    let mut kept = Vec::with_capacity(links.len());
                    for link in links {
                        match link {
                            Link::Object(target) => match deleted.get(&target) {
                                Some(Some(text)) => {
                                    kept.push(Link::Unresolved(self.strings.push(text)));
                                }
                                Some(None) => {}
                                None => kept.push(link),
                            },
                            Link::Unresolved(_) => kept.push(link),
                        }
                    }
                    self.link_lists[list as usize] = kept;
                }
                _ => {}
            }
        }
    }
}

impl Store {
    /// The objects among `heads` and their descendants that a non-containment reference can
    /// designate (see [`Model::is_designable`](crate::metamodel::Model::is_designable)).
    fn designable_descendants(&self, heads: &[ObjectId]) -> Vec<ObjectId> {
        heads
            .iter()
            .flat_map(|&head| self.descendants(head))
            .filter(|&obj| self.is_designable(obj))
            .collect()
    }

    /// `true` if a non-containment reference can designate `obj`, by its class.
    fn is_designable(&self, obj: ObjectId) -> bool {
        self.model.is_designable(self.entry(obj).class)
    }

    /// The non-containment references that designate `heads` or one of their descendants, held
    /// by objects that the deletion of `heads` does not remove: what a deletion would leave
    /// without target, asked before the deletion to show it to the user.
    ///
    /// Walks nothing for a model without non-containment references, or when no object to delete
    /// can be designated: deleting persons of a directory costs nothing more. Otherwise, one walk
    /// of the whole document, in its order; the store keeps no index from a target to its
    /// references, which only a deletion needs.
    pub fn referrers(&self, heads: &[ObjectId]) -> Referrers {
        let Some(root) = self.root().filter(|_| self.model.has_links()) else {
            return Referrers::default();
        };
        let descendants: Vec<ObjectId> = heads
            .iter()
            .flat_map(|&head| self.descendants(head))
            .collect();
        let targets: HashSet<ObjectId> = descendants
            .iter()
            .copied()
            .filter(|&obj| self.is_designable(obj))
            .collect();
        if targets.is_empty() {
            return Referrers::default();
        }
        // Every deleted object, designable or not: the references they hold do not count.
        let deleted: HashSet<ObjectId> = descendants.into_iter().collect();
        let mut found = Vec::new();
        for obj in self.descendants(root) {
            if deleted.contains(&obj) {
                continue;
            }
            for reference in self.model.class(self.entry(obj).class).references() {
                if reference.is_containment() {
                    continue;
                }
                if self.designates_any(obj, reference.id(), &targets) {
                    found.push((obj, reference.id()));
                }
            }
        }
        Referrers { targets, found }
    }

    /// `true` if the non-containment reference `reference` of `obj` links to an object of
    /// `targets`: read in the slot, without building the list of [`Store::links`], since
    /// [`Store::referrers`] asks it of every reference of the document.
    fn designates_any(&self, obj: ObjectId, reference: RefId, targets: &HashSet<ObjectId>) -> bool {
        let entry = self.entry(obj);
        match entry.slots[self.ref_slot(entry.class, reference)] {
            Slot::Link(target) => targets.contains(&target),
            Slot::Links(Some(list)) => self.link_lists[list as usize]
                .iter()
                .any(|link| matches!(link, Link::Object(target) if targets.contains(target))),
            _ => false,
        }
    }

    /// Removes the entry at position `index` of a list of non-containment references of `obj`,
    /// and returns it; the following entries keep their order. A position past the end is
    /// refused ([`StoreError::PositionOutOfRange`]), leaving the store unchanged.
    ///
    /// # Panics
    /// If the reference is not a list of non-containment references: a programming error.
    pub(crate) fn remove_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        index: usize,
    ) -> Result<LinkRef<'_>, StoreError> {
        let slot_index = self.ref_slot(self.entry(obj).class, reference);
        let list = match self.entry(obj).slots[slot_index] {
            Slot::Links(list) => list,
            _ => panic!("not a list of non-containment references"),
        };
        let len = list.map_or(0, |list| self.link_lists[list as usize].len());
        let Some(list) = list.filter(|_| index < len) else {
            return Err(StoreError::PositionOutOfRange {
                position: index,
                len,
            });
        };
        // The text of an unresolved identifier stays in the arena, which never frees anything.
        let removed = self.link_lists[list as usize].remove(index);
        Ok(self.link_ref(removed))
    }

    /// Checks that `target` can be designated by the non-containment reference `reference`:
    /// a living object of its target class or of a subclass. The rule of [`Store::set_link`],
    /// for a caller that wants to know before.
    pub fn check_link_target(&self, reference: RefId, target: ObjectId) -> Result<(), StoreError> {
        if !self.is_alive(target) {
            return Err(StoreError::DeadTarget {
                reference: self.model.reference(reference).name().to_owned(),
            });
        }
        let expected = self.model.reference(reference).target();
        check_class(&self.model, self.entry(target).class, Some(expected))
    }

    /// Gives a single non-containment reference of `obj` the target `target`, or empties it
    /// with `None`. An unresolved reference loses its identifier.
    ///
    /// Refuses, leaving the store unchanged, a deleted target ([`StoreError::DeadTarget`]) and
    /// a target that is neither of the target class of the reference nor of a subclass
    /// ([`StoreError::NonConformingClass`]).
    ///
    /// # Panics
    /// If the reference is a containment reference or a list: a programming error.
    pub(crate) fn set_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        target: Option<ObjectId>,
    ) -> Result<(), StoreError> {
        let slot_index = self.ref_slot(self.entry(obj).class, reference);
        assert!(
            matches!(
                self.entry(obj).slots[slot_index],
                Slot::NoLink | Slot::Link(_) | Slot::Unresolved(_)
            ),
            "not a single non-containment reference"
        );
        let slot = match target {
            None => Slot::NoLink,
            Some(target) => {
                self.check_link_target(reference, target)?;
                Slot::Link(target)
            }
        };
        // The text of an unresolved identifier stays in the arena, which never frees anything.
        self.entry_mut(obj).slots[slot_index] = slot;
        Ok(())
    }
}

impl Store {
    /// The path of `obj` from the root of the store: for each container, the name of the
    /// reference and, in a list, the position. The path of a datum, as the errors and
    /// diagnostics give it (`/annuaire/personnes/3`).
    pub fn data_path(&self, obj: ObjectId) -> DataPath {
        let mut segments = Vec::new();
        let mut current = obj;
        while let Some((parent, reference)) = self.container(current) {
            let compiled = self.model.reference(reference);
            if compiled.is_many() {
                let position = self
                    .children(parent, reference)
                    .iter()
                    .position(|&child| child == current)
                    .expect("child in its container");
                segments.push(PathSegment::Index(position));
            }
            segments.push(PathSegment::Name(compiled.name().to_owned()));
            current = parent;
        }
        segments.reverse();
        DataPath(segments)
    }
}

impl Store {
    /// The identifier of `obj`: the text of the identifier attribute of its class, if it has
    /// one and it is set.
    pub fn identifier_of(&self, obj: ObjectId) -> Option<&str> {
        let attr = self.model.class(self.entry(obj).class).identifier()?;
        match self.get(obj, attr) {
            Value::Str(text) => Some(text),
            _ => None,
        }
    }

    /// The identifiers that a non-containment reference of `obj` designates, in order, as a
    /// file holds them: the current identifier of each target, or the identifier kept by an
    /// unresolved reference. A target without identifier gives nothing.
    pub fn link_identifiers(&self, obj: ObjectId, reference: RefId) -> Vec<&str> {
        self.links(obj, reference)
            .into_iter()
            .filter_map(|link| match link {
                LinkRef::Object(target) => self.identifier_of(target),
                LinkRef::Unresolved(text) => Some(text),
            })
            .collect()
    }
}
