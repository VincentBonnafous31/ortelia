//! Snapshot tests: the rendered image of the interface is compared to a reference PNG under
//! `tests/snapshots/` (path relative to the crate root, the working directory of `cargo test`).
//!
//! Tolerances come from `kittest.toml`, at the root of the repository. The images are only
//! compared on Linux, with lavapipe (the Vulkan software renderer), where they are reproducible;
//! see `docs/developpement.md`. To update a reference, in WSL2:
//! `UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui`.
//!
//! This is a test module of the crate, not an integration test under `tests/`: like a Java test
//! in the same package, it sees the private items (`OrteliaApp`, `draw_main_window`).

use egui_kittest::{Harness, HarnessBuilder, OsThreshold, SnapshotError, SnapshotOptions};
use ortelia_presentation::{
    Color, ImageChooserIntent, ImageTab, Intent, LibraryIntent, TableIntent,
};

use crate::tests::{directory, field_intent, lock_app_tests, open_failed, recorder_of, show};
use crate::*;

/// Size of the snapshots, in points (and in pixels, at scale 1), except that of the labels.
const SNAPSHOT_SIZE: egui::Vec2 = egui::vec2(640.0, 400.0);

/// Builder of every snapshot harness: fixed size, scale and theme, so that the image does not
/// depend on the screen or on the theme of the system.
fn snapshot_harness<State>() -> HarnessBuilder<State> {
    Harness::builder()
        .with_size(SNAPSHOT_SIZE)
        .with_pixels_per_point(1.0)
        // The theme egui picks when it does not know the one of the system.
        .with_theme(egui::Theme::Dark)
}

/// Draws the window without the cursor of its field, which blinks.
fn without_cursor<State>(harness: &mut Harness<'_, State>) {
    harness.ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    harness.run();
}

// `cfg_attr` adds the attribute only when the condition holds (an `#ifdef` on an annotation):
// outside Linux, the test is compiled and listed as ignored, with its reason, and
// `cargo test -- --include-ignored` still runs it.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn main_window() {
    // The whole application logs "main window shown": see `APP_TESTS`.
    let _lock = lock_app_tests();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(directory()));
    harness.run();
    // Records the result; the harness panics when dropped if the image does not match.
    harness.snapshot("main_window");
}

/// Scenario "Capture des icônes d'une table": icons beside the values, aligned, and icons instead
/// of the check boxes, a row selected.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn table_icons() {
    let _lock = lock_app_tests();
    let state = show(crate::tests::table_icon::table_with_icons(false), "Dupont");
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("table_icons");
}

/// Draws the persons with styles, those of their rows and those of two columns, one row selected.
fn styled_table_snapshot(theme: egui::Theme, name: &str) {
    let _lock = lock_app_tests();
    let state = crate::cell_style::tests::styled_table(true);
    let builder = snapshot_harness().with_theme(theme);
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot(name);
}

/// Scenario "Rendu des styles".
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn table_styles() {
    styled_table_snapshot(egui::Theme::Dark, "table_styles");
}

/// The same in the light theme.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn table_styles_light() {
    styled_table_snapshot(egui::Theme::Light, "table_styles_light");
}

/// The same persons in the widgets of a form.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn form_table_styles() {
    let _lock = lock_app_tests();
    let state = crate::cell_style::tests::styled_form();
    let builder = snapshot_harness().with_size([900.0, 400.0]);
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("form_table_styles");
}

/// Draws a day of measurements with a gap, the pointer near one of them.
fn chart_snapshot(theme: egui::Theme, state: AppState, name: &str) {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_theme(theme);
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.hover_at(egui::pos2(430.0, 200.0));
    harness.run();
    harness.snapshot(name);
}

/// A measurement every five minutes: a line without markers.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn chart() {
    chart_snapshot(egui::Theme::Dark, crate::chart::tests::day(5), "chart");
}

/// A measurement every hour: a line and its markers, in the light theme.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn chart_light() {
    chart_snapshot(
        egui::Theme::Light,
        crate::chart::tests::day(60),
        "chart_light",
    );
}

