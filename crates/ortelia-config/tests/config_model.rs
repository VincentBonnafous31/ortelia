//! The model of the configuration (`ortelia:app`) and the format that this crate reads
//! (specification `configuration-model`). Its classes and keys are compared with the schema of
//! `app.json` by `ortelia-model`, which does not know the version of this format.

use ortelia_config::APP_FORMAT_VERSION;
use ortelia_model::metamodel::Model;
use ortelia_model::value::OwnedValue;

/// Scenario "Version d'une application neuve", and the default values that the specification
/// names.
#[test]
fn default_values() {
    let model = Model::load_texts("ortelia:app", &[]).expect("ortelia:app");
    let default = |class: &str, name: &str| {
        let class = model.class(model.class_id(class).expect(class));
        let attribute = class.attribute(name).expect(name);
        model.default_value(attribute).cloned()
    };
    assert_eq!(
        default("Application", "formatVersion"),
        Some(OwnedValue::Str(APP_FORMAT_VERSION.into()))
    );
    assert_eq!(default("File", "readOnly"), Some(OwnedValue::Bool(false)));
    assert_eq!(
        default("Tree", "expandLevels"),
        Some(OwnedValue::Int(
            ortelia_config::DEFAULT_EXPAND_LEVELS.into()
        ))
    );
    assert_eq!(
        default("TextArea", "rows"),
        Some(OwnedValue::Int(
            ortelia_config::DEFAULT_TEXT_AREA_ROWS.into()
        ))
    );
    assert_eq!(default("Form", "banner"), Some(OwnedValue::Bool(true)));
    let order = model.enum_type(model.enum_id("SortOrder").expect("SortOrder"));
    assert_eq!(order.literals()[0], "asc");
    assert_eq!(default("SortCriterion", "order"), Some(OwnedValue::Enum(0)));
    // Whether a property can be edited depends on its kind: no default value.
    assert_eq!(default("PropertyDescriptor", "editable"), None);
}
