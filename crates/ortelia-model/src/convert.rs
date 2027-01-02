//! The conversion of a document to another model: the preview of an application whose model is
//! being edited. The objects are copied from store to store, without a file between them.
//!
//! What the new model does not accept (a value that cannot be read in the new type of its
//! attribute, an object whose class is gone…) is left out and counted; the old document is not
//! changed, so a later conversion from it finds everything again.

use std::sync::Arc;

use crate::document::Document;
use crate::elements::ElementMap;
use crate::metamodel::{AttrId, AttrType, Attribute, ClassId, Model, RefId};
use crate::store::{LinkRef, ObjectId, Position, Store};
use crate::value::{OwnedValue, Value, Values, canonical_text, is_storable, parse_written};

/// A document converted by [`convert`].
#[derive(Debug)]
pub struct Converted {
    pub document: Document,
    pub objects: ObjectMap,
    /// How many values, objects and links of the old document are absent from the new one.
    pub lost: usize,
}

/// The object of a converted document that stands for each object of the old one.
#[derive(Debug, Clone)]
pub struct ObjectMap {
    /// Indexed by the old identifier; `None` for an object left out.
    objects: Vec<Option<ObjectId>>,
    dead: ObjectId,
}

impl ObjectMap {
    /// The new object of `old`; `None` if it was deleted, or left out by the conversion.
    pub fn get(&self, old: ObjectId) -> Option<ObjectId> {
        self.objects.get(old.index()).copied().flatten()
    }

    /// The object of the new document of `other` for each one of the new document of this map:
    /// two conversions of the same old document.
    pub fn to_other(&self, other: &ObjectMap) -> ObjectMap {
        let last = self.objects.iter().flatten().map(|new| new.index()).max();
        let mut objects = vec![None; last.map_or(0, |last| last + 1)];
        for (new, other) in self.objects.iter().zip(&other.objects) {
            if let Some(new) = new {
                objects[new.index()] = *other;
            }
        }
        ObjectMap {
            objects,
            dead: other.dead,
        }
    }

    /// An identifier that no object of the new document has nor will have: for an old object
    /// deleted before the conversion.
    pub fn dead(&self) -> ObjectId {
        self.dead
    }
}

/// Copies the objects of `old` into a new document of `model`, whose root is of class
/// `root_class`, concrete; `None` when `old` has no root: the new document has none either.
/// `map` gives the elements of the model of `old` in `model`.
///
/// The order of the objects is kept, and the links too, resolved or not. The new document is at
/// `revision`, with an empty journal.
pub fn convert(
    old: &Document,
    model: &Arc<Model>,
    root_class: Option<ClassId>,
    map: &ElementMap,
    revision: u64,
) -> Converted {
    let mut conversion = Conversion {
        from: old.store(),
        to: Store::new(Arc::clone(model)),
        model,
        map,
        objects: vec![None; old.store().ids_given()],
        lost: 0,
    };
    let dead = conversion.to.dead_id();
    if let (Some(root), Some(root_class)) = (old.store().root(), root_class) {
        conversion.copy_objects(root, root_class);
        // Once every object is there: a link may designate an object that comes after its own.
        conversion.copy_links(root);
    }
    let Conversion {
        to, objects, lost, ..
    } = conversion;
    Converted {
        document: Document::of_store(to, root_class, revision),
        objects: ObjectMap { objects, dead },
        lost,
    }
}

/// A new document of `model` that keeps nothing of `old`: only a root of class `root_class`,
/// concrete, or no root. For an application whose root is no longer of the same class: its data
/// are read again, not converted.
pub fn start_again(
    old: &Document,
    model: &Arc<Model>,
    root_class: Option<ClassId>,
    revision: u64,
) -> Converted {
    let mut store = Store::new(Arc::clone(model));
    let dead = store.dead_id();
    if let Some(class) = root_class {
        store
            .create_root(class)
            .expect("the class of the root is concrete");
    }
    Converted {
        document: Document::of_store(store, root_class, revision),
        objects: ObjectMap {
            objects: vec![None; old.store().ids_given()],
            dead,
        },
        lost: 0,
    }
}

struct Conversion<'a> {
    from: &'a Store,
    to: Store,
    model: &'a Model,
    map: &'a ElementMap,
    /// Indexed by the old identifier.
    objects: Vec<Option<ObjectId>>,
    lost: usize,
}

