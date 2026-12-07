//! The evaluation of a checked condition on an object, with its values in the document or in the
//! working copy of a form.
//!
//! The condition was checked against the class of the object: its attributes and references are
//! those of the classes its paths reach, its values are of their types, and its orders compare
//! only numbers and dates. Evaluating it reads the store, with neither a lookup of a name nor an
//! allocation, except for `Unique` (the attribute of the same name in the class of each
//! neighbour) and `Cycle` (the objects reached so far).

use std::cmp::Ordering;

use crate::document::same_value;
use crate::metamodel::RefId;
use crate::store::{LinkRef, ObjectId, Store};
use crate::validation::{Edits, Feature};
use crate::value::Value;

use super::file::CompareOp;
use super::{CheckedCondition, Target};

/// `true` if `condition` holds for `obj`. The values and the single links of `obj` are read in
/// the working copy `edits` when it changes them, else in `store`; the objects reached by a path,
/// and the neighbours, are read in `store`. `&Edits::default()` reads the document only.
pub fn holds(
    condition: &CheckedCondition,
    store: &Store,
    obj: ObjectId,
    edits: &Edits<'_>,
) -> bool {
    match condition {
        CheckedCondition::Compare { target, op, value } => match read(store, obj, target, edits) {
            Some(stored) => compare(&stored, *op, &value.as_value()),
            None => false,
        },
        CheckedCondition::IsSet(target) => is_set(store, obj, target, edits),
        CheckedCondition::CompareAttributes { path, op, other } => {
            match (
                read(store, obj, path, edits),
                read(store, obj, other, edits),
            ) {
                (Some(first), Some(second)) => compare(&first, *op, &second),
                _ => false,
            }
        }
        CheckedCondition::InstanceOf { via, class } => {
            reach(store, obj, via, edits).is_some_and(|reached| {
                store
                    .model()
                    .is_subclass_of(store.class_of(reached), *class)
            })
        }
        CheckedCondition::Unique { attr, among } => unique(store, obj, attr, among, edits),
        CheckedCondition::Cycle { via } => cycle(store, obj, via, edits),
        // `all` and `any` stop at the first term that decides, like `&&` and `||`.
        CheckedCondition::And(conditions) => conditions.iter().all(|c| holds(c, store, obj, edits)),
        CheckedCondition::Or(conditions) => conditions.iter().any(|c| holds(c, store, obj, edits)),
        CheckedCondition::Not(condition) => !holds(condition, store, obj, edits),
    }
}

/// The object reached from `obj` by the single references `via` (`obj` itself if there is
/// none); `None` if one of them is empty or not resolved. The first step reads the working copy.
fn reach(store: &Store, obj: ObjectId, via: &[RefId], edits: &Edits<'_>) -> Option<ObjectId> {
    let Some((&first, rest)) = via.split_first() else {
        return Some(obj);
    };
    // Only the object of departure is read through the working copy.
    let mut current = step(store, obj, first, edits)?;
    for &reference in rest {
        current = step(store, current, reference, &Edits::default())?;
    }
    Some(current)
}

/// The object designated by the single reference `reference` of `obj`: its target if it is
/// resolved, or its only child for a containment reference.
fn step(store: &Store, obj: ObjectId, reference: RefId, edits: &Edits<'_>) -> Option<ObjectId> {
    if store.model().reference(reference).is_containment() {
        return store.children(obj, reference).first().copied();
    }
    if let Some(target) = edits.link(reference) {
        return target;
    }
    match store.link(obj, reference) {
        Some(LinkRef::Object(target)) => Some(target),
        Some(LinkRef::Unresolved(_)) | None => None,
    }
}

/// The value of the attribute of `target`; `None` if its path stops on an empty or unresolved
/// reference. `Value::Unset` for an attribute without a value.
fn read<'s>(
    store: &'s Store,
    obj: ObjectId,
    target: &Target,
    edits: &'s Edits<'_>,
) -> Option<Value<'s>> {
    let Feature::Attribute(attr) = target.feature else {
        // The check gives an attribute to every comparison.
        return None;
    };
    if target.via.is_empty() {
        return Some(edits.get(store, obj, attr));
    }
    reach(store, obj, &target.via, edits).map(|reached| store.get(reached, attr))
}

