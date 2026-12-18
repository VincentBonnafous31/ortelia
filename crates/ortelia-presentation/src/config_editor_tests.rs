//! Tests of the configuration editor of the tests (specification `configuration-model`,
//! requirement « Éditeur de configuration d'essai »): an application built without code, which
//! edits in one tree the `app.json` of the directory, its model, the base types and the models
//! imported.

use std::path::{Path, PathBuf};

use ortelia_model::elements::Element;
use ortelia_model::metamodel::Model;
use ortelia_model::value::OwnedValue;
use ortelia_service::test_apps::{copy_config_editor, copy_config_editor_on_design};
use tempfile::TempDir;

use super::*;
use crate::model_editor_tests::{
    FORM, attr, field, form_intent, link_value, list_entries, open_editor_at, problems, select,
    type_and_leave, unfold,
};
use crate::test_support::{form, table};
use crate::tree::tests::{labels, row, select_row, tree, tree_intent};

/// The editor opened on a copy of the directory.
fn editor() -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let state = open_editor_at(&copy_config_editor(dir.path()));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    (dir, state)
}

/// The labels of the children shown of the node `label`, in their order.
fn children(state: &AppState, label: &str) -> Vec<String> {
    let shown = labels(state);
    let tree = tree(state);
    let node = (shown.iter().position(|l| l == label)).unwrap_or_else(|| panic!("no {label}"));
    (node + 1..shown.len())
        .take_while(|&row| tree.depth(row) > tree.depth(node))
        .filter(|&row| tree.depth(row) == tree.depth(node) + 1)
        .map(|row| shown[row].clone())
        .collect()
}

/// The files of the folder `dir`, those of its folders included, with their content.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let content = std::fs::read(&path).expect("read");
            found.push((path, content));
        }
    }
    found.sort();
    found
}

/// Scenario "Ouverture sur l'annuaire".
#[test]
fn opening_on_the_directory() {
    let (_dir, state) = editor();
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(problems(&state), []);
    assert_eq!(
        children(&state, "Espace de travail"),
        [
            "Application : Annuaire des personnes",
            "Modèle",
            "Types de base",
            "Modèles importés"
        ]
    );
}

