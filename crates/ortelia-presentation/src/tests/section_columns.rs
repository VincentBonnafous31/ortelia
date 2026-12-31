//! Tests of a content in a table whose columns are those of the table section of its classes, with
//! the form of its row selected (widget `ContentWithForm`) and cells edited in place, on a small
//! application: blocks of several classes (specification `form-contents`). The actions of an
//! application, which are shown so, have their own tests (`tests::action_editor`).

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::form::{ContentCell, FormCell, FormRef, RowLine};
use crate::test_support::{
    add_label, cell_labelled, cells_of, content_table, folder, form, open_dir, shown_labels,
};
use crate::tests::config_paths::{At, apply, text};
use crate::tests::content::{revision, run};
use crate::tests::label_editor::{remove_row, type_label};
use crate::tree::tests::tree_intent;
use crate::{AppState, RowHeight, TreeDetail, TreeIntent};

const VIEW: &str = "proprietes";

const MODEL: &str = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [
        { "name": "items", "type": "Bloc", "upperBound": -1, "ordered": false },
        { "name": "page", "type": "Page" } ] },
    { "name": "Page", "references": [
        { "name": "items", "type": "Bloc", "upperBound": -1, "ordered": false } ] },
    { "name": "Bloc", "abstract": true, "attributes": [ { "name": "nom", "type": "String" } ] },
    { "name": "Titre", "superClass": "Bloc", "attributes": [
        { "name": "rang", "type": "Int", "lowerBound": 1 } ] },
    { "name": "Note", "superClass": "Bloc", "attributes": [
        { "name": "note", "type": "String", "lowerBound": 1 },
        { "name": "rang", "type": "Int" } ], "references": [
        { "name": "details", "type": "Detail", "upperBound": -1 } ] },
    { "name": "Encart", "superClass": "Bloc", "attributes": [
        { "name": "jour", "type": "Date" } ], "references": [
        { "name": "details", "type": "Detail", "upperBound": -1 } ] },
    { "name": "Detail", "attributes": [
        { "name": "quoi", "type": "String", "lowerBound": 1 } ], "references": [
        { "name": "sur", "type": "Sujet", "containment": false } ] },
    { "name": "Sujet", "attributes": [
        { "name": "code", "type": "String", "identifier": true } ] } ] } ] }"#;

/// The application, the root selected in its tree. If `hidden`, the form of a `Titre` does not show
/// `rang`, which the first one does not have though it is mandatory.
fn application(hidden: bool) -> (TempDir, AppState) {
    application_with(|app, data| {
        if hidden {
            (data["items"][0].as_object_mut())
                .expect("a row")
                .remove("rang");
            present(
                app,
                "Titre",
                json!({ "elements": [ { "_type_": "Field", "path": "nom" } ] }),
            );
        }
    })
}

/// Declares the form of `class`.
fn present(app: &mut Value, class: &str, form: Value) {
    presentation(app, class)["form"] = form;
}

/// Gives the columns `names` to the table section of `class`.
pub(super) fn choose_columns(app: &mut Value, class: &str, names: &[&str]) {
    let columns: Vec<Value> = names.iter().map(|name| json!({ "path": name })).collect();
    presentation(app, class)["table"] = json!({ "columns": columns });
}

/// The presentation of `class`, created if it is missing.
pub(super) fn presentation<'a>(app: &'a mut Value, class: &str) -> &'a mut Value {
    let items = app["presentations"]["items"]
        .as_array_mut()
        .expect("a list");
    let place = (items.iter().position(|item| item["class"] == class)).unwrap_or_else(|| {
        items.push(json!({ "class": class }));
        items.len() - 1
    });
    &mut items[place]
}

/// The widget of the table in the form of the root.
fn widget(app: &mut Value) -> &mut Value {
    &mut presentation(app, "Root")["form"]["elements"][0]["widget"]
}

/// The application and its data changed by `edit`, the root selected in its tree.
pub(super) fn application_with(edit: impl FnOnce(&mut Value, &mut Value)) -> (TempDir, AppState) {
    application_of(MODEL, edit)
}

