//! The validation of the data: rules deduced from the model, valid for every application, which
//! give *problems* located on an object and the features they are about.
//!
//! The rules deduced from the model, all of severity `ERROR`:
//! - a required value missing: an attribute of lower bound 1 without a value, a reference that
//!   holds fewer elements than its lower bound;
//! - a value out of the facets of its data type (pattern, `min`, `max`, `minLength`,
//!   `maxLength`, see [`Facets`]);
//! - an identifier carried by several objects that a same non-containment reference may
//!   designate;
//! - a non-containment reference left unresolved.
//!
//! Then the constraints that the model declares for the class of an object (and its super
//! classes), each of its own severity, whose condition must hold.
//!
//! [`validate`] walks the whole document; [`validate_object`] checks the rules proper to one
//! object (required values, facets, constraints that read the object alone) against the working
//! copy of a form. Neither modifies
//! anything: a problem never blocks an edit nor a save.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use crate::condition::{Evaluator, holds};
use crate::document::OwnedValue;
use crate::message::{ToUserMessage, UserMessage};
use crate::metamodel::{AttrId, Attribute, Constraint, Facets, ModelError, RefId, Reference};
use crate::store::{LinkRef, ObjectId, Store};
use crate::value::Value;

pub use crate::metamodel::file::Severity;

/// The feature of an object that a problem is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    Attribute(AttrId),
    Reference(RefId),
}

/// A problem of the data: an object, the features it is about (see [`Problem::features`]),
/// and what is wrong.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub object: ObjectId,
    /// The feature of a rule deduced from the model; always `None` for a constraint, whose
    /// features are in its kind (see [`Problem::features`]).
    pub feature: Option<Feature>,
    /// The position of the element in a list of non-containment references; 0 otherwise.
    pub position: u32,
    /// `Error` for the rules deduced from the model; that of the constraint otherwise.
    pub severity: Severity,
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
    /// A constraint of the model whose condition is false for the object. `message` is the key
    /// of the label of its message, if the model gives one; `global`: its condition reads the
    /// neighbours of the object (see [`Constraint::is_global`](crate::metamodel::Constraint)).
    Constraint {
        name: String,
        message: Option<String>,
        global: bool,
        /// The features the condition reads, shared with the compiled model (see
        /// [`Constraint::features`](crate::metamodel::Constraint)); empty: the object only.
        features: Arc<[Feature]>,
    },
    /// An error of the compilation of a model of Ortelia held by the document (see
    /// [`crate::analysis`]), on the object and the feature that cause it.
    Compile(ModelError),
}

impl Problem {
    /// The features the problem is about: that of a rule deduced from the model, those of a
    /// constraint; empty for a problem on the object only.
    pub fn features(&self) -> &[Feature] {
        match &self.kind {
            ProblemKind::Constraint { features, .. } => features,
            _ => self.feature.as_slice(),
        }
    }

    /// `true` if the problem is about `feature`.
    pub fn is_about(&self, feature: Feature) -> bool {
        self.features().contains(&feature)
    }

    /// `true` for a problem that only the whole document can tell (an identifier carried by
    /// another object, a reference not resolved, a constraint that reads the neighbours), and
    /// not the values of the object alone.
    pub fn is_global(&self) -> bool {
        match self.kind {
            ProblemKind::DuplicateIdentifier
            | ProblemKind::Unresolved { .. }
            | ProblemKind::Compile(_) => true,
            ProblemKind::Constraint { global, .. } => global,
            _ => false,
        }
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
            ProblemKind::Constraint { name, .. } => write!(f, "constraint `{name}` not satisfied"),
            ProblemKind::Compile(error) => write!(f, "model: {error}"),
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
            // The message of the model, when it gives one, is a label of the application: the
            // presentation renders it instead of this one.
            ProblemKind::Constraint { name, .. } => {
                UserMessage::new("validation-constraint").text("name", name)
            }
            ProblemKind::Compile(error) => error.user_message(),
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
/// the order of the features of its class (attributes, then references), then in the order of
/// its constraints (those of its super classes first).
pub fn validate(store: &Store) -> Vec<Problem> {
    validate_with(store, &HashMap::new())
}

/// Validates the whole document as [`validate`] does, and adds the problems of the compilation
/// of its models (`compiled`, by object, see [`crate::analysis`]): after the problems of each
/// object, those whose feature none of its errors is about. The validation prevails: a field is
/// never framed twice for the same fault. A warning or an information does not mask an error of
/// the compilation: the field would then show a lesser severity than the fault, which refuses
/// the model at the opening of an application.
pub fn validate_with(store: &Store, compiled: &HashMap<ObjectId, Vec<Problem>>) -> Vec<Problem> {
    let mut problems = Vec::new();
    let Some(root) = store.root() else {
        return problems;
    };
    let duplicates = store.duplicate_identifiers();
    // One evaluator for the whole document: the neighbours of a `Unique` are counted once per
    // container.
    let mut evaluator = Evaluator::new(store);
    for obj in store.descendants(root) {
        let first = problems.len();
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
        for constraint in store.model().constraints_of(class.id()) {
            if !evaluator.holds(constraint.condition(), obj, &Edits::default()) {
                problems.push(constraint_problem(obj, constraint));
            }
        }
        if let Some(errors) = compiled.get(&obj) {
            let own = first..problems.len();
            for error in errors {
                let masked = error.feature.is_some_and(|feature| {
                    problems[own.clone()].iter().any(|problem| {
                        problem.severity == Severity::Error && problem.is_about(feature)
                    })
                });
                if !masked {
                    problems.push(error.clone());
                }
            }
        }
    }
    problems
}

/// Validates the rules proper to `obj` (required values, facets, constraints that do not read
/// the neighbours) with the values of the working copy `edits`, read before those of the store: what [`validate`] would give for these rules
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
    // The constraints that read the neighbours are global: the document tells them.
    for constraint in store.model().constraints_of(class.id()) {
        if !constraint.is_global() && !holds(constraint.condition(), store, obj, edits) {
            problems.push(constraint_problem(obj, constraint));
        }
    }
    problems
}

/// The problem of `constraint`, whose condition is false for `obj`.
fn constraint_problem(obj: ObjectId, constraint: &Constraint) -> Problem {
    Problem {
        object: obj,
        feature: None,
        position: 0,
        severity: constraint.severity(),
        kind: ProblemKind::Constraint {
            name: constraint.name().to_owned(),
            message: constraint.message().map(str::to_owned),
            global: constraint.is_global(),
            features: Arc::clone(constraint.features()),
        },
    }
}

/// A problem of a rule deduced from the model: always on a feature, of severity `Error`.
fn problem(object: ObjectId, feature: Feature, position: u32, kind: ProblemKind) -> Problem {
    Problem {
        object,
        feature: Some(feature),
        position,
        severity: Severity::Error,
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

/// What a value breaks among the facets of its data type. Also used by the compilation of the
/// model, which refuses a default value that breaks one.
pub(crate) fn facet_problems(facets: &Facets, value: &Value<'_>) -> Vec<ProblemKind> {
    let mut kinds = Vec::new();
    match *value {
        Value::Str(text) => {
            if let Some(pattern) = facets.pattern().filter(|p| !p.is_match(text)) {
                kinds.push(ProblemKind::Pattern {
                    pattern: pattern.as_str().to_owned(),
                });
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
