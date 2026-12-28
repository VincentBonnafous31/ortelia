//! The model file format (`*.model.json`, format 0.10), as read by serde.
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

/// An attribute: a value of a base type, an enum or a data type.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AttributeDef {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(default)]
    pub lower_bound: i32,
    #[serde(default = "one")]
    pub upper_bound: i32,
    /// The value given to the attribute when the user creates an object, written as in a data
    /// file: the text itself, a number with a point, `true` or `false`, an ISO 8601 date, an
    /// RFC 3339 instant with its offset, or the name of a literal. It must be a value of the type
    /// of the attribute and respect its facets. A file read keeps its absent attributes without
    /// value.
    #[serde(default)]
    pub default_value: Option<String>,
    /// The unit of the values (`m`, `kg`…), shown after the label in the headers of tables.
    #[serde(default)]
    pub unit: Option<String>,
    /// `true` for the attribute that identifies an object of the class: a non-containment
    /// reference to the class designates its target by this value.
    #[serde(default)]
    pub identifier: bool,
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
mod tests {
    use super::*;

    fn test_file(path: &str) -> String {
        let full = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
    }

    #[test]
    fn reads_the_directory_model() {
        let file = ModelFile::parse(&test_file("annuaire/annuaire.model.json")).expect("parse");
        let package = &file.packages[0];
        assert_eq!(package.classes.len(), 3);
        // `Racine.annuaire` is a single reference, `Annuaire.personnes` a list.
        assert_eq!(package.classes[0].references[0].upper_bound, 1);
        assert_eq!(package.classes[1].references[0].upper_bound, -1);
        assert_eq!(package.classes[2].attributes[4].unit.as_deref(), Some("m"));
        assert_eq!(package.enums[0].literals.len(), 5);
    }

    /// Scenario "Contenance par défaut", read from the file.
    #[test]
    fn references_contain_by_default() {
        let file = ModelFile::parse(&test_file("annuaire/annuaire.model.json")).expect("parse");
        let package = &file.packages[0];
        assert!(package.classes[0].references[0].containment);
        assert!(package.classes[1].references[0].containment);
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "references": [
                { "name": "r", "type": "A", "containment": false } ] } ] } ] }"#;
        let file = ModelFile::parse(text).expect("parse");
        assert!(!file.packages[0].classes[0].references[0].containment);
    }

    /// The key `ordered` of a reference, `true` by default.
    #[test]
    fn references_ordered_by_default() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "references": [
                { "name": "r", "type": "A", "upperBound": -1 },
                { "name": "s", "type": "A", "upperBound": -1, "ordered": false } ] } ] } ] }"#;
        let file = ModelFile::parse(text).expect("parse");
        let references = &file.packages[0].classes[0].references;
        assert!(references[0].ordered);
        assert!(!references[1].ordered);
    }

    /// Scenario "Clé `refersTo`": the key of format 0.2 is unknown.
    #[test]
    fn refers_to_is_rejected() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "attributes": [
                { "name": "a", "type": "String", "refersTo": "A" } ] } ] } ] }"#;
        let error = ModelFile::parse(text).expect_err("refersTo");
        assert!(error.to_string().contains("refersTo"), "{error}");
    }

    /// Scenario "Clé inconnue dans un fichier de modèle".
    #[test]
    fn misspelt_key_is_rejected_and_named() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "atributes": [] } ] } ] }"#;
        let error = ModelFile::parse(text).expect_err("unknown key");
        assert!(error.to_string().contains("atributes"), "{error}");
    }

    /// Scenario "Énuméré avec un type de base".
    #[test]
    fn enum_with_a_base_type_is_rejected() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "enums": [
            { "name": "E", "baseType": "String", "literals": [] } ] } ] }"#;
        let error = ModelFile::parse(text).expect_err("baseType");
        assert!(error.to_string().contains("`baseType`"), "{error}");
    }

    /// The literals of an enum are objects, and optional.
    #[test]
    fn literals_are_objects() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "enums": [
            { "name": "E", "literals": [ { "name": "A" }, { "name": "B" } ] },
            { "name": "Empty" } ] } ] }"#;
        let file = ModelFile::parse(text).expect("parse");
        let enums = &file.packages[0].enums;
        let names: Vec<&str> = enums[0].literals.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["A", "B"]);
        assert!(enums[1].literals.is_empty());
    }

    /// Scenario "Sévérité inconnue", and the three severities allowed.
    #[test]
    fn severity_of_a_constraint() {
        let constraint = |severity: &str| {
            format!(
                r#"{{ "formatVersion": "0.10", "packages": [ {{ "name": "p", "classes": [
                {{ "name": "A", "constraints": [
                    {{ "name": "c", "severity": "{severity}",
                       "condition": {{ "_type_": "IsSet", "path": "a" }} }} ] }} ] }} ] }}"#
            )
        };
        for (text, severity) in [
            ("ERROR", Severity::Error),
            ("WARNING", Severity::Warning),
            ("INFO", Severity::Info),
        ] {
            let file = ModelFile::parse(&constraint(text)).expect(text);
            let read = file.packages[0].classes[0].constraints[0].severity;
            assert_eq!(read, Some(severity));
        }
        let error = ModelFile::parse(&constraint("FATAL")).expect_err("FATAL");
        assert!(error.to_string().contains("FATAL"), "{error}");
    }

    /// Scenario "Ancienne clé `expression`": the text expression of format 0.3 is refused.
    #[test]
    fn expression_is_rejected() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "constraints": [ { "name": "c", "expression": "true",
                "condition": { "_type_": "IsSet", "path": "a" } } ] } ] } ] }"#;
        let error = ModelFile::parse(text).expect_err("expression");
        assert!(error.to_string().contains("expression"), "{error}");
    }

    /// Scenario "Contrainte sans condition".
    #[test]
    fn constraint_without_condition_is_rejected() {
        let text = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
            { "name": "A", "constraints": [ { "name": "c" } ] } ] } ] }"#;
        let error = ModelFile::parse(text).expect_err("condition");
        assert!(error.to_string().contains("condition"), "{error}");
    }

    /// Scenarios "Import du métamodèle" (read from the text of the editor's model once it imports
    /// the metamodel) and "Fichier sans imports".
    #[test]
    fn imports_are_read() {
        let text =
            r#"{ "formatVersion": "0.10", "imports": [ { "model": "ortelia:metamodel" } ] }"#;
        let file = ModelFile::parse(text).expect("parse");
        assert_eq!(
            file.imports,
            [ImportDef {
                model: "ortelia:metamodel".into()
            }]
        );
        let file = ModelFile::parse(&test_file("annuaire/annuaire.model.json")).expect("parse");
        assert!(file.imports.is_empty());
    }

    /// Scenario "Clé inconnue dans un import".
    #[test]
    fn unknown_key_of_an_import_is_rejected() {
        let text = r#"{ "formatVersion": "0.10", "imports": [ { "modele": "rh.model.json" } ] }"#;
        let error = ModelFile::parse(text).expect_err("unknown key");
        assert!(error.to_string().contains("modele"), "{error}");
    }
}
