//! The application being drawn: the main one, or the application of design in its own window.
//!
//! The two are drawn by the same functions, in the same egui context, whose memory is shared by
//! all its windows. Their views may have the same identifiers (`arbre`, `proprietes`) and their
//! icons the same indices: each identifier that egui keeps for a widget, and each URI of an
//! icon, is therefore made with the scope of its application. The identifiers made from the
//! `Ui` (panels, scroll areas) are told apart by the `Ui` of the window of design, which is
//! salted when it is drawn (`push_id`); those made from nothing (`Id::unique`) by this module.
//!
//! The scope is written in the temporary memory of egui before an application is drawn: the
//! functions of a widget read it from the context, without a parameter to carry everywhere.

use std::fmt::Debug;
use std::hash::Hash;

use egui::Id;

/// The application being drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum Scope {
    #[default]
    Main,
    Design,
}

impl Scope {
    /// The start of the URIs of the icons of the application.
    pub(crate) fn icon_prefix(self) -> &'static str {
        match self {
            Scope::Main => "bytes://ortelia/icon/",
            Scope::Design => "bytes://ortelia/design/icon/",
        }
    }
}

/// The key of the scope in the memory of egui.
fn key() -> Id {
    Id::unique("ortelia drawing scope")
}

/// Sets the application drawn from now on.
pub(crate) fn set(ctx: &egui::Context, scope: Scope) {
    ctx.data_mut(|data| data.insert_temp(key(), scope));
}

/// The application being drawn; the main one before any [`set`].
pub(crate) fn current(ctx: &egui::Context) -> Scope {
    ctx.data(|data| data.get_temp::<Scope>(key()))
        .unwrap_or_default()
}

/// A global identifier of the application being drawn: the same `source` gives another
/// identifier in the window of design.
pub(crate) fn id(ctx: &egui::Context, source: impl Hash + Debug) -> Id {
    match current(ctx) {
        // The identifiers of the main application do not change.
        Scope::Main => Id::unique(source),
        Scope::Design => Id::unique(("ortelia design", source)),
    }
}

#[cfg(test)]
mod tests {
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
}
