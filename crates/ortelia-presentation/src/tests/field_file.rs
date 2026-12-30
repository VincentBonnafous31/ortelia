//! Tests of the button of a field that asks the system for a file (specifications `file-chooser`,
//! `form-view` and `configuration-editor`): the file of a source, in the window of design of a
//! copy of the directory, and a small application whose devices have a manual.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::chooser::tests::modified;
use crate::form::{FormCell, FormIntent};
use crate::sources::tests::answer;
use crate::test_support::{folder, open_dir, table};
use crate::tests::column_icon::change;
use crate::tests::config_paths::{
    At, apply, button, design, directory, directory_with, field, follow, no_problem, text, texts,
    type_at,
};
use crate::tests::content::revision;
use crate::tests::design_config::APPLICATION;
use crate::tests::label_editor::edit_json;
use crate::tests::model_editor::{create_in, form_intent, select};
use crate::tree::tests::select_row;
use crate::{AppState, FileMode, FileRequest, Intent};

const FILE: &str = "Fichier";
const SOURCE: &str = "Source : personnes";

// --- Helpers ---

/// Clicks on the button of the field `label`, and gives the request.
fn ask(state: &mut AppState, at: At<'_>, label: &str) -> FileRequest {
    let intent = button(state, at, label).expect("an active button");
    state.dispatch(intent);
    state.file_request().expect("a request").clone()
}

/// The directory in design mode, the source `personnes` shown; and the folder of its files.
fn source() -> (TempDir, PathBuf, AppState) {
    let (dir, mut state) = directory();
    select(design(&mut state), SOURCE);
    let files = dir.path().join("annuaire");
    (dir, files, state)
}

// --- The file of a source ---

/// Scenarios « Fichier demandé » and « Demande annulée ».
#[test]
fn file_asked() {
    let (_dir, files, mut state) = source();
    let editor = design(&mut state);
    create_in(editor, APPLICATION, "nouvelle-source-fichier");
    let request = ask(editor, At::Shown, FILE);
    assert_eq!(request.mode, FileMode::Open);
    assert_eq!(request.folder, files);
    let filter = request.filter.expect("a filter");
    assert_eq!(
        (&filter.name[..], &filter.extension[..]),
        ("Fichiers JSON", "json")
    );
    answer(editor, None);
    assert_eq!(text(editor, At::Shown, FILE), "");
    assert!(!modified(editor));
}

/// Scenario « Fichier déjà désigné », a file whose folder does not exist, and one of another
/// folder.
#[test]
fn start_folder() {
    let (_dir, files, mut state) = source();
    let elsewhere = tempfile::tempdir().expect("a folder");
    fs::create_dir(files.join("donnees")).expect("created");
    let editor = design(&mut state);
    let absolute = elsewhere.path().join("gens.json");
    for (typed, start) in [
        ("personnes.json", files.clone()),
        ("donnees/gens.json", files.join("donnees")),
        ("absent/gens.json", files.clone()),
        (&*absolute.to_string_lossy(), elsewhere.path().to_owned()),
        ("", files.clone()),
    ] {
        type_at(editor, At::Shown, FILE, typed);
        assert_eq!(ask(editor, At::Shown, FILE).folder, start, "{typed}");
        answer(editor, None);
        assert_eq!(text(editor, At::Shown, FILE), typed);
    }
}

/// Scenarios « Fichier du dossier », « Fichier d'un sous-dossier » and « Fichier d'un autre
/// dossier »: files that do not exist, since they are not read.
#[test]
fn file_chosen() {
    let (_dir, files, mut state) = source();
    let elsewhere = tempfile::tempdir().expect("a folder");
    let editor = design(&mut state);
    let before = revision(editor);
    let absolute = elsewhere.path().join("gens.json");
    for (chosen, written) in [
        (files.join("gens.json"), "gens.json"),
        (files.join("donnees").join("gens.json"), "donnees/gens.json"),
        (absolute.clone(), &*absolute.to_string_lossy()),
    ] {
        ask(editor, At::Shown, FILE);
        answer(editor, Some(&chosen));
        assert_eq!(text(editor, At::Shown, FILE), written);
        assert!(modified(editor));
    }
    assert_eq!(revision(editor), before);
    assert_eq!(texts(editor, "File", "file"), ["personnes.json"]);
    ask(editor, At::Shown, FILE);
    answer(editor, Some(&files.join("gens.json")));
    apply(editor);
    assert_eq!(texts(editor, "File", "file"), ["gens.json"]);
}