fn application_of(model: &str, edit: impl FnOnce(&mut Value, &mut Value)) -> (TempDir, AppState) {
    let table = json!({ "elements": [ { "_type_": "Field", "path": "items",
        "widget": { "_type_": "ContentWithForm", "editInTable": true,
            "viewer": { "_type_": "ContentTable" } } } ] });
    let labels: Vec<Value> = [
        ("Bloc.nom", "Nom"),
        ("Titre", "Titre"),
        ("Titre.rang", "Rang"),
        ("Note", "Note"),
        ("Note.rang", "Rang"),
        ("Note.note", "Texte"),
        ("Note.details", "Détails"),
        ("Encart.jour", "Jour"),
    ]
    .iter()
    .map(|(element, text)| {
        json!({ "_type_": "ElementLabel", "element": element,
            "texts": [ { "lang": "fr", "text": text } ] })
    })
    .collect();
    let mut app = json!({ "formatVersion": "0.71", "id": "t", "name": "T", "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": labels },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "form": table,
              "tree": { "children": [ { "path": "items" }, { "path": "page" } ] } },
            { "class": "Page", "form": { "elements": [] }, "tree": { "children": [] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 1, "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW,
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    let mut data = json!({ "items": [
        { "_type_": "Titre", "nom": "un", "rang": 1 },
        { "_type_": "Note", "nom": "deux", "rang": 2, "note": "bien" },
        { "_type_": "Note", "nom": "trois", "rang": 3 } ], "page": {} });
    for class in ["Titre", "Note"] {
        choose_columns(&mut app, class, &["rang", "nom"]);
    }
    choose_columns(&mut app, "Encart", &["nom"]);
    edit(&mut app, &mut data);
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", model),
        ("s.json", &data.to_string()),
    ]);
    let mut state = open_dir(&dir);
    click(&mut state, 0);
    (dir, state)
}

fn click(state: &mut AppState, row: usize) {
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    tree_intent(state, click);
    state.prepare();
}

/// The table, with the form that shows it.
pub(super) fn table(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    content_table(state, VIEW)
}

pub(super) fn row(state: &AppState, index: usize) -> RowLine {
    let (form, cell) = table(state);
    form.table_rows(cell)[index].clone()
}

pub(super) fn select(state: &mut AppState, index: usize) {
    let (form, cell) = table(state);
    let intent = form.select_intent(cell, &row(state, index));
    run(state, intent);
}

fn selected(state: &AppState) -> Option<usize> {
    let (form, cell) = table(state);
    form.selected_row(cell)
}

/// The title and the labels of the form under the table; `None` for the invitation.
fn under(state: &AppState) -> Option<(Option<String>, Vec<String>)> {
    let (form, cell) = table(state);
    match form.row_detail(cell).expect("a table with a form") {
        TreeDetail::Invite(_) => None,
        TreeDetail::Object { title, .. } => {
            let mut labels = shown_labels(&form);
            labels.remove(0);
            Some((title.map(str::to_owned), labels))
        }
    }
}

fn marked(state: &AppState, index: usize) -> bool {
    let (form, cell) = table(state);
    let row = row(state, index);
    form.problem_set().table_row(cell, &row).is_some()
}

fn count(state: &AppState) -> usize {
    let banner = form(state, VIEW).problem_set().banner();
    banner.map_or(0, |problems| problems.count)
}

fn type_under(state: &mut AppState, label: &str, text: &str) {
    let intents = {
        let (form, cell) = cell_labelled(state, VIEW, label);
        let FormCell::Widget(field) = cell else {
            panic!("{cell:?}")
        };
        [
            form.type_intent(field, text.to_owned()),
            form.commit_intent(field),
        ]
    };
    for intent in intents {
        run(state, intent);
    }
}

fn value(state: &AppState, label: &str) -> String {
    text(state, At::Shown, label)
}

