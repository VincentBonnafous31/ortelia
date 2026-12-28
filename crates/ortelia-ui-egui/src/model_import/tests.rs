//! Tests of the drawing of the dialog « Créer le modèle », without a screen (specification
//! `model-from-file`), in the window of design of a new application, drawn inside the main one.

use egui::{Key, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};

use crate::file_dialog::ScriptedChooser;
use crate::tests::design::{model_import_open, network_to_import};
use crate::tests::lock_app_tests;
use crate::{OrteliaApp, default_opener};

fn opened() -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    model_import_open(Harness::builder().with_size([1600.0, 1000.0]))
}

fn dialog<'h>(harness: &'h Harness<'static, OrteliaApp>) -> Node<'h> {
    harness.get_by_role(Role::Dialog)
}

fn field<'h>(harness: &'h Harness<'static, OrteliaApp>, label: &'h str) -> Node<'h> {
    dialog(harness).get_by_role_and_label(Role::TextInput, label)
}

fn can_create(harness: &Harness<'static, OrteliaApp>) -> bool {
    let button = dialog(harness).get_by_role_and_label(Role::Button, "Créer");
    !button.accesskit_node().is_disabled()
}

/// Scenario "Entrée du modèle": a right click on the model, then a click on the entry of its menu,
/// ask for the file.
#[test]
fn from_the_menu_of_the_model() {
    let _lock = lock_app_tests();
    let (_dir, _file, state) = network_to_import();
    let chooser = ScriptedChooser::default();
    let asked = chooser.clone();
    let mut harness = Harness::builder()
        .with_size([1600.0, 1000.0])
        .build_eframe(move |_cc| {
            OrteliaApp::with_system(state, Box::new(chooser), default_opener())
        });
    harness.run();
    harness.get_by_label("Modèle").click_secondary();
    harness.run();
    harness.run();
    assert!(asked.0.borrow().started.is_empty());
    let entry = "Nouveau package depuis un fichier JSON ou JSON Schema…";
    harness.get_by_label(entry).click();
    harness.run();
    assert_eq!(asked.0.borrow().started.len(), 1);
}

/// The first field has the focus, and what was found is shown.
#[test]
fn fields_and_lines() {
    let _lock = lock_app_tests();
    let (_dir, harness) = opened();
    dialog(&harness).get_by_label("Créer le modèle");
    assert!(field(&harness, "Package").accesskit_node().is_focused());
    dialog(&harness).get_by_label("21 classes");
    assert!(can_create(&harness));
}

/// Scenario "Nom vidé".
#[test]
fn name_emptied() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    field(&harness, "Classe racine").focus();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    harness.run();
    harness.key_press(Key::Delete);
    harness.run();
    dialog(&harness).get_by_label("Donnez un nom");
    assert!(!can_create(&harness));
    field(&harness, "Classe racine").type_text("Reseau");
    harness.run();
    assert!(can_create(&harness));
}

/// « Créer » closes the dialog; the data of the file are loaded.
#[test]
fn created() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    dialog(&harness)
        .get_by_role_and_label(Role::Button, "Créer")
        .click();
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    let state = &harness.state().state;
    assert!(state.design().expect("design").is_modified());
    assert_eq!(state.preview_stale(), None);
}

/// Escape closes the dialog without changing anything.
#[test]
fn cancelled() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    let state = &harness.state().state;
    assert!(state.design().expect("design").model_import().is_none());
    assert_eq!(state.preview_stale(), None);
}
