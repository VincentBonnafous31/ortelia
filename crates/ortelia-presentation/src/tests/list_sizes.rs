//! Tests of the sizes given to the lists shown with the form of their row (specifications
//! `form-contents` and `session-state`), on a small application of stations.

use ortelia_config::FormSide;
use ortelia_model::metamodel::RefId;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::test_support::{
    capture_log, equal, folder, form, lock_log_tests, open_with_session, saved_json, state_file,
};
use crate::tests::content::{content_in, revision, run};
use crate::tree::tests::select_row;
use crate::{AppState, FormIntent, Intent};

const VIEW: &str = "fiche";

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Reseau", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "attributes": [ { "name": "nom", "type": "String" } ], "references": [
        { "name": "interventions", "type": "Intervention", "upperBound": -1 },
        { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Intervention", "attributes": [ { "name": "motif", "type": "String" } ] },
    { "name": "Capteur", "attributes": [ { "name": "code", "type": "String" } ] } ] } ] }"#;

/// The field of the list `path`, with the form of its row on the side `side`.
fn list(path: &str, side: &str) -> Json {
    json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ContentWithForm",
        "side": side, "viewer": { "_type_": "ContentTable" } } })
}

/// Two stations of two interventions; the form of `Station` has the elements `elements`.
pub(crate) fn stations_with(elements: &Json) -> TempDir {
    let app = json!({ "formatVersion": "0.59", "id": "t", "name": "T", "icons": {}, "styles": {},
        "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "t.model.json", "root": "Reseau" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/" } ],
        "presentations": { "items": [
            { "class": "Reseau", "tree": { "children": [ { "path": "stations" } ] } },
            { "class": "Station", "label": { "path": "nom" }, "tree": { "children": [] },
              "form": { "elements": elements } } ] },
        "channels": [ { "id": "sel" } ],
        "window": { "title": "Stations", "content": { "_type_": "Split", "id": "sp",
            "direction": "horizontal", "children": [
                { "_type_": "View", "id": "arbre", "widget": { "_type_": "Tree", "data": "/",
                    "expandLevels": 2, "send": "sel", "receive": ["sel"] } },
                { "_type_": "View", "id": VIEW,
                  "widget": { "_type_": "Form", "receive": ["sel"] } } ] } } });
    let station = |nom: &str| json!({ "nom": nom, "interventions": [ { "motif": "x" }, {} ] });
    let data = json!({ "stations": [ station("A"), station("B") ] });
    folder(&[
        ("app.json", &app.to_string()),
        ("t.model.json", MODEL),
        ("s.json", &data.to_string()),
    ])
}

/// The name, then the interventions with the form of the one selected under them.
pub(crate) fn stations() -> TempDir {
    let name = json!({ "_type_": "Field", "path": "nom" });
    stations_with(&json!([name, list("interventions", "below")]))
}

