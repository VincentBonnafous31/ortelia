//! The modifiable copy of a branch of a document: the content of a containment reference of an
//! object, edited by a form before Apply (specification `form-contents`).
//!
//! A draft owns a store of its own, as a [`Fragment`] does: it never touches the store of the
//! document, which only the [`Document`](crate::Document) modifies. Its root stands in for the
//! object whose content is copied (the *holder*, without its values), so that every object of
//! the content has a container and the operations are those of children. Apply turns the draft
//! into a fragment ([`Draft::into_fragment`]), that [`Edit::replace`](crate::document::Edit::replace)
//! grafts in place of the branch.
//!
//! The non-containment references of the copied objects keep the identifier of their target,
//! as in an object read from a file: the resolution at the end of the transaction of Apply
//! links them again.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use crate::fragment::{Fragment, Shape};
use crate::metamodel::{AttrId, ClassId, RefId};
use crate::store::{ObjectId, Position, Store, StoreError};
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
    /// The copy of each object of the document copied, by its identifier in the document.
    copies: HashMap<ObjectId, ObjectId>,
}

impl Draft {
    /// Copies the content of the containment reference `reference` of `parent`, an object of
    /// `source`: the objects of the branch and their descendants, with their values, and their
    /// non-containment references as the identifiers of their targets.
    ///
    /// # Panics
    /// If `parent` does not exist or `reference` is not one of its containment references: a
    /// programming error.
    pub fn copy(source: &Store, parent: ObjectId, reference: RefId) -> Draft {
        let model = Arc::clone(source.model_arc());
        assert!(
            model.reference(reference).is_containment(),
            "not a containment"
        );
        let mut store = Store::new(Arc::clone(&model));
        let holder = store
            .create_root(source.class_of(parent))
            .expect("the class of an object is concrete");
        let mut copies = HashMap::new();
        // Breadth first: the children of a reference are created in their order, each at the
        // end of the list of its copied container.
        let mut queue: VecDeque<(ObjectId, ObjectId, RefId)> = source
            .children(parent, reference)
            .iter()
            .map(|&child| (child, holder, reference))
            .collect();
        while let Some((original, container, held_in)) = queue.pop_front() {
            let class = source.class_of(original);
            let copy = store
                .create_child(container, held_in, Position::End, class)
                .expect("the document holds the same objects");
            copies.insert(original, copy);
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
                    for identifier in source.link_identifiers(original, id) {
                        store.add_unresolved(copy, id, identifier);
                    }
                }
            }
        }
        Draft {
            store,
            holder,
            reference,
            copies,
        }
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
        // Checked here, not by the caller: an intent of an older frame may name a reference of
        // another class, which the store would refuse by a panic.
        let model = self.store.model();
        let owned = model.reference(reference).is_containment()
            && model.is_subclass_of(self.store.class_of(parent), reference.owner());
        if !owned || self.store.is_full(parent, reference) {
            return None;
        }
        let obj = self
            .store
            .create_child(parent, reference, Position::End, class)
            .ok()?;
        self.set_defaults(obj);
        Some(obj)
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
        self.store.detach(obj);
        self.store
            .attach_at(parent, reference, target, obj)
            .expect("a place of the same list");
        true
    }

    /// Gives a value to an attribute of `obj`, or removes it with [`Value::Unset`].
    pub fn set(&mut self, obj: ObjectId, attr: AttrId, value: Value<'_>) -> Result<(), StoreError> {
        self.store.set(obj, attr, value)
    }

    /// Makes the single non-containment reference `reference` of `obj` designate the object of
    /// identifier `identifier`, or empties it with `None`.
    pub fn set_target(&mut self, obj: ObjectId, reference: RefId, identifier: Option<&str>) {
        match identifier {
            Some(identifier) => self.store.add_unresolved(obj, reference, identifier),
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
                    .link_identifiers(obj, old_ref)
                    .into_iter()
                    .map(str::to_owned)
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
        Ok(new)
    }

    /// The fragment of the content, in order, for [`Edit::replace`](crate::document::Edit::replace)
    /// on the reference copied.
    pub fn into_fragment(mut self) -> Fragment {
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