/// A day with two thresholds, one of which has a style, and the readings of a rule in their colour.
fn thresholds_snapshot(theme: egui::Theme, name: &str) {
    let thresholds = [("Minimum", 5.0), ("Maximum", 19.0)];
    chart_snapshot(theme, crate::chart::tests::day_with(20, &thresholds), name);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn chart_thresholds() {
    thresholds_snapshot(egui::Theme::Dark, "chart_thresholds");
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn chart_thresholds_light() {
    thresholds_snapshot(egui::Theme::Light, "chart_thresholds_light");
}

/// Measurements selected, one of them without value, and a gap; the button "Suivre la sélection".
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn chart_selected() {
    let state = crate::chart::tests::selected_day();
    chart_snapshot(egui::Theme::Light, state, "chart_selected");
}

/// The annuaire passed to English by the intent of the menu, as the snapshot `form` (Dupont
/// shown, the form at 60 % of the width): the columns of the table beyond the third do not fit
/// at the size of the snapshots, the form shows the values. The menu `View`, the English
/// headers and labels, the height with a decimal point, the date of registration in the
/// English default format, the literal in English, and the hint `Filter`.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn main_window_en() {
    let _lock = lock_app_tests();
    let mut state = directory();
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.4, 0.6],
    });
    let mut state = show(state, "Dupont");
    state.dispatch(Intent::SetLanguage("en".into()));
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("main_window_en");
}

/// The form of the annuaire showing Dupont, the split moved so that the form has 60 % of the
/// width (enough for its two columns, at the size of the snapshots), then Dupont selected by the
/// intent of a click on his row: the row is highlighted, and the form shows him.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn form() {
    let _lock = lock_app_tests();
    let mut state = directory();
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.4, 0.6],
    });
    let state = show(state, "Dupont");
    // The tiles are built from the parts of the state, as at the opening after the session.
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("form");
}

/// Scenario "Onglets conformes": Dupont shown in a form of two tabs, his name erased in the
/// first one, which has the mark of an error, the fields of the second one.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn form_tabs() {
    use crate::form::tests::tabs::{directory_with_tabs, name_erased};
    let _lock = lock_app_tests();
    let tabs: [(&str, &[&str]); 2] = [
        ("Identité", &["nom", "prenom", "situation"]),
        (
            "Informations",
            &["date_naissance", "taille", "contact_autorise", "notes"],
        ),
    ];
    let mut state = directory_with_tabs(&tabs);
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.4, 0.6],
    });
    let state = name_erased(show(state, "Dupont"));
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("form_tabs");
}

/// The state of the snapshot `form`: the split moved, Dupont shown.
fn form_state() -> AppState {
    let mut state = directory();
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.4, 0.6],
    });
    show(state, "Dupont")
}

/// The dialog of the unapplied changes: in the state of the snapshot `form`, `Anne` typed in
/// the first name, then a click on the row of Martin. The table selects Martin, the form still
/// shows the copy of Dupont, and the dialog asks.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn unapplied_changes() {
    let _lock = lock_app_tests();
    let mut state = form_state();
    let typed = field_intent(&state, "Prénom", |form, field| {
        form.type_intent(field, "Anne".into())
    });
    state.dispatch(typed);
    let state = show(state, "Martin");
    assert!(state.dialog().is_some());
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("unapplied_changes");
}

/// The dialog of the unsaved changes: in the state of the snapshot `form`, `Anne` typed in the
/// first name and applied, then a request of closing. Nothing is written: the dialog is only
/// shown.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn unsaved_changes() {
    let _lock = lock_app_tests();
    let mut state = form_state();
    let typed = field_intent(&state, "Prénom", |form, field| {
        form.type_intent(field, "Anne".into())
    });
    state.dispatch(typed);
    state.dispatch(Intent::form(
        "proprietes",
        ortelia_presentation::FormIntent::Apply,
    ));
    state.dispatch(Intent::RequestClose);
    assert!(state.dialog().is_some());
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("unsaved_changes");
}

/// The calendar of the date of birth of Dupont, opened by its button in the state of the
/// snapshot `form`: March 1985, the names of the days, the 12 marked, the buttons and the lists
/// of the month and of the year.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn date_picker() {
    let _lock = lock_app_tests();
    let mut state = form_state();
    let open = field_intent(&state, "Né le", |form, field| {
        form.calendar_button_intent(field)
    });
    state.dispatch(open);
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("date_picker");
}

/// The dialog that confirms a deletion: in the state of the snapshot `form`, the action
/// `supprimer-personne` asked by the table. The title, the text with the name of Dupont, and
/// the buttons Supprimer and Annuler.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn delete_confirmation() {
    let _lock = lock_app_tests();
    let mut state = form_state();
    state.dispatch(Intent::action("personnes", "supprimer-personne"));
    assert!(state.dialog().is_some());
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("delete_confirmation");
}

