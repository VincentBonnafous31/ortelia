//! The document: the objects of an application, and the only way to modify them.
//!
//! A [`Document`] owns the [`Store`] of the application. Everyone may read it ([`Document::store`]);
//! only a transaction ([`Document::edit`]) modifies it, and records what it changed. The document
//! numbers its transactions: its *revision* goes up by one with each transaction that changed
//! something, and its *journal* keeps them, oldest first.
//!
//! The presentation does not subscribe to changes: it keeps the last revision it saw, compares it
//! with [`Document::revision`] (an integer comparison, at each frame), and reads
//! [`Document::changes_since`] when it moved. No observer is called during a modification, so
//! nothing tries to read the store while it is borrowed for writing.
//!
//! A source feeds a branch by a [`Fragment`] read apart, then grafted with [`Edit::replace`]: the
//! fragment's store is absorbed, not copied, and only the objects of the replaced branch die.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use crate::draft::{Draft, DraftParts};
use crate::fragment::{Fragment, Shape};
use crate::message::{ToUserMessage, UserMessage, internal_message};
use crate::metamodel::{AttrId, ClassId, Model, RefId};
use crate::store::{LinkRef, ObjectId, Position, Store, StoreError};
pub use crate::value::OwnedValue;
use crate::value::{Value, Values};

/// The owned content of a single non-containment reference, for the journal: a link to an
/// object, or the identifier kept by an unresolved reference. `None` (an `Option<OwnedLink>`)
/// stands for an empty reference, as `Option<T>` replaces a null pointer in C++.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnedLink {
    Object(ObjectId),
    /// The identifier kept by an unresolved reference. A value of the data: never in the log.
    Unresolved(String),
}

impl From<LinkRef<'_>> for OwnedLink {
    fn from(link: LinkRef<'_>) -> OwnedLink {
        match link {
            LinkRef::Object(target) => OwnedLink::Object(target),
            LinkRef::Unresolved(text) => OwnedLink::Unresolved(text.to_owned()),
        }
    }
}

/// A branch of the tree of objects: the root itself, or a containment reference of an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Root,
    Reference { parent: ObjectId, reference: RefId },
}

/// Where an object is: at the position `index` of a containment reference (0 in a single one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub parent: ObjectId,
    pub reference: RefId,
    pub index: usize,
}

/// One change of a transaction.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// An attribute changed value. `old` or `new` is [`OwnedValue::Unset`] for a value absent
    /// before or after.
    Set {
        obj: ObjectId,
        attr: AttrId,
        old: OwnedValue,
        new: OwnedValue,
    },
    /// An object was created, empty, at position `index` of the reference (0 in a single
    /// reference). Its values follow as [`Change::Set`]s.
    Created {
        obj: ObjectId,
        class: ClassId,
        parent: ObjectId,
        reference: RefId,
        index: usize,
    },
    /// An object was deleted with its descendants; `index` is its position before the
    /// deletion. In a batch deletion, every index is the position before the batch: to replay
    /// them, take them from the largest position to the smallest.
    Deleted {
        obj: ObjectId,
        parent: ObjectId,
        reference: RefId,
        index: usize,
    },
    /// A single non-containment reference changed: its old and new content, `None` for an
    /// empty reference.
    Linked {
        obj: ObjectId,
        reference: RefId,
        old: Option<OwnedLink>,
        new: Option<OwnedLink>,
    },
    /// An entry was removed from a list of non-containment references: `index` is its position
    /// before the removal, in the list as the previous changes of the transaction left it, so
    /// that replaying the changes in order makes them again.
    Unlinked {
        obj: ObjectId,
        reference: RefId,
        index: usize,
        old: OwnedLink,
    },
    /// A link to `target` was added at the end of a list of non-containment references.
    LinkAdded {
        obj: ObjectId,
        reference: RefId,
        target: ObjectId,
    },
    /// The content of a branch was replaced. `objects` are its new objects, in order; the old
    /// ones are dead ([`Store::is_alive`]).
    Replaced {
        target: Target,
        objects: Vec<ObjectId>,
    },
    /// Objects read from a fragment, with their descendants and values, were put at the end of
    /// the list `reference` of `parent` (see [`Edit::append`]).
    Appended {
        parent: ObjectId,
        reference: RefId,
        objects: Vec<ObjectId>,
    },
    /// An object went, with its content, from a place to another: it is the same object. `from`
    /// is its position before the move, `to` its position after it.
    ///
    /// [`Edit::enclose`] and [`Edit::replace_by_child`] put an object in the place of another:
    /// between their two changes, a single reference holds both, each at the position 0. The
    /// one case where the changes cannot be made again one by one.
    Moved {
        obj: ObjectId,
        from: Place,
        to: Place,
    },
}

