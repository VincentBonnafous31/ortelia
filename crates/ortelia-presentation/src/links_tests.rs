//! Tests of the non-containment references and of the sources in read-only mode in the
//! presentation (specifications `object-references`, `read-only-sources`, `form-view`,
//! `conditions` and `actions`): an application whose items designate types, read from a source
//! in read-only mode, with a single `config`.

use serde_json::{Value, json};

use crate::format::Cell;
use crate::test_support::{folder, form, open_dir};
use crate::tree::tests::{labels as tree_labels, row as tree_row, tree_intent};
use crate::{AppState, FormIntent, Intent, TableIntent, TreeIntent, ViewRef};
use ortelia_config::{CheckedCondition, Shown};
use ortelia_model::store::ObjectId;
use tempfile::TempDir;

const MODEL: &str = r#"{ "formatVersion": "0.3", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [
        { "name": "types", "type": "Type", "upperBound": -1 },
        { "name": "items", "type": "Item", "upperBound": -1 },
        { "name": "config", "type": "Config" } ] },
    { "name": "Type", "attributes": [
        { "name": "name", "type": "String", "identifier": true } ] },
    { "name": "Item",
      "attributes": [ { "name": "code", "type": "String", "identifier": true } ],
      "references": [
        { "name": "type", "type": "Type", "containment": false },
        { "name": "uses", "type": "Type", "upperBound": -1, "containment": false } ] },
    { "name": "Config", "attributes": [ { "name": "title", "type": "String" } ] } ] } ] }"#;

const TYPES: &str = r#"[ { "name": "String" }, { "name": "Texte" }, { "name": "Double" } ]"#;

const ITEMS: &str = r#"[
    { "code": "a", "type": "Texte", "uses": [ "String", "Inconnu" ] },
    { "code": "b", "type": "Double" },
    { "code": "c", "type": "Inconnu" },
    { "code": "d" } ]"#;

/// The application: the tree `arbre` from the root, the table `items` and the form `proprietes`
/// without class, which share the channel `sel`. `edit` changes `app.json` before it is written.
fn links_app(edit: impl FnOnce(&mut Value)) -> TempDir {
    let mut app = json!({ "formatVersion": "0.14", "id": "t", "name": "T", "languages": ["fr"],
        "model": { "files": ["t.model.json"], "root": "Root" },
        "sources": [
            { "id": "types", "format": "json", "file": "types.json", "target": "/types",
              "readOnly": true },
            { "id": "items", "format": "json", "file": "items.json", "target": "/items" },
            { "id": "config", "format": "json", "file": "config.json", "target": "/config" } ],
        "channels": [ { "id": "sel" } ],
        "actions": [
            { "_type_": "Create", "id": "add-type", "label": "a", "owner": "Root",
              "reference": "types" },
            { "_type_": "Create", "id": "add-item", "label": "a", "owner": "Root",
              "reference": "items" },
            { "_type_": "Delete", "id": "delete", "label": "a" } ],
        "presentations": [
            { "class": "Type", "label": { "path": "name" } },
            { "class": "Item", "label": { "path": "code" },
              "table": { "columns": [ { "path": "code" }, { "path": "type" }, { "path": "uses" } ] } },
            { "class": "Config", "label": { "path": "title" } } ],
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 2, "send": "sel", "receive": ["sel"],
                    "contextMenu": ["add-type", "add-item", "delete"] } },
                { "_type_": "View", "id": "items", "widget": { "_type_": "Table",
                    "data": "/items", "send": "sel", "receive": ["sel"],
                    "toolbar": ["add-item", "delete"] } },
                { "_type_": "View", "id": "proprietes",
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    edit(&mut app);
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("types.json", TYPES),
        ("items.json", ITEMS),
        ("config.json", r#"{ "title": "Réglages" }"#),
    ])
}

fn open() -> (TempDir, AppState) {
    let dir = links_app(|_| {});
    let state = open_dir(&dir);
    (dir, state)
}

/// The cells of the table `items`, row by row, as texts (`-` for an empty cell).
fn cells(state: &AppState) -> Vec<Vec<String>> {
    let Some(ViewRef::Table(table)) = state.view("items") else {
        panic!("no table");
    };
    (0..table.row_count())
        .map(|row| {
            (0..table.columns().len())
                .map(|column| match table.cell(row, column) {
                    Cell::Text(text) => text,
                    Cell::Empty => "-".to_owned(),
                    Cell::Check(_) => panic!("a check box"),
                })
                .collect()
        })
        .collect()
}

fn table_intent(state: &mut AppState, intent: TableIntent) {
    state.dispatch(Intent::table("items", intent));
    state.prepare();
}

/// Selects the row `label` of the tree.
fn select(state: &mut AppState, label: &str) {
    let row = tree_row(state, label);
    tree_intent(
        state,
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    );
}

/// The object of the row `label` of the tree.
fn object(state: &AppState, label: &str) -> ObjectId {
    let row = tree_row(state, label);
    match state.view("arbre") {
        Some(ViewRef::Tree(tree)) => tree.object(row).expect("object"),
        _ => panic!("no tree"),
    }
}

/// The actions of the context menu of the row `label` of the tree, enabled ones only.
fn menu(state: &AppState, label: &str) -> Vec<String> {
    state
        .context_menu("arbre", Some(tree_row(state, label)))
        .iter()
        .map(|item| item.action.to_owned())
        .collect()
}

