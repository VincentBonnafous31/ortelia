//! The validation of the data: rules deduced from the model, valid for every application, which
//! give *problems* located on an object and the features they are about.
//!
//! The rules deduced from the model, all of severity `ERROR`:
//! - a required value missing: an attribute that has fewer values than its lower bound, a
//!   reference that holds fewer elements than its own;
//! - a list of values longer than the upper bound of its attribute, or with twice the same value
//!   if it wants them distinct;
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

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use crate::condition::{Evaluator, is_violated};
use crate::document::OwnedValue;
use crate::draft::Draft;
use crate::message::{ToUserMessage, UserMessage};
use crate::metamodel::{
    AttrId, Attribute, ClassId, Constraint, Facets, Model, ModelError, ModelLoadError,
    ModelLoadErrorKind, RefId, Reference,
};
use crate::store::{LinkRef, ObjectId, Store};
use crate::value::{Value, ValueKey, Values};

pub use crate::metamodel::file::Severity;

/// The feature of an object that a problem is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    Attribute(AttrId),
    Reference(RefId),
}

impl Feature {
    pub fn name(self, model: &Model) -> &str {
        match self {
            Feature::Attribute(attr) => model.attribute(attr).name(),
            Feature::Reference(reference) => model.reference(reference).name(),
        }
    }

    /// The unit of an attribute, if it has one.
    pub fn unit(self, model: &Model) -> Option<&str> {
        match self {
            Feature::Attribute(attr) => model.attribute(attr).unit(),
            Feature::Reference(_) => None,
        }
    }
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
    /// A list has more values than the upper bound of its attribute.
    TooManyValues {
        upper_bound: usize,
    },
    /// A list has twice the same value, and its attribute wants them distinct (`unique`).
    RepeatedValue,
    /// Another object that a same non-containment reference may designate has the same
    /// identifier.
    DuplicateIdentifier,
    /// The identifier of an object that a non-containment reference may designate contains the
    /// separator of the qualified names (`.`, see [`crate::naming`]): a reference could not
    /// tell it from the name of an object in a container.
    IdentifierSeparator,
    /// A non-containment reference not resolved. `target` is the name of its target class;
    /// `identifier` is a value of the data, never in the log.
    Unresolved {
        target: String,
        identifier: String,
    },
    /// A non-containment reference not resolved because its name fits several objects (see
    /// [`crate::naming`]): `candidates` are their full names, sorted, ten at most. `target` and
    /// `identifier` as for [`ProblemKind::Unresolved`].
    AmbiguousReference {
        target: String,
        identifier: String,
        candidates: Vec<String>,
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
    /// An import of a model of the document whose model could not be loaded (see
    /// [`crate::analysis::ImportLinks`]), on the feature `model` of the import.
    Import(ModelLoadErrorKind),
    /// An error or a warning of the check of a configuration held by the document, given by the
    /// layers above, which know `app.json`: its message, with no value of the data of an
    /// application.
    Configuration(UserMessage),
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
            | ProblemKind::AmbiguousReference { .. }
            | ProblemKind::Compile(_)
            | ProblemKind::Import(_)
            | ProblemKind::Configuration(_) => true,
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
            ProblemKind::TooManyValues { upper_bound } => {
                write!(f, "more than {upper_bound} values")
            }
            ProblemKind::RepeatedValue => write!(f, "value repeated"),
            ProblemKind::DuplicateIdentifier => write!(f, "identifier carried by another object"),
            ProblemKind::IdentifierSeparator => write!(
                f,
                "identifier contains `{}`, the separator of qualified names",
                crate::naming::SEPARATOR
            ),
            ProblemKind::Unresolved { target, .. } => {
                write!(f, "unresolved reference to class `{target}`")
            }
            // The candidates are names of the data: not in the log.
            ProblemKind::AmbiguousReference {
                target, candidates, ..
            } => write!(
                f,
                "ambiguous reference to class `{target}` ({} candidates)",
                candidates.len()
            ),
            ProblemKind::Constraint { name, .. } => write!(f, "constraint `{name}` not satisfied"),
            ProblemKind::Compile(error) => write!(f, "model: {error}"),
            ProblemKind::Configuration(message) => write!(f, "configuration: {}", message.id),
            // The file and the error of a model file: never a value of the data.
            ProblemKind::Import(kind) => write!(
                f,
                "import: {}",
                ModelLoadError {
                    file: None,
                    kind: kind.clone()
                }
            ),
        }
    }
}