/// The context menu of the directory in the tree, opened by a right click on its row: the
/// directory selected, and the only entry `Ajouter une personne`, with its shortcut.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn tree_context_menu() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(directory()));
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Annuaire")
        .click_secondary();
    harness.run();
    harness.run();
    harness.snapshot("tree_context_menu");
}

/// The model editor in the theme `theme`, the node `Classe : Annuaire` unfolded by a click on
/// its triangle, then its reference selected by a click on its row, rendered under `name`: the
/// icons and the labels of the tree, given by templates, the decoration `*` of the reference,
/// the banner of the form, and the form of the reference, deduced from its class, with its upper
/// bound shown `*`.
fn model_editor_snapshot(theme: egui::Theme, name: &str) {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut harness = snapshot_harness()
        .with_theme(theme)
        .build_eframe(|_cc| OrteliaApp::new(crate::tests::model_editor()));
    harness.run();
    {
        let tree = harness.get_by_role(egui::Role::Tree);
        // The triangle `Déplier` on the row of the class: the nearest one vertically.
        let row = tree.get_by_label("Classe : Annuaire").rect().center().y;
        let distance = |node: &egui_kittest::Node<'_>| (node.rect().center().y - row).abs();
        let triangle = tree
            .query_all_by_label("Déplier")
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .expect("a triangle");
        triangle.click();
    }
    harness.run();
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Référence personnes : Personne")
        .click();
    harness.run();
    harness.run();
    harness.snapshot(name);
}

/// The model editor, in the dark theme of the other snapshots.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor() {
    model_editor_snapshot(egui::Theme::Dark, "model_editor");
}

/// The model editor in the light theme, the only snapshot in it: the icons stay readable on a
/// light background.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_light() {
    model_editor_snapshot(egui::Theme::Light, "model_editor_light");
}

/// The model editor, the attribute `nom` of `Personne` selected and the list of its type
/// open: the icon and the label of each candidate, the current one, `Type de base : String`,
/// selected.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_reference_list() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut harness =
        snapshot_harness().build_eframe(|_cc| OrteliaApp::new(crate::tests::model_editor()));
    harness.run();
    {
        let tree = harness.get_by_role(egui::Role::Tree);
        // The triangle `Déplier` on the row of the class: the nearest one vertically.
        let row = tree.get_by_label("Classe : Personne").rect().center().y;
        let distance = |node: &egui_kittest::Node<'_>| (node.rect().center().y - row).abs();
        let triangle = tree
            .query_all_by_label("Déplier")
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .expect("a triangle");
        triangle.click();
    }
    harness.run();
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Attribut nom : String")
        .click();
    harness.run();
    harness.run();
    harness
        .get_by_role(egui::Role::Form)
        .get_by_role_and_label(egui::Role::ComboBox, "Type")
        .click();
    harness.run();
    harness.run();
    harness.snapshot("model_editor_reference_list");
}

/// The form of a data type in the model editor: `TexteLong`, of base type `String`, selected.
/// The name, the list of the base type, and the group `Chaîne` alone in its frame: no room left
/// for the hidden group `Nombre`.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_data_type() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut harness =
        snapshot_harness().build_eframe(|_cc| OrteliaApp::new(crate::tests::model_editor()));
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Type de donnée : TexteLong")
        .click();
    harness.run();
    harness.run();
    harness.snapshot("model_editor_data_type");
}

/// The dialog of the deletion of a designated object: in the model editor, the class `Personne`
/// selected, then Supprimer chosen in the context menu of its row. The title, the question, the
/// announce, the line of the reference `personnes`, and the three buttons.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_delete_designated() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut harness =
        snapshot_harness().build_eframe(|_cc| OrteliaApp::new(crate::tests::model_editor()));
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Classe : Personne")
        .click();
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Classe : Personne")
        .click_secondary();
    harness.run();
    harness.run();
    harness.get_by_label("Supprimer").click();
    harness.run();
    // The pointer, left by the click on the entry over the first button of the dialog, moved away:
    // no button hovered in the image.
    harness.hover_at(egui::pos2(630.0, 395.0));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_delete_designated");
}

