//! Tests of the non-containment references and of the sources in read-only mode in the
//! presentation (specifications `object-references`, `read-only-sources`, `form-view`,
//! `conditions`, `actions` and `form-editing`): an application whose items designate types, read from a source
//! in read-only mode, with a single `config`.

use ortelia_model::condition::{CheckedCondition, Target, holds};
use ortelia_model::store::{LinkRef, ObjectId};
use ortelia_model::validation::{Edits, Feature};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::format::Cell;
use crate::test_support::{folder, form, open_dir};
use crate::tree::tests::{labels as tree_labels, row as tree_row, tree_intent};
use crate::{
    AppState, FormIntent, Intent, LinkCell, LinkFate, LinkTarget, MenuNode, TableIntent,
    TreeIntent, ViewRef,
};

const MODEL: &str = r#"{ "formatVersion": "0.12", "packages": [ { "name": "p", "classes": [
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
    let mut app = json!({ "formatVersion": "0.68", "id": "t", "name": "T", "icons": {}, "styles": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [
            { "_type_": "File", "id": "types", "format": "json", "file": "types.json", "target": "/types",
              "readOnly": true },
            { "_type_": "File", "id": "items", "format": "json", "file": "items.json", "target": "/items" },
            { "_type_": "File", "id": "config", "format": "json", "file": "config.json", "target": "/config" } ],
        "channels": [ { "id": "sel" } ],
        "actions": { "items": [
            { "_type_": "Create", "id": "add-type", "label": "a", "owner": "Root",
              "reference": "types" },
            { "_type_": "Create", "id": "add-item", "label": "a", "owner": "Root",
              "reference": "items" },
            { "_type_": "Delete", "id": "delete", "label": "a" } ] },
        "presentations": { "items": [
            { "class": "Type", "label": { "path": "name" } },
            { "class": "Item", "label": { "path": "code" },
              "table": { "columns": [ { "path": "code" }, { "path": "type" }, { "path": "uses" } ] } },
            { "class": "Config", "label": { "path": "title" } } ] },
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 2, "send": "sel", "receive": ["sel"],
                    "contextMenu": [ { "_type_": "Item", "action": "add-type" },
                        { "_type_": "Item", "action": "add-item" },
                        { "_type_": "Item", "action": "delete" } ] } },
                { "_type_": "View", "id": "items", "widget": { "_type_": "Table",
                    "data": "/items", "send": "sel", "receive": ["sel"],
                    "toolbar": [ { "_type_": "Item", "action": "add-item" },
                                 { "_type_": "Item", "action": "delete" } ] } },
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
                .map(|column| match table.cell(row, column).value {
                    Cell::Text(text) | Cell::Color { text, .. } => text,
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
        .filter_map(|node| match node {
            MenuNode::Item {
                intent: Intent::Action { action, .. },
                ..
            } => Some(action.clone()),
            _ => None,
        })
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
        app["presentations"]["items"][1]["label"] = json!({ "path": "type" });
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
    let condition = CheckedCondition::IsSet(Target {
        via: Vec::new(),
        feature: Feature::Reference(model.class(item).reference("type").expect("type")),
    });
    let held: Vec<bool> = ["a", "c", "d"]
        .iter()
        .map(|code| holds(&condition, store, object(&state, code), &Edits::default()))
        .collect();
    assert_eq!(held, [true, true, false]);
}

/// The deduced form of `Item`: its attribute, then its references, the single one in a list,
/// the list of references in a text field disabled with the identifiers of its targets
/// (scenarios « Widget d'une référence multiple » and « Champ non modifiable »).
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
            crate::form::FormCell::Link(link) => {
                links.push((form.link_text(link), link.list(), form.link_editable(link)));
            }
            _ => {}
        }
    }
    assert_eq!(labels, ["#Item.code#", "#Item.type#", "#Item.uses#"]);
    assert_eq!(
        links,
        [
            ("Texte".to_owned(), true, true),
            ("String, Inconnu".to_owned(), false, false)
        ]
    );
}

