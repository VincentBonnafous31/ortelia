//! Tests of the menu bar and of the title of the native window (specifications `ui-language`
//! and `app-launch`), with egui_kittest, without a screen.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{AppState, Intent};

use super::*;
use crate::OrteliaApp;
use crate::tests::{
    Recorder, directory, directory_with, lock_app_tests, open_failed, recorder_of, test_file,
};

/// A harness of the size of the window of the annuaire that records the intents of `state`.
fn recorder(state: AppState) -> Harness<'static, Recorder> {
    recorder_of(Harness::builder().with_size(crate::tests::WINDOW), state)
}

/// Opens `Affichage`, then its submenu `Langue`, by clicks.
fn open_language_menu<State>(harness: &mut Harness<'_, State>) {
    harness.get_by_label("Affichage").click();
    harness.run();
    harness.get_by_label("Langue").click();
    harness.run();
}

/// Scenario "Choix de l'anglais": the intent, the menu closed, then the English header.
#[test]
fn choice_of_english() {
    let mut harness = recorder(directory());
    harness.run();
    // The widths measured at the first frames: only the intents of the menu remain.
    harness.state_mut().intents.clear();
    open_language_menu(&mut harness);
    assert!(harness.query_by_label("Français").is_some());
    harness.get_by_label("English").click();
    harness.run();
    let languages: Vec<&Intent> = harness
        .state()
        .intents
        .iter()
        .filter(|i| matches!(i, Intent::SetLanguage(_)))
        .collect();
    assert_eq!(languages, [&Intent::SetLanguage("en".into())]);
    assert!(harness.query_by_label("English").is_none(), "menu closed");

    for intent in std::mem::take(&mut harness.state_mut().intents) {
        harness.state_mut().state.dispatch(intent);
    }
    harness.run();
    // In the header of the table and in the label of the form.
    assert!(harness.query_all_by_label("Last name").next().is_some());
    assert!(harness.query_by_label("View").is_some());
    assert!(harness.query_by_label("Affichage").is_none());
}

/// Scenario "Une seule langue": the submenu greyed out.
#[test]
fn single_language_greyed_out() {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    app["labels"]["languages"] = serde_json::json!([{ "code": "fr" }]);
    // The English texts go with their language.
    for label in app["labels"]["items"].as_array_mut().expect("labels") {
        let texts = label["texts"].as_array_mut().expect("texts");
        texts.retain(|text| text["lang"] == "fr");
    }
    let app = serde_json::to_string(&app).expect("JSON");
    let mut harness = recorder(directory_with(&app, &test_file("annuaire/personnes.json")));
    harness.run();
    harness.get_by_label("Affichage").click();
    harness.run();
    assert!(
        harness
            .get_by_label("Langue")
            .accesskit_node()
            .is_disabled()
    );
}

/// Scenario "Application qui ne s'ouvre pas" (menu): no menu bar.
#[test]
fn no_menu_bar_without_application() {
    let mut harness = recorder(open_failed());
    harness.run();
    assert!(harness.query_by_label("Affichage").is_none());
    assert!(harness.query_by_label("View").is_none());
}

/// The titles asked of the system in the last frame.
fn titles_asked(harness: &Harness<'_, OrteliaApp>) -> Vec<String> {
    harness
        .output()
        .viewport_output
        .values()
        .flat_map(|viewport| &viewport.commands)
        .filter_map(|command| match command {
            egui::ViewportCommand::Title(title) => Some(title.clone()),
            _ => None,
        })
        .collect()
}

/// Scenario "Changement de langue" (`app-launch`, title of the native window): asked once.
#[test]
fn title_of_the_native_window() {
    let _lock = lock_app_tests();
    let mut harness = Harness::builder()
        .with_size(crate::tests::WINDOW)
        .build_eframe(|_cc| OrteliaApp::new(directory()));
    harness.run();
    assert!(titles_asked(&harness).is_empty());
    harness
        .state_mut()
        .state
        .dispatch(Intent::SetLanguage("en".into()));
    harness.step();
    assert_eq!(titles_asked(&harness), ["Directory"]);
    harness.step();
    assert!(titles_asked(&harness).is_empty());
}

/// The tracker asks a title once per change.
#[test]
fn title_tracker() {
    let mut tracker = TitleTracker::new("Annuaire");
    assert_eq!(tracker.command("Annuaire"), None);
    assert_eq!(
        tracker.command("Directory"),
        Some(egui::ViewportCommand::Title("Directory".into()))
    );
    assert_eq!(tracker.command("Directory"), None);
}