impl Conversion<'_> {
    /// Copies the tree of `root`, values included.
    fn copy_objects(&mut self, root: ObjectId, root_class: ClassId) {
        // A document always has a root: an empty one if the old root corresponds to nothing.
        let class = (self.map.class(self.from.class_of(root)))
            .filter(|&class| self.accepts(root_class, class));
        let new_root = (self.to)
            .create_root(class.unwrap_or(root_class))
            .expect("the class of the root is concrete");
        // A parent comes before its children, and the children of a reference in their order.
        for obj in self.from.descendants(root) {
            let new = if obj == root {
                class.map(|_| new_root)
            } else {
                self.copy_child(obj)
            };
            self.objects[obj.index()] = new;
            match new {
                Some(new) => self.copy_values(obj, new),
                None => self.lost += 1 + self.values_of(obj),
            }
        }
    }

    /// Creates the object of `obj`, empty, at the end of the reference that corresponds to its
    /// own; `None` if its parent was left out, or if the new model does not accept it there.
    fn copy_child(&mut self, obj: ObjectId) -> Option<ObjectId> {
        let (parent, reference) = self.from.container(obj)?;
        let new_parent = self.objects[parent.index()]?;
        let reference = (self.map).reference(self.from.class_of(parent), reference)?;
        let class = self.map.class(self.from.class_of(obj))?;
        let def = self.model.reference(reference);
        if !def.is_containment()
            || !self.accepts(def.target(), class)
            || self.to.is_full(new_parent, reference)
        {
            return None;
        }
        let created = (self.to).create_child(new_parent, reference, Position::End, class);
        Some(created.expect("the class and the place were checked"))
    }

    /// Whether a reference of target `target` can hold an object of class `class`.
    fn accepts(&self, target: ClassId, class: ClassId) -> bool {
        !self.model.class(class).is_abstract() && self.model.is_subclass_of(class, target)
    }

    /// The number of values and links of an object of the old document.
    fn values_of(&self, obj: ObjectId) -> usize {
        let class = self.from.model().class(self.from.class_of(obj));
        let values: usize = (class.attributes().iter())
            .map(|attribute| self.from.get(obj, attribute.id()).count())
            .sum();
        let links: usize = (class.references().iter())
            .filter(|reference| !reference.is_containment())
            .map(|reference| self.from.links(obj, reference.id()).len())
            .sum();
        values + links
    }

    fn copy_values(&mut self, obj: ObjectId, new: ObjectId) {
        let from = self.from;
        let class = from.class_of(obj);
        for attribute in from.model().class(class).attributes() {
            let value = from.get(obj, attribute.id());
            if value == Value::Unset {
                continue;
            }
            let kept = (self.map.attribute(class, attribute.id()))
                .map_or(0, |to| self.copy_value(value, attribute, new, to));
            self.lost += value.count() - kept;
        }
    }

    /// Gives the attribute `to` of `new` the value `value` of `attribute`, each of its values read
    /// again if the type has changed. A value becomes the only one of a list, and only the first
    /// one of a list is kept by an attribute with a single value. Returns how many values `new`
    /// keeps.
    fn copy_value(
        &mut self,
        value: Value<'_>,
        attribute: &Attribute,
        new: ObjectId,
        to: AttrId,
    ) -> usize {
        let from_type = attribute.attr_type();
        let to_attribute = self.model.attribute(to);
        let (to_type, to_many) = (to_attribute.attr_type(), to_attribute.is_many());
        // The literals of an enum may have been renumbered.
        let as_is = from_type == to_type && !matches!(from_type, AttrType::Enum(_));
        if as_is && attribute.is_many() == to_many {
            return self.set(new, to, value);
        }
        let values: Vec<OwnedValue> = (value.each())
            .filter_map(|value| match as_is {
                true => Some(OwnedValue::from(value)),
                false => self.converted(value, from_type, to_type),
            })
            .collect();
        let value = match to_many {
            true => Value::List(Values::owned(&values)),
            false => values.first().map_or(Value::Unset, OwnedValue::as_value),
        };
        self.set(new, to, value)
    }

    /// The single value `value`, of type `from_type`, as a value of type `to_type`; `None` if this
    /// type does not accept it.
    fn converted(
        &self,
        value: Value<'_>,
        from_type: AttrType,
        to_type: AttrType,
    ) -> Option<OwnedValue> {
        let text = match (from_type, value) {
            (AttrType::Enum(from), Value::Enum(literal)) => {
                // The literals of a same enum are kept by their identity: one renamed stays.
                if matches!(to_type, AttrType::Enum(id) if self.map.enum_type(from) == Some(id)) {
                    return self.map.literal(from, literal).map(OwnedValue::Enum);
                }
                // As the file of the old model holds it, and as the new one would read it.
                let enum_type = self.from.model().enum_type(from);
                enum_type.text(literal).map(str::to_owned)
            }
            _ => canonical_text(&value),
        }?;
        // Owned: the value read may borrow the text.
        let value = parse_written(self.model, to_type, &text).filter(is_storable);
        value.map(OwnedValue::from)
    }

    /// Returns how many values the attribute received: none if the store refuses them.
    fn set(&mut self, obj: ObjectId, attr: AttrId, value: Value<'_>) -> usize {
        match self.to.set(obj, attr, value) {
            Ok(()) => value.count(),
            Err(_) => 0,
        }
    }

    /// Copies the links of the objects copied from the tree of `root`.
    fn copy_links(&mut self, root: ObjectId) {
        let from = self.from;
        if !from.model().has_links() {
            return;
        }
        for obj in from.descendants(root) {
            let Some(new) = self.objects[obj.index()] else {
                continue;
            };
            let class = from.class_of(obj);
            for reference in from.model().class(class).references() {
                if reference.is_containment() {
                    continue;
                }
                let to = (self.map.reference(class, reference.id()))
                    .filter(|&to| !self.model.reference(to).is_containment());
                let mut room = to.map_or(0, |to| {
                    self.model.reference(to).upper_bound().unwrap_or(usize::MAX)
                });
                for link in from.links(obj, reference.id()) {
                    match to.filter(|_| room > 0) {
                        Some(to) if self.copy_link(link, new, to) => room -= 1,
                        _ => self.lost += 1,
                    }
                }
            }
        }
    }

    /// Adds the link `link` to the reference `to` of `new`; `false` if its target was left out,
    /// or is not of the class of the reference any more.
    fn copy_link(&mut self, link: LinkRef<'_>, new: ObjectId, to: RefId) -> bool {
        match link {
            LinkRef::Unresolved(text) => self.to.add_unresolved(new, to, text),
            LinkRef::Object(target) => {
                let target = self.objects[target.index()]
                    .filter(|&target| self.to.check_link_target(to, target).is_ok());
                let Some(target) = target else {
                    return false;
                };
                self.to.add_link_to(new, to, target);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests;
