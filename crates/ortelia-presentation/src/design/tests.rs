//! Tests of the design mode (specification `design-mode`, deltas of `menus` and
//! `unsaved-changes`), on a copy of the directory: the files of the repository are never written.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::state::DialogKind;
use crate::test_support::{directory_copy, folder, open_dir, outline};
use crate::tests::model_editor::{attr, create_in, rename, type_and_leave};
use crate::tests::saving::apply_first_name;
use crate::{AppState, FormIntent, Intent, WindowGeometry};

/// A copy of the directory, opened.
fn directory() -> (TempDir, AppState) {
    let dir = directory_copy();
    let state = open_dir(&dir);
    (dir, state)
}

/// A copy of the directory, opened in design mode.
fn in_design() -> (TempDir, AppState) {
    let (dir, mut state) = directory();
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "design mode");
    design(&mut state).prepare();
    (dir, state)
}

/// The application of design, to act in it as the window of design would.
fn design(state: &mut AppState) -> &mut AppState {
    &mut state.design.as_mut().expect("design mode").state
}

fn model_file(dir: &TempDir) -> PathBuf {
    dir.path().join("annuaire.model.json")
}

fn read(file: PathBuf) -> String {
    fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// The line of the entry « Mode design » in the menu « Affichage ».
fn design_entry(state: &AppState) -> String {
    outline(&state.menu_bar().expect("menu"))
        .into_iter()
        .find(|line| line.contains("Mode design"))
        .expect("the entry « Mode design »")
}

/// Scenario "Entrée par la bascule" (`design-mode`), and "Application de design ouverte sur
/// l'annuaire" in the presentation.
#[test]
fn entry_by_the_toggle() {
    let (dir, mut state) = directory();
    assert_eq!(design_entry(&state), "  Mode design (Ctrl+Maj+D) [ ]");
    state.dispatch(Intent::ToggleDesign);
    let design = state.design().expect("design mode");
    assert!(design.dialog().is_none(), "{:?}", design.dialog());
    let source = &design.app.as_ref().expect("opened").context.sources()[0];
    assert_eq!(
        fs::canonicalize(source.location.as_deref().expect("location")).expect("model"),
        fs::canonicalize(model_file(&dir)).expect("model")
    );
    assert_eq!(design_entry(&state), "  Mode design (Ctrl+Maj+D) [x]");
    // The application of design checks it too.
    assert_eq!(design_entry(design), "  Mode design (Ctrl+Maj+D) [x]");
}

/// Scenario "Sortie par la bascule" (`design-mode`), from either window.
#[test]
fn exit_by_the_toggle() {
    let (_dir, mut state) = in_design();
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    assert_eq!(design_entry(&state), "  Mode design (Ctrl+Maj+D) [ ]");
    // From the window of design: its entry gives the same intent, wrapped by the interface.
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(Intent::Design(Box::new(Intent::ToggleDesign)));
    assert!(state.design().is_none());
    assert!(!state.quit_requested());
}

/// Scenario "Modèle racine réservé" (`design-mode`).
#[test]
fn reserved_root_model() {
    let dir = folder(&[(
        "app.json",
        r#"{ "formatVersion": "0.73", "id": "meta", "name": "Meta", "presentations": {}, "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
            "model": { "file": "ortelia:metamodel", "root": "Model" },
            "window": { "content": { "_type_": "View", "id": "v", "widget": { "_type_": "Empty" } } } }"#,
    )]);
    let mut state = open_dir(&dir);
    assert!(state.dialog().is_none(), "{:?}", state.open_errors());
    assert_eq!(design_entry(&state), "  Mode design (Ctrl+Maj+D) [ ] [off]");
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
}

/// Scenario "Croix de la fenêtre de design" (`design-mode`).
#[test]
fn close_button_of_the_window_of_design() {
    let (_dir, mut state) = in_design();
    state.dispatch(Intent::CloseDesign);
    assert!(state.design().is_none());
    assert!(!state.quit_requested());
}

