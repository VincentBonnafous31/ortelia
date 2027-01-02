//! The object store: the objects of an application, whose model is only known at run time.
//!
//! One block of typed values per object, the same principle as EMF's `DynamicEObjectImpl`,
//! which keeps its values in an array of its own:
//!
//! ```text
//!  objects: Vec<Option<Entry>>       Entry { class, container, slots: Box<[Slot]> }
//!                                                                 |
//!                                    +-----------+-----------+----v------+-----------+
//!                                    | Str  16 B | Date 16 B | Float 16B | Many 16 B |
//!                                    +-----------+-----------+-----------+-----------+
//! ```
//!
//! A slot is an enum of 16 bytes (8 of value, plus the tag and the alignment): attributes first,
//! then references. One allocation per object; deleting an object frees its block. Texts live
//! in the string arena ([`StringArena`]), dates are encoded by [`value`](crate::value). The
//! values of an attribute that has several live in a table of lists, the slot giving the number of
//! its list: an attribute with one value costs nothing more.
//!
//! A non-containment reference holds links: the identifier of the designated object, or, before
//! it is resolved or once its target is deleted, the text of the identifier read (an
//! *unresolved* reference, like a proxy of EMF). A link never contains its target: the walks of
//! the containment tree ignore them.
//!
//! This layout was chosen by the S1 trial (`docs/historique.md`), against a heap of
//! contiguous records: it is faster to navigate, at the cost of more memory.

mod absorb;
mod links;
mod moves;

pub use links::{Designations, Referrers};

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, OnceLock};

use crate::message::{ToUserMessage, UserMessage, internal_message};
use crate::metamodel::{AttrId, ClassId, Model, RefId};
use crate::strings::{StrRef, StringArena};
use crate::value::{
    Codes, Value, Values, decode_date, decode_datetime, encode, encode_date, encode_datetime,
    fits_type,
};

/// Identifier of an object: its index in the object table. Stable during the session, and never
/// reused, even after the object is deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId(u32);

impl ObjectId {
    /// Position in the object table, in creation order.
    pub fn index(self) -> usize {
        self.0 as usize
    }

    /// The identifier that this one becomes in a store that absorbs its own (see
    /// [`Store::absorb`]), which has given `by` identifiers before.
    pub(crate) fn shifted(self, by: usize) -> ObjectId {
        ObjectId::from_index(self.index() + by)
    }

    /// Identifier of the object table entry `index`.
    ///
    /// # Panics
    /// If `index` does not fit in 32 bits.
    fn from_index(index: usize) -> ObjectId {
        ObjectId(u32::try_from(index).expect("too many objects"))
    }

    /// An identifier for the samples of the messages (feature `test-support`).
    #[cfg(feature = "test-support")]
    pub fn sample() -> ObjectId {
        ObjectId(0)
    }
}

/// Where a new child goes in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// After the last child.
    End,
    /// At this index: the children from this index on move one place down.
    At(usize),
}

/// An error that the caller can handle: the store is left unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// An abstract class cannot be instantiated.
    AbstractClass { class: String },
    /// The class is neither the type of the reference nor one of its subclasses.
    NonConformingClass { class: String, expected: String },
    /// A single reference already holds a child.
    ReferenceAlreadySet { reference: String },
    /// The value does not have the type of the attribute, or is not representable (an enum
    /// literal out of range, an instant finer than the microsecond).
    WrongValueType { attribute: String, expected: String },
    /// The store already has a root object.
    RootAlreadyExists,
    /// The position is past the end of the list.
    PositionOutOfRange { position: usize, len: usize },
    /// The root of a document is replaced, never deleted.
    RootNotDeletable,
    /// A non-containment reference cannot designate a deleted object.
    DeadTarget { reference: String },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::AbstractClass { class } => {
                write!(f, "class `{class}` is abstract")
            }
            StoreError::NonConformingClass { class, expected } => {
                write!(f, "class `{class}` is not a `{expected}`")
            }
            StoreError::ReferenceAlreadySet { reference } => {
                write!(f, "single reference `{reference}` already holds an object")
            }
            StoreError::WrongValueType {
                attribute,
                expected,
            } => {
                write!(
                    f,
                    "attribute `{attribute}` expects a value of type `{expected}`"
                )
            }
            StoreError::RootAlreadyExists => write!(f, "the store already has a root object"),
            StoreError::PositionOutOfRange { position, len } => {
                write!(f, "position {position} is past the end of a list of {len}")
            }
            StoreError::RootNotDeletable => {
                write!(f, "the root cannot be deleted, only replaced")
            }
            StoreError::DeadTarget { reference } => {
                write!(
                    f,
                    "reference `{reference}` cannot designate a deleted object"
                )
            }
        }
    }
}