/// The cell of the list of the reference `type` in the form shown.
fn type_cell<'a>(form: &crate::form::FormRef<'a>) -> &'a LinkCell {
    form.form()
        .expect("form")
        .cells
        .iter()
        .find_map(|cell| match cell {
            crate::form::FormCell::Link(link) if link.list() => Some(link),
            _ => None,
        })
        .expect("a list")
}

/// The value of the list `type` (text, selected), and its entries (text, selected).
fn type_list(state: &AppState) -> (String, Vec<(String, bool)>) {
    let form = form(state, "proprietes");
    let cell = type_cell(&form);
    let entries = form
        .link_candidates(cell)
        .into_iter()
        .map(|e| (e.text, e.selected))
        .collect();
    (form.link_choice(cell).text, entries)
}

/// Chooses the type `label` (a row of the tree) in the list `type`; `None`: the empty entry.
fn choose_type(state: &mut AppState, label: Option<&str>) {
    let target = label.map_or(LinkTarget::Empty, |l| LinkTarget::Object(object(state, l)));
    let intent = {
        let form = form(state, "proprietes");
        form.link_intent(type_cell(&form), target).expect("intent")
    };
    state.dispatch(intent);
    state.prepare();
}

/// The revision of the document.
fn revision_of(state: &AppState) -> u64 {
    state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision()
}

fn entries(texts: &[(&str, bool)]) -> Vec<(String, bool)> {
    texts.iter().map(|&(t, s)| (t.to_owned(), s)).collect()
}

/// Scenario « Cibles proposées » on the test application: the empty entry of an optional
/// reference, then the types in the order of the document, the current one selected; a
/// reference not resolved first, marked « (introuvable) », with no icon.
#[test]
fn candidates_of_a_reference() {
    let (_dir, mut state) = open();
    select(&mut state, "a");
    assert_eq!(
        type_list(&state),
        (
            "Texte".to_owned(),
            entries(&[
                ("", false),
                ("String", false),
                ("Texte", true),
                ("Double", false)
            ])
        )
    );
    select(&mut state, "d");
    assert_eq!(type_list(&state).1[0], (String::new(), true));
    select(&mut state, "c");
    let (value, list) = type_list(&state);
    assert_eq!(value, "Inconnu (introuvable)");
    assert_eq!(list[0], ("Inconnu (introuvable)".to_owned(), true));
    assert_eq!(list[1], (String::new(), false));
    let form = form(&state, "proprietes");
    let choice = form.link_choice(type_cell(&form));
    assert_eq!((choice.target, choice.icon), (LinkTarget::Unresolved, None));
    // The entry of the unresolved reference gives no intent.
    assert!(
        form.link_intent(type_cell(&form), LinkTarget::Unresolved)
            .is_none()
    );
}

/// Scenarios « Choix d'une cible » on the test application: a type chosen changes the copy only,
/// Apply writes it in one transaction and modifies the source of the items; Cancel; the empty
/// entry; an unresolved reference replaced.
#[test]
fn choice_of_a_target() {
    let (_dir, mut state) = open();
    select(&mut state, "a");
    let revision = revision_of(&state);
    choose_type(&mut state, Some("String"));
    assert_eq!(type_list(&state).0, "String");
    assert!(form(&state, "proprietes").modified());
    assert_eq!(revision_of(&state), revision);
    // The type chosen back: the copy is that of the object.
    choose_type(&mut state, Some("Texte"));
    assert!(!form(&state, "proprietes").modified());
    choose_type(&mut state, Some("String"));
    state.dispatch(Intent::form("proprietes", FormIntent::Cancel));
    state.prepare();
    assert_eq!(type_list(&state).0, "Texte");
    assert!(!form(&state, "proprietes").modified());

    choose_type(&mut state, Some("String"));
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    assert_eq!(revision_of(&state), revision + 1);
    assert_eq!(cells(&state)[0][1], "String");
    let context = &state.app.as_ref().expect("app").context;
    assert_eq!(context.modified_sources(), [1]);

    choose_type(&mut state, None);
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    assert_eq!(cells(&state)[0][1], "-");

    select(&mut state, "c");
    choose_type(&mut state, Some("Double"));
    assert_eq!(type_list(&state).1[0], (String::new(), false));
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    assert_eq!(cells(&state)[2][1], "Double");
}