/// Scenario « Objet qui n'est plus montré ».
#[test]
fn object_no_longer_shown() {
    let (_dir, files, mut state) = source();
    let editor = design(&mut state);
    create_in(editor, APPLICATION, "nouvelle-source-fichier");
    ask(editor, At::Shown, FILE);
    // No intent of the interface changes the object while the file is asked.
    let waiting = editor.waiting.take();
    select(editor, SOURCE);
    editor.waiting = waiting;
    answer(editor, Some(&files.join("gens.json")));
    assert_eq!(text(editor, At::Shown, FILE), "personnes.json");
    assert!(!modified(editor));
}

/// Scenario « Source ajoutée sans saisir son chemin ».
#[test]
fn source_added() {
    let (dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app.as_object_mut().expect("an object").remove("sources");
        });
    });
    assert_eq!(table(&state).row_count(), 0);
    let editor = design(&mut state);
    create_in(editor, APPLICATION, "nouvelle-source-fichier");
    type_at(editor, At::Shown, "Identifiant", "personnes");
    change(editor, At::Shown, "Format", |form, field| {
        form.choose_intent(field, Some(0))
    });
    type_at(editor, At::Shown, "Cible", "/annuaire/personnes");
    ask(editor, At::Shown, FILE);
    answer(editor, Some(&dir.path().join("annuaire/personnes.json")));
    apply(editor);
    no_problem(editor);
    assert_eq!(texts(editor, "File", "file"), ["personnes.json"]);
    follow(&mut state);
    assert_eq!(table(&state).row_count(), 10);
}

/// Scenario « Fichier qui n'existe pas encore »: the field can still be typed.
#[test]
fn file_typed() {
    let (_dir, _files, mut state) = source();
    let editor = design(&mut state);
    type_at(editor, At::Shown, FILE, "nouveau.json");
    apply(editor);
    assert_eq!(texts(editor, "File", "file"), ["nouveau.json"]);
}

/// Scenario « Fichier du modèle ».
#[test]
fn file_of_the_model() {
    let (_dir, _files, mut state) = source();
    let editor = design(&mut state);
    select(editor, APPLICATION);
    let model = At::Row("model", "ModelSection", 0);
    let chooser = field(editor, model, FILE, |form, cell| match cell {
        FormCell::Widget(widget) => form.chooser(widget).is_some(),
        other => panic!("{other:?}"),
    });
    assert!(!chooser);
}

// --- Another application ---

const MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
    { "name": "Root", "references": [ { "name": "site", "type": "Site" } ] },
    { "name": "Site",
      "attributes": [ { "name": "plan", "type": "String" } ],
      "references": [ { "name": "devices", "type": "Device", "upperBound": -1 } ] },
    { "name": "Device", "attributes": [ { "name": "manual", "type": "String" } ] } ] } ] }"#;
const PLAN: &str = "#Site.plan#";
const MANUAL: &str = "#Device.manual#";
const DEVICE: At<'static> = At::Row("devices", "Device", 0);

