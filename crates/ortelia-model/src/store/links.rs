//! The non-containment references of a store: their resolution, once every source is read, and
//! what the deletion of their targets makes of them.
//!
//! A child module of `store`, so it sees the private fields of [`Store`].

use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use super::{Link, LinkRef, ObjectId, Slot, Store, StoreError, check_class};
use crate::metamodel::{ClassId, RefId};
use crate::naming::{NameIndex, Resolved, join};
use crate::value::Value;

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

/// The objects that the non-containment references of a store can designate, by target class
/// and name (see [`crate::naming`]), found by [`Store::designations`]: what a resolution would
/// link a name to, and the name a file writes for a target, kept apart from the store (it owns
/// its names).
#[derive(Debug, Clone, Default)]
pub struct Designations {
    by_class: HashMap<ClassId, NameIndex<'static, ObjectId>>,
    /// The name of each object indexed.
    names: HashMap<ObjectId, ObjectName>,
}

/// The name of an object that a reference may designate.
#[derive(Debug, Clone)]
struct ObjectName {
    /// Its full name, in segments.
    segments: Box<[Box<str>]>,
    /// The number of segments its written form keeps at least: 2 for a class with qualified
    /// names, 1 otherwise.
    min_segments: usize,
}

impl Designations {
    /// What a reference of target class `class` designates by `name`: the object of the class
    /// or of its subclasses whose full name it is, else the single one whose full name ends
    /// with it.
    pub fn resolve(&self, class: ClassId, name: &str) -> Resolved<ObjectId> {
        match self.by_class.get(&class) {
            Some(index) => index.resolve(name),
            None => Resolved::None,
        }
    }

    /// The object that a reference of target class `class` would designate by `name`; `None`
    /// if none or several fit, as a resolution would leave it unresolved.
    pub fn target(&self, class: ClassId, name: &str) -> Option<ObjectId> {
        self.resolve(class, name).one()
    }

    /// The name that a reference of target class `class` writes for `obj`: the shortest suffix
    /// of its full name that designates it, which keeps at least the identifier of its container
    /// for a class with qualified names. `None` for an object that such a reference cannot
    /// designate (no identifier, or not of the class).
    pub fn written(&self, class: ClassId, obj: ObjectId) -> Option<Cow<'_, str>> {
        let index = self.by_class.get(&class)?;
        let name = self.names.get(&obj)?;
        Some(index.written(&name.segments, obj, name.min_segments))
    }

    /// `true` if an object that a reference of target class `class` may designate has the full
    /// name `full_name`.
    fn has_full_name(&self, class: ClassId, full_name: &str) -> bool {
        (self.by_class.get(&class)).is_some_and(|index| index.has_full_name(full_name))
    }

    /// The full name of `obj`, if it is indexed.
    pub fn full_name(&self, obj: ObjectId) -> Option<String> {
        self.names.get(&obj).map(|name| join(&name.segments))
    }

    /// The full names, sorted, of the objects that `name` fits when it is ambiguous for a
    /// reference of target class `class`; empty otherwise.
    pub fn candidates(&self, class: ClassId, name: &str) -> Vec<String> {
        let Resolved::Ambiguous(objects) = self.resolve(class, name) else {
            return Vec::new();
        };
        let mut names: Vec<String> = objects
            .into_iter()
            .filter_map(|obj| self.full_name(obj))
            .collect();
        names.sort();
        names
    }
}

/// What a resolution did: the references left unresolved, and the links it made.
#[derive(Debug, Default)]
pub(crate) struct Resolution {
    pub(crate) left: usize,
    /// Each link made: the object that holds the reference, and its new target.
    pub(crate) links: Vec<(ObjectId, ObjectId)>,
}