/// The changes of a transaction, in the order of its operations.
#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    /// The revision of the document after this transaction.
    pub revision: u64,
    pub changes: Vec<Change>,
    /// The links made by the resolution at the end of the transaction, outside its changes:
    /// the object that holds each reference, and its target. Its file holds the identifier of
    /// the target already, as its unresolved reference did: a source is not modified by them.
    pub resolved: Vec<(ObjectId, ObjectId)>,
}

/// The objects of an application, under one root, with their revision and their journal.
///
/// The document of an application that declares no class of root has no object, and never gets
/// one ([`Document::without_root`]): its store can be read, and nothing can be done to it.
#[derive(Debug)]
pub struct Document {
    // The root is the store's: `Store::root`.
    store: Store,
    /// The class given at creation: a fragment that replaces the root has its shape. `None`
    /// for a document without root.
    root_class: Option<ClassId>,
    revision: u64,
    /// Oldest first; one transaction per revision since 0.
    journal: Vec<Transaction>,
    /// `true` if a transaction resolves the references left unresolved when it ends (the
    /// default); suspended while an application opens (see [`Document::set_resolve_on_edit`]).
    resolve_on_edit: bool,
}

/// The message of the panic of what needs a root in a document without root.
const NO_ROOT: &str = "the document has a root: the application declares its class";

impl Document {
    /// A document whose root is a new, empty object of class `root`. Its revision is 0 and its
    /// journal is empty.
    pub fn new(model: Arc<Model>, root: ClassId) -> Result<Document, StoreError> {
        Document::starting_at(model, root, 0)
    }

    /// A document like [`Document::new`], whose revision starts at `revision` instead of 0: its
    /// first transaction gives `revision + 1`. A document rebuilt from scratch to replace another
    /// (the document of the problems) continues the revisions of the one it replaces, so that a
    /// view that kept the last revision it saw recognises a new content.
    pub fn starting_at(
        model: Arc<Model>,
        root: ClassId,
        revision: u64,
    ) -> Result<Document, StoreError> {
        let mut store = Store::new(model);
        store.create_root(root)?;
        Ok(Document::of_store(store, Some(root), revision))
    }

    /// The document, without object, of an application that declares no class of root.
    pub fn without_root(model: Arc<Model>) -> Document {
        Document::of_store(Store::new(model), None, 0)
    }

    /// The document of `store`, filled apart, whose root, if it has one, is of class
    /// `root_class` or of a subclass (see [`crate::convert`]): its revision is `revision`, its
    /// journal is empty.
    pub(crate) fn of_store(store: Store, root_class: Option<ClassId>, revision: u64) -> Document {
        Document {
            store,
            root_class,
            revision,
            journal: Vec::new(),
            resolve_on_edit: true,
        }
    }

    /// The objects alone, for the tests that fill a store as a reader does.
    #[cfg(test)]
    pub(crate) fn into_store(self) -> Store {
        self.store
    }

    /// The shape of a branch of this document: what a fragment must have to replace its
    /// content.
    pub fn shape_of(&self, target: Target) -> Shape {
        match target {
            Target::Root => Shape::root(self.root_class.expect(NO_ROOT)),
            Target::Reference { reference, .. } => Shape::of(self.model(), reference),
        }
    }

    /// The objects, to read them. A modification goes through a transaction
    /// ([`Document::edit`]).
    ///
    /// Outside this crate, the methods that modify a [`Store`] are not visible: even with a
    /// `&mut Store`, the code below does not compile (error E0624, private method), so that no
    /// modification escapes the journal.
    ///
    /// ```compile_fail,E0624
    /// use ortelia_model::metamodel::AttrId;
    /// use ortelia_model::store::{ObjectId, Store};
    /// use ortelia_model::value::Value;
    ///
    /// fn modify(store: &mut Store, obj: ObjectId, attr: AttrId) {
    ///     let _ = store.set(obj, attr, Value::Int(1));
    /// }
    /// ```
    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn model(&self) -> &Model {
        self.store.model()
    }

    /// The root object. It changes only when a fragment replaces it ([`Edit::replace`]).
    ///
    /// # Panics
    ///
    /// If the document has no root ([`Document::without_root`]): what needs it (a source, a view
    /// with data, a creation) is refused when `app.json` is checked. Elsewhere, read
    /// `store().root()`.
    pub fn root(&self) -> ObjectId {
        self.store.root().expect(NO_ROOT)
    }