/// Scenario "Contenu de l'application dans l'arbre".
#[test]
fn content_of_the_application_in_the_tree() {
    let (_dir, mut state) = editor();
    let application = "Application : Annuaire des personnes";
    let shown = children(&state, application);
    // The kinds, each one once, in their order: the labels of the elements and the texts
    // cited alternate in the file.
    let mut kinds: Vec<&str> = Vec::new();
    for label in &shown {
        let kind = label.split(" : ").next().expect("a kind");
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    assert_eq!(
        kinds,
        [
            "Langue",
            "Texte",
            "Libellé",
            "Icône",
            "Modèle de données",
            "Source",
            "Canal",
            "Action",
            "Présentation",
            "Fenêtre"
        ]
    );
    // Unfolded by the opening, on three levels.
    let presentation = "Présentation : Personne";
    assert_eq!(
        children(&state, presentation),
        ["Libellé d'objet", "Table", "Formulaire", "Icône d'objet"]
    );
    unfold(&mut state, "Table");
    assert_eq!(
        children(&state, "Table")[..3],
        [
            "Colonne : nom",
            "Colonne : prenom",
            "Colonne : date_naissance"
        ]
    );
}

/// Every class and every property of the configuration has a label of the editor, in both
/// languages: no technical name is shown.
#[test]
fn labels_of_the_configuration() {
    let (_dir, state) = editor();
    let context = &state.app.as_ref().expect("app").context;
    let model: &Model = context.document().model();
    let labels = &context.app().labels;
    let mut missing = Vec::new();
    for class in model.classes() {
        if !model.full_name(class.id()).starts_with("ortelia.app.") {
            continue;
        }
        for lang in ["fr", "en"] {
            let mut check = |name: &str, element| {
                if labels.element(lang, element, None).is_none() {
                    missing.push(format!("{lang} {}.{name}", class.name()));
                }
            };
            check("", Element::Class(class.id()));
            for attribute in class.attributes() {
                check(attribute.name(), Element::Attribute(attribute.id()));
            }
            for reference in class.references() {
                check(reference.name(), Element::Reference(reference.id()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

/// Scenario "Colonne modifiée et enregistrée".
#[test]
fn column_modified_and_saved() {
    let (dir, mut state) = editor();
    let before = files(dir.path());
    unfold(&mut state, "Table");
    select(&mut state, "Colonne : nom");
    let width = attr(&state, "Column", "width");
    type_and_leave(&mut state, width, "222");
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none());

    let app = dir.path().join("annuaire/app.json");
    let after = files(dir.path());
    let changed: Vec<&PathBuf> = (before.iter().zip(&after))
        .filter(|(before, after)| before != after)
        .map(|(_, (path, _))| path)
        .collect();
    assert_eq!(before.len(), after.len());
    assert_eq!(changed, [&app]);

    let mut directory = AppState::open(&app);
    directory.prepare();
    assert!(directory.open_errors().is_empty());
    assert!(directory.warnings.is_empty());
    let columns = table(&directory).columns();
    assert_eq!(columns[0].header(), "Nom");
    assert_eq!(columns[0].width(), 222.0);
}

/// Scenario "Icône choisie dans une liste".
#[test]
fn icon_chosen_in_a_list() {
    let (_dir, mut state) = editor();
    // The first one is that of `Annuaire`: the children of `Personne` follow its node.
    let node = row(&state, "Présentation : Personne");
    let icon = (node..labels(&state).len())
        .find(|&row| labels(&state)[row] == "Icône d'objet")
        .expect("the icon of Personne");
    select_row(&mut state, icon);
    assert_eq!(link_value(&state, "Icône par défaut"), "personne");
    assert_eq!(
        list_entries(&state, "Icône par défaut"),
        ["", "Icône : annuaire", "Icône : personne"]
    );
}

/// The path of a condition of the configuration is typed: the chooser of the model editor starts
/// from the class of a constraint.
#[test]
fn path_of_a_condition_typed() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let mut state = open_editor_at(&copy_config_editor_on_design(dir.path()));
    // The nodes below the presentation of `Class`, whose labels are not unique in the tree.
    let mut node = row(&state, "Présentation : Class");
    for label in ["Icône d'objet", "Règle", "Comparer"] {
        node = (node + 1..labels(&state).len())
            .find(|&row| labels(&state)[row].starts_with(label))
            .unwrap_or_else(|| panic!("no {label}"));
        if tree(&state).expandable(node) {
            tree_intent(&mut state, TreeIntent::Toggle { row: node });
        }
    }
    assert_eq!(labels(&state)[node], "Comparer : abstract = true");
    select_row(&mut state, node);
    let shown = form(&state, FORM);
    assert!(shown.field_editable(field(&state, "Chemin")));
    let path = attr(&state, "Compare", "path");
    type_and_leave(&mut state, path, "name");
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    let app = std::fs::read_to_string(dir.path().join("design/app.json")).expect("read");
    assert!(!app.contains(r#""path": "abstract""#), "the path written");
}

/// The size of a new window is the one that Ortelia gives to a window without size.
#[test]
fn default_size_of_a_window() {
    let model = Model::load_texts("ortelia:app", &[]).expect("ortelia:app");
    let window = model.class(model.class_id("Window").expect("Window"));
    let default = |name: &str| {
        let attribute = window.attribute(name).expect(name);
        model.default_value(attribute).cloned()
    };
    let size = |value: f32| Some(OwnedValue::Int(value as i64));
    assert_eq!(default("width"), size(DEFAULT_SIZE.0));
    assert_eq!(default("height"), size(DEFAULT_SIZE.1));
}
