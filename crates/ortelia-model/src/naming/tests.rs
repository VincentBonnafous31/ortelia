//! Tests of the module `naming`.

use super::*;

/// An index of the elements `names`, each the value of its position.
fn index<'a>(names: &[&'a [&'a str]]) -> NameIndex<'a, usize> {
    let mut index = NameIndex::default();
    for (value, segments) in names.iter().enumerate() {
        index.insert(segments, value);
    }
    index
}

#[test]
fn a_unique_simple_name_designates_its_element() {
    let index = index(&[&["annuaire", "Personne"], &["annuaire", "Annuaire"]]);
    assert_eq!(index.resolve("Personne"), Resolved::One(0));
    assert_eq!(index.resolve("annuaire.Personne"), Resolved::One(0));
    assert_eq!(index.resolve("Inconnu"), Resolved::None);
    // Suffixes are taken between segments only.
    assert_eq!(index.resolve("ersonne"), Resolved::None);
    assert_eq!(index.resolve("annuaire"), Resolved::None);
}

#[test]
fn a_partly_qualified_name_lifts_an_ambiguity() {
    let index = index(&[&["annuaire", "Personne"], &["societe", "rh", "Personne"]]);
    assert_eq!(index.resolve("rh.Personne"), Resolved::One(1));
    assert_eq!(index.resolve("societe.rh.Personne"), Resolved::One(1));
    assert_eq!(index.resolve("annuaire.Personne"), Resolved::One(0));
}

#[test]
fn an_exact_full_name_comes_first() {
    // The base type `String` and a data type `annuaire.String`.
    let index = index(&[&["String"], &["annuaire", "String"]]);
    assert_eq!(index.resolve("String"), Resolved::One(0));
    assert_eq!(index.resolve("annuaire.String"), Resolved::One(1));
}

#[test]
fn two_elements_of_a_same_name_make_it_ambiguous() {
    let index = index(&[&["annuaire", "Personne"], &["rh", "Personne"]]);
    assert_eq!(index.resolve("Personne"), Resolved::Ambiguous(vec![0, 1]));
    assert_eq!(index.resolve("rh.Personne"), Resolved::One(1));
    // A same full name twice: a duplicate, ambiguous by its full name.
    let duplicate = super::tests::index(&[&["a", "X"], &["a", "X"]]);
    assert!(duplicate.has_full_name("a.X"));
    assert!(!duplicate.has_full_name("X"));
    assert_eq!(duplicate.resolve("a.X"), Resolved::Ambiguous(vec![0, 1]));
}

#[test]
fn the_written_form_is_the_shortest_suffix_that_designates() {
    let alone = index(&[&["annuaire", "Personne"]]);
    assert_eq!(alone.written(&["annuaire", "Personne"], 0, 1), "Personne");
    assert!(matches!(
        alone.written(&["annuaire", "Personne"], 0, 1),
        Cow::Borrowed(_)
    ));

    let segments: [&[&str]; 3] = [
        &["annuaire", "Personne"],
        &["societe", "rh", "Personne"],
        &["autre", "rh", "Personne"],
    ];
    let homonyms = index(&segments);
    assert_eq!(homonyms.written(segments[0], 0, 1), "annuaire.Personne");
    assert_eq!(homonyms.written(segments[1], 1, 1), "societe.rh.Personne");
    assert_eq!(homonyms.written(segments[2], 2, 1), "autre.rh.Personne");

    // A duplicate keeps its full name.
    let duplicate = index(&[&["a", "X"], &["a", "X"]]);
    assert_eq!(duplicate.written(&["a", "X"], 0, 1), "a.X");
    let duplicate = index(&[&["X"], &["X"]]);
    assert_eq!(duplicate.written(&["X"], 1, 1), "X");
}

#[test]
fn a_written_form_keeps_its_minimal_number_of_segments() {
    let segments: [&[&str]; 4] = [
        &["annuaire", "Personne", "nom"],
        &["annuaire", "Personne"],
        &["Seul"],
        &["annuaire", "Personne", "prenom"],
    ];
    let alone = index(&segments);
    assert_eq!(alone.written(segments[0], 0, 2), "Personne.nom");
    assert_eq!(alone.written(segments[1], 1, 1), "Personne");
    // A name of fewer segments is written whole.
    assert_eq!(alone.written(segments[2], 2, 2), "Seul");
    // The short name still designates.
    assert_eq!(alone.resolve("nom"), Resolved::One(0));

    let segments: [&[&str]; 2] = [&["annuaire", "Personne", "nom"], &["rh", "Personne", "nom"]];
    let homonyms = index(&segments);
    assert_eq!(homonyms.written(segments[1], 1, 2), "rh.Personne.nom");
}

#[test]
fn an_identifier_with_a_dot_is_one_segment() {
    let index = index(&[&["v", "1.2"]]);
    assert_eq!(index.resolve("1.2"), Resolved::One(0));
    assert_eq!(index.resolve("2"), Resolved::None);
    assert_eq!(index.written(&["v", "1.2"], 0, 1), "1.2");
}

#[test]
fn an_owned_index_resolves_the_same() {
    let names = [String::from("rh"), String::from("Personne")];
    let owned = {
        let segments: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut index = NameIndex::default();
        index.insert(&segments, 7);
        index.into_owned()
    };
    assert_eq!(owned.resolve("Personne"), Resolved::One(7));
    assert_eq!(owned.resolve("rh.Personne"), Resolved::One(7));
}