/// Scenario "Modèle modifié puis annulé" (`design-mode`).
#[test]
fn model_modified_then_cancelled() {
    let (dir, mut state) = in_design();
    let before = read(model_file(&dir));
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    state.dispatch(Intent::ToggleDesign);
    let design_state = state.design().expect("still in design mode");
    assert_eq!(design_state.dialog, Some(DialogKind::UnsavedChanges));
    state.dispatch(Intent::Design(Box::new(Intent::CloseDialog)));
    let design_state = state.design().expect("still in design mode");
    assert!(design_state.dialog().is_none());
    assert!(design_state.is_modified());
    assert_eq!(read(model_file(&dir)), before);
}

/// Scenario "Modèle modifié puis abandonné" (`design-mode`): Ne pas enregistrer.
#[test]
fn model_modified_then_given_up() {
    let (dir, mut state) = in_design();
    let before = read(model_file(&dir));
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(Intent::Design(Box::new(Intent::Quit)));
    assert!(state.design().is_none());
    assert!(!state.quit_requested());
    assert_eq!(read(model_file(&dir)), before);
}

/// The answer Enregistrer of the dialog of the application of design writes the models, then
/// leaves the design mode.
#[test]
fn model_modified_then_saved() {
    let (dir, mut state) = in_design();
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    state.dispatch(Intent::CloseDesign);
    state.dispatch(Intent::Design(Box::new(Intent::SaveAndClose)));
    assert!(state.design().is_none());
    assert!(read(model_file(&dir)).contains("Individu"));
}

/// Scenario "Classe ajoutée puis enregistrée" (`design-mode`).
#[test]
fn class_added_then_saved() {
    let (dir, mut state) = in_design();
    let persons = read(dir.path().join("personnes.json"));
    let editor = design(&mut state);
    create_in(editor, "Package : annuaire", "nouvelle-classe");
    let name = attr(editor, "Class", "name");
    type_and_leave(editor, name, "Adresse");
    crate::tests::model_editor::form_intent(editor, FormIntent::Apply);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let model: serde_json::Value = serde_json::from_str(&read(model_file(&dir))).expect("model");
    let classes = model["packages"][0]["classes"].as_array().expect("classes");
    assert!(
        classes.iter().any(|c| c["name"] == "Adresse"),
        "{classes:?}"
    );
    assert_eq!(read(dir.path().join("personnes.json")), persons);
}

/// Scenario "Métamodèle importé" (`design-mode`).
#[test]
fn metamodel_imported() {
    let dir = directory_copy();
    let file = model_file(&dir);
    let mut model: serde_json::Value = serde_json::from_str(&read(file.clone())).expect("model");
    model["imports"] = serde_json::json!([{ "model": "ortelia:metamodel" }]);
    fs::write(&file, serde_json::to_string_pretty(&model).expect("JSON")).expect("write");
    let mut state = open_dir(&dir);
    state.dispatch(Intent::ToggleDesign);
    let editor = design(&mut state);
    editor.prepare();
    let labels = crate::tree::tests::labels(editor);
    assert!(
        labels.iter().any(|l| l == "Modèle (ortelia:metamodel)"),
        "{labels:?}"
    );
}

/// Scenario "Personne modifiée en mode design" (`design-mode`).
#[test]
fn person_modified_in_design_mode() {
    let (dir, mut state) = in_design();
    let model = read(model_file(&dir));
    apply_first_name(&mut state);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    assert!(read(dir.path().join("personnes.json")).contains("Anne"));
    assert_eq!(read(model_file(&dir)), model);
    assert!(state.design().is_some());
}

/// Scenario "Ctrl+S dans la fenêtre de design" (`design-mode`): the shortcut of the window of
/// design gives its intent, wrapped.
#[test]
fn save_in_the_window_of_design() {
    let (dir, mut state) = in_design();
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    apply_first_name(&mut state);
    let save = state
        .design()
        .expect("design mode")
        .window_shortcuts(false)
        .into_iter()
        .find(|s| s.shortcut.ctrl && !s.shortcut.shift)
        .expect("Ctrl+S");
    state.dispatch(Intent::Design(Box::new(save.intent)));
    assert!(read(model_file(&dir)).contains("Individu"));
    assert!(!state.design().expect("design mode").is_modified());
    assert!(state.is_modified());
}

