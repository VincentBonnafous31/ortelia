//! Tests of the band and of the configuration of a view, without a screen (specification
//! `view-configuration`, "Affichage de la configuration d'une vue").

use egui::Role;
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{
    ActionKey, ActionPlace, AppState, ArrangeIntent, DataFile, Intent, SharedWith, Side,
    TreeButton, ViewConfigIntent, ViewKind,
};
use serde_json::Value as Json;

use crate::layout::tests::{band_node, band_of};
use crate::tests::{
    Recorder, WINDOW, directory_copy, dispatcher_of, edited, lock_app_tests, recorder_of, scroll,
    take_intents,
};

/// A copy of the directory in design mode, its `app.json` changed by `edit` before.
fn in_design(edit: impl FnOnce(&mut Json)) -> (tempfile::TempDir, AppState) {
    let dir = directory_copy();
    edited(&dir, "app.json", edit);
    let mut state = AppState::open(&dir.path().join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "{:?}", state.open_errors());
    (dir, state)
}

/// The directory without source, whose window has only its table, and a view added on the right
/// of it: a new file is proposed for its data (`personnes.json` exists).
pub(crate) fn view_added() -> (tempfile::TempDir, AppState) {
    let (dir, mut state) = in_design(|app| {
        app.as_object_mut().expect("an object").remove("sources");
        let content = &mut app["window"]["content"];
        *content = content["children"][1]["children"][0].take();
        content.as_object_mut().expect("a view").remove("weight");
    });
    state.dispatch(Intent::Arrange(ArrangeIntent::AddView {
        beside: "personnes".into(),
        side: Side::Right,
    }));
    assert!(state.view_config("vue-1").is_some());
    (dir, state)
}

/// The directory in design mode, its table turned over.
fn table_turned_over() -> (tempfile::TempDir, AppState) {
    let (dir, mut state) = in_design(|_| {});
    state.dispatch(Intent::view_config("personnes", ViewConfigIntent::Flip));
    (dir, state)
}

fn drawn(state: AppState) -> Harness<'static, Recorder> {
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    take_intents(&mut harness);
    harness
}

/// The intents that `act` gives, the window drawn again after it.
fn given(
    harness: &mut Harness<'static, Recorder>,
    act: impl FnOnce(&Harness<'_, Recorder>),
) -> Vec<Intent> {
    act(harness);
    harness.run();
    take_intents(harness)
}

fn button<'a>(harness: &'a Harness<'_, Recorder>, name: &'a str) -> Node<'a> {
    // Those of the form of the directory are drawn after.
    let mut buttons = harness.query_all_by_role_and_label(Role::Button, name);
    buttons.next().unwrap_or_else(|| panic!("no button {name}"))
}

fn one(view: &str, intent: ViewConfigIntent) -> Vec<Intent> {
    vec![Intent::view_config(view, intent)]
}

/// Scenarios "Entrée et sortie du mode design" and "Vue retournée" in the interface.
#[test]
fn band_drawn() {
    let _lock = lock_app_tests();
    let (_dir, mut state) = in_design(|_| {});
    state.dispatch(Intent::ToggleDesign);
    let harness = drawn(state);
    assert_eq!(harness.query_all_by_role(Role::TitleBar).count(), 0);

    let (_dir, state) = in_design(|_| {});
    let mut harness = drawn(state);
    let bands: Vec<_> = harness.get_all_by_role(Role::TitleBar).collect();
    assert_eq!(bands.len(), 3);
    for view in ["arbre", "personnes", "proprietes"] {
        assert!(bands.iter().any(|band| band.query_by_label(view).is_some()));
    }
    drop(bands);
    let intents = given(&mut harness, |harness| {
        let band = band_node(harness, "personnes");
        band.get_by_label("Configurer la vue").click();
    });
    assert_eq!(intents, one("personnes", ViewConfigIntent::Flip));
}

