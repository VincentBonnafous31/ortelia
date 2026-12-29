//! Tests of the editor of the icons (specification `icon-editor`), of the icons of the rows of a
//! table (`form-contents`) and of the identifier given with a file (`image-chooser`), in the
//! window of design of a copy of the directory.

use std::fs;
use std::path::Path;

use ortelia_model::validation::{Problem, ProblemKind, Severity};
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::chooser::tests::store;
use crate::form::{FormCell, FormIntent, RowLine};
use crate::test_support::{folder, form, icon_name, open_dir, svg};
use crate::tests::config_paths::{At, add, apply, content, design, directory, follow, no_problem};
use crate::tests::content::{content_cell_of, revision, rows_of, run};
use crate::tests::design_config::{PERSON, editor};
use crate::tests::image::content as svg_of;
use crate::tests::image_chooser::library::open_library_at;
use crate::tests::image_chooser::{choose, icons, open};
use crate::tests::label_editor::{
    cell, click_problem, column_texts, filter, headers, remove_row, revealed_text, row_with, saved,
    selected_text, text, type_label, type_only,
};
use crate::tests::model_editor::{FORM, form_intent, problems, select};
use crate::tests::row_form::type_name;
use crate::tree::tests::{labels, row, select_row, tree};
use crate::{AppState, IconImage, Intent};

pub(crate) const ICONS: &str = "Icônes";
const ID: &str = "Identifiant";
const FILE: &str = "Fichier";

// --- Helpers ---

/// The identifiers of the icons shown, from top to bottom.
fn ids(state: &AppState) -> Vec<String> {
    column_texts(state, ID)
}

fn icon_row(state: &AppState, id: &str) -> RowLine {
    row_with(state, ID, id)
}

/// Scenario "Table des icônes de l'application de design" (`app-config`).
#[test]
fn options_of_the_table_of_the_icons() {
    let (_dir, mut state) = both_windows();
    let state = design(&mut state);
    let cell = content(state, "items");
    let form = form(state, FORM);
    let count = ids(state).len();
    assert_eq!(form.content_filter(&cell), Some(""));
    assert_eq!(
        form.content_counter(&cell),
        Some(format!("{count} / {count}"))
    );
    assert!(cell.has_row_icons() && cell.has_header());
}

/// The image drawn before the row of the icon `id`, the node of the icons selected.
pub(crate) fn image_of(state: &AppState, id: &str) -> IconImage {
    let icons = form(state, FORM).row_icons(&content(state, "items"));
    let icon = icons
        .expect("a table with icons")
        .icon(&icon_row(state, id));
    icon.expect("an icon").icon.expect("an image")
}

/// Removes the icon `id` in the table, without applying.
fn remove(state: &mut AppState, id: &str) {
    select(state, ICONS);
    remove_row(state, &icon_row(state, id));
}

pub(crate) fn remove_icon(state: &mut AppState, id: &str) {
    remove(state, id);
    apply(state);
}

/// The directory in design mode, the node of the icons selected.
fn both_windows() -> (TempDir, AppState) {
    let (dir, mut state) = directory();
    select(design(&mut state), ICONS);
    (dir, state)
}

/// Adds a row, and gives its place.
fn add_icon(state: &mut AppState) -> At<'static> {
    let place = ids(design(state)).len();
    add(design(state), "items", 0, "Icon");
    At::Row("items", "Icon", place)
}

/// Adds a row whose file is the icon `name` of the library.
fn add_from_library(state: &mut AppState, name: &str) {
    let row = add_icon(state);
    open_library_at(state, row, FILE);
    choose(state, name);
}

fn read(dir: &TempDir, file: &str) -> String {
    let path = Path::new("annuaire").join(file);
    fs::read_to_string(dir.path().join(path)).expect("read")
}

/// The only problem: a warning on the icon `id`.
pub(crate) fn only_unused(state: &AppState, id: &str) {
    let found = problems(state);
    let [problem] = found.as_slice() else {
        panic!("{found:?}")
    };
    assert_eq!(problem.severity, Severity::Warning);
    assert_eq!(store(state).identifier_of(problem.object), Some(id));
}

// --- The node ---

