//! Guard of the model of the configuration (specification `config-schemas`, requirement "Modèle
//! de la configuration conforme au schéma"): `ortelia:app`
//! (`crates/ortelia-model/builtin/app.model.json`) must describe exactly the objects of
//! `app.json`, as described by its generated JSON Schema (`schemas/app.schema.json`). The
//! comparison is that of `common::schema`.

mod common;

use common::repository_file;
use common::schema::{self, Pairs, assert_one};
use ortelia_model::metamodel::Model;
use serde_json::{Value, json};

/// The definitions of the schema and the classes that describe them. Those of the conditions are
/// classes of the metamodel, which `ortelia:app` imports.
const PAIRS: Pairs = Pairs {
    package: "ortelia.app",
    root: "Application",
    objects: &[
        ("LabelsDef", "Labels"),
        ("LanguageDef", "Language"),
        ("LabelText", "LabelText"),
        ("IconsDef", "Icons"),
        ("ActionsDef", "Actions"),
        ("IconDef", "Icon"),
        ("StylesDef", "Styles"),
        ("StyleDef", "Style"),
        ("UnitsDef", "Units"),
        ("QuantityDef", "Quantity"),
        ("UnitDef", "Unit"),
        ("ShownUnitDef", "ShownUnit"),
        ("PresentationsDef", "Presentations"),
        ("ModelSection", "ModelSection"),
        ("ChannelDef", "Channel"),
        ("PresentationDef", "Presentation"),
        ("LabelDef", "LabelSection"),
        ("TableDef", "TableSection"),
        ("ColumnDef", "Column"),
        ("PreparedFilterDef", "PreparedFilter"),
        ("SortDef", "SortCriterion"),
        ("FormDef", "FormSection"),
        ("TabDef", "Tab"),
        ("GridColumnDef", "GridColumn"),
        ("CellDef", "Cell"),
        ("FillDef", "ContentFill"),
        ("TreeDef", "TreeSection"),
        ("TreeChildDef", "TreeChild"),
        ("IconSectionDef", "IconSection"),
        ("IconRuleDef", "IconRule"),
        ("DecorationDef", "Decoration"),
        ("StyleSectionDef", "StyleSection"),
        ("StyleRuleDef", "StyleRule"),
        ("FeatureDef", "PropertyDescriptor"),
        ("ValueTextDef", "ValueText"),
        ("PresentationSetDef", "PresentationSet"),
        ("CreatorDef", "Creator"),
        ("OriginDef", "Origin"),
        ("SelectableDef", "Selectable"),
        ("WindowDef", "Window"),
        ("SecondaryWindowDef", "SecondaryWindow"),
        ("SeriesDef", "Series"),
        ("GapDef", "Gap"),
        ("InValueDef", "InValue"),
        ("AmongDef", "Among"),
    ],
    families: &[
        ("LabelItem", "Label"),
        ("SourceDef", "Source"),
        ("ActionDef", "Action"),
        ("ChooserDef", "Chooser"),
        ("Element", "Element"),
        ("FieldWidget", "FieldWidget"),
        ("ContentViewer", "ContentViewer"),
        ("ColumnIconDef", "ColumnIcon"),
        ("ThresholdDef", "Threshold"),
        ("MenuEntryDef", "MenuEntry"),
        ("Content", "Content"),
        ("Widget", "Widget"),
        ("ConditionDef", "Condition"),
    ],
    not_described: &[],
};

fn repository_schema() -> Value {
    serde_json::from_str(&repository_file("schemas/app.schema.json")).expect("JSON")
}

/// The differences of a schema with `ortelia:app`.
fn differences(schema: &Value) -> Vec<String> {
    let model = Model::load_texts("ortelia:app", &[]).expect("ortelia:app");
    schema::differences(schema, &model, &PAIRS)
}

