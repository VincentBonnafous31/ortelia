//! The modifiable copy of a branch of a document: the content of a containment reference of an
//! object, edited by a form before Apply (specification `form-contents`).
//!
//! A draft owns a store of its own, as a [`Fragment`] does: it never touches the store of the
//! document, which only the [`Document`](crate::Document) modifies. Its root stands in for the
//! object whose content is copied (the *holder*, without its values), so that every object of
//! the content has a container and the operations are those of children. Apply grafts the draft
//! in place of the branch ([`Edit::apply_drafts`](crate::document::Edit::apply_drafts)).
//!
//! The non-containment references of the copied objects keep the name of their target, as in
//! an object read from a file: Apply links them again.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::fragment::{Fragment, Shape};
use crate::metamodel::{AttrId, ClassId, RefId};
use crate::store::{LinkRef, ObjectId, Position, Store, StoreError};
use crate::value::{OwnedValue, Value};

#[cfg(test)]
mod tests;

/// The copy of the content of the containment reference `reference` of an object.
#[derive(Debug)]
pub struct Draft {
    store: Store,
    /// The root of the store, of the class of the object whose content is copied.
    holder: ObjectId,
    reference: RefId,
    /// The copy of each object of the document copied, by its identifier in the document; the
    /// object that took its place, if its class was changed.
    copies: HashMap<ObjectId, ObjectId>,
    /// The names of the targets that designated an object of the document when the draft was
    /// last checked against it, or chosen since among its objects, with the target class of
    /// their reference (see [`Draft::lost_targets`]).
    found: HashSet<TargetName>,
}

/// A copy of an object with its content, out of any store: to graft into a draft (see
/// [`Draft::graft`]), from the document or from the draft itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Cutting {
    class: ClassId,
    values: Vec<(AttrId, OwnedValue)>,
    /// The targets of its non-containment references, by full name.
    targets: Vec<(RefId, String)>,
    children: Vec<(RefId, Cutting)>,
}

impl Cutting {
    /// The copy of `obj`, an object of `store`.
    pub fn of(store: &Store, obj: ObjectId) -> Cutting {
        let class = store.model().class(store.class_of(obj));
        let mut cutting = Cutting {
            class: class.id(),
            values: Vec::new(),
            targets: Vec::new(),
            children: Vec::new(),
        };
        for attribute in class.attributes() {
            let value = store.get(obj, attribute.id());
            if value != Value::Unset {
                (cutting.values).push((attribute.id(), OwnedValue::from(value)));
            }
        }
        for reference in class.references().iter().map(|r| r.id()) {
            if store.model().reference(reference).is_containment() {
                let children = store.children(obj, reference).iter();
                (cutting.children)
                    .extend(children.map(|&child| (reference, Cutting::of(store, child))));
            } else {
                let names = store.link_full_names(obj, reference).into_iter();
                (cutting.targets).extend(names.map(|name| (reference, name.into_owned())));
            }
        }
        cutting
    }
}

/// A draft about to be grafted into the document.
pub(crate) struct DraftParts {
    /// The containment reference whose content was copied.
    pub(crate) reference: RefId,
    /// The object that takes the place of each object of the document still there, with its
    /// class, if a reference can still designate it: not the one whose identifier was emptied.
    pub(crate) copies: Vec<(ObjectId, (ObjectId, ClassId))>,
    pub(crate) links: Vec<DraftLink>,
    pub(crate) fragment: Fragment,
}

/// A non-containment reference of an object of a draft that designates an object of the
/// document.
pub(crate) struct DraftLink {
    /// In the document, once the draft is grafted.
    pub(crate) obj: ObjectId,
    pub(crate) reference: RefId,
    /// Its position in the list, 0 for a single reference.
    pub(crate) position: usize,
    /// In the document.
    pub(crate) target: ObjectId,
}

/// A target of an object of the draft, kept by its name.
struct NamedTarget<'a> {
    /// In the draft.
    obj: ObjectId,
    reference: RefId,
    /// Its position in the list, 0 for a single reference.
    position: usize,
    name: &'a str,
    /// The object of the document that the name designates, if any.
    target: Option<ObjectId>,
}

