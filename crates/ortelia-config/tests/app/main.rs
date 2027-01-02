//! Tests of `app.json` (specification `app-config`): reading the file, then checking it against
//! its model.

mod application;
mod channels;
mod charts;
mod containers;
mod contents;
mod forms;
mod problems;
mod sections;
mod sources;
mod tables;
mod trees;
mod visibility;
mod window;

use std::sync::Arc;

use ortelia_config::{
    AppFile, CheckedApp, CheckedCell, CheckedChannel, CheckedContent, CheckedContentWidget,
    CheckedElement, CheckedGap, CheckedGrid, CheckedLabel, CheckedPart, CheckedPiece,
    CheckedSeries, CheckedTable, CheckedTemplate, CheckedTreeChild, CheckedTreeView, CheckedView,
    CheckedWidget, Color, ColumnShown, ConfigError, ConfigWarning, Content, ContentRefusal,
    Direction, Element, FieldDef, FormWidget, ItemDef, MenuEntryDef, NumberLook, PatternError,
    RowHeight, SetId, Shown, SortOrder, SourceFormat, SplitDef, TableDocument, TableOptions,
    TableWidget, ThresholdLevel, TreeWidget, UnitPlace, ViewDef, Widget,
};
use ortelia_model::builder::DataPath;
use ortelia_model::fragment::Shape;
use ortelia_model::json_error::{JsonError, JsonErrorKind};
use ortelia_model::metamodel::{ClassId, Model, ModelFile};

/// The warnings of the check, without their places.
fn warnings(app: &CheckedApp) -> Vec<ConfigWarning> {
    app.warnings.iter().map(|w| w.what.clone()).collect()
}

fn test_file(path: &str) -> String {
    let path = format!("{}/../../test-data/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn compile(text: &str) -> Arc<Model> {
    Arc::new(Model::compile(&[ModelFile::parse(text).expect("parse")]).expect("compile"))
}

fn directory_model() -> Arc<Model> {
    compile(&test_file("annuaire/annuaire.model.json"))
}

fn network_model() -> Arc<Model> {
    compile(&test_file("reseau-meteo/reseau.model.json"))
}

/// The entries `Item` of the actions `actions`, in their order.
fn items(actions: &[&str]) -> Vec<MenuEntryDef> {
    actions
        .iter()
        .map(|action| {
            MenuEntryDef::Item(ItemDef {
                action: (*action).to_owned(),
            })
        })
        .collect()
}

/// An `app.json` of root `root`, with one source per `(id, target)`, and a window that shows
/// a list of the model of this root.
fn app(root: &str, sources: &[(&str, &str)]) -> AppFile {
    let data = match root {
        "Reseau" => "/stations",
        _ => "/annuaire/personnes",
    };
    app_with(root, data, sources)
}

/// An `app.json` of root `root`, whose window shows `data`, with one source per `(id, target)`.
fn app_with(root: &str, data: &str, sources: &[(&str, &str)]) -> AppFile {
    let sources: Vec<String> = sources
        .iter()
        .map(|(id, target)| {
            format!(
                r#"{{ "_type_": "File", "id": "{id}", "format": "json", "file": "{id}.json", "target": "{target}" }}"#
            )
        })
        .collect();
    let text = format!(
        r#"{{ "formatVersion": "0.73", "id": "test", "name": "Test", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "actions": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
             "model": {{ "file": "m.model.json", "root": "{root}" }},
             "sources": [ {} ],
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Table", "data": "{data}" }} }} }} }}"#,
        sources.join(", ")
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The errors of the check of an application.
fn check_errors(app: &AppFile, model: &Model) -> Vec<ConfigError> {
    app.check(model).expect_err("errors")
}

/// The error of reading a text of `app.json`, as displayed.
fn parse_error(text: &str) -> String {
    AppFile::parse(text).expect_err("refused").to_string()
}

/// The JSON error of reading a text of `app.json`.
fn json_error(text: &str) -> JsonError {
    match AppFile::parse(text).expect_err("refused") {
        ConfigError::Syntax(error) => error,
        other => panic!("not a JSON error: {other}"),
    }
}

/// A valid `app.json`, as a text to alter.
const VALID: &str = r#"{
  "formatVersion": "0.73",
  "id": "a",
  "name": "A",
  "icons": {}, "styles": {},
  "actions": {},
  "model": { "file": "m.model.json", "root": "Racine" },
  "sources": [
    { "_type_": "File", "id": "s", "format": "json", "file": "s.json", "target": "/" }
  ],
  "presentations": {}, "labels": { "languages": [{ "code": "fr" }] },
  "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Table",
                                                      "data": "/annuaire/personnes" } } }
}"#;

