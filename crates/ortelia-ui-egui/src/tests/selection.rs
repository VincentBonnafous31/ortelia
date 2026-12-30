//! Tests of the selection in a table, without a screen (specifications `table-view` and
//! `event-broker`): the clicks and the keys turned into intents, the focus of the table, the
//! scrolling to the current row, and the master-detail of the annuaire, end to end. The
//! positions are read in the bounds of the nodes of the accessibility tree.

use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, HarnessBuilder, Node};
use ortelia_presentation::{AppState, Intent, TableIntent, ViewRef};

use crate::tests::{
    cell, directory, directory_with, filter_field, lock_app_tests, presentation_of, recorder_of,
    table_intents, test_file,
};
use crate::*;

/// A harness of size `size` that runs the application on `state`, as the executable: the
/// intents are dispatched, the presentation follows the interactions.
fn driver(state: AppState, size: egui::Vec2) -> Harness<'static, OrteliaApp> {
    let mut harness = HarnessBuilder::default()
        .with_size(size)
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness
}

/// A click on `node`, with `modifiers` held during the click, as a user does: pressed in a
/// frame of its own before the click, released after it.
fn click_holding<State>(harness: &mut Harness<'_, State>, label: &str, modifiers: Modifiers) {
    harness.event(egui::Event::ModifiersChanged(modifiers));
    harness.run();
    cell(harness, label).click();
    harness.run();
    harness.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    harness.run();
}

pub(crate) fn press<State>(harness: &mut Harness<'_, State>, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// A click on a row, as the presentation receives it.
fn click_row(row: usize, toggle: bool, range: bool) -> TableIntent {
    TableIntent::ClickRow { row, toggle, range }
}

/// The value of the text field of label `label` of the form.
pub(crate) fn form_value<State>(harness: &Harness<'_, State>, label: &str) -> String {
    harness
        .get_by_role(Role::Form)
        .get_by_role_and_label(Role::TextInput, label)
        .value()
        .unwrap_or_default()
}

/// Scenario "Clic, Ctrl+clic et Maj+clic sur des lignes": the rows of the annuaire sorted by
/// `nom` (Bernard, Dupont, Durand, Garcia, Lefebvre, Martin...). Recorded, not dispatched: the
/// rows do not move.
#[test]
fn click_ctrl_click_and_shift_click_on_rows() {
    let mut harness = recorder_of(Harness::builder(), directory());
    harness.run();
    click_holding(&mut harness, "Dupont", Modifiers::NONE);
    click_holding(&mut harness, "Martin", Modifiers::COMMAND);
    click_holding(&mut harness, "Garcia", Modifiers::SHIFT);
    assert_eq!(
        table_intents(&harness),
        [
            click_row(1, false, false),
            click_row(5, true, false),
            click_row(3, false, true),
        ]
    );
}

/// Scenario "Clic sur une personne" (`event-broker`): the cell clicked, the form shows her.
#[test]
fn click_on_a_person() {
    let _lock = lock_app_tests();
    let mut harness = driver(directory(), crate::tests::WINDOW);
    assert_eq!(form_value(&harness, "Nom"), "");
    cell(&harness, "Dupont").click();
    harness.run();
    assert_eq!(form_value(&harness, "Nom"), "Dupont");
    assert_eq!(form_value(&harness, "Prénom"), "Marie");
}

/// Scenario "Deux personnes sélectionnées" (`event-broker`).
#[test]
fn two_persons_selected() {
    let _lock = lock_app_tests();
    let mut harness = driver(directory(), crate::tests::WINDOW);
    cell(&harness, "Dupont").click();
    harness.run();
    click_holding(&mut harness, "Martin", Modifiers::COMMAND);
    assert_eq!(form_value(&harness, "Nom"), "");
}

/// Scenario "Focus après un clic".
#[test]
fn focus_after_a_click() {
    let mut harness = recorder_of(Harness::builder(), directory());
    harness.run();
    cell(&harness, "Dupont").click();
    harness.run();
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::ArrowDown);
    assert_eq!(
        table_intents(&harness),
        [
            click_row(1, false, false),
            TableIntent::SelectNext,
            TableIntent::SelectNext,
        ]
    );
}

/// Scenario "Flèches dans le filtre".
#[test]
fn arrows_in_the_filter() {
    let mut harness = recorder_of(Harness::builder(), directory());
    harness.run();
    filter_field(&harness).click();
    harness.run();
    press(&mut harness, Key::ArrowDown);
    assert!(table_intents(&harness).is_empty());
}