/// Scenario "Genre choisi": one intent for each interaction.
#[test]
fn one_intent_for_each_interaction() {
    let _lock = lock_app_tests();
    let (_dir, state) = table_turned_over();
    let mut harness = drawn(state);
    // The kinds: nothing else of the table is drawn.
    assert!(harness.query_by_label("10 / 10").is_none());
    let intents = given(&mut harness, |h| {
        h.get_by_role_and_label(Role::RadioButton, "Arbre")
            .click_accesskit();
    });
    assert_eq!(
        intents,
        one("personnes", ViewConfigIntent::Kind(ViewKind::Tree))
    );

    let intents = given(&mut harness, |h| {
        h.get_by_role_and_label(Role::ComboBox, "Sélection").click();
    });
    assert_eq!(intents, []);
    let intents = given(&mut harness, |h| h.get_by_label("À part").click());
    let apart = ViewConfigIntent::Selection(SharedWith::Nobody);
    assert_eq!(intents, one("personnes", apart));

    let intents = given(&mut harness, |h| button(h, "Tout configurer…").click());
    assert_eq!(intents, one("personnes", ViewConfigIntent::ConfigureAll));
    let intents = given(&mut harness, |h| button(h, "Annuler").click());
    assert_eq!(intents, one("personnes", ViewConfigIntent::Cancel));
    // Nothing changed: greyed out.
    assert!(button(&harness, "Appliquer").accesskit_node().is_disabled());
}

/// Scenario "Identifiant en premier": the field is above the kinds.
#[test]
fn identifier_first() {
    let _lock = lock_app_tests();
    let (_dir, state) = table_turned_over();
    let harness = drawn(state);
    // The filter of the table is not drawn: the only field named so is that of the view.
    let field = harness.get_by_role_and_label(Role::TextInput, "Identifiant");
    let kind = harness.get_by_role_and_label(Role::RadioButton, "Table");
    assert!(field.rect().bottom() < kind.rect().top());
}

/// The file asked, then what is typed, applied by the button.
#[test]
fn file_and_identifier() {
    let _lock = lock_app_tests();
    let (_dir, state) = view_added();
    let mut harness = drawn(state);
    let intents = given(&mut harness, |h| {
        h.get_by_role_and_label(Role::RadioButton, "Fichier existant")
            .click_accesskit();
    });
    let existing = ViewConfigIntent::File(DataFile::Existing);
    assert_eq!(intents, one("vue-1", existing.clone()));
    for (field, text, intent) in [
        (
            "Fichier",
            "personnes-2.jsonx",
            ViewConfigIntent::FileName("personnes-2.jsonx".into()),
        ),
        (
            "Identifiant",
            "personnes-2x",
            ViewConfigIntent::Id("personnes-2x".into()),
        ),
    ] {
        harness
            .get_by_role_and_label(Role::TextInput, field)
            .focus();
        harness.run();
        let intents = given(&mut harness, |h| {
            h.get_by_role_and_label(Role::TextInput, field)
                .type_text("x");
        });
        assert_eq!(intents, one("vue-1", intent), "{text}");
    }
    let intents = given(&mut harness, |h| button(h, "Appliquer").click());
    assert_eq!(intents, one("vue-1", ViewConfigIntent::Apply));

    let state = &mut harness.state_mut().state;
    state.dispatch(Intent::view_config("vue-1", existing));
    harness.run();
    take_intents(&mut harness);
    assert!(harness.query_by_label("aucun fichier choisi").is_some());
    let intents = given(&mut harness, |h| button(h, "Choisir…").click());
    assert_eq!(intents, one("vue-1", ViewConfigIntent::ChooseFile));
}

/// Several characters typed, the intents dispatched after each frame; then a reason and a
/// warning are shown, and Apply is greyed out.
#[test]
fn reason_and_warning_shown() {
    let _lock = lock_app_tests();
    let (_dir, mut state) = table_turned_over();
    let tree = ViewConfigIntent::Kind(ViewKind::Tree);
    state.dispatch(Intent::view_config("personnes", tree));
    state.dispatch(Intent::view_config(
        "personnes",
        ViewConfigIntent::Id("princip".into()),
    ));
    let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    assert!(!button(&harness, "Appliquer").accesskit_node().is_disabled());
    harness
        .get_by_role_and_label(Role::TextInput, "Identifiant")
        .focus();
    harness.run();
    for letter in ["a", "l"] {
        harness
            .get_by_role_and_label(Role::TextInput, "Identifiant")
            .type_text(letter);
        harness.run();
    }
    harness.get_by_label("L'identifiant principal est déjà pris");
    harness.get_by_label("Appliquer supprimera de cette vue : bandeau d'actions, menu contextuel");
    assert!(button(&harness, "Appliquer").accesskit_node().is_disabled());
}

