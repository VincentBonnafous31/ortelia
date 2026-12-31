//! Tests of the check of the configuration edited, of its problems and of its saving
//! (specification `configuration-editor`), in the window of design of a copy of the directory.

use std::fs;

use ortelia_service::test_apps::copy_directory;
use tempfile::TempDir;

use super::*;
use crate::form::{FormCell, FormIntent};
use crate::state::DialogKind;
use crate::table::TableIntent;
use crate::test_support::{cell_labelled, cells_of, form, show_tab};
use crate::tests::config_paths::holder;
use crate::tests::content::{content_cell, rows, type_in_row};
use crate::tests::design_config::{
    APPLICATION, BEHAVIOR, PERSON, TABLE, editor, element_problems, show_element, show_presentation,
};
use crate::tests::icon_editor::remove_icon;
use crate::tests::label_editor::{
    add_label, editor_with as label_editor_with, label_columns, label_rows, type_label,
};
use crate::tests::links::confirm;
use crate::tests::model_editor::{
    FORM, ask_deletion, attr, create_in, form_intent, problems, rename, select, type_and_leave,
    unfold,
};
use crate::{AppState, Intent, LinkFate};

/// The names of the class and of the property of each problem, and its severity.
fn summary(state: &AppState) -> Vec<(String, String, Severity)> {
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    (problems(state).iter())
        .map(|problem| {
            let feature = match problem.feature {
                Some(Feature::Attribute(attr)) => model.attribute(attr).name(),
                Some(Feature::Reference(reference)) => model.reference(reference).name(),
                None => "",
            };
            let class = model.class(store.class_of(problem.object)).name();
            (class.to_owned(), feature.to_owned(), problem.severity)
        })
        .collect()
}

fn error(class: &str, feature: &str) -> (String, String, Severity) {
    (class.to_owned(), feature.to_owned(), Severity::Error)
}

/// The information about a label without text in some language.
fn to_translate(class: &str) -> (String, String, Severity) {
    (class.to_owned(), "texts".to_owned(), Severity::Info)
}

fn apply(state: &mut AppState) {
    form_intent(state, FormIntent::Apply);
}

/// Types `path` in the column `index` of the table of `Personne`, without applying.
fn type_column(state: &mut AppState, index: usize, path: &str) {
    show_presentation(state, PERSON, TABLE);
    let row = rows(state)[index].clone();
    type_in_row(state, &row, "Chemin", path);
}

/// The window of design whose third column, that the sort does not cite, has an unknown path.
fn with_unknown_column() -> (TempDir, AppState) {
    let (dir, mut state) = editor();
    type_column(&mut state, 2, "inconnu");
    apply(&mut state);
    assert_eq!(summary(&state), [error("Column", "path")]);
    (dir, state)
}

fn read(dir: &TempDir, file: &str) -> String {
    fs::read_to_string(dir.path().join("annuaire").join(file)).expect("read")
}

/// The files of the application: its configuration, its model, its data.
fn files(dir: &TempDir) -> [String; 3] {
    ["app.json", "annuaire.model.json", "personnes.json"].map(|file| read(dir, file))
}

/// The application of the copy, opened again.
pub(crate) fn reopened(dir: &TempDir) -> AppState {
    let mut state = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    state.prepare();
    state
}

// --- Checked at each modification ---

/// Scenario "Chemin faux après Appliquer".
#[test]
fn wrong_path_after_apply() {
    let (_dir, mut state) = editor();
    type_column(&mut state, 4, "tailles");
    assert_eq!(summary(&state), []);
    apply(&mut state);
    assert_eq!(summary(&state), [error("Column", "path")]);
}