/// The validation errors in the model editor: the class `Personne` renamed `2Personne` and
/// applied. The mark of an error on the rows of the class and of its containers, on the icon of
/// the banner, the number of problems after its label, the field `Nom` framed in red, and the
/// number of errors in the status bar.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_validation() {
    use crate::form::tests::{editor_showing, rename_intents};
    let _lock = lock_app_tests();
    let mut state = editor_showing(None, "Classe : Personne");
    for intent in rename_intents(&state, "2Personne") {
        state.dispatch(intent);
    }
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_validation");
}

/// The model editor going to a problem: `Personne` renamed `2Personne` and applied, the package
/// folded, then a click on the row of the problem in the table `problemes`: the package unfolded
/// again, the class selected in the tree and shown by the form, the row of the problem
/// highlighted, the button "Suivre la sélection" active.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_problems() {
    use crate::form::tests::{editor_showing, rename_intents};
    let _lock = lock_app_tests();
    let mut state = editor_showing(None, "Classe : Personne");
    for intent in rename_intents(&state, "2Personne") {
        state.dispatch(intent);
    }
    state.prepare();
    // The rows: the workspace, the model, then the package.
    state.dispatch(ortelia_presentation::Intent::tree(
        "arbre",
        ortelia_presentation::TreeIntent::Toggle { row: 2 },
    ));
    state.prepare();
    // The click as the table gives it: a pointer left over the table would show its scroll bar.
    state.dispatch(ortelia_presentation::Intent::table(
        "problemes",
        ortelia_presentation::TableIntent::ClickRow {
            row: 0,
            toggle: false,
            range: false,
        },
    ));
    state.prepare();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_problems");
}

/// The model editor after the attribute `prenom` of `Personne` became an identifier, without a
/// lower bound: the marks of a warning from the attribute up to the workspace, the number of
/// warnings and the mark of the banner, the field `Borne inférieure` framed, the status bar.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_constraint_warning() {
    let _lock = lock_app_tests();
    let state = crate::form::tests::editor_with_optional_identifier();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_constraint_warning");
}

/// The form of a constraint in the model editor: the editor on the metamodel, the constraint
/// `bornes` of `Feature` selected. Its name, severity, message and property, then its condition
/// in rows shifted by their depth, each with the list of its class, its fields and its buttons.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_constraint() {
    let _lock = lock_app_tests();
    let state = crate::form::tests::content::metamodel_showing(
        "Classe : Feature <- ModelElement",
        "Contrainte : bornes",
    );
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_constraint");
}

/// Scenario "Cases des littéraux rendues": a constraint of `Personne` whose condition is a
/// value among of `situation`, `MARIE` and `PACSE` checked: one box per literal, after the path.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_in_literals() {
    let _lock = lock_app_tests();
    let mut state = crate::form::tests::content::condition_on("Valeur parmi", "situation");
    for literal in ["MARIE", "PACSE"] {
        let intent = {
            let Some(ortelia_presentation::ViewRef::Form(form)) = state.view("proprietes") else {
                panic!("the form view");
            };
            let cell = form
                .form()
                .expect("a form")
                .cells
                .iter()
                .find_map(|cell| match cell {
                    ortelia_presentation::FormCell::Content(content) => Some(content.clone()),
                    _ => None,
                })
                .expect("the field Condition");
            let Some(ortelia_presentation::ContentLine::Row(row)) =
                form.content_lines(&cell).first().cloned()
            else {
                panic!("a row");
            };
            form.literal_intent(&cell, &row, literal, true)
        };
        state.dispatch(intent);
        state.prepare();
    }
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_in_literals");
}

/// The dialog of an application that could not be opened, with two errors fixed here (not
/// those of a real file: the image does not change with the messages of the lower layers).
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn open_error() {
    let _lock = lock_app_tests();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(open_failed()));
    harness.run();
    harness.snapshot("open_error");
}

/// Scenario "Boîte avec réparation conforme".
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn open_error_repair() {
    let _lock = lock_app_tests();
    // The dialog shows the path of `app.json`: a folder of fixed name, emptied of what a run
    // stopped before its end left.
    let folder = std::path::Path::new("/tmp/ortelia-capture-repair");
    let _ = std::fs::remove_dir_all(folder);
    let dir = tempfile::Builder::new()
        .prefix(folder.file_name().expect("name"))
        .rand_bytes(0)
        .tempdir_in("/tmp")
        .expect("temporary folder");
    let app_file = ortelia_service::test_apps::copy_directory(dir.path());
    let state = crate::tests::design::open_broken(&app_file);
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("open_error_repair");
}