/// Scenario "Même colonnes que la vue table"; `rang` is declared by each class, and shared by its name.
#[test]
fn columns_in_their_order() {
    let (_dir, state) = application(false);
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    let labels: Vec<&str> = columns.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["Rang", "Nom"]);
    for index in 0..3 {
        assert!((form.table_cell(cell, &row(&state, index), &columns[0])).is_some());
    }
    assert_eq!(under(&state), None);
    assert!(!form.modified());
}

/// Scenarios "Colonne d'un conteneur" and "Seulement des colonnes d'un conteneur": the form shows
/// the container already.
#[test]
fn columns_of_the_container_left_out() {
    let labels = |state: &AppState| {
        let (form, cell) = table(state);
        let columns = form.content_columns(cell).expect("columns");
        (columns.iter().map(|c| c.label.clone())).collect::<Vec<_>>()
    };
    let (_dir, state) = application_with(|app, _| {
        for class in ["Titre", "Note"] {
            let table = json!({ "columns": [ { "of": "Root" }, { "path": "rang" } ],
                "sort": [ { "of": "Root" } ] });
            presentation(app, class)["table"] = table;
        }
        presentation(app, "Encart")["table"] = json!({ "columns": [ { "path": "nom" } ] });
    });
    assert_eq!(labels(&state), ["Rang", "Nom"]);
    let ranks: Vec<Option<String>> = (0..3)
        .map(|index| crate::tests::label_editor::text(&state, &row(&state, index), "Rang"))
        .collect();
    assert_eq!(ranks, ["1", "2", "3"].map(|rank| Some(rank.to_owned())));

    let columns = |section: &'static str| {
        application_with(move |app, _| {
            for class in ["Titre", "Note", "Encart"] {
                let table: Value = serde_json::from_str(section).expect("a section");
                presentation(app, class)["table"] = table;
            }
        })
    };
    let (_dir, only) = columns(r#"{ "columns": [ { "of": "Root" } ] }"#);
    let (_dir, none) = columns("{}");
    assert_eq!(labels(&only), labels(&none));
}

/// A property of the form has the label key of a column without being one: `note` has the label key of `rang`, which
/// alone is a column.
#[test]
fn label_key_of_a_property_not_chosen() {
    let (_dir, mut state) = application_with(|app, _| {
        add_label(app, "fr", "commun", "Commun");
        let field = |path: &str| json!({ "_type_": "Field", "path": path, "label": "commun" });
        let form = json!({ "elements": [ field("note"), field("rang") ] });
        present(app, "Note", form);
        for class in ["Titre", "Note"] {
            choose_columns(app, class, &["rang"]);
        }
    });
    select(&mut state, 1);
    let (form, cell) = table(&state);
    assert_eq!(form.content_columns(cell).expect("columns").len(), 2);
    let line = row(&state, 1);
    // The column has the label of its first class; the other one is that of an `Encart`.
    let shown = crate::tests::label_editor::text(&state, &line, "Rang");
    assert_eq!(shown.as_deref(), Some("2"));
    assert_eq!(under(&state).expect("a form").1, ["Commun"]);
    assert_eq!(value(&state, "Commun"), "bien");
}

/// `Encart` shows its details in columns, which follow those of its section, and `Note` in rows, in the
/// form of its row.
#[test]
fn list_in_columns_for_one_class() {
    let (_dir, mut state) = application_with(|app, _| {
        let widget = json!({ "_type_": "ContentColumns", "by": "sur", "value": "quoi" });
        let form = json!({ "elements": [
            { "_type_": "Field", "path": "details", "widget": widget } ] });
        present(app, "Encart", form);
    });
    select(&mut state, 1);
    let labels = under(&state).expect("a form").1;
    assert!(labels.contains(&"Détails".to_owned()), "{labels:?}");
}