impl std::error::Error for StoreError {}

/// Errors of the store are caught by the builder or cannot happen for a checked application: an
/// internal error, in English.
impl ToUserMessage for StoreError {
    fn user_message(&self) -> UserMessage {
        internal_message(self)
    }
}

/// The value of an attribute, or the content of a reference, in an object's block.
#[derive(Debug, Clone, Copy)]
enum Slot {
    Unset,
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(StrRef),
    Enum(u32),
    /// Encoded by [`encode_date`].
    Date(i64),
    /// Microseconds, encoded by [`encode_datetime`].
    DateTime(i64),
    /// An attribute that has several values: its number in the table of lists of values, created
    /// with its first value. The list is empty once the attribute has no value any more.
    Values(u32),
    /// A single reference: its child, if any.
    One(Option<ObjectId>),
    /// A list: its number in the list table, created with the first child.
    Many(Option<u32>),
    /// A single non-containment reference, empty.
    NoLink,
    /// A single non-containment reference to an object.
    Link(ObjectId),
    /// A single non-containment reference not resolved: the identifier read, in the arena.
    Unresolved(StrRef),
    /// A list of non-containment references: its number in the link list table, created
    /// with the first link. Separate variants rather than an `Option<Link>`, which would not
    /// fit in 16 bytes.
    Links(Option<u32>),
}

/// An element of a list of non-containment references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Link {
    Object(ObjectId),
    Unresolved(StrRef),
}

/// The content of a non-containment reference, as read: a link to an object, or the identifier
/// of an unresolved reference, borrowed from the store.
///
/// Like a `std::variant<ObjectId, std::string_view>` in C++, but the lifetime `'a` makes the
/// compiler refuse to read the text after a modification of the store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRef<'a> {
    Object(ObjectId),
    Unresolved(&'a str),
}

/// An object.
#[derive(Debug)]
struct Entry {
    class: ClassId,
    container: Option<(ObjectId, RefId)>,
    slots: Box<[Slot]>,
}

/// The objects of an application.
///
/// Programming errors panic, like a `ClassCastException` in Java: using a deleted object (see
/// [`is_alive`](Store::is_alive)), or an attribute or reference of another class. Errors that
/// the caller can handle are [`StoreError`]s, and leave the store unchanged.
#[derive(Debug)]
pub struct Store {
    model: Arc<Model>,
    /// The initial block of each class (attributes unset, references empty), copied at creation.
    templates: Vec<Box<[Slot]>>,
    /// Indexed by [`ObjectId`]; `None` once deleted.
    objects: Vec<Option<Entry>>,
    lists: Vec<Vec<ObjectId>>,
    /// The lists of non-containment references, numbered like `lists`.
    link_lists: Vec<Vec<Link>>,
    /// The lists of values, numbered like `lists`.
    value_lists: Vec<Codes>,
    strings: StringArena,
    root: Option<ObjectId>,
    /// The number of unresolved non-containment references of the living objects (single ones
    /// and elements of lists), kept up to date by every write: a transaction resolves again only
    /// when it is not zero.
    unresolved: usize,
    /// The names of the objects that the links can designate, built at the first call of
    /// [`Store::designations`] and forgotten by every change of the objects (like a
    /// `std::sync::OnceLock`: set once, readable from several threads).
    designations: OnceLock<Designations>,
}

