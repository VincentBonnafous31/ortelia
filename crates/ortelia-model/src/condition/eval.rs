//! The evaluation of a checked condition on an object, with its values in the document or in the
//! working copy of a form.
//!
//! The condition was checked against the class of the object: its attributes and references are
//! those of the classes its paths reach, its values are of their types, and its orders compare
//! only numbers and dates. Evaluating it reads the store, with neither a lookup of a name nor an
//! allocation, except for `Unique` (the values of the neighbours, counted once per container
//! by an [`Evaluator`]) and `Cycle` (the objects reached so far).

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use jiff::civil::Date;

use crate::document::same_value;
use crate::metamodel::{AttrType, RefId};
use crate::store::{LinkRef, ObjectId, Store};
use crate::validation::{Edits, Feature};
use crate::value::{Value, order};

use super::file::CompareOp;
use super::{CheckedCondition, Target};

/// `true` if `condition` holds for `obj`. The values and the single links of `obj` are read in
/// the working copy `edits` when it changes them, else in `store`; the objects reached by a path,
/// and the neighbours, are read in `store`. `&Edits::default()` reads the document only.
///
/// For a few objects (a form, the icon of an object). To evaluate conditions on many objects of
/// the same store, an [`Evaluator`] counts the values of the neighbours of a `Unique` once.
pub fn holds(
    condition: &CheckedCondition,
    store: &Store,
    obj: ObjectId,
    edits: &Edits<'_>,
) -> bool {
    Evaluator::once(store).holds(condition, obj, edits)
}

/// `true` if the condition of a constraint is broken by `obj`, read as in [`holds`]: see
/// [`Evaluator::is_violated`].
pub fn is_violated(
    condition: &CheckedCondition,
    store: &Store,
    obj: ObjectId,
    edits: &Edits<'_>,
) -> bool {
    Evaluator::once(store).is_violated(condition, obj, edits)
}

/// The value of an attribute as the key of a table: equal keys for the values that
/// `same_value` finds equal (a float by its bits, as `f64` has no `Hash`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ValueKey<'s> {
    Int(i64),
    Float(u64),
    Bool(bool),
    Str(&'s str),
    Enum(u32),
    Date(Date),
    DateTime(Timestamp),
}

impl<'s> ValueKey<'s> {
    /// `None` for a value absent, which never counts.
    fn of(value: Value<'s>) -> Option<ValueKey<'s>> {
        Some(match value {
            Value::Unset => return None,
            Value::Int(number) => ValueKey::Int(number),
            Value::Float(number) => ValueKey::Float(number.to_bits()),
            Value::Bool(flag) => ValueKey::Bool(flag),
            Value::Str(text) => ValueKey::Str(text),
            Value::Enum(index) => ValueKey::Enum(index),
            Value::Date(date) => ValueKey::Date(date),
            Value::DateTime(instant) => ValueKey::DateTime(instant),
        })
    }
}

/// The answers to the `Unique` terms asked of the objects of one store. They can be kept after the
/// [`Evaluator`] that found them, until a value of the store changes: their owner then replaces
/// them. They hold identifiers and no value, which would borrow the store.
///
/// A `RefCell`, like a `mutable` member in C++: they are completed while they are read.
#[derive(Debug, Default)]
pub struct UniqueAnswers(RefCell<HashMap<AnswerKey, HashSet<ObjectId>>>);

/// One `Unique` term asked of the children of `container` in `holder`, for an attribute of one type.
/// The term is known by its address: the conditions outlive the answers, and a term gives the same
/// attribute name and the same `among` for every object. The set of the answers holds the children
/// whose value is not unique.
#[derive(Debug, PartialEq, Eq, Hash)]
struct AnswerKey {
    container: ObjectId,
    holder: RefId,
    term: usize,
    attr_type: AttrType,
}

impl UniqueAnswers {
    /// The number of lists whose neighbours were counted, for the tests.
    #[doc(hidden)]
    pub fn counted(&self) -> usize {
        self.0.borrow().len()
    }
}

/// Where an evaluator keeps the answers to the `Unique` terms.
#[derive(Debug)]
enum Answers<'s> {
    /// Nowhere, for a single evaluation.
    None,
    Own(UniqueAnswers),
    /// They outlive it.
    Kept(&'s UniqueAnswers),
}

/// Evaluates conditions on the objects of one store, which does not change while it lives.
///
/// The first `Unique` evaluated for a list counts once the values of the neighbours, and answers for
/// all the objects of the list; the next ones, for these objects, look the answer up. The
/// cost of validating a package of `n` classes is thus linear in `n`, not quadratic (like a
/// `HashMap<String, Integer>` of counts in Java).
#[derive(Debug)]
pub struct Evaluator<'s> {
    store: &'s Store,
    /// For the store of a draft, the document that it was copied from.
    document: Option<&'s Store>,
    answers: Answers<'s>,
}

