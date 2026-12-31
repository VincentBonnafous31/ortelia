//! Tests of a content shown in a tree (widget `ContentTree`, specification `content-tree`), on a
//! small application of pages: a page has blocks, some of which contain others.

use ortelia_model::validation::Severity;
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};

use super::*;
use crate::NodeView;
use crate::chooser::tests::store;
use crate::test_support::{cell_labelled, cells_of, show_tab, shown_labels};
use crate::tests::content::{revision, run};

const VIEW: &str = "page";

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [ { "name": "pages", "type": "Page", "upperBound": -1 } ] },
    { "name": "Page",
      "attributes": [ { "name": "name", "type": "String", "identifier": true } ],
      "references": [
        { "name": "blocks", "type": "Block", "upperBound": -1 },
        { "name": "few", "type": "Block", "upperBound": 2 },
        { "name": "cards", "type": "Card", "upperBound": -1 },
        { "name": "subject", "type": "Subject", "containment": false } ] },
    { "name": "Card", "attributes": [ { "name": "title", "type": "String" } ],
      "references": [ { "name": "blocks", "type": "Block", "upperBound": -1 } ] },
    { "name": "Block", "abstract": true },
    { "name": "Text", "superClass": "Block",
      "attributes": [ { "name": "path", "type": "String", "lowerBound": 1 },
                      { "name": "size", "type": "Int", "defaultValue": "3" } ] },
    { "name": "Box", "superClass": "Block",
      "attributes": [ { "name": "title", "type": "String" } ],
      "references": [ { "name": "blocks", "type": "Block", "upperBound": -1 },
                      { "name": "columns", "type": "Column", "upperBound": -1 } ] },
    { "name": "Line", "superClass": "Block" },
    { "name": "Tabs", "superClass": "Block",
      "references": [ { "name": "tabs", "type": "Tab", "lowerBound": 1, "upperBound": -1 } ] },
    { "name": "Tab", "attributes": [ { "name": "title", "type": "String" } ],
      "references": [ { "name": "blocks", "type": "Block", "upperBound": -1 } ] },
    { "name": "Column", "attributes": [ { "name": "name", "type": "String" } ] } ] },
  { "name": "s", "classes": [
    { "name": "Subject",
      "attributes": [ { "name": "id", "type": "String", "identifier": true } ],
      "references": [ { "name": "names", "type": "Name", "upperBound": -1 } ] },
    { "name": "Subjects",
      "references": [ { "name": "all", "type": "Subject", "upperBound": -1 } ] },
    { "name": "Name", "attributes": [ { "name": "id", "type": "String", "identifier": true },
                                      { "name": "hidden", "type": "Boolean" } ] } ] } ] }"#;

/// A text, a box of two texts, a text, then tabs of two tabs, the first of which has a text.
fn blocks() -> Json {
    json!([
        text_json("a"),
        { "_type_": "Box", "title": "B", "blocks": [ text_json("b1"), text_json("b2") ],
          "columns": [ { "name": "c1" }, { "name": "c2" } ] },
        text_json("c"),
        { "_type_": "Tabs", "tabs": [
            { "title": "T1", "blocks": [ text_json("t") ] }, { "title": "T2" } ] }
    ])
}

fn text_json(path: &str) -> Json {
    json!({ "_type_": "Text", "path": path })
}

fn tree_json(path: &str) -> Json {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree",
        "fill": { "label": "fill", "class": "Text", "attribute": "path", "chooser": "names" } } } })
}

/// The application, whose page `p` has the content `page`, and whose form of `Page` has the
/// elements `elements`.
fn pages_app(elements: &Json, page: &Json, read_only: bool) -> TempDir {
    let mut first = json!({ "name": "p", "subject": "s" });
    let keys = first.as_object_mut().expect("object");
    keys.extend(page.as_object().expect("object").clone());
    let label = |class: &str| json!({ "class": class, "label": { "text": class } });
    let texts = [("Text", "{path}"), ("Box", "Box {title}"), ("Tab", "Tab {title}"), ("Card", "Card {title}")]
        .map(|(key, text)| json!({ "_type_": "TextLabel", "key": key, "texts": [ { "lang": "fr", "text": text } ] }));
    let mut boxes = label("Box");
    boxes["tree"] = json!({ "children": [ { "path": "blocks" } ] });
    boxes["form"] = json!({ "elements": [
        { "_type_": "Field", "path": "title" },
        { "_type_": "Field", "path": "blocks" },
        { "_type_": "Field", "path": "columns", "widget": { "_type_": "ContentTable" } } ] });
    let app = json!({ "formatVersion": "0.69", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [{ "code": "fr" }], "items": texts },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "pages", "format": "json", "file": "pages.json",
            "target": "/pages", "readOnly": read_only } ],
        "channels": [ { "id": "sel" } ],
        "choosers": [ { "_type_": "TreeChooser", "id": "names",
            "origins": [ { "class": "Page", "path": "subject" } ],
            "selectable": [ { "class": "Name", "when": { "_type_": "Not", "condition":
                { "_type_": "Compare", "path": "hidden", "op": "EQ", "value": "true" } } } ],
            "result": "Path" } ],
        "presentations": { "items": [
            { "class": "Page", "form": { "elements": elements } },
            label("Text"), boxes, label("Tab"),
            label("Card") ] },
        "window": { "content": { "_type_": "View", "id": VIEW,
            "widget": { "_type_": "Form", "class": "Page", "receive": ["sel"] } } } });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", &with_subjects()),
        (
            "pages.json",
            &json!([first, { "name": "q", "blocks": [ text_json("z") ] }]).to_string(),
        ),
    ])
}

