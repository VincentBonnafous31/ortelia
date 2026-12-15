//! Tests of the window of design in the interface (specification `design-mode`): egui_kittest
//! cannot open a native window, and egui draws it as an `egui::Window` inside the main one.

use egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{AppState, Intent};

use crate::OrteliaApp;
use crate::saving_tests::modified;
use crate::tests::{WINDOW, directory_copy, lock_app_tests};

/// The application of a copy of the directory, entered in design mode, in a harness of the
/// whole egui application, which draws the window of design inside the main one.
pub(crate) fn in_design(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let dir = directory_copy();
    let mut state = AppState::open(&dir.path().join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "design mode");
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    (dir, harness)
}

/// The entries « Mode design » shown: check boxes whose label starts with it (the shortcut
/// follows).
fn design_entries<'a>(harness: &'a Harness<'static, OrteliaApp>) -> Vec<egui_kittest::Node<'a>> {
    harness
        .query_all_by_role(Role::CheckBox)
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Mode design"))
        })
        .collect()
}

/// The node of the window of design: the window of egui of its title.
fn design_window<'a>(harness: &'a Harness<'static, OrteliaApp>) -> egui_kittest::Node<'a> {
    harness.get_by_role_and_label(Role::Window, "Annuaire — Design")
}

/// Scenario "Entrée par la bascule" in the interface: the entry « Mode design » of the menu
/// « Affichage », a check box, gives the toggle; the window of design then shows the tree of the
/// editor on the model of the directory.
#[test]
fn entry_by_the_menu() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let state = AppState::open(&dir.path().join("app.json"));
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.get_by_label("Affichage").click();
    harness.run();
    let entries = design_entries(&harness);
    let [entry] = entries.as_slice() else {
        panic!("one entry « Mode design »");
    };
    assert_eq!(
        entry.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False)
    );
    entry.click();
    harness.run();
    harness.run();
    assert!(harness.state().state.design().is_some());
    let window = design_window(&harness);
    window
        .get_by_role(Role::Tree)
        .get_by_label("Package : annuaire");
}

/// The views of the two applications keep their own state: a click on a row of the tree of the
/// editor selects it there, and the tree of the directory, a view of the same identifier
/// `arbre`, keeps its selection.
#[test]
fn views_apart() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    design_window(&harness)
        .get_by_role(Role::Tree)
        .get_by_label("Classe : Personne")
        .click();
    harness.run();
    harness.run();
    let name = design_window(&harness)
        .get_by_role(Role::Form)
        .get_by_role_and_label(Role::TextInput, "Nom")
        .value();
    assert_eq!(name.as_deref(), Some("Personne"));
    // The form of the directory, in the main window, still shows nobody.
    let names: Vec<_> = harness
        .query_all_by_role_and_label(Role::TextInput, "Nom")
        .filter_map(|node| node.value())
        .filter(|value| !value.is_empty())
        .collect();
    assert_eq!(names, ["Personne"], "{names:?}");
}

/// The menu bar of the window of design has its own entry « Mode design », checked; a click
/// leaves the design mode, and the window is no longer drawn.
#[test]
fn exit_by_the_menu_of_the_window_of_design() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    design_window(&harness).get_by_label("Affichage").click();
    harness.run();
    let entries = design_entries(&harness);
    assert_eq!(
        entries.len(),
        1,
        "only the menu of the window of design is open"
    );
    assert_eq!(
        entries[0].accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    entries[0].click();
    harness.run();
    harness.run();
    assert!(harness.state().state.design().is_none());
    assert!(
        harness
            .query_by_role_and_label(Role::Window, "Annuaire — Design")
            .is_none()
    );
}

/// The main window asks for its data after the models: the window of design waits, disabled, and
/// Annuler gives it back.
#[test]
fn window_of_design_waits_for_the_data() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let mut state = modified(&dir);
    state.dispatch(Intent::ToggleDesign);
    let mut harness = Harness::builder()
        .with_size([1200.0, 800.0])
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    let disabled = |harness: &Harness<'static, OrteliaApp>| {
        design_window(harness)
            .get_by_label("Affichage")
            .accesskit_node()
            .is_disabled()
    };
    assert!(!disabled(&harness));
    harness.state_mut().state.dispatch(Intent::RequestClose);
    harness.run();
    assert!(disabled(&harness));
    harness.state_mut().state.dispatch(Intent::CloseDialog);
    harness.run();
    assert!(!disabled(&harness));
}