/// Scenario "Modèles et données modifiés" (`design-mode`, `unsaved-changes`): the models first,
/// then the data.
#[test]
fn models_and_data_modified() {
    let (_dir, mut state) = in_design();
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    apply_first_name(&mut state);
    assert!(state.close_needs_question());
    state.dispatch(Intent::RequestClose);
    assert_eq!(
        state.design().expect("design mode").dialog,
        Some(DialogKind::UnsavedChanges)
    );
    assert!(state.dialog().is_none());
    state.dispatch(Intent::Design(Box::new(Intent::Quit)));
    assert_eq!(state.dialog, Some(DialogKind::UnsavedChanges));
    assert!(!state.quit_requested());
    // The window of design waits: it receives nothing, not even its closing.
    assert!(state.design_waits());
    state.dispatch(Intent::Design(Box::new(Intent::CloseDesign)));
    assert!(design(&mut state).dialog.is_none());
    state.dispatch(Intent::Quit);
    assert!(state.design().is_none());
    assert!(state.quit_requested());
}

/// Annuler to the dialog of the data keeps both windows, and the changes of the models given up
/// just before; a later closing asks both questions again.
#[test]
fn closing_cancelled_for_the_data() {
    let (_dir, mut state) = in_design();
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    apply_first_name(&mut state);
    for _ in 0..2 {
        state.dispatch(Intent::RequestClose);
        assert_eq!(design(&mut state).dialog, Some(DialogKind::UnsavedChanges));
        state.dispatch(Intent::Design(Box::new(Intent::Quit)));
        state.dispatch(Intent::CloseDialog);
        assert!(!state.quit_requested());
        assert!(!state.design_waits());
        assert!(design(&mut state).dialog.is_none());
        assert!(design(&mut state).is_modified());
    }
}

/// The same without change of the models: the window of design stays too.
#[test]
fn closing_cancelled_for_the_data_alone() {
    let (_dir, mut state) = in_design();
    apply_first_name(&mut state);
    state.dispatch(Intent::RequestClose);
    assert!(state.design_waits());
    state.dispatch(Intent::CloseDialog);
    assert!(state.design().is_some());
    assert!(!state.design_waits());
}

/// Each question asked to the window of design from the main window is counted, for the
/// interface to bring it to the front.
#[test]
fn questions_of_the_window_of_design() {
    let (_dir, mut state) = in_design();
    assert_eq!(state.design_questions(), 0);
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    state.dispatch(Intent::RequestClose);
    assert_eq!(state.design_questions(), 1);
    state.dispatch(Intent::RequestClose);
    assert_eq!(state.design_questions(), 2);
}

/// A model file that disappeared: the window of design shows the error of the opening, whose
/// button leaves the design mode, instead of an empty model without file.
#[test]
fn model_file_missing() {
    let (dir, mut state) = directory();
    fs::remove_file(model_file(&dir)).expect("removal");
    state.dispatch(Intent::ToggleDesign);
    let errors = state.design().expect("design mode").open_errors();
    assert!(errors[0].contains("annuaire.model.json"), "{errors:?}");
    state.dispatch(Intent::Design(Box::new(Intent::Quit)));
    assert!(state.design().is_none());
    assert!(!state.quit_requested());
}

/// A window smaller than the bounds: its size is kept as received, so that the interface does
/// not signal it again, and bounded only at the next opening.
#[test]
fn small_window_of_design() {
    let (_dir, mut state) = in_design();
    state.dispatch(Intent::DesignWindowChanged(WindowGeometry {
        width: 400.0,
        height: 150.0,
        position: None,
    }));
    let reported = state.reported_design_window().expect("design window");
    assert_eq!((reported.width, reported.height), (400.0, 150.0));
    let opening = state.design_window().expect("design window");
    assert_eq!((opening.width, opening.height), (400.0, 200.0));
}

/// Annuler to the dialog of the models keeps both windows, and gives up the closing.
#[test]
fn closing_cancelled_for_the_models() {
    let (_dir, mut state) = in_design();
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    state.dispatch(Intent::RequestClose);
    state.dispatch(Intent::Design(Box::new(Intent::CloseDialog)));
    assert!(state.design().is_some());
    // The design mode left later does not close the application.
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(Intent::Design(Box::new(Intent::Quit)));
    assert!(state.design().is_none());
    assert!(!state.quit_requested());
    assert!(state.dialog().is_none());
}

