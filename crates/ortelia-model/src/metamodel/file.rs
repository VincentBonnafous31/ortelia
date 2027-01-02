//! The model file format (`*.model.json`, format 0.14), as read by serde.
//!
//! These structs mirror the file one to one; `compile.rs` turns them into a [`Model`].
//! `deny_unknown_fields` rejects a misspelt key (serde_json's error then names the key, with its
//! line and column), and `rename_all = "camelCase"` maps `lowerBound` to `lower_bound`.
//!
//! [`Model`]: super::Model

use serde::Deserialize;

use crate::condition::ConditionDef;

/// A whole model file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ModelFile {
    pub format_version: String,
    /// The models whose types this file uses: a file relative to this one, or a model built into
    /// Ortelia by its reserved name (`ortelia:metamodel`).
    #[serde(default)]
    pub imports: Vec<ImportDef>,
    #[serde(default)]
    pub packages: Vec<PackageDef>,
}

/// An import of a model file.
// An object rather than a bare text: the metamodel, which describes the model files, has no
// multivalued attribute.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ImportDef {
    /// The model imported: a path relative to the folder of the file that imports it, or the
    /// reserved name of a model built into Ortelia (`ortelia:metamodel`).
    pub model: String,
}

impl ModelFile {
    /// Parses the text of a model file.
    pub fn parse(text: &str) -> Result<ModelFile, serde_json::Error> {
        serde_json::from_str(text)
    }
}

/// A package: classes, enums, data types, and nested packages.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PackageDef {
    pub name: String,
    #[serde(default)]
    pub packages: Vec<PackageDef>,
    #[serde(default)]
    pub classes: Vec<ClassDef>,
    #[serde(default)]
    pub enums: Vec<EnumDef>,
    #[serde(default)]
    pub data_types: Vec<DataTypeDef>,
}

/// A class, with its own attributes and containment references (not the inherited ones).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ClassDef {
    pub name: String,
    #[serde(default)]
    pub super_class: Option<String>,
    #[serde(default, rename = "abstract")]
    pub is_abstract: bool,
    /// `true` if a name written to designate an object of the class, or of its subclasses, keeps
    /// at least the identifier of its container: `Personne.nom` rather than `nom`. A subclass
    /// cannot come back on it. A name read may always be shorter.
    #[serde(default)]
    pub qualified: bool,
    #[serde(default)]
    pub attributes: Vec<AttributeDef>,
    #[serde(default)]
    pub references: Vec<ReferenceDef>,
    #[serde(default)]
    pub constraints: Vec<ConstraintDef>,
}

/// An attribute: a value of a base type, an enum or a data type, or a list of such values.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AttributeDef {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
    /// 1 or more for an attribute that must have a value; for a list, its smallest number of
    /// values.
    #[serde(default)]
    pub lower_bound: i32,
    /// 1 for a single value, -1 (unbounded) or more than 1 for a list of values, written as an
    /// array in a data file. The type, its facets and the unit are those of each value.
    #[serde(default = "one")]
    pub upper_bound: i32,
    /// `true` if the values of a list must be distinct within an object: the validation reports
    /// those repeated. Without effect on an attribute with a single value.
    #[serde(default)]
    pub unique: bool,
    /// The value given to the attribute when the user creates an object, written as in a data
    /// file: the text itself, a number with a point, `true` or `false`, an ISO 8601 date, an
    /// RFC 3339 instant with its offset, or the name of a literal. It must be a value of the type
    /// of the attribute and respect its facets. A file read keeps its absent attributes without
    /// value. Not for a list of values.
    #[serde(default)]
    pub default_value: Option<String>,
    /// The unit of the values (`m`, `degC`…), shown after the label. One that Ortelia or the
    /// application knows can be shown in another unit of the same quantity. Without it, that of
    /// the data type.
    #[serde(default)]
    pub unit: Option<String>,
    /// Where the data give the unit of the values, when it is not the same for all the objects:
    /// instead of `unit`.
    #[serde(default)]
    pub unit_from: Option<UnitFromDef>,
    /// `true` for the attribute that identifies an object of the class: a non-containment
    /// reference to the class designates its target by this value.
    #[serde(default)]
    pub identifier: bool,
}

