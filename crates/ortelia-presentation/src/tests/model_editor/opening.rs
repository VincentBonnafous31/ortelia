//! The opening of the editor.

use super::*;

/// Scenario "Ouverture en français".
#[test]
fn opening_in_french() {
    let state = open_editor();
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), None);
    assert_eq!(problems(&state), []);
    assert_eq!(state.language(), Some("fr"));
    assert_eq!(state.window().title, "Éditeur de modèles");
}

/// Scenario "Ouverture en anglais".
#[test]
fn opening_in_english() {
    let mut state = open_editor();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.validation_count(), None);
    assert_eq!(state.window().title, "Model editor");
}

/// Scenario "Source hors du dossier de l'application" (`app-config`).
#[test]
fn source_outside_the_folder_of_the_application() {
    let state = open_editor();
    let context = &state.app.as_ref().expect("app").context;
    let [source, ..] = context.sources() else {
        panic!("sources")
    };
    assert_eq!(source.id, "modele");
    assert_eq!(
        std::fs::canonicalize(source.location.as_deref().expect("file")).expect("file"),
        std::fs::canonicalize(test_data().join("annuaire/annuaire.model.json")).expect("file")
    );
    assert!(matches!(source.status, SourceStatus::Loaded { .. }));
}

/// Scenarios "Deux vues", "Table des problèmes en bas" and "Suivi actif à l'ouverture": the
/// split `ecran`, from top to bottom, holds the split `general` (tree, form) and the table of
/// the problems.
#[test]
fn two_views() {
    let state = open_editor();
    let views: Vec<&str> = layout(&state).views().iter().map(|v| v.id()).collect();
    assert_eq!(views, [TREE, FORM, "problemes"]);
    let ecran = crate::test_support::split(&state, "ecran");
    assert_eq!(ecran.direction(), ortelia_config::Direction::Vertical);
    assert!(matches!(state.view("problemes"), Some(ViewRef::Table(t)) if t.row_count() == 0));
    assert_eq!(crate::tree::tests::tree(&state).follow(), Some(true));
    assert!(matches!(state.view(TREE), Some(ViewRef::Tree(_))));
    assert_eq!(form(&state, FORM).object(), None);
}