/// Scenario « Nœud de l'annuaire ».
#[test]
fn one_node_for_the_icons() {
    let (_dir, mut state) = editor();
    let shown = labels(&state);
    let place = shown.iter().position(|label| label == ICONS).expect("node");
    assert_eq!(shown[place - 1], "Libellés");
    assert!(shown[place + 1].contains("personnes"), "{shown:?}");
    assert!(!tree(&state).expandable(row(&state, ICONS)));
    let of_icon = |label: &&String| label.starts_with("Icône : ");
    assert_eq!(shown.iter().find(of_icon), None);
    run(&mut state, Intent::SetLanguage("en".into()));
    assert!(labels(&state).contains(&"Icons".to_owned()));
}

/// Scenario « Application neuve ».
#[test]
fn node_of_a_new_application() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let mut state = AppState::new_application(dir.path(), &["fr-FR".into()]);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    let editor = design(&mut state);
    editor.prepare();
    select(editor, ICONS);
    assert_eq!(headers(editor), [ID, FILE]);
    assert_eq!(ids(editor), [""; 0]);
    no_problem(editor);
}

// --- The table ---

/// Scenarios « Icônes de l'annuaire » and « Filtre », then « Image d'une ligne »
/// (`form-contents`).
#[test]
fn icons_of_the_directory() {
    let (dir, mut state) = both_windows();
    let editor = design(&mut state);
    assert_eq!(headers(editor), [ID, FILE]);
    assert_eq!(ids(editor), ["annuaire", "personne"]);
    for id in ["annuaire", "personne"] {
        let file = format!("icons/{id}.svg");
        assert_eq!(
            text(editor, &icon_row(editor, id), FILE),
            Some(file.clone())
        );
        assert_eq!(svg_of(image_of(editor, id)), read(&dir, &file));
    }
    filter(editor, "pers");
    assert_eq!(ids(editor), ["personne"]);
}

/// Scenario « Table sans icône » (`form-contents`): that of the languages, though they have one.
#[test]
fn table_without_icon() {
    let (_dir, mut state) = editor();
    select(&mut state, "Libellés");
    let cell = content(&state, "languages");
    let form = form(&state, FORM);
    assert!(!cell.has_row_icons());
    assert!(form.row_icons(&cell).is_none());
}

/// Scenario « Fichier absent »: the generic icon, and the cell of the file in error.
#[test]
fn missing_file() {
    let (dir, mut state) = both_windows();
    fs::remove_file(dir.path().join("annuaire/icons/personne.svg")).expect("removed");
    let editor = design(&mut state);
    editor.dispatch(Intent::RefreshImages);
    assert_eq!(icon_name(editor, image_of(editor, "personne")), "icone");

    let table = content(editor, "items");
    let line = icon_row(editor, "personne");
    let found = cell(editor, &line, FILE, |form, shown| {
        let shown = shown.expect("a cell");
        let FormCell::Widget(field) = shown.cell else {
            panic!("a text field")
        };
        let problems = form.problem_set().table_cell(&table, shown).field(field);
        problems.expect("a problem").severity
    });
    assert_eq!(found, Severity::Error);
}

/// Scenarios « Fichier changé avant Appliquer » (`form-contents`), « Identifiant déjà saisi »
/// (`image-chooser`) and « Fichier changé dans le document » (`icons`).
#[test]
fn file_changed() {
    let (dir, mut state) = both_windows();
    let former = state.icons()[1].bytes.clone();
    open(&mut state, At::Row("items", "Icon", 1), FILE);
    choose(&mut state, "annuaire");
    let expected = read(&dir, "icons/annuaire.svg");
    let editor = design(&mut state);
    assert_eq!(ids(editor), ["annuaire", "personne"]);
    assert_eq!(svg_of(image_of(editor, "personne")), expected);
    follow(&mut state);
    assert_eq!(state.icons()[1].bytes, former, "not applied");

    apply(design(&mut state));
    let editor = design(&mut state);
    assert_eq!(svg_of(image_of(editor, "personne")), expected);
    follow(&mut state);
    assert_eq!(&*state.icons()[1].bytes, expected.as_bytes());
}

/// A path typed is looked for on the disk once its field is left, not at each letter: until then,
/// only a file already read has its image.
#[test]
fn file_typed() {
    let (dir, mut state) = both_windows();
    let other = dir.path().join("annuaire/icons/autre.svg");
    fs::write(other, svg("orange")).expect("written");
    let editor = design(&mut state);
    let image = |editor: &AppState| image_of(editor, "personne");
    type_only(
        editor,
        &icon_row(editor, "personne"),
        FILE,
        "icons/autre.svg",
    );
    assert_eq!(icon_name(editor, image(editor)), "icone");
    type_only(
        editor,
        &icon_row(editor, "personne"),
        FILE,
        "icons/annuaire.svg",
    );
    let known = read(&dir, "icons/annuaire.svg");
    assert_eq!(svg_of(image(editor)), known);
    let line = icon_row(editor, "personne");
    type_label(editor, line, FILE, "icons/autre.svg");
    assert_eq!(svg_of(image(editor)), svg("orange"));
}