/// An application of a site and of its devices, in `donnees/site.json`, each with the path of a
/// document of any extension; its form shows the site. `edit` changes its `app.json`.
fn site(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let mut app = json!({ "formatVersion": "0.62", "id": "site", "name": "Site", "icons": {}, "styles": {},
        "actions": {}, "labels": { "languages": [ { "code": "fr" } ] },
        "model": { "file": "site.model.json", "root": "Root" },
        "sources": [ { "_type_": "File", "id": "site", "format": "json",
            "file": "donnees/site.json", "target": "/site" } ],
        "channels": [ { "id": "selection" } ],
        "presentations": { "items": [
            { "class": "Site", "features": [ { "path": "plan", "chooser": "document" } ],
              "form": { "elements": [ { "_type_": "Field", "path": "plan" },
                  { "_type_": "Field", "path": "devices" } ] } },
            { "class": "Device", "features": [ { "path": "manual", "chooser": "document" } ] } ] },
        "choosers": [ { "_type_": "FileChooser", "id": "document" } ],
        "window": { "content": { "_type_": "Split", "id": "principal", "direction": "horizontal",
            "children": [
                { "_type_": "View", "id": "arbre",
                  "widget": { "_type_": "Tree", "data": "/site", "send": "selection" } },
                { "_type_": "View", "id": "proprietes",
                  "widget": { "_type_": "Form", "receive": [ "selection" ] } } ] } } });
    edit(&mut app);
    let dir = folder(&[("app.json", &app.to_string()), ("site.model.json", MODEL)]);
    let data = dir.path().join("donnees");
    fs::create_dir(&data).expect("created");
    let site = r#"{ "plan": "", "devices": [ { "manual": "a.pdf" }, { "manual": "b.pdf" } ] }"#;
    fs::write(data.join("site.json"), site).expect("written");
    let mut state = open_dir(&dir);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    select_row(&mut state, 0);
    (dir, state)
}

/// Scenario « Sélecteur sans extension », in a row of a content: the path starts from the folder
/// of the data, not from that of the application, before and after the content is changed.
#[test]
fn field_of_a_row() {
    let (dir, mut state) = site(|_| ());
    let data = dir.path().join("donnees");
    for name in ["c.txt", "notices/d.txt"] {
        let request = ask(&mut state, DEVICE, MANUAL);
        assert_eq!((request.filter, request.folder), (None, data.clone()));
        answer(&mut state, Some(&data.join(name)));
        assert_eq!(text(&state, DEVICE, MANUAL), name);
    }
    assert_eq!(texts(&state, "Device", "manual"), ["a.pdf", "b.pdf"]);
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        texts(&state, "Device", "manual"),
        ["notices/d.txt", "b.pdf"]
    );
}

/// The form receives nothing while the file is asked: a content applied, then changed again,
/// would give the row of the field to another object.
#[test]
fn form_while_the_file_is_asked() {
    let (dir, mut state) = site(|_| ());
    type_at(&mut state, DEVICE, MANUAL, "c.pdf");
    ask(&mut state, DEVICE, MANUAL);
    form_intent(&mut state, FormIntent::Apply);
    type_at(&mut state, DEVICE, MANUAL, "d.pdf");
    assert_eq!(texts(&state, "Device", "manual"), ["a.pdf", "b.pdf"]);
    assert_eq!(text(&state, DEVICE, MANUAL), "c.pdf");
    answer(&mut state, Some(&dir.path().join("donnees/e.pdf")));
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(texts(&state, "Device", "manual"), ["e.pdf", "b.pdf"]);
}

/// Scenario « Extension quelconque » (`ui-texts`).
#[test]
fn filter_in_english() {
    let (_dir, mut state) = site(|app| {
        app["labels"]["languages"] = json!([ { "code": "fr" }, { "code": "en" } ]);
        app["choosers"][0]["extension"] = json!("pdf");
    });
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    let filter = ask(&mut state, At::Shown, PLAN).filter.expect("a filter");
    assert_eq!(
        (&filter.name[..], &filter.extension[..]),
        ("PDF files", "pdf")
    );
}

/// Scenario « Fichier sans emplacement », and « Source en lecture seule » (`form-view`).
#[test]
fn inactive_button() {
    let active = |edit: fn(&mut Json)| {
        let (_dir, state) = site(edit);
        [(At::Shown, PLAN), (DEVICE, MANUAL)].map(|(at, label)| button(&state, at, label).is_some())
    };
    assert_eq!(active(|_| ()), [true, true]);
    let read_only = active(|app| app["sources"][0]["readOnly"] = json!(true));
    assert_eq!(read_only, [false, false]);

    let (_dir, mut state) = site(|app| {
        let source = app["sources"][0].as_object_mut();
        source.expect("a source").remove("file");
    });
    assert!(button(&state, At::Shown, PLAN).is_none());
    type_at(&mut state, At::Shown, PLAN, "plan.pdf");
    assert_eq!(text(&state, At::Shown, PLAN), "plan.pdf");
}