/// `count` persons, numbered with two digits so that the sort by `nom` keeps their order, as
/// the text of a `personnes.json`.
pub(crate) fn numbered_persons(count: usize) -> String {
    let persons: Vec<String> = (0..count)
        .map(|i| format!(r#"{{ "nom": "Nom {i:02}", "prenom": "P" }}"#))
        .collect();
    format!("[{}]", persons.join(", "))
}

/// The cells of the column `nom` drawn (labels whose text, their value, is `Nom ..`): only the
/// visible rows are drawn.
fn name_cells<'h>(harness: &'h Harness<'_, OrteliaApp>) -> Vec<Node<'h>> {
    harness
        .query_all_by_role(Role::Label)
        .filter(|node| {
            node.accesskit_node()
                .value()
                .is_some_and(|l| l.starts_with("Nom "))
        })
        .collect()
}

/// The bottom of the zone where the rows of a table are visible: the bottom of the window.
fn visible_bottom(harness: &Harness<'_, OrteliaApp>) -> f32 {
    harness.ctx.content_rect().bottom()
}

/// The size of a window where a table of 50 persons shows only its first rows.
const SMALL: egui::Vec2 = egui::vec2(800.0, 300.0);

/// Scenario "Flèche bas sous la dernière ligne visible".
#[test]
fn arrow_down_below_the_last_visible_row() {
    let state = directory_with(&test_file("annuaire/app.json"), &numbered_persons(50));
    let _lock = lock_app_tests();
    let mut harness = driver(state, SMALL);
    // The last row entirely visible.
    let bottom = visible_bottom(&harness);
    let last = name_cells(&harness)
        .into_iter()
        .filter(|cell| cell.rect().bottom() <= bottom)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .and_then(|cell| cell.accesskit_node().value())
        .expect("a visible row");
    let number: usize = last["Nom ".len()..].parse().expect("a number");
    assert!(number < 40, "only the first rows are visible: {number}");
    cell(&harness, &last).click();
    harness.run();
    for _ in 0..3 {
        press(&mut harness, Key::ArrowDown);
    }
    let selected = format!("Nom {:02}", number + 3);
    let Some(ViewRef::Table(table)) = harness.state().state.view("personnes") else {
        panic!("a table")
    };
    assert!(table.is_selected(number + 3), "{selected}");
    let cell = cell(&harness, &selected).rect();
    assert!(cell.bottom() <= bottom + 0.5, "{cell:?}, bottom {bottom}");
}

/// Two tables of 50 persons side by side, `a` sending on `c` and `b` receiving it, with the keys
/// `keys` too, in a window of size `size`, after `a` sent the fiftieth person.
fn fiftieth_person_sent(keys: serde_json::Value, size: egui::Vec2) -> Harness<'static, OrteliaApp> {
    fiftieth_person_of(keys, size, "normal")
}

/// The same, whose rows have the height `height`.
fn fiftieth_person_of(
    keys: serde_json::Value,
    size: egui::Vec2,
    height: &str,
) -> Harness<'static, OrteliaApp> {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    presentation_of(&mut app, "Personne")["table"]["rowHeight"] = height.into();
    app["channels"] = serde_json::json!([{ "id": "c" }]);
    let table = |id: &str, channels: serde_json::Value| {
        let mut widget = serde_json::json!({ "_type_": "Table", "data": "/annuaire/personnes" });
        for (key, value) in channels.as_object().expect("channels") {
            widget[key] = value.clone();
        }
        serde_json::json!({ "_type_": "View", "id": id, "widget": widget })
    };
    app["window"]["content"] = serde_json::json!({
        "_type_": "Split", "id": "principal", "direction": "horizontal", "children": [
            table("a", serde_json::json!({ "send": "c" })),
            table("b", keys),
        ]
    });
    let state = directory_with(&app.to_string(), &numbered_persons(50));
    let mut harness = driver(state, size);
    harness
        .state_mut()
        .state
        .dispatch(Intent::table("a", click_row(49, false, false)));
    // A scroll is animated: a few frames of 0.25 s.
    for _ in 0..6 {
        harness.run();
    }
    let Some(ViewRef::Table(b)) = harness.state().state.view("b") else {
        panic!("the table b")
    };
    assert!(b.is_selected(49));
    harness
}

/// Scenarios "Ligne reçue montrée" and "Suivi inactif" (`table-view`), and the button "Follow
/// selection" of the table alone that declares it.
#[test]
fn scroll_of_a_table_that_follows() {
    let _lock = lock_app_tests();
    let last_rows = |harness: &Harness<'_, OrteliaApp>| {
        (name_cells(harness).iter())
            .filter(|cell| cell.accesskit_node().value().as_deref() == Some("Nom 49"))
            .filter(|cell| cell.rect().bottom() <= visible_bottom(harness))
            .count()
    };
    let keys = |follow: bool| serde_json::json!({ "receive": ["c"], "followSelection": follow });
    let mut harness = fiftieth_person_sent(keys(true), SMALL);
    assert_eq!(last_rows(&harness), 1);
    harness
        .get_by_role_and_label(Role::Button, "Suivre la sélection")
        .click();
    harness.run();
    let Some(ViewRef::Table(b)) = harness.state().state.view("b") else {
        panic!("the table b")
    };
    assert_eq!(b.follow(), Some(false));
    let harness = fiftieth_person_sent(keys(false), SMALL);
    assert_eq!(last_rows(&harness), 0);
}

/// Scenarios "Table basse" and "Dernière ligne d'une table aux grandes lignes" (`table-view`): the
/// rows scroll in the height of the view, however low.
#[test]
fn scroll_of_a_low_table() {
    let _lock = lock_app_tests();
    let keys = serde_json::json!({ "receive": ["c"], "followSelection": true });
    for height in ["normal", "large"] {
        let harness = fiftieth_person_of(keys.clone(), egui::vec2(800.0, 170.0), height);
        let bottom = visible_bottom(&harness);
        let last = (name_cells(&harness).into_iter())
            .filter(|cell| cell.accesskit_node().value().as_deref() == Some("Nom 49"))
            .map(|cell| cell.rect())
            .find(|rect| rect.left() > 400.0)
            .expect("the row received");
        assert!(
            last.bottom() <= bottom,
            "{height}: {last:?}, bottom {bottom}"
        );
    }
}

/// Scenario "Pas de défilement" (`table-view`).
#[test]
fn no_scroll_on_reception() {
    let _lock = lock_app_tests();
    let harness = fiftieth_person_sent(serde_json::json!({ "receive": ["c"] }), SMALL);
    // The first row of each table is still drawn, and visible.
    let first: Vec<Node<'_>> = name_cells(&harness)
        .into_iter()
        .filter(|cell| cell.accesskit_node().value().as_deref() == Some("Nom 00"))
        .collect();
    assert_eq!(first.len(), 2);
    assert!(
        first
            .iter()
            .all(|cell| cell.rect().bottom() <= visible_bottom(&harness))
    );
}
