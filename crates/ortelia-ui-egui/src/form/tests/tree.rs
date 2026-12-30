//! Tests of the drawing of a content in a tree (widget `ContentTree`, specification
//! `content-tree`, requirement « Affichage d'un contenu en arbre »), without a screen: its nodes,
//! its buttons, the keyboard, and the settings of the node selected under it.

use egui::{Key, Role};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, Node};
use ortelia_presentation::{
    ContentCell, DropPlace, FormCell, FormIntent, FormRef, Intent, TreeAction, ViewRef,
};
use serde_json::json;

use super::content::view;
use super::row_form::items_with;
use super::{form, is_enabled, take_intents};
use crate::tests::Recorder;

/// `count` items of one part each, in a tree; the root is shown.
fn items(count: usize) -> Harness<'static, Recorder> {
    items_with(count, |app| {
        app["presentations"]["items"][0]["form"]["elements"][0]["widget"] =
            json!({ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree" } });
        let texts = |text: &str| json!([ { "lang": "fr", "text": text } ]);
        let labels = app["labels"]["items"].as_array_mut().expect("labels");
        labels.extend(
            [("i", "{name}"), ("p", "{code}")].map(
                |(key, text)| json!({ "_type_": "TextLabel", "key": key, "texts": texts(text) }),
            ),
        );
        labels.extend(["Item", "Part", "Bolt"].map(
            |class| json!({ "_type_": "ElementLabel", "element": class, "texts": texts(class) }),
        ));
        let presentations = app["presentations"]["items"].as_array_mut().expect("list");
        presentations.extend(
            [("Item", "i"), ("Part", "p")]
                .map(|(class, key)| json!({ "class": class, "label": { "text": key } })),
        );
    })
}

fn tree<'h>(harness: &'h Harness<'_, Recorder>) -> Node<'h> {
    form(harness).get_by_role(Role::Tree)
}

fn button<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> Node<'h> {
    form(harness).get_by_role_and_label(Role::Button, label)
}

/// The rectangles of the triangles named `name`, from top to bottom.
fn triangles(harness: &Harness<'_, Recorder>, name: &str) -> Vec<egui::Rect> {
    let mut found: Vec<egui::Rect> = (tree(harness).query_all_by_label(name))
        .map(|node| node.rect())
        .collect();
    found.sort_by(|a, b| a.top().total_cmp(&b.top()));
    found
}

/// The actions in the tree that the interface asked for.
fn actions(harness: &mut Harness<'_, Recorder>) -> Vec<TreeAction> {
    let intents = take_intents(harness).into_iter();
    let actions = intents.filter_map(|intent| match intent {
        Intent::Form {
            intent: FormIntent::Tree { action, .. },
            ..
        } => Some(action),
        _ => None,
    });
    actions.collect()
}

/// The form, and its first content.
pub(super) fn shown<'a>(harness: &'a Harness<'_, Recorder>) -> (FormRef<'a>, &'a ContentCell) {
    let Some(ViewRef::Form(form)) = harness.state().state.view("proprietes") else {
        panic!("no form")
    };
    let cells = &form.form().expect("a form").cells;
    let content = cells.iter().find_map(|cell| match cell {
        FormCell::Content(content) => Some(content),
        _ => None,
    });
    (form, content.expect("a content"))
}

fn selected(harness: &Harness<'_, Recorder>) -> Option<usize> {
    let (form, cell) = shown(harness);
    form.content_tree(cell).selected_row()
}

fn click(harness: &mut Harness<'_, Recorder>, label: &str) {
    tree(harness).get_by_label(label).click();
    harness.run();
}

/// Scenario "Clic sur une ligne": the selection, then the fold, whose click does not select.
#[test]
fn click_on_a_row_then_on_its_triangle() {
    let mut harness = items(2);
    form(&harness).get_by_label("Sélectionnez un élément pour voir ses propriétés");
    take_intents(&mut harness);
    click(&mut harness, "I001");
    let found = actions(&mut harness);
    assert!(
        matches!(found[..], [TreeAction::Select { reveal: false, .. }]),
        "{found:?}"
    );
    assert_eq!(selected(&harness), Some(2));
    // The settings, under the tree, without the parts.
    let bottom = tree(&harness).rect().bottom();
    let name = form(&harness).get_by_role_and_label(Role::TextInput, "name");
    assert_eq!(name.value().as_deref(), Some("I001"));
    assert!(name.rect().top() >= bottom);
    assert!(form(&harness).query_by_label("parts").is_none());

    let second = triangles(&harness, "Replier")[1];
    harness.hover_at(second.center());
    harness.run();
    harness.drag_at(second.center());
    harness.drop_at(second.center());
    harness.run();
    let found = actions(&mut harness);
    assert!(matches!(found[..], [TreeAction::Toggle(_)]), "{found:?}");
    assert!(tree(&harness).query_by_label("P001").is_none());
    assert_eq!(triangles(&harness, "Déplier").len(), 1);
}