    /// The current revision: 0 at creation, then one more for each transaction that changed
    /// something.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Refuses `fragment` if it was built with another model than that of the document, or
    /// has not the shape `expected`.
    fn check_fragment(&self, fragment: &Fragment, expected: Shape) -> Result<(), IntegrateError> {
        if !Arc::ptr_eq(fragment.store().model_arc(), self.store.model_arc()) {
            return Err(IntegrateError::OtherModel);
        }
        if fragment.shape() != expected {
            let model = self.store.model();
            return Err(IntegrateError::WrongShape {
                expected: expected.describe(model),
                found: fragment.shape().describe(model),
            });
        }
        Ok(())
    }

    /// Every transaction since the creation of the document, oldest first.
    pub fn journal(&self) -> &[Transaction] {
        &self.journal
    }

    /// The transactions after revision `revision`, oldest first. Empty when `revision` is the
    /// current revision.
    pub fn changes_since(&self, revision: u64) -> &[Transaction] {
        // The journal is sorted by revision: a binary search finds the first one after it.
        let start = self.journal.partition_point(|t| t.revision <= revision);
        &self.journal[start..]
    }

    /// Begins a transaction. Its operations apply at once; the transaction is recorded when the
    /// returned [`Edit`] is dropped, at the end of its scope or by `drop(edit)`.
    ///
    /// The `Edit` borrows the document mutably, like a `std::lock_guard` holds its mutex: while
    /// it lives, the document cannot be read (the compiler refuses `document.store()`: *cannot
    /// borrow `document` as immutable because it is also borrowed as mutable*). Read through
    /// [`Edit::store`] during the transaction, or drop the `Edit` first.
    pub fn edit(&mut self) -> Edit<'_> {
        Edit {
            document: self,
            changes: Vec::new(),
        }
    }

    /// Resolves the unresolved non-containment references of the whole document: an identifier
    /// carried by a single object of the target class (or of a subclass) becomes a link to it;
    /// the others stay unresolved. Returns the number of references left unresolved.
    ///
    /// Every transaction that changed something does it when it ends (see [`Edit`]), unless
    /// this is suspended ([`Document::set_resolve_on_edit`]). The only modification of the store outside a
    /// transaction: neither the revision nor the journal change, since the files written stay
    /// the same (a link is written by the identifier it was read from).
    pub fn resolve_links(&mut self) -> usize {
        self.store.resolve_links().left
    }

    /// Suspends (`false`) or restores (`true`, the default) the resolution at the end of each
    /// transaction. An application suspends it while its sources are read, then resolves once
    /// after the last one: an identifier carried by objects of two sources is then ambiguous,
    /// whereas the first source would have resolved it to its own object.
    pub fn set_resolve_on_edit(&mut self, on: bool) {
        self.resolve_on_edit = on;
    }
}

/// `true` if two values are the same, as the document compares them before recording a change
/// (and a form before counting one). Floats are compared by their bits rather than by `==`, which
/// says `0.0 == -0.0` (a change would be lost) and `NaN != NaN` (a set without effect would be
/// recorded).
pub fn same_value(a: &Value<'_>, b: &Value<'_>) -> bool {
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
        (Value::List(x), Value::List(y)) => same_list(*x, *y),
        _ => a == b,
    }
}

// Apart, so that the comparison of two single values is not recursive and can be inlined.
#[inline(never)]
fn same_list(a: Values<'_>, b: Values<'_>) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(a, b)| same_value(&a, &b))
}

/// A transaction in progress: a guard that modifies the document and records its changes.
///
/// An operation refused with a [`StoreError`] changes nothing and records nothing; the operations
/// before it in the same transaction stay applied (there is no rollback).
#[derive(Debug)]
pub struct Edit<'a> {
    document: &'a mut Document,
    changes: Vec<Change>,
}