/// A target chosen, then another object selected: the dialog of the unapplied changes.
#[test]
fn chosen_target_not_applied() {
    let (_dir, mut state) = open();
    select(&mut state, "a");
    choose_type(&mut state, Some("String"));
    select(&mut state, "b");
    assert!(state.dialog().is_some());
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

/// Scenario « Liste d'une référence désactivée »: the items in a source in read-only mode, the
/// list of their type is disabled and a choice changes nothing.
#[test]
fn list_of_a_read_only_object() {
    let dir = links_app(|app| app["sources"][1]["readOnly"] = json!(true));
    let mut state = open_dir(&dir);
    select(&mut state, "a");
    let intent = {
        let form = form(&state, "proprietes");
        let cell = type_cell(&form);
        assert!(!form.link_editable(cell));
        FormIntent::Link {
            reference: cell.reference(),
            target: Some(object(&state, "String")),
        }
    };
    state.dispatch(Intent::form("proprietes", intent));
    state.prepare();
    assert_eq!(type_list(&state).0, "Texte");
    assert!(!form(&state, "proprietes").modified());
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

/// A target chosen, then deleted before Apply: the list shows the link of the document again,
/// without a panic, and Apply leaves it; a choice of a deleted object or of an object of another
/// class is ignored.
#[test]
fn chosen_target_deleted_before_apply() {
    let (_dir, mut state) = open();
    select(&mut state, "a");
    let string = object(&state, "String");
    let item_b = object(&state, "b");
    choose_type(&mut state, Some("String"));
    state
        .app
        .as_mut()
        .expect("app")
        .context
        .document_mut()
        .edit()
        .delete(string)
        .expect("delete");
    state.prepare();
    assert_eq!(type_list(&state).0, "Texte");
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    assert_eq!(cells(&state)[0][1], "Texte");

    let reference = {
        let form = form(&state, "proprietes");
        type_cell(&form).reference()
    };
    for target in [string, item_b] {
        state.dispatch(Intent::form(
            "proprietes",
            FormIntent::Link {
                reference,
                target: Some(target),
            },
        ));
        state.prepare();
        assert!(!form(&state, "proprietes").modified());
    }
}

// --- Deletion of a designated type (specifications `actions`, `object-references`,
// `read-only-sources` and `ui-texts`) ---

/// The application with deletable types, the items `items` (read-only if `read_only`), and the
/// label `Utilise` for the `uses` of an item.
fn deletion_app(items: &str, read_only: bool) -> (TempDir, AppState) {
    let dir = links_app(|app| {
        app["sources"][0]["readOnly"] = json!(false);
        app["sources"][1]["readOnly"] = json!(read_only);
        app["labels"]["items"] = json!([ { "_type_": "ElementLabel", "element": "Item.uses", "texts": [
            { "lang": "fr", "text": "Utilise" } ] } ]);
    });
    std::fs::write(dir.path().join("items.json"), items).expect("write");
    let state = open_dir(&dir);
    (dir, state)
}

/// Selects the type `name` in the tree and asks to delete it.
fn ask_type_deletion(state: &mut AppState, name: &str) {
    select(state, name);
    state.dispatch(Intent::action("arbre", "delete"));
    state.prepare();
}

/// Answers the dialog of the deletion with `fate`.
pub(crate) fn confirm(state: &mut AppState, fate: LinkFate) {
    state.dispatch(Intent::ConfirmDelete(fate));
    state.prepare();
}

/// The links of the reference `name` of the item of row `row` of the table.
fn links_of(state: &AppState, row: usize, name: &str) -> Vec<String> {
    let context = &state.app.as_ref().expect("app").context;
    let store = context.document().store();
    let root = context.document().root();
    let items = store
        .model()
        .class(store.class_of(root))
        .reference("items")
        .expect("items");
    let item = store.children(root, items)[row];
    let reference = store
        .model()
        .class(store.class_of(item))
        .reference(name)
        .expect("reference");
    store
        .links(item, reference)
        .into_iter()
        .map(|link| match link {
            LinkRef::Object(target) => store.identifier_of(target).expect("name").to_owned(),
            LinkRef::Unresolved(text) => format!("?{text}"),
        })
        .collect()
}

fn modified_sources(state: &AppState) -> Vec<usize> {
    state.app.as_ref().expect("app").context.modified_sources()
}

/// Scenario "Entrée retirée d'une liste".
#[test]
fn entry_removed_by_a_deletion() {
    let items = r#"[ { "code": "a", "type": "String", "uses": [ "Texte", "String" ] } ]"#;
    let (_dir, mut state) = deletion_app(items, false);
    ask_type_deletion(&mut state, "String");
    confirm(&mut state, LinkFate::Clear);
    assert!(links_of(&state, 0, "type").is_empty());
    assert_eq!(links_of(&state, 0, "uses"), ["Texte"]);
}

/// Scenarios "Source de l'objet qui désigne modifiée" and "Source de l'objet qui désigne
/// inchangée".
#[test]
fn sources_modified_by_a_deletion() {
    let items = r#"[ { "code": "a", "uses": [ "String", "Texte" ] } ]"#;
    let (dir, mut state) = deletion_app(items, false);
    ask_type_deletion(&mut state, "Texte");
    confirm(&mut state, LinkFate::Clear);
    assert_eq!(modified_sources(&state), [0, 1]);
    state.dispatch(Intent::Save);
    let written = std::fs::read_to_string(dir.path().join("items.json")).expect("read");
    assert!(!written.contains("Texte"), "{written}");

    let (_dir, mut state) = deletion_app(items, false);
    ask_type_deletion(&mut state, "Texte");
    confirm(&mut state, LinkFate::Keep);
    assert_eq!(modified_sources(&state), [0]);
    assert_eq!(links_of(&state, 0, "uses"), ["String", "?Texte"]);
}

/// Scenarios "Article en lecture seule" (`read-only-sources`), "Référence en lecture seule"
/// (`ui-texts`) and "Références toutes en lecture seule" (`actions`).
#[test]
fn read_only_reference_kept_by_a_deletion() {
    let items = r#"[ { "code": "a", "uses": [ "Texte" ] } ]"#;
    let (_dir, mut state) = deletion_app(items, true);
    ask_type_deletion(&mut state, "Texte");
    let dialog = state.dialog().expect("dialog");
    assert_eq!(
        dialog.lines[1..],
        [
            "Références qui désignent les objets supprimés :",
            "« a » (Utilise), en lecture seule"
        ]
    );
    // Scenario "Références toutes en lecture seule": both answers that delete would do the same.
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(buttons, ["Supprimer", "Annuler"]);
    // The answer that clears, dispatched anyway, keeps the reference unresolved.
    confirm(&mut state, LinkFate::Clear);
    assert_eq!(links_of(&state, 0, "uses"), ["?Texte"]);
    assert_eq!(modified_sources(&state), [0]);
}

/// Scenario "Plus de dix références".
#[test]
fn more_than_ten_references() {
    let items: Vec<String> = (0..12)
        .map(|i| format!(r#"{{ "code": "i{i:02}", "type": "Texte" }}"#))
        .collect();
    let (_dir, mut state) = deletion_app(&format!("[ {} ]", items.join(", ")), false);
    ask_type_deletion(&mut state, "Texte");
    let lines = &state.dialog().expect("dialog").lines;
    assert_eq!(lines.len(), 13);
    assert_eq!(lines[1], "Références qui désignent les objets supprimés :");
    assert_eq!(lines[2], "« i00 » (#Item.type#)");
    assert_eq!(lines[11], "« i09 » (#Item.type#)");
    assert_eq!(lines[12], "… et 2 autres");
}
