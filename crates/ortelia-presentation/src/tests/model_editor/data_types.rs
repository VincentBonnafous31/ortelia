//! The form of a data type, and its facets checked against its base type.

use super::*;

/// The labels of the cells shown of the form of the editor (see [`shown_labels`]).
fn editor_labels(state: &AppState) -> Vec<String> {
    shown_labels(&form(state, FORM))
}

const STRING_FORM: [&str; 6] = [
    "Nom",
    "Type de base",
    "[Chaîne]",
    "Motif",
    "Longueur minimale",
    "Longueur maximale",
];

const NUMBER_FORM: [&str; 7] = [
    "Nom",
    "Type de base",
    "[Nombre]",
    "Unité",
    "Coordonnée",
    "Minimum",
    "Maximum",
];

/// Scenarios "Type de donnée de base String", "Type de base changé avant Appliquer" and "Type
/// de base sans facette".
#[test]
fn form_of_a_data_type() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    assert_eq!(editor_labels(&state), STRING_FORM);
    choose(&mut state, "Type de base", "Type de base : Int");
    assert!(form(&state, FORM).modified(), "not applied");
    assert_eq!(editor_labels(&state), NUMBER_FORM);
    choose(&mut state, "Type de base", "Type de base : Float");
    assert_eq!(editor_labels(&state), NUMBER_FORM);
    choose(&mut state, "Type de base", "Type de base : Boolean");
    assert_eq!(editor_labels(&state), ["Nom", "Type de base"]);
}

/// Scenario "Facette sans objet gardée visible": a pattern keeps the group `Chaîne` shown
/// for an `Int`, with its value.
#[test]
fn facet_without_object_stays_shown() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    let pattern = attr(&state, "DataType", "pattern");
    type_and_leave(&mut state, pattern, "^[A-Z]");
    choose(&mut state, "Type de base", "Type de base : Int");
    assert_eq!(
        editor_labels(&state),
        [
            "Nom",
            "Type de base",
            "[Chaîne]",
            "Motif",
            "Longueur minimale",
            "Longueur maximale",
            "[Nombre]",
            "Unité",
            "Coordonnée",
            "Minimum",
            "Maximum"
        ]
    );
    let shown = form(&state, FORM);
    let field = shown.field(pattern).expect("pattern field");
    assert_eq!(shown.value(field), text("^[A-Z]"));
}

/// Scenario "Titres en anglais".
#[test]
fn titles_of_the_groups_in_english() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(editor_labels(&state).contains(&"[Text]".to_owned()));
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    choose(&mut state, "Type de base", "Type de base : Int");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let labels = editor_labels(&state);
    assert!(labels.contains(&"[Number]".to_owned()), "{labels:?}");
    assert!(!labels.contains(&"[Text]".to_owned()), "{labels:?}");
}

/// The editor with `TexteLong` selected.
fn data_type_selected() -> AppState {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    state
}

/// Types `text` in the facet `facet` of the data type shown, then leaves the field.
fn type_facet(state: &mut AppState, facet: &str, text: &str) {
    let attr = attr(state, "DataType", facet);
    type_and_leave(state, attr, text);
}

/// The names of the constraint problems of the document, with their severity.
fn facet_problems(state: &AppState) -> Vec<(String, Severity)> {
    constraint_problems(state)
        .into_iter()
        .map(|(_, name, severity)| (name, severity))
        .collect()
}

/// Scenarios "Motif d'un texte" and "Minimum d'un décimal" (`metamodel`): a facet admitted by
/// the base type gives no problem.
#[test]
fn facets_admitted_by_the_base_type() {
    let mut state = data_type_selected();
    type_facet(&mut state, "pattern", "^[A-Z]");
    type_facet(&mut state, "maxLength", "5");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(facet_problems(&state), []);

    let mut state = data_type_selected();
    choose(&mut state, "Type de base", "Type de base : Float");
    type_facet(&mut state, "min", "1.5");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(facet_problems(&state), []);
}

/// Scenarios "Motif d'un entier" (`metamodel` and `model-editor`): a warning on the field
/// `Motif`, in the banner and in the tree.
#[test]
fn pattern_of_an_integer() {
    let mut state = data_type_selected();
    type_facet(&mut state, "pattern", "^[A-Z]");
    choose(&mut state, "Type de base", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let data_type = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(data_type, "facetteMotif".to_owned(), Severity::Warning)]
    );
    let pattern = attr(&state, "DataType", "pattern");
    let problem = problems(&state)
        .into_iter()
        .find(|p| {
            matches!(
                p.kind,
                ortelia_model::validation::ProblemKind::Constraint { .. }
            )
        })
        .expect("facetteMotif");
    let base_type =
        ortelia_model::validation::Feature::Reference(reference(&state, "DataType", "baseType"));
    assert_eq!(
        problem.features(),
        [
            ortelia_model::validation::Feature::Attribute(pattern),
            base_type
        ]
    );
    let shown_form = form(&state, FORM);
    let field = shown_form.field(pattern).expect("Motif");
    let lines = shown_form.field_problems(field).expect("problems").lines;
    assert_eq!(lines, ["Un motif ne s'applique qu'au type de base String."]);
    let lines = shown_form
        .link_problems(link_cell(&state, "Type de base"))
        .expect("problems")
        .lines;
    assert_eq!(lines, ["Un motif ne s'applique qu'au type de base String."]);
    assert_eq!(
        shown_form.problems().expect("banner").summary,
        "⚠ 1 avertissement"
    );
    assert!(
        marked_with(&state, Severity::Warning).contains(&"Type de donnée : TexteLong".to_owned())
    );
}

/// Scenario "Minimum d'une date" (`metamodel`).
#[test]
fn bounds_of_a_date() {
    let mut state = data_type_selected();
    choose(&mut state, "Type de base", "Type de base : Int");
    type_facet(&mut state, "min", "1");
    type_facet(&mut state, "max", "9");
    choose(&mut state, "Type de base", "Type de base : Date");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        facet_problems(&state),
        [
            ("facetteMin".to_owned(), Severity::Warning),
            ("facetteMax".to_owned(), Severity::Warning)
        ]
    );
}

/// Scenario "Valeur parmi à travers une référence" (`conditions`): `facetteMin` and
/// `facetteMax` test `baseType.name` among `Int` and `Float`, through the reference to the base
/// type; a date is warned by `bounds_of_a_date`.
#[test]
fn bounds_of_numbers() {
    for base_type in ["Type de base : Int", "Type de base : Float"] {
        let mut state = data_type_selected();
        choose(&mut state, "Type de base", base_type);
        type_facet(&mut state, "min", "1");
        type_facet(&mut state, "max", "9");
        form_intent(&mut state, FormIntent::Apply);
        assert_eq!(facet_problems(&state), [], "{base_type}");
    }
}