/// The model, whose pages are after the subjects that they designate: both in the list `pages`
/// of the root would not do, so that a page contains its subjects.
fn with_subjects() -> String {
    MODEL.replace(
        r#"{ "name": "subject","#,
        r#"{ "name": "subjects", "type": "s.Subject", "upperBound": -1 },
           { "name": "subject","#,
    )
}

fn subjects(page: &Json) -> Json {
    let mut page = page.clone();
    page["subjects"] = json!([ { "id": "s", "names": [
        { "id": "a" }, { "id": "x" }, { "id": "secret", "hidden": true }, { "id": "b1" },
        { "id": "y" } ] } ]);
    page
}

/// The application opened, its page `p` shown, whose content is `page`.
fn opened(elements: &Json, page: &Json) -> (TempDir, AppState) {
    let dir = pages_app(elements, &subjects(page), false);
    let mut state = open_dir(&dir);
    show_page(&mut state, 0);
    (dir, state)
}

/// The page whose blocks are [`blocks`], in a tree.
fn page() -> (TempDir, AppState) {
    opened(
        &json!([tree_json("blocks")]),
        &json!({ "blocks": blocks() }),
    )
}

fn show_page(state: &mut AppState, rank: usize) {
    let (store, root) = (store(state), root(state));
    let pages = store.model().class(store.class_of(root)).reference("pages");
    let page = store.children(root, pages.expect("pages"))[rank];
    receive(state, page);
}

fn root(state: &AppState) -> ObjectId {
    (state.app.as_ref().expect("app").context.document()).root()
}

fn receive(state: &mut AppState, obj: ObjectId) {
    state.publish_on("sel", &Event::select(vec![obj]));
    state.prepare();
}

/// The object of the document whose attribute `path`, `title` or `name` is `value`.
fn found(state: &AppState, value: &str) -> ObjectId {
    let store = store(state);
    let named = |&obj: &ObjectId| {
        let class = store.model().class(store.class_of(obj));
        ["path", "title", "name"].iter().any(|name| {
            (class.attribute(name)).is_some_and(|a| store.get(obj, a) == Value::Str(value))
        })
    };
    let mut objects = store.descendants(root(state)).into_iter();
    objects.find(named).unwrap_or_else(|| panic!("no {value}"))
}

/// The tree shown, with the form that reads it.
fn tree_of(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    let mut cells = cells_of(form(state, VIEW)).into_iter();
    let tree = cells.find_map(|(form, cell)| match cell {
        FormCell::Content(content) if content.is_tree() => Some((form, content)),
        _ => None,
    });
    tree.expect("a tree")
}

fn nodes(state: &AppState) -> Vec<NodeView> {
    let (form, cell) = tree_of(state);
    let mut tree = form.content_tree(cell);
    (0..tree.len())
        .map(|row| tree.node(row).expect("a node"))
        .collect()
}

/// The nodes shown: two spaces per level, `+` for a node folded, `*` after the one selected.
fn lines(state: &AppState) -> Vec<String> {
    (nodes(state).iter())
        .map(|node| {
            let folded = if node.expandable && !node.expanded {
                "+"
            } else {
                ""
            };
            let star = if node.selected { "*" } else { "" };
            let label = node.label.text().replace('#', "");
            format!("{}{folded}{label}{star}", "  ".repeat(node.depth as usize))
        })
        .collect()
}

const ALL: [&str; 9] = [
    "a", "Box B", "  b1", "  b2", "c", "Tabs", "  Tab T1", "    t", "  Tab T2",
];

fn row(state: &AppState, label: &str) -> usize {
    (nodes(state).iter())
        .position(|node| node.label.text().replace('#', "") == label)
        .unwrap_or_else(|| panic!("no node {label}"))
}

fn select(state: &mut AppState, label: &str) {
    let (form, cell) = tree_of(state);
    let intent = form.content_tree(cell).select_intent(row(state, label));
    run(state, intent.expect("a node"));
}

fn fold(state: &mut AppState, label: &str) {
    let (form, cell) = tree_of(state);
    let intent = form.content_tree(cell).toggle_intent(row(state, label));
    run(state, intent.expect("a triangle"));
}

fn buttons(state: &AppState) -> TreeButtons<'_> {
    let (form, cell) = tree_of(state);
    form.tree_buttons(cell).expect("the buttons")
}

fn click(state: &mut AppState, button: Option<Intent>) {
    run(state, button.expect("an active button"));
}

/// The classes that the button of addition proposes; none if it is disabled.
fn proposed(state: &AppState) -> Vec<String> {
    let active = (buttons(state).add.into_iter()).filter(|add| add.intent.is_some());
    active
        .map(|add| add.class.unwrap_or("(only)").replace('#', ""))
        .collect()
}

fn add(state: &mut AppState, class: &str) {
    let button = (buttons(state).add.into_iter()).find(|add| {
        add.class
            .is_none_or(|label| label.replace('#', "") == class)
    });
    click(state, button.expect("the class").intent);
}

fn fill(state: &AppState) -> Option<Intent> {
    buttons(state).fill.expect("the button").1
}

