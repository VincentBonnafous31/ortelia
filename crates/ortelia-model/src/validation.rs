//! The validation of the data: rules deduced from the model, valid for every application, which
//! give *problems* located on an object and one of its features.
//!
//! The rules (all of severity `ERROR` for now):
//! - a required value missing: an attribute of lower bound 1 without a value, a reference that
//!   holds fewer elements than its lower bound;
//! - a value out of the facets of its data type (pattern, `min`, `max`, `minLength`,
//!   `maxLength`, see [`Facets`]);
//! - an identifier carried by several objects that a same non-containment reference may
//!   designate;
//! - a non-containment reference left unresolved.
//!
//! [`validate`] walks the whole document; [`validate_object`] checks the rules proper to one
//! object (required values, facets) against the working copy of a form. Neither modifies
//! anything: a problem never blocks an edit nor a save.

use std::fmt;

use crate::document::OwnedValue;
use crate::message::{ToUserMessage, UserMessage};
use crate::metamodel::{AttrId, Attribute, Facets, RefId, Reference};
use crate::store::{LinkRef, ObjectId, Store};
use crate::value::Value;

pub use crate::metamodel::file::Severity;

/// The feature of an object that a problem is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    Attribute(AttrId),
    Reference(RefId),
}

/// A problem of the data: an object, one of its features, and what is wrong.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub object: ObjectId,
    pub feature: Feature,
    /// The position of the element in a list of non-containment references; 0 otherwise.
    pub position: u32,
    pub kind: ProblemKind,
}

/// What rule a [`Problem`] breaks. Never the faulty value: the field that shows it is framed.
#[derive(Debug, Clone, PartialEq)]
pub enum ProblemKind {
    /// The value is missing, or the reference holds fewer elements than `lower_bound`.
    Required {
        lower_bound: usize,
    },
    /// The text contains no match of the pattern of its data type.
    Pattern {
        pattern: String,
    },
    Min {
        min: f64,
    },
    Max {
        max: f64,
    },
    /// The text has fewer characters than allowed.
    MinLength {
        min: i64,
    },
    MaxLength {
        max: i64,
    },
    /// Another object that a same non-containment reference may designate has the same
    /// identifier.
    DuplicateIdentifier,
    /// A non-containment reference not resolved. `target` is the name of its target class;
    /// `identifier` is a value of the data, never in the log.
    Unresolved {
        target: String,
        identifier: String,
    },
}

impl Problem {
    /// The severity of the problem: `ERROR` for every rule deduced from the model. The
    /// constraints declared in a model will give theirs.
    pub fn severity(&self) -> Severity {
        Severity::Error
    }

    /// `true` for a problem that only the whole document can tell (an identifier carried by
    /// another object, a reference not resolved), and not the values of the object alone.
    pub fn is_global(&self) -> bool {
        matches!(
            self.kind,
            ProblemKind::DuplicateIdentifier | ProblemKind::Unresolved { .. }
        )
    }
}

/// The English text of the log: the rule and the limits of the model, never a value of the data.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ProblemKind::Required { lower_bound } => {
                write!(f, "required value missing (lower bound {lower_bound})")
            }
            ProblemKind::Pattern { pattern } => write!(f, "value does not match `{pattern}`"),
            ProblemKind::Min { min } => write!(f, "value below the minimum {min}"),
            ProblemKind::Max { max } => write!(f, "value above the maximum {max}"),
            ProblemKind::MinLength { min } => write!(f, "fewer than {min} characters"),
            ProblemKind::MaxLength { max } => write!(f, "more than {max} characters"),
            ProblemKind::DuplicateIdentifier => write!(f, "identifier carried by another object"),
            ProblemKind::Unresolved { target, .. } => {
                write!(f, "unresolved reference to class `{target}`")
            }
        }
    }
}

