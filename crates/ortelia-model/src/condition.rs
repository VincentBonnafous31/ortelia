//! The structured conditions: a comparison of an attribute to a value or to another attribute, a
//! value present, the class of an object, a value unique among the neighbours of the object, a
//! cycle of references, and their combinations by `And`, `Or` and `Not`. They are objects chosen
//! by `_type_`, not expressions in a text, so that the design mode can edit them with forms.
//!
//! A condition is about the objects of one class: that of the presentation that declares it in
//! `app.json`, later that of the constraint of a model file. It is checked once, when the file is
//! opened ([`check_condition`]): its paths are resolved to identifiers and its values read by
//! [`parse_storable`](crate::value::parse_storable), so that evaluating it ([`holds`]) is
//! neither a lookup of a name nor a reading of a text, except for [`CheckedCondition::Unique`].
//!
//! - [`file`]: the definitions read by serde;
//! - `check`: the check against a class, and its errors ([`ConditionError`]);
//! - `eval`: the evaluation on an object, possibly through the working copy of a form.

mod check;
mod eval;
pub mod file;

use std::fmt;

use crate::document::OwnedValue;
use crate::message::{ToUserMessage, UserMessage};
use crate::metamodel::{ClassId, Model, RefId};
use crate::validation::Feature;

pub use check::{
    ClassNames, ResolvedAttribute, check_condition, check_condition_in, resolve_attribute,
};
pub use eval::{Evaluator, UniqueAnswers, holds, is_violated, reach};
pub use file::{
    AmongDef, CompareAttributesDef, CompareDef, CompareOp, ConditionDef, ConditionListDef,
    CycleDef, InDef, InValueDef, InstanceOfDef, IsSetDef, NotDef, UniqueDef, in_allowed,
};

/// A condition, checked against its class.
// `PartialEq` without `Eq`: a value may be an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckedCondition {
    /// The feature of the target is an attribute; the value is never `OwnedValue::Unset`, and is
    /// of the type of the attribute.
    Compare {
        target: Target,
        op: CompareOp,
        value: OwnedValue,
    },
    /// The feature of the target is an attribute of a type that [`in_allowed`] accepts; the
    /// values, at least one, are never `OwnedValue::Unset`, and are of its type.
    In {
        target: Target,
        values: Vec<OwnedValue>,
    },
    /// An attribute has a value, or a non-containment reference designates at least one object
    /// (or keeps an identifier).
    IsSet(Target),
    /// The features of both targets are attributes of the same type.
    CompareAttributes {
        path: Target,
        op: CompareOp,
        other: Target,
    },
    /// The single references followed from the object (none: the object itself), and the class.
    InstanceOf {
        via: Vec<RefId>,
        class: ClassId,
    },
    /// Names, not identifiers: the neighbours may be of classes without a common ancestor (a
    /// class and an enum), whose attributes `name` are distinct identifiers. `among` empty: the
    /// reference that contains the object.
    Unique {
        attr: String,
        among: Vec<String>,
    },
    /// The single references followed at each step; at least one.
    Cycle {
        via: Vec<RefId>,
    },
    /// At least one condition.
    And(Vec<CheckedCondition>),
    /// At least one condition.
    Or(Vec<CheckedCondition>),
    Not(Box<CheckedCondition>),
}

impl CheckedCondition {
    /// `true` if the condition, or one of its terms, reads an object through a non-containment
    /// reference: its value depends on the target, and not only on the content of the object.
    pub fn follows_links(&self, model: &Model) -> bool {
        let links = |via: &[RefId]| via.iter().any(|&r| !model.reference(r).is_containment());
        match self {
            CheckedCondition::Compare { target, .. }
            | CheckedCondition::In { target, .. }
            | CheckedCondition::IsSet(target) => links(&target.via),
            CheckedCondition::CompareAttributes { path, other, .. } => {
                links(&path.via) || links(&other.via)
            }
            CheckedCondition::InstanceOf { via, .. } | CheckedCondition::Cycle { via } => {
                links(via)
            }
            CheckedCondition::Unique { .. } => false,
            CheckedCondition::And(conditions) | CheckedCondition::Or(conditions) => conditions
                .iter()
                .any(|condition| condition.follows_links(model)),
            CheckedCondition::Not(condition) => condition.follows_links(model),
        }
    }