/// The text of a link, of an unresolved reference, and of a list joined by `, `; an empty
/// reference gives an empty cell; the label of a type in the tree.
#[test]
fn text_of_the_references() {
    let (_dir, state) = open();
    assert_eq!(
        cells(&state),
        [
            ["a", "Texte", "String, Inconnu"],
            ["b", "Double", "-"],
            ["c", "Inconnu", "-"],
            ["d", "-", "-"],
        ]
    );
    let labels = tree_labels(&state);
    assert!(labels.iter().any(|l| l == "Texte"), "{labels:?}");
}

/// A column of references is sorted and filtered by its text: an empty reference last.
#[test]
fn sort_and_filter_of_a_column_of_references() {
    let (_dir, mut state) = open();
    table_intent(
        &mut state,
        TableIntent::SortBy {
            column: 1,
            add: false,
        },
    );
    let codes: Vec<String> = cells(&state)
        .into_iter()
        .map(|row| row[0].clone())
        .collect();
    assert_eq!(codes, ["b", "c", "a", "d"]);
    table_intent(&mut state, TableIntent::SetFilter("inconnu".into()));
    let codes: Vec<String> = cells(&state)
        .into_iter()
        .map(|row| row[0].clone())
        .collect();
    assert_eq!(codes, ["c", "a"]);
}

/// A label made of a reference: the identifier of its target.
#[test]
fn label_of_a_reference() {
    let dir = links_app(|app| {
        app["presentations"][1]["label"] = json!({ "path": "type" });
    });
    let state = open_dir(&dir);
    let labels = tree_labels(&state);
    for label in ["Texte", "Double", "Inconnu"] {
        assert!(
            labels.iter().filter(|l| *l == label).count() >= 1,
            "{labels:?}"
        );
    }
}

/// `IsSet` of a reference: true for a link and for an unresolved reference, false for an empty
/// one (scenario « Super-classe renseignée » on the test application).
#[test]
fn is_set_of_a_reference() {
    let (_dir, state) = open();
    let context = &state.app.as_ref().expect("app").context;
    let store = context.document().store();
    let model = store.model();
    let item = model.class_id("Item").expect("Item");
    let condition = CheckedCondition::IsSet(Shown::Link(
        model.class(item).reference("type").expect("type"),
    ));
    let held: Vec<bool> = ["a", "c", "d"]
        .iter()
        .map(|code| crate::condition::holds(&condition, store, object(&state, code)))
        .collect();
    assert_eq!(held, [true, true, false]);
}

/// The deduced form of `Item`: its attribute, then its references, each a text field disabled
/// with the identifiers of its targets.
#[test]
fn deduced_form_with_references() {
    let (_dir, mut state) = open();
    select(&mut state, "a");
    let form = form(&state, "proprietes");
    let grid = form.form().expect("form");
    let mut links = Vec::new();
    let mut labels = Vec::new();
    for cell in &grid.cells {
        match cell {
            crate::form::FormCell::Label(text) => labels.push(text.clone()),
            crate::form::FormCell::Link(link) => links.push(form.link_text(link)),
            _ => {}
        }
    }
    assert_eq!(labels, ["#Item.code#", "#Item.type#", "#Item.uses#"]);
    assert_eq!(links, ["Texte", "String, Inconnu"]);
}

/// The first field of the form shown.
fn first_field<'a>(form: &crate::form::FormRef<'a>) -> &'a crate::form::FieldCell {
    form.form()
        .expect("form")
        .cells
        .iter()
        .find_map(|cell| match cell {
            crate::form::FormCell::Widget(field) => Some(field),
            _ => None,
        })
        .expect("a field")
}

/// Scenarios « Type de base sélectionné » and « Intention ignorée », on the test application:
/// the field of a type is disabled, and an intent changes nothing.
#[test]
fn object_of_a_read_only_source() {
    let (_dir, mut state) = open();
    select(&mut state, "String");
    let intent = {
        let form_ref = form(&state, "proprietes");
        let field = first_field(&form_ref);
        assert!(form_ref.editable() && !form_ref.field_editable(field));
        form_ref.type_intent(field, "Chaîne".into())
    };
    state.dispatch(intent);
    state.prepare();
    let form_ref = form(&state, "proprietes");
    assert!(!form_ref.modified());
    let crate::form::FieldValue::Text(text) = form_ref.value(first_field(&form_ref)) else {
        panic!("a text");
    };
    assert_eq!(text, "String");
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    let context = &state.app.as_ref().expect("app").context;
    assert!(context.modified_sources().is_empty());
}

/// Scenarios « Suppression d'un type de base » and « Suppression de l'objet qui tient la
/// branche », and the object of a single source: no deletion, no creation in the branch of the
/// types; a menu without entry for them.
#[test]
fn actions_refused_by_the_sources() {
    let (_dir, mut state) = open();
    assert!(
        menu(&state, "String").is_empty(),
        "{:?}",
        menu(&state, "String")
    );
    assert!(
        menu(&state, "Réglages").is_empty(),
        "{:?}",
        menu(&state, "Réglages")
    );
    // The root holds the branch of the types: neither deleted, nor given a type.
    let root = tree_labels(&state)[0].clone();
    assert_eq!(menu(&state, &root), ["add-item"]);
    assert_eq!(menu(&state, "a"), ["delete"]);
    // The same through the selection, for the shortcuts and the toolbar.
    select(&mut state, "String");
    state.dispatch(Intent::Action {
        view: "arbre".into(),
        action: "delete".into(),
    });
    state.prepare();
    assert!(state.dialog().is_none());
}