impl ToUserMessage for Problem {
    fn user_message(&self) -> UserMessage {
        // A length is never negative in practice; a negative one reads as 0.
        let count = |length: i64| usize::try_from(length).unwrap_or(0);
        match &self.kind {
            ProblemKind::Required { lower_bound } => {
                UserMessage::new("validation-required").count("lower_bound", *lower_bound)
            }
            ProblemKind::Pattern { pattern } => {
                UserMessage::new("validation-pattern").text("pattern", pattern)
            }
            ProblemKind::Min { min } => UserMessage::new("validation-min").decimal("min", *min),
            ProblemKind::Max { max } => UserMessage::new("validation-max").decimal("max", *max),
            ProblemKind::MinLength { min } => {
                UserMessage::new("validation-min-length").count("min", count(*min))
            }
            ProblemKind::MaxLength { max } => {
                UserMessage::new("validation-max-length").count("max", count(*max))
            }
            ProblemKind::DuplicateIdentifier => UserMessage::new("validation-duplicate-identifier"),
            ProblemKind::Unresolved { target, identifier } => {
                UserMessage::new("validation-unresolved")
                    .text("identifier", identifier)
                    .text("target", target)
            }
        }
    }
}

/// The working copy of a form: the values and the targets changed, not yet applied.
#[derive(Debug, Clone, Copy, Default)]
pub struct Edits<'a> {
    pub values: &'a [(AttrId, OwnedValue)],
    /// The targets chosen for single non-containment references; `None` empties one.
    pub links: &'a [(RefId, Option<ObjectId>)],
}

impl Edits<'_> {
    /// The value of `attr` in the working copy, if it changes it.
    pub fn value(&self, attr: AttrId) -> Option<&OwnedValue> {
        self.values
            .iter()
            .find(|(changed, _)| *changed == attr)
            .map(|(_, value)| value)
    }

    /// The value of `attr` of `obj` as Appliquer would write it: that of the working copy if it
    /// changes it, else that of `store`.
    pub fn get<'s>(&'s self, store: &'s Store, obj: ObjectId, attr: AttrId) -> Value<'s> {
        match self.value(attr) {
            Some(value) => value.as_value(),
            None => store.get(obj, attr),
        }
    }

    /// The target chosen in the working copy for the single non-containment reference
    /// `reference`, if it changes it: `Some(None)` empties it.
    pub fn link(&self, reference: RefId) -> Option<Option<ObjectId>> {
        self.links
            .iter()
            .find(|(changed, _)| *changed == reference)
            .map(|(_, target)| *target)
    }
}

/// Validates the whole document: the problems, in the order of the document (a depth-first walk
/// from the root, children in the order of the containment references), then, for an object, in
/// the order of the features of its class (attributes, then references).
pub fn validate(store: &Store) -> Vec<Problem> {
    let mut problems = Vec::new();
    let Some(root) = store.root() else {
        return problems;
    };
    let duplicates = store.duplicate_identifiers();
    for obj in store.descendants(root) {
        let class = store.model().class(store.class_of(obj));
        for attribute in class.attributes() {
            check_value(
                obj,
                attribute,
                store.get(obj, attribute.id()),
                &mut problems,
            );
            if attribute.is_identifier() && duplicates.contains(&obj) {
                problems.push(problem(
                    obj,
                    Feature::Attribute(attribute.id()),
                    0,
                    ProblemKind::DuplicateIdentifier,
                ));
            }
        }
        for reference in class.references() {
            check_reference(store, obj, reference, &mut problems);
        }
    }
    problems
}

/// Validates the rules proper to `obj` (required values, facets) with the values of the working
/// copy `edits`, read before those of the store: what [`validate`] would give for these rules
/// after the copy is applied. The problems that only the whole document tells
/// ([`Problem::is_global`]) are not given.
pub fn validate_object(store: &Store, obj: ObjectId, edits: &Edits<'_>) -> Vec<Problem> {
    let mut problems = Vec::new();
    let class = store.model().class(store.class_of(obj));
    for attribute in class.attributes() {
        let id = attribute.id();
        check_value(obj, attribute, edits.get(store, obj, id), &mut problems);
    }
    for reference in class.references() {
        let id = reference.id();
        let count = match edits.link(id) {
            Some(target) => usize::from(target.is_some()),
            None => element_count(store, obj, reference),
        };
        check_count(obj, reference, count, &mut problems);
    }
    problems
}