fn labels(state: &AppState) -> Vec<String> {
    let labels = shown_labels(&form(state, VIEW));
    let last = |label: &String| {
        let parts: Vec<&str> = label.split('#').collect();
        let parts = parts.iter().map(|p| p.rsplit('.').next().unwrap_or(p));
        parts.collect::<String>()
    };
    labels.iter().map(last).collect()
}

fn type_in(state: &mut AppState, label: &str, value: &str, commit: bool) {
    let label = labels_raw(state, label);
    let (shown, cell) = cell_labelled(state, VIEW, &label);
    let FormCell::Widget(field) = cell else {
        panic!("a field");
    };
    let mut intents = vec![shown.type_intent(field, value.to_owned())];
    if commit {
        intents.push(shown.commit_intent(field));
    }
    for intent in intents {
        run(state, intent);
    }
}

/// The label shown whose last name is `label`: the application has no text.
fn labels_raw(state: &AppState, label: &str) -> String {
    let labels = shown_labels(&form(state, VIEW));
    let mut found = labels.into_iter();
    let ends = |text: &String| text.trim_matches('#').rsplit('.').next() == Some(label);
    found.find(ends).unwrap_or_else(|| panic!("no {label}"))
}

fn apply(state: &mut AppState) {
    run(state, Intent::form(VIEW, FormIntent::Apply));
}

fn cancel(state: &mut AppState) {
    run(state, Intent::form(VIEW, FormIntent::Cancel));
}

/// Requirement "Boutons en colonne": a list without buttons has no column. In a source in read-only
/// mode, a table has none, and those of a tree are disabled.
#[test]
fn column_of_buttons() {
    let list = |path: &str, viewer: &str| {
        json!({ "_type_": "Field", "path": path,
                "widget": { "_type_": viewer, "buttons": "left" } })
    };
    let elements = json!([list("blocks", "ContentTree"), list("few", "ContentTable")]);
    let columns = |state: &AppState| -> Vec<bool> {
        let shown = form(state, VIEW);
        let cells = shown.form().expect("a form").cells.iter();
        let contents = cells.filter_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        });
        contents.map(|cell| shown.has_button_column(cell)).collect()
    };
    for read_only in [false, true] {
        let dir = pages_app(&elements, &json!({}), read_only);
        let mut state = open_dir(&dir);
        assert_eq!(columns(&state), [false, false], "no object");
        show_page(&mut state, 0);
        assert_eq!(columns(&state), [true, !read_only]);
    }
}

/// Requirement "Contenu en arbre": the nodes unfolded, their labels, and none without object.
#[test]
fn nodes_of_a_content() {
    let dir = pages_app(
        &json!([tree_json("blocks")]),
        &json!({ "blocks": blocks() }),
        false,
    );
    let mut state = open_dir(&dir);
    assert_eq!(lines(&state), Vec::<String>::new());
    let (shown, cell) = tree_of(&state);
    assert!(shown.tree_buttons(cell).is_none() && shown.tree_detail(cell).is_none());
    show_page(&mut state, 0);
    assert_eq!(lines(&state), ALL);
    // Scenario "Conteneur sans enfant".
    assert!(!nodes(&state)[row(&state, "Tab T2")].expandable);
    // Scenario "Aucune sélection".
    let (shown, cell) = tree_of(&state);
    let Some(TreeDetail::Invite(text)) = shown.tree_detail(cell) else {
        panic!("an invitation");
    };
    assert_eq!(text, "Sélectionnez un élément pour voir ses propriétés");
}

/// Scenarios "Libellé avant Appliquer" and "Champ sélectionné".
#[test]
fn settings_of_the_node_selected() {
    let (_dir, mut state) = page();
    let before = revision(&state);
    select(&mut state, "b2");
    assert_eq!(labels(&state), ["<blocks>", "path", "size"]);
    assert!(!form(&state, VIEW).modified());
    type_in(&mut state, "path", "new", true);
    assert_eq!(lines(&state)[3], "  new*");
    assert_eq!(revision(&state), before);
    cancel(&mut state);
    // The selection is kept: its object still exists.
    assert_eq!(lines(&state)[3], "  b2*");
    // Scenario "Groupe sélectionné": without the content that the tree shows.
    select(&mut state, "Box B");
    assert_eq!(labels(&state)[..2], ["<blocks>", "title"]);
    assert!(!labels(&state).contains(&"blocks".to_owned()));
    let contents = cells_of(form(&state, VIEW)).into_iter();
    let tables = contents.filter(|(_, c)| matches!(c, FormCell::Content(c) if c.is_table()));
    assert_eq!(tables.count(), 1);
}

/// Scenarios "Groupe replié gardé" and "Sélection dans un nœud replié".
#[test]
fn folded_nodes() {
    let (_dir, mut state) = page();
    select(&mut state, "b2");
    fold(&mut state, "Box B");
    assert_eq!(lines(&state)[..3], ["a", "+Box B*", "c"]);
    select(&mut state, "c");
    type_in(&mut state, "path", "cc", true);
    assert_eq!(lines(&state)[..3], ["a", "+Box B", "cc*"]);
    apply(&mut state);
    assert_eq!(lines(&state)[..3], ["a", "+Box B", "cc*"]);
    fold(&mut state, "Box B");
    assert_eq!(lines(&state)[1..4], ["Box B", "  b1", "  b2"]);
    // Another page has its own state.
    show_page(&mut state, 1);
    assert_eq!(lines(&state), ["z"]);
}