    /// `true` if the condition, or one of its terms, is a `Unique`: it reads the neighbours of
    /// the object, which the working copy of a form does not change.
    pub fn reads_neighbours(&self) -> bool {
        match self {
            CheckedCondition::Unique { .. } => true,
            CheckedCondition::And(conditions) | CheckedCondition::Or(conditions) => {
                conditions.iter().any(CheckedCondition::reads_neighbours)
            }
            CheckedCondition::Not(condition) => condition.reads_neighbours(),
            CheckedCondition::Compare { .. }
            | CheckedCondition::In { .. }
            | CheckedCondition::IsSet(_)
            | CheckedCondition::CompareAttributes { .. }
            | CheckedCondition::InstanceOf { .. }
            | CheckedCondition::Cycle { .. } => false,
        }
    }
}

/// The end of a path: the single references followed from the object (none for a feature of the
/// object itself), then the feature read on the object reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub via: Vec<RefId>,
    pub feature: Feature,
}

/// An error of a condition, found by [`check_condition`]: where it is in the condition, and what
/// is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionError {
    /// The location of the faulty condition, from the one given to the check:
    /// `icon.rules[0].when.conditions[1]`.
    pub location: String,
    pub kind: ConditionErrorKind,
}

/// What is wrong in a condition. The message for the user cites what the file gives; the file
/// that declares the condition gives the class and the location around it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConditionErrorKind {
    /// A segment of `path` is neither an attribute nor a reference of `class`, the class reached
    /// by the segments before it.
    UnknownSegment {
        path: String,
        segment: String,
        class: String,
    },
    /// A segment of `path` before the last one is a multiple reference.
    ListInPath { path: String, segment: String },
    /// A segment of `path` before the last one is an attribute, which a path cannot follow.
    AttributeInPath { path: String, segment: String },
    /// `path` ends on a reference where an attribute is needed (`Compare`, `CompareAttributes`,
    /// `Unique`).
    NotAnAttribute { path: String },
    /// `path` of an `IsSet` ends on a containment reference, whose presence is not tested.
    ContainmentNotSet { path: String },
    /// `path` does not end on a single reference (`InstanceOf`, `Cycle`).
    NotASingleReference { path: String },
    /// The value of a comparison cannot be read as a value of the attribute of `path`.
    InvalidValue { path: String, value: String },
    /// The operator `op` may not compare the attribute of `path`, by its type (see
    /// [`CompareOp::allowed_for`]): an order on a text, `NE` on a boolean, `CONTAINS` on an
    /// integer…
    OperatorNotAllowed { path: String, op: String },
    /// The operator `op` may not compare the attribute of `path`, which has several values: only
    /// `CONTAINS` may.
    OperatorOnList { path: String, op: String },
    /// The attribute of `path` has several values, and the condition `kind` (`CompareAttributes`,
    /// `Unique`) reads only one.
    ListNotAllowed { path: String, kind: String },
    /// The attribute of `path` of an `In` is of a type that [`in_allowed`] refuses.
    InNotAllowed { path: String },
    /// The two attributes of a `CompareAttributes` are not of the same type.
    DifferentTypes { path: String, other: String },
    /// An `And` or an `Or` has no condition, or an `In` no value (`kind`).
    EmptyList { kind: String },
    /// The class of an `InstanceOf` is not in the model.
    UnknownClass { class: String },
    /// The class of an `InstanceOf` is a name that fits several classes of the model (see
    /// [`crate::naming`]): `candidates`, their full names, sorted.
    AmbiguousClass {
        class: String,
        candidates: Vec<String>,
    },
    /// The class of an `InstanceOf` of a constraint is declared only by a model file that the
    /// file of the constraint does not import: `file`.
    NotImported { class: String, file: String },
    /// A name of the `among` of a `Unique` is no containment reference of a class that can
    /// contain the objects of the class of the condition.
    UnknownSibling { name: String },
    /// The target class of the path of a `Cycle` is neither the class of the condition, one of
    /// its super classes nor one of its subclasses: the walk can never come back to the object.
    CycleImpossible { path: String },
}