/// Scenarios "Ligne sélectionnée" and "Rien d'autre à régler".
#[test]
fn form_of_the_row() {
    let (_dir, mut state) = application(false);
    select(&mut state, 1);
    let labels = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
    let (title, shown) = under(&state).expect("a form");
    assert_eq!(title.as_deref(), Some("Note"));
    assert_eq!(shown, labels(&["Texte", "Détails"]));
    assert_eq!(value(&state, &shown[0]), "bien");
    assert!(!form(&state, VIEW).modified(), "nothing copied");
    select(&mut state, 0);
    assert_eq!(under(&state), Some((Some("Titre".into()), labels(&[]))));
    let text = form(&state, VIEW).no_setting_text();
    assert_eq!(text.as_deref(), Some("Pas d'autre réglage"));
}

/// Scenario "Cellule et fiche modifiées".
#[test]
fn cell_and_form_changed() {
    let (_dir, mut state) = application(false);
    select(&mut state, 1);
    let before = revision(&state);
    let line = row(&state, 1);
    type_label(&mut state, line, "Rang", "9");
    let note = under(&state).expect("a form").1[0].clone();
    assert_eq!(value(&state, &note), "bien");
    type_under(&mut state, &note, "mieux");
    apply(&mut state);
    assert_eq!(revision(&state), before + 1);
    assert_eq!(selected(&state), Some(1));
    assert_eq!(value(&state, "Rang"), "9");
    assert_eq!(value(&state, &note), "mieux");
}

/// Scenario "Ligne retirée".
#[test]
fn row_removed() {
    let (_dir, mut state) = application(false);
    select(&mut state, 1);
    let line = row(&state, 1);
    remove_row(&mut state, &line);
    assert_eq!(selected(&state), Some(1));
    assert_eq!(value(&state, "Nom"), "trois");
    let note = under(&state).expect("a form").1[0].clone();
    assert_eq!(value(&state, &note), "");
}

/// Scenario "Ligne non sélectionnée", in the document then in the copy.
#[test]
fn problem_out_of_the_columns() {
    let (_dir, mut state) = application(false);
    select(&mut state, 0);
    assert_eq!(
        [0, 1, 2].map(|row| marked(&state, row)),
        [false, false, true]
    );
    assert_eq!(count(&state), 1);
    let line = row(&state, 0);
    type_label(&mut state, line, "Rang", "5");
    assert_eq!(
        [0, 1, 2].map(|row| marked(&state, row)),
        [false, false, true]
    );
    assert_eq!(count(&state), 1);
    select(&mut state, 2);
    assert!(marked(&state, 2));
    let note = under(&state).expect("a form").1[0].clone();
    type_under(&mut state, &note, "écrite");
    assert_eq!([0, 1, 2].map(|row| marked(&state, row)), [false; 3]);
    assert_eq!(count(&state), 0);
}

/// Scenario "Propriété sans champ": the form of a `Titre` does not show `rang`, whose cell can be
/// edited all the same, and shows its problem.
#[test]
fn property_without_field() {
    let (_dir, mut state) = application(true);
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    let line = row(&state, 0);
    assert!(form.table_cell(cell, &line, &columns[0]).is_some());
    assert_eq!(count(&state), 2);
    assert!(!marked(&state, 0), "its cell shows it");
    type_label(&mut state, line, "Rang", "4");
    apply(&mut state);
    assert_eq!(count(&state), 1);
    select(&mut state, 0);
    assert_eq!(value(&state, "Rang"), "4");
}

/// Scenario "Section d'une super-classe".
#[test]
fn section_of_a_superclass() {
    let (_dir, state) = application_with(|app, _| {
        for class in ["Titre", "Note", "Encart"] {
            let presentation = presentation(app, class).as_object_mut();
            presentation.expect("an object").remove("table");
        }
        choose_columns(app, "Bloc", &["nom"]);
    });
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    assert_eq!(columns.len(), 1);
    for index in 0..3 {
        assert!((form.table_cell(cell, &row(&state, index), &columns[0])).is_some());
    }
}

/// The names of the rows, in the order shown.
fn names(state: &AppState) -> Vec<String> {
    let (form, cell) = table(state);
    (form.table_rows(cell).into_iter())
        .map(|row| crate::tests::label_editor::text(state, row, "Nom").expect("a name"))
        .collect()
}