/// The name of a target of the draft, with the target class of its reference.
type TargetName = (ClassId, Box<str>);

/// The names of `names` that designate an object.
fn designating(names: &HashMap<TargetName, bool>) -> HashSet<TargetName> {
    (names.iter())
        .filter(|(_, designates)| **designates)
        .map(|(name, _)| name.clone())
        .collect()
}

impl Draft {
    /// A draft without object for the containment reference `reference` of `parent`, an object
    /// of `source`: for objects to add to the list
    /// ([`Edit::append_draft`](crate::document::Edit::append_draft)), whose present objects are
    /// not copied.
    ///
    /// # Panics
    /// As [`Draft::copy`].
    pub fn empty(source: &Store, parent: ObjectId, reference: RefId) -> Draft {
        let model = Arc::clone(source.model_arc());
        assert!(
            model.reference(reference).is_containment(),
            "not a containment"
        );
        let mut store = Store::new(model);
        let holder = store
            .create_root(source.class_of(parent))
            .expect("the class of an object is concrete");
        Draft {
            store,
            holder,
            reference,
            copies: HashMap::new(),
            found: HashSet::new(),
        }
    }

    /// Copies the content of the containment reference `reference` of `parent`, an object of
    /// `source`: the objects of the branch and their descendants, with their values, and their
    /// non-containment references as the identifiers of their targets.
    ///
    /// # Panics
    /// If `parent` does not exist or `reference` is not one of its containment references: a
    /// programming error.
    pub fn copy(source: &Store, parent: ObjectId, reference: RefId) -> Draft {
        let mut draft = Draft::empty(source, parent, reference);
        let model = Arc::clone(source.model_arc());
        let store = &mut draft.store;
        // Breadth first: the children of a reference are created in their order, each at the
        // end of the list of its copied container.
        let mut queue: VecDeque<(ObjectId, ObjectId, RefId)> = source
            .children(parent, reference)
            .iter()
            .map(|&child| (child, draft.holder, reference))
            .collect();
        while let Some((original, container, held_in)) = queue.pop_front() {
            let class = source.class_of(original);
            let copy = store
                .create_child(container, held_in, Position::End, class)
                .expect("the document holds the same objects");
            draft.copies.insert(original, copy);
            for attribute in model.class(class).attributes() {
                let value = source.get(original, attribute.id());
                if value != Value::Unset {
                    store
                        .set(copy, attribute.id(), value)
                        .expect("a value of the same attribute");
                }
            }
            for reference in model.class(class).references() {
                let id = reference.id();
                if reference.is_containment() {
                    queue.extend(
                        source
                            .children(original, id)
                            .iter()
                            .map(|&child| (child, copy, id)),
                    );
                } else {
                    // By full name: it designates its target exactly when the draft is applied.
                    for name in source.link_full_names(original, id) {
                        store.add_unresolved(copy, id, &name);
                    }
                }
            }
        }
        // The names that fit an object of the document now: those a later check compares.
        draft.found = designating(&draft.names(source));
        draft
    }

    /// `true` if a target that the draft still holds, and that designated an object of
    /// `source` (the document it was copied from) when the draft was last checked or when it
    /// was chosen, no longer fits an object there: a container of the target, or the target
    /// itself, was renamed or deleted. Apply would leave the reference unresolved; the caller
    /// gives the draft up (design D131). A name that the draft no longer holds (a target
    /// replaced, a row removed) is not lost. Then remembers the names that designate an object
    /// now.
    pub fn lost_targets(&mut self, source: &Store) -> bool {
        let names = self.names(source);
        // A name held that no longer designates anything.
        let lost = (self.found.iter()).any(|key| names.get(key) == Some(&false));
        self.found = designating(&names);
        lost
    }

    /// The names of the targets of the draft, each with `true` if it designates an object of
    /// `source`.
    fn names(&self, source: &Store) -> HashMap<TargetName, bool> {
        (self.named_targets(source).into_iter())
            .map(|named| {
                let class = self.store.model().reference(named.reference).target();
                ((class, Box::from(named.name)), named.target.is_some())
            })
            .collect()
    }