/// The English text of the log.
impl fmt::Display for ConditionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "condition `{}`: {}", self.location, self.kind)
    }
}

impl fmt::Display for ConditionErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConditionErrorKind::UnknownSegment {
                path,
                segment,
                class,
            } => write!(
                f,
                "path `{path}`: `{segment}` is neither an attribute nor a reference of `{class}`"
            ),
            ConditionErrorKind::ListInPath { path, segment } => write!(
                f,
                "path `{path}`: `{segment}` is a multiple reference, which a path cannot follow"
            ),
            ConditionErrorKind::AttributeInPath { path, segment } => write!(
                f,
                "path `{path}`: `{segment}` is an attribute, which a path cannot follow"
            ),
            ConditionErrorKind::NotAnAttribute { path } => {
                write!(f, "`{path}` is not an attribute")
            }
            ConditionErrorKind::ContainmentNotSet { path } => write!(
                f,
                "`{path}` is a containment reference: `IsSet` tests an attribute or a \n                 non-containment reference"
            ),
            ConditionErrorKind::NotASingleReference { path } => {
                write!(f, "`{path}` is not a single reference")
            }
            ConditionErrorKind::InvalidValue { path, value } => {
                write!(f, "`{value}` is not a value of the type of `{path}`")
            }
            ConditionErrorKind::OperatorNotAllowed { path, op } => write!(
                f,
                "`{op}` cannot compare `{path}`: its type does not allow it"
            ),
            ConditionErrorKind::OperatorOnList { path, op } => write!(
                f,
                "`{op}` cannot compare `{path}`, which has several values: only `CONTAINS` can"
            ),
            ConditionErrorKind::ListNotAllowed { path, kind } => {
                write!(f, "`{kind}` cannot read `{path}`, which has several values")
            }
            ConditionErrorKind::InNotAllowed { path } => write!(
                f,
                "`In` cannot test `{path}`: only a text, an integer, a date or an enum can be"
            ),
            ConditionErrorKind::DifferentTypes { path, other } => {
                write!(f, "`{path}` and `{other}` are not of the same type")
            }
            ConditionErrorKind::EmptyList { kind } => write!(f, "`{kind}` has an empty list"),
            ConditionErrorKind::UnknownClass { class } => {
                write!(f, "class `{class}` is not in the model")
            }
            ConditionErrorKind::AmbiguousClass { class, candidates } => write!(
                f,
                "class name `{class}` is ambiguous: it fits {}",
                crate::metamodel::quoted_list(candidates)
            ),
            ConditionErrorKind::NotImported { class, file } => write!(
                f,
                "class `{class}` is declared in `{file}`, which this file does not import"
            ),
            ConditionErrorKind::UnknownSibling { name } => write!(
                f,
                "`{name}` is no containment reference that can hold the neighbours of the object"
            ),
            ConditionErrorKind::CycleImpossible { path } => write!(
                f,
                "following `{path}` can never come back to the object: its target class is not \
                 related to the class of the condition"
            ),
        }
    }
}

impl std::error::Error for ConditionError {}