/// Scenario "Modèle en erreur".
#[test]
fn models_in_error() {
    let (_dir, mut state) = with_unknown_column();
    create_in(&mut state, "Classe : Personne", "nouvel-attribut");
    let required = [error("Attribute", "name"), error("Attribute", "type")];
    assert_eq!(summary(&state), required);
    let name = attr(&state, "Feature", "name");
    type_and_leave(&mut state, name, "surnom");
    crate::tests::model_editor::choose(&mut state, "Type", "Type de base : String");
    apply(&mut state);
    // The label of the attribute, created with its name, has no English text.
    assert_eq!(
        summary(&state),
        [to_translate("ElementLabel"), error("Column", "path")]
    );
}

// --- Located ---

/// Scenario "Colonne au chemin inconnu".
#[test]
fn column_of_unknown_path() {
    let (_dir, state) = with_unknown_column();
    // The form of the section, with its problems among those of the presentation.
    let shown = form(&state, FORM);
    let (own, section) = (cells_of(shown).into_iter())
        .find(|(_, cell)| matches!(cell, FormCell::Content(content) if content.is_form()))
        .expect("the table");
    let FormCell::Content(section) = section else {
        unreachable!("found above");
    };
    let slot = own.content_form(section).slot;
    let set = crate::test_support::problems_shown(shown).content_object(section, slot);
    let shown = holder(&state, "columns");
    let cell = content_cell(&state);
    let columns = shown.content_columns(&cell).expect("a table");
    for (index, row) in rows(&state).iter().take(8).enumerate() {
        // After the class of the container.
        let path = shown.table_cell(&cell, row, &columns[1]).expect("a cell");
        let crate::form::FormCell::Widget(field) = path.cell else {
            panic!("a field")
        };
        let lines = (set.table_cell(&cell, &path).field(field)).map(|p| p.lines);
        match lines {
            Some(lines) => {
                assert_eq!(index, 2);
                assert!(lines[0].contains("inconnu"), "{lines:?}");
            }
            None => assert_ne!(index, 2),
        }
    }
}

/// Scenarios "Aller à l'erreur", "Problème d'une colonne" (`form-tabs`) and "Colonne montrée par
/// sa présentation" (`form-view`).
#[test]
fn from_the_problem_to_the_form() {
    let (_dir, mut state) = with_unknown_column();
    // Another presentation, its first tab shown: the problem shows the tab of the table, and the row.
    select(&mut state, "Présentation : Annuaire");
    show_tab(&mut state, FORM, BEHAVIOR);
    state.dispatch(Intent::table(
        "problemes",
        TableIntent::ClickRow {
            row: 0,
            toggle: false,
            range: false,
        },
    ));
    state.prepare();
    let (form, cell) = (holder(&state, "columns"), content_cell(&state));
    assert_eq!(form.selected_row(&cell), Some(2));
    let tree = crate::tree::tests::tree(&state);
    let selected: Vec<String> = (0..tree.row_count())
        .filter(|&row| tree.is_selected(row))
        .map(|row| tree.label(row))
        .collect();
    assert_eq!(selected, ["Présentation : Personne"]);
}

/// Scenario "Texte que rien ne cite".
#[test]
fn text_never_cited() {
    let (_dir, mut state) = editor();
    let row = add_label(&mut state, "TextLabel");
    type_label(&mut state, row, "Libellé", "essai");
    apply(&mut state);
    let warning = ("TextLabel".into(), "key".into(), Severity::Warning);
    assert_eq!(summary(&state), [to_translate("TextLabel"), warning]);
}

/// Scenario "Attribut qui a un libellé".
#[test]
fn element_deleted_with_its_label() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Classe : Personne");
    ask_deletion(&mut state, "Attribut notes : TexteLong");
    let dialog = state.dialog().expect("dialog");
    let expected = [
        "Supprimer « Attribut notes : TexteLong » ?",
        "1 libellé sera aussi supprimé.",
    ];
    assert_eq!(dialog.lines, expected);
    // Nothing else designates it: no choice about the references.
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(buttons, ["Supprimer", "Annuler"]);
    confirm(&mut state, LinkFate::Keep);
    // The field of the form that showed it has an error of the check, by its path.
    assert_eq!(summary(&state), [error("Field", "path")]);
}