impl<'s> Evaluator<'s> {
    pub fn new(store: &'s Store) -> Evaluator<'s> {
        Evaluator {
            store,
            document: None,
            answers: Answers::Own(UniqueAnswers::default()),
        }
    }

    /// Reads in `answers` those of the `Unique` terms, and adds those that it finds.
    pub fn keeping(store: &'s Store, answers: &'s UniqueAnswers) -> Evaluator<'s> {
        Evaluator {
            store,
            document: None,
            answers: Answers::Kept(answers),
        }
    }

    /// For a single evaluation, without a table: a `Unique` scans the neighbours, and stops at the
    /// first equal.
    fn once(store: &'s Store) -> Evaluator<'s> {
        Evaluator {
            store,
            document: None,
            answers: Answers::None,
        }
    }

    /// Evaluates conditions on the objects of a draft, whose store is `draft`. It keeps the
    /// targets of its references by name only: a path that goes through one of them goes on in
    /// `document`, with the object that the name designates there.
    pub fn in_draft(draft: &'s Store, document: &'s Store) -> Evaluator<'s> {
        Evaluator {
            document: Some(document),
            ..Evaluator::new(draft)
        }
    }

    /// The object reached from `obj` by `via`, with its store (see [`reach`]).
    fn reach(&self, obj: ObjectId, via: &[RefId], edits: &Edits<'_>) -> Option<Reached<'s>> {
        walk((self.store, obj), self.document, via, edits)
    }

    /// The value of the attribute of `target`; `None` for an attribute without a value, or if its
    /// path stops on an empty or unresolved reference.
    fn read<'v>(&self, obj: ObjectId, target: &Target, edits: &'v Edits<'_>) -> Option<Value<'v>>
    where
        's: 'v,
    {
        let Feature::Attribute(attr) = target.feature else {
            // The check gives an attribute to every comparison.
            return None;
        };
        let value = if target.via.is_empty() {
            edits.get(self.store, obj, attr)
        } else {
            let (store, reached) = self.reach(obj, &target.via, edits)?;
            store.get(reached, attr)
        };
        (!matches!(value, Value::Unset)).then_some(value)
    }

    /// `true` if the feature of `target` has a value: an attribute set, or a non-containment
    /// reference that designates at least one object or keeps an identifier.
    fn is_set(&self, obj: ObjectId, target: &Target, edits: &Edits<'_>) -> bool {
        match target.feature {
            Feature::Attribute(_) => self.read(obj, target, edits).is_some(),
            Feature::Reference(reference) => {
                if target.via.is_empty()
                    && let Some(chosen) = edits.link(reference)
                {
                    return chosen.is_some();
                }
                self.reach(obj, &target.via, edits)
                    .is_some_and(|(store, reached)| store.has_links(reached, reference))
            }
        }
    }

    /// `true` if following `via` from `obj`, then from each object reached, comes back to
    /// `obj`. The walk stops on an empty or unresolved reference, or on an object already
    /// reached: each step reaches a new object or stops, so that it always ends.
    fn cycle(&self, obj: ObjectId, via: &[RefId], edits: &Edits<'_>) -> bool {
        // Two stores may name two objects alike.
        let same = |a: Reached<'_>, b: Reached<'_>| std::ptr::eq(a.0, b.0) && a.1 == b.1;
        let Some(mut current) = self.reach(obj, via, edits) else {
            return false;
        };
        // A chain of inheritance: a few objects.
        let mut reached: Vec<Reached<'_>> = Vec::new();
        loop {
            if same(current, (self.store, obj)) {
                return true;
            }
            if reached.iter().any(|&other| same(other, current)) {
                return false;
            }
            reached.push(current);
            // The target class of the path may be a super class of the class of the condition:
            // an object reached may then be of a sibling class, without the first reference.
            let (store, at) = current;
            if !(store.model()).is_subclass_of(store.class_of(at), via[0].owner()) {
                return false;
            }
            match walk(current, self.document, via, &Edits::default()) {
                Some(next) => current = next,
                None => return false,
            }
        }
    }

    /// `true` if `condition` holds for `obj`: see [`holds`]. A comparison without a value is
    /// false.
    pub fn holds(
        &mut self,
        condition: &CheckedCondition,
        obj: ObjectId,
        edits: &Edits<'_>,
    ) -> bool {
        self.answer(condition, obj, edits, Some(false)) == Some(true)
    }

    /// `true` if `condition`, that of a constraint, is false for `obj`. A comparison without a
    /// value has no answer, and a constraint without an answer is respected, as a `CHECK` of SQL
    /// is.
    pub fn is_violated(
        &mut self,
        condition: &CheckedCondition,
        obj: ObjectId,
        edits: &Edits<'_>,
    ) -> bool {
        self.answer(condition, obj, edits, None) == Some(false)
    }

    /// The answer of `condition` for `obj`, `None` if it has none; `absent` is that of a term
    /// that compares a value absent.
    fn answer(
        &mut self,
        condition: &CheckedCondition,
        obj: ObjectId,
        edits: &Edits<'_>,
        absent: Option<bool>,
    ) -> Option<bool> {
        match condition {
            CheckedCondition::Compare { target, op, value } => {
                match self.read(obj, target, edits) {
                    Some(stored) => Some(compare(&stored, *op, &value.as_value())),
                    None => absent,
                }
            }
            CheckedCondition::In { target, values } => match self.read(obj, target, edits) {
                Some(stored) => Some(
                    (values.iter()).any(|value| compare(&stored, CompareOp::Eq, &value.as_value())),
                ),
                None => absent,
            },
            CheckedCondition::IsSet(target) => Some(self.is_set(obj, target, edits)),
            CheckedCondition::CompareAttributes { path, op, other } => {
                match (self.read(obj, path, edits), self.read(obj, other, edits)) {
                    (Some(first), Some(second)) => Some(compare(&first, *op, &second)),
                    _ => absent,
                }
            }
            CheckedCondition::InstanceOf { via, class } => match self.reach(obj, via, edits) {
                Some((store, reached)) => {
                    let model = store.model();
                    Some(model.is_subclass_of(store.class_of(reached), *class))
                }
                None => absent,
            },
            CheckedCondition::Unique { attr, among } => {
                let term = std::ptr::from_ref(condition) as usize;
                Some(self.unique(term, obj, attr, among, edits))
            }
            CheckedCondition::Cycle { via } => Some(self.cycle(obj, via, edits)),
            CheckedCondition::And(conditions) => {
                self.combine(conditions, obj, edits, absent, false)
            }
            CheckedCondition::Or(conditions) => self.combine(conditions, obj, edits, absent, true),
            CheckedCondition::Not(condition) => {
                (self.answer(condition, obj, edits, absent)).map(|answer| !answer)
            }
        }
    }

    /// The answer of an `And` (`decisive`: false) or of an `Or` (true): the first term that
    /// gives `decisive` decides, like `&&` and `||`; else a term without an answer leaves none.
    fn combine(
        &mut self,
        conditions: &[CheckedCondition],
        obj: ObjectId,
        edits: &Edits<'_>,
        absent: Option<bool>,
        decisive: bool,
    ) -> Option<bool> {
        let mut combined = Some(!decisive);
        for condition in conditions {
            match self.answer(condition, obj, edits, absent) {
                Some(answer) if answer == decisive => return Some(decisive),
                Some(_) => {}
                None => combined = None,
            }
        }
        combined
    }

    /// `true` if no neighbour of `obj` has its value of the attribute named `attr`: the other
    /// children of its container in the references named `among`, or in the reference that holds
    /// it when `among` is empty. A neighbour without such an attribute of the same type, or a
    /// value absent, does not count. `term` identifies the `Unique` (see [`AnswerKey`]).
    fn unique(
        &mut self,
        term: usize,
        obj: ObjectId,
        attr: &str,
        among: &[String],
        edits: &Edits<'_>,
    ) -> bool {
        let store = self.store;
        let model = store.model();
        let Some(own) = model.class(store.class_of(obj)).attribute(attr) else {
            return true;
        };
        let Some(value) = ValueKey::of(edits.get(store, obj, own)) else {
            return true;
        };
        // The working copy never moves an object: its container is that of the store.
        let Some((container, holder)) = store.container(obj) else {
            return true;
        };
        let attr_type = model.attribute(own).attr_type();
        // The answers are those of the values stored.
        let is_stored = ValueKey::of(store.get(obj, own)) == Some(value);
        let answers = match &self.answers {
            Answers::Own(answers) if is_stored => answers,
            Answers::Kept(answers) if is_stored => answers,
            // The first neighbour of the same value decides.
            _ => {
                let references = neighbour_references(store, container, holder, among);
                return !references.iter().any(|&reference| {
                    store.children(container, reference).iter().any(|&child| {
                        child != obj
                            && neighbour_value(store, child, attr, attr_type) == Some(value)
                    })
                });
            }
        };
        let key = AnswerKey {
            container,
            holder,
            term,
            attr_type,
        };
        let mut answers = answers.0.borrow_mut();
        let repeated = answers.entry(key).or_insert_with(|| {
            let references = neighbour_references(store, container, holder, among);
            repeated_children(store, container, holder, &references, attr, attr_type)
        });
        !repeated.contains(&obj)
    }

    /// The number of lists whose neighbours were counted so far.
    #[cfg(test)]
    pub(crate) fn counted(&self) -> usize {
        match &self.answers {
            Answers::None => 0,
            Answers::Own(answers) => answers.counted(),
            Answers::Kept(answers) => answers.counted(),
        }
    }
}

/// The references of `container` whose children are the neighbours of a child held by
/// `holder`: those named by `among`, each once, or `holder` when `among` is empty. A name that
/// the class of this container does not know, or that is no containment reference, holds no
/// neighbour.
fn neighbour_references(
    store: &Store,
    container: ObjectId,
    holder: RefId,
    among: &[String],
) -> Vec<RefId> {
    if among.is_empty() {
        return vec![holder];
    }
    let model = store.model();
    let container_class = model.class(store.class_of(container));
    let mut references: Vec<RefId> = Vec::new();
    for reference in among
        .iter()
        .filter_map(|name| container_class.reference(name))
    {
        if model.reference(reference).is_containment() && !references.contains(&reference) {
            references.push(reference);
        }
    }
    references
}

/// The value of the attribute named `attr` of `child`, if its class has one of type
/// `attr_type` and it is set. Two enums store their literals by index: only the attributes of
/// the same type compare.
fn neighbour_value<'s>(
    store: &'s Store,
    child: ObjectId,
    attr: &str,
    attr_type: AttrType,
) -> Option<ValueKey<'s>> {
    let model = store.model();
    let theirs = model.class(store.class_of(child)).attribute(attr)?;
    if model.attribute(theirs).attr_type() != attr_type {
        return None;
    }
    ValueKey::of(store.get(child, theirs))
}