/// Proves that the comparison is not empty: a tolerance too wide or a blank render would let
/// a different table pass.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn different_table_fails_the_comparison() {
    // In update mode (the values egui_kittest reads as such), it would replace the temporary
    // reference and return `Ok`: the test would prove nothing.
    let update_mode = std::env::var("UPDATE_SNAPSHOTS")
        .is_ok_and(|value| matches!(value.as_str(), "1" | "true" | "yes" | "on" | "force"));
    if update_mode {
        return;
    }

    // One harness, which holds the presentation: the test changes the filter between renders.
    let mut harness = recorder_of(snapshot_harness(), directory());
    let dir = tempfile::tempdir().expect("a temporary directory should be created");
    let options = SnapshotOptions::new().output_path(dir.path());

    // 1. The reference, in the temporary directory: the repository references are not touched.
    harness.run();
    let reference = harness.render().expect("the main window should render");
    reference
        .save(dir.path().join("main_window.png"))
        .expect("the temporary reference should be written");

    // 2. The same table again matches: the difference below comes from the table, not from
    //    the renderer.
    harness.run();
    let same = harness.render().expect("the main window should render");
    egui_kittest::try_image_snapshot_options(&same, "main_window", &options)
        .expect("a second render of the same table should match the reference");

    // 3. The table filtered by `dup` does not match.
    harness.state_mut().state.dispatch(Intent::table(
        "personnes",
        TableIntent::SetFilter("dup".into()),
    ));
    harness.run();
    let other = harness.render().expect("the main window should render");
    match egui_kittest::try_image_snapshot_options(&other, "main_window", &options) {
        Err(SnapshotError::Diff { diff, .. }) => {
            assert!(diff > 0, "a failed comparison should count failing pixels");
        }
        other => panic!("expected a pixel difference, got {other:?}"),
    }
}

/// The tolerances of `kittest.toml` stay strict enough for a moved one-pixel line or a small
/// broken icon to fail a snapshot: per-pixel threshold and number of failing pixels bounded,
/// for every system.
#[test]
fn snapshot_tolerances_are_strict() {
    // egui_kittest uses the first kittest.toml found going up from the working directory (the
    // crate root during `cargo test`): it must be the single one, at the repository root.
    let root_file =
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../kittest.toml"))
            .canonicalize()
            .expect("kittest.toml should be at the repository root");
    let used_file = std::env::current_dir()
        .expect("the working directory should be readable")
        .ancestors()
        .map(|dir| dir.join("kittest.toml"))
        .find(|file| file.exists())
        .and_then(|file| file.canonicalize().ok());
    assert_eq!(
        used_file.as_ref(),
        Some(&root_file),
        "egui_kittest would not use the kittest.toml of the repository root"
    );

    // The values egui_kittest applies, read by its own loader, which merges the [windows],
    // [mac] and [linux] sections and panics on an unknown key or section (such as [macos]).
    let threshold = OsThreshold::<f32>::default();
    let max_failed_pixels = OsThreshold::<usize>::default();
    let systems = [
        ("windows", threshold.windows, max_failed_pixels.windows),
        ("mac", threshold.macos, max_failed_pixels.macos),
        ("linux", threshold.linux, max_failed_pixels.linux),
        ("other", threshold.fallback, max_failed_pixels.fallback),
    ];
    for (system, threshold, max_failed_pixels) in systems {
        // At most the default threshold of egui_kittest, which the trial validated.
        assert!(
            threshold <= 0.6,
            "kittest.toml: threshold {threshold} for {system}, more than 0.6"
        );
        assert!(
            max_failed_pixels <= 10,
            "kittest.toml: max_failed_pixels {max_failed_pixels} for {system}, more than 10"
        );
    }
}

/// The context menu of the model editor: a right click on the class `Personne`. Its three
/// creations, the separator and « Supprimer ».
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_menu() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut harness =
        snapshot_harness().build_eframe(|_cc| OrteliaApp::new(crate::tests::model_editor()));
    harness.run();
    harness
        .get_by_role(egui::Role::Tree)
        .get_by_label("Classe : Personne")
        .click_secondary();
    harness.run();
    harness.run();
    harness.snapshot("model_editor_menu");
}