impl Store {
    /// Resolves every unresolved non-containment reference: its identifier is looked for among
    /// the living objects of its target class and of the subclasses, by their identifier
    /// attribute. An identifier carried by a single object becomes a link to it; the others
    /// stay unresolved. A link already resolved is never touched. Returns the number of
    /// references left unresolved, and the links made.
    ///
    /// Does nothing when no reference is unresolved, and so for a model without
    /// non-containment references.
    pub(crate) fn resolve_links(&mut self) -> Resolution {
        if self.unresolved == 0 {
            return Resolution::default();
        }
        // The names kept by the store: a link does not change them, so they stay valid while the
        // links are made.
        let index = self.designations();
        // The changes are collected first, then applied: the identifiers are read from the
        // arena while the slots would change.
        let mut singles: Vec<(ObjectId, usize, ObjectId)> = Vec::new();
        let mut in_lists: Vec<(ObjectId, u32, usize, ObjectId)> = Vec::new();
        for (obj, reference, slot_index) in self.link_slots() {
            let target_class = self.model.reference(reference).target();
            let resolve = |text| index.target(target_class, self.strings.get(text));
            match self.entry(obj).slots[slot_index] {
                Slot::Unresolved(text) => {
                    if let Some(target) = resolve(text) {
                        singles.push((obj, slot_index, target));
                    }
                }
                Slot::Links(Some(list)) => {
                    for (position, link) in self.link_lists[list as usize].iter().enumerate() {
                        if let Link::Unresolved(text) = *link
                            && let Some(target) = resolve(text)
                        {
                            in_lists.push((obj, list, position, target));
                        }
                    }
                }
                _ => {}
            }
        }
        self.unresolved -= singles.len() + in_lists.len();
        let mut links = Vec::with_capacity(singles.len() + in_lists.len());
        for (obj, slot_index, target) in singles {
            self.entry_mut(obj).slots[slot_index] = Slot::Link(target);
            links.push((obj, target));
        }
        for (obj, list, position, target) in in_lists {
            self.link_lists[list as usize][position] = Link::Object(target);
            links.push((obj, target));
        }
        Resolution {
            left: self.unresolved,
            links,
        }
    }

    /// The objects that the non-containment references can designate, by the rule of the
    /// resolution, with their names copied: for a caller that looks up many names, or writes
    /// or shows many links. Built by a walk of the living objects at the first call after a
    /// change of the objects or of their containers, then kept until the next one (once per
    /// revision shown). Empty for a model without non-containment references.
    pub fn designations(&self) -> &Designations {
        self.designations.get_or_init(|| self.build_designations())
    }

    /// Forgets the designations kept: called by every change of the objects, their identifiers
    /// or their containers. Changing a link does not change them.
    pub(super) fn names_changed(&mut self) {
        self.designations.take();
    }

    fn build_designations(&self) -> Designations {
        if !self.model.has_links() {
            return Designations::default();
        }
        let mut names = HashMap::new();
        let mut by_class: HashMap<ClassId, NameIndex<ObjectId>> = HashMap::new();
        self.for_each_designation(|class, segments, obj| {
            by_class.entry(class).or_default().insert(segments, obj);
            names.entry(obj).or_insert_with(|| {
                let qualified = self.model.class(self.entry(obj).class).is_qualified();
                ObjectName {
                    segments: segments.iter().map(|&segment| segment.into()).collect(),
                    min_segments: if qualified { 2 } else { 1 },
                }
            });
        });
        Designations {
            by_class: by_class
                .into_iter()
                .map(|(class, index)| (class, index.into_owned()))
                .collect(),
            names,
        }
    }

