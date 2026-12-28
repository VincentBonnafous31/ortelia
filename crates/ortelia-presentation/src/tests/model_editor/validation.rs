//! The problems of the model edited: marks, messages, names and identifiers.

use super::*;

/// Scenarios "Nom de classe invalide" (`validation`), "Classe au nom invalide", "Descendant
/// caché par un nœud replié" and "Erreur corrigée" (`tree-view`).
#[test]
fn class_with_an_invalid_name() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Pattern {
            pattern: "^[A-Za-z_][A-Za-z0-9_]*$".into()
        }
    );
    assert_eq!(
        problem.feature,
        Some(ortelia_model::validation::Feature::Attribute(attr(
            &state, "Class", "name"
        )))
    );
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : 2Personne"
        ]
    );
    toggle(&mut state, "Package : annuaire");
    assert_eq!(
        marked(&state),
        ["Espace de travail", "* Modèle", "Package : annuaire"]
    );
    toggle(&mut state, "Package : annuaire");
    rename(&mut state, "Classe : 2Personne", "Class", "Personne");
    assert_eq!(marked(&state), Vec::<String>::new());
    assert_eq!(problems(&state), []);
}

/// Scenario "Nom corrigé sans appliquer" (`validation`).
#[test]
fn name_corrected_without_applying() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    let name = attr(&state, "Class", "name");
    type_and_leave(&mut state, name, "Personne");
    assert_eq!(field_problem_lines(&state, "Nom"), Vec::<String>::new());
    assert_eq!(problems(&state).len(), 1);
}

/// Scenario "Nom invalide appliqué et enregistré" (`validation`): never blocking.
#[test]
fn invalid_name_applied_and_saved() {
    let dir = test_data_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    assert_eq!(state.dialog(), None);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog(), None);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    assert!(text.contains("\"2Personne\""), "{text}");
}

/// Scenario "Nom invalide" (`model-editor`): an attribute renamed `pré nom`.
#[test]
fn attribute_with_an_invalid_name() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut prenom : String", "Feature", "pré nom");
    assert_eq!(problems(&state).len(), 1);
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    let banner = form(&state, FORM).problems().expect("problems");
    assert_eq!(banner.count, 1);
    assert_eq!(
        form(&state, FORM).banner().expect("banner").marked,
        Some(Severity::Error)
    );
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne",
            "Attribut pré nom : String"
        ]
    );
}

/// Scenarios "Référence obligatoire vide" (`validation`) and "Référence obligatoire vidée par
/// une suppression" (`model-editor`).
#[test]
fn required_reference_emptied_by_a_deletion() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Clear));
    state.prepare();
    assert!(state.validation_count().is_some());
    unfold(&mut state, "Classe : Annuaire");
    let reference = labels(&state)
        .into_iter()
        .find(|l| l.starts_with("Référence personnes"))
        .expect("reference personnes");
    select(&mut state, &reference);
    let problems = form(&state, FORM)
        .link_problems(link_cell(&state, "Type"))
        .expect("problems");
    assert_eq!(problems.lines, ["valeur obligatoire absente"]);
}

/// Scenario "Identifiants gardés à la suppression" (`validation`), and the field of the
/// reference not resolved.
#[test]
fn identifiers_kept_at_the_deletion() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Unresolved {
            target: "Class".into(),
            identifier: "Personne".into()
        }
    );
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let cell = link_cell(&state, "Type");
    let lines = form(&state, FORM)
        .link_problems(cell)
        .expect("problems")
        .lines;
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Personne"), "{lines:?}");
    // Another target chosen in the copy: the problem of the document no longer counts.
    choose(&mut state, "Type", "Classe : Annuaire");
    assert_eq!(
        form(&state, FORM).link_problems(link_cell(&state, "Type")),
        None
    );
}

/// Scenario "Classe créée sans nom" (`model-editor`).
#[test]
fn class_created_without_a_name() {
    let mut state = open_editor();
    select(&mut state, "Package : annuaire");
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "nouvelle-classe".into(),
    });
    state.prepare();
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Required { lower_bound: 1 }
    );
    assert_eq!(
        problem.feature,
        Some(ortelia_model::validation::Feature::Attribute(attr(
            &state, "Class", "name"
        )))
    );
}

/// A duplicate identifier is reported on the field while the copy keeps the name, and no longer
/// once the copy changes it, until Apply tells.
#[test]
fn duplicate_name_changed_in_the_copy() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Annuaire", "Class", "Personne");
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    let name = attr(&state, "Class", "name");
    type_and_leave(&mut state, name, "Annuaire");
    assert_eq!(field_problem_lines(&state, "Nom"), Vec::<String>::new());
    // Each of the two classes: the duplicate identifier.
    assert_eq!(problems(&state).len(), 2);
}