/// Scenario "Tri initial": the first order is that of the section, and a click on the header gives
/// back that of the document.
#[test]
fn first_order_of_the_section() {
    let (_dir, mut state) = application_with(|app, _| {
        let sort = json!([ { "path": "rang", "order": "desc" } ]);
        presentation(app, "Titre")["table"]["sort"] = sort;
    });
    assert_eq!(names(&state), ["trois", "deux", "un"]);
    let (form, cell) = table(&state);
    let columns = form.content_columns(cell).expect("columns");
    assert!(form.sort_indicator(cell, &columns[0]).is_some());
    let intent = form.sort_intent(cell, 0).expect("a list without order");
    run(&mut state, intent);
    assert_eq!(names(&state), ["un", "deux", "trois"]);
    assert!(!form_modified(&state));
}

/// Two classes whose units differ in the model, shown in one unit: sorted by the numbers shown.
#[test]
fn order_of_two_units_of_the_model() {
    let model = (MODEL.replace(
        r#""type": "Int", "lowerBound": 1"#,
        r#""type": "Int", "unit": "m""#,
    ))
    .replace(
        r#""rang", "type": "Int" }"#,
        r#""rang", "type": "Int", "unit": "km" }"#,
    );
    let (_dir, state) = application_of(&model, |app, data| {
        app["units"] = json!({ "shown": [ { "unit": "km" } ] });
        let sort = json!([ { "path": "rang" } ]);
        presentation(app, "Titre")["table"]["sort"] = sort;
        data["items"] = json!([
            { "_type_": "Titre", "nom": "a", "rang": 8000 },
            { "_type_": "Note", "nom": "b", "rang": 12 },
            { "_type_": "Titre", "nom": "c", "rang": 1250 },
            { "_type_": "Note", "nom": "d", "rang": 2 } ]);
    });
    assert_eq!(names(&state), ["c", "d", "a", "b"]);
}

fn form_modified(state: &AppState) -> bool {
    form(state, VIEW).modified()
}

/// Scenario "Table seule": the widget `ContentTable` has nothing under it.
#[test]
fn table_alone() {
    let (_dir, mut state) = application_with(|app, _| {
        *widget(app) = json!({ "_type_": "ContentTable" });
    });
    let labels = shown_labels(&form(&state, VIEW));
    select(&mut state, 1);
    assert_eq!(selected(&state), Some(1));
    let (shown, cell) = table(&state);
    assert!(shown.row_detail(cell).is_none());
    assert_eq!(shown_labels(&form(&state, VIEW)), labels);
}

/// Scenario "Objet porté par la ligne d'une table seule": a detail of a `Note`, which the form of
/// the `Note` shows in lines and the table does not, is shown itself.
#[test]
fn object_that_a_table_alone_hides() {
    let received = |kind: &str| {
        let (dir, mut state) = application_with(|app, data| {
            if kind == "ContentTable" {
                *widget(app) = json!({ "_type_": kind });
            }
            presentation(app, "Note")["tree"] = json!({ "children": [ { "path": "details" } ] });
            presentation(app, "Detail")["label"] = json!({ "path": "quoi" });
            let tree = &mut app["window"]["content"]["children"][0]["widget"];
            tree["expandLevels"] = 3.into();
            data["items"][1]["details"] = json!([ { "quoi": "un détail" } ]);
        });
        let place = crate::tree::tests::row(&state, "un détail");
        click(&mut state, place);
        (dir, state)
    };
    let (_dir, state) = received("ContentTable");
    let shown = cells_of(form(&state, VIEW));
    assert!(!shown.is_empty(), "the detail has a form");
    assert!((shown.iter()).all(|(_, cell)| !matches!(cell, FormCell::Content(_))));
    // With the form of the row, the object is in it.
    let (_dir, state) = received("ContentWithForm");
    assert_eq!(selected(&state), Some(1));
}