/// A view too small scrolls: its buttons stay, and its last setting comes with the wheel.
#[test]
fn small_view_scrolls() {
    let _lock = lock_app_tests();
    let (_dir, state) = view_added();
    let size = egui::vec2(WINDOW.x, 230.0);
    let mut harness = recorder_of(Harness::builder().with_size(size), state);
    harness.run();
    let apply = button(&harness, "Appliquer").rect();
    assert!(apply.bottom() <= size.y);
    // The last setting.
    let last = |harness: &Harness<'_, Recorder>| {
        let list = harness.query_by_role_and_label(Role::ComboBox, "Sélection");
        list.map(|list| list.rect().bottom())
    };
    assert!(last(&harness).is_none_or(|bottom| bottom > apply.top()));
    let kind = harness
        .get_by_role_and_label(Role::ComboBox, "Données")
        .rect();
    scroll(&mut harness, kind.center(), -1000.0);
    assert!(last(&harness).is_some_and(|bottom| bottom <= apply.top()));
}

/// The menu of the layout opens over the band and over the configuration.
#[test]
fn layout_menu_over_the_configuration() {
    let _lock = lock_app_tests();
    for on_the_band in [true, false] {
        let (_dir, state) = table_turned_over();
        let mut harness = drawn(state);
        let place = if on_the_band {
            band_of(&harness, "personnes")
        } else {
            harness
                .get_by_role_and_label(Role::ComboBox, "Données")
                .rect()
                .center()
        };
        for pressed in [true, false] {
            harness.event(egui::Event::PointerMoved(place));
            harness.event(egui::Event::PointerButton {
                pos: place,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        harness.run();
        harness.run();
        harness.get_by_label("Vue : personnes");
        harness.get_by_label("Fenêtre");
    }
}

/// Scenario "Configuration en anglais".
#[test]
fn configuration_in_english() {
    let _lock = lock_app_tests();
    let (_dir, mut state) = table_turned_over();
    state.dispatch(Intent::SetLanguage("en".into()));
    let harness = drawn(state);
    for kind in ["Table", "Tree", "Form", "Empty"] {
        harness.get_by_role_and_label(Role::RadioButton, kind);
    }
    for name in ["Apply", "Cancel", "Configure all…"] {
        button(&harness, name);
    }
}

/// Scenario "Case cliquée": one box for each place, and one intent.
#[test]
fn action_boxes() {
    let _lock = lock_app_tests();
    let (_dir, state) = table_turned_over();
    let mut harness = drawn(state);
    let name = "Supprimer : Menu";
    for name in ["Ajouter : Personne : Bandeau", "Supprimer : Bandeau", name] {
        let shown = harness.get_by_role_and_label(Role::CheckBox, name);
        assert_eq!(
            shown.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
    }
    let intents = given(&mut harness, |h| {
        h.get_by_role_and_label(Role::CheckBox, name)
            .click_accesskit();
    });
    let unchecked = ViewConfigIntent::Action {
        action: ActionKey::Delete,
        place: ActionPlace::Menu,
        is_checked: false,
    };
    assert_eq!(intents, one("personnes", unchecked));
}

/// Scenario "Case dessinée" of the buttons of a tree; the following of the selection, greyed out
/// for a tree on its own.
#[test]
fn boxes_of_the_buttons_of_a_tree() {
    let _lock = lock_app_tests();
    let (_dir, mut state) = in_design(|_| {});
    state.dispatch(Intent::view_config("arbre", ViewConfigIntent::Flip));
    let alone = ViewConfigIntent::Selection(SharedWith::Nobody);
    state.dispatch(Intent::view_config("arbre", alone));
    let mut harness = drawn(state);
    let follow = harness.get_by_role_and_label(Role::CheckBox, "Suivre la sélection");
    assert!(follow.accesskit_node().is_disabled());
    let intents = given(&mut harness, |h| {
        h.get_by_role_and_label(Role::CheckBox, "Tout déplier")
            .click_accesskit();
    });
    let checked = ViewConfigIntent::TreeButton {
        button: TreeButton::ExpandAll,
        is_checked: true,
    };
    assert_eq!(intents, one("arbre", checked));
}