    /// The targets that the draft holds, looked up in `source`, the document. None, without
    /// walking, for a draft that holds no target: every link of a draft is kept by name, so
    /// unresolved in its store.
    fn named_targets(&self, source: &Store) -> Vec<NamedTarget<'_>> {
        let mut found = Vec::new();
        if self.store.unresolved_count() == 0 {
            return found;
        }
        let designations = source.designations();
        for obj in self.store.descendants(self.holder) {
            let class = self.store.model().class(self.store.class_of(obj));
            for reference in class.references().iter().filter(|r| !r.is_containment()) {
                let links = self.store.links(obj, reference.id());
                for (position, link) in links.into_iter().enumerate() {
                    if let LinkRef::Unresolved(name) = link {
                        found.push(NamedTarget {
                            obj,
                            reference: reference.id(),
                            position,
                            name,
                            target: designations.target(reference.target(), name),
                        });
                    }
                }
            }
        }
        found
    }

    /// The objects of the draft, to read them. The objects of the content are the descendants
    /// of [`Draft::holder`] in the reference copied.
    pub fn store(&self) -> &Store {
        &self.store
    }

    /// The stand-in of the object whose content is copied: the container of the heads.
    pub fn holder(&self) -> ObjectId {
        self.holder
    }

    /// The objects of the branch, in order.
    pub fn heads(&self) -> &[ObjectId] {
        self.store.children(self.holder, self.reference)
    }

    /// The copy of `original`, an object of the document, if it was copied and is still in the
    /// draft.
    pub fn copy_of(&self, original: ObjectId) -> Option<ObjectId> {
        self.copies
            .get(&original)
            .copied()
            .filter(|&copy| self.store.is_alive(copy))
    }

    /// `true` if `name`, given as identifier to `obj`, an object of the draft without any, would be
    /// taken (see [`Store::is_name_taken`]) by another object of the draft or, for an object of
    /// its list, by one of `document`, where `parent` holds the content copied. The name that
    /// `obj` has itself in the document, emptied in the draft, is free.
    pub fn is_name_taken(
        &self,
        document: &Store,
        parent: ObjectId,
        obj: ObjectId,
        name: &str,
    ) -> bool {
        let Some((container, _)) = self.store.container(obj) else {
            return false;
        };
        let class = self.store.class_of(obj);
        if self.store.is_name_taken(container, class, name) {
            return true;
        }
        // Inside an object not applied yet, the document knows no name.
        if container != self.holder {
            return false;
        }
        let original = (self.copies.iter()).find(|&(_, &copy)| copy == obj);
        let own = original.and_then(|(&original, _)| document.identifier_of(original));
        own != Some(name) && document.is_name_taken(parent, class, name)
    }

    /// The objects of the document that were copied and are no longer in the draft.
    pub fn removed(&self) -> impl Iterator<Item = ObjectId> + '_ {
        (self.copies.iter())
            .filter(|&(_, &copy)| !self.store.is_alive(copy))
            .map(|(&original, _)| original)
    }

    /// The object of the document that each object copied stands for, by its identifier in the
    /// draft. An object created in the draft is not there.
    pub fn originals(&self) -> HashMap<ObjectId, ObjectId> {
        (self.copies.iter())
            .filter(|&(_, &copy)| self.store.is_alive(copy))
            .map(|(&original, &copy)| (copy, original))
            .collect()
    }

    /// The object of the document that `obj` was copied from; `None` for one created in the draft.
    pub fn original_of(&self, obj: ObjectId) -> Option<ObjectId> {
        let found = self.copies.iter().find(|&(_, &copy)| copy == obj);
        found.map(|(&original, _)| original)
    }

    /// `true` if `obj` is an object of the content: alive in the draft, and not the holder.
    pub fn contains(&self, obj: ObjectId) -> bool {
        self.store.is_alive(obj) && obj != self.holder
    }

    /// Creates an object of class `class` at the end of the containment reference `reference`
    /// of `parent`, with the default values of its class. `None` if the reference is full, is
    /// not a containment reference of the class of `parent`, or the class does not suit it
    /// (abstract, or not of the type of the reference).
    pub fn create(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        class: ClassId,
    ) -> Option<ObjectId> {
        let obj = self.create_bare(parent, reference, class)?;
        self.set_defaults(obj);
        Some(obj)
    }

    /// [`Draft::create`], without any value.
    fn create_bare(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        class: ClassId,
    ) -> Option<ObjectId> {
        // Checked here, not by the caller: an intent of an older frame may name a reference of
        // another class, which the store would refuse by a panic.
        let model = self.store.model();
        let owned = model.reference(reference).is_containment()
            && model.is_subclass_of(self.store.class_of(parent), reference.owner());
        if !owned || self.store.is_full(parent, reference) {
            return None;
        }
        (self.store)
            .create_child(parent, reference, Position::End, class)
            .ok()
    }

    /// Creates the object of `cutting`, with its content, at the end of the containment reference
    /// `reference` of `parent`: a new object, which stands for none of the document. `None`, and
    /// nothing changes, where [`Draft::create`] refuses its class.
    pub fn graft(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        cutting: &Cutting,
    ) -> Option<ObjectId> {
        let obj = self.create_bare(parent, reference, cutting.class)?;
        for (attr, value) in &cutting.values {
            (self.store.set(obj, *attr, value.as_value())).expect("a value of the same attribute");
        }
        for (reference, name) in &cutting.targets {
            self.store.add_unresolved(obj, *reference, name);
        }
        for (reference, child) in &cutting.children {
            let grafted = self.graft(obj, *reference, child);
            grafted.expect("the object copied holds the same objects");
        }
        Some(obj)
    }

    /// `true` if `obj` holds nothing but the target of its reference `by`: no value but the
    /// default ones, no object, and no other target.
    pub fn is_blank(&self, obj: ObjectId, by: RefId) -> bool {
        let store = &self.store;
        let model = store.model();
        let class = model.class(store.class_of(obj));
        (class.attributes().iter()).all(|attribute| {
            let value = store.get(obj, attribute.id());
            value == Value::Unset
                || (model.default_value(attribute.id())).is_some_and(|d| d.as_value() == value)
        }) && (class.references().iter()).all(|reference| {
            let id = reference.id();
            id == by
                || match reference.is_containment() {
                    true => store.children(obj, id).is_empty(),
                    false => store.links(obj, id).is_empty(),
                }
        })
    }

    /// Removes `obj` and its content from the draft. `false`, and nothing changes, if `obj` is
    /// not an object of the content.
    pub fn remove(&mut self, obj: ObjectId) -> bool {
        if !self.contains(obj) {
            return false;
        }
        self.store.detach(obj);
        self.store.delete_detached(obj);
        true
    }

    /// Moves `obj` one place up (`up`) or down in its ordered list, with its content. `false`,
    /// and nothing changes, at the end of the list, or if `obj` is not in an ordered list of
    /// the content.
    pub fn move_by(&mut self, obj: ObjectId, up: bool) -> bool {
        // `contains` first: `container` of a dead object panics.
        if !self.contains(obj) {
            return false;
        }
        let Some((parent, reference)) = self.store.container(obj) else {
            return false;
        };
        let shape = self.store.model().reference(reference);
        if !shape.is_many() || !shape.is_ordered() {
            return false;
        }
        let children = self.store.children(parent, reference);
        let index = children.iter().position(|&c| c == obj).expect("a child");
        let target = match up {
            true if index > 0 => index - 1,
            false if index + 1 < children.len() => index + 1,
            _ => return false,
        };
        self.move_to(obj, parent, reference, target)
    }

    /// Moves `obj`, with its content and its targets, to the containment reference `reference` of
    /// `parent`, an object of the content or the holder, where it takes the rank `rank`, counted
    /// without `obj` itself. `false`, and nothing changes, if that place does not suit it: a
    /// class that the reference does not accept, a full list, a rank past its end, or a `parent`
    /// that is `obj` or in its content.
    pub fn move_to(
        &mut self,
        obj: ObjectId,
        parent: ObjectId,
        reference: RefId,
        rank: usize,
    ) -> bool {
        if !self.can_move_to(obj, parent, reference) {
            return false;
        }
        let same_list = self.store.container(obj) == Some((parent, reference));
        let others = self.store.children(parent, reference).len() - usize::from(same_list);
        if rank > others {
            return false;
        }
        self.store.detach(obj);
        self.store
            .attach_at(parent, reference, rank, obj)
            .expect("a place that suits it");
        true
    }

    /// `true` if [`Draft::move_to`] accepts `obj` in the reference `reference` of `parent`, at a
    /// rank of its list.
    fn can_move_to(&self, obj: ObjectId, parent: ObjectId, reference: RefId) -> bool {
        if !self.contains(obj) || !self.store.is_alive(parent) {
            return false;
        }
        // The holder stands for an object of the document: only the content copied is under it.
        if parent == self.holder && reference != self.reference {
            return false;
        }
        self.store.can_move_to(obj, parent, reference)
    }

    /// Gives a value to an attribute of `obj`, or removes it with [`Value::Unset`].
    pub fn set(&mut self, obj: ObjectId, attr: AttrId, value: Value<'_>) -> Result<(), StoreError> {
        self.store.set(obj, attr, value)
    }

    /// Makes the single non-containment reference `reference` of `obj` designate the object of
    /// identifier `identifier`, or empties it with `None`.
    /// The identifier is chosen among the objects of the document: it designates one of them,
    /// and is checked from now on (see [`Draft::lost_targets`]).
    pub fn set_target(&mut self, obj: ObjectId, reference: RefId, identifier: Option<&str>) {
        match identifier {
            Some(identifier) => {
                let target = self.store.model().reference(reference).target();
                self.found.insert((target, Box::from(identifier)));
                self.store.add_unresolved(obj, reference, identifier);
            }
            None => self
                .store
                .set_link(obj, reference, None)
                .expect("emptying a reference is never refused"),
        }
    }

    /// Replaces `obj`, of class A, by a new object of class B (`class`) at the same place, and
    /// returns it (design D122):
    /// 1. the new object gets the default values of B, then the value of each attribute of
    ///    `obj` of the same name and the same type;
    /// 2. for each reference of the same name and the same kind, a containment moves the
    ///    children that suit the reference of B (up to its upper bound), a non-containment
    ///    reference keeps the identifiers of its targets if the type of the reference of B is
    ///    that of A or an ancestor of it;
    /// 3. if no child was moved and a containment reference of B accepts A (the first in the
    ///    order of the model), `obj` goes into it with its content;
    /// 4. otherwise `obj` is removed with what it still contains.
    ///
    /// Refuses, leaving the draft unchanged, a class that does not suit the reference that
    /// holds `obj`.
    pub fn change_class(&mut self, obj: ObjectId, class: ClassId) -> Result<ObjectId, StoreError> {
        // A shared pointer to the model, like a `std::shared_ptr` copy: the model stays readable
        // while the store, which owns another pointer to it, is modified.
        let model = Arc::clone(self.store.model_arc());
        let old_class = self.store.class_of(obj);
        let (parent, reference, index) = self.store.detach(obj);
        let new = match self
            .store
            .create_child(parent, reference, Position::At(index), class)
        {
            Ok(new) => new,
            Err(error) => {
                self.store
                    .attach_at(parent, reference, index, obj)
                    .expect("back to its place");
                return Err(error);
            }
        };
        self.set_defaults(new);
        let old = model.class(old_class);
        for attribute in model.class(class).attributes() {
            let Some(old_attr) = old.attribute(attribute.name()) else {
                continue;
            };
            if model.attribute(old_attr).attr_type() != attribute.attr_type() {
                continue;
            }
            // Copied first: the value borrows the store, which `set` modifies.
            let value = OwnedValue::from(self.store.get(obj, old_attr));
            if value != OwnedValue::Unset {
                self.store
                    .set(new, attribute.id(), value.as_value())
                    .expect("a value of the same type");
            }
        }
        let mut moved = false;
        for reference in model.class(class).references() {
            let Some(old_ref) = old.reference(reference.name()) else {
                continue;
            };
            let old_reference = model.reference(old_ref);
            if old_reference.is_containment() != reference.is_containment() {
                continue;
            }
            let id = reference.id();
            if reference.is_containment() {
                for child in self.store.children(obj, old_ref).to_vec() {
                    if !model.is_subclass_of(self.store.class_of(child), reference.target())
                        || self.store.is_full(new, id)
                    {
                        continue;
                    }
                    self.store.detach(child);
                    let len = self.store.children(new, id).len();
                    self.store
                        .attach_at(new, id, len, child)
                        .expect("a child of a suitable class");
                    moved = true;
                }
            } else if model.is_subclass_of(old_reference.target(), reference.target()) {
                // Owned: the identifiers are read from the store they are added to.
                let kept: Vec<String> = self
                    .store
                    .link_full_names(obj, old_ref)
                    .into_iter()
                    .map(Cow::into_owned)
                    .collect();
                let limit = if reference.is_many() { kept.len() } else { 1 };
                for identifier in kept.into_iter().take(limit) {
                    self.store.add_unresolved(new, id, &identifier);
                }
            }
        }
        if !moved {
            let wrapper = model
                .class(class)
                .references()
                .iter()
                .find(|r| r.is_containment() && model.is_subclass_of(old_class, r.target()));
            if let Some(wrapper) = wrapper {
                self.store
                    .attach_at(new, wrapper.id(), 0, obj)
                    .expect("an empty reference that accepts the class");
                return Ok(new);
            }
        }
        self.store.delete_detached(obj);
        // The new object is the same one for what designates it in the document.
        if let Some(copy) = self.copies.values_mut().find(|copy| **copy == obj) {
            *copy = new;
        }
        Ok(new)
    }

    /// The parts of the draft that [`Edit::apply_drafts`](crate::document::Edit::apply_drafts)
    /// grafts, the names of its targets resolved in `source`, the document. `base`: the number
    /// of identifiers given by the document when the fragment comes in, by which those of its
    /// objects are shifted.
    pub(crate) fn into_parts(self, source: &Store, base: usize) -> DraftParts {
        let links = (self.named_targets(source).into_iter())
            .filter_map(|named| {
                Some(DraftLink {
                    obj: named.obj.shifted(base),
                    reference: named.reference,
                    position: named.position,
                    target: named.target?,
                })
            })
            .collect();
        let copies = (self.copies.iter())
            .filter(|&(_, &copy)| {
                self.store.is_alive(copy) && self.store.identifier_of(copy).is_some()
            })
            .map(|(&original, &copy)| (original, (copy.shifted(base), self.store.class_of(copy))))
            .collect();
        DraftParts {
            reference: self.reference,
            copies,
            links,
            fragment: self.into_fragment(),
        }
    }

    /// The reference whose content the draft holds, and the fragment of its objects, for
    /// [`Edit::append_draft`](crate::document::Edit::append_draft).
    ///
    /// # Panics
    /// If the draft holds a copy of an object of the document, which would be there twice: a
    /// programming error.
    pub(crate) fn into_new_objects(self) -> (RefId, Fragment) {
        assert!(self.copies.is_empty(), "a draft begun empty");
        (self.reference, self.into_fragment())
    }

    /// The fragment of the content, in order.
    fn into_fragment(mut self) -> Fragment {
        let heads = self.heads().to_vec();
        for &head in &heads {
            self.store.detach(head);
        }
        self.store.forget_root();
        let shape = Shape::of(self.store.model(), self.reference);
        Fragment::new(self.store, heads, shape)
    }

    /// Gives `obj` the default values of its class: it has no value yet.
    fn set_defaults(&mut self, obj: ObjectId) {
        let model = Arc::clone(self.store.model_arc());
        for (attr, value) in model.defaults_of(self.store.class_of(obj)) {
            self.store
                .set(obj, attr, value.as_value())
                .expect("a default value is checked against its type by the compilation");
        }
    }
}
