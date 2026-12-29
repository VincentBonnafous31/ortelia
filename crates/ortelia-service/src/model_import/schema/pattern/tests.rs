//! Tests of the module `pattern`.

use super::*;

#[test]
fn same_texts_accepted() {
    for (pattern, accepted, refused) in [
        ("^[A-Z]{3}$", "ABC", "AB"),
        (r"^\d+$", "12", "١٢"),
        (r"^\W$", "é", "a"),
        (r"^[^\w]$", "é", "a"),
        (r"^[\w-.]+$", "a-b.c", "a b"),
        (r"^[+-\d]+$", "+1-5", "1,5"),
        (r"^[ -\w]+$", "a-b 5", "a!b"),
        (r"^[[(]$", "[", "a"),
        (r"^[a&&b]+$", "a&b", "c"),
        (r"^\/a\-b\<$", "/a-b<", "/a-b"),
        (r"\bab\b", "éab", "xab"),
        ("^é$", "é", "e"),
        (r"^\u0041$", "A", "B"),
    ] {
        let translated = translate(pattern).unwrap_or_else(|| panic!("{pattern}"));
        let shown = translated.as_str();
        assert!(translated.accepts(accepted), "{pattern} as {shown}");
        assert!(!translated.accepts(refused), "{pattern} as {shown}");
    }
    let unchanged = translate("^[A-Z]{3}$").expect("translated");
    assert_eq!(unchanged.as_str(), "^[A-Z]{3}$");
}

#[test]
fn patterns_without_equivalent() {
    for pattern in [
        "(?=.*[0-9]).+",
        r"^(a)\1$",
        "(",
        "[]",
        "[^]",
        r"\cA",
        r"\p{L}",
        "a\\",
    ] {
        assert_eq!(translate(pattern), None, "{pattern}");
    }
}