/// `VALID` with `languages` replaced.
fn with_languages(languages: &str) -> String {
    VALID.replace(
        r#""labels": { "languages": [{ "code": "fr" }] }"#,
        &format!(r#""labels": {{ "languages": {languages} }}"#),
    )
}

/// `VALID` with the given `window`.
fn with_window(window: &str) -> String {
    let start = VALID.find(r#""window""#).expect("window");
    format!("{}\"window\": {window}\n}}", &VALID[..start])
}

const TABLE_CONTENT: &str = r#"{ "_type_": "View", "id": "personnes",
    "widget": { "_type_": "Table", "data": "/annuaire/personnes" } }"#;

const FORM_CONTENT: &str = r#"{ "_type_": "View", "id": "proprietes",
    "widget": { "_type_": "Form", "class": "Personne" } }"#;

const EMPTY_CONTENT: &str = r#"{ "_type_": "View", "id": "proprietes",
    "widget": { "_type_": "Empty" } }"#;

/// A split `principal`, horizontal, with the given children.
fn split(children: &[&str]) -> String {
    format!(
        r#"{{ "_type_": "Split", "id": "principal", "direction": "horizontal",
             "children": [ {} ] }}"#,
        children.join(", ")
    )
}

/// The application `VALID` whose window has the given content.
fn with_content(content: &str) -> AppFile {
    let text = with_window(&format!(r#"{{ "content": {content} }}"#));
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The errors of the check of `VALID` whose window has the given content.
fn content_errors(content: &str) -> Vec<ConfigError> {
    check_errors(&with_content(content), &directory_model())
}

/// The error of reading `VALID` whose window has the given content, as displayed.
fn content_parse_error(content: &str) -> String {
    parse_error(&with_window(&format!(r#"{{ "content": {content} }}"#)))
}

/// `content` with `key` added at the start of its widget: `"widget": { key, ...`.
fn in_widget(content: &str, key: &str) -> String {
    content.replace(r#""widget": { "#, &format!(r#""widget": {{ {key}, "#))
}

/// `content` with `key` added to the view, beside its widget.
fn on_view(content: &str, key: &str) -> String {
    content.replace(r#""widget""#, &format!(r#"{key}, "widget""#))
}

/// `VALID` with the given presentations.
fn with_presentations(presentations: &str) -> AppFile {
    let text = VALID.replace(
        r#""presentations": {}, "labels""#,
        &format!(r#""presentations": {{ "items": {presentations} }}, "labels""#),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The errors of `VALID` with the given presentations, against the directory model.
fn presentation_errors(presentations: &str) -> Vec<ConfigError> {
    check_errors(&with_presentations(presentations), &directory_model())
}

/// A model where `Employe` inherits from `Personne`.
const INHERITED_MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [ { "name": "annuaire", "type": "Annuaire" } ] },
    { "name": "Annuaire", "references": [
        { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
    { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
    { "name": "Employe", "superClass": "Personne",
      "attributes": [ { "name": "matricule", "type": "Int" } ] } ] } ] }"#;

/// `VALID` in French and English, with the text of key `key`, given by language.
fn with_text(key: &str, texts: &[(&str, &str)]) -> AppFile {
    let texts: Vec<String> = (texts.iter())
        .map(|(lang, text)| format!(r#"{{ "lang": "{lang}", "text": "{text}" }}"#))
        .collect();
    let text = VALID.replace(
        r#""labels": { "languages": [{ "code": "fr" }] }"#,
        &format!(
            r#""labels": {{ "languages": [{{ "code": "fr" }}, {{ "code": "en" }}], "items": [
                {{ "_type_": "TextLabel", "key": "{key}", "texts": [ {} ] }} ] }}"#,
            texts.join(", ")
        ),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// A small model: a root with a single reference to an abstract class, and two classes that
/// each have a reference named `items`.
const SMALL_MODEL: &str = r#"{
  "formatVersion": "0.14",
  "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [
      { "name": "forme", "type": "Forme", "upperBound": 1 },
      { "name": "a", "type": "A", "upperBound": 1 },
      { "name": "b", "type": "B", "upperBound": 1 } ] },
    { "name": "Forme", "abstract": true, "references": [
      { "name": "sommets", "type": "Point", "upperBound": -1 } ] },
    { "name": "Cercle", "superClass": "Forme", "references": [
      { "name": "points", "type": "Point", "upperBound": -1 } ] },
    { "name": "A", "references": [ { "name": "items", "type": "Point", "upperBound": -1 } ] },
    { "name": "B", "references": [ { "name": "items", "type": "Point", "upperBound": -1 } ] },
    { "name": "Point" }
  ] } ]
}"#;

/// A presentation of `Personne` with a form of the given elements; `columns` is put before them
/// (`"columns": [...], `, or empty).
fn person_form(columns: &str, elements: &str) -> String {
    format!(r#"[ {{ "class": "Personne", "form": {{ {columns} "elements": [ {elements} ] }} }} ]"#)
}

/// The form of `Personne` of the application `VALID` with the given form, checked.
fn checked_form(columns: &str, elements: &str) -> CheckedGrid {
    let model = directory_model();
    let checked = with_presentations(&person_form(columns, elements))
        .check(&model)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let personne = model.class_id("Personne").expect("Personne");
    checked.presentations()[&personne]
        .form
        .clone()
        .expect("form")
}

/// The errors of the application `VALID` with the given form.
fn form_errors(columns: &str, elements: &str) -> Vec<ConfigError> {
    presentation_errors(&person_form(columns, elements))
}

/// The error of reading the application `VALID` with the given form, as displayed.
fn form_parse_error(elements: &str) -> String {
    let text = VALID.replace(
        r#""presentations": {}, "labels""#,
        &format!(
            r#""presentations": {{ "items": {} }}, "labels""#,
            person_form("", elements)
        ),
    );
    parse_error(&text)
}

/// The application `VALID` with the given channels, and whose window has the given content.
fn with_channels(channels: &[&str], content: &str) -> AppFile {
    let channels: Vec<String> = channels
        .iter()
        .map(|id| format!(r#"{{ "id": "{id}" }}"#))
        .collect();
    let text = with_window(&format!(r#"{{ "content": {content} }}"#)).replace(
        r#""labels": { "languages": [{ "code": "fr" }] },"#,
        &format!(
            r#""labels": {{ "languages": [{{ "code": "fr" }}] }}, "channels": [ {} ],"#,
            channels.join(", ")
        ),
    );
    AppFile::parse(&text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}

/// The table of the persons, sending on `send` if given, and receiving `receive`.
fn channel_table(id: &str, send: Option<&str>, receive: &[&str]) -> String {
    let send = send.map_or(String::new(), |c| format!(r#", "send": "{c}""#));
    let receive: Vec<String> = receive.iter().map(|c| format!(r#""{c}""#)).collect();
    format!(
        r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Table",
             "data": "/annuaire/personnes"{send}, "receive": [ {} ] }} }}"#,
        receive.join(", ")
    )
}

/// The form of `Personne`, receiving `receive`.
fn channel_form(id: &str, receive: &[&str]) -> String {
    let receive: Vec<String> = receive.iter().map(|c| format!(r#""{c}""#)).collect();
    format!(
        r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Form",
             "class": "Personne", "receive": [ {} ] }} }}"#,
        receive.join(", ")
    )
}

/// A tree view `arbre` with the given widget keys, after `_type_`.
fn tree_content(keys: &str) -> String {
    format!(r#"{{ "_type_": "View", "id": "arbre", "widget": {{ "_type_": "Tree"{keys} }} }}"#)
}

/// The first tree view of a checked application.
fn checked_tree(checked: &CheckedApp) -> &CheckedTreeView {
    checked.window.tree_views()[0]
}