impl Edit<'_> {
    /// The objects, as modified so far by this transaction.
    pub fn store(&self) -> &Store {
        &self.document.store
    }

    /// The root object.
    pub fn root(&self) -> ObjectId {
        self.document.root()
    }

    /// Creates an empty object of class `class` in the containment reference `reference` of
    /// `parent`, as [`Store`] does, and records [`Change::Created`].
    pub fn create_child(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        position: Position,
        class: ClassId,
    ) -> Result<ObjectId, StoreError> {
        let store = &mut self.document.store;
        let index = match position {
            Position::At(index) => index,
            Position::End => store.children(parent, reference).len(),
        };
        let obj = store.create_child(parent, reference, position, class)?;
        self.changes.push(Change::Created {
            obj,
            class,
            parent,
            reference,
            index,
        });
        Ok(obj)
    }

    /// Gives `obj` the default value of each attribute of its class that declares one (see
    /// [`Model::defaults_of`]), by [`Edit::set`]: one [`Change::Set`] each, in this
    /// transaction. An attribute that already has a value keeps it. Called by the creation of an
    /// object by the user, never by the reading of a file: an object read stays as its file
    /// describes it.
    ///
    /// # Panics
    /// If `obj` is deleted: a programming error. The values themselves cannot be refused, the
    /// compilation of the model checked each one against the type of its attribute.
    pub fn set_defaults(&mut self, obj: ObjectId) {
        // A shared pointer to the model, like a `std::shared_ptr` copy: the model stays readable
        // while the store, which owns another pointer to it, is modified.
        let model = Arc::clone(self.document.store.model_arc());
        let class = self.document.store.class_of(obj);
        for (attr, value) in model.defaults_of(class) {
            if self.document.store.get(obj, attr) == Value::Unset {
                self.set(obj, attr, value.as_value())
                    .expect("a default value is checked against its type by the compilation");
            }
        }
    }

    /// Gives a value to an attribute, or removes it with [`Value::Unset`], and records
    /// [`Change::Set`] with the old and the new value. Giving the value the attribute already
    /// has records nothing. The values of an attribute that has several are given together, as a
    /// list that replaces them all: one change.
    pub fn set(&mut self, obj: ObjectId, attr: AttrId, value: Value<'_>) -> Result<(), StoreError> {
        let value = value.or_unset();
        let store = &mut self.document.store;
        let current = store.get(obj, attr);
        if same_value(&current, &value) {
            return Ok(());
        }
        // Copied before the store changes: `current` borrows it.
        let old = OwnedValue::from(current);
        store.set(obj, attr, value)?;
        self.changes.push(Change::Set {
            obj,
            attr,
            old,
            new: OwnedValue::from(value),
        });
        Ok(())
    }

    /// Gives a single non-containment reference of `obj` the target `target`, or empties it with
    /// `None`, and records [`Change::Linked`] with the old and the new link. Giving the link the
    /// reference already has records nothing; an unresolved reference is always changed, even
    /// if `target` now carries its identifier. A deleted target, or one that does not conform to
    /// the target class, is refused.
    ///
    /// # Panics
    /// If the reference is a containment reference or a list: a programming error.
    pub fn set_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        target: Option<ObjectId>,
    ) -> Result<(), StoreError> {
        let store = &mut self.document.store;
        let old = store.link(obj, reference).map(OwnedLink::from);
        let new = target.map(OwnedLink::Object);
        if old == new {
            return Ok(());
        }
        store.set_link(obj, reference, target)?;
        self.changes.push(Change::Linked {
            obj,
            reference,
            old,
            new,
        });
        Ok(())
    }

    /// Moves the link of the single non-containment reference `reference`, resolved or not, from
    /// `from` to `to`, whose own link it replaces, and records [`Change::Linked`] for both. Nothing
    /// changes if `from` has none.
    ///
    /// # Panics
    /// If the reference is a containment reference or a list: a programming error.
    pub fn move_link(
        &mut self,
        from: ObjectId,
        to: ObjectId,
        reference: RefId,
    ) -> Result<(), StoreError> {
        let store = &mut self.document.store;
        let Some(link) = store.link(from, reference).map(OwnedLink::from) else {
            return Ok(());
        };
        match link {
            OwnedLink::Object(target) => self.set_link(to, reference, Some(target))?,
            OwnedLink::Unresolved(ref identifier) => {
                let old = store.link(to, reference).map(OwnedLink::from);
                store.add_unresolved(to, reference, identifier);
                self.changes.push(Change::Linked {
                    obj: to,
                    reference,
                    old,
                    new: Some(link),
                });
            }
        }
        self.set_link(from, reference, None)
    }

    /// Adds a link to `target` at the end of a list of non-containment references of `obj`, and
    /// records [`Change::LinkAdded`]. A deleted target, or one that does not conform to the target
    /// class, is refused.
    ///
    /// # Panics
    /// If the reference is not a list of non-containment references: a programming error.
    pub fn add_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        target: ObjectId,
    ) -> Result<(), StoreError> {
        (self.document.store).push_link(obj, reference, target)?;
        self.changes.push(Change::LinkAdded {
            obj,
            reference,
            target,
        });
        Ok(())
    }

    /// Removes the entry at position `index` of a list of non-containment references of `obj`,
    /// and records [`Change::Unlinked`]. A position past the end of the list is refused
    /// ([`StoreError::PositionOutOfRange`]) without recording anything.
    ///
    /// # Panics
    /// If the reference is not a list of non-containment references: a programming error.
    pub fn remove_link(
        &mut self,
        obj: ObjectId,
        reference: RefId,
        index: usize,
    ) -> Result<(), StoreError> {
        let old = OwnedLink::from(self.document.store.remove_link(obj, reference, index)?);
        self.changes.push(Change::Unlinked {
            obj,
            reference,
            index,
            old,
        });
        Ok(())
    }

    /// Takes away from a non-containment reference of `obj` every link to an object of
    /// `targets`: a single reference that designates one becomes empty ([`Change::Linked`]), and
    /// each entry of a list that designates one is removed ([`Change::Unlinked`]), from the last
    /// to the first, so that each recorded position is that of the list as it was read. Unresolved
    /// references, which designate no object, stay. Before the deletion of `targets`, this
    /// empties the references instead of leaving them unresolved.
    ///
    /// # Panics
    /// If the reference is a containment reference: a programming error.
    pub fn unlink_targets(&mut self, obj: ObjectId, reference: RefId, targets: &HashSet<ObjectId>) {
        let store = &self.document.store;
        let designated =
            |link: &LinkRef<'_>| matches!(link, LinkRef::Object(t) if targets.contains(t));
        if store.model().reference(reference).is_many() {
            let positions: Vec<usize> = store
                .links(obj, reference)
                .iter()
                .enumerate()
                .filter(|(_, link)| designated(link))
                .map(|(index, _)| index)
                .collect();
            for index in positions.into_iter().rev() {
                self.remove_link(obj, reference, index)
                    .expect("position read from the list");
            }
        } else if store.link(obj, reference).as_ref().is_some_and(designated) {
            self.set_link(obj, reference, None)
                .expect("emptying a reference cannot fail");
        }
    }

    /// Deletes several objects and their descendants like [`Edit::delete_many`], after taking
    /// away from each reference of `clear` its links to `targets` ([`Edit::unlink_targets`]),
    /// in the same transaction: the references emptied instead of left unresolved, as a deletion
    /// does with the others. `clear` and `targets` come from [`Store::referrers`], the
    /// references the caller keeps (those of a read-only source) left out of `clear`.
    ///
    /// Nothing changes, not even a link, if one of the objects is the root.
    pub fn delete_many_clearing(
        &mut self,
        objs: &[ObjectId],
        clear: &[(ObjectId, RefId)],
        targets: &HashSet<ObjectId>,
    ) -> Result<(), StoreError> {
        // Checked before any link is taken away: there is no rollback.
        if objs.contains(&self.document.root()) {
            return Err(StoreError::RootNotDeletable);
        }
        for &(obj, reference) in clear {
            self.unlink_targets(obj, reference, targets);
        }
        self.delete_many(objs)
    }

    /// The place of `obj`; `None` for the root.
    fn place_of(&self, obj: ObjectId) -> Option<Place> {
        let (parent, reference, index) = self.store().rank_of(obj)?;
        Some(Place {
            parent,
            reference,
            index,
        })
    }

    /// Moves `obj`, with its content, to the position `index` of the containment reference
    /// `reference` of `parent`, counted without `obj` itself, and records [`Change::Moved`],
    /// unless it is there already. The object stays the same: its identifier, its values and the
    /// references that designate it.
    ///
    /// `false`, and nothing changes, if that place does not suit it (see
    /// [`Store::can_move_to`]) or is past the end of the list.
    ///
    /// # Panics
    /// If `obj` or `parent` is deleted: a programming error.
    pub fn move_to(
        &mut self,
        obj: ObjectId,
        parent: ObjectId,
        reference: RefId,
        index: usize,
    ) -> bool {
        let Some(from) = self.place_of(obj) else {
            return false;
        };
        let to = Place {
            parent,
            reference,
            index,
        };
        if from == to {
            return true;
        }
        let moved = (self.document.store).move_to(obj, parent, reference, index);
        if moved {
            self.changes.push(Change::Moved { obj, from, to });
        }
        moved
    }

    /// Puts in the place of `obj` a new, empty object of class `class`, which holds it in its
    /// containment reference `reference`. Records [`Change::Created`], then [`Change::Moved`].
    /// Returns the new object; `None`, and nothing changes, for the root, or if one of the two
    /// does not suit its place.
    pub fn enclose(&mut self, obj: ObjectId, class: ClassId, reference: RefId) -> Option<ObjectId> {
        let at = self.place_of(obj)?;
        let store = self.store();
        let suits = !store.model().class(class).is_abstract()
            && store.suits(class, store.class_of(at.parent), at.reference)
            && store.suits(store.class_of(obj), class, reference);
        if !suits {
            return None;
        }
        let single = !store.model().reference(at.reference).is_many();
        let store = &mut self.document.store;
        store.detach(obj);
        let new = store
            .create_child(at.parent, at.reference, Position::At(at.index), class)
            .expect("the place just left");
        store
            .attach_at(new, reference, 0, obj)
            .expect("an empty reference that suits it");
        self.changes.push(Change::Created {
            obj: new,
            class,
            parent: at.parent,
            reference: at.reference,
            index: at.index,
        });
        self.changes.push(Change::Moved {
            obj,
            from: Place {
                index: if single { 0 } else { at.index + 1 },
                ..at
            },
            to: Place {
                parent: new,
                reference,
                index: 0,
            },
        });
        Some(new)
    }

    /// Puts `child` in the place of the object that holds it, which is deleted with the rest of
    /// its content: the reverse of [`Edit::enclose`]. Records [`Change::Moved`], then
    /// [`Change::Deleted`]. `false`, and nothing changes, if `child` does not suit that place,
    /// or if its container is the root.
    pub fn replace_by_child(&mut self, child: ObjectId) -> bool {
        let Some(from) = self.place_of(child) else {
            return false;
        };
        let holder = from.parent;
        let Some(at) = self.place_of(holder) else {
            return false;
        };
        let store = self.store();
        if !store.suits(
            store.class_of(child),
            store.class_of(at.parent),
            at.reference,
        ) {
            return false;
        }
        let single = !store.model().reference(at.reference).is_many();
        let store = &mut self.document.store;
        store.detach(child);
        store.detach(holder);
        store
            .attach_at(at.parent, at.reference, at.index, child)
            .expect("the place just left");
        store.delete_detached(holder);
        self.changes.push(Change::Moved {
            obj: child,
            from,
            to: at,
        });
        self.changes.push(Change::Deleted {
            obj: holder,
            parent: at.parent,
            reference: at.reference,
            index: if single { 0 } else { at.index + 1 },
        });
        true
    }

    /// Deletes an object and its descendants, and records [`Change::Deleted`]. The root cannot
    /// be deleted ([`StoreError::RootNotDeletable`]).
    pub fn delete(&mut self, obj: ObjectId) -> Result<(), StoreError> {
        if obj == self.document.root() {
            return Err(StoreError::RootNotDeletable);
        }
        // The path of a single object: no set to build, unlike `delete_many`.
        let (parent, reference, index) = self.document.store.delete(obj);
        self.changes.push(Change::Deleted {
            obj,
            parent,
            reference,
            index,
        });
        Ok(())
    }

    /// Deletes several objects and their descendants, filtering each list once, and records one
    /// [`Change::Deleted`] per object removed from its container (see [`Store::delete_many`]).
    /// Nothing is deleted if one of them is the root.
    pub fn delete_many(&mut self, objs: &[ObjectId]) -> Result<(), StoreError> {
        if objs.contains(&self.document.root()) {
            return Err(StoreError::RootNotDeletable);
        }
        let deleted = self.document.store.delete_many(objs);
        self.changes
            .extend(
                deleted
                    .into_iter()
                    .map(|(obj, parent, reference, index)| Change::Deleted {
                        obj,
                        parent,
                        reference,
                        index,
                    }),
            );
        Ok(())
    }

    /// Replaces the content of a branch with the objects of a fragment, in their order, and
    /// records a single [`Change::Replaced`].
    ///
    /// The fragment must have the shape of the branch ([`Document::shape_of`]), hold an object
    /// for the root, and have been built with the model of the document; otherwise nothing
    /// changes. The old objects of the branch and their descendants are deleted. The fragment's
    /// objects are moved into the document's store, not copied, and get new identifiers, never
    /// given before; the identifiers of the other branches stay valid.
    pub fn replace(&mut self, target: Target, fragment: Fragment) -> Result<(), IntegrateError> {
        let document = &mut *self.document;
        document.check_fragment(&fragment, document.shape_of(target))?;
        if target == Target::Root && fragment.heads().is_empty() {
            return Err(IntegrateError::EmptyRoot);
        }

        let (store, heads) = fragment.into_parts();
        if let Target::Reference { parent, reference } = target {
            document.store.clear_reference(parent, reference);
        }
        let heads = document.store.absorb(store, heads);
        match target {
            // A single shape: one head, checked above.
            Target::Root => document.store.replace_root(heads[0]),
            Target::Reference { parent, reference } => {
                document.store.attach(parent, reference, heads.clone());
            }
        }
        self.changes.push(Change::Replaced {
            target,
            objects: heads,
        });
        Ok(())
    }

    /// Grafts the drafts of several contents of `parent`, each in place of the branch it copied,
    /// and records a [`Change::Replaced`] per draft.
    ///
    /// The references keep their targets, even renamed in a draft: a reference of the document
    /// or of a draft that designated an object copied designates the object that takes its
    /// place. That of an object removed from its draft, or whose identifier was emptied, becomes
    /// unresolved, with the name the object had. As the links made by a resolution, these links are not changes of the journal.
    ///
    /// Nothing changes if one of the drafts was made with another model or for another shape.
    ///
    /// # Panics
    /// If `parent` does not hold the reference of a draft: a programming error.
    pub fn apply_drafts(
        &mut self,
        parent: ObjectId,
        drafts: Vec<Draft>,
    ) -> Result<(), IntegrateError> {
        // Without content changed, no walk of the references of the document.
        if drafts.is_empty() {
            return Ok(());
        }
        let document = &mut *self.document;
        // The names of the targets are resolved before anything changes.
        let mut base = document.store.ids_given();
        let mut parts: Vec<DraftParts> = Vec::with_capacity(drafts.len());
        for draft in drafts {
            let part = draft.into_parts(&document.store, base);
            base += part.fragment.store().ids_given();
            parts.push(part);
        }
        for part in &parts {
            let target = Target::Reference {
                parent,
                reference: part.reference,
            };
            document.check_fragment(&part.fragment, document.shape_of(target))?;
        }
        let store = &mut document.store;
        // A shared pointer to the model, read while the store changes.
        let model = Arc::clone(store.model_arc());
        let replaced: HashSet<ObjectId> = (parts.iter())
            .flat_map(|part| store.children(parent, part.reference))
            .flat_map(|&head| store.descendants(head))
            .collect();
        // The object that takes the place of each one, and its class.
        let moved: HashMap<ObjectId, (ObjectId, ClassId)> = (parts.iter())
            .flat_map(|part| part.copies.iter().copied())
            .collect();
        // Before the copies come in, whose names would be homonyms of those of the originals. A
        // copy of another class may no longer suit a reference: it is removed for this one.
        if model.has_links() {
            store.unlink(|target, class| {
                let suits = |&(_, copy): &(_, ClassId)| model.is_subclass_of(copy, class);
                replaced.contains(&target) && !moved.get(&target).is_some_and(suits)
            });
        }
        let mut links = Vec::new();
        let mut grafts = Vec::with_capacity(parts.len());
        for part in parts {
            links.extend(part.links);
            let (objects, heads) = part.fragment.into_parts();
            grafts.push((part.reference, store.absorb(objects, heads)));
        }
        if model.has_links() {
            store.relink(|target| moved.get(&target).map(|&(new, _)| new));
            for link in links {
                let target = match moved.get(&link.target) {
                    Some(&(new, _)) => new,
                    // Removed from its draft, or without a name now: the former name stays.
                    None if replaced.contains(&link.target) => continue,
                    None => link.target,
                };
                if store.check_link_target(link.reference, target).is_ok() {
                    store.resolve_link(link.obj, link.reference, link.position, target);
                }
            }
        }
        for (reference, heads) in grafts {
            store.clear_reference(parent, reference);
            store.attach(parent, reference, heads.clone());
            self.changes.push(Change::Replaced {
                target: Target::Reference { parent, reference },
                objects: heads,
            });
        }
        Ok(())
    }

    /// Puts the objects of a fragment at the end of the containment list `reference` of
    /// `parent`, in their order, and records a single [`Change::Appended`]: a branch that grows
    /// by whole objects, without touching the objects already there (the models imported, one
    /// per file). Returns the objects put.
    ///
    /// The fragment must have been built with the model of the document, and have the shape of
    /// one object of the type of the list ([`Shape::of`] of a single reference); otherwise
    /// nothing changes. As for [`Edit::replace`], its objects are moved, with new identifiers.
    ///
    /// # Panics
    /// If `reference` is not a containment list of the class of `parent`: a programming error.
    pub fn append(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        fragment: Fragment,
    ) -> Result<Vec<ObjectId>, IntegrateError> {
        let one = Shape {
            many: false,
            ..Shape::of(self.document.store.model(), reference)
        };
        self.append_of_shape(parent, reference, one, fragment)
    }

    /// Puts the objects of a draft begun empty ([`Draft::empty`]) at the end of the containment
    /// list of `parent` that it is for, and records a single [`Change::Appended`]. Returns the
    /// objects put.
    ///
    /// The objects already there keep their identity, unlike [`Edit::apply_drafts`], which
    /// replaces the whole branch: a target chosen in a form stays the same object. The targets of
    /// the new objects, kept by full name, are linked at the end of the transaction, like any
    /// reference left unresolved. Nothing changes if the draft was made with another model.
    ///
    /// # Panics
    /// If the draft holds a copy of an object of the document, or if its reference is not a
    /// containment list of the class of `parent`: a programming error.
    pub fn append_draft(
        &mut self,
        parent: ObjectId,
        draft: Draft,
    ) -> Result<Vec<ObjectId>, IntegrateError> {
        let (reference, fragment) = draft.into_new_objects();
        let shape = Shape::of(self.document.store.model(), reference);
        self.append_of_shape(parent, reference, shape, fragment)
    }

    /// [`Edit::append`], for a fragment of shape `shape`.
    fn append_of_shape(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        shape: Shape,
        fragment: Fragment,
    ) -> Result<Vec<ObjectId>, IntegrateError> {
        let document = &mut *self.document;
        let def = document.store.model().reference(reference);
        assert!(
            def.is_containment() && def.is_many(),
            "objects are appended to a containment list"
        );
        document.check_fragment(&fragment, shape)?;
        let (store, heads) = fragment.into_parts();
        let heads = document.store.absorb(store, heads);
        let end = document.store.children(parent, reference).len();
        for (index, &head) in (end..).zip(&heads) {
            document
                .store
                .attach_at(parent, reference, index, head)
                .expect("an object of the type of the list goes at its end");
        }
        self.changes.push(Change::Appended {
            parent,
            reference,
            objects: heads.clone(),
        });
        Ok(heads)
    }

    /// Empties a branch, as a new source starts it, and records a single [`Change::Replaced`]:
    /// a list is left without object; a single reference or the root get a new head object, of
    /// the class of the reference or of the root, with its default values
    /// ([`Edit::set_defaults`]). A single reference whose class is abstract is left empty: which
    /// subclass to create is not known. Returns the new head, if any.
    ///
    /// As for [`Edit::replace`], the old objects are deleted with their descendants, and the
    /// links to them become unresolved references.
    pub fn reset(&mut self, target: Target) -> Option<ObjectId> {
        // A shared pointer to the model, read while the store changes.
        let model = Arc::clone(self.document.store.model_arc());
        let root = self.document.root();
        let store = &mut self.document.store;
        let head = match target {
            Target::Root => {
                let class = store.class_of(root);
                let head = store
                    .create_head(class, class)
                    .expect("the root of a document is of a concrete class");
                store.replace_root(head);
                Some(head)
            }
            Target::Reference { parent, reference } => {
                store.clear_reference(parent, reference);
                let def = model.reference(reference);
                let class = def.target();
                (!def.is_many() && !model.class(class).is_abstract()).then(|| {
                    store
                        .create_child(parent, reference, Position::End, class)
                        .expect("an empty single reference takes an object of its class")
                })
            }
        };
        self.changes.push(Change::Replaced {
            target,
            objects: head.into_iter().collect(),
        });
        if let Some(head) = head {
            self.set_defaults(head);
        }
        head
    }
}