/// Cancel puts the node selected back under a node folded since: this one is unfolded.
#[test]
fn node_selected_given_back_to_a_folded_node() {
    let (_dir, mut state) = page();
    select(&mut state, "b2");
    let leave = buttons(&state).nest[1].clone();
    click(&mut state, leave);
    fold(&mut state, "Box B");
    assert_eq!(lines(&state)[..4], ["a", "+Box B", "b2*", "c"]);
    cancel(&mut state);
    assert_eq!(lines(&state)[..5], ["a", "Box B", "  b1", "  b2*", "c"]);
}

/// Scenario "Sélection gardée par Appliquer", and one in the second tab.
#[test]
fn selection_kept_by_apply() {
    let (_dir, mut state) = page();
    select(&mut state, "b2");
    type_in(&mut state, "path", "new", true);
    apply(&mut state);
    assert_eq!(lines(&state)[3], "  new*");
    assert_eq!(labels(&state), ["<blocks>", "path", "size"]);
    assert!(!form(&state, VIEW).modified());
    // A node added, whose object Apply creates.
    select(&mut state, "Tab T2");
    add(&mut state, "Text");
    type_in(&mut state, "path", "t2", true);
    apply(&mut state);
    assert_eq!(lines(&state).last().expect("a node"), "    t2*");
}

/// Scenario "Saisie en cours": the text being typed is read when another node is selected.
#[test]
fn input_read_before_the_selection_changes() {
    let (_dir, mut state) = page();
    select(&mut state, "a");
    type_in(&mut state, "size", "12", false);
    select(&mut state, "b1");
    select(&mut state, "a");
    let label = labels_raw(&state, "size");
    let (shown, cell) = cell_labelled(&state, VIEW, &label);
    let FormCell::Widget(field) = cell else {
        panic!("a field");
    };
    assert_eq!(shown.value(field), text("12"));
}

/// The arrows, as in a tree of the window.
#[test]
fn arrows() {
    use TreeArrow::{Down, Left, Right, Up};
    let (_dir, mut state) = page();
    let mut press = |arrow| {
        let (form, cell) = tree_of(&state);
        let intent = form.content_tree(cell).arrow_intent(arrow);
        let moved = intent.is_some();
        if let Some(intent) = intent {
            run(&mut state, intent);
        }
        let lines = lines(&state);
        let selected = lines.into_iter().find(|line| line.ends_with('*'));
        moved.then(|| selected.expect("selected").trim().to_owned())
    };
    assert_eq!(press(Left), None);
    assert_eq!(press(Down).as_deref(), Some("a*"));
    assert_eq!(press(Up), None);
    assert_eq!(press(Right), None);
    assert_eq!(press(Down).as_deref(), Some("Box B*"));
    assert_eq!(press(Right).as_deref(), Some("b1*"));
    assert_eq!(press(Down).as_deref(), Some("b2*"));
    assert_eq!(press(Left).as_deref(), Some("Box B*"));
    assert_eq!(press(Left).as_deref(), Some("+Box B*"));
    assert_eq!(press(Left), None);
    assert_eq!(press(Right).as_deref(), Some("Box B*"));
}

/// Scenario "Deux objets de même classe": the row selected in the table of the first one is not
/// that of the second one.
#[test]
fn tables_of_two_nodes() {
    let boxes = json!({ "blocks": [
        { "_type_": "Box", "title": "1", "columns": [ { "name": "c1" }, { "name": "c2" } ] },
        { "_type_": "Box", "title": "2", "columns": [ { "name": "d1" }, { "name": "d2" } ] } ] });
    let (_dir, mut state) = opened(&json!([tree_json("blocks")]), &boxes);
    let selected = |state: &AppState| {
        let cells = cells_of(form(state, VIEW));
        let mut tables = cells.into_iter().filter_map(|(form, cell)| match cell {
            FormCell::Content(cell) if cell.is_table() => Some((form, cell)),
            _ => None,
        });
        let (form, cell) = tables.next().expect("a table");
        let second = form.select_intent(cell, form.table_rows(cell)[1]);
        (form.selected_row(cell), form.table_rows(cell).len(), second)
    };
    select(&mut state, "Box 1");
    let (row, count, second) = selected(&state);
    assert_eq!((row, count), (None, 2));
    run(&mut state, second);
    assert_eq!(selected(&state).0, Some(1));
    // Kept by Apply.
    type_in(&mut state, "title", "one", true);
    apply(&mut state);
    assert_eq!(selected(&state).0, Some(1));
    select(&mut state, "Box 2");
    assert_eq!(selected(&state).0, None);
}

