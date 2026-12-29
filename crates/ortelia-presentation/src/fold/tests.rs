//! Tests of the module `fold`.

use super::*;

#[test]
fn accents_are_removed() {
    assert_eq!(fold("Émile"), "emile");
    assert_eq!(fold("éric"), "eric");
    assert_eq!(fold("Pacsé(e)"), "pacse(e)");
    assert_eq!(fold("Noël Çà"), "noel ca");
    // A precomposed letter and its decomposed form fold alike.
    assert_eq!(fold("e\u{301}"), fold("\u{e9}"));
}

#[test]
fn case_is_ignored() {
    assert_eq!(fold("de La Tour"), "de la tour");
    assert_eq!(fold("DUPONT"), fold("Dupont"));
    assert_eq!(fold("ÉLÉONORE"), "eleonore");
}

/// Ligatures are letters of their own: NFD does not split them (NFKD would split `ﬁ`).
#[test]
fn ligatures_are_kept() {
    assert_eq!(fold("Œuvre"), "œuvre");
    assert_eq!(fold("Æsop"), "æsop");
    assert_eq!(fold("ﬁn"), "ﬁn");
}

#[test]
fn ascii_texts() {
    assert_eq!(fold("Marie Dupont 1985"), "marie dupont 1985");
    assert_eq!(fold(""), "");
    let mut out = String::from("a\u{1f}");
    fold_into("B", &mut out);
    assert_eq!(out, "a\u{1f}b");
}

/// Each word in a cell of the row, in any order, never across two cells.
#[test]
fn words_of_a_filter() {
    let mut row = String::new();
    push_cell("Émile de La Tour", &mut row);
    push_cell("Nantes", &mut row);
    for (filter, kept) in [
        ("nan  EMI", true),
        ("  ", true),
        ("tournantes", false),
        ("emile paris", false),
    ] {
        assert_eq!(FilterWords::new(filter).all_in(&row), kept, "{filter}");
    }
    assert!(FilterWords::new(" \t").is_empty());
}

/// The order of the folded texts is the one of the scenario "Accents et casse".
#[test]
fn folded_order() {
    let mut names = ["Émile", "de La Tour", "Dupont", "éric", "Durand"];
    names.sort_by_key(|n| fold(n));
    assert_eq!(names, ["de La Tour", "Dupont", "Durand", "Émile", "éric"]);
}