/// Why a fragment cannot replace the content of a branch. The document is left unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrateError {
    /// The fragment was built for another type or multiplicity than those of the branch.
    WrongShape { expected: String, found: String },
    /// A fragment for the root holds no object: a document always has a root.
    EmptyRoot,
    /// The fragment was built with another model than the document's.
    OtherModel,
}

impl fmt::Display for IntegrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IntegrateError::WrongShape { expected, found } => write!(
                f,
                "the branch holds {expected}, but the fragment was read for {found}"
            ),
            IntegrateError::EmptyRoot => write!(f, "the fragment for the root holds no object"),
            IntegrateError::OtherModel => {
                write!(f, "the fragment was built with another model")
            }
        }
    }
}

impl std::error::Error for IntegrateError {}

/// Cannot happen for a source checked against the model: an internal error, in English.
impl ToUserMessage for IntegrateError {
    fn user_message(&self) -> UserMessage {
        internal_message(self)
    }
}

/// Records the transaction, if it changed something, then resolves the references it left
/// unresolved, if any: a target created, created again or renamed is designated at once.
/// Outside the journal, as at the opening (see [`Document::resolve_links`]); nothing is done
/// when no reference is unresolved, or while the resolution is suspended.
impl Drop for Edit<'_> {
    fn drop(&mut self) {
        if self.changes.is_empty() {
            return;
        }
        let document = &mut *self.document;
        document.revision += 1;
        let resolved = if document.resolve_on_edit {
            document.store.resolve_links().links
        } else {
            Vec::new()
        };
        document.journal.push(Transaction {
            revision: document.revision,
            changes: std::mem::take(&mut self.changes),
            resolved,
        });
    }
}

#[cfg(test)]
mod tests;