impl Store {
    /// An empty store for the objects of `model`.
    pub fn new(model: Arc<Model>) -> Store {
        let templates =
            model
                .classes()
                .iter()
                .map(|class| {
                    let attributes = class.attributes().iter().map(|_| Slot::Unset);
                    let references = class.references().iter().map(|r| {
                        match (r.is_containment(), r.is_many()) {
                            (true, true) => Slot::Many(None),
                            (true, false) => Slot::One(None),
                            (false, true) => Slot::Links(None),
                            (false, false) => Slot::NoLink,
                        }
                    });
                    attributes.chain(references).collect()
                })
                .collect();
        Store {
            model,
            templates,
            objects: Vec::new(),
            lists: Vec::new(),
            link_lists: Vec::new(),
            value_lists: Vec::new(),
            strings: StringArena::new(),
            root: None,
            unresolved: 0,
            designations: OnceLock::new(),
        }
    }

    pub fn model(&self) -> &Model {
        &self.model
    }

    /// Creates the root object.
    pub(crate) fn create_root(&mut self, class: ClassId) -> Result<ObjectId, StoreError> {
        self.names_changed();
        if self.root.is_some() {
            return Err(StoreError::RootAlreadyExists);
        }
        check_class(&self.model, class, None)?;
        let id = self.new_entry(class, None);
        self.root = Some(id);
        Ok(id)
    }

    pub fn root(&self) -> Option<ObjectId> {
        self.root
    }

    /// How many identifiers were given so far, deleted objects included.
    pub(crate) fn ids_given(&self) -> usize {
        self.objects.len()
    }

    /// Gives an identifier that designates no object, now or later: it stands for an object
    /// deleted before the store was filled.
    pub(crate) fn dead_id(&mut self) -> ObjectId {
        let id = ObjectId::from_index(self.objects.len());
        self.objects.push(None);
        id
    }

    /// Creates an object of class `class` in the containment reference `reference` of `parent`.
    pub(crate) fn create_child(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        position: Position,
        class: ClassId,
    ) -> Result<ObjectId, StoreError> {
        self.names_changed();
        let slot_index = self.ref_slot(self.entry(parent).class, reference);
        check_class(
            &self.model,
            class,
            Some(self.model.reference(reference).target()),
        )?;
        // Check everything before creating anything: on error, the store is unchanged.
        let insert_at = match self.entry(parent).slots[slot_index] {
            Slot::One(Some(_)) => {
                return Err(StoreError::ReferenceAlreadySet {
                    reference: self.model.reference(reference).name().to_owned(),
                });
            }
            Slot::One(None) => check_position(position, 0)?,
            Slot::Many(None) => check_position(position, 0)?,
            Slot::Many(Some(list)) => check_position(position, self.lists[list as usize].len())?,
            _ => unreachable!("reference slot holds an attribute value"),
        };

        let child = self.new_entry(class, Some((parent, reference)));
        let slot = self.entry(parent).slots[slot_index];
        match slot {
            Slot::One(_) => self.entry_mut(parent).slots[slot_index] = Slot::One(Some(child)),
            Slot::Many(Some(list)) => self.lists[list as usize].insert(insert_at, child),
            Slot::Many(None) => self.new_list(parent, slot_index, vec![child]),
            _ => unreachable!("reference slot holds an attribute value"),
        }
        Ok(child)
    }

    /// Gives a list, holding `children`, to the empty list slot `slot_index` of `parent`: lists
    /// are allocated on the first child only.
    fn new_list(&mut self, parent: ObjectId, slot_index: usize, children: Vec<ObjectId>) {
        let list = u32::try_from(self.lists.len()).expect("too many lists");
        self.lists.push(children);
        self.entry_mut(parent).slots[slot_index] = Slot::Many(Some(list));
    }

    /// `true` if `obj` designates an object that exists (not deleted).
    pub fn is_alive(&self, obj: ObjectId) -> bool {
        matches!(self.objects.get(obj.index()), Some(Some(_)))
    }

    pub fn class_of(&self, obj: ObjectId) -> ClassId {
        self.entry(obj).class
    }

    /// The container of `obj` and the reference that holds it; `None` for the root.
    pub fn container(&self, obj: ObjectId) -> Option<(ObjectId, RefId)> {
        self.entry(obj).container
    }

