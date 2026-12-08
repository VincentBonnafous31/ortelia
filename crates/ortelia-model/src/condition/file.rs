//! The definitions of the conditions, as the files write them (`app.json` today, the constraints
//! of the model files later): objects chosen by `_type_`, read by serde.
//!
//! The `///` comments of these types become the descriptions of the JSON Schema of the files.

use serde::Deserialize;

/// A condition on an object, chosen by `_type_`.
// `Box` for `Not`: an enum is stored by value, and a type that contains itself directly would
// have an infinite size; a `Box` is an owning pointer, like a `std::unique_ptr` in C++. The
// `Vec` of `And` and `Or` is already an indirection.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ConditionDef {
    /// True if the attribute has a value, and its comparison to `value` holds. An attribute
    /// without a value makes every comparison false, `NE` included.
    Compare(CompareDef),
    /// True if the attribute has a value, or if the non-containment reference designates at
    /// least one object or keeps an identifier.
    IsSet(IsSetDef),
    /// True if both attributes have a value, and the comparison of the first to the second
    /// holds.
    CompareAttributes(CompareAttributesDef),
    /// True if the object, or the object designated by `path`, is of the class `class` or of one
    /// of its subclasses.
    InstanceOf(InstanceOfDef),
    /// True if no neighbour of the object has the same value of the attribute `path`.
    Unique(UniqueDef),
    /// True if following the reference `path` from the object, then from the object reached,
    /// and so on, comes back to the object.
    Cycle(CycleDef),
    /// True if all its conditions hold.
    And(ConditionListDef),
    /// True if at least one of its conditions holds.
    Or(ConditionListDef),
    /// True if its condition does not hold.
    Not(NotDef),
}

/// A comparison of an attribute to a value.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct CompareDef {
    /// An attribute of the class, inherited ones included, or a path through single references
    /// up to an attribute (`superClass.abstract`).
    pub path: String,
    /// The comparison. `LT`, `LE`, `GT` and `GE` only for an integer, a decimal, a date or a
    /// date-time.
    pub op: CompareOp,
    /// The value, in the form of the data files: a number written with a point (`-1`, `1.5`),
    /// `true` or `false`, a date `yyyy-MM-dd`, a date-time RFC 3339 with its offset, the name of
    /// an enum literal, or the text itself.
    pub value: String,
}

/// A test of the presence of a value.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct IsSetDef {
    /// An attribute or a non-containment reference of the class, inherited ones included, or a
    /// path through single references up to one of them (`superClass.name`).
    pub path: String,
}

/// A comparison of two attributes of the object.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct CompareAttributesDef {
    /// The first attribute, or a path up to it.
    pub path: String,
    /// The comparison of the first attribute to the second. `LT`, `LE`, `GT` and `GE` only for
    /// integers, decimals, dates or date-times.
    pub op: CompareOp,
    /// The second attribute, of the same type as the first, or a path up to it.
    pub other: String,
}

/// A test of the class of an object.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct InstanceOfDef {
    /// A single reference of the class, or a path through single references: the object it
    /// designates is tested. Absent: the object itself is tested.
    #[serde(default)]
    pub path: Option<String>,
    /// The name of a class of the model.
    pub class: String,
}

/// A test of uniqueness among the neighbours of the object.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct UniqueDef {
    /// An attribute of the class. A neighbour compares the attribute of the same name of its
    /// class; a neighbour without one, or a value absent, does not count.
    pub path: String,
    /// The containment references of the container of the object whose objects are its
    /// neighbours. Absent: the reference that contains the object.
    #[serde(default)]
    pub among: Vec<AmongDef>,
}

/// A containment reference whose objects are neighbours for a `Unique`.
// An object rather than a bare name: the metamodel describes the model files, and it has no
// multivalued attributes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AmongDef {
    /// The name of a containment reference of the container of the object.
    pub reference: String,
}

/// A test of a cycle of references.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct CycleDef {
    /// A single reference of the class, or a path through single references, whose target class
    /// is the class of the condition, one of its super classes or one of its subclasses.
    pub path: String,
}

/// The conditions of an `And` or an `Or`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ConditionListDef {
    /// At least one condition.
    pub conditions: Vec<ConditionDef>,
}

/// The condition that a `Not` negates.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NotDef {
    pub condition: Box<ConditionDef>,
}

/// The operator of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "UPPERCASE")]
pub enum CompareOp {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Less than.
    Lt,
    /// Less than or equal.
    Le,
    /// Greater than.
    Gt,
    /// Greater than or equal.
    Ge,
}

impl CompareOp {
    /// The name of the operator in the files.
    pub fn name(self) -> &'static str {
        match self {
            CompareOp::Eq => "EQ",
            CompareOp::Ne => "NE",
            CompareOp::Lt => "LT",
            CompareOp::Le => "LE",
            CompareOp::Gt => "GT",
            CompareOp::Ge => "GE",
        }
    }

    /// `true` for an operator that needs an order: `LT`, `LE`, `GT`, `GE`.
    pub fn is_order(self) -> bool {
        !matches!(self, CompareOp::Eq | CompareOp::Ne)
    }
}