/// The buttons above the nodes: disabled without effect, and the menu of the classes.
#[test]
fn buttons_of_a_tree() {
    let mut harness = items(2);
    for label in ["Supprimer", "Monter", "Descendre", "Entrer", "Sortir"] {
        assert!(!is_enabled(&button(&harness, label)), "{label}");
    }
    // Only one class has a place: added at once.
    button(&harness, "+ Ajouter").click();
    harness.run();
    assert!(matches!(
        actions(&mut harness).last(),
        Some(TreeAction::Add(_))
    ));
    assert_eq!(selected(&harness), Some(4));
    click(&mut harness, "P000");
    // A bolt, a part, an item: a menu.
    button(&harness, "+ Ajouter").click();
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Bolt");
    harness.get_by_role_and_label(Role::Button, "Item");
    harness.get_by_role_and_label(Role::Button, "Part").click();
    harness.run();
    assert_eq!(selected(&harness), Some(2));
    take_intents(&mut harness);
    button(&harness, "Monter").click();
    harness.run();
    assert_eq!(actions(&mut harness), [TreeAction::Move { up: true }]);
    assert_eq!(selected(&harness), Some(1));
    button(&harness, "Supprimer").click();
    harness.run();
    assert_eq!(actions(&mut harness), [TreeAction::Remove]);
}

/// The arrows, once a click gave the focus to the tree.
#[test]
fn keyboard() {
    let mut harness = items(3);
    click(&mut harness, "I000");
    harness.run();
    let mut press = |key| {
        harness.key_press(key);
        harness.run();
        selected(&harness)
    };
    assert_eq!(press(Key::ArrowDown), Some(1));
    assert_eq!(press(Key::ArrowDown), Some(2));
    assert_eq!(press(Key::ArrowLeft), Some(2));
    assert_eq!(press(Key::ArrowDown), Some(3));
    assert_eq!(press(Key::ArrowUp), Some(2));
    assert_eq!(press(Key::ArrowRight), Some(2));
    assert_eq!(press(Key::ArrowRight), Some(3));
}

/// Scenarios "Long formulaire" and "Place laissée libre": the settings of the node selected are in
/// sight under the tree, which keeps its height and its rows, and scrolls to a node that the
/// arrows reach.
#[test]
fn long_tree() {
    let mut harness = items(50);
    let view = view(&harness, Role::Label);
    let full = tree(&harness).rect();
    // The last row wholly in sight.
    let last = (0..50)
        .map(|i| format!("I{i:03}"))
        .filter(|name| {
            let row = tree(&harness).query_by_label(name).map(|row| row.rect());
            row.is_some_and(|row| full.contains_rect(row))
        })
        .last()
        .expect("a row");
    let place = tree(&harness).get_by_label(&last).rect();
    click(&mut harness, &last);
    harness.run_steps(12);
    let area = tree(&harness).rect();
    assert_eq!(area, full);
    assert_eq!(tree(&harness).get_by_label(&last).rect(), place);
    let name = form(&harness)
        .get_by_role_and_label(Role::TextInput, "name")
        .rect();
    assert!(name.top() >= area.bottom() && view.contains_rect(name));
    assert!(tree(&harness).query_by_label("I040").is_none());
    while selected(&harness).is_some_and(|row| row < 80) {
        harness.key_press(Key::ArrowDown);
        harness.run();
    }
    let row = tree(&harness).get_by_label("I040").rect();
    assert!(area.expand(1.0).contains_rect(row), "{area:?} {row:?}");
}

/// A tree without nodes has the size of any other, and its separator.
#[test]
fn empty_tree() {
    let (full, empty) = (items(50), items(0));
    assert_eq!(tree(&empty).rect(), tree(&full).rect());
    let separator =
        |harness: &Harness<'_, Recorder>| form(harness).get_by_role(Role::Splitter).rect();
    assert_eq!(separator(&empty), separator(&full));
}

/// The typing in the settings keeps the focus and the cursor when the content is copied, and
/// the node follows it.
#[test]
fn typing_in_the_settings() {
    let mut harness = items(2);
    click(&mut harness, "I000");
    form(&harness)
        .get_by_role_and_label(Role::TextInput, "name")
        .click();
    harness.run();
    harness.key_press(Key::End);
    harness.run();
    for letter in ["a", "b", "c"] {
        harness.event(egui::Event::Text(letter.into()));
        harness.run();
    }
    tree(&harness).get_by_label("I000abc");
    assert!(
        form(&harness)
            .get_by_role_and_label(Role::TextInput, "name")
            .is_focused()
    );
}

/// Presses the button on the node `label`, then moves the pointer to `to`, the button held.
fn hold(harness: &mut Harness<'_, Recorder>, label: &str, to: egui::Pos2) {
    let from = tree(harness).get_by_label(label).rect().center();
    crate::tests::hold(harness, from, to);
}