/// The model editor with its class `Personne` renamed `Individu`, applied.
fn modified_model_editor() -> AppState {
    use crate::form::tests::{editor_showing, rename_intents};
    let mut state = editor_showing(None, "Classe : Personne");
    for intent in rename_intents(&state, "Individu") {
        state.dispatch(intent);
    }
    assert!(state.is_modified());
    state
}

/// The model editor with a modified model: the asterisk before the row of the model in the
/// tree.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_modified_source() {
    let _lock = lock_app_tests();
    let state = modified_model_editor();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_modified_source");
}

/// The menu « Fichier » of the model editor with a modified model, opened: its entries, all
/// active, Enregistrer included, their shortcuts and its separators. (It covers the top of the
/// tree: the asterisk is in `model_editor_modified_source`.)
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_file_menu() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let state = modified_model_editor();
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.get_by_label("Fichier").click();
    harness.run();
    harness.run();
    harness.snapshot("model_editor_file_menu");
}

/// The choice dialog of the model editor: the editor on the metamodel, the constraint
/// `facetteMotif` of `DataType` selected, and the dialog of the path `baseType.name` of its
/// comparison open over the window: the row of `DataType`, its properties indented, the row
/// `name` under `baseType` highlighted, « Choisir » and « Annuler ».
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_chooser() {
    let _lock = lock_app_tests();
    let state = crate::chooser::tests::with_dialog(crate::chooser::tests::pattern_constraint());
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_chooser");
}

/// The model editor on its own model, `editor.model.json`, in a temporary copy of
/// `test-data`: the model edited and the base types folded, the node « Modèles importés » and, under it,
/// the metamodel imported, `Modèle (ortelia:metamodel)`, selected, its packages unfolded below
/// it; the form shows it, without a field to modify.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn model_editor_imports() {
    let _lock = lock_app_tests();
    let (_dir, state) = crate::tests::model_editor_edited(|app| {
        app["sources"][0]["file"] = serde_json::json!("editor.model.json");
    });
    // The model edited, then the base types, folded: the imported models come up.
    let state = crate::form::tests::editor_showing_in(state, Some("Modèle"), "Types de base");
    let state = crate::form::tests::editor_showing_in(
        state,
        Some("Types de base"),
        "Modèle (ortelia:metamodel)",
    );
    let mut harness = snapshot_harness().build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.run();
    harness.snapshot("model_editor_imports");
}

/// The menu of the layout in design mode, a right click on a row of the table: the actions of
/// the application, then the levels; the submenu of the split `principal` is open, and a frame
/// surrounds the table and the form.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_layout_menu() {
    use egui_kittest::kittest::Queryable as _;
    let _lock = lock_app_tests();
    let mut state = directory();
    state.dispatch(ortelia_presentation::Intent::ToggleDesign);
    // The main window alone.
    let mut harness = crate::tests::dispatcher_of(snapshot_harness(), state);
    harness.run();
    crate::tests::cell(&harness, "Dupont").click_secondary();
    harness.run();
    harness.run();
    harness.get_by_label("Split : principal").click();
    harness.run();
    harness.run();
    harness.snapshot("design_layout_menu");
}

/// Scenario "Marque capturée": in design mode, the form held by its band near the bottom of the
/// tree: the half of the tree where it would go is tinted.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_view_moved() {
    let _lock = lock_app_tests();
    let mut state = directory();
    state.dispatch(ortelia_presentation::Intent::ToggleDesign);
    // The main window alone.
    let mut harness = crate::tests::dispatcher_of(snapshot_harness(), state);
    harness.run();
    let from = crate::layout::tests::band_of(&harness, "proprietes");
    crate::tests::hold(&mut harness, from, egui::pos2(64.0, 360.0));
    harness.snapshot("design_view_moved");
}

/// Scenario "Configuration d'une vue inchangée": in design mode, the directory without source, whose
/// window has only the table, and a view added on its right, which shows what is proposed.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_view_configuration() {
    let _lock = lock_app_tests();
    let (_dir, state) = crate::view_config::tests::view_added();
    // The main window alone.
    let mut harness = crate::tests::dispatcher_of(snapshot_harness(), state);
    harness.run();
    harness.run();
    harness.snapshot("view_configuration");
}

/// Scenario "Fenêtre de design capturée" (`ui-snapshots`): the directory in design mode, the
/// window of design drawn inside the main one, with its title, its menu bar and the tree of the
/// model editor on `annuaire.model.json`.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_window() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = crate::tests::design::in_design(snapshot_harness());
    harness.run();
    harness.snapshot("design_window");
}

