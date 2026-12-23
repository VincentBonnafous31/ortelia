//! Tests of the configuration edited in the window of design (specification
//! `configuration-editor`), on a copy of the directory or of the application of design itself.

use ortelia_model::elements::Element;
use ortelia_model::metamodel::Model;
use ortelia_model::value::OwnedValue;
use ortelia_service::test_apps::{copy_design, copy_directory};
use tempfile::TempDir;

use super::*;
use crate::model_editor_tests::{FORM, link_value, list_entries, menu, problems, select, unfold};
use crate::test_support::form;
use crate::tree::tests::{labels, row, select_row, tree};

pub(crate) const APPLICATION: &str = "Application : Annuaire des personnes";
pub(crate) const PERSON: &str = "Présentation : Personne";

/// The window of design of the application `app`.
fn design_of(app: &std::path::Path) -> AppState {
    let mut state = AppState::open(app);
    state.dispatch(Intent::ToggleDesign);
    let mut design = state.design.take().expect("design mode").state;
    assert!(
        design.open_errors().is_empty(),
        "{:?}",
        design.open_errors()
    );
    design.prepare();
    design
}

/// The window of design of a copy of the directory.
pub(crate) fn editor() -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let state = design_of(&copy_directory(dir.path()));
    (dir, state)
}

/// The window of design of a copy of the application of design.
fn editor_of_the_design() -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let state = design_of(&copy_design(dir.path()));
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

/// Selects the node `label` shown under the node `parent`.
fn select_under(state: &mut AppState, parent: &str, label: &str) {
    let from = row(state, parent);
    let shown = labels(state);
    let found = (from..shown.len()).find(|&row| shown[row] == label);
    select_row(
        state,
        found.unwrap_or_else(|| panic!("no {label} under {parent}")),
    );
}

/// Scenario "Annuaire en mode design": and the application of design on itself.
#[test]
fn opening_in_both_languages() {
    for (_dir, mut state) in [editor(), editor_of_the_design()] {
        for lang in ["fr", "en"] {
            state.dispatch(Intent::SetLanguage(lang.into()));
            state.prepare();
            assert!(state.warnings.is_empty(), "{:?}", state.warnings);
            assert_eq!(problems(&state), []);
        }
    }
}

/// Scenarios "Enfants de l'application" and "Arbre en anglais".
#[test]
fn application_in_the_tree() {
    let (_dir, mut state) = editor();
    assert_eq!(
        children(&state, "Espace de travail"),
        ["Modèle", APPLICATION, "Types de base", "Modèles importés"]
    );
    let shown = children(&state, APPLICATION);
    assert_eq!(shown[..2], ["Langue : fr", "Langue : en"]);
    let place = |label: &str| shown.iter().position(|l| l == label).expect(label);
    assert!(place(PERSON) < place("Fenêtre"));
    let after = &shown[place("Fenêtre") + 1..];
    assert_eq!(after.len(), 21);
    let label = |l: &String| l.starts_with("Libellé : ") || l.starts_with("Texte : ");
    assert!(after.iter().all(label), "{after:?}");

    // Each node has its icon.
    let tree = tree(&state);
    let bare: Vec<String> = (0..tree.row_count())
        .filter(|&row| tree.icon(row).is_none())
        .map(|row| tree.label(row))
        .collect();
    assert!(bare.is_empty(), "{bare:?}");

    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(labels(&state).contains(&"Presentation: Personne".to_owned()));
}

/// Scenarios "Table sans enfant" and "Éléments d'un formulaire".
#[test]
fn sections_in_the_tree() {
    let (_dir, mut state) = editor();
    assert_eq!(
        children(&state, PERSON),
        ["Libellé d'objet", "Table", "Formulaire", "Icône d'objet"]
    );
    assert!(!tree(&state).expandable(row(&state, "Table")));
    unfold(&mut state, "Formulaire");
    let shown = children(&state, "Formulaire");
    assert_eq!(
        shown[..2],
        ["Groupe : personne-identite", "Champ : nombre_enfants"]
    );
    unfold(&mut state, &shown[0]);
    assert_eq!(children(&state, &shown[0])[0], "Champ : nom");
}

/// The headers and the number of rows of each table of a content of the form shown.
fn tables(state: &AppState) -> Vec<(Vec<String>, usize)> {
    let form = form(state, FORM);
    (form.form().expect("a form").cells.iter())
        .filter_map(|cell| match cell {
            FormCell::Content(content) => {
                let columns = form.content_columns(content)?;
                let headers = columns.iter().map(|c| c.label.clone()).collect();
                let rows = (form.content_lines(content).iter())
                    .filter(|line| matches!(line, ContentLine::Row(_)))
                    .count();
                Some((headers, rows))
            }
            _ => None,
        })
        .collect()
}

