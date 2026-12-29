//! Tests of the module `scope`.

use super::{Scope, current, id, set};

/// The same source gives two identifiers, one per application; the main one by default.
#[test]
fn identifiers_by_application() {
    let ctx = egui::Context::default();
    assert_eq!(current(&ctx), Scope::Main);
    let main = id(&ctx, ("tree", "arbre"));
    set(&ctx, Scope::Design);
    let design = id(&ctx, ("tree", "arbre"));
    assert_ne!(main, design);
    set(&ctx, Scope::Main);
    assert_eq!(id(&ctx, ("tree", "arbre")), main);
}