/// The icons of the rows of a table of two items, `a` then `b`, whose `next` is `a`: `y` if
/// `condition` holds, else `x`; first as read, then once the name `typed` is given to the first
/// one, without applying.
fn icons_when(condition: Json, typed: &str) -> [Vec<String>; 2] {
    const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
        { "name": "Root", "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] },
        { "name": "Item",
          "attributes": [ { "name": "name", "type": "String", "identifier": true } ],
          "references": [ { "name": "next", "type": "Item", "containment": false } ] } ] } ] }"#;
    let icon = |id: &str| json!({ "id": id, "file": format!("{id}.svg") });
    let app = json!({ "formatVersion": "0.54", "id": "t", "name": "T",
        "actions": {}, "icons": { "items": [ icon("x"), icon("y") ] },
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "t.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Root", "form": { "elements": [ { "_type_": "Field", "path": "items",
                "widget": { "_type_": "ContentTable" } } ] } },
            { "class": "Item", "table": { "objectIcon": true }, "icon": { "default": "x", "rules": [ { "icon": "y",
                "when": condition } ] } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "content": { "_type_": "Split", "id": "sp", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre",
                  "widget": { "_type_": "Tree", "data": "/", "send": "sel" } },
                { "_type_": "View", "id": "racine",
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    let data = json!({ "items": [ { "name": "a" }, { "name": "b", "next": "a" } ] });
    let dir = folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
        ("x.svg", &svg("red")),
        ("y.svg", &svg("orange")),
    ]);
    let mut state = open_dir(&dir);
    select_row(&mut state, 0);
    let icons = |state: &AppState| -> Vec<String> {
        let (form, cell) = (form(state, "racine"), content_cell_of(state, "racine"));
        let mut icons = form.row_icons(&cell).expect("a table with icons");
        let mut image = |row| icons.icon(row).and_then(|icon| icon.icon);
        (form.table_rows(&cell).into_iter())
            .map(|row| icon_name(state, image(row).expect("an icon")).to_owned())
            .collect()
    };
    let read = icons(&state);
    // The first change copies the content, that of the second row included.
    let line = rows_of(&state, "racine").swap_remove(0);
    type_name(&mut state, &line, typed);
    [read, icons(&state)]
}

/// An icon that depends on an object designated: a draft keeps only its name, so the row keeps the
/// icon of the document until Apply, whether it is changed or not.
#[test]
fn icon_that_follows_a_reference() {
    let next = json!({ "_type_": "Compare", "path": "next.name", "op": "EQ", "value": "a" });
    assert_eq!(icons_when(next, "c"), [["x", "y"], ["x", "y"]]);
}

/// A condition that compares a row to the others reads those of the copy.
#[test]
fn icon_that_reads_the_other_rows() {
    let unique = json!({ "_type_": "Unique", "path": "name" });
    assert_eq!(icons_when(unique, "b"), [["y", "y"], ["x", "x"]]);
}

// --- Added, removed ---

/// Scenarios « Icône de la bibliothèque ajoutée », « Ligne ajoutée » (`form-contents`) and
/// « Ligne neuve » (`image-chooser`).
#[test]
fn icon_of_the_library_added() {
    let (dir, mut state) = both_windows();
    let before = revision(design(&mut state));
    let added = add_icon(&mut state);
    let editor = design(&mut state);
    assert_eq!(icon_name(editor, image_of(editor, "")), "icone");
    open_library_at(&mut state, added, FILE);
    choose(&mut state, "usine");
    let editor = design(&mut state);
    assert_eq!(ids(editor), ["annuaire", "personne", "usine"]);
    let file = text(editor, &icon_row(editor, "usine"), FILE);
    assert_eq!(file.as_deref(), Some("icons/usine.svg"));
    assert_eq!(
        svg_of(image_of(editor, "usine")),
        read(&dir, "icons/usine.svg")
    );
    assert_eq!(revision(editor), before, "the configuration did not change");

    apply(design(&mut state));
    let added = ("usine".to_owned(), "icons/usine.svg".to_owned());
    assert_eq!(icons(&mut state).last(), Some(&added));
    only_unused(design(&mut state), "usine");
}

