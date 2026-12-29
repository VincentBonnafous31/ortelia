//! Tests of the module `strings`.

use super::*;

#[test]
fn empty_accented_and_long_strings() {
    let mut arena = StringArena::new();
    let empty = arena.push("");
    let accented = arena.push("Brest-Guipavas, côte d’Émeraude ✓");
    let long = "é".repeat(BLOCK_SIZE); // 2 MiB of two-byte characters
    let long_ref = arena.push(&long);
    let after = arena.push("après");
    assert_eq!(arena.get(empty), "");
    assert_eq!(arena.get(accented), "Brest-Guipavas, côte d’Émeraude ✓");
    assert_eq!(arena.get(long_ref), long);
    assert_eq!(arena.get(after), "après");
}

#[test]
fn string_of_exactly_the_own_block_threshold() {
    let mut arena = StringArena::new();
    let text = "x".repeat(OWN_BLOCK);
    let r = arena.push(&text);
    assert_eq!(arena.get(r), text);
    let just_below = "y".repeat(OWN_BLOCK - 1);
    let r2 = arena.push(&just_below);
    assert_eq!(arena.get(r2), just_below);
}

#[test]
fn thousands_of_strings_over_several_blocks() {
    let mut arena = StringArena::new();
    let texts: Vec<String> = (0..20_000)
        .map(|i| format!("chaîne n° {i} {}", "z".repeat(i % 300)))
        .collect();
    let refs: Vec<StrRef> = texts.iter().map(|t| arena.push(t)).collect();
    assert!(arena.blocks.len() > 2, "{} blocks", arena.blocks.len());
    for (text, r) in texts.iter().zip(&refs) {
        assert_eq!(arena.get(*r), text);
    }
}

#[test]
fn absorbed_strings_stay_readable_and_are_not_copied() {
    let mut arena = StringArena::new();
    let mine = arena.push("avant");
    let mut other = StringArena::new();
    let short = other.push("court");
    let long = "l".repeat(OWN_BLOCK + 10);
    let long_ref = other.push(&long);
    let empty = other.push("");
    let address = other.blocks[0].as_ptr();

    let offset = arena.absorb(other);
    assert_eq!(offset, 1);
    assert_eq!(arena.get(mine), "avant");
    assert_eq!(arena.get(short.shifted(offset)), "court");
    assert_eq!(arena.get(long_ref.shifted(offset)), long);
    assert_eq!(arena.get(empty.shifted(offset)), "");
    // The bytes did not move; the block being filled is still the first one.
    assert_eq!(arena.blocks[1].as_ptr(), address);
    let after = arena.push("après");
    assert_eq!(after.block(), 0);
    assert_eq!(arena.get(after), "après");
}

#[test]
fn old_reference_stays_readable_and_blocks_never_grow() {
    let mut arena = StringArena::new();
    let first = arena.push("première");
    for i in 0..100_000 {
        arena.push(&format!("valeur {i}"));
    }
    assert_eq!(arena.get(first), "première");
    assert!(arena.blocks.iter().all(|b| b.capacity() == BLOCK_SIZE));
}