    /// Calls `visit` for each living object that a non-containment reference may designate by
    /// its name, with the segments of its full name, once per target class of such a reference
    /// that its class is or derives from: the rule shared by the resolution, the written names
    /// and the duplicate identifiers.
    fn for_each_designation<'s>(&'s self, mut visit: impl FnMut(ClassId, &[&'s str], ObjectId)) {
        let model = &self.model;
        let targets = self.link_targets();
        for (position, entry) in self.objects.iter().enumerate() {
            let Some(entry) = entry else { continue };
            if !model.is_designable(entry.class) {
                continue;
            }
            let obj = ObjectId::from_index(position);
            let Some(segments) = self.name_segments(obj) else {
                continue;
            };
            for &target in &targets {
                if model.is_subclass_of(entry.class, target) {
                    visit(target, &segments, obj);
                }
            }
        }
    }

    /// The unresolved references counted by a walk of every living object, for the tests that
    /// check [`Store::unresolved_count`].
    #[cfg(test)]
    pub(crate) fn unresolved_by_walk(&self) -> usize {
        self.link_slots()
            .into_iter()
            .map(
                |(obj, _, slot_index)| match self.entry(obj).slots[slot_index] {
                    Slot::Unresolved(_) => 1,
                    Slot::Links(Some(list)) => self.link_lists[list as usize]
                        .iter()
                        .filter(|link| matches!(link, Link::Unresolved(_)))
                        .count(),
                    _ => 0,
                },
            )
            .sum()
    }

    /// The living objects whose full name (see [`crate::naming`]) is that of another object that
    /// a same non-containment reference may designate: objects of a same target class or of its
    /// subclasses. Each once, even when counted under two target classes. Empty for a model
    /// without non-containment references.
    pub fn duplicate_identifiers(&self) -> HashSet<ObjectId> {
        let mut duplicates = HashSet::new();
        if !self.model.has_links() {
            return duplicates;
        }
        // The first object met with each full name, by target class.
        let mut first: HashMap<(ClassId, Vec<&str>), ObjectId> = HashMap::new();
        self.for_each_designation(|class, segments, obj| {
            match first.entry((class, segments.to_vec())) {
                Entry::Occupied(other) => {
                    duplicates.insert(*other.get());
                    duplicates.insert(obj);
                }
                Entry::Vacant(vacant) => {
                    vacant.insert(obj);
                }
            }
        });
        duplicates
    }

    /// `true` if an object of class `class` and of identifier `identifier`, created in
    /// `container`, would have the full name of another object that a same non-containment
    /// reference may designate: the rule of [`Store::duplicate_identifiers`], before the object
    /// is in the store.
    pub fn is_name_taken(&self, container: ObjectId, class: ClassId, identifier: &str) -> bool {
        if !self.model.is_designable(class) {
            return false;
        }
        let mut segments = self.container_segments(container);
        segments.push(identifier);
        let full_name = join(&segments);
        let designations = self.designations();
        (self.link_targets().into_iter())
            .filter(|&target| self.model.is_subclass_of(class, target))
            .any(|target| designations.has_full_name(target, &full_name))
    }

    /// The target classes of the non-containment references of the model, each once.
    fn link_targets(&self) -> Vec<ClassId> {
        let mut targets: Vec<ClassId> = self
            .model
            .classes()
            .iter()
            .flat_map(|c| c.references())
            .filter(|r| !r.is_containment())
            .map(|r| r.target())
            .collect();
        targets.sort();
        targets.dedup();
        targets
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
    /// one of them becomes an unresolved reference, with the name the reference writes for its
    /// target at this moment (its written form: qualified if the identifier alone fits another
    /// object), so that nothing is lost when the file is written and the name never designates
    /// a homonym once the target is deleted. A link to an object without identifier is removed.
    ///
    /// Costs nothing unless a deleted object may be designated: deleting persons of a
    /// directory, whose model has no non-containment reference, walks nothing more.
    pub(super) fn unlink_deleted(&mut self, heads: &[ObjectId]) {
        if !self.model.has_links() {
            return;
        }
        let deleted: HashSet<ObjectId> = self.designable_descendants(heads).into_iter().collect();
        if deleted.is_empty() {
            return;
        }
        self.unlink(|target, _| deleted.contains(&target));
    }

    /// Makes every link to an object that is `gone`, for a reference of the given target class,
    /// an unresolved reference (see [`Store::unlink_deleted`]).
    pub(crate) fn unlink(&mut self, gone: impl Fn(ObjectId, ClassId) -> bool) {
        let slots = self.link_slots();
        let names = self.gone_names(gone, &slots);
        if names.is_empty() {
            return;
        }
        // The designations built for the names still hold the objects about to be deleted.
        self.names_changed();
        for (obj, reference, slot_index) in slots {
            let class = self.model.reference(reference).target();
            match self.entry(obj).slots[slot_index] {
                Slot::Link(target) => {
                    if let Some(name) = names.get(&(target, class)) {
                        let slot = match name {
                            Some(text) => {
                                self.unresolved += 1;
                                Slot::Unresolved(self.strings.push(text))
                            }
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
                            Link::Object(target) => match names.get(&(target, class)) {
                                Some(Some(text)) => {
                                    self.unresolved += 1;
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

    /// The name that a reference of target class `class` writes for each object `gone` that one
    /// of `slots` designates, by `(object, class)`: its written form, `None` for an object
    /// without identifier. The designations are built only if a link designates one.
    fn gone_names(
        &self,
        gone: impl Fn(ObjectId, ClassId) -> bool,
        slots: &[(ObjectId, RefId, usize)],
    ) -> HashMap<(ObjectId, ClassId), Option<String>> {
        let designated: HashSet<(ObjectId, ClassId)> = (slots.iter())
            .flat_map(|&(obj, reference, _)| {
                let class = self.model.reference(reference).target();
                (self.links(obj, reference).into_iter()).filter_map(move |link| match link {
                    LinkRef::Object(target) => Some((target, class)),
                    LinkRef::Unresolved(_) => None,
                })
            })
            .filter(|&(target, class)| gone(target, class))
            .collect();
        if designated.is_empty() {
            return HashMap::new();
        }
        let designations = self.designations();
        (designated.into_iter())
            .map(|(target, class)| {
                let name = (designations.written(class, target).map(Cow::into_owned))
                    .or_else(|| self.identifier_of(target).map(str::to_owned));
                ((target, class), name)
            })
            .collect()
    }
}

impl Store {
    /// Makes every link to an object that `moved` gives another for designate this one: the
    /// copy that takes the place of an object. The names do not change by it.
    pub(crate) fn relink(&mut self, moved: impl Fn(ObjectId) -> Option<ObjectId>) {
        for (obj, _, slot_index) in self.link_slots() {
            match &mut self.entry_mut(obj).slots[slot_index] {
                Slot::Link(target) => *target = moved(*target).unwrap_or(*target),
                Slot::Links(Some(list)) => {
                    let list = *list as usize;
                    for link in &mut self.link_lists[list] {
                        if let Link::Object(target) = link {
                            *target = moved(*target).unwrap_or(*target);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Makes the unresolved entry `position` of the non-containment reference `reference` of
    /// `obj` (0 for a single one) a link to `target`, of a class that suits it.
    ///
    /// # Panics
    /// If the entry does not exist or is already a link.
    pub(crate) fn resolve_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        position: usize,
        target: ObjectId,
    ) {
        let slot_index = self.ref_slot(self.entry(obj).class, reference);
        let slot = &mut self.entry_mut(obj).slots[slot_index];
        match slot {
            Slot::Unresolved(_) => *slot = Slot::Link(target),
            Slot::Links(Some(list)) => {
                let list = *list as usize;
                let link = &mut self.link_lists[list][position];
                assert!(matches!(link, Link::Unresolved(_)), "already a link");
                *link = Link::Object(target);
            }
            _ => panic!("not an unresolved reference"),
        }
        self.unresolved -= 1;
    }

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
        if matches!(removed, Link::Unresolved(_)) {
            self.unresolved -= 1;
        }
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

    /// Adds a link to `target` at the end of a list of non-containment references of `obj`.
    /// Refuses the same targets as [`Store::set_link`], leaving the store unchanged.
    ///
    /// # Panics
    /// If the reference is not a list of non-containment references: a programming error.
    pub(crate) fn push_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        target: ObjectId,
    ) -> Result<(), StoreError> {
        let slot_index = self.ref_slot(self.entry(obj).class, reference);
        assert!(
            matches!(self.entry(obj).slots[slot_index], Slot::Links(_)),
            "not a list of non-containment references"
        );
        self.check_link_target(reference, target)?;
        self.add_link_to(obj, reference, target);
        Ok(())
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
        if matches!(self.entry(obj).slots[slot_index], Slot::Unresolved(_)) {
            self.unresolved -= 1;
        }
        self.entry_mut(obj).slots[slot_index] = slot;
        Ok(())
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

    /// The full name of `obj`, in segments (see [`crate::naming`]): the identifiers of its
    /// containers that have one, not empty, from the farthest to the nearest, then its own.
    /// `None` for an object without identifier.
    pub fn name_segments(&self, obj: ObjectId) -> Option<Vec<&str>> {
        let identifier = self.identifier_of(obj)?;
        let mut segments = match self.container(obj) {
            Some((container, _)) => self.container_segments(container),
            None => Vec::new(),
        };
        segments.push(identifier);
        Some(segments)
    }

    /// The segments that `container` gives to the full names of the objects it contains: its
    /// identifier and those of its own containers, the farthest first, without the empty ones.
    fn container_segments(&self, container: ObjectId) -> Vec<&str> {
        let containers =
            std::iter::successors(Some(container), |&obj| self.container(obj).map(|(c, _)| c));
        let mut segments: Vec<&str> = containers
            .filter_map(|obj| self.identifier_of(obj))
            .filter(|identifier| !identifier.is_empty())
            .collect();
        segments.reverse();
        segments
    }

    /// The full name of `obj` (`annuaire.Personne`), if it has an identifier.
    pub fn full_name(&self, obj: ObjectId) -> Option<String> {
        self.name_segments(obj).map(|segments| join(&segments))
    }

    /// The names that a non-containment reference of `obj` designates, in order, as a file
    /// writes them: the written name of each target among the objects that the reference may
    /// designate (see [`Store::designations`]), or the text kept by an unresolved reference.
    /// A target without identifier gives nothing.
    pub fn link_names(&self, obj: ObjectId, reference: RefId) -> Vec<Cow<'_, str>> {
        let designations = self.designations();
        let class = self.model.reference(reference).target();
        self.links(obj, reference)
            .into_iter()
            .filter_map(|link| match link {
                LinkRef::Object(target) => designations.written(class, target),
                LinkRef::Unresolved(text) => Some(Cow::Borrowed(text)),
            })
            .collect()
    }

    /// The names that a non-containment reference of `obj` designates, in order: the full name
    /// of each target, or the text kept by an unresolved reference. A target without identifier
    /// gives nothing. A full name designates its target exactly, wherever the names are read
    /// again: in a draft, or in a model file compiled.
    pub fn link_full_names(&self, obj: ObjectId, reference: RefId) -> Vec<Cow<'_, str>> {
        self.links(obj, reference)
            .into_iter()
            .filter_map(|link| match link {
                LinkRef::Object(target) => self.full_name(target).map(Cow::Owned),
                LinkRef::Unresolved(text) => Some(Cow::Borrowed(text)),
            })
            .collect()
    }
}
