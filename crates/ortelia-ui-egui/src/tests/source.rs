//! Tests of the actions on a source in the interface (specifications `file-chooser`, `actions`
//! and `data-sources`), with egui_kittest, without a screen: the file chooser replaced by a
//! scripted one, the shortcuts of the actions of the window, the dialogs of the sources.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ortelia_presentation::{AppState, FileMode, Intent, TreeIntent, ViewRef};
use serde_json::json;

use crate::file_dialog::{FileChooser, RfdChooser, ScriptedChooser};
use crate::tests::{
    Recorder, WINDOW, directory_copy, edited, lock_app_tests, recorder_of, show, take_intents,
    test_data, test_editor,
};
use crate::{OrteliaApp, default_opener};

/// The whole application on `state`, its file requests answered by `chooser`.
fn harness(state: AppState, chooser: &ScriptedChooser) -> Harness<'static, OrteliaApp> {
    let chooser = chooser.clone();
    Harness::builder()
        .with_size(WINDOW)
        .build_eframe(move |_cc| {
            OrteliaApp::with_system(state, Box::new(chooser), default_opener())
        })
}

/// The labels of the rows of the tree of the view `arbre`.
fn tree_labels(state: &AppState) -> Vec<String> {
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("no tree")
    };
    (0..tree.row_count()).map(|row| tree.label(row)).collect()
}

/// The editor whose model has a new package: it has unsaved changes.
fn modified_editor() -> (tempfile::TempDir, AppState) {
    // The test editor: « Nouveau modèle » (Ctrl+N) is not in the editor built into Ortelia.
    let (dir, mut state) = test_editor();
    state.prepare();
    let row = tree_labels(&state)
        .iter()
        .position(|label| label == "Modèle")
        .expect("Modèle");
    state.dispatch(Intent::tree(
        "arbre",
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    ));
    state.dispatch(Intent::action("arbre", "nouveau-package-du-modele"));
    state.prepare();
    assert!(state.is_modified());
    (dir, state)
}

/// Scenario "Ctrl+O dans l'éditeur" (`actions`).
#[test]
fn ctrl_o_in_the_editor() {
    let mut harness: Harness<'static, Recorder> =
        recorder_of(Harness::builder().with_size(WINDOW), test_editor().1);
    harness.run();
    take_intents(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::O);
    harness.run();
    assert_eq!(
        take_intents(&mut harness),
        [Intent::window_action("ouvrir-modele")]
    );
}

/// Scenarios "Demande ouverte une fois" and "Annulation traduite en intention".
#[test]
fn request_started_once_then_cancelled() {
    let _lock = lock_app_tests();
    let chooser = ScriptedChooser::default();
    let (_dir, editor) = test_editor();
    let mut harness = harness(editor, &chooser);
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::O);
    for _ in 0..5 {
        harness.step();
    }
    let started = chooser.0.borrow().started.clone();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].mode, FileMode::Open);
    let filter = started[0].filter.as_ref().expect("a filter");
    assert_eq!(filter.name, "Fichiers JSON");
    let id = started[0].id;
    chooser.0.borrow_mut().answers.push_back((id, None));
    harness.run();
    let state = &harness.state().state;
    assert!(state.file_request().is_none());
    assert!(tree_labels(state).contains(&"Package : annuaire".to_owned()));
}

