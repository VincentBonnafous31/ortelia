//! The rows read in the document.

use super::*;

/// Scenarios "Condition de `bornes`", "Ligne d'une comparaison", "Ligne d'une négation" and
/// "Bouts de la liste".
#[test]
fn condition_of_bornes() {
    let (_dir, state) = bornes();
    let expected = [
        ("Ou", 0),
        ("Non", 1),
        ("Valeur renseignée", 2),
        ("Comparaison", 1),
        ("Comparaison d'attributs", 1),
        ("Et", 1),
        ("Non", 2),
        ("Valeur renseignée", 3),
        ("Comparaison", 2),
    ];
    let expected: Vec<(String, usize)> = expected
        .iter()
        .map(|(c, d)| ((*c).to_owned(), *d))
        .collect();
    assert_eq!(outline(&state), expected);
    let compare = nth_row(&state, "Comparaison", 0);
    assert_eq!(
        row_values(&state, &compare),
        pairs(&[
            ("Chemin", "upperBound"),
            ("Opérateur", "="),
            ("Valeur", "-1")
        ])
    );
    let not = nth_row(&state, "Non", 0);
    assert_eq!(row_values(&state, &not), []);
    let is_set = nth_row(&state, "Valeur renseignée", 0);
    assert_eq!(
        row_values(&state, &is_set),
        pairs(&[("Chemin", "lowerBound")])
    );
    // The conditions of the `Ou`: the first cannot go up, the last cannot go down.
    let of_or: Vec<RowLine> = rows(&state)
        .into_iter()
        .filter(|row| row.depth == 1)
        .collect();
    assert_eq!(of_or.first().and_then(|row| row.moves), Some((false, true)));
    assert_eq!(of_or.last().and_then(|row| row.moves), Some((true, false)));
    // A single reference: no button that moves or removes, the empty entry.
    let or = nth_row(&state, "Ou", 0);
    assert_eq!((or.moves, or.removable, or.single), (None, false, true));
    assert!(!modified(&state));
}

/// Scenarios "Classes d'une condition" and "Classes en anglais".
#[test]
fn classes_of_a_condition() {
    let (_dir, mut state) = bornes();
    let or = nth_row(&state, "Ou", 0);
    let texts = |state: &AppState| -> Vec<String> {
        form(state, FORM)
            .content_classes(or.reference)
            .iter()
            .map(|(_, text)| text.clone())
            .collect()
    };
    assert_eq!(
        texts(&state),
        [
            "Comparaison",
            "Valeur parmi",
            "Valeur renseignée",
            "Comparaison d'attributs",
            "Instance d'une classe",
            "Unicité",
            "Cycle",
            "Et",
            "Ou",
            "Non"
        ]
    );
    assert_eq!(class_text(&state, &or), "Ou");
    run(&mut state, Intent::SetLanguage("en".into()));
    assert_eq!(
        texts(&state),
        [
            "Comparison",
            "Value among",
            "Value set",
            "Comparison of attributes",
            "Instance of a class",
            "Uniqueness",
            "Cycle",
            "And",
            "Or",
            "Not"
        ]
    );
}