/// The unit of an attribute, read in the data: that of a measurement is given by its sensor.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct UnitFromDef {
    /// The class of the container that gives the unit: the nearest one above the object, of this
    /// class or of one of its subclasses.
    pub of: String,
    /// Its attribute, of type `String`, that holds the name of the unit.
    pub path: String,
}

/// A reference: by default a containment reference, whose children belong to the object that
/// holds it; with `containment: false`, it designates objects without containing them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ReferenceDef {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(default)]
    pub lower_bound: i32,
    /// 1 for a single reference, -1 (unbounded) or more than 1 for a list.
    #[serde(default = "one")]
    pub upper_bound: i32,
    /// `true` (the default) if the reference contains its objects; `false` if it designates
    /// them by the value of their identifier attribute, written in the data file.
    #[serde(default = "yes")]
    pub containment: bool,
    /// `true` (the default) if the order of the objects of a list matters: a form then offers
    /// to move them up and down. The order of a list is always kept, ordered or not.
    #[serde(default = "yes")]
    pub ordered: bool,
}

/// An enum: an ordered list of literals.
// An enum value is stored as the index of its literal: an enum has no base type.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EnumDef {
    pub name: String,
    #[serde(default)]
    pub literals: Vec<LiteralDef>,
}

/// A literal of an enum.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LiteralDef {
    pub name: String,
    /// The text of the literal in the data files, if it is not its name.
    #[serde(default)]
    pub literal: Option<String>,
}

impl LiteralDef {
    /// The text of the literal in the data files.
    pub fn text(&self) -> &str {
        self.literal.as_deref().unwrap_or(&self.name)
    }
}

/// A data type derived from a base type (`baseType`), whose facets restrict its values.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DataTypeDef {
    pub name: String,
    /// The name of a base type: `String`, `Int`, `Float`, `Boolean`, `Date` or `DateTime`. Not a
    /// data type, nor an enum.
    pub base_type: String,
    /// The unit of the attributes of this type which do not declare their own.
    #[serde(default)]
    pub unit: Option<String>,
    /// The values are latitudes or longitudes: decimal numbers (`baseType` `Float`) in `deg` or in
    /// `rad`. They may be shown in degrees, minutes and seconds, and change of unit together.
    #[serde(default)]
    pub coordinate: Option<Coordinate>,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub min_length: Option<i64>,
    #[serde(default)]
    pub max_length: Option<i64>,
}

/// What a geographic coordinate tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Coordinate {
    /// From the equator, positive to the north.
    Latitude,
    /// From the reference meridian, positive to the east.
    Longitude,
}

/// A rule that the objects of the class, and of its subclasses, must respect.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ConstraintDef {
    /// The name of the constraint, unique among the constraints of the class and of its super
    /// classes.
    pub name: String,
    /// What a valid object respects: a problem is reported on an object for which it is false.
    pub condition: ConditionDef,
    /// The severity of the problem. Absent: `ERROR`.
    #[serde(default)]
    pub severity: Option<Severity>,
    /// The key of the label of `app.json` that gives the message of the problem, in the current
    /// language. Absent: a message of Ortelia that names the constraint.
    #[serde(default)]
    pub message: Option<String>,
    // No `feature`: the properties a problem is shown on are those the condition reads (the
    // first segment of each of its paths), computed by the compilation.
}

/// The severity of a constraint.
// `rename_all = "UPPERCASE"` reads `ERROR` as `Severity::Error`; serde rejects any other value
// ("unknown variant"), like `valueOf` of a Java enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    /// How grave the severity is: 3 for `Error`, 2 for `Warning`, 1 for `Info`. The order of
    /// the variants is that of the file; a derived `Ord` would put `Error` first, which would
    /// read as the least grave.
    pub fn gravity(self) -> u8 {
        match self {
            Severity::Error => 3,
            Severity::Warning => 2,
            Severity::Info => 1,
        }
    }
}

/// Default upper bound of attributes and references: a single value.
fn one() -> i32 {
    1
}

/// Default of `containment` and `ordered`: a reference contains its objects, in an order that
/// matters, unless it says otherwise.
fn yes() -> bool {
    true
}

#[cfg(test)]
mod tests;
