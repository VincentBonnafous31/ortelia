//! The definitions of the conditions, as the files write them (`app.json` today, the constraints
//! of the model files later): objects chosen by `_type_`, read by serde.
//!
//! The `///` comments of these types become the descriptions of the JSON Schema of the files.

use serde::Deserialize;

use crate::metamodel::{AttrType, Attribute};
use crate::value::is_ordered;

/// A condition on an object, chosen by `_type_`.
// `Box` for `Not`: an enum is stored by value, and a type that contains itself directly would
// have an infinite size; a `Box` is an owning pointer, like a `std::unique_ptr` in C++. The
// `Vec` of `And` and `Or` is already an indirection.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ConditionDef {
    /// True if the attribute has a value, and its comparison to `value` holds. An attribute
    /// without a value makes every comparison false, `NE` included. For an attribute that has
    /// several values, `CONTAINS` is true if one of them is equal to `value`.
    Compare(CompareDef),
    /// True if the attribute has a value equal to one of `values`; for an attribute that has
    /// several values, if one of them is.
    In(InDef),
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
    /// The comparison, allowed by the type of the attribute: `EQ` for any type; `NE` for any
    /// type but a boolean; `LT`, `LE`, `GT` and `GE` for an integer, a decimal, a date or a
    /// date-time; `CONTAINS` and `STARTS_WITH` for a text. For an attribute that has several
    /// values, of any type, `CONTAINS` only.
    pub op: CompareOp,
    /// The value, in the form of the data files: a number written with a point (`-1`, `1.5`),
    /// `true` or `false`, a date `yyyy-MM-dd`, a date-time RFC 3339 with its offset, the name of
    /// an enum literal, or the text itself.
    pub value: String,
}

/// A test of an attribute against a list of values.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct InDef {
    /// An attribute of the class, or a path through single references up to an attribute: a
    /// text, an integer, a date or an enum.
    pub path: String,
    /// At least one value.
    pub values: Vec<InValueDef>,
}

/// A value of an `In`.
// An object rather than a bare text, as `among`: in design mode, the values are the objects of a
// containment reference, added and removed one by one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct InValueDef {
    /// The value, written as that of a `Compare`.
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
    /// The comparison of the first attribute to the second, allowed by their type as for a
    /// `Compare`.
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
// An object rather than a bare name: as the values of an `In`.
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
    /// The text contains the value (case-sensitive).
    Contains,
    /// The text starts with the value (case-sensitive).
    // `rename_all = "UPPERCASE"` would give `STARTSWITH`.
    #[serde(rename = "STARTS_WITH")]
    StartsWith,
}

impl CompareOp {
    /// Every operator, in the order of the enum (and of the enum `CompareOp` of the metamodel).
    pub const ALL: [CompareOp; 8] = [
        CompareOp::Eq,
        CompareOp::Ne,
        CompareOp::Lt,
        CompareOp::Le,
        CompareOp::Gt,
        CompareOp::Ge,
        CompareOp::Contains,
        CompareOp::StartsWith,
    ];

    /// The name of the operator in the files.
    pub fn name(self) -> &'static str {
        match self {
            CompareOp::Eq => "EQ",
            CompareOp::Ne => "NE",
            CompareOp::Lt => "LT",
            CompareOp::Le => "LE",
            CompareOp::Gt => "GT",
            CompareOp::Ge => "GE",
            CompareOp::Contains => "CONTAINS",
            CompareOp::StartsWith => "STARTS_WITH",
        }
    }

    /// The operator of name `name` in the files; `None` for an unknown name.
    pub fn by_name(name: &str) -> Option<CompareOp> {
        CompareOp::ALL.into_iter().find(|op| op.name() == name)
    }

    /// `true` if the operator may compare `attribute`. The one table of the operators allowed: the
    /// check of a condition and the editor of models both read it.
    pub fn allowed_for(self, attribute: &Attribute) -> bool {
        let Some(attr_type) = attribute.single_type() else {
            // Whether one of the values is equal to that of the condition.
            return self == CompareOp::Contains;
        };
        match self {
            CompareOp::Eq => true,
            CompareOp::Ne => attr_type != AttrType::Boolean,
            CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge => is_ordered(attr_type),
            CompareOp::Contains | CompareOp::StartsWith => attr_type == AttrType::String,
        }
    }

    /// The operators allowed for an attribute (see [`CompareOp::allowed_for`]), in the order of
    /// the enum.
    pub fn allowed(attribute: &Attribute) -> impl Iterator<Item = CompareOp> {
        (CompareOp::ALL.into_iter()).filter(move |op| op.allowed_for(attribute))
    }
}

/// `true` if an `In` may test an attribute of type `attr_type`: a text, an integer, a date or an
/// enum. Not a decimal (an equality of decimals is fragile), a date-time nor a boolean (a
/// `Compare` says it). The same types for an attribute that has several values.
pub fn in_allowed(attr_type: AttrType) -> bool {
    matches!(
        attr_type,
        AttrType::String | AttrType::Int | AttrType::Date | AttrType::Enum(_)
    )
}
