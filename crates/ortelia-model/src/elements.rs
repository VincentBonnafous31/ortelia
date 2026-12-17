//! The identity of the elements of a model (classes, attributes, references, enums, literals)
//! across two states of it: the objects that declare them in the document where the model is
//! edited ([`ModelElements`]), and the correspondence of the elements of two models
//! ([`ElementMap`]), by these objects first, then by their names.
//!
//! An attribute renamed is the same object of the editor: its values follow it. A model read
//! again has new objects: the names take over.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::metamodel::{AttrId, ClassId, EnumId, Model, RefId};
use crate::store::ObjectId;

/// An element of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Element {
    Class(ClassId),
    /// By the identifier of the attribute, that of the class that declares it.
    Attribute(AttrId),
    Reference(RefId),
    Enum(EnumId),
    /// By enum and index of the literal in it.
    Literal(EnumId, u32),
}

/// The objects of an edited document that declare the elements of a model. An element of a
/// built-in model that the document does not hold has none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelElements {
    objects: HashMap<Element, ObjectId>,
}

impl ModelElements {
    /// The object that declares `element`.
    pub(crate) fn get(&self, element: Element) -> Option<ObjectId> {
        self.objects.get(&element).copied()
    }

    pub(crate) fn insert(&mut self, element: Element, object: ObjectId) {
        self.objects.insert(element, object);
    }

    /// `true` if no object is known: the elements of two models then correspond by name alone.
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// The elements of `model`, which was not compiled from the edited document, declared by
    /// the objects of the elements of `other` that have their names: an application opened
    /// before its model is edited.
    pub fn by_names(
        model: &Model,
        (other, other_elements): (&Model, &ModelElements),
    ) -> ModelElements {
        let none = ModelElements::default();
        let pairs = ElementMap::new((model, &none), (other, &none)).pairs();
        let objects = (pairs.into_iter())
            .filter_map(|(element, other)| Some((element, other_elements.get(other)?)))
            .collect();
        ModelElements { objects }
    }

    /// These elements after the models of the document were read again from their files: each
    /// object of `saved`, the model of the files as the document held it before, is replaced by
    /// the object that declares the same element in `read`. An element that the files do not
    /// have, added and never saved, has no object any more.
    pub fn read_again(
        &self,
        saved: (&Model, &ModelElements),
        read: (&Model, &ModelElements),
    ) -> ModelElements {
        let renewed: HashMap<ObjectId, ObjectId> = (ElementMap::new(saved, read).pairs())
            .into_iter()
            .filter_map(|(before, after)| Some((saved.1.get(before)?, read.1.get(after)?)))
            .collect();
        let objects = (self.objects.iter())
            .filter_map(|(&element, object)| Some((element, *renewed.get(object)?)))
            .collect();
        ModelElements { objects }
    }
}

/// The elements of a model (the *old* one) that another (the *new* one) has too, and which.
///
/// The features are found class by class: an inherited attribute may correspond to one that the
/// new class declares itself, or the other way round.
#[derive(Debug)]
pub struct ElementMap {
    /// Indexed by the old [`ClassId`].
    classes: Vec<Option<ClassMap>>,
    enums: HashMap<EnumId, EnumMap>,
}

/// The features of an old class in the new class it corresponds to, each list indexed by the
/// position of the feature in the layout of the old class.
#[derive(Debug)]
struct ClassMap {
    old: ClassId,
    new: ClassId,
    attributes: Vec<(AttrId, Option<AttrId>)>,
    references: Vec<(RefId, Option<RefId>)>,
}

#[derive(Debug)]
struct EnumMap {
    new: EnumId,
    /// Indexed by the old literal.
    literals: Vec<Option<u32>>,
}

impl ElementMap {
    /// The correspondence of the elements of `old` to those of `new`, each model with the
    /// objects that declare its elements: by the same object, then, for the elements left on
    /// both sides, by the same name (the full name of a class or of an enum; the name of a
    /// feature among those of the corresponding class, inherited ones included; the name of a
    /// literal in its enum).
    pub fn new(old: (&Model, &ModelElements), new: (&Model, &ModelElements)) -> ElementMap {
        let elements = (old.1, new.1);
        let (old, new) = (old.0, new.0);
        let classes = matched(
            old.classes().iter().map(|c| c.id()).collect(),
            new.classes().iter().map(|c| c.id()).collect(),
            elements,
            Element::Class,
            |class| old.full_name(class),
            |class| new.full_name(class),
        );
        let classes = (classes.into_iter())
            .map(|(old_class, new_class)| {
                let new_class = new_class?;
                let (from, to) = (old.class(old_class), new.class(new_class));
                Some(ClassMap {
                    old: old_class,
                    new: new_class,
                    attributes: matched(
                        from.attributes().iter().map(|a| a.id()).collect(),
                        to.attributes().iter().map(|a| a.id()).collect(),
                        elements,
                        Element::Attribute,
                        |attribute| old.attribute(attribute).name(),
                        |attribute| new.attribute(attribute).name(),
                    ),
                    references: matched(
                        from.references().iter().map(|r| r.id()).collect(),
                        to.references().iter().map(|r| r.id()).collect(),
                        elements,
                        Element::Reference,
                        |reference| old.reference(reference).name(),
                        |reference| new.reference(reference).name(),
                    ),
                })
            })
            .collect();

        let enums = matched(
            old.enums().map(|(id, _)| id).collect(),
            new.enums().map(|(id, _)| id).collect(),
            elements,
            Element::Enum,
            |id| old.enum_full_name(id),
            |id| new.enum_full_name(id),
        );
        let literals = |model: &Model, id: EnumId| -> Vec<(EnumId, u32)> {
            let literals = model.enum_type(id).literals();
            (0..).zip(literals).map(|(index, _)| (id, index)).collect()
        };
        let enums = (enums.into_iter())
            .filter_map(|(old_enum, new_enum)| {
                let new_enum = new_enum?;
                let literals = matched(
                    literals(old, old_enum),
                    literals(new, new_enum),
                    elements,
                    |(id, index)| Element::Literal(id, index),
                    |(id, index)| old.enum_type(id).literals()[index as usize].as_str(),
                    |(id, index)| new.enum_type(id).literals()[index as usize].as_str(),
                );
                let map = EnumMap {
                    new: new_enum,
                    literals: (literals.into_iter())
                        .map(|(_, literal)| Some(literal?.1))
                        .collect(),
                };
                Some((old_enum, map))
            })
            .collect();
        ElementMap { classes, enums }
    }