    /// The container of `obj`, the reference that holds it, and its rank there; `None` for the
    /// root.
    pub fn rank_of(&self, obj: ObjectId) -> Option<(ObjectId, RefId, usize)> {
        let (parent, reference) = self.container(obj)?;
        let rank = (self.children(parent, reference).iter()).position(|&child| child == obj)?;
        Some((parent, reference, rank))
    }

    /// `true` if the containment reference `reference` of `obj` cannot hold one more object: a
    /// single reference that holds one, or a list at its upper bound.
    pub fn is_full(&self, obj: ObjectId, reference: RefId) -> bool {
        let max = self.model.reference(reference).upper_bound();
        max.is_some_and(|max| self.children(obj, reference).len() >= max)
    }

    /// `true` if `obj`, with its content, suits the reference `reference` of `parent`: a containment
    /// reference of its class, which accepts the class of `obj` and has room for it (or holds it
    /// already), of an object that is neither `obj` nor in its content.
    pub fn can_move_to(&self, obj: ObjectId, parent: ObjectId, reference: RefId) -> bool {
        let suits = self.suits(self.class_of(obj), self.class_of(parent), reference);
        let inside =
            std::iter::successors(Some(parent), |&up| self.container(up).map(|(up, _)| up))
                .any(|up| up == obj);
        let same_list = self.container(obj) == Some((parent, reference));
        suits && !inside && (same_list || !self.is_full(parent, reference))
    }

    /// `true` if the objects of class `class` suit the reference `reference` of those of class
    /// `holder`: a containment reference of that class, which accepts them.
    pub(crate) fn suits(&self, class: ClassId, holder: ClassId, reference: RefId) -> bool {
        let shape = self.model.reference(reference);
        shape.is_containment()
            && self.model.is_subclass_of(holder, reference.owner())
            && self.model.is_subclass_of(class, shape.target())
    }

    /// The children of a containment reference, in order. A single reference gives zero or one.
    pub fn children(&self, obj: ObjectId, reference: RefId) -> &[ObjectId] {
        let entry = self.entry(obj);
        match &entry.slots[self.ref_slot(entry.class, reference)] {
            Slot::One(Some(child)) => std::slice::from_ref(child),
            Slot::Many(Some(list)) => &self.lists[*list as usize],
            Slot::One(None) | Slot::Many(None) => &[],
            _ => unreachable!("not a containment reference"),
        }
    }