/// `true` if the feature of `target` has a value: an attribute set, or a non-containment
/// reference that designates at least one object or keeps an identifier.
fn is_set(store: &Store, obj: ObjectId, target: &Target, edits: &Edits<'_>) -> bool {
    match target.feature {
        Feature::Attribute(_) => {
            read(store, obj, target, edits).is_some_and(|value| !matches!(value, Value::Unset))
        }
        Feature::Reference(reference) => {
            if target.via.is_empty()
                && let Some(chosen) = edits.link(reference)
            {
                return chosen.is_some();
            }
            reach(store, obj, &target.via, edits)
                .is_some_and(|reached| store.has_links(reached, reference))
        }
    }
}

/// `true` if the comparison of the value `stored` to `expected` by `op` holds. A value absent on
/// either side makes every comparison false, `NE` included. Equality is that of the document
/// (`same_value`); an order compares numbers and dates only, the others being refused by the
/// check.
fn compare(stored: &Value<'_>, op: CompareOp, expected: &Value<'_>) -> bool {
    if matches!(stored, Value::Unset) || matches!(expected, Value::Unset) {
        return false;
    }
    let ordering = || order(stored, expected);
    match op {
        CompareOp::Eq => same_value(stored, expected),
        CompareOp::Ne => !same_value(stored, expected),
        CompareOp::Lt => ordering() == Some(Ordering::Less),
        CompareOp::Le => matches!(ordering(), Some(Ordering::Less | Ordering::Equal)),
        CompareOp::Gt => ordering() == Some(Ordering::Greater),
        CompareOp::Ge => matches!(ordering(), Some(Ordering::Greater | Ordering::Equal)),
    }
}

/// The order of two numbers or two dates of the same type; `None` for any other pair.
fn order(first: &Value<'_>, second: &Value<'_>) -> Option<Ordering> {
    match (first, second) {
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        // `partial_cmp`: a float may be NaN, which the store and the check refuse.
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
        (Value::Date(a), Value::Date(b)) => Some(a.cmp(b)),
        (Value::DateTime(a), Value::DateTime(b)) => Some(a.cmp(b)),
        _ => None,
    }
}

/// `true` if no neighbour of `obj` has its value of the attribute named `attr`: the other
/// children of its container in the references named `among`, or in the reference that holds
/// it when `among` is empty. A neighbour without such an attribute of the same type, or a value
/// absent, does not count.
fn unique(store: &Store, obj: ObjectId, attr: &str, among: &[String], edits: &Edits<'_>) -> bool {
    let model = store.model();
    let Some(own) = model.class(store.class_of(obj)).attribute(attr) else {
        return true;
    };
    let own_type = model.attribute(own).attr_type();
    let value = edits.get(store, obj, own);
    if matches!(value, Value::Unset) {
        return true;
    }
    // The working copy never moves an object: its container is that of the store.
    let Some((container, holder)) = store.container(obj) else {
        return true;
    };
    let container_class = model.class(store.class_of(container));
    let same_in = |reference: RefId| {
        store
            .children(container, reference)
            .iter()
            .any(|&neighbour| {
                neighbour != obj
                    && model
                        .class(store.class_of(neighbour))
                        .attribute(attr)
                        .is_some_and(|theirs| {
                            // Two enums store their literals by index: values of attributes of
                            // different types are never equal.
                            model.attribute(theirs).attr_type() == own_type
                                && same_value(&store.get(neighbour, theirs), &value)
                        })
            })
    };
    if among.is_empty() {
        return !same_in(holder);
    }
    // A name that the class of this container does not know, or that is no containment
    // reference, holds no neighbour.
    !among.iter().any(|name| {
        container_class
            .reference(name)
            .filter(|&reference| model.reference(reference).is_containment())
            .is_some_and(same_in)
    })
}

/// `true` if following `via` from `obj`, then from each object reached, comes back to `obj`.
/// The walk stops on an empty or unresolved reference, or on an object already reached: each
/// step reaches a new object or stops, so that it always ends.
fn cycle(store: &Store, obj: ObjectId, via: &[RefId], edits: &Edits<'_>) -> bool {
    let Some(mut current) = reach(store, obj, via, edits) else {
        return false;
    };
    // A chain of inheritance: a few objects.
    let mut reached = Vec::new();
    loop {
        if current == obj {
            return true;
        }
        if reached.contains(&current) {
            return false;
        }
        reached.push(current);
        // The target class of the path may be a super class of the class of the condition:
        // an object reached may then be of a sibling class, without the first reference.
        if !store
            .model()
            .is_subclass_of(store.class_of(current), via[0].owner())
        {
            return false;
        }
        match reach(store, current, via, &Edits::default()) {
            Some(next) => current = next,
            None => return false,
        }
    }
}