/// Requirement "Place d'un objet ajouté".
#[test]
fn place_of_an_object_added() {
    let (_dir, mut state) = page();
    // Scenario "Classes proposées": not a tab alone.
    assert_eq!(proposed(&state), ["Text", "Box", "Line", "Tabs"]);
    add(&mut state, "Line");
    assert_eq!(lines(&state).last().expect("a node"), "Line*");
    cancel(&mut state);
    // The object added went away.
    assert_eq!(lines(&state), ALL);

    // Scenario "Dans un groupe".
    select(&mut state, "Box B");
    add(&mut state, "Line");
    assert_eq!(
        lines(&state)[1..6],
        ["Box B", "  b1", "  b2", "  Line*", "c"]
    );
    cancel(&mut state);
    // Scenario "Après un champ".
    select(&mut state, "b1");
    add(&mut state, "Line");
    assert_eq!(lines(&state)[1..5], ["Box B", "  b1", "  Line*", "  b2"]);
    cancel(&mut state);
    // Scenario "Onglet depuis un champ".
    select(&mut state, "t");
    assert!(proposed(&state).contains(&"Tab".to_owned()));
    add(&mut state, "Tab");
    assert_eq!(
        lines(&state)[6..],
        ["  Tab T1", "    t", "  Tab*", "  Tab T2"]
    );
    cancel(&mut state);
    // Scenario "Champ depuis un élément `Tabs`"; the default values are given.
    select(&mut state, "Tabs");
    add(&mut state, "Text");
    assert_eq!(
        lines(&state)[5..9],
        ["Tabs", "  Tab T1", "    t", "  Tab T2"]
    );
    assert!(nodes(&state)[9].selected && nodes(&state)[9].depth == 0);
    let label = labels_raw(&state, "size");
    let (shown, cell) = cell_labelled(&state, VIEW, &label);
    assert!(matches!(cell, FormCell::Widget(field) if shown.value(field) == text("3")));
    // A node added under a node folded unfolds it.
    cancel(&mut state);
    fold(&mut state, "Box B");
    select(&mut state, "Box B");
    add(&mut state, "Line");
    assert_eq!(lines(&state)[1..5], ["Box B", "  b1", "  b2", "  Line*"]);
}

/// A full list accepts nothing, neither an object added nor one moved out of a node.
#[test]
fn full_list() {
    let few = json!({ "few": [ { "_type_": "Box", "title": "B", "blocks": [ text_json("b") ] },
                               text_json("a") ] });
    let (_dir, mut state) = opened(&json!([tree_json("few")]), &few);
    assert_eq!(proposed(&state), Vec::<String>::new());
    assert_eq!(buttons(&state).add.len(), 1, "a disabled button");
    assert_eq!(fill(&state), None);
    select(&mut state, "b");
    assert_eq!(proposed(&state).len(), 4);
    assert_eq!(buttons(&state).nest[1], None);
    select(&mut state, "a");
    let enter = buttons(&state).nest[0].clone();
    click(&mut state, enter);
    assert_eq!(lines(&state), ["Box B", "  b", "  a*"]);
    assert!(buttons(&state).nest[1].is_some());
}

/// Scenarios "Groupe supprimé puis rendu" and "Dernier élément d'un groupe supprimé".
#[test]
fn nodes_removed() {
    let (_dir, mut state) = page();
    assert_eq!(buttons(&state).remove, None);
    let remove = |state: &mut AppState| {
        let button = buttons(state).remove;
        click(state, button);
    };
    select(&mut state, "Box B");
    remove(&mut state);
    assert_eq!(lines(&state)[..2], ["a", "c*"]);
    cancel(&mut state);
    assert_eq!(lines(&state)[..4], ["a", "Box B", "  b1", "  b2"]);
    select(&mut state, "b1");
    remove(&mut state);
    assert_eq!(lines(&state)[1..3], ["Box B", "  b2*"]);
    remove(&mut state);
    assert_eq!(lines(&state)[..3], ["a", "Box B*", "c"]);
    // The last one of the list gives the selection to the previous one.
    select(&mut state, "Tabs");
    remove(&mut state);
    assert_eq!(lines(&state), ["a", "Box B", "c*"]);
    for _ in 0..3 {
        remove(&mut state);
    }
    assert_eq!(lines(&state), Vec::<String>::new());
    apply(&mut state);
    assert_eq!(lines(&state), Vec::<String>::new());
}

/// Requirement "Déplacer un nœud": up, down, in and out.
#[test]
fn nodes_moved() {
    let (_dir, mut state) = page();
    let press = |state: &mut AppState, of: fn(TreeButtons<'_>) -> Option<Intent>| {
        let button = of(buttons(state));
        click(state, button);
    };
    let active = |state: &AppState| {
        let buttons = buttons(state);
        let [up, down] = buttons.moves.map(|b| b.is_some());
        let [enter, leave] = buttons.nest.map(|b| b.is_some());
        [up, down, enter, leave]
    };
    assert_eq!(active(&state), [false; 4]);
    select(&mut state, "a");
    assert_eq!(active(&state), [false, true, false, false]);
    select(&mut state, "b2");
    assert_eq!(active(&state), [true, false, false, true]);
    press(&mut state, |b| b.moves[0].clone());
    assert_eq!(lines(&state)[1..4], ["Box B", "  b2*", "  b1"]);

    // Scenario "Champ entré dans un groupe".
    select(&mut state, "c");
    press(&mut state, |b| b.nest[0].clone());
    assert_eq!(lines(&state)[1..5], ["Box B", "  b2", "  b1", "  c*"]);
    // Out again, just after the box.
    press(&mut state, |b| b.nest[1].clone());
    assert_eq!(lines(&state)[1..5], ["Box B", "  b2", "  b1", "c*"]);

    // Scenario "Champ entré dans un onglet": the last one of tabs.
    press(&mut state, |b| b.moves[1].clone());
    assert_eq!(lines(&state).last().expect("a node"), "c*");
    press(&mut state, |b| b.nest[0].clone());
    assert_eq!(
        lines(&state)[4..],
        ["Tabs", "  Tab T1", "    t", "  Tab T2", "    c*"]
    );
    // Scenario "Champ sorti d'un onglet".
    press(&mut state, |b| b.nest[1].clone());
    assert_eq!(lines(&state)[7..], ["  Tab T2", "c*"]);
    // Scenario "Onglet qui ne peut pas sortir": nor enter the previous one.
    select(&mut state, "Tab T2");
    assert_eq!(active(&state), [true, false, false, false]);
}