/// Scenario "Formulaire de table conforme" (`ui-snapshots`): the window of design with the table
/// of `Personne` selected, its columns under their headers in the form, then the detail of the
/// second one. Larger than the others, for the detail to be seen.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_table_form() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_high_design(builder);
    harness.run();
    crate::tests::design::show_column_icon(&mut harness);
    harness.snapshot("design_table_form");
}

/// The options of the table of `Personne`, in their groups.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_table_options() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_high_design(builder);
    crate::tests::design::show_table_options(&mut harness);
    harness.snapshot("design_table_options");
}

/// Scenario "Arbre conforme" (`ui-snapshots`): the elements of the form of
/// `Personne` in a tree, its buttons above, and the settings of the one selected under it.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_form_elements() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_high_design(builder);
    crate::tests::design::show_form_elements(&mut harness);
    harness.snapshot("design_form_elements");
}

/// The table of the actions, and the settings of the one selected.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_actions() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_high_design(builder);
    let state = &mut harness.state_mut().state;
    crate::tests::design::select_in_design(state, "Action : ajouter-personne");
    harness.run();
    harness.snapshot("design_actions");
}

/// Scenario "Barre éditée inchangée": the default bar written, and its first menu selected.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_menu_bar() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_high_design(builder);
    let state = &mut harness.state_mut().state;
    use egui_kittest::kittest::Queryable as _;
    crate::tests::design::select_in_design(state, "Fenêtre");
    state.dispatch(Intent::Design(Box::new(Intent::WriteMenuBar)));
    harness.run();
    crate::tests::design::design_window(&harness)
        .get_by_role(egui::accesskit::Role::Form)
        .get_by_label("Menu : menu-fichier")
        .click();
    harness.run();
    harness.event(egui::Event::PointerGone);
    harness.run();
    harness.snapshot("design_menu_bar");
}

/// Scenario "Table des présentations inchangée" (`ui-snapshots`): a box per section, and the presentations
/// in the tree.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_presentations() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_design(builder);
    crate::tests::design::select_in_design(&mut harness.state_mut().state, "Présentations");
    harness.run();
    harness.snapshot("design_presentations");
}

/// The styles, and the palette of a colour, its other colours unfolded.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_palette() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::tests::design::palette_of_a_style(builder, None);
    let others = "Autre couleur…";
    egui_kittest::kittest::Queryable::get_by_label(&harness, others).click();
    harness.run();
    harness.run();
    harness.snapshot("design_palette");
}

/// The colours of the cells of a table whose form has colour fields.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn table_colors() {
    let _lock = lock_app_tests();
    let state = crate::cell_style::tests::table_of_colors();
    let builder = snapshot_harness().with_size([900.0, 300.0]);
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("table_colors");
}

/// Large rows of the persons, long texts on two lines aligned in the three ways, beside icons and
/// check boxes, a style and the selection.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn table_large_rows() {
    let _lock = lock_app_tests();
    let state = crate::cell_style::tests::table_of_long_texts();
    let builder = snapshot_harness().with_theme(egui::Theme::Light);
    let mut harness =
        (builder.with_size([900.0, 460.0])).build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.snapshot("table_large_rows");
}

/// Scenario "Trait dans un groupe": the element held is dimmed, and the line of its place starts at
/// the indent of the fields of the group.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_form_drag() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::in_high_design(builder);
    crate::tests::design::hold_form_element(&mut harness);
    harness.snapshot("design_form_drag");
}

/// Scenario "Boîte de création conforme": the dialog « Nouveau texte » over the form of an
/// action, with the button that opened it. Larger than the others, for the button to be seen.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_new_text() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::tests::design::in_design(builder);
    crate::tests::design::show_new_text(&mut harness);
    harness.event(egui::Event::Text("action-essai".to_owned()));
    harness.run();
    without_cursor(&mut harness);
    harness.snapshot("design_new_text");
}

/// Scenario "Formulaire des libellés conforme": the languages, the filter, and the labels with a
/// column per language. Larger than the others: the columns do not fit in their width.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_labels() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::tests::design::in_design(builder);
    crate::tests::design::show_labels(&mut harness);
    crate::tests::design::select_line(&mut harness, 2);
    harness.run();
    harness.snapshot("design_labels");
}