/// The children of `container` in `holder` of which a neighbour, among its children in
/// `references`, has the same value. Each value is read once: it is the whole cost.
fn repeated_children(
    store: &Store,
    container: ObjectId,
    holder: RefId,
    references: &[RefId],
    attr: &str,
    attr_type: AttrType,
) -> HashSet<ObjectId> {
    let value_of = |child| neighbour_value(store, child, attr, attr_type);
    let lengths = (references.iter()).map(|&reference| store.children(container, reference).len());
    // The values met, most often all different; with the first child of `holder` that has it, until
    // another child is found.
    let mut met: HashMap<ValueKey<'_>, Option<ObjectId>> = HashMap::with_capacity(lengths.sum());
    let mut repeated = HashSet::new();
    for &reference in references {
        for &child in store.children(container, reference) {
            let Some(value) = value_of(child) else {
                continue;
            };
            let listed = (reference == holder).then_some(child);
            match met.entry(value) {
                Entry::Vacant(entry) => {
                    entry.insert(listed);
                }
                Entry::Occupied(mut entry) => {
                    repeated.extend(entry.get_mut().take());
                    repeated.extend(listed);
                }
            }
        }
    }
    if !references.contains(&holder) {
        let children = store.children(container, holder).iter().copied();
        repeated.extend(
            children.filter(|&child| value_of(child).is_some_and(|value| met.contains_key(&value))),
        );
    }
    repeated
}