fn problem(object: ObjectId, feature: Feature, position: u32, kind: ProblemKind) -> Problem {
    Problem {
        object,
        feature,
        position,
        kind,
    }
}

/// The required value and the facets of one attribute. A value absent is not checked by the
/// facets.
fn check_value(obj: ObjectId, attribute: &Attribute, value: Value<'_>, out: &mut Vec<Problem>) {
    let feature = Feature::Attribute(attribute.id());
    if matches!(value, Value::Unset) {
        if attribute.is_required() {
            out.push(problem(
                obj,
                feature,
                0,
                ProblemKind::Required { lower_bound: 1 },
            ));
        }
        return;
    }
    if let Some(facets) = attribute.facets() {
        for kind in facet_problems(facets, &value) {
            out.push(problem(obj, feature, 0, kind));
        }
    }
}

/// What a value breaks among the facets of its data type.
fn facet_problems(facets: &Facets, value: &Value<'_>) -> Vec<ProblemKind> {
    let mut kinds = Vec::new();
    match *value {
        Value::Str(text) => {
            for pattern in facets.patterns() {
                if !pattern.is_match(text) {
                    kinds.push(ProblemKind::Pattern {
                        pattern: pattern.as_str().to_owned(),
                    });
                }
            }
            if facets.min_length().is_some() || facets.max_length().is_some() {
                // In characters, not bytes: `é` counts for one.
                let length = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
                if let Some(min) = facets.min_length().filter(|&min| length < min) {
                    kinds.push(ProblemKind::MinLength { min });
                }
                if let Some(max) = facets.max_length().filter(|&max| length > max) {
                    kinds.push(ProblemKind::MaxLength { max });
                }
            }
        }
        Value::Int(number) => check_bounds(facets, number as f64, &mut kinds),
        Value::Float(number) => check_bounds(facets, number, &mut kinds),
        // The facets of the other base types (dates, booleans) are not checked.
        _ => {}
    }
    kinds
}

fn check_bounds(facets: &Facets, number: f64, kinds: &mut Vec<ProblemKind>) {
    if let Some(min) = facets.min().filter(|&min| number < min) {
        kinds.push(ProblemKind::Min { min });
    }
    if let Some(max) = facets.max().filter(|&max| number > max) {
        kinds.push(ProblemKind::Max { max });
    }
}

/// The lower bound of a reference, then, for a non-containment one, its unresolved elements.
fn check_reference(store: &Store, obj: ObjectId, reference: &Reference, out: &mut Vec<Problem>) {
    if reference.is_containment() {
        if reference.lower_bound() > 0 {
            let count = store.children(obj, reference.id()).len();
            check_count(obj, reference, count, out);
        }
        return;
    }
    let links = store.links(obj, reference.id());
    check_count(obj, reference, links.len(), out);
    for (position, link) in links.iter().enumerate() {
        if let LinkRef::Unresolved(identifier) = link {
            let target = store.model().class(reference.target()).name();
            out.push(problem(
                obj,
                Feature::Reference(reference.id()),
                u32::try_from(position).unwrap_or(u32::MAX),
                ProblemKind::Unresolved {
                    target: target.to_owned(),
                    identifier: (*identifier).to_owned(),
                },
            ));
        }
    }
}

/// The number of elements of a reference; an unresolved one counts as an element.
fn element_count(store: &Store, obj: ObjectId, reference: &Reference) -> usize {
    if reference.is_containment() {
        store.children(obj, reference.id()).len()
    } else if reference.is_many() {
        store.links(obj, reference.id()).len()
    } else {
        usize::from(store.has_links(obj, reference.id()))
    }
}

fn check_count(obj: ObjectId, reference: &Reference, count: usize, out: &mut Vec<Problem>) {
    let lower_bound = reference.lower_bound();
    if count < lower_bound {
        out.push(problem(
            obj,
            Feature::Reference(reference.id()),
            0,
            ProblemKind::Required { lower_bound },
        ));
    }
}

#[cfg(test)]
mod tests;