/// Scenario "Table des icônes conforme": one node for the icons, and their table, with the image
/// of each before its identifier and its file; the one selected is not that which has the focus.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_icons() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let ids = [
        ("building-factory", "#d9822b"),
        ("satellite", "#b07fd0"),
        ("warning", "#e0b020"),
        ("checkmark-circle", "#3a9d5d"),
    ];
    let (_dir, mut harness) = crate::tests::design::icons_shown(builder, &ids);
    crate::tests::design::select_line(&mut harness, 3);
    harness.run();
    harness.snapshot("design_icons");
}

/// Scenario "Nœud des unités conforme" (`ui-snapshots`): a quantity of the application with its
/// units under it, and the units shown at first in another tab.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_units() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 900.0]);
    let (_dir, mut harness) = crate::tests::design::units_shown(builder);
    harness.snapshot("design_units");
}

/// Scenario "Boîte de synchronisation conforme" (`ui-snapshots`): the three groups of gaps.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_sync_labels() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::tests::design::label_sync_open(builder);
    harness.snapshot("design_sync_labels");
}

/// Scenario "Boîte de création d'un modèle conforme" (`ui-snapshots`): its lines scrolled down to
/// what the model leaves out.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_import_model() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::tests::design::incomplete_import_open(builder);
    harness.hover_at(egui::pos2(560.0, 400.0));
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Page,
        delta: egui::vec2(0.0, -10.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(30);
    harness.snapshot("design_import_model");
}

/// Scenario "Boîte d'images conforme" (`ui-snapshots`): the icons of the directory, one that
/// nothing declares, and a file that is not an image; that of `Personne` selected.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_image_chooser() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::image_chooser::tests::icons_open(builder);
    without_cursor(&mut harness);
    harness.snapshot("design_image_chooser");
}

/// Scenario "Bibliothèque conforme" (`ui-snapshots`): the tab of the library of the same dialog,
/// its icons white on an orange disc, one of them selected.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn design_icon_library() {
    let _lock = lock_app_tests();
    let builder = snapshot_harness().with_size([1120.0, 640.0]);
    let (_dir, mut harness) = crate::image_chooser::tests::icons_open(builder);
    for intent in [
        ImageChooserIntent::ShowTab(ImageTab::Library),
        ImageChooserIntent::Library(LibraryIntent::Color(Color([0xd9, 0x69, 0x1e]))),
        ImageChooserIntent::Library(LibraryIntent::Background(2)),
        ImageChooserIntent::Click { cell: 7 },
    ] {
        let intent = Intent::Design(Box::new(Intent::ImageChooser(intent)));
        harness.state_mut().state.dispatch(intent);
    }
    harness.run();
    without_cursor(&mut harness);
    harness.snapshot("design_icon_library");
}

/// Scenario "Capture comparée" (`ui-snapshots`): the main window of the directory whose preview
/// is not up to date, `prenom` deleted in the window of design: the text in the status bar, and
/// the dialog of its reasons. Drawn without the window of design, which would hide it here.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn preview_stale() {
    let _lock = lock_app_tests();
    let dir = crate::tests::directory_copy();
    let mut state = crate::tests::design::stale_preview(&dir);
    state.dispatch(ortelia_presentation::Intent::ShowPreview);
    let mut harness = crate::tests::recorder_of(snapshot_harness(), state);
    harness.run();
    harness.snapshot("preview_stale");
}

/// Scenario "Pile capturée" (`ui-snapshots`): the table and the form of the directory in the tabs
/// of a stack, the table shown.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn tab_stack() {
    let _lock = lock_app_tests();
    let state = crate::layout::tests::stacked();
    let mut harness = crate::tests::recorder_of(snapshot_harness(), state);
    harness.run();
    harness.snapshot("tab_stack");
}

/// The names and the situations filtered: their funnels full, the values of the second one listed.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn column_filter() {
    let _lock = lock_app_tests();
    let mut harness = crate::column_filter::tests::values_open(snapshot_harness());
    without_cursor(&mut harness);
    harness.snapshot("column_filter");
}

/// The sizes filtered: the bounds, the upper one unreadable.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "snapshots are compared on Linux only, with lavapipe"
)]
fn column_bounds() {
    let _lock = lock_app_tests();
    let mut harness = crate::column_filter::tests::bounds_open(snapshot_harness());
    without_cursor(&mut harness);
    harness.snapshot("column_bounds");
}