/// Scenario « Sélecteur sans extension »: the button of a field asks for any file, once, and the
/// field shows the path chosen.
#[test]
fn file_of_a_field() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    edited(&dir, "app.json", |app| {
        app["choosers"] = json!([ { "_type_": "FileChooser", "id": "fichier" } ]);
        let presentations = app["presentations"]["items"].as_array_mut();
        let person = (presentations.expect("presentations").iter_mut())
            .find(|presentation| presentation["class"] == "Personne");
        person.expect("Personne")["features"] =
            json!([ { "path": "prenom", "chooser": "fichier" } ]);
    });
    let state = show(AppState::open(&dir.path().join("app.json")), "Dupont");
    let chooser = ScriptedChooser::default();
    let mut harness = harness(state, &chooser);
    harness.run();
    harness.get_by_label("Choisir…").click();
    harness.run();
    let started = chooser.0.borrow().started.clone();
    let [request] = started.as_slice() else {
        panic!("{started:?}")
    };
    assert_eq!((request.mode, &request.filter), (FileMode::Open, &None));
    let answer = (request.id, Some(dir.path().join("notices/a.pdf")));
    chooser.0.borrow_mut().answers.push_back(answer);
    harness.run();
    let texts = harness.query_all_by_role(Role::TextInput);
    let shown = texts.filter_map(|text| text.value()).collect::<Vec<_>>();
    assert!(shown.iter().any(|t| t == "notices/a.pdf"), "{shown:?}");
}

/// Scenario "Réponse traduite en intention": the file chosen is opened.
#[test]
fn answer_turned_into_an_intent() {
    let _lock = lock_app_tests();
    let chooser = ScriptedChooser::default();
    let (_dir, editor) = test_editor();
    let mut harness = harness(editor, &chooser);
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::O);
    harness.run();
    let id = chooser.0.borrow().started[0].id;
    let metamodel = ortelia_service::test_apps::metamodel_file();
    chooser
        .0
        .borrow_mut()
        .answers
        .push_back((id, Some(metamodel)));
    harness.run();
    let state = &harness.state().state;
    assert!(state.file_request().is_none());
    assert!(tree_labels(state).contains(&"Package : ortelia".to_owned()));
    assert!(!state.is_modified());
}

/// The answers of the dialog « Enregistrer les modifications ? »: Escape closes it, Ne pas
/// enregistrer empties the model; the entry « Nouveau modèle » of the menu bar asks it.
#[test]
fn dialog_save_source_first() {
    let _lock = lock_app_tests();
    let chooser = ScriptedChooser::default();
    let (_dir, state) = modified_editor();
    let mut harness = harness(state, &chooser);
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::N);
    harness.run();
    harness.get_by_label("Enregistrer les modifications ?");
    harness.get_by_label("La source « Modèle » a des modifications non enregistrées.");
    // `Annuler` is also the button of the form, under the dialog: Escape answers Annuler.
    harness.key_press(Key::Escape);
    harness.run();
    assert!(
        harness
            .query_by_label("Enregistrer les modifications ?")
            .is_none()
    );
    assert!(harness.state().state.is_modified());

    harness.get_by_label("Fichier").click();
    harness.run();
    harness.get_by_label("Nouveau modèle Ctrl+N").click();
    harness.run();
    harness.get_by_label("Ne pas enregistrer").click();
    harness.run();
    let state = &harness.state().state;
    assert!(!state.is_modified());
    assert!(
        !tree_labels(state)
            .iter()
            .any(|label| label.starts_with("Package"))
    );
    assert!(chooser.0.borrow().started.is_empty());
}

/// The dialog « Ouverture du fichier impossible », and its button Fermer.
#[test]
fn dialog_source_open_failed() {
    let _lock = lock_app_tests();
    let chooser = ScriptedChooser::default();
    let (_dir, editor) = test_editor();
    let mut harness = harness(editor, &chooser);
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::O);
    harness.run();
    let id = chooser.0.borrow().started[0].id;
    let missing = test_data().join("annuaire/absent.model.json");
    chooser
        .0
        .borrow_mut()
        .answers
        .push_back((id, Some(missing)));
    harness.run();
    harness.get_by_label("Ouverture du fichier impossible");
    harness.get_by_label("Fermer").click();
    harness.run();
    assert!(
        harness
            .query_by_label("Ouverture du fichier impossible")
            .is_none()
    );
}

/// The dialog of the system gives no answer before it is started.
#[test]
fn rfd_chooser_without_dialog() {
    assert_eq!(RfdChooser::default().poll(), None);
}
