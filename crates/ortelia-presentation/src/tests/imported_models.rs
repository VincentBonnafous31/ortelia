//! Tests of the models imported in the editor of models (specifications `imported-models`,
//! `model-analysis`, `form-editing`, `object-chooser`, `tree-view` and `model-editor`), on a
//! copy of `test-data` in a temporary folder.

use ortelia_model::validation::ProblemKind;
use tempfile::TempDir;

use crate::chooser::tests as chooser_tests;
use crate::test_support::form;
use crate::tests::model_editor::{
    FORM, ask_deletion, attr, create_in, field, form_intent, link_cell, menu, open_editor_at,
    problems, select, test_data_copy, type_and_leave, unfold,
};
use crate::tree::tests::labels;
use crate::*;

/// The editor on a copy of `test-data` whose source `modele` reads `model`, a file of
/// `model-editor`, after `files` were written there.
fn editor_reading(model: &str, files: &[(&str, &str)]) -> (TempDir, AppState) {
    let dir = test_data_copy();
    let folder = dir.path().join("model-editor");
    for (name, text) in files {
        std::fs::write(folder.join(name), text).expect("write");
    }
    let path = folder.join("app.json");
    let app = std::fs::read_to_string(&path).expect("read");
    let app = app.replace("../annuaire/annuaire.model.json", model);
    std::fs::write(&path, app).expect("write");
    let state = open_editor_at(&path);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    (dir, state)
}

/// A model file that imports `imports` and declares, in the package `package`, the class
/// `class` with the raw JSON `features`.
fn model(imports: &[&str], package: &str, class: &str, features: &str) -> String {
    let imports: Vec<String> = (imports.iter())
        .map(|import| format!(r#"{{ "model": "{import}" }}"#))
        .collect();
    format!(
        r#"{{ "formatVersion": "0.10", "imports": [ {} ],
            "packages": [ {{ "name": "{package}",
                "classes": [ {{ "name": "{class}" {features} }} ] }} ] }}"#,
        imports.join(", ")
    )
}

/// The edited model imports `rh.model.json`, which imports `commun.model.json`; its class
/// `Edite` has a reference `r` of type `Personne`, of `rh`.
fn rh_and_commun() -> (TempDir, AppState) {
    let edited = model(
        &["rh.model.json"],
        "edite",
        "Edite",
        r#", "references": [ { "name": "r", "type": "Personne" } ]"#,
    );
    let rh = model(&["commun.model.json"], "rh", "Personne", "");
    let commun = model(&[], "commun", "Adresse", "");
    editor_reading(
        "edite.model.json",
        &[
            ("edite.model.json", &edited),
            ("rh.model.json", &rh),
            ("commun.model.json", &commun),
        ],
    )
}

/// The problems of the document of these kinds: unresolved references and errors of the
/// compilation.
fn unresolved_or_compile(state: &AppState) -> Vec<ortelia_model::validation::Problem> {
    (problems(state).into_iter())
        .filter(|problem| {
            matches!(
                problem.kind,
                ProblemKind::Unresolved { .. } | ProblemKind::Compile(_)
            )
        })
        .collect()
}

/// The texts of the entries of the list of the field `label`, opened.
fn entries(state: &AppState, label: &str) -> Vec<String> {
    let shown = form(state, FORM);
    (shown.link_candidates(link_cell(state, label)).into_iter())
        .map(|entry| entry.text)
        .collect()
}

/// Scenarios "Éditeur ouvert sur son propre modèle" (`model-editor`), "Métamodèle importé"
/// (`imported-models`) and "Fichier d'une entrée d'une source à plusieurs fichiers"
/// (`tree-view`): no reference unresolved, no error of compilation, and the imported metamodel
/// shown with the name of its file.
#[test]
fn editor_on_its_own_model() {
    let (_dir, state) = editor_reading("editor.model.json", &[]);
    assert_eq!(unresolved_or_compile(&state), []);
    let shown = labels(&state);
    let node = (shown.iter())
        .position(|label| label == "Modèles importés")
        .expect("the node of the imported models");
    assert_eq!(shown[node + 1], "Modèle (ortelia:metamodel)");
    // Unfolded on three levels, as the edited model: the packages of the model imported, folded.
    let tree = crate::tree::tests::tree(&state);
    assert!(tree.expanded(node));
    assert!(tree.expanded(node + 1));
    assert_eq!(shown[node + 2], "Package : ortelia");
    assert!(!tree.expanded(node + 2));
}

/// The model of the configuration imported in the editor: it is shown with the metamodel it
/// imports, without unresolved reference nor error of compilation.
#[test]
fn configuration_model_in_the_editor() {
    let edited = model(
        &["ortelia:app"],
        "edite",
        "Edite",
        r#", "references": [ { "name": "r", "type": "Application" } ]"#,
    );
    let (_dir, state) = editor_reading("edite.model.json", &[("edite.model.json", &edited)]);
    assert_eq!(unresolved_or_compile(&state), []);
    let shown = labels(&state);
    for imported in ["Modèle (ortelia:metamodel)", "Modèle (ortelia:app)"] {
        let count = shown.iter().filter(|label| *label == imported).count();
        assert_eq!(count, 1, "{imported}: {shown:?}");
    }
}