    /// The new class that an old one corresponds to.
    pub fn class(&self, old: ClassId) -> Option<ClassId> {
        Some(self.classes[old.index()].as_ref()?.new)
    }

    /// The new attribute that the attribute `attr` of the objects of the old class `class`
    /// corresponds to.
    pub fn attribute(&self, class: ClassId, attr: AttrId) -> Option<AttrId> {
        self.classes[class.index()].as_ref()?.attributes[attr.index()].1
    }

    /// The new reference that the reference `reference` of the objects of the old class `class`
    /// corresponds to.
    pub fn reference(&self, class: ClassId, reference: RefId) -> Option<RefId> {
        self.classes[class.index()].as_ref()?.references[reference.index()].1
    }

    /// The new enum that an old one corresponds to.
    pub fn enum_type(&self, old: EnumId) -> Option<EnumId> {
        Some(self.enums.get(&old)?.new)
    }

    /// The new literal that the literal `literal` of the old enum `old` corresponds to, in the
    /// enum given by [`ElementMap::enum_type`].
    pub fn literal(&self, old: EnumId, literal: u32) -> Option<u32> {
        let index = usize::try_from(literal).ok()?;
        *self.enums.get(&old)?.literals.get(index)?
    }

    /// Each element and the one it corresponds to: a feature once, in the class that declares
    /// it.
    fn pairs(&self) -> Vec<(Element, Element)> {
        let mut pairs = Vec::new();
        for class in self.classes.iter().flatten() {
            pairs.push((Element::Class(class.old), Element::Class(class.new)));
            for &(old, new) in &class.attributes {
                if let Some(new) = new.filter(|_| old.owner() == class.old) {
                    pairs.push((Element::Attribute(old), Element::Attribute(new)));
                }
            }
            for &(old, new) in &class.references {
                if let Some(new) = new.filter(|_| old.owner() == class.old) {
                    pairs.push((Element::Reference(old), Element::Reference(new)));
                }
            }
        }
        for (&old, map) in &self.enums {
            pairs.push((Element::Enum(old), Element::Enum(map.new)));
            for (index, new) in (0..).zip(&map.literals) {
                if let Some(new) = *new {
                    pairs.push((Element::Literal(old, index), Element::Literal(map.new, new)));
                }
            }
        }
        pairs
    }
}

/// Each element of `old`, in order, with the element of `new` declared by the same object
/// (`objects`: those of the old elements, then of the new ones, found under `element`); for
/// those left on both sides, the one of the same name.
fn matched<T, N>(
    old: Vec<T>,
    new: Vec<T>,
    objects: (&ModelElements, &ModelElements),
    element: impl Fn(T) -> Element,
    old_name: impl Fn(T) -> N,
    new_name: impl Fn(T) -> N,
) -> Vec<(T, Option<T>)>
where
    T: Copy + Eq + Hash,
    N: Eq + Hash,
{
    let by_object: HashMap<ObjectId, T> = (new.iter())
        .filter_map(|&id| Some((objects.1.get(element(id))?, id)))
        .collect();
    let mut found: Vec<(T, Option<T>)> = (old.into_iter())
        .map(|id| {
            let object = objects.0.get(element(id));
            let same = object.and_then(|object| by_object.get(&object)).copied();
            (id, same)
        })
        .collect();
    let taken: HashSet<T> = found.iter().filter_map(|&(_, new)| new).collect();
    let mut by_name: HashMap<N, T> = (new.into_iter())
        .filter(|id| !taken.contains(id))
        .map(|id| (new_name(id), id))
        .collect();
    for (id, new) in &mut found {
        if new.is_none() {
            *new = by_name.remove(&old_name(*id));
        }
    }
    found
}

#[cfg(test)]
mod tests;