/// Scenarios "Classe qui a une présentation" and "Références vidées": that of a set stays.
#[test]
fn class_deleted_and_the_presentation_of_a_set_emptied() {
    let (_dir, mut state) = label_editor_with(|app| {
        app["presentationSets"] = serde_json::json!([ { "name": "compact", "presentations": [
            { "class": "Personne" } ] } ]);
    });
    ask_deletion(&mut state, "Classe : Personne");
    let lines = state.dialog().expect("dialog").lines.to_vec();
    let names = |text: &str| lines.iter().any(|line| line.contains(text));
    let listed = lines.iter().filter(|line| line.contains("Présentation :"));
    assert_eq!(listed.count(), 1, "{lines:?}");
    assert!(names("1 présentation sera aussi supprimée"), "{lines:?}");
    assert!(!names("Libellé :"), "{lines:?}");
    assert!(names("libellés seront aussi supprimés"), "{lines:?}");
    confirm(&mut state, LinkFate::Clear);
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let required = problems(&state).into_iter().any(|p| {
        matches!(p.kind, ProblemKind::Required { .. })
            && model.class(store.class_of(p.object)).name() == "Presentation"
    });
    assert!(required, "{:?}", summary(&state));
}

/// Scenario "Libellé créé".
#[test]
fn label_created() {
    let (_dir, mut state) = editor();
    add_label(&mut state, "ElementLabel");
    apply(&mut state);
    let expected = [
        error("ElementLabel", "element"),
        to_translate("ElementLabel"),
    ];
    assert_eq!(summary(&state), expected);
    // Said by the cell of its element.
    let columns = label_columns(&state);
    let (cell, rows) = label_rows(&state);
    let form = form(&state, FORM);
    let shown = (form.table_cell(&cell, rows.last().expect("a row"), &columns[0])).expect("a cell");
    let FormCell::Link(element) = shown.cell else {
        panic!("a reference")
    };
    let set = form.problem_set();
    assert!(set.table_cell(&cell, &shown).link(element).is_some());
}

// --- Incomplete, or of another model ---

/// Scenario "Présentation créée sans classe": the set is not checked against the model until it has
/// its name.
#[test]
fn set_without_name() {
    let (_dir, mut state) = editor();
    create_in(&mut state, APPLICATION, "nouveau-jeu");
    assert_eq!(summary(&state), [error("PresentationSet", "name")]);
}

/// Scenario "Valeur hors des bornes du format".
#[test]
fn value_out_of_the_format() {
    let (_dir, mut state) = editor();
    select(&mut state, "Fenêtre");
    let width = attr(&state, "Window", "width");
    type_and_leave(&mut state, width, "-5");
    apply(&mut state);
    assert_eq!(summary(&state), [error("Application", "")]);
    // Still said with an error that does not explain it: an icon deleted.
    remove_icon(&mut state, "personne");
    let unresolved = |p: &Problem| matches!(p.kind, ProblemKind::Unresolved { .. });
    assert!(problems(&state).iter().any(unresolved));
    let found = summary(&state);
    assert!(found.contains(&error("Application", "")), "{found:?}");
}

/// Scenario "Autre fichier".
#[test]
fn other_model_file() {
    let (_dir, mut state) = editor();
    select(&mut state, APPLICATION);
    let row = rows(&state)[0].clone();
    let label = {
        let shown = form(&state, FORM);
        let fields = &shown.row_form(row.class).expect("a row form").fields;
        fields[0].label.clone()
    };
    type_in_row(&mut state, &row, &label, "autre.model.json");
    apply(&mut state);
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", summary(&state))
    };
    assert_eq!(summary(&state)[0].1, "file");
    let ProblemKind::Configuration(message) = &problem.kind else {
        panic!("{problem:?}")
    };
    assert_eq!(message.id, "config-other-model-file");
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog, Some(DialogKind::InvalidConfiguration));
}