/// Scenario "Groupe déplacé avec son contenu", in one transaction.
#[test]
fn node_moved_with_its_content() {
    let (_dir, mut state) = page();
    let before = revision(&state);
    select(&mut state, "Box B");
    for _ in 0..2 {
        let down = buttons(&state).moves[1].clone();
        click(&mut state, down);
    }
    let enter = buttons(&state).nest[0].clone();
    click(&mut state, enter);
    let expected = [
        "a",
        "c",
        "Tabs",
        "  Tab T1",
        "    t",
        "  Tab T2",
        "    Box B*",
        "      b1",
        "      b2",
    ];
    assert_eq!(lines(&state), expected);
    apply(&mut state);
    assert_eq!(lines(&state), expected);
    assert_eq!(revision(&state), before + 1);
    let held = store(&state)
        .container(found(&state, "b1"))
        .expect("held")
        .0;
    assert_eq!(held, found(&state, "B"));
    // Its table is there with it.
    assert_eq!(
        store(&state)
            .container(found(&state, "c2"))
            .expect("held")
            .0,
        held
    );
}

/// Scenario "Lecture seule": a node can be selected, no button is active.
#[test]
fn read_only_source() {
    let page = subjects(&json!({ "blocks": blocks() }));
    let dir = pages_app(&json!([tree_json("blocks")]), &page, true);
    let mut state = open_dir(&dir);
    show_page(&mut state, 0);
    select(&mut state, "b1");
    assert_eq!(lines(&state)[2], "  b1*");
    let buttons = buttons(&state);
    assert!(buttons.add.iter().all(|add| add.intent.is_none()));
    assert_eq!((buttons.remove, buttons.moves), (None, [None, None]));
    assert_eq!(
        (buttons.nest, buttons.fill.expect("fill").1),
        ([None, None], None)
    );
}

/// Requirement "Objets manquants": those that no object has, at any depth, in the order of the
/// chooser, without the ones that it does not let choose.
#[test]
fn missing_objects() {
    let (_dir, mut state) = page();
    // `a` and `b1` are there, `secret` cannot be chosen.
    let button = fill(&state);
    click(&mut state, button);
    assert_eq!(lines(&state)[9..], ["x", "y"]);
    assert_eq!(fill(&state), None);
    // The working copy counts.
    select(&mut state, "a");
    type_in(&mut state, "path", "other", true);
    assert!(fill(&state).is_some());
    cancel(&mut state);

    // Scenario "Dans le groupe sélectionné".
    let empty = json!({ "blocks": [ { "_type_": "Box", "title": "E" }, text_json("x") ] });
    let (_dir, mut state) = opened(&json!([tree_json("blocks")]), &empty);
    select(&mut state, "Box E");
    let button = fill(&state);
    click(&mut state, button);
    assert_eq!(lines(&state), ["Box E*", "  a", "  b1", "  y", "x"]);
    // Scenario "Présentation sans classe": the page `q` designates no subject.
    cancel(&mut state);
    show_page(&mut state, 1);
    assert_eq!(fill(&state), None);
}

/// Requirement "Problèmes d'un contenu en arbre".
#[test]
fn problems_of_the_nodes() {
    let tabs = json!([ { "_type_": "Tabs", "tabs": [
        { "label": "other", "elements": [ { "_type_": "Field", "path": "name" } ] },
        { "label": "tree", "elements": [ tree_json("blocks") ] } ] } ]);
    let (_dir, mut state) = opened(&tabs, &json!({ "blocks": blocks() }));
    show_tab(&mut state, VIEW, "#tree#");
    let marks = |state: &AppState| -> Vec<String> {
        let nodes = nodes(state).into_iter();
        let marked = nodes.filter(|node| node.marked == Some(Severity::Error));
        marked
            .map(|node| node.label.text().replace('#', ""))
            .collect()
    };
    let marked_tab = |state: &AppState| {
        let shown = form(state, VIEW);
        let problems = shown.problem_set();
        let (grid, layout) = (shown.form().expect("form"), shown.layout().expect("layout"));
        let FormCell::Tabs(tabs) = &grid.cells[0] else {
            panic!("tabs");
        };
        let layouts = layout.tabs(0).expect("layouts");
        (shown.tab_problems(&problems, tabs, layouts, 1)).map(|p| p.lines.len())
    };
    assert_eq!((marks(&state), marked_tab(&state)), (vec![], None));
    select(&mut state, "b1");
    type_in(&mut state, "path", "", true);
    for applied in [false, true] {
        // The node has no path any more: it has the name of its class.
        assert_eq!(marks(&state), ["Box B", "Text"], "applied: {applied}");
        assert_eq!(marked_tab(&state), Some(1));
        assert_eq!(form(&state, VIEW).problems().map(|p| p.count), Some(1));
        select(&mut state, "c");
        assert_eq!(form(&state, VIEW).problems().map(|p| p.count), Some(1));
        assert_eq!(marked_tab(&state), Some(1));
        apply(&mut state);
    }
    // Scenario "Erreur dans un groupe": folded.
    fold(&mut state, "Box B");
    assert_eq!(marks(&state), ["Box B"]);

    // Scenario "Élément `Tabs` sans onglet".
    add(&mut state, "Tabs");
    assert_eq!(marks(&state), ["Box B", "Tabs"]);
    assert_eq!(form(&state, VIEW).problems().map(|p| p.count), Some(2));
}