/// Scenario "Format d'une colonne": a text typed in a cell is read with the format of its column,
/// not with that of the field of the form.
#[test]
fn text_read_with_the_format_of_the_column() {
    let (_dir, mut state) = application_with(|app, data| {
        presentation(app, "Encart")["table"] = json!({ "columns": [
            { "path": "nom" }, { "path": "jour", "format": "MM/dd/yyyy" } ] });
        let widget = json!({ "_type_": "DateField", "format": "dd/MM/yyyy" });
        let form = json!({ "elements": [
            { "_type_": "Field", "path": "jour", "widget": widget } ] });
        present(app, "Encart", form);
        let row = json!({ "_type_": "Encart", "nom": "quatre", "jour": "2026-03-04" });
        data["items"].as_array_mut().expect("a list").push(row);
    });
    let shown = |state: &AppState| {
        crate::tests::label_editor::text(state, &row(state, 3), "Jour").expect("a date")
    };
    assert_eq!(shown(&state), "03/04/2026");
    let line = row(&state, 3);
    type_label(&mut state, line, "Jour", "03/05/2026");
    assert_eq!(shown(&state), "03/05/2026");
}

/// The labels of the columns.
fn labels(state: &AppState) -> Vec<String> {
    let (form, cell) = table(state);
    let columns = form.content_columns(cell).expect("columns");
    columns.iter().map(|column| column.label.clone()).collect()
}

/// Scenarios "Même options que la vue table", "Compteur d'un contenu sans filtre" and "Options
/// d'une classe abstraite".
#[test]
fn options_of_one_section() {
    // The filter, the counter, the icons and the headers.
    let options = |state: &AppState| {
        let (form, cell) = table(state);
        let filter = form.content_filter(cell).is_some();
        (
            filter,
            form.content_counter(cell),
            cell.has_row_icons(),
            cell.has_header(),
        )
    };
    let look = |state: &AppState| (table(state).1.row_height(), table(state).1.is_striped());
    let (_dir, state) = application_with(|app, _| {
        presentation(app, "Titre")["table"]["counter"] = json!(true);
        presentation(app, "Titre")["table"]["columnFilter"] = json!(true);
        // Without effect in a form.
        presentation(app, "Titre")["table"]["preparedFilters"] = json!([ { "name": "nommes",
            "label": "nommes", "active": true,
            "when": { "_type_": "InstanceOf", "class": "Note" } } ]);
        presentation(app, "Note")["table"]["filter"] = json!(true);
    });
    assert_eq!(options(&state), (false, Some("3".into()), false, true));
    assert_eq!(look(&state), (RowHeight::Normal, true));

    let (_dir, state) = application_with(|app, _| {
        for class in ["Titre", "Note", "Encart"] {
            let presentation = presentation(app, class).as_object_mut();
            presentation.expect("an object").remove("table");
        }
        presentation(app, "Bloc")["table"] = json!({ "filter": true, "counter": true, "objectIcon": true, "header": false,
                "rowHeight": "medium", "striped": false });
        present(
            app,
            "Encart",
            json!({ "elements": [ { "_type_": "Field", "path": "nom" } ] }),
        );
    });
    assert_eq!(options(&state), (true, Some("3 / 3".into()), true, false));
    assert_eq!(look(&state), (RowHeight::Medium, false));
    // The fields of the forms.
    assert_eq!(labels(&state), ["Nom", "Rang", "Texte", "Rang"]);
}

/// The indicators of the sort of the columns.
fn arrows(state: &AppState) -> Vec<String> {
    let (form, cell) = table(state);
    let columns = form.content_columns(cell).expect("columns");
    (columns.iter())
        .map(|column| form.sort_indicator(cell, column).unwrap_or_default())
        .collect()
}