// --- Renamed in the models ---

/// Scenario "Classe renommée".
#[test]
fn class_renamed() {
    let (dir, mut state) = editor();
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    assert_eq!(summary(&state), []);
    assert!(
        state
            .app
            .as_ref()
            .expect("app")
            .modified
            .iter()
            .filter(|m| **m)
            .count()
            == 2
    );
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert!(!state.is_modified());
    let state = reopened(&dir);
    let table = crate::test_support::table(&state);
    assert_eq!(table.row_count(), 10);
}

/// An attribute that columns cite, deleted: each path that cites it has an error.
#[test]
fn attribute_of_a_column_deleted() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Classe : Personne");
    ask_deletion(&mut state, "Attribut prenom : String");
    confirm(&mut state, LinkFate::Keep);
    assert!(summary(&state).contains(&error("Column", "path")));
    let found: Vec<Problem> = (problems(&state).into_iter())
        .filter(|p| matches!(p.kind, ProblemKind::Configuration(_)))
        .collect();
    let store = state.app.as_ref().expect("app").context.document().store();
    let path = |p: &&Problem| match p.feature {
        Some(Feature::Attribute(attr)) => format!("{:?}", store.get(p.object, attr)),
        _ => String::new(),
    };
    assert!(found.iter().all(|p| path(&p).contains("\"prenom\"")));
}

// --- Saved ---

/// Scenario "Colonne déplacée et enregistrée".
#[test]
fn column_moved_and_saved() {
    let (dir, mut state) = editor();
    let before = files(&dir);
    let columns = |state: &AppState| -> Vec<String> {
        let table = crate::test_support::table(state);
        table
            .columns()
            .iter()
            .take(2)
            .map(|c| c.header().to_owned())
            .collect()
    };
    let titles = columns(&reopened(&dir));
    show_presentation(&mut state, PERSON, TABLE);
    let row = rows(&state)[0].clone();
    let intent = holder(&state, "columns").move_intent(&content_cell(&state), &row, false);
    state.dispatch(intent);
    apply(&mut state);
    assert_eq!(summary(&state), []);
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    let after = files(&dir);
    assert_ne!(after[0], before[0]);
    assert_eq!(after[1..], before[1..]);
    let swapped = columns(&reopened(&dir));
    assert_eq!(swapped, [titles[1].clone(), titles[0].clone()]);
}

/// Scenarios "Sortie avec une configuration modifiée", "Fermeture" and "Configuration relue à
/// l'identique".
#[test]
fn design_mode_left() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let app = copy_directory(dir.path());
    let mut state = AppState::open(&app);
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    let design = |state: &mut AppState, act: &dyn Fn(&mut AppState)| {
        act(&mut state.design.as_mut().expect("design mode").state);
    };
    let warning = |state: &AppState| -> Option<String> {
        let design = state.design().expect("design mode");
        assert_eq!(design.dialog, Some(DialogKind::UnsavedChanges));
        design.dialog().expect("dialog").warning.map(str::to_owned)
    };
    let answer = |state: &mut AppState, intent: Intent| {
        state.dispatch(Intent::Design(Box::new(intent)));
    };
    design(&mut state, &|design| {
        show_presentation(design, PERSON, TABLE);
        let row = rows(design)[1].clone();
        type_in_row(design, &row, "Largeur", "150");
        apply(design);
    });
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(warning(&state), None);
    answer(&mut state, Intent::SaveAndClose);
    assert!(state.design().is_none());
    // Entered again: the configuration saved, without change nor problem.
    state.dispatch(Intent::ToggleDesign);
    design(&mut state, &|design| {
        design.prepare();
        assert!(!design.is_modified());
        assert_eq!(summary(design), []);
        type_column(design, 2, "inconnu");
        apply(design);
    });
    // In error: said by the same dialog, and written without another question.
    state.dispatch(Intent::ToggleDesign);
    let expected = "L'application ne s'ouvrira plus avec cette configuration.";
    assert_eq!(warning(&state).as_deref(), Some(expected));
    answer(&mut state, Intent::SaveAndClose);
    assert!(state.design().is_none());
    assert!(fs::read_to_string(&app).expect("read").contains("inconnu"));
}

