//! The tree of a model.

use super::*;

/// Scenarios "Deux premiers niveaux", "Espace de travail et types de base" and "Types de base
/// dans l'arbre" (the icons: "Genres distingués").
#[test]
fn first_levels() {
    let mut state = open_editor();
    let opened = tree(&state);
    assert_eq!(opened.label(2), "Package : annuaire");
    assert!(!opened.expanded(2));
    assert_eq!(opened.label(3), "Types de base");
    unfold(&mut state, "Package : annuaire");
    let mut expected = vec![
        "Espace de travail",
        "Modèle",
        "Package : annuaire",
        "Classe : Racine",
        "Classe : Annuaire",
        "Classe : Personne",
        "Énuméré : SituationFamiliale",
        "Type de donnée : TexteLong",
        "Types de base",
    ];
    expected.extend(BASE_TYPES);
    // The node of the imported models, empty: the model of the directory imports nothing.
    expected.push("Modèles importés");
    assert_eq!(labels(&state), expected);
    let tree = tree(&state);
    for row in 3..8 {
        assert!(!tree.expanded(row), "{}", tree.label(row));
        assert_eq!(tree.depth(row), 3);
    }
    // The base types, below their node; then the node of the imported models.
    let last = tree.row_count() - 1;
    for row in 9..last {
        assert_eq!(tree.depth(row), 2);
    }
    assert_eq!(tree.depth(last), 1);
    assert!(!tree.expandable(last));
}

/// Scenario "Attributs et références".
#[test]
fn attributes_and_references() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    unfold(&mut state, "Classe : Annuaire");
    let shown = labels(&state);
    let personne = row(&state, "Classe : Personne");
    assert_eq!(shown[personne + 1], "Attribut nom : String");
    let annuaire = row(&state, "Classe : Annuaire");
    assert_eq!(shown[annuaire + 1], "Référence personnes : Personne");
    assert_eq!(shown[annuaire + 2], "Classe : Personne");
}

/// Scenarios "Classe qui hérite", "Super-classe retirée" and "Super-classe en anglais".
#[test]
fn super_class_in_the_label_of_a_class() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    let personne = row(&state, "Classe : Personne");
    let label = |state: &AppState| tree(state).node(personne).expect("a node").label;
    let alone = [("Classe : Personne", false)];
    assert_eq!(label(&state).parts(), alone);

    choose(&mut state, "Super-classe", "Classe : Annuaire");
    form_intent(&mut state, FormIntent::Apply);
    let annuaire = ("<- Annuaire", true);
    assert_eq!(
        label(&state).parts(),
        [("Classe : Personne ", false), annuaire]
    );
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(
        label(&state).parts(),
        [("Class: Personne ", false), annuaire]
    );
    state.dispatch(Intent::SetLanguage("fr".into()));
    state.prepare();

    choose(&mut state, "Super-classe", "");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(label(&state).parts(), alone);
}

/// Scenarios "Libellés en anglais", and "Gabarit traduit" (`object-labels`).
#[test]
fn labels_in_english() {
    let mut state = open_editor();
    assert_eq!(labels(&state)[2], "Package : annuaire");
    unfold(&mut state, "Package : annuaire");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let shown = labels(&state);
    assert_eq!(shown[..3], ["Workspace", "Model", "Package: annuaire"]);
    assert!(shown.iter().any(|l| l == "Class: Personne"));
    assert!(shown.iter().any(|l| l == "Base type: String"));
    assert!(shown.iter().any(|l| l == "Base types"));
}