/// The object reached from `obj` by the single references `via` (`obj` itself if there is
/// none); `None` if one of them is empty or not resolved. The first step reads the working copy.
/// A containment reference reaches its only child, another reference its target.
pub fn reach(store: &Store, obj: ObjectId, via: &[RefId], edits: &Edits<'_>) -> Option<ObjectId> {
    walk((store, obj), None, via, edits).map(|(_, reached)| reached)
}

/// An object, with the store that has it.
type Reached<'s> = (&'s Store, ObjectId);

/// See [`reach`]. With `document`, the store of departure is that of a draft (see
/// [`Evaluator::in_draft`]).
fn walk<'s>(
    from: Reached<'s>,
    document: Option<&'s Store>,
    via: &[RefId],
    edits: &Edits<'_>,
) -> Option<Reached<'s>> {
    let Some((&first, rest)) = via.split_first() else {
        return Some(from);
    };
    // Only the object of departure is read through the working copy.
    let mut current = step(from, document, first, edits)?;
    for &reference in rest {
        current = step(current, document, reference, &Edits::default())?;
    }
    Some(current)
}

/// The object designated by the single reference `reference` of `obj`: its target if it is
/// resolved, or its only child for a containment reference.
fn step<'s>(
    (store, obj): Reached<'s>,
    document: Option<&'s Store>,
    reference: RefId,
    edits: &Edits<'_>,
) -> Option<Reached<'s>> {
    let shape = store.model().reference(reference);
    if shape.is_containment() {
        let child = store.children(obj, reference).first()?;
        return Some((store, *child));
    }
    if let Some(target) = edits.link(reference) {
        return target.map(|target| (store, target));
    }
    match store.link(obj, reference)? {
        LinkRef::Object(target) => Some((store, target)),
        // In the document itself, a name unresolved designates nothing: the same answer.
        LinkRef::Unresolved(name) => {
            let document = document?;
            let target = document.designations().target(shape.target(), name)?;
            Some((document, target))
        }
    }
}

/// `true` if the comparison of the value `stored` to `expected` by `op` holds. A value absent on
/// either side makes every comparison false, `NE` included. Equality is that of the document
/// (`same_value`); an order compares numbers and dates only, the others being refused by the
/// check.
fn compare(stored: &Value<'_>, op: CompareOp, expected: &Value<'_>) -> bool {
    let ordering = || order(stored, expected);
    match op {
        CompareOp::Eq => same_value(stored, expected),
        CompareOp::Ne => !same_value(stored, expected),
        CompareOp::Lt => ordering() == Some(Ordering::Less),
        CompareOp::Le => matches!(ordering(), Some(Ordering::Less | Ordering::Equal)),
        CompareOp::Gt => ordering() == Some(Ordering::Greater),
        CompareOp::Ge => matches!(ordering(), Some(Ordering::Greater | Ordering::Equal)),
        // Case-sensitive, as the equality of texts.
        CompareOp::Contains => match (stored, expected) {
            (Value::Str(text), Value::Str(part)) => text.contains(part),
            _ => false,
        },
        CompareOp::StartsWith => match (stored, expected) {
            (Value::Str(text), Value::Str(start)) => text.starts_with(start),
            _ => false,
        },
    }
}
