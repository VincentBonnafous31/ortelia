//! Tests of the widget `ContentWithForm` (specification `app-config`): a table or a tree, and the
//! place of the form of the object selected.

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedContentField, CheckedContentWidget, CheckedElement, ConfigError,
    ContentRefusal, FormSide, RowPerFault,
};
use ortelia_model::metamodel::{Model, ModelFile};
use serde_json::{Value, json};

/// A page holds notes, and one of them apart.
const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Page", "references": [
        { "name": "notes", "type": "Note", "upperBound": -1 },
        { "name": "derniere", "type": "Note" } ] },
    { "name": "Note", "attributes": [ { "name": "texte", "type": "String" } ] } ] } ] }"#;

/// The application whose form of `Page` shows the reference `path` by `widget`.
fn parse(path: &str, widget: &Value) -> Result<AppFile, String> {
    let app = json!({ "formatVersion": "0.58", "id": "a", "name": "A", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "m.model.json", "root": "Page" },
        "presentations": { "items": [ { "class": "Page", "form": { "elements": [
            { "_type_": "Field", "path": path, "widget": widget } ] } } ] },
        "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Form" } } } });
    AppFile::parse(&app.to_string()).map_err(|e| e.to_string())
}

fn check(path: &str, widget: &Value) -> Result<CheckedContentField, Vec<ConfigError>> {
    let file = ModelFile::parse(MODEL).expect("parse");
    let model = Arc::new(Model::compile(&[file]).expect("compile"));
    let checked = (parse(path, widget).unwrap_or_else(|e| panic!("{e}"))).check(&model)?;
    let form = checked.presentations().values().next().expect("one");
    match &form.form.as_ref().expect("form").elements[..] {
        [CheckedElement::Content(content)] => Ok(content.clone()),
        other => panic!("{other:?}"),
    }
}

/// Scenario "Table et fiche", and the place by default.
#[test]
fn table_or_tree_with_a_form() {
    let widget =
        |viewer: &str| json!({ "_type_": "ContentWithForm", "viewer": { "_type_": viewer } });
    let mut table = widget("ContentTable");
    table["side"] = json!("right");
    let table = check("notes", &table).expect("accepted");
    assert_eq!(table.form_side, Some(FormSide::Right));
    assert!(matches!(table.widget, CheckedContentWidget::Table { .. }));
    let tree = check("notes", &widget("ContentTree")).expect("accepted");
    assert_eq!(tree.form_side, Some(FormSide::Below));
    assert!(matches!(tree.widget, CheckedContentWidget::Tree { .. }));
    let alone = check("notes", &json!({ "_type_": "ContentTable" })).expect("accepted");
    assert_eq!(alone.form_side, None);
}

/// Scenarios "Table modifiable sur place" and "Arbre modifiable sur place"; a table without
/// form is always edited in place.
#[test]
fn table_edited_in_place() {
    let edited = |widget: Value| match check("notes", &widget).expect("accepted").widget {
        CheckedContentWidget::Table { texts, .. } => Some(!texts),
        _ => None,
    };
    let widget = |viewer: &str, edit: Option<bool>| {
        let mut widget = json!({ "_type_": "ContentWithForm", "viewer": { "_type_": viewer } });
        if let Some(edit) = edit {
            widget["editInTable"] = json!(edit);
        }
        widget
    };
    assert_eq!(edited(widget("ContentTable", Some(true))), Some(true));
    assert_eq!(edited(widget("ContentTable", Some(false))), Some(false));
    assert_eq!(edited(widget("ContentTable", None)), Some(false));
    assert_eq!(edited(widget("ContentTree", Some(true))), None);
    assert_eq!(edited(json!({ "_type_": "ContentTable" })), Some(true));
}

/// The key is that of the table with a form: a table alone has nothing to say.
#[test]
fn key_of_the_table_with_a_form_only() {
    let widget = json!({ "_type_": "ContentTable", "editInTable": true });
    let error = parse("notes", &widget).expect_err("refused");
    assert!(error.contains("editInTable"), "{error}");
}

/// Scenario "Autre widget dans `viewer`".
#[test]
fn another_widget_in_the_viewer() {
    let widget = json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentForm" } });
    let error = parse("notes", &widget).expect_err("refused");
    assert!(error.contains("ContentForm"), "{error}");
}

/// Scenario "Référence simple".
#[test]
fn single_reference() {
    let widget = json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree" } });
    let errors = check("derniere", &widget).expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::ContentTarget {
            class: "Page".into(),
            location: "form.elements[0]".into(),
            path: "derniere".into(),
            widget: "ContentWithForm",
            reason: ContentRefusal::NotAList,
        }]
    );
}

/// Scenario "Erreur dans `viewer`": its position is tested with the others (`location`).
#[test]
fn error_in_the_viewer() {
    let widget = json!({ "_type_": "ContentWithForm",
        "viewer": { "_type_": "ContentTable", "rowPer": "cible" } });
    let errors = check("notes", &widget).expect_err("refused");
    let [ConfigError::ContentRowPer { path, fault, .. }] = &errors[..] else {
        panic!("{errors:?}")
    };
    assert_eq!(path, "notes");
    let reference = "Note.cible".to_owned();
    assert_eq!(*fault, RowPerFault::Reference { reference });
}