/// Scenario "Tri initial à deux critères".
#[test]
fn first_order_of_two_criteria() {
    let (_dir, mut state) = application_with(|app, data| {
        data["items"][0]["rang"] = json!(3);
        presentation(app, "Titre")["table"]["sort"] =
            json!([ { "path": "rang", "order": "desc" }, { "path": "nom" } ]);
    });
    assert_eq!(names(&state), ["trois", "un", "deux"]);
    assert_eq!(arrows(&state), ["⏷ 1", "⏶ 2"]);
    let (form, cell) = table(&state);
    let intent = form.sort_intent(cell, 1).expect("a list without order");
    run(&mut state, intent);
    assert_eq!(names(&state), ["un", "trois", "deux"]);
    assert_eq!(arrows(&state), ["", "⏷"]);
}

/// Scenario "Tri de la classe de la liste".
#[test]
fn first_order_of_the_class_of_the_list() {
    let (_dir, state) = application_with(|app, _| {
        presentation(app, "Bloc")["table"] = json!({ "sort": [ { "path": "nom" } ] });
        presentation(app, "Titre")["table"]["sort"] = json!([ { "path": "rang" } ]);
    });
    assert_eq!(names(&state), ["deux", "trois", "un"]);
    assert_eq!(arrows(&state), ["", "⏶"]);
}

/// Scenario "Tri d'une classe parmi des colonnes de même nom": two properties of the same name have
/// each their column when one of the classes has no section.
#[test]
fn first_order_by_the_property_of_its_class() {
    let (_dir, state) = application_with(|app, _| {
        let without_section = presentation(app, "Titre").as_object_mut();
        without_section.expect("an object").remove("table");
        presentation(app, "Note")["table"]["sort"] = json!([ { "path": "rang", "order": "desc" } ]);
    });
    assert_eq!(labels(&state), ["Nom", "Rang", "Rang"]);
    assert_eq!(arrows(&state), ["", "", "⏷"]);
    assert_eq!(names(&state), ["trois", "deux", "un"]);
}

/// Scenario "Unités différentes".
#[test]
fn units_of_a_shared_column() {
    let first = r#""name": "rang", "type": "Int", "lowerBound": 1"#;
    let second = r#""name": "rang", "type": "Int" }"#;
    let with_units = |one: &str, other: &str| {
        let model = MODEL
            .replace(first, &format!(r#"{first}, "unit": "{one}""#))
            .replace(
                second,
                &format!(r#""name": "rang", "type": "Int", "unit": "{other}" }}"#),
            );
        let (_dir, state) = application_of(&model, |_, _| {});
        labels(&state)
    };
    assert_eq!(with_units("mm", "mm"), ["Rang (mm)", "Nom"]);
    assert_eq!(with_units("mm", "degC"), ["Rang", "Nom"]);
}

/// Scenario "Contenu qui ne se trie pas".
#[test]
fn content_not_sortable() {
    let (_dir, state) = application_with(|app, _| {
        let table = &mut presentation(app, "Bloc")["table"];
        *table = json!({ "sortable": false });
        presentation(app, "Titre")["table"]["sort"] =
            json!([ { "path": "rang", "order": "desc" } ]);
    });
    assert_eq!(names(&state), ["trois", "deux", "un"]);
    let (form, cell) = table(&state);
    assert!(form.sort_intent(cell, 0).is_none());
}

/// Scenarios "Colonne masquée" and "Colonnes d'un contenu sans choix" (`form-contents`): the form
/// of the row shows the property that its table hides, and a sort by this one is ignored.
#[test]
fn hidden_column_of_a_content() {
    let (_dir, mut state) = application_with(|app, _| {
        for class in ["Titre", "Note"] {
            presentation(app, class)["table"] = json!({ "columnChoice": true,
                "sort": [ { "path": "rang", "order": "desc" } ],
                "columns": [ { "path": "rang", "hidden": true }, { "path": "nom" } ] });
        }
    });
    assert_eq!(labels(&state), ["Nom"]);
    assert_eq!(names(&state), ["un", "deux", "trois"]);
    select(&mut state, 0);
    let (_, labels) = under(&state).expect("the form of the row");
    assert!(labels.contains(&"Rang".to_owned()), "{labels:?}");
}