/// Scenarios "Enregistrer quand même", "Annuler" and "Boîte en anglais" (`ui-texts`).
#[test]
fn configuration_in_error_saved() {
    let (dir, mut state) = with_unknown_column();
    let before = files(&dir);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog, Some(DialogKind::InvalidConfiguration));
    assert_eq!(files(&dir), before);
    state.dispatch(Intent::CloseDialog);
    assert_eq!(files(&dir), before);
    assert!(state.is_modified() && state.dialog().is_none());

    state.dispatch(Intent::SetLanguage("en".into()));
    state.dispatch(Intent::Save);
    let dialog = state.dialog().expect("dialog");
    assert_eq!(dialog.title, "Configuration in error");
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(buttons, ["Save anyway", "Cancel"]);
    let anyway = dialog.buttons[0].intent.clone();
    state.dispatch(anyway);
    assert!(state.dialog().is_none() && !state.is_modified());
    let after = files(&dir);
    assert!(after[0].contains("inconnu"));
    assert_eq!(after[1..], before[1..]);
}

/// "Recharger la configuration" of a configuration in error: the dialog that writes says it.
#[test]
fn configuration_in_error_reloaded() {
    let (_dir, mut state) = with_unknown_column();
    state.dispatch(Intent::WindowAction {
        action: "recharger-configuration".into(),
    });
    assert!(matches!(
        state.dialog,
        Some(DialogKind::SaveSourceFirst { .. })
    ));
    assert!(state.dialog().expect("dialog").warning.is_some());
    state.dispatch(Intent::DiscardSourceChanges);
    state.prepare();
    assert_eq!(summary(&state), []);
    assert!(!state.is_modified());
}

/// Scenario "Libellé orphelin".
#[test]
fn orphan_label_saved() {
    let (dir, mut state) = editor();
    unfold(&mut state, "Énuméré : SituationFamiliale");
    ask_deletion(&mut state, "VEUF");
    confirm(&mut state, LinkFate::Keep);
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert!(!state.is_modified());
    assert!(!read(&dir, "annuaire.model.json").contains("VEUF"));
}

/// The problem of an element of a form frames its field, and is counted for its presentation.
#[test]
fn field_problem_of_the_object_shown() {
    let (_dir, mut state) = editor();
    show_element(&mut state, PERSON, "Champ : nom");
    let intents = {
        let (form, cell) = cell_labelled(&state, FORM, "Chemin");
        let FormCell::Widget(path) = cell else {
            panic!("{cell:?}")
        };
        [
            form.type_intent(path, "nomm".into()),
            form.commit_intent(path),
        ]
    };
    for intent in intents {
        state.dispatch(intent);
    }
    apply(&mut state);
    let lines = element_problems(&state, "Chemin");
    assert!(lines[0].contains("nomm"), "{lines:?}");
    assert_eq!(form(&state, FORM).problems().map(|p| p.count), Some(1));
    select(&mut state, "Libellés");
    assert!(form(&state, FORM).problems().is_none());
}

/// Scenario "Classe renommée, puis configuration rechargée": the model is written with it.
#[test]
fn reload_after_a_rename() {
    let (dir, mut state) = editor();
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    state.dispatch(Intent::WindowAction {
        action: "recharger-configuration".into(),
    });
    state.dispatch(Intent::SaveSourceFirst);
    state.prepare();
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    assert!(!state.is_modified());
    assert!(read(&dir, "annuaire.model.json").contains("Individu"));
    reopened(&dir);
}