    /// The content of a single non-containment reference: a link, an unresolved identifier,
    /// or `None` if it is empty.
    ///
    /// # Panics
    /// If the reference is a containment reference or a list: a programming error.
    pub fn link(&self, obj: ObjectId, reference: RefId) -> Option<LinkRef<'_>> {
        let entry = self.entry(obj);
        match entry.slots[self.ref_slot(entry.class, reference)] {
            Slot::NoLink => None,
            Slot::Link(target) => Some(LinkRef::Object(target)),
            Slot::Unresolved(text) => Some(LinkRef::Unresolved(self.strings.get(text))),
            _ => unreachable!("not a single non-containment reference"),
        }
    }

    /// The content of a non-containment reference, single or list, in order: zero or one
    /// element for a single reference.
    ///
    /// # Panics
    /// If the reference is a containment reference: a programming error.
    pub fn links(&self, obj: ObjectId, reference: RefId) -> Vec<LinkRef<'_>> {
        let entry = self.entry(obj);
        match entry.slots[self.ref_slot(entry.class, reference)] {
            Slot::Links(None) => Vec::new(),
            Slot::Links(Some(list)) => self.link_lists[list as usize]
                .iter()
                .map(|link| self.link_ref(*link))
                .collect(),
            _ => self.link(obj, reference).into_iter().collect(),
        }
    }

    /// `true` if a non-containment reference of `obj` designates at least one object, or keeps
    /// an identifier: [`Store::links`] without building the list.
    ///
    /// # Panics
    /// If the reference is a containment reference: a programming error.
    pub fn has_links(&self, obj: ObjectId, reference: RefId) -> bool {
        let entry = self.entry(obj);
        match entry.slots[self.ref_slot(entry.class, reference)] {
            Slot::Links(None) => false,
            Slot::Links(Some(list)) => !self.link_lists[list as usize].is_empty(),
            _ => self.link(obj, reference).is_some(),
        }
    }

    fn link_ref(&self, link: Link) -> LinkRef<'_> {
        match link {
            Link::Object(target) => LinkRef::Object(target),
            Link::Unresolved(text) => LinkRef::Unresolved(self.strings.get(text)),
        }
    }

    /// Sets a single non-containment reference to an unresolved identifier, or adds one at the
    /// end of a list: the builder records the identifiers read, resolved once every source is
    /// read.
    ///
    /// # Panics
    /// If the reference is a containment reference.
    pub(crate) fn add_unresolved(&mut self, obj: ObjectId, reference: RefId, identifier: &str) {
        let slot_index = self.ref_slot(self.entry(obj).class, reference);
        let text = self.strings.push(identifier);
        self.add_link(obj, slot_index, Link::Unresolved(text));
    }

    /// Sets a single non-containment reference to a link to `target`, or adds the link at the
    /// end of a list.
    ///
    /// # Panics
    /// If the reference is a containment reference, or `target` does not exist.
    pub(crate) fn add_link_to(&mut self, obj: ObjectId, reference: RefId, target: ObjectId) {
        assert!(self.is_alive(target), "link to a deleted object");
        let slot_index = self.ref_slot(self.entry(obj).class, reference);
        self.add_link(obj, slot_index, Link::Object(target));
    }

    /// The number of unresolved non-containment references of the living objects.
    pub fn unresolved_count(&self) -> usize {
        self.unresolved
    }

    /// Sets a single non-containment reference, or adds a link at the end of a list.
    fn add_link(&mut self, obj: ObjectId, slot_index: usize, link: Link) {
        if matches!(link, Link::Unresolved(_)) {
            self.unresolved += 1;
        }
        match self.entry(obj).slots[slot_index] {
            Slot::NoLink | Slot::Link(_) | Slot::Unresolved(_) => {
                if matches!(self.entry(obj).slots[slot_index], Slot::Unresolved(_)) {
                    self.unresolved -= 1;
                }
                self.entry_mut(obj).slots[slot_index] = match link {
                    Link::Object(target) => Slot::Link(target),
                    Link::Unresolved(text) => Slot::Unresolved(text),
                };
            }
            Slot::Links(Some(list)) => self.link_lists[list as usize].push(link),
            Slot::Links(None) => {
                let list = u32::try_from(self.link_lists.len()).expect("too many lists");
                self.link_lists.push(vec![link]);
                self.entry_mut(obj).slots[slot_index] = Slot::Links(Some(list));
            }
            _ => unreachable!("not a non-containment reference"),
        }
    }

    /// The value of an attribute: a list for one that has several, or [`Value::Unset`] if it has
    /// none.
    pub fn get(&self, obj: ObjectId, attr: AttrId) -> Value<'_> {
        let entry = self.entry(obj);
        check_owner(&self.model, entry.class, attr.owner());
        match entry.slots[attr.index()] {
            Slot::Unset => Value::Unset,
            Slot::Int(v) => Value::Int(v),
            Slot::Float(v) => Value::Float(v),
            Slot::Bool(v) => Value::Bool(v),
            Slot::Str(r) => Value::Str(self.strings.get(r)),
            Slot::Enum(v) => Value::Enum(v),
            Slot::Date(code) => Value::Date(decode_date(code)),
            Slot::DateTime(code) => Value::DateTime(decode_datetime(code)),
            Slot::Values(list) => self.values(attr, list),
            _ => unreachable!("attribute slot holds a reference"),
        }
    }

    /// The list of values `list`, that of the attribute `attr` of an object.
    fn values(&self, attr: AttrId, list: u32) -> Value<'_> {
        let attr_type = self.model.attribute(attr).attr_type();
        let codes = &self.value_lists[list as usize];
        Value::List(Values::stored(codes, attr_type, &self.strings)).or_unset()
    }

    /// Gives a value to an attribute, or removes it with [`Value::Unset`]. An attribute that has
    /// several values takes a list, which replaces the one it has; an empty list removes it.
    pub(crate) fn set(
        &mut self,
        obj: ObjectId,
        attr: AttrId,
        value: Value<'_>,
    ) -> Result<(), StoreError> {
        let attribute = self.model.attribute(attr);
        let single_type = attribute.single_type();
        // Only an identifier is part of a name, its own or that of the objects it contains.
        if attribute.is_identifier() {
            self.names_changed();
        }
        let class = self.entry(obj).class;
        check_owner(&self.model, class, attr.owner());
        let Some(attr_type) = single_type else {
            return self.set_list(obj, attr, value);
        };
        if value != Value::Unset && !fits_type(&self.model, attr_type, &value) {
            return Err(wrong_value_type(&self.model, attr));
        }
        let slot = match value {
            Value::Unset => Slot::Unset,
            Value::Int(v) => Slot::Int(v),
            Value::Float(v) => Slot::Float(v),
            Value::Bool(v) => Slot::Bool(v),
            Value::Str(text) => Slot::Str(self.strings.push(text)),
            Value::Enum(v) => Slot::Enum(v),
            Value::Date(date) => Slot::Date(encode_date(date)),
            Value::DateTime(instant) => Slot::DateTime(encode_datetime(instant)),
            Value::List(_) => unreachable!("no single value"),
        };
        self.entry_mut(obj).slots[attr.index()] = slot;
        Ok(())
    }

    /// [`Store::set`] for an attribute that has several values: a list, or none.
    // Apart: inlined, it would make the change of every single value slower.
    #[inline(never)]
    fn set_list(
        &mut self,
        obj: ObjectId,
        attr: AttrId,
        value: Value<'_>,
    ) -> Result<(), StoreError> {
        let attr_type = self.model.attribute(attr).attr_type();
        let codes = match value {
            Value::Unset => Codes::default(),
            Value::List(values) if values.fit_type(&self.model, attr_type) => {
                let strings = &mut self.strings;
                values.iter().map(|value| encode(value, strings)).collect()
            }
            _ => return Err(wrong_value_type(&self.model, attr)),
        };
        self.set_codes(obj, attr, codes);
        Ok(())
    }

    /// Gives to an attribute that has several values those of `codes`, checked and encoded (see
    /// [`Store::encode_element`]). Without a value any more, a list keeps its number, empty.
    pub(crate) fn set_codes(&mut self, obj: ObjectId, attr: AttrId, codes: Codes) {
        match self.entry(obj).slots[attr.index()] {
            Slot::Values(list) => self.value_lists[list as usize] = codes,
            _ if codes.is_empty() => {}
            _ => {
                let list = u32::try_from(self.value_lists.len()).expect("too many lists");
                self.value_lists.push(codes);
                self.entry_mut(obj).slots[attr.index()] = Slot::Values(list);
            }
        }
    }

    /// The code of `value`, one of the values of `attr`, for a reader that gives them one by one
    /// before [`Store::set_codes`].
    pub(crate) fn encode_element(
        &mut self,
        attr: AttrId,
        value: Value<'_>,
    ) -> Result<u64, StoreError> {
        let attr_type = self.model.attribute(attr).attr_type();
        if !fits_type(&self.model, attr_type, &value) {
            return Err(wrong_value_type(&self.model, attr));
        }
        Ok(encode(value, &mut self.strings))
    }

    /// Deletes an object and all its descendants, and removes it from its container.
    ///
    /// Returns the container, the reference and the position the object had (0 in a single
    /// reference).
    ///
    /// # Panics
    /// If the object does not exist, or is the root: the [`Document`](crate::Document) refuses
    /// the root before calling.
    pub(crate) fn delete(&mut self, obj: ObjectId) -> (ObjectId, RefId, usize) {
        self.names_changed();
        self.unlink_deleted(&[obj]);
        // Remove the object from its container.
        let (parent, reference) = self.entry(obj).container.expect("cannot delete the root");
        let slot_index = self.ref_slot(self.entry(parent).class, reference);
        let index = match self.entry(parent).slots[slot_index] {
            Slot::One(_) => {
                self.entry_mut(parent).slots[slot_index] = Slot::One(None);
                0
            }
            Slot::Many(Some(list)) => {
                let list = &mut self.lists[list as usize];
                let index = list.iter().position(|&c| c == obj).expect("child in list");
                // Shifts the following children, which keep their order.
                list.remove(index);
                index
            }
            _ => unreachable!("object missing from its container"),
        };

        self.free_subtree(obj);
        (parent, reference, index)
    }

    /// Deletes several objects and all their descendants, and removes them from their
    /// containers. Each list is filtered once, whatever the number of its children deleted; the
    /// remaining children keep their order. An object whose ancestor is also in `objs` is
    /// deleted with the ancestor, and an object given twice is deleted once.
    ///
    /// Returns, for each object removed from its container, in the order of `objs`: the object,
    /// its container, the reference, and its position before the deletion (0 in a single
    /// reference).
    ///
    /// # Panics
    /// If an object does not exist, or is the root.
    pub(crate) fn delete_many(
        &mut self,
        objs: &[ObjectId],
    ) -> Vec<(ObjectId, ObjectId, RefId, usize)> {
        self.names_changed();
        let batch: HashSet<ObjectId> = objs.iter().copied().collect();
        // The objects to remove from their containers: those without an ancestor in the batch,
        // each once, in the order of `objs`.
        let mut seen = HashSet::new();
        let mut heads = Vec::new();
        for &obj in objs {
            let (parent, reference) = self.entry(obj).container.expect("cannot delete the root");
            if !seen.insert(obj) || self.has_ancestor_in(parent, &batch) {
                continue;
            }
            heads.push((obj, parent, reference));
        }

        // Group the heads by list: one pass per list, whatever the number of its heads.
        let mut by_list: HashMap<u32, HashSet<ObjectId>> = HashMap::new();
        let mut positions: HashMap<ObjectId, usize> = HashMap::new();
        for &(obj, parent, reference) in &heads {
            let slot_index = self.ref_slot(self.entry(parent).class, reference);
            match self.entry(parent).slots[slot_index] {
                Slot::One(_) => {
                    self.entry_mut(parent).slots[slot_index] = Slot::One(None);
                    positions.insert(obj, 0);
                }
                Slot::Many(Some(list)) => {
                    by_list.entry(list).or_default().insert(obj);
                }
                _ => unreachable!("object missing from its container"),
            }
        }
        for (list, doomed) in by_list {
            // `retain` visits the children once, in order: their positions are counted on the
            // way, before anything moves.
            let mut index = 0;
            self.lists[list as usize].retain(|child| {
                let keep = !doomed.contains(child);
                if !keep {
                    positions.insert(*child, index);
                }
                index += 1;
                keep
            });
        }

        let doomed: Vec<ObjectId> = heads.iter().map(|&(obj, _, _)| obj).collect();
        self.unlink_deleted(&doomed);
        let mut deleted = Vec::with_capacity(heads.len());
        for (obj, parent, reference) in heads {
            self.free_subtree(obj);
            deleted.push((obj, parent, reference, positions[&obj]));
        }
        deleted
    }

    /// All the descendants of `obj`, `obj` included: each once, a parent before its children,
    /// and the children of a reference in their order (a depth-first, pre-order walk).
    pub fn descendants(&self, obj: ObjectId) -> Vec<ObjectId> {
        let mut result = Vec::new();
        // An explicit stack rather than a recursion that a deep tree could overflow.
        let mut stack = vec![obj];
        while let Some(current) = stack.pop() {
            result.push(current);
            // Pushed in reverse, so that they are popped in order.
            for slot in self.entry(current).slots.iter().rev() {
                match *slot {
                    Slot::One(Some(child)) => stack.push(child),
                    Slot::Many(Some(list)) => {
                        stack.extend(self.lists[list as usize].iter().rev());
                    }
                    _ => {}
                }
            }
        }
        result
    }

    /// `true` if `obj` or one of its ancestors is in `set`.
    fn has_ancestor_in(&self, obj: ObjectId, set: &HashSet<ObjectId>) -> bool {
        let mut current = Some(obj);
        while let Some(obj) = current {
            if set.contains(&obj) {
                return true;
            }
            current = self.entry(obj).container.map(|(parent, _)| parent);
        }
        false
    }

    /// Marks `obj` and its descendants dead, and frees their blocks. `obj` must already be
    /// removed from its container.
    fn free_subtree(&mut self, obj: ObjectId) {
        // An explicit stack rather than a recursion that a deep tree could overflow.
        let mut stack = vec![obj];
        while let Some(current) = stack.pop() {
            let entry = self.objects[current.index()]
                .take()
                .expect("alive descendant");
            for slot in &entry.slots {
                match *slot {
                    Slot::One(Some(child)) => stack.push(child),
                    Slot::Many(Some(list)) => {
                        stack.extend(std::mem::take(&mut self.lists[list as usize]));
                    }
                    // Frees the links of the object; their targets stay.
                    Slot::Links(Some(list)) => {
                        let links = std::mem::take(&mut self.link_lists[list as usize]);
                        self.unresolved -= links
                            .iter()
                            .filter(|link| matches!(link, Link::Unresolved(_)))
                            .count();
                    }
                    Slot::Unresolved(_) => self.unresolved -= 1,
                    Slot::Values(list) => self.value_lists[list as usize] = Codes::default(),
                    _ => {}
                }
            }
            // `entry` goes out of scope here: its block is freed.
        }
    }

    fn entry(&self, obj: ObjectId) -> &Entry {
        match self.objects.get(obj.index()) {
            Some(Some(entry)) => entry,
            _ => panic!("object {obj:?} does not exist"),
        }
    }

    fn entry_mut(&mut self, obj: ObjectId) -> &mut Entry {
        match self.objects.get_mut(obj.index()) {
            Some(Some(entry)) => entry,
            _ => panic!("object {obj:?} does not exist"),
        }
    }

    /// Index of the slot of `reference` in the block of an object of class `class`.
    fn ref_slot(&self, class: ClassId, reference: RefId) -> usize {
        check_owner(&self.model, class, reference.owner());
        self.model.class(class).attributes().len() + reference.index()
    }

    fn new_entry(&mut self, class: ClassId, container: Option<(ObjectId, RefId)>) -> ObjectId {
        let id = ObjectId::from_index(self.objects.len());
        let slots = self.templates[class.index()].clone();
        self.objects.push(Some(Entry {
            class,
            container,
            slots,
        }));
        id
    }
}