/// The differences of the schema of the repository with a copy of `ortelia:app` altered by
/// `change`.
fn differences_of(change: impl Fn(&str) -> String) -> Vec<String> {
    let text = repository_file("crates/ortelia-model/builtin/app.model.json");
    let changed = change(&text);
    assert_ne!(changed, text, "nothing changed");
    // Another package: `ortelia` is reserved to the built-in models.
    let changed = changed.replacen(r#""name": "ortelia""#, r#""name": "copy""#, 1);
    let model = Model::load_texts("copy", &[("copy", &changed)]).expect("compile");
    let pairs = Pairs {
        package: "copy.app",
        ..PAIRS
    };
    schema::differences(&repository_schema(), &model, &pairs)
}

/// Scenario "Modèle et schéma en accord".
#[test]
fn model_agrees_with_the_schema() {
    let differences = differences(&repository_schema());
    assert!(differences.is_empty(), "{differences:#?}");
}

/// Scenario "Clé ajoutée au format sans le modèle".
#[test]
fn key_added_to_the_format_only() {
    let mut schema = repository_schema();
    schema["definitions"]["ColumnDef"]["properties"]["pinned"] = json!({ "type": "boolean" });
    assert_one(&differences(&schema), &["`pinned`", "`Column`"]);
}

/// Scenario "Genre ajouté au format sans le modèle".
#[test]
fn kind_added_to_the_format_only() {
    let mut schema = repository_schema();
    (schema["definitions"]["Widget"]["oneOf"].as_array_mut())
        .expect("oneOf")
        .push(json!({ "type": "object", "required": ["_type_"],
            "properties": { "_type_": { "type": "string", "const": "Map" } } }));
    assert_one(&differences(&schema), &["`Map`"]);
}

/// Scenario "Genre d'une autre famille".
#[test]
fn kind_of_another_family() {
    let found = differences_of(|text| {
        let form = text.find(r#""name": "Form","#).expect("Form");
        let (before, after) = text.split_at(form);
        // The next super class is that of `Form`.
        before.to_owned() + &after.replacen(r#""Widget""#, r#""MenuEntry""#, 1)
    });
    assert_one(&found, &["`Form`", "`Widget`"]);
}

/// Scenario "Valeur ajoutée à une énumération".
#[test]
fn value_added_to_an_enumeration() {
    let mut schema = repository_schema();
    (schema["definitions"]["Align"]["enum"].as_array_mut())
        .expect("enum")
        .push(json!("justify"));
    assert_one(&differences(&schema), &["`justify`", "`Align`"]);
}

/// Scenario "Type d'une valeur".
#[test]
fn type_of_a_value() {
    let found = differences_of(|text| {
        text.replacen(
            r#"{ "name": "width", "type": "Int" }"#,
            r#"{ "name": "width", "type": "String" }"#,
            1,
        )
    });
    assert_one(&found, &["`width`", "`Column.width`"]);
}

/// What the scenarios do not say: a name that is no longer a reference, a class and an enum
/// without counterpart in the schema.
#[test]
fn other_differences_are_reported() {
    let mut schema = repository_schema();
    schema["definitions"]["IconRuleDef"]["properties"]["icon"] =
        json!({ "$ref": "#/definitions/IconDef" });
    assert_one(&differences(&schema), &["`icon`", "`IconRule.icon`"]);

    let found = differences_of(|text| {
        text.replacen(
            r#""classes": ["#,
            r#""classes": [ { "name": "Orphan" },"#,
            1,
        )
        .replacen(
            r#""enums": ["#,
            r#""enums": [ { "name": "Unit", "literals": [ { "name": "M" } ] },"#,
            1,
        )
    });
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("`Orphan`") && found[1].contains("`Unit`"));
}

/// Default values that differ: the editor would write the one of the model.
#[test]
fn default_value_changed_in_the_format_only() {
    let mut schema = repository_schema();
    schema["definitions"]["SortDef"]["properties"]["order"]["default"] = json!("desc");
    assert_one(&differences(&schema), &["`order`", "desc", "asc"]);
}
