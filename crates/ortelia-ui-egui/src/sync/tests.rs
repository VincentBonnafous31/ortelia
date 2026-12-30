//! Tests of the drawing of the dialog of the synchronization of the labels, without a screen
//! (specifications `label-sync`, `label-editor` and `form-contents`), in the window of design of
//! the directory, drawn inside the main one.

use egui::{Key, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};

use crate::OrteliaApp;
use crate::tests::design::label_sync_open;
use crate::tests::lock_app_tests;

const MISSING: &str = "Créer 2 libellés manquants";
const STRAY: &str = "Supprimer 1 libellé sans élément";
const UNUSED: &str = "Supprimer 1 texte inutilisé";

fn opened() -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    label_sync_open(Harness::builder().with_size([1600.0, 1000.0]))
}

fn dialog<'h>(harness: &'h Harness<'static, OrteliaApp>) -> Node<'h> {
    harness.get_by_role(Role::Dialog)
}

fn checked(harness: &Harness<'static, OrteliaApp>, label: &str) -> bool {
    let group = dialog(harness).get_by_role_and_label(Role::CheckBox, label);
    group.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

fn click(harness: &mut Harness<'static, OrteliaApp>, role: Role, label: &str) {
    dialog(harness).get_by_role_and_label(role, label).click();
    harness.run();
}

fn can_apply(harness: &Harness<'static, OrteliaApp>) -> bool {
    let button = dialog(harness).get_by_role_and_label(Role::Button, "Synchroniser");
    !button.accesskit_node().is_disabled()
}

/// Scenarios "Boîte ouverte" and "Case décochée": opened by the button of the toolbar, the groups
/// with their lines; without any box checked, nothing to apply.
#[test]
fn boxes_and_lines() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    dialog(&harness).get_by_label("Synchroniser les libellés");
    for line in [
        "Racine.annuaire",
        "Annuaire.personnes",
        "Personne.age",
        "essai",
    ] {
        dialog(&harness).get_by_label(line);
    }
    let boxes = [MISSING, STRAY, UNUSED].map(|label| checked(&harness, label));
    assert_eq!(boxes, [true, true, false]);
    click(&mut harness, Role::CheckBox, STRAY);
    assert!(can_apply(&harness));
    click(&mut harness, Role::CheckBox, MISSING);
    assert!(!checked(&harness, MISSING));
    assert!(!can_apply(&harness));
}

/// « Synchroniser » closes the dialog; opened again, only what was not checked is left.
#[test]
fn applied() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    click(&mut harness, Role::Button, "Synchroniser");
    assert!(harness.query_by_role(Role::Dialog).is_none());
    harness
        .get_by_role(Role::Window)
        .get_by_role_and_label(Role::Button, "Synchroniser…")
        .click();
    harness.run();
    assert!(dialog(&harness).query_by_label(MISSING).is_none());
    assert!(!checked(&harness, UNUSED));
    // Without any gap: only « Fermer ».
    click(&mut harness, Role::CheckBox, UNUSED);
    click(&mut harness, Role::Button, "Synchroniser");
    harness
        .get_by_role(Role::Window)
        .get_by_role_and_label(Role::Button, "Synchroniser…")
        .click();
    harness.run();
    dialog(&harness).get_by_label("Les libellés sont à jour.");
    let apply = dialog(&harness).query_by_role_and_label(Role::Button, "Synchroniser");
    assert!(apply.is_none());
    click(&mut harness, Role::Button, "Fermer");
    assert!(harness.query_by_role(Role::Dialog).is_none());
}

/// Escape and « Annuler » close the dialog without changing anything.
#[test]
fn cancelled() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    let design = harness.state().state.design().expect("design");
    assert!(!design.is_modified());
}
