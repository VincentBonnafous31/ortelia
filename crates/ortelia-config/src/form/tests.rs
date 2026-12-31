//! Tests of the module `form`.

use super::*;

/// Each default widget suits the type it is the default of.
#[test]
fn default_widgets_are_accepted() {
    let model =
        ortelia_model::metamodel::Model::compile(&[ortelia_model::metamodel::ModelFile::parse(
            r#"{ "formatVersion": "0.11", "packages": [ { "name": "p",
                     "enums": [ { "name": "E", "literals": [ { "name": "A" } ] } ] } ] }"#,
        )
        .expect("parse")])
        .expect("compile");
    let enum_type = AttrType::Enum(model.enum_id("E").expect("E"));
    let types = [
        AttrType::String,
        AttrType::Int,
        AttrType::Float,
        AttrType::Boolean,
        AttrType::Date,
        AttrType::DateTime,
        enum_type,
    ];
    for attr_type in types {
        assert!(
            accepts(&default_widget(attr_type), attr_type),
            "{attr_type:?}"
        );
    }
    // And no other type: a check box is a boolean only.
    let accepted: Vec<AttrType> = types
        .into_iter()
        .filter(|&t| accepts(&CheckedWidget::CheckBox, t))
        .collect();
    assert_eq!(accepted, [AttrType::Boolean]);
}