/// Checks that an object of class `class` may be created in a reference of type `target`.
fn check_class(model: &Model, class: ClassId, target: Option<ClassId>) -> Result<(), StoreError> {
    let compiled = model.class(class);
    if compiled.is_abstract() {
        return Err(StoreError::AbstractClass {
            class: compiled.name().to_owned(),
        });
    }
    if let Some(target) = target
        && !model.is_subclass_of(class, target)
    {
        return Err(StoreError::NonConformingClass {
            class: compiled.name().to_owned(),
            expected: model.class(target).name().to_owned(),
        });
    }
    Ok(())
}

fn wrong_value_type(model: &Model, attr: AttrId) -> StoreError {
    let attribute = model.attribute(attr);
    StoreError::WrongValueType {
        attribute: attribute.name().to_owned(),
        expected: model.type_name(attribute.attr_type()).to_owned(),
    }
}

/// Panics if `class` does not have the feature declared in `owner`: a programming error.
#[inline]
fn check_owner(model: &Model, class: ClassId, owner: ClassId) {
    if !model.is_subclass_of(class, owner) {
        panic!(
            "class `{}` has no feature of class `{}`",
            model.class(class).name(),
            model.class(owner).name()
        );
    }
}

/// Index where a new child goes in a list of `len` children, or an error if `position` is past
/// the end.
fn check_position(position: Position, len: usize) -> Result<usize, StoreError> {
    match position {
        Position::End => Ok(len),
        Position::At(index) if index <= len => Ok(index),
        Position::At(index) => Err(StoreError::PositionOutOfRange {
            position: index,
            len,
        }),
    }
}

#[cfg(test)]
mod tests;