/// Scenario « Nom pris par une ligne non appliquée », then a name of the document: that of an icon
/// taken off the table, which the document still has.
#[test]
fn names_already_taken() {
    let (_dir, mut state) = both_windows();
    add_from_library(&mut state, "usine");
    add_from_library(&mut state, "usine");
    assert_eq!(
        ids(design(&mut state)),
        ["annuaire", "personne", "usine", "usine-2"]
    );
    remove(design(&mut state), "personne");
    let added = add_icon(&mut state);
    open(&mut state, added, FILE);
    choose(&mut state, "personne");
    assert_eq!(
        ids(design(&mut state)),
        ["annuaire", "usine", "usine-2", "personne-2"]
    );
}

/// Scenario « Identifiant effacé » (`image-chooser`): its own name is not taken for it.
#[test]
fn own_name_given_back() {
    let (_dir, mut state) = both_windows();
    let editor = design(&mut state);
    let line = icon_row(editor, "personne");
    type_label(editor, line, ID, "");
    open(&mut state, At::Row("items", "Icon", 1), FILE);
    choose(&mut state, "personne");
    let editor = design(&mut state);
    assert_eq!(ids(editor), ["annuaire", "personne"]);
    apply(editor);
    no_problem(editor);
}

/// An identifier typed before the file is chosen stays.
#[test]
fn identifier_typed_before() {
    let (_dir, mut state) = both_windows();
    let added = add_icon(&mut state);
    let editor = design(&mut state);
    let line = icon_row(editor, "");
    type_label(editor, line, ID, "atelier");
    open_library_at(&mut state, added, FILE);
    choose(&mut state, "usine");
    assert_eq!(ids(design(&mut state)), ["annuaire", "personne", "atelier"]);
}

/// Scenario « Icône citée retirée ».
#[test]
fn icon_in_use_removed() {
    let (dir, mut state) = both_windows();
    let editor = design(&mut state);
    remove_icon(editor, "personne");
    let cites = |problem: &Problem| matches!(&problem.kind, ProblemKind::Unresolved { identifier, .. } if identifier == "personne");
    let found = problems(editor);
    let problem = (found.iter().find(|p| cites(p))).unwrap_or_else(|| panic!("{found:?}"));
    let store = store(editor);
    let class = store.model().class(store.class_of(problem.object));
    assert_eq!(
        (class.name(), problem.severity),
        ("IconSection", Severity::Error)
    );
    assert!(dir.path().join("annuaire/icons/personne.svg").exists());
}

/// Scenario « Annuler ».
#[test]
fn removal_cancelled() {
    let (_dir, mut state) = editor();
    let before = revision(&state);
    remove(&mut state, "personne");
    assert_eq!(ids(&state), ["annuaire"]);
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(ids(&state), ["annuaire", "personne"]);
    assert_eq!(revision(&state), before);
}

// --- Renamed ---

/// Scenario « Icône d'une classe renommée ».
#[test]
fn icon_renamed() {
    let (dir, mut state) = both_windows();
    let editor = design(&mut state);
    let line = icon_row(editor, "personne");
    type_label(editor, line, ID, "individu");
    apply(editor);
    no_problem(editor);
    let former = state.icons()[1].bytes.clone();
    follow(&mut state);
    let renamed = &state.icons()[1];
    assert_eq!((renamed.id.as_str(), &renamed.bytes), ("individu", &former));
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let app = saved(&dir);
    let presentations = app["presentations"]["items"]
        .as_array()
        .expect("presentations");
    let person = presentations.iter().find(|p| p["class"] == "Personne");
    assert_eq!(person.expect("Personne")["icon"]["default"], "individu");
}

// --- Its problems ---

/// Scenario « Icône inutilisée », then « Bandeau d'une icône » (`configuration-editor`).
#[test]
fn from_a_problem_to_its_row() {
    let (_dir, mut state) = both_windows();
    add_from_library(&mut state, "usine");
    let editor = design(&mut state);
    apply(editor);
    select(editor, PERSON);
    click_problem(editor);
    assert!(tree(editor).is_selected(row(editor, ICONS)));
    assert_eq!(selected_text(editor, ID).as_deref(), Some("usine"));
    assert_eq!(revealed_text(editor, ID).as_deref(), Some("usine"));

    let banner = form(editor, FORM).banner().expect("a banner");
    assert_eq!(banner.label.as_deref(), Some(ICONS));
    let icon = banner.icon.expect("an icon").icon.expect("an image");
    assert_eq!(icon_name(editor, icon), "icone");
}