/// An object received is shown by its node, its ancestors unfolded, and its row in the table of
/// the settings.
#[test]
fn object_received() {
    let (_dir, mut state) = page();
    fold(&mut state, "Tabs");
    let t = found(&state, "t");
    receive(&mut state, t);
    assert_eq!(lines(&state)[5..8], ["Tabs", "  Tab T1", "    t*"]);
    let (shown, cell) = tree_of(&state);
    let revealed = shown.content_tree(cell).revealed().expect("revealed");
    assert_eq!((revealed.row, revealed.added), (Some(7), false));
    let column = found(&state, "c2");
    receive(&mut state, column);
    assert_eq!(lines(&state)[1], "Box B*");
    let cells = cells_of(form(&state, VIEW));
    let rows = cells.into_iter().find_map(|(form, cell)| match cell {
        FormCell::Content(cell) if cell.is_table() => Some(form.selected_row(cell)),
        _ => None,
    });
    assert_eq!(rows, Some(Some(1)));
}

/// Scenario "Objet montré en ligne": in the row of a card, its blocks are in rows.
#[test]
fn tree_in_a_row() {
    let dir = pages_app(
        &json!([ { "_type_": "Field", "path": "cards" } ]),
        &json!({ "cards": [ { "title": "C", "blocks": [ text_json("k") ] } ] }),
        false,
    );
    let file = dir.path().join("app.json");
    let app = std::fs::read_to_string(&file).expect("read");
    let mut app: Json = serde_json::from_str(&app).expect("json");
    app["presentations"]["items"][4]["form"] = json!({ "elements": [ tree_json("blocks") ] });
    std::fs::write(&file, app.to_string()).expect("write");
    let mut state = open_dir(&dir);
    show_page(&mut state, 0);
    let shown = form(&state, VIEW);
    let FormCell::Content(cards) = &shown.form().expect("a form").cells[1] else {
        panic!("a content");
    };
    let lines = shown.content_lines(cards);
    let depths: Vec<usize> = (lines.iter().filter_map(ContentLine::row))
        .map(|r| r.depth)
        .collect();
    assert_eq!(depths.len(), 2);
    assert!(depths[0] < depths[1]);
}

/// The place of the node `held` with the pointer at the height `height` of the row of `over`, at
/// the level `depth`: the mark, and the intent of the drop.
fn place(
    state: &AppState,
    held: &str,
    over: &str,
    height: f32,
    depth: u32,
) -> Option<(DropMark, Intent)> {
    let (form, cell) = tree_of(state);
    let tree = form.content_tree(cell);
    let held = tree.key(row(state, held)).expect("a node");
    let row = row(state, over);
    tree.drop_place(held, TreePointer { row, height, depth })
}

fn line(below: bool, depth: u32) -> Option<DropMark> {
    Some(DropMark::Line { below, depth })
}

fn mark(state: &AppState, held: &str, over: &str, height: f32, depth: u32) -> Option<DropMark> {
    place(state, held, over, height, depth).map(|(mark, _)| mark)
}

fn drop_on(state: &mut AppState, held: &str, over: &str, height: f32, depth: u32) {
    let place = place(state, held, over, height, depth);
    run(state, place.expect("a place").1);
}

/// Scenarios "Champ déposé dans un groupe" and "Annuler après un dépôt".
#[test]
fn node_dropped_into_another() {
    let (_dir, mut state) = page();
    let before = revision(&state);
    select(&mut state, "a");
    // Folded: unfolded to show the node.
    fold(&mut state, "Box B");
    assert_eq!(mark(&state, "c", "Box B", 0.5, 9), Some(DropMark::Frame));
    drop_on(&mut state, "c", "Box B", 0.5, 0);
    assert_eq!(
        lines(&state)[..6],
        ["a", "Box B", "  b1", "  b2", "  c*", "Tabs"]
    );
    assert_eq!(revision(&state), before);
    cancel(&mut state);
    assert_eq!(lines(&state)[..5], ["a", "Box B", "  b1", "  b2", "c*"]);
}

/// Scenario "Groupe déplacé avec son contenu".
#[test]
fn node_dropped_with_its_content() {
    let (_dir, mut state) = page();
    drop_on(&mut state, "Box B", "Tab T2", 0.5, 0);
    apply(&mut state);
    assert_eq!(
        lines(&state)[5..],
        ["  Tab T2", "    Box B*", "      b1", "      b2"]
    );
    let kept = found(&state, "B");
    let store = store(&state);
    let columns = store
        .model()
        .class(store.class_of(kept))
        .reference("columns");
    assert_eq!(store.children(kept, columns.expect("columns")).len(), 2);
}

/// Scenario "Saisie en cours" of a drop: the text typed is read, then the node dropped selected.
#[test]
fn input_read_before_a_drop() {
    let (_dir, mut state) = page();
    select(&mut state, "a");
    type_in(&mut state, "path", "typed", false);
    drop_on(&mut state, "c", "b1", 0.1, 1);
    assert_eq!(
        lines(&state)[..5],
        ["typed", "Box B", "  c*", "  b1", "  b2"]
    );
}