fn center(harness: &Harness<'_, Recorder>, label: &str) -> egui::Pos2 {
    tree(harness).get_by_label(label).rect().center()
}

fn cursor(harness: &Harness<'_, Recorder>) -> egui::CursorIcon {
    harness.output().platform_output.cursor_icon
}

/// Scenario "Dépôt dans un test sans écran": one intent, and no selection before it.
#[test]
fn node_dropped_with_the_mouse() {
    let mut harness = items(2);
    take_intents(&mut harness);
    let to = center(&harness, "I001");
    hold(&mut harness, "P000", to);
    assert_eq!(cursor(&harness), egui::CursorIcon::Grabbing);
    assert_eq!(actions(&mut harness), []);
    assert_eq!(selected(&harness), None);
    harness.drop_at(to);
    harness.run();
    let found = actions(&mut harness);
    assert!(
        matches!(
            found[..],
            [TreeAction::Drop {
                to: DropPlace::Into(_),
                ..
            }]
        ),
        "{found:?}"
    );
    // I000, I001, P001, P000.
    assert_eq!(selected(&harness), Some(3));
    let tops = ["I001", "P001", "P000"].map(|label| center(&harness, label).y);
    assert!(tops.is_sorted(), "{tops:?}");
    // The tree has the focus: the arrows go on from there.
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert_eq!(selected(&harness), Some(2));
}

/// Scenario "Échap", and a release out of any place.
#[test]
fn gesture_given_up() {
    let mut harness = items(2);
    take_intents(&mut harness);
    let to = center(&harness, "I001");
    hold(&mut harness, "P000", to);
    harness.key_press(Key::Escape);
    harness.run();
    assert_ne!(cursor(&harness), egui::CursorIcon::Grabbing);
    harness.drop_at(to);
    harness.run();
    assert_eq!(actions(&mut harness), []);

    // On itself: a refusal, then nothing.
    let to = center(&harness, "P000");
    hold(&mut harness, "P000", to);
    assert_eq!(cursor(&harness), egui::CursorIcon::NotAllowed);
    harness.drop_at(to);
    harness.run();
    assert_eq!(actions(&mut harness), []);
    let outside = tree(&harness).rect().right_bottom() + egui::vec2(-20.0, 30.0);
    hold(&mut harness, "P000", outside);
    assert_eq!(cursor(&harness), egui::CursorIcon::NotAllowed);
    harness.drop_at(outside);
    harness.run();
    assert_eq!(actions(&mut harness), []);
    // A click after all that selects.
    click(&mut harness, "P000");
    let found = actions(&mut harness);
    assert!(
        matches!(found[..], [TreeAction::Select { .. }]),
        "{found:?}"
    );
}

/// Scenario "Long arbre": it scrolls near its edges, keeps its height, and stops at its ends.
#[test]
fn long_tree_scrolls_under_a_node_held() {
    let mut harness = items(50);
    take_intents(&mut harness);
    let area = tree(&harness).rect();
    assert!(tree(&harness).query_by_label("I049").is_none());
    let bottom = egui::pos2(center(&harness, "P000").x, area.bottom() - 3.0);
    hold(&mut harness, "P000", bottom);
    // The row held is no longer drawn: it is still held.
    let mut steps = 0;
    while tree(&harness).query_by_label("P049").is_none() {
        harness.step();
        steps += 1;
        assert!(steps < 1000, "it does not scroll");
    }
    assert!(tree(&harness).query_by_label("P000").is_none());
    // Fails if the frames never stop at the end of the rows.
    harness.run();
    assert_eq!(tree(&harness).rect(), area);
    let to = center(&harness, "I049");
    harness.hover_at(to);
    harness.run_steps(2);
    let to = center(&harness, "I049");
    harness.drop_at(to);
    harness.run_steps(12);
    let found = actions(&mut harness);
    assert!(matches!(found[..], [TreeAction::Drop { .. }]), "{found:?}");
    assert_eq!(selected(&harness), Some(99));
}

/// Another button does not drop the node held: egui gives the gesture up.
#[test]
fn other_button_during_a_gesture() {
    let mut harness = items(2);
    take_intents(&mut harness);
    let to = center(&harness, "I001");
    hold(&mut harness, "P000", to);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
    }
    harness.drop_at(to);
    harness.run();
    assert_eq!(actions(&mut harness), []);
}

/// On a touch screen, the rows leave the drags to the scrolling.
#[test]
fn no_gesture_on_a_touch_screen() {
    let mut harness = items(2);
    for phase in [egui::TouchPhase::Start, egui::TouchPhase::End] {
        harness.event(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos: egui::Pos2::ZERO,
            force: None,
        });
        harness.run();
    }
    take_intents(&mut harness);
    let to = center(&harness, "I001");
    hold(&mut harness, "P000", to);
    harness.drop_at(to);
    harness.run();
    assert_eq!(actions(&mut harness), []);
}