/// The message of the bound `bound` not respected, the greatest value if `is_max`: already written,
/// with its unit if it needs one.
pub fn bound_message(bound: &str, is_max: bool) -> UserMessage {
    match is_max {
        false => UserMessage::new("validation-min").text("min", bound),
        true => UserMessage::new("validation-max").text("max", bound),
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
            ProblemKind::TooManyValues { upper_bound } => {
                UserMessage::new("validation-too-many-values").count("upper_bound", *upper_bound)
            }
            ProblemKind::RepeatedValue => UserMessage::new("validation-repeated-value"),
            ProblemKind::DuplicateIdentifier => UserMessage::new("validation-duplicate-identifier"),
            ProblemKind::IdentifierSeparator => UserMessage::new("validation-identifier-separator"),
            ProblemKind::Unresolved { target, identifier } => {
                UserMessage::new("validation-unresolved")
                    .text("identifier", identifier)
                    .text("target", target)
            }
            ProblemKind::AmbiguousReference {
                target,
                identifier,
                candidates,
            } => UserMessage::new("validation-ambiguous-reference")
                .text("identifier", identifier)
                .text("target", target)
                .list("candidates", candidates),
            // The message of the model, when it gives one, is a label of the application: the
            // presentation renders it instead of this one.
            ProblemKind::Constraint { name, .. } => {
                UserMessage::new("validation-constraint").text("name", name)
            }
            ProblemKind::Compile(error) => error.user_message(),
            ProblemKind::Import(kind) => kind.user_message(),
            ProblemKind::Configuration(message) => message.clone(),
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
/// of its models (`compiled`, by object, see [`crate::analysis`]) and those of the check of a
/// configuration ([`ProblemKind::Configuration`]): after the problems of each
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
            let value = store.get(obj, attribute.id());
            check_value(obj, attribute, value, &mut problems);
            check_separator(
                store.model(),
                class.id(),
                obj,
                attribute,
                value,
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
            if evaluator.is_violated(constraint.condition(), obj, &Edits::default()) {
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
    validate_proper(store, obj, edits, |constraint| {
        is_violated(constraint.condition(), store, obj, edits)
    })
}

/// [`validate_object`] for `obj`, an object of the draft `draft`, copied from `document`: a
/// constraint that goes through a reference, kept by its name in the draft, reads its target in
/// the document.
pub fn validate_in_draft(document: &Store, draft: &Store, obj: ObjectId) -> Vec<Problem> {
    let edits = Edits::default();
    validate_proper(draft, obj, &edits, |constraint| {
        Evaluator::in_draft(draft, document).is_violated(constraint.condition(), obj, &edits)
    })
}

/// [`validate_object`], each constraint evaluated by `violated`.
fn validate_proper(
    store: &Store,
    obj: ObjectId,
    edits: &Edits<'_>,
    violated: impl Fn(&Constraint) -> bool,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    let class = store.model().class(store.class_of(obj));
    for attribute in class.attributes() {
        let value = edits.get(store, obj, attribute.id());
        check_value(obj, attribute, value, &mut problems);
        check_separator(
            store.model(),
            class.id(),
            obj,
            attribute,
            value,
            &mut problems,
        );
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
        if !constraint.is_global() && violated(constraint) {
            problems.push(constraint_problem(obj, constraint));
        }
    }
    problems
}

/// Validates the objects of `draft`, which are to be added to a list of `parent`, an object of
/// `document`: the rules proper to each one ([`validate_object`]), and for those of the list, a
/// name that another object of the document has already.
///
/// A draft keeps the targets of its references by name: a constraint that reads one of them has
/// no value before the objects are in the document, whose validation tells it then.
pub fn validate_new(document: &Store, parent: ObjectId, draft: &Draft) -> Vec<Problem> {
    let store = draft.store();
    let mut problems = Vec::new();
    for &head in draft.heads() {
        let class = store.class_of(head);
        if let Some(name) = store.identifier_of(head)
            && let Some(attribute) = store.model().class(class).identifier()
            && document.is_name_taken(parent, class, name)
        {
            let feature = Feature::Attribute(attribute);
            problems.push(problem(head, feature, 0, ProblemKind::DuplicateIdentifier));
        }
        for obj in store.descendants(head) {
            let edits = Edits::default();
            // A constraint that cannot be told yet gives no problem.
            let violated = |constraint: &Constraint| {
                let condition = constraint.condition();
                let untold = store.unresolved_count() > 0 && condition.follows_links(store.model());
                !untold && is_violated(condition, store, obj, &edits)
            };
            problems.extend(validate_proper(store, obj, &edits, violated));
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

/// The identifier of an object of a class that a non-containment reference may designate must
/// not contain the separator of the qualified names: `J.Dupont` would read as the object
/// `Dupont` in a container `J`.
fn check_separator(
    model: &Model,
    class: ClassId,
    obj: ObjectId,
    attribute: &Attribute,
    value: Value<'_>,
    out: &mut Vec<Problem>,
) {
    if attribute.is_identifier()
        && model.is_designable(class)
        && matches!(value, Value::Str(text) if text.contains(crate::naming::SEPARATOR))
    {
        out.push(problem(
            obj,
            Feature::Attribute(attribute.id()),
            0,
            ProblemKind::IdentifierSeparator,
        ));
    }
}

/// The number of values of one attribute, their facets, and the values repeated of a list that
/// wants them distinct. A value absent is not checked by the facets.
fn check_value(obj: ObjectId, attribute: &Attribute, value: Value<'_>, out: &mut Vec<Problem>) {
    let mut report = |kind| {
        let feature = Feature::Attribute(attribute.id());
        out.push(problem(obj, feature, 0, kind));
    };
    let (count, lower_bound) = (value.count(), attribute.lower_bound());
    if count < lower_bound {
        report(ProblemKind::Required { lower_bound });
    }
    if let Value::List(values) = value {
        list_problems(attribute, values)
            .into_iter()
            .for_each(&mut report);
    }
    if let Some(facets) = attribute.facets() {
        facet_problems(facets, value).into_iter().for_each(report);
    }
}

/// What only a list can break: the upper bound of its attribute, and its values distinct.
// Apart: inlined, its set would make the check of every single value slower.
#[inline(never)]
fn list_problems(attribute: &Attribute, values: Values<'_>) -> Vec<ProblemKind> {
    let mut kinds = Vec::new();
    if let Some(upper_bound) = attribute.upper_bound().filter(|&max| values.len() > max) {
        kinds.push(ProblemKind::TooManyValues { upper_bound });
    }
    let mut met = HashSet::new();
    let mut keys = values.iter().filter_map(ValueKey::of);
    if attribute.is_unique() && keys.any(|key| !met.insert(key)) {
        kinds.push(ProblemKind::RepeatedValue);
    }
    kinds
}

/// What a value breaks among the facets of its data type, each facet once, whatever the number of
/// values of a list that break it. Also used by the compilation of the model, which refuses a
/// default value that breaks one.
pub(crate) fn facet_problems(facets: &Facets, value: Value<'_>) -> Vec<ProblemKind> {
    let mut kinds = Vec::new();
    for value in value.each() {
        for kind in broken_facets(facets, value) {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    kinds
}

/// What the single value `value` breaks.
fn broken_facets(facets: &Facets, value: Value<'_>) -> Vec<ProblemKind> {
    let mut kinds = Vec::new();
    match value {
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

/// The largest number of candidates that the problem of an ambiguous reference cites.
const MAX_CANDIDATES: usize = 10;

/// The lower bound of a reference, then, for a non-containment one, its unresolved elements:
/// ambiguous among the names kept by the store (built only when a reference is unresolved),
/// or not found.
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
            let target = store.model().class_name(reference.target()).into_owned();
            let identifier = (*identifier).to_owned();
            let mut candidates = store
                .designations()
                .candidates(reference.target(), &identifier);
            let kind = if candidates.is_empty() {
                ProblemKind::Unresolved { target, identifier }
            } else {
                candidates.truncate(MAX_CANDIDATES);
                ProblemKind::AmbiguousReference {
                    target,
                    identifier,
                    candidates,
                }
            };
            out.push(problem(
                obj,
                Feature::Reference(reference.id()),
                u32::try_from(position).unwrap_or(u32::MAX),
                kind,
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