/// Scenarios "Import ajouté dans l'éditeur" and "Import retiré" (`imported-models`), and
/// "Classes d'un modèle importé proposées" (`form-editing`).
#[test]
fn import_added_then_removed() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    create_in(&mut state, "Modèle", "nouvel-import");
    let import = attr(&state, "Import", "model");
    type_and_leave(&mut state, import, "ortelia:metamodel");
    form_intent(&mut state, FormIntent::Apply);
    // The node, empty at the opening, stays folded: unfolded to see the model imported.
    unfold(&mut state, "Modèles importés");
    assert!(
        labels(&state)
            .iter()
            .any(|label| label == "Modèle (ortelia:metamodel)"),
        "{:?}",
        labels(&state)
    );
    // The class `Model` of the metamodel is proposed for the type of a reference.
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let proposed = entries(&state, "Type");
    assert!(
        proposed.iter().any(|e| e == "Classe : Model"),
        "{proposed:?}"
    );

    ask_deletion(&mut state, "Import : ortelia:metamodel");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    assert!(
        !labels(&state)
            .iter()
            .any(|label| label == "Modèle (ortelia:metamodel)"),
        "{:?}",
        labels(&state)
    );
}

/// Scenario "Classes d'un import d'un import écartées" (`form-editing`): the list of the type
/// of a reference of the edited model proposes the classes of `rh`, not those of `commun`; and
/// "Type d'un import d'un import" (`model-analysis`), no error for the type of an import.
#[test]
fn classes_of_an_import_of_an_import_left_out() {
    let (_dir, mut state) = rh_and_commun();
    assert_eq!(unresolved_or_compile(&state), []);
    unfold(&mut state, "Classe : Edite");
    select(&mut state, "Référence r : Personne");
    let proposed = entries(&state, "Type");
    assert!(
        proposed.iter().any(|e| e == "Classe : Edite"),
        "{proposed:?}"
    );
    assert!(
        proposed.iter().any(|e| e == "Classe : Personne"),
        "{proposed:?}"
    );
    assert!(
        !proposed.iter().any(|e| e == "Classe : Adresse"),
        "{proposed:?}"
    );
}

/// Scenario "Classe d'un modèle non importé" (`object-chooser`): in the dialog of the classes,
/// the classes of `rh` can be chosen, those of `commun` are shown without being choosable.
#[test]
fn class_of_a_model_not_imported() {
    let (_dir, mut state) = rh_and_commun();
    select(&mut state, "Classe : Edite");
    let _button = form(&state, FORM)
        .link_chooser(link_cell(&state, "Super-classe"))
        .expect("a chooser button");
    let shown = dialog_unfolded(&mut state, "Super-classe");
    let dialog = state.chooser().expect("a dialog");
    assert!(dialog.selectable(row_of(&shown, "Classe : Edite")));
    assert!(dialog.selectable(row_of(&shown, "Classe : Personne")));
    assert!(!dialog.selectable(row_of(&shown, "Classe : Adresse")));
    // The models imported, each with the name of its file, after the model edited.
    assert!(row_of(&shown, "Modèle") < row_of(&shown, "Modèle (rh.model.json)"));
    assert!(
        shown
            .iter()
            .any(|label| label == "Modèle (commun.model.json)")
    );
}

/// Opens the dialog of the field `field` of the form, then unfolds every row of it, from the
/// top: the labels of its rows.
fn dialog_unfolded(state: &mut AppState, field: &str) -> Vec<String> {
    let button = form(state, FORM)
        .link_chooser(link_cell(state, field))
        .expect("a chooser button");
    state.dispatch(form(state, FORM).chooser_intent(&button));
    state.prepare();
    let mut row = 0;
    while let Some(node) = state.chooser().expect("a dialog").node(row) {
        if node.expandable && !node.expanded {
            chooser_tests::apply_intent(state, ChooserIntent::Toggle { row });
        }
        row += 1;
    }
    let dialog = state.chooser().expect("a dialog");
    (0..dialog.row_count())
        .filter_map(|row| dialog.node(row))
        .map(|node| node.label.text().to_owned())
        .collect()
}

/// The first row of the label `label` among `labels`.
fn row_of(labels: &[String], label: &str) -> usize {
    (labels.iter())
        .position(|shown| shown == label)
        .unwrap_or_else(|| panic!("no row {label} in {labels:?}"))
}

/// Scenario "Classe importée choisie dans l'arbre" (`model-editor`): the editor on its own model;
/// in the dialog of the type of the reference `model` of `Workspace`, the model edited, then the
/// metamodel imported, whose class `Model` can be chosen.
#[test]
fn imported_class_chosen_in_the_tree() {
    let (_dir, mut state) = editor_reading("editor.model.json", &[]);
    unfold(&mut state, "Classe : Workspace");
    select(&mut state, "Référence model : Model");
    let shown = dialog_unfolded(&mut state, "Type");
    assert!(row_of(&shown, "Modèle") < row_of(&shown, "Modèle (ortelia:metamodel)"));
    let dialog = state.chooser().expect("a dialog");
    assert!(dialog.selectable(row_of(&shown, "Classe : Model")));
}

/// Scenario "Champ d'un modèle importé" (`imported-models`): the class `Model` of the metamodel
/// imported, shown: no field can be modified, and no action of creation or deletion applies.
#[test]
fn field_of_an_imported_model() {
    let (_dir, mut state) = editor_reading("editor.model.json", &[]);
    unfold(&mut state, "Package : ortelia");
    select(&mut state, "Classe : Model");
    let shown = form(&state, FORM);
    assert!(!shown.field_editable(field(&state, "Nom")));
    let entries = menu(&state, "Classe : Model");
    assert!(
        !entries
            .iter()
            .any(|e| e.contains("Supprimer") || e.contains("Nouve")),
        "{entries:?}"
    );
}
