//! The identity of the elements of a model (classes, attributes, references, enums, literals)
//! across two states of it: the objects that declare them in the document where the model is
//! edited ([`ModelElements`]), and the correspondence of the elements of two models
//! ([`ElementMap`]), by these objects first, then by their names.
//!
//! An attribute renamed is the same object of the editor: its values follow it. A model read
//! again has new objects: the names take over.
//!
//! [`ElementNames`] finds an element by its name, as the labels of an application do.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::metamodel::{AttrId, ClassId, EnumId, Model, NameError, RefId};
use crate::naming::{NameIndex, join};
use crate::store::ObjectId;

/// An element of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Element {
    Class(ClassId),
    /// By the identifier of the attribute, that of the class that declares it.
    Attribute(AttrId),
    Reference(RefId),
    Enum(EnumId),
    /// By enum and index of the literal in it.
    Literal(EnumId, u32),
}

impl Element {
    /// The name that the element has where it is declared.
    pub fn name(self, model: &Model) -> &str {
        match self {
            Element::Class(class) => model.class(class).name(),
            Element::Attribute(attr) => model.attribute(attr).name(),
            Element::Reference(reference) => model.reference(reference).name(),
            Element::Enum(id) => model.enum_type(id).name(),
            Element::Literal(id, literal) => &model.enum_type(id).literals()[literal as usize],
        }
    }

    /// The class that declares the element: `None` but for an attribute or a reference.
    pub fn declaring_class(self) -> Option<ClassId> {
        match self {
            Element::Attribute(attr) => Some(attr.owner()),
            Element::Reference(reference) => Some(reference.owner()),
            Element::Class(_) | Element::Enum(_) | Element::Literal(..) => None,
        }
    }

    /// The full name of the element in `model`, in segments: that of the class or of the enum
    /// that declares it, then its own.
    fn full_name(self, model: &Model) -> Vec<&str> {
        let mut segments = match self {
            Element::Class(class) => return model.class_segments(class),
            Element::Enum(id) => return model.enum_segments(id),
            Element::Attribute(attr) => model.class_segments(attr.owner()),
            Element::Reference(reference) => model.class_segments(reference.owner()),
            Element::Literal(id, _) => model.enum_segments(id),
        };
        segments.push(self.name(model));
        segments
    }
}

/// The elements of `model` that a label can name, in its order: each class, followed by the
/// attributes and references that it declares, then the literals of the enums.
pub fn named_elements(model: &Model) -> Vec<Element> {
    let mut elements = Vec::new();
    for class in model.classes() {
        elements.push(Element::Class(class.id()));
        // An inherited feature comes with the class that declares it.
        let attributes = class.attributes().iter().map(|a| a.id());
        let declared = attributes.filter(|a| a.owner() == class.id());
        elements.extend(declared.map(Element::Attribute));
        let references = class.references().iter().map(|r| r.id());
        let declared = references.filter(|r| r.owner() == class.id());
        elements.extend(declared.map(Element::Reference));
    }
    for (id, enum_type) in model.enums() {
        let literals = (0..).zip(enum_type.literals());
        elements.extend(literals.map(|(literal, _)| Element::Literal(id, literal)));
    }
    elements
}

/// The classes of a model, the attributes and references that each one declares, and the
/// literals of its enums, by the rule of qualified names (see [`crate::naming`]): `Personne`,
/// `Personne.nom`, `SituationFamiliale.MARIE`, or a longer or shorter name that fits a single
/// one of them.
///
/// An enum itself is not among them: nothing shows its name. An inherited attribute has a single
/// name, with the class that declares it.
#[derive(Debug)]
pub struct ElementNames<'m> {
    model: &'m Model,
    index: NameIndex<'m, Element>,
}

impl<'m> ElementNames<'m> {
    /// The names of the elements of `model`: built for a series of searches, then thrown away.
    pub fn new(model: &'m Model) -> ElementNames<'m> {
        let mut index = NameIndex::default();
        for element in named_elements(model) {
            index.insert(&element.full_name(model), element);
        }
        ElementNames { model, index }
    }

    /// The element that `name` designates; the full names that fit, sorted, if it is ambiguous.
    pub fn find(&self, name: &str) -> Result<Element, NameError> {
        let full_name = |element: Element| join(&element.full_name(self.model));
        self.index.find(name, full_name)
    }
}

/// The objects of an edited document that declare the elements of a model. An element of a
/// built-in model that the document does not hold has none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelElements {
    objects: HashMap<Element, ObjectId>,
}

impl ModelElements {
    /// The object that declares `element`.
    pub fn get(&self, element: Element) -> Option<ObjectId> {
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