/// Without change of the models, the closing of the main window leaves the design mode and
/// closes the application.
#[test]
fn closing_without_change() {
    let (_dir, mut state) = in_design();
    assert!(!state.close_needs_question());
    state.dispatch(Intent::RequestClose);
    assert!(state.design().is_none());
    assert!(state.quit_requested());
}

/// Scenarios "Titre de la fenêtre de design" and "Annuaire en anglais" (`design-mode`).
#[test]
fn title_and_language_of_the_window_of_design() {
    let (_dir, mut state) = in_design();
    assert_eq!(state.design_title().as_deref(), Some("Annuaire — Design"));
    assert_eq!(state.design().expect("design mode").language(), Some("fr"));
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(state.design().expect("design mode").language(), Some("en"));
    assert_eq!(state.design_title().as_deref(), Some("Directory — Design"));
    // Modified models: an asterisk, as for the main window.
    state.dispatch(Intent::SetLanguage("fr".to_owned()));
    rename(design(&mut state), "Classe : Personne", "Class", "Individu");
    assert_eq!(state.design_title().as_deref(), Some("*Annuaire — Design"));
}

/// Scenarios "Taille de la fenêtre de design gardée" and "Taille restaurée" (`session-state`).
#[test]
fn size_of_the_window_of_design_kept() {
    let (dir, mut state) = in_design();
    state.dispatch(Intent::DesignWindowChanged(WindowGeometry {
        width: 700.0,
        height: 500.0,
        position: None,
    }));
    state.dispatch(Intent::CloseDesign);
    // Closed, then the application: the size is kept, not the design mode.
    let session = state.session().expect("session");
    let design = &session.design.as_ref().expect("design window").geometry;
    assert_eq!((design.width, design.height), (Some(700.0), Some(500.0)));
    assert_eq!((design.x, design.y), (None, None));
    let text = serde_json::to_string(&session).expect("JSON");
    assert!(!text.contains("\"mode\""), "{text}");

    // Opened without session state, it writes none: the file is written as the closing would.
    crate::session::save(&dir.path().join("app.session.json"), &session);
    let mut state = AppState::open_with_session(&dir.path().join("app.json"), &[]);
    state.prepare();
    assert!(state.design().is_none());
    state.dispatch(Intent::ToggleDesign);
    let window = state.design_window().expect("design window");
    assert_eq!((window.width, window.height), (700.0, 500.0));
    assert_eq!(window.position, None);
}

/// The position, when the system gives it, is kept too; a size that is not a number is ignored.
#[test]
fn position_of_the_window_of_design_kept() {
    let (_dir, mut state) = in_design();
    let initial = state.design_window().expect("design window");
    state.dispatch(Intent::DesignWindowChanged(WindowGeometry {
        width: f32::NAN,
        height: 500.0,
        position: Some((10.0, 20.0)),
    }));
    assert_eq!(state.design_window(), Some(initial));
    state.dispatch(Intent::DesignWindowChanged(WindowGeometry {
        width: 640.0,
        height: 480.0,
        position: Some((10.0, 20.0)),
    }));
    let window = state.design_window().expect("design window");
    assert_eq!(window.position, Some((10.0, 20.0)));
    let design = state.session().expect("session").design.expect("design");
    let design = design.geometry;
    assert_eq!((design.x, design.y), (Some(10.0), Some(20.0)));
}

/// The test of the executable for `--design`: an application whose root model is a file, not one
/// whose root model is reserved, nor the application of design itself.
#[test]
fn design_mode_possible() {
    let (_dir, mut state) = directory();
    assert!(state.can_toggle_design());
    state.dispatch(Intent::ToggleDesign);
    assert!(!state.design().expect("design mode").can_toggle_design());
}

/// Scenario "Fichier de configuration disparu" (`configuration-editor`).
#[test]
fn configuration_file_missing() {
    let (dir, mut state) = directory();
    fs::remove_file(dir.path().join("app.json")).expect("remove");
    state.dispatch(Intent::ToggleDesign);
    let design = state.design().expect("design mode");
    assert_eq!(design.dialog, Some(DialogKind::OpenFailed));
    let lines = design.dialog().expect("dialog").lines.join("\n");
    assert!(lines.contains("app.json"), "{lines}");
}