/// The application of `dir` with its session state, the first station shown.
fn opened(dir: &TempDir) -> AppState {
    let mut state = open_with_session(&dir.path().join("app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    select_row(&mut state, 1);
    state
}

/// The size of the first list of the form shown, at any depth.
fn size(state: &AppState) -> Option<f32> {
    let (form, cell) = content_in(state, VIEW);
    form.list_size(cell)
}

/// Gives `size` to the list shown, as the interface does.
pub(crate) fn resize(state: &mut AppState, size: Option<f32>) {
    let (form, cell) = content_in(state, VIEW);
    let intent = form.resize_intent(cell, size).expect("with a form");
    run(state, intent);
}

/// Scenario "Taille gardée d'un objet à l'autre".
#[test]
fn size_kept_from_an_object_to_another() {
    let mut state = opened(&stations());
    assert_eq!(size(&state), None);
    resize(&mut state, Some(200.0));
    assert_eq!(size(&state), Some(200.0));
    let shown = form(&state, VIEW).object();
    select_row(&mut state, 2);
    assert_ne!(form(&state, VIEW).object(), shown);
    assert_eq!(size(&state), Some(200.0));
    // A double click.
    resize(&mut state, None);
    assert_eq!(size(&state), None);
}

/// Scenario "Copie de travail inchangée"; the text being typed is not read either.
#[test]
fn working_copy_unchanged() {
    let mut state = opened(&stations());
    resize(&mut state, Some(200.0));
    assert!(!form(&state, VIEW).modified());
    assert_eq!(revision(&state), revision(&opened(&stations())));
}

/// What is not a size gives the list the one it starts with.
#[test]
fn wrong_size() {
    let mut state = opened(&stations());
    for wrong in [f32::NAN, f32::INFINITY, 0.0, -5.0] {
        resize(&mut state, Some(200.0));
        resize(&mut state, Some(wrong));
        assert_eq!(size(&state), None, "{wrong}");
    }
}

/// Scenario "Deux places".
#[test]
fn a_height_and_a_width() {
    let dir = stations();
    let mut state = opened(&dir);
    resize(&mut state, Some(200.0));
    let interventions = content_in(&state, VIEW).1.reference();
    state.dispatch(Intent::form(
        VIEW,
        FormIntent::ResizeList {
            reference: interventions,
            side: FormSide::Right,
            size: Some(300.0),
        },
    ));
    assert_eq!(size(&state), Some(200.0));
    state.save_session();

    // The same list, with its form on its right.
    let right = stations_with(&json!([list("interventions", "right")]));
    std::fs::copy(state_file(&dir), state_file(&right)).expect("copied");
    assert_eq!(size(&opened(&right)), Some(300.0));
}

/// The list that fills the rest of the view: the last element of the form of the object shown,
/// alone on its line, even after an element that a condition hides.
#[test]
fn list_that_ends_the_form() {
    let name = json!({ "_type_": "Field", "path": "nom" });
    let hidden = json!({ "_type_": "Field", "path": "nom", "visible": equal("nom", "Z") });
    let list = list("interventions", "below");
    let plain = json!({ "_type_": "Field", "path": "interventions",
        "widget": { "_type_": "ContentTable" } });
    for (elements, expected) in [
        (json!([list]), true),
        (json!([name, list]), true),
        (json!([self::list("interventions", "right")]), true),
        (json!([list, name]), false),
        (json!([list, hidden]), false),
        (json!([{ "_type_": "Group", "elements": [list] }]), false),
        (json!([name, plain]), false),
    ] {
        let state = opened(&stations_with(&elements));
        let (form, cell) = content_in(&state, VIEW);
        assert_eq!(form.fills_view(cell), expected, "{elements}");
    }
}

/// The lists of the view `fiche` in the state saved by `state`.
fn saved_lists(state: &AppState) -> Option<Json> {
    let saved = state.session().expect("opened");
    let view = saved.views.iter().find(|view| view.id == VIEW)?;
    Some(serde_json::to_value(view).expect("JSON"))
}

/// Scenarios "Taille retrouvée" and "Aucune taille changée".
#[test]
fn size_saved_then_restored() {
    let dir = stations();
    let mut state = opened(&dir);
    assert_eq!(saved_lists(&state), None);
    resize(&mut state, Some(200.0));
    let expected = json!({ "id": VIEW, "form": { "lists": [
        { "class": "Station", "reference": "interventions", "height": 200.0 } ] } });
    assert_eq!(saved_lists(&state), Some(expected.clone()));

    state.save_session();
    let mut state = opened(&dir);
    assert_eq!(size(&state), Some(200.0));
    // Written again as it was.
    assert_eq!(saved_lists(&state), Some(expected));
    resize(&mut state, None);
    assert_eq!(saved_lists(&state), None);
}

/// Scenario "Tailles sans objet".
#[test]
fn unknown_or_wrong_sizes_ignored() {
    let _lock = lock_log_tests();
    let dir = stations();
    let lists = |lists: Json| json!({ "lists": lists });
    let saved = json!({ "formatVersion": "1", "views": [
        { "id": VIEW, "form": lists(json!([
            { "class": "Disparue", "reference": "interventions", "height": 100.0 },
            { "class": "Station", "reference": "disparue", "height": 100.0 },
            { "class": "Station", "reference": "interventions", "height": -5.0 } ])) },
        { "id": "ancienne", "form": lists(json!([
            { "class": "Station", "reference": "interventions", "height": 100.0 } ])) },
        { "id": "arbre", "form": lists(json!([
            { "class": "Station", "reference": "interventions", "height": 100.0 } ])) } ] });
    std::fs::write(state_file(&dir), saved.to_string()).expect("write");
    let (state, log) = capture_log(|| opened(&dir));
    let mut warnings = log.lines().filter(|line| line.contains(" WARN "));
    assert!(warnings.all(|line| line.contains("missing label")), "{log}");
    assert_eq!(size(&state), None);
    assert_eq!(saved_lists(&state), None);
}

// --- The window of design ---

/// The reference `items` of the class `Presentations` of the application of design.
fn presentations(state: &AppState) -> RefId {
    let design = state.design().expect("design mode").app.as_ref();
    let model = design.expect("opened").context.model();
    let class = model.class_id("Presentations").expect("Presentations");
    model.class(class).reference("items").expect("items")
}

pub(crate) fn resize_presentations(state: &mut AppState, height: Option<f32>) {
    let intent = FormIntent::ResizeList {
        reference: presentations(state),
        side: FormSide::Below,
        size: height,
    };
    let intent = Intent::form("proprietes", intent);
    state.dispatch(Intent::Design(Box::new(intent)));
}

/// The heights of the lists of the window of design, as they would be saved.
pub(crate) fn design_heights(state: &AppState) -> Vec<(String, Option<f32>)> {
    let design = state.session().expect("opened").design;
    let views = design.map_or_else(Vec::new, |design| design.views);
    let lists = views.into_iter().filter_map(|view| view.form);
    lists
        .flat_map(|form| form.lists)
        .map(|list| (format!("{}.{}", list.class, list.reference), list.height))
        .collect()
}

/// Scenarios "Fenêtre de design" and "Mode design quitté puis repris".
#[test]
fn sizes_of_the_window_of_design() {
    let dir = stations();
    let app = dir.path().join("app.json");
    let mut state = open_with_session(&app);
    let expected = [("Presentations.items".to_owned(), Some(150.0))];
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(design_heights(&state), []);
    resize_presentations(&mut state, Some(150.0));
    assert_eq!(design_heights(&state), expected);

    // Left, then entered again: read in the views of the window of design.
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    assert_eq!(design_heights(&state), expected);
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some());
    assert_eq!(design_heights(&state), expected);

    // The application closed from the design mode, then opened again.
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested && state.design().is_none());
    state.save_session();
    let saved = saved_json(&dir)["design"].clone();
    let list = json!({ "class": "Presentations", "reference": "items", "height": 150.0 });
    let view = json!({ "id": "proprietes", "form": { "lists": [ list ] } });
    assert_eq!(saved["views"], json!([view]));
    let mut state = open_with_session(&app);
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(design_heights(&state), expected);
}