/// Scenario "Lecture seule" of a drop.
#[test]
fn no_place_in_a_read_only_source() {
    let page = subjects(&json!({ "blocks": blocks() }));
    let dir = pages_app(&json!([tree_json("blocks")]), &page, true);
    let mut state = open_dir(&dir);
    show_page(&mut state, 0);
    let (form, cell) = tree_of(&state);
    assert!(!form.content_tree(cell).movable());
    assert_eq!(mark(&state, "c", "Box B", 0.5, 0), None);
}

/// Requirement "Place désignée par le pointeur": between two rows, and the places refused.
#[test]
fn places_between_two_nodes() {
    let (_dir, mut state) = page();
    // Scenario "Entre deux champs": the two halves of a node that receives nothing.
    assert_eq!(mark(&state, "a", "b2", 0.4, 0), line(false, 1));
    assert_eq!(mark(&state, "a", "b1", 0.6, 0), line(true, 1));
    // Scenario "Avant le premier enfant".
    assert_eq!(mark(&state, "a", "Box B", 0.8, 0), line(true, 1));
    // Scenario "Place actuelle": seen from the next one, the previous one and itself.
    assert_eq!(mark(&state, "a", "Box B", 0.2, 0), None);
    assert_eq!(mark(&state, "c", "Tabs", 0.2, 0), None);
    assert_eq!(mark(&state, "b2", "b1", 0.9, 1), None);
    assert_eq!(mark(&state, "b1", "b1", 0.1, 1), None);
    assert_eq!(mark(&state, "b2", "Box B", 0.5, 1), None);
    // Scenario "Champ sur un élément `Tabs`": before it, never among its tabs.
    assert_eq!(mark(&state, "a", "Tabs", 0.4, 0), line(false, 0));
    assert_eq!(mark(&state, "a", "Tabs", 0.6, 0), None);
    assert_eq!(mark(&state, "a", "Tab T2", 0.1, 1), None);
    // A tab goes among the tabs only.
    assert_eq!(mark(&state, "Tab T2", "Tabs", 0.9, 0), line(true, 1));
    assert_eq!(mark(&state, "Tab T2", "a", 0.1, 0), None);
    // Scenario "Groupe dans lui-même".
    for (over, height) in [("Box B", 0.5), ("b1", 0.2), ("b1", 0.8), ("b2", 0.9)] {
        assert_eq!(mark(&state, "Box B", over, height, 1), None, "{over}");
    }
    fold(&mut state, "Tabs");
    assert_eq!(mark(&state, "a", "Tabs", 0.6, 0), line(true, 0));
    drop_on(&mut state, "a", "Tabs", 0.6, 0);
    assert_eq!(lines(&state)[3..], ["c", "+Tabs", "a*"]);
    // Up in its own list.
    drop_on(&mut state, "a", "Box B", 0.1, 0);
    assert_eq!(lines(&state)[..2], ["a*", "Box B"]);
}

/// Scenarios "Après un groupe déplié" and "Au niveau du dernier champ": the level of the pointer
/// chooses among the places under the last row of a node.
#[test]
fn level_under_the_last_node() {
    let blocks = json!({ "blocks": [ text_json("a"),
        { "_type_": "Box", "title": "1", "blocks": [ text_json("x"),
            { "_type_": "Box", "title": "2", "blocks": [ text_json("y") ] } ] } ] });
    let (_dir, mut state) = opened(&json!([tree_json("blocks")]), &blocks);
    for (depth, level) in [(9, 2), (2, 2), (1, 1), (0, 0)] {
        assert_eq!(mark(&state, "a", "y", 0.9, depth), line(true, level));
    }
    // Out of the group by its own bottom, but not by a small move.
    assert_eq!(mark(&state, "y", "y", 0.9, 2), None);
    assert_eq!(mark(&state, "y", "y", 0.9, 1), line(true, 1));
    // Inside itself: its own place is the next one.
    assert_eq!(mark(&state, "Box 2", "y", 0.9, 2), None);
    drop_on(&mut state, "y", "y", 0.9, 0);
    assert_eq!(lines(&state), ["a", "Box 1", "  x", "  Box 2", "y*"]);
}

/// The nearest level that accepts the node: a tab under the last text of a tab.
#[test]
fn level_that_suits_the_node() {
    let (_dir, mut state) = page();
    assert_eq!(mark(&state, "Tab T2", "t", 0.9, 2), None);
    drop_on(&mut state, "a", "Tab T2", 0.5, 0);
    assert_eq!(mark(&state, "Tab T1", "a", 0.9, 2), line(true, 1));
    // Towards the root, then towards the node.
    assert_eq!(mark(&state, "Tab T1", "a", 0.9, 0), line(true, 1));
    drop_on(&mut state, "Tab T1", "a", 0.9, 0);
    assert_eq!(
        lines(&state)[5..],
        ["  Tab T2", "    a", "  Tab T1*", "    t"]
    );
}

/// A full list receives none, but its own nodes move in it; a drop too late does nothing.
#[test]
fn full_list_and_late_drop() {
    let content = json!({ "few": [ text_json("a"), text_json("b") ] });
    let (_dir, mut state) = opened(&json!([tree_json("few")]), &content);
    let (_, late) = place(&state, "a", "b", 0.9, 0).expect("a place");
    drop_on(&mut state, "b", "a", 0.1, 0);
    assert_eq!(lines(&state), ["b*", "a"]);
    select(&mut state, "a");
    let remove = buttons(&state).remove.clone();
    click(&mut state, remove);
    run(&mut state, late);
    assert_eq!(lines(&state), ["b*"]);
}