/// Scenario "Colonnes de l'annuaire".
#[test]
fn form_of_a_table() {
    let (dir, mut state) = editor();
    select(&mut state, "Table");
    let app = std::fs::read_to_string(dir.path().join("annuaire/app.json")).expect("read");
    let file = ortelia_config::AppFile::parse(&app).expect("parse");
    let person = file.presentations.iter().find(|p| p.class == "Personne");
    let section = person.expect("Personne").table.as_ref().expect("table");
    let headers = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
    assert_eq!(
        tables(&state),
        [
            (
                headers(&["Chemin", "Largeur", "Alignement", "Format"]),
                section.columns.len()
            ),
            (headers(&["Chemin", "Ordre"]), section.sort.len())
        ]
    );
}

/// Scenario "Textes d'un libellé".
#[test]
fn texts_of_a_label() {
    let (_dir, mut state) = editor();
    select(&mut state, "Libellé : Personne.nom");
    let [(headers, rows)] = &tables(&state)[..] else {
        panic!("one table")
    };
    assert_eq!(*rows, 2);
    assert_eq!(headers[..], ["Langue", "Texte"]);
}

/// Scenario "Widget d'une vue".
#[test]
fn widget_of_a_view() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Split : general");
    unfold(&mut state, "Split : principal");
    select(&mut state, "Vue : personnes");
    let form = form(&state, FORM);
    let model = state.app.as_ref().expect("app").context.document().model();
    let cells = &form.form().expect("a form").cells;
    let content = (cells.iter())
        .find_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        })
        .expect("the widget");
    let lines = form.content_lines(content);
    let rows: Vec<(usize, &str)> = (lines.iter())
        .filter_map(|line| match line {
            ContentLine::Row(row) => Some((row.depth, model.class(row.class).name())),
            _ => None,
        })
        .collect();
    assert_eq!(rows[0], (0, "Table"));
    assert_eq!(rows[1], (1, "Item"), "{rows:?}");
}

/// Scenarios "Création dans l'application" and "Section déjà déclarée".
#[test]
fn creations_in_the_configuration() {
    let (_dir, mut state) = editor();
    select(&mut state, APPLICATION);
    let entries = menu(&state, APPLICATION);
    let has = |entries: &[String], label: &str| entries.iter().any(|l| l.trim() == label);
    for entry in [
        "Nouvelle langue",
        "Nouvelle présentation",
        "Créer un objet",
        "Supprimer des objets",
    ] {
        assert!(has(&entries, entry), "{entry}: {entries:#?}");
    }
    for entry in ["Supprimer", "Nouvelle classe", "Nouvelle fenêtre"] {
        assert!(!has(&entries, entry), "{entry}: {entries:#?}");
    }
    select(&mut state, PERSON);
    let entries = menu(&state, PERSON);
    assert!(
        has(&entries, "Nouvel arbre") && has(&entries, "Supprimer"),
        "{entries:#?}"
    );
    assert!(!has(&entries, "Nouvelle table"), "{entries:#?}");
}

/// Each concrete class of a containment shown in the tree has its action `Create`.
#[test]
fn every_node_can_be_created() {
    let (_dir, state) = editor();
    let context = &state.app.as_ref().expect("app").context;
    let file = ortelia_config::AppFile::parse(&ortelia_service::test_apps::design_text("app.json"));
    let file = file.expect("parse");
    let model: &Model = context.document().model();
    let mut missing = Vec::new();
    for presentation in &file.presentations {
        let owner = model.class_id(&presentation.class).expect("class");
        if !model.full_name(owner).starts_with("ortelia.app.") {
            continue;
        }
        for child in presentation.tree.iter().flat_map(|tree| &tree.children) {
            let reference = model
                .class(owner)
                .reference(&child.path)
                .expect("reference");
            let target = model.reference(reference).target();
            for class in model.classes() {
                if class.is_abstract() || !model.is_subclass_of(class.id(), target) {
                    continue;
                }
                let found = file.actions.iter().any(|action| match action {
                    ortelia_config::ActionDef::Create(create) => {
                        create.owner == presentation.class
                            && create.reference == child.path
                            && create
                                .class
                                .as_deref()
                                .unwrap_or(model.class(target).name())
                                == class.name()
                    }
                    _ => false,
                });
                if !found {
                    missing.push(format!(
                        "{}.{}: {}",
                        presentation.class,
                        child.path,
                        class.name()
                    ));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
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

/// Scenario "Icône choisie dans une liste" (`configuration-model`).
#[test]
fn icon_chosen_in_a_list() {
    let (_dir, mut state) = editor();
    select_under(&mut state, PERSON, "Icône d'objet");
    assert_eq!(link_value(&state, "Icône par défaut"), "personne");
    assert_eq!(
        list_entries(&state, "Icône par défaut"),
        ["", "Icône : annuaire", "Icône : personne"]
    );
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