/// The message of what is wrong, without the location: the message of the file that declares
/// the condition gives the location, the class, and nests this one (`config-condition`).
impl ToUserMessage for ConditionErrorKind {
    fn user_message(&self) -> UserMessage {
        let m = UserMessage::new;
        match self {
            ConditionErrorKind::UnknownSegment {
                path,
                segment,
                class,
            } => m("condition-unknown-segment")
                .text("path", path)
                .text("segment", segment)
                .text("class", class),
            ConditionErrorKind::ListInPath { path, segment } => m("condition-list-in-path")
                .text("path", path)
                .text("segment", segment),
            ConditionErrorKind::AttributeInPath { path, segment } => {
                m("condition-attribute-in-path")
                    .text("path", path)
                    .text("segment", segment)
            }
            ConditionErrorKind::NotAnAttribute { path } => {
                m("condition-not-an-attribute").text("path", path)
            }
            ConditionErrorKind::ContainmentNotSet { path } => {
                m("condition-containment-not-set").text("path", path)
            }
            ConditionErrorKind::NotASingleReference { path } => {
                m("condition-not-a-single-reference").text("path", path)
            }
            ConditionErrorKind::InvalidValue { path, value } => m("condition-invalid-value")
                .text("path", path)
                .text("value", value),
            ConditionErrorKind::OperatorNotAllowed { path, op } => {
                m("condition-operator-not-allowed")
                    .text("path", path)
                    .text("op", op)
            }
            ConditionErrorKind::OperatorOnList { path, op } => m("condition-operator-on-list")
                .text("path", path)
                .text("op", op),
            ConditionErrorKind::ListNotAllowed { path, kind } => m("condition-list-not-allowed")
                .text("path", path)
                .text("kind", kind),
            ConditionErrorKind::InNotAllowed { path } => {
                m("condition-in-not-allowed").text("path", path)
            }
            ConditionErrorKind::DifferentTypes { path, other } => m("condition-different-types")
                .text("path", path)
                .text("other", other),
            ConditionErrorKind::EmptyList { kind } => m("condition-empty-list").text("kind", kind),
            ConditionErrorKind::UnknownClass { class } => {
                m("condition-unknown-class").text("class", class)
            }
            ConditionErrorKind::AmbiguousClass { class, candidates } => {
                m("condition-ambiguous-class")
                    .text("class", class)
                    .list("candidates", candidates)
            }
            ConditionErrorKind::NotImported { class, file } => m("condition-not-imported")
                .text("class", class)
                .text("file", file),
            ConditionErrorKind::UnknownSibling { name } => {
                m("condition-unknown-sibling").text("name", name)
            }
            ConditionErrorKind::CycleImpossible { path } => {
                m("condition-cycle-impossible").text("path", path)
            }
        }
    }
}

/// One example of each kind of error, for [`crate::message::samples`].
#[cfg(feature = "test-support")]
pub(crate) fn samples() -> Vec<ConditionErrorKind> {
    let s = |text: &str| text.to_owned();
    vec![
        ConditionErrorKind::UnknownSegment {
            path: s("type.nom"),
            segment: s("nom"),
            class: s("Type"),
        },
        ConditionErrorKind::ListInPath {
            path: s("attributes.name"),
            segment: s("attributes"),
        },
        ConditionErrorKind::AttributeInPath {
            path: s("name.x"),
            segment: s("name"),
        },
        ConditionErrorKind::NotAnAttribute {
            path: s("superClass"),
        },
        ConditionErrorKind::ContainmentNotSet {
            path: s("packages"),
        },
        ConditionErrorKind::NotASingleReference { path: s("name") },
        ConditionErrorKind::InvalidValue {
            path: s("upperBound"),
            value: s("beaucoup"),
        },
        ConditionErrorKind::OperatorNotAllowed {
            path: s("nom"),
            op: s("LT"),
        },
        ConditionErrorKind::OperatorOnList {
            path: s("tags"),
            op: s("EQ"),
        },
        ConditionErrorKind::ListNotAllowed {
            path: s("seuils"),
            kind: s("CompareAttributes"),
        },
        ConditionErrorKind::InNotAllowed { path: s("taille") },
        ConditionErrorKind::DifferentTypes {
            path: s("name"),
            other: s("upperBound"),
        },
        ConditionErrorKind::EmptyList { kind: s("And") },
        ConditionErrorKind::UnknownClass {
            class: s("Enumere"),
        },
        ConditionErrorKind::AmbiguousClass {
            class: s("Personne"),
            candidates: vec![s("annuaire.Personne"), s("rh.Personne")],
        },
        ConditionErrorKind::NotImported {
            class: s("Cercle"),
            file: s("formes.model.json"),
        },
        ConditionErrorKind::UnknownSibling { name: s("types") },
        ConditionErrorKind::CycleImpossible { path: s("type") },
    ]
}

#[cfg(test)]
mod tests;
