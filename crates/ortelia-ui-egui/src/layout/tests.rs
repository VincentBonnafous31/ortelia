//! Tests of the drawing of the layout (specification `window-layout`), without a screen.
//!
//! The separator of egui_tiles has only an unnamed accessibility node (role `Unknown`): its
//! position is computed from the bounds of the table on its left (its filter field and its
//! counter), never written as a number.

use egui::Role;
use egui_kittest::kittest::{By, NodeT as _, Queryable};
use egui_kittest::{Harness, HarnessBuilder, Node};
use ortelia_presentation::{
    AppState, ArrangeIntent, ContentPlace, Intent, MainContent, Side, TableIntent,
    ViewConfigIntent, ViewRef,
};

use super::VIEW_MARGIN;
use crate::OrteliaApp;
use crate::tabs::tests::{assert_line, line_under};
use crate::tests::selection::numbered_persons;
use crate::tests::{
    Recorder, WINDOW, assert_near, cell, directory, directory_copy, directory_with, dispatcher_of,
    double_click, drag, edited, filter_field, hold, lock_app_tests, recorder_of, show,
    take_intents, test_file,
};

/// A harness with the window of the annuaire that draws `state` and records its intents. A
/// short time step: the two clicks of a double-click come within its delay.
fn layout_recorder(state: AppState) -> Harness<'static, Recorder> {
    recorder_of(
        HarnessBuilder::default()
            .with_size(WINDOW)
            .with_step_dt(1.0 / 60.0),
        state,
    )
}

/// The horizontal extent of the tile of the table whose filter field is `filter` and counter
/// `counter`: from the one to the other, with the margins of the view.
fn tile_of(filter: egui::Rect, counter: egui::Rect) -> egui::Rangef {
    let margin = f32::from(VIEW_MARGIN);
    egui::Rangef::new(filter.left() - margin, counter.right() + margin)
}

/// The horizontal extent of the tile of the only table of the window.
fn table_tile<State>(harness: &Harness<'_, State>) -> egui::Rangef {
    // The first widget on the left: the first button of the toolbar, or the filter field.
    let first = harness
        .query_by_role_and_label(Role::Button, "Ajouter une personne")
        .map_or_else(|| filter_field(harness).rect(), |button| button.rect());
    tile_of(first, harness.get_by_label("10 / 10").rect())
}

/// The middle of the separator on the right of the only table of the window: half the gap of
/// one point further than its tile.
fn separator<State>(harness: &Harness<'_, State>) -> egui::Pos2 {
    egui::pos2(table_tile(harness).max + 0.5, WINDOW.y / 2.0)
}

/// The intents of moved separators recorded, as the interface gives them.
fn split_intents(harness: &Harness<'_, Recorder>) -> Vec<Intent> {
    harness
        .state()
        .intents
        .iter()
        .filter(|intent| matches!(intent, Intent::SplitResized { .. }))
        .cloned()
        .collect()
}

/// The split of each intent of moved separator recorded, and its number of shares.
fn resized_splits(harness: &Harness<'_, Recorder>) -> Vec<(String, usize)> {
    harness
        .state()
        .intents
        .iter()
        .filter_map(|intent| match intent {
            Intent::SplitResized { split, shares } => Some((split.clone(), shares.len())),
            _ => None,
        })
        .collect()
}

/// The parts of the split `principal` of `state`.
fn principal_parts(state: &AppState) -> Vec<f32> {
    let MainContent::Layout(layout) = state.content() else {
        panic!("no application")
    };
    layout
        .split("principal")
        .expect("principal")
        .parts()
        .to_vec()
}

/// The parts of the split `principal` once the presentation has received the intents of moved
/// separators recorded: the interface gives the shares of egui_tiles, of any total, and the
/// tests do not compute the parts themselves.
fn parts_received(harness: &mut Harness<'_, Recorder>) -> Vec<f32> {
    let intents = split_intents(harness);
    let state = &mut harness.state_mut().state;
    for intent in intents {
        state.dispatch(intent);
    }
    principal_parts(state)
}

/// Scenario "Table de l'annuaire à gauche".
#[test]
fn table_of_the_directory_on_the_left() {
    let mut harness = layout_recorder(directory());
    harness.run();
    let tile = table_tile(&harness);
    // The tree takes the first fifth of the window, the table 0.65 of the rest.
    assert_near(tile.min, 200.0);
    assert_near(tile.span(), 520.0);
    // The node of the tree has no bounds: its rows have.
    let root = harness
        .get_by_role(Role::Tree)
        .get_by_label("Racine")
        .rect();
    assert!(root.right() <= tile.min, "{root:?}, {tile:?}");
}

/// The JSON of a view or a split, with the weight `weight`.
fn weighted(weight: &str, view: &str) -> String {
    view.replacen(r#""id":"#, &format!(r#""weight": {weight}, "id":"#), 1)
}

/// A view of the persons in a table, as JSON.
fn table(id: &str) -> String {
    format!(
        r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Table",
             "data": "/annuaire/personnes" }} }}"#
    )
}

/// The annuaire whose window has the content `content`, given as JSON.
fn directory_with_content(content: &str) -> AppState {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    app["window"]["content"] = serde_json::from_str(content).expect("content");
    // Without the views of the annuaire, its channel would be unused: a warning, and a status
    // bar that takes some height.
    app.as_object_mut().expect("object").remove("channels");
    directory_with(
        &serde_json::to_string(&app).expect("JSON"),
        &test_file("annuaire/personnes.json"),
    )
}

/// Scenario "Split vertical imbriqué".
#[test]
fn nested_vertical_split() {
    let content = format!(
        r#"{{ "_type_": "Split", "id": "principal", "direction": "horizontal", "children": [
              {},
              {{ "_type_": "Split", "id": "droite", "direction": "vertical",
                 "children": [ {}, {} ] }} ] }}"#,
        table("a"),
        weighted("1", &table("b")),
        weighted("3", &table("c"))
    );
    let mut harness = layout_recorder(directory_with_content(&content));
    harness.run();

    // The three tables, by their filter fields and counters, from left to right and from top
    // to bottom.
    let by_position = |a: &egui::Rect, b: &egui::Rect| {
        (a.left(), a.top())
            .partial_cmp(&(b.left(), b.top()))
            .expect("finite")
    };
    let mut filters: Vec<egui::Rect> = harness
        .get_all_by_role(Role::TextInput)
        .map(|n| n.rect())
        .collect();
    filters.sort_by(by_position);
    let mut counters: Vec<egui::Rect> = harness
        .get_all_by_label("10 / 10")
        .map(|n| n.rect())
        .collect();
    counters.sort_by(by_position);
    let [a, b, c] = [0, 1, 2].map(|i| tile_of(filters[i], counters[i]));

    // `a` on the left, `b` and `c` on the right, one above the other; the split shares its
    // width equally.
    assert_near(a.min, 0.0);
    assert_near(a.span(), WINDOW.x / 2.0);
    assert!(a.max < b.min, "{a:?} {b:?}");
    assert_near(b.min, c.min);
    assert_near(b.max, WINDOW.x);
    // The top of `b` and of `a` is that of the layout; `c` starts at a quarter of its height:
    // `b` has a quarter of it, `c` three quarters, three times more.
    let [top_a, top_b, top_c] = [0, 1, 2].map(|i| filters[i].top());
    assert_near(top_a, top_b);
    // The tiles start under the menu bar, a margin above the filter of `a`.
    let content_height = WINDOW.y - (top_a - f32::from(VIEW_MARGIN));
    assert_near(top_c - top_b, content_height / 4.0);
    // `a` reaches below the top of `c`: its last row (all the rows fit in its height) is drawn
    // under it.
    let last_row_of_a = harness
        .get_all_by_label("Robert")
        .map(|n| n.rect())
        .find(|r| a.contains(r.center().x))
        .expect("the last row of a");
    assert!(last_row_of_a.top() > top_c, "{last_row_of_a:?}");
}

/// Two tables side by side: a header dropped on a header of the other table moves no column,
/// a header dropped in its own table moves its column.
#[test]
fn header_dropped_on_another_table() {
    let content = format!(
        r#"{{ "_type_": "Split", "id": "principal", "direction": "horizontal",
             "children": [ {}, {} ] }}"#,
        table("a"),
        table("b")
    );
    let mut harness = layout_recorder(directory_with_content(&content));
    harness.run();
    // The centres of the headers of `label`, of `a` then of `b`.
    let headers = |harness: &Harness<'_, Recorder>, label: &str| -> Vec<egui::Pos2> {
        let mut centres: Vec<egui::Pos2> = harness
            .get_all_by_role_and_label(Role::ColumnHeader, label)
            .map(|n| n.rect().center())
            .collect();
        centres.sort_by(|p, q| p.x.total_cmp(&q.x));
        centres
    };
    let moves = |harness: &Harness<'_, Recorder>| -> Vec<(String, TableIntent)> {
        harness
            .state()
            .intents
            .iter()
            .filter_map(|intent| match intent {
                Intent::Table {
                    view,
                    intent: intent @ TableIntent::MoveColumn { .. },
                } => Some((view.clone(), intent.clone())),
                _ => None,
            })
            .collect()
    };
    let (from, to) = (headers(&harness, "Né le")[0], headers(&harness, "Nom")[1]);
    drag(&mut harness, from, to);
    assert_eq!(moves(&harness), []);
    let (from, to) = (headers(&harness, "Né le")[1], headers(&harness, "Nom")[1]);
    drag(&mut harness, from, to);
    assert_eq!(
        moves(&harness),
        [("b".to_owned(), TableIntent::MoveColumn { from: 2, to: 0 })]
    );
}

/// Scenario "Fenêtre élargie".
#[test]
fn window_widened() {
    let mut harness = layout_recorder(directory());
    harness.run();
    harness.set_size(egui::vec2(1500.0, WINDOW.y));
    harness.run();
    assert_near(table_tile(&harness).span(), 780.0);
    assert_eq!(split_intents(&harness), []);
}

/// Scenario "Pas d'onglets".
#[test]
fn no_tabs() {
    let mut harness = layout_recorder(directory());
    harness.run();
    assert!(harness.query_by_role(Role::Tab).is_none());
    for id in ["principal", "personnes", "proprietes"] {
        assert!(harness.query_by_label_contains(id).is_none(), "{id}");
    }
}

/// Scenario "Vue glissée".
#[test]
fn view_dragged() {
    let mut harness = layout_recorder(directory());
    harness.run();
    let before = table_tile(&harness);
    let middle_of_the_form = egui::pos2((before.max + WINDOW.x) / 2.0, WINDOW.y / 2.0);
    drag(
        &mut harness,
        middle_of_the_form,
        egui::pos2(1.0, WINDOW.y / 2.0),
    );
    let after = table_tile(&harness);
    assert_near(after.min, before.min);
    assert_near(after.span(), before.span());
    assert_eq!(split_intents(&harness), []);
}

/// The annuaire whose view `proprietes`, on the right, is an empty view instead of a form.
fn directory_with_empty_view() -> AppState {
    let app = test_file("annuaire/app.json").replace(
        r#""widget": { "_type_": "Form", "class": "Personne", "receive": ["personne"] }"#,
        r#""widget": { "_type_": "Empty" }"#,
    );
    directory_with(&app, &test_file("annuaire/personnes.json"))
}

/// Scenario "Vue de droite de l'annuaire", on a copy of the annuaire whose view `proprietes` is
/// empty: its tile holds only the containers of egui, without text, while that of the table holds its widgets. (The table may
/// have nodes beyond the separator: its columns that do not fit, cut by its horizontal scroll;
/// the screen cannot tell them apart, the tree can.)
#[test]
fn empty_view_draws_nothing() {
    let mut harness = layout_recorder(directory_with_empty_view());
    harness.run();
    let separator = separator(&harness);
    let is_separator = |node: &Node<'_>| {
        node.accesskit_node().role() == Role::Unknown && node_contains(node, separator)
    };
    // The container of the split: the parent of the separator; its other children are its
    // tiles, in the order of `app.json`.
    let split = harness
        .query_all(By::new())
        .find(|node| node.children().any(|child| is_separator(&child)))
        .expect("the container of the split, around its separator");
    let tiles: Vec<Node<'_>> = split.children().filter(|c| !is_separator(c)).collect();
    assert_eq!(tiles.len(), 2);
    assert!(
        tiles[0]
            .children_recursive()
            .any(|node| node.accesskit_node().role() == Role::TextInput),
        "the tile of the table holds its filter field"
    );
    let drawn: Vec<String> = tiles[1]
        .children_recursive()
        .map(|node| node.accesskit_node())
        .filter(|node| {
            node.role() != Role::GenericContainer
                || node.label().is_some()
                || node.value().is_some()
        })
        .map(|node| format!("{:?} {:?}", node.role(), node.label()))
        .collect();
    assert!(drawn.is_empty(), "{drawn:?}");
}

/// `true` if `node` has bounds, and `pos` is within them.
fn node_contains(node: &Node<'_>, pos: egui::Pos2) -> bool {
    node.accesskit_node().bounding_box().is_some() && node.rect().contains(pos)
}

/// Scenario "Séparation glissée".
#[test]
fn separator_dragged() {
    let mut harness = layout_recorder(directory());
    harness.run();
    let from = separator(&harness);
    drag(&mut harness, from, from - egui::vec2(80.0, 0.0));
    let resized = resized_splits(&harness);
    assert!(!resized.is_empty(), "no intent of the split");
    assert!(
        resized.iter().all(|r| *r == ("principal".to_owned(), 2)),
        "{resized:?}"
    );
    let parts = parts_received(&mut harness);
    assert!((parts[0] - 0.55).abs() < 0.005, "{parts:?}");
    assert_near(table_tile(&harness).span(), 440.0);
}

/// The annuaire of fifty persons whose window has the content `content`, drawn; its intents are
/// dispatched, as in the application.
fn many_rows(content: &str) -> Harness<'static, Recorder> {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    app["window"]["content"] = serde_json::from_str(content).expect("content");
    app.as_object_mut().expect("object").remove("channels");
    let state = directory_with(&app.to_string(), &numbered_persons(50));
    let builder = HarnessBuilder::default().with_size(WINDOW);
    let mut harness = dispatcher_of(builder, state);
    harness.run();
    harness
}

/// The top of each table, one above the other, from its filter field.
fn table_tops(harness: &Harness<'_, Recorder>) -> Vec<f32> {
    let mut tops: Vec<f32> = harness
        .get_all_by_role(Role::TextInput)
        .map(|field| field.rect().top())
        .collect();
    tops.sort_by(f32::total_cmp);
    tops
}

/// The number of rows seen entirely between `top` and `bottom`.
fn rows_seen(harness: &Harness<'_, Recorder>, top: f32, bottom: f32) -> usize {
    (harness.query_all_by_role(Role::Label))
        .filter(|node| (node.accesskit_node().value()).is_some_and(|v| v.starts_with("Nom ")))
        .map(|node| node.rect())
        .filter(|rect| rect.top() > top && rect.bottom() <= bottom)
        .count()
}

/// The middle of the separator above the table whose filter field starts at `top`.
fn above(top: f32) -> egui::Pos2 {
    egui::pos2(WINDOW.x / 2.0, top - f32::from(VIEW_MARGIN) - 0.5)
}

/// Three tables one above the other.
fn three_tables() -> String {
    format!(
        r#"{{ "_type_": "Split", "id": "principal", "direction": "vertical",
              "children": [ {}, {}, {} ] }}"#,
        table("a"),
        table("b"),
        table("c")
    )
}

/// Scenarios "Séparation tirée jusqu'au bout" and "Voisine poussée".
#[test]
fn rows_kept_above_a_separator() {
    let mut harness = many_rows(&three_tables());
    let from = above(table_tops(&harness)[2]);
    // The separator of `b` and `c`, to the top of the window: `b` then `a` give their height.
    hold(&mut harness, from, egui::pos2(from.x, 1.0));
    harness.run();
    let tops = table_tops(&harness);
    let margin = f32::from(VIEW_MARGIN);
    assert_eq!(rows_seen(&harness, tops[0], tops[1] - 2.0 * margin), 2);
    assert_eq!(rows_seen(&harness, tops[1], tops[2] - 2.0 * margin), 2);
    // The pointer comes back: the separator follows it again.
    harness.hover_at(from);
    harness.run();
    assert_near(above(table_tops(&harness)[2]).y, from.y);
}

/// Scenario "Table sous un onglet": the titles of the tabs take none of the height of the rows.
#[test]
fn rows_kept_in_a_tab() {
    let content = format!(
        r#"{{ "_type_": "Split", "id": "principal", "direction": "vertical", "children": [
              {},
              {{ "_type_": "TabStack", "id": "pile", "children": [ {}, {} ] }} ] }}"#,
        table("a"),
        table("b"),
        table("c")
    );
    let mut harness = many_rows(&content);
    let title = harness.get_by_role_and_label(Role::Tab, "b").rect();
    let from = egui::pos2(WINDOW.x / 2.0, title.top());
    let from = (0..40)
        .map(|step| from - egui::vec2(0.0, step as f32 * 0.5))
        .find(|&at| {
            harness.hover_at(at);
            harness.run();
            harness.output().platform_output.cursor_icon == egui::CursorIcon::ResizeVertical
        })
        .expect("the separator");
    drag(&mut harness, from, egui::pos2(from.x, WINDOW.y - 1.0));
    harness.run();
    let top = table_tops(&harness)[1];
    let bottom = WINDOW.y - f32::from(VIEW_MARGIN);
    assert_eq!(rows_seen(&harness, top, bottom), 2);
}

/// Scenario "Double-clic sur la séparation".
#[test]
fn separator_double_clicked() {
    let mut harness = layout_recorder(directory());
    harness.run();
    let pos = separator(&harness);
    double_click(&mut harness, pos);
    assert_eq!(resized_splits(&harness), [("principal".to_owned(), 2)]);
    let parts = parts_received(&mut harness);
    assert!(parts.iter().all(|p| (p - 0.5).abs() < 1e-6), "{parts:?}");
}

/// Scenario "Aucune séparation déplacée".
#[test]
fn no_separator_moved() {
    let mut harness = layout_recorder(directory());
    harness.run_steps(10);
    assert_eq!(split_intents(&harness), []);
}

/// Scenario "Séparation retrouvée" (`session-state`): the whole round trip, in the application,
/// on a copy of the annuaire.
#[test]
fn separator_found_again() {
    use eframe::App as _;
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let app = dir.path().join("app.json");
    let open = || {
        HarnessBuilder::default()
            .with_size(WINDOW)
            .with_step_dt(1.0 / 60.0)
            .build_eframe(|_cc| OrteliaApp::new(AppState::open_with_session(&app, &[])))
    };
    let mut harness = open();
    harness.run();
    let from = separator(&harness);
    drag(&mut harness, from, from - egui::vec2(80.0, 0.0));
    harness.state_mut().on_exit();

    let mut harness = open();
    harness.run();
    let parts = principal_parts(&harness.state().state);
    assert!((parts[0] - 0.55).abs() < 0.005, "{parts:?}");
    assert_near(table_tile(&harness).span(), 440.0);
}

// --- The tab stacks (specification `tab-stacks`) ---

/// Puts the table and the form of the directory in the tabs of the stack `fiches`.
fn stack_views(window: &mut serde_json::Map<String, serde_json::Value>) {
    let second = &mut window["content"]["children"][1];
    let children = second["children"].take();
    *second = serde_json::json!({ "_type_": "TabStack", "id": "fiches", "weight": 80,
        "children": children });
}

/// The directory with these tabs.
pub(crate) fn stacked() -> AppState {
    let dir = directory_copy();
    edited(&dir, "app.json", |app| {
        stack_views(app["window"].as_object_mut().expect("window"));
    });
    AppState::open(&dir.path().join("app.json"))
}

/// The tab `title`, and whether it is selected.
fn tab<'h>(harness: &'h Harness<'_, Recorder>, title: &'h str) -> (Node<'h>, bool) {
    let node = harness.get_by_role_and_label(Role::Tab, title);
    let selected = node.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True);
    (node, selected)
}

fn form_drawn(harness: &Harness<'_, Recorder>) -> bool {
    harness.query_by_role(Role::Form).is_some()
}

/// Scenarios "Pile à l'ouverture", "Pile dans un split", "Clic sur un titre" and "Onglet déjà
/// courant".
#[test]
fn tabs_of_a_stack() {
    let _lock = lock_app_tests();
    let mut harness = recorder_dispatching(stacked());
    harness.run();
    assert_eq!(harness.query_all_by_role(Role::Tab).count(), 2);
    assert!(tab(&harness, "personnes").1 && !tab(&harness, "proprietes").1);
    assert!(!form_drawn(&harness));
    let tile = table_tile(&harness);
    assert_near(tile.min, 200.0);
    assert_near(tile.span(), 800.0);
    assert!(tab(&harness, "personnes").0.rect().bottom() < filter_field(&harness).rect().top());
    assert!(harness.state().intents.is_empty());

    tab(&harness, "personnes").0.click();
    harness.run();
    assert!(harness.state().intents.is_empty());
    tab(&harness, "proprietes").0.click();
    harness.run();
    let shown = |tab: &str| Intent::ShowTab {
        stack: "fiches".into(),
        tab: tab.into(),
    };
    assert_eq!(harness.state().intents, [shown("proprietes")]);
    assert!(form_drawn(&harness));
    assert!(tab(&harness, "proprietes").1 && !tab(&harness, "personnes").1);
}

/// Scenarios "Pile de deux vues" and "Autre onglet choisi" of the line under the titles.
#[test]
fn line_under_the_titles_of_a_stack() {
    let _lock = lock_app_tests();
    let mut harness = recorder_dispatching(stacked());
    harness.run();
    let across = table_tile(&harness);
    for title in ["proprietes", "personnes"] {
        tab(&harness, title).0.click();
        harness.run();
        let current = tab(&harness, title).0.rect();
        assert_line(&line_under(&harness, current), across, Some(current));
    }
}

/// The submenu of a stack outlines it, its tabs included.
#[test]
fn stack_outlined() {
    let _lock = lock_app_tests();
    let (_dir, state) = designed_copy(stack_views);
    let mut harness = layout_recorder(state);
    harness.run();
    let pos = filter_field(&harness).rect().center() + egui::vec2(0.0, 200.0);
    right_click_at(&mut harness, pos);
    choose(&mut harness, "Onglets : fiches");
    let outlines = outlines(&harness);
    assert_eq!(outlines.len(), 1);
    assert!(outlines[0].contains_rect(tab(&harness, "personnes").0.rect()));
}

// --- The layout arranged in design mode (specification `layout-editor`) ---

/// `state` in design mode; the recorder draws only its main window.
pub(crate) fn designed(mut state: AppState) -> AppState {
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "design mode");
    assert_eq!(state.preview_stale(), None);
    state
}

/// A copy of the directory whose window has the content that `change` makes, in design mode: the
/// copy must stay while the state lives, for the icons are read again.
fn designed_copy(
    change: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
) -> (tempfile::TempDir, AppState) {
    let dir = directory_copy();
    edited(&dir, "app.json", |app| {
        change(app["window"].as_object_mut().expect("window"));
    });
    let state = AppState::open(&dir.path().join("app.json"));
    (dir, designed(state))
}

/// The entries of a menu open whose label starts with `start`.
fn entries(harness: &Harness<'_, Recorder>, start: &str) -> usize {
    let starts = |node: &Node<'_>| {
        node.accesskit_node()
            .label()
            .is_some_and(|label| label.starts_with(start))
    };
    harness
        .query_all_by_role(Role::Button)
        .filter(|node| starts(node))
        .count()
}

/// Opens the submenu or chooses the entry `label`, the last one drawn of this name.
fn choose(harness: &mut Harness<'_, Recorder>, label: &str) {
    let node = harness.get_all_by_label(label).last().expect("an entry");
    node.click();
    harness.run();
    harness.run();
}

pub(crate) fn right_click_at(harness: &mut Harness<'_, Recorder>, pos: egui::Pos2) {
    harness.hover_at(pos);
    harness.run();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run();
    harness.run();
}

/// The place of the field `Prénom` of the form.
fn first_name(harness: &Harness<'_, Recorder>) -> egui::Pos2 {
    harness
        .get_by_role(Role::Form)
        .get_by_role_and_label(Role::TextInput, "Prénom")
        .rect()
        .center()
}

/// Scenarios "Clic droit sur un champ", "Hors du mode design" and "Entrée choisie": the menu
/// opens on a widget, enabled or not, and gives the intent of its entry alone.
#[test]
fn menu_on_a_field() {
    let mut harness = layout_recorder(directory());
    harness.run();
    let field = first_name(&harness);
    right_click_at(&mut harness, field);
    assert_eq!(entries(&harness, "Vue :"), 0);

    for selected in [false, true] {
        let state = if selected {
            show(directory(), "Dupont")
        } else {
            directory()
        };
        let mut harness = layout_recorder(designed(state));
        harness.run();
        let field = first_name(&harness);
        right_click_at(&mut harness, field);
        for level in ["Vue : proprietes", "Split : principal", "Split : general"] {
            assert_eq!(entries(&harness, level), 1, "{level}");
        }
        take_intents(&mut harness);
        choose(&mut harness, "Vue : proprietes");
        choose(&mut harness, "Ajouter une vue");
        choose(&mut harness, "à droite");
        let beside = "proprietes".to_owned();
        let side = Side::Right;
        // The field that had the focus gives it up, as for any click elsewhere.
        let mut intents = harness.state().intents.clone();
        intents.retain(|intent| !matches!(intent, Intent::Form { .. }));
        assert_eq!(
            intents,
            [Intent::Arrange(ArrangeIntent::AddView { beside, side })]
        );
        // The menu is closed.
        assert_eq!(entries(&harness, "Vue :"), 0);
    }
}

/// Scenario "Après les actions de l'application": one menu, and the row clicked is selected.
#[test]
fn menu_on_a_row() {
    let mut harness = recorder_dispatching(designed(directory()));
    harness.run();
    let row = cell(&harness, "Martin").rect().center();
    right_click_at(&mut harness, row);
    for entry in ["Supprimer Suppr", "Vue : personnes", "Split : principal"] {
        assert_eq!(entries(&harness, entry), 1, "{entry}");
    }
    let Some(ViewRef::Table(table)) = harness.state().state.view("personnes") else {
        panic!("no table")
    };
    let selected: Vec<usize> = (0..table.row_count())
        .filter(|&row| table.is_selected(row))
        .collect();
    assert_eq!(selected.len(), 1);
    assert_eq!(
        table.cell(selected[0], 0).value,
        ortelia_presentation::Cell::Text("Martin".into())
    );
}

/// A harness that dispatches the intents after each frame.
fn recorder_dispatching(state: AppState) -> Harness<'static, Recorder> {
    dispatcher_of(
        HarnessBuilder::default()
            .with_size(WINDOW)
            .with_step_dt(1.0 / 60.0),
        state,
    )
}

/// The frames drawn around a view or a split.
fn outlines(harness: &Harness<'_, Recorder>) -> Vec<egui::Rect> {
    let color = harness.ctx.global_style().visuals.selection.bg_fill;
    let mut found = Vec::new();
    for clipped in &harness.output().shapes {
        if let egui::Shape::Rect(rect) = &clipped.shape
            && rect.stroke == egui::Stroke::new(2.0, color)
        {
            found.push(rect.rect);
        }
    }
    found
}

/// Scenario "Split entouré".
#[test]
fn open_level_outlined() {
    let mut harness = layout_recorder(designed(directory()));
    harness.run();
    let field = first_name(&harness);
    let tile = table_tile(&harness);
    right_click_at(&mut harness, field);
    assert_eq!(outlines(&harness), []);
    choose(&mut harness, "Split : principal");
    let [outline] = outlines(&harness)[..] else {
        panic!("one frame")
    };
    // The table and the form, not the tree.
    assert_near(outline.left(), tile.min);
    assert_near(outline.right(), WINDOW.x);
    choose(&mut harness, "Vue : proprietes");
    let [outline] = outlines(&harness)[..] else {
        panic!("one frame")
    };
    assert_near(outline.left(), tile.max + 1.0);
}

/// An empty view shows its name in design mode, and has the menu everywhere.
#[test]
fn empty_view_in_design_mode() {
    let (_dir, state) = designed_copy(|window| {
        window["content"]["children"][1]["children"][1]["widget"] =
            serde_json::json!({ "_type_": "Empty" });
    });
    let mut harness = layout_recorder(state);
    harness.run();
    let name = harness.get_by_label("proprietes").rect().center();
    let corner = egui::pos2(WINDOW.x - 3.0, WINDOW.y - 40.0);
    for pos in [name, corner] {
        right_click_at(&mut harness, pos);
        assert_eq!(entries(&harness, "Vue : proprietes"), 1);
        harness.key_press(egui::Key::Escape);
        harness.run();
        harness.run();
        assert_eq!(entries(&harness, "Vue : proprietes"), 0);
    }
}

/// Scenario "Première vue" and the menu of the window alone.
#[test]
fn window_without_content() {
    let without_content = || {
        designed_copy(|window| {
            window.remove("content");
        })
    };
    let (_dir, mut state) = without_content();
    state.dispatch(Intent::ToggleDesign);
    let mut harness = layout_recorder(state);
    harness.run();
    assert!(harness.query_by_label("Ajouter une vue").is_none());

    let (_dir, state) = without_content();
    let mut harness = layout_recorder(state);
    harness.run();
    let button = harness.get_by_label("Ajouter une vue").rect();
    assert_near(button.center().x, WINDOW.x / 2.0);
    right_click_at(&mut harness, egui::pos2(100.0, 300.0));
    // Its level, and the menu of the windows.
    assert_eq!(entries(&harness, "Fenêtre"), 2);
    harness.key_press(egui::Key::Escape);
    harness.run();
    take_intents(&mut harness);
    choose(&mut harness, "Ajouter une vue");
    assert_eq!(
        harness.state().intents,
        [Intent::Arrange(ArrangeIntent::AddFirstView {
            window: None
        })]
    );
}

/// The splits released in the intents recorded.
fn releases(harness: &Harness<'_, Recorder>) -> Vec<String> {
    let released = |intent: &Intent| match intent {
        Intent::SplitReleased { split } => Some(split.clone()),
        _ => None,
    };
    let intents = &harness.state().intents;
    intents.iter().filter_map(released).collect()
}

/// The end of the gesture: one release, after the moves, once the button is up; none for a press
/// without move.
#[test]
fn separator_released() {
    let mut harness = recorder_dispatching(directory());
    harness.run();
    let from = separator(&harness);
    drag(&mut harness, from, from);
    assert_eq!(releases(&harness), [""; 0]);
    let to = from - egui::vec2(80.0, 0.0);
    hold(&mut harness, from, to);
    assert!(!split_intents(&harness).is_empty());
    assert_eq!(releases(&harness), [""; 0]);
    harness.drop_at(to);
    harness.run();
    assert_eq!(releases(&harness), ["principal"]);
    assert!(matches!(
        harness.state().intents.last(),
        Some(Intent::SplitReleased { .. })
    ));
}

/// The same by a double-click.
#[test]
fn separator_released_by_a_double_click() {
    let mut harness = recorder_dispatching(directory());
    harness.run();
    let pos = separator(&harness);
    double_click(&mut harness, pos);
    assert_eq!(releases(&harness), ["principal"]);
}

// --- The contents dragged in design mode (specification `layout-editor`) ---

/// The band of the view `view`.
pub(crate) fn band_node<'h, State>(harness: &'h Harness<'_, State>, view: &str) -> Node<'h> {
    let mut bands = harness.get_all_by_role(Role::TitleBar);
    let band = bands.find(|band| band.query_by_label(view).is_some());
    band.expect("the band")
}

/// The middle of the name in the band of the view `view`.
pub(crate) fn band_of<State>(harness: &Harness<'_, State>, view: &str) -> egui::Pos2 {
    let band = band_node(harness, view);
    band.get_by_label(view).rect().center()
}

pub(crate) fn moved(content: &str, to: ContentPlace) -> Vec<Intent> {
    let content = content.to_owned();
    vec![Intent::Arrange(ArrangeIntent::MoveContent { content, to })]
}

pub(crate) fn into(container: &str, index: usize) -> ContentPlace {
    let container = container.to_owned();
    ContentPlace::Into { container, index }
}

/// Scenarios "Geste de l'interface" and "Geste abandonné", then a drop out of the window and a
/// drag of the band of no effect.
#[test]
fn view_dragged_by_its_band() {
    let _lock = lock_app_tests();
    let (_dir, state) = designed_copy(|_| {});
    let mut harness = layout_recorder(state);
    harness.run();
    take_intents(&mut harness);
    let from = band_of(&harness, "proprietes");
    // The tree takes the 200 first points; beyond the band of the window.
    let to = egui::pos2(30.0, WINDOW.y / 2.0);
    drag(&mut harness, from, to);
    assert_eq!(
        take_intents(&mut harness),
        moved("proprietes", into("general", 0))
    );

    hold(&mut harness, from, to);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    harness.drop_at(to);
    harness.run();
    assert!(take_intents(&mut harness).is_empty());

    for nowhere in [egui::pos2(from.x, from.y + 60.0), egui::pos2(-20.0, 200.0)] {
        drag(&mut harness, from, nowhere);
        assert!(take_intents(&mut harness).is_empty());
    }
}

/// A click on the button of a band still turns the view over, the band being draggable.
#[test]
fn button_of_a_draggable_band() {
    let _lock = lock_app_tests();
    let (_dir, state) = designed_copy(|_| {});
    let mut harness = layout_recorder(state);
    harness.run();
    take_intents(&mut harness);
    let band = band_node(&harness, "personnes");
    let at = band.get_by_label("Configurer la vue").rect().center();
    drag(&mut harness, at, at);
    let flip = Intent::view_config("personnes", ViewConfigIntent::Flip);
    assert_eq!(take_intents(&mut harness), [flip]);
}

/// Scenarios "Onglets rangés" and "Vue ajoutée entre deux onglets" in the interface; a click on
/// a title still shows its tab.
#[test]
fn tab_dragged_by_its_title() {
    let _lock = lock_app_tests();
    let (_dir, state) = designed_copy(stack_views);
    let mut harness = layout_recorder(state);
    harness.run();
    take_intents(&mut harness);
    let title = |harness: &Harness<'_, Recorder>, name| tab(harness, name).0.rect();
    let (first, second) = (title(&harness, "personnes"), title(&harness, "proprietes"));
    let near = |x: f32| egui::pos2(x, second.center().y);
    drag(&mut harness, first.center(), near(second.right() - 4.0));
    assert_eq!(
        take_intents(&mut harness),
        moved("personnes", into("fiches", 1))
    );
    let from = band_of(&harness, "arbre");
    drag(&mut harness, from, near(second.left() + 4.0));
    assert_eq!(
        take_intents(&mut harness),
        moved("arbre", into("fiches", 1))
    );

    tab(&harness, "proprietes").0.click();
    harness.run();
    let (stack, tab) = ("fiches".into(), "proprietes".into());
    assert_eq!(take_intents(&mut harness), [Intent::ShowTab { stack, tab }]);
}

/// Scenario "Titre glissé hors du mode design" (`window-layout`).
#[test]
fn title_not_dragged_out_of_the_design_mode() {
    let _lock = lock_app_tests();
    let mut harness = layout_recorder(stacked());
    harness.run();
    take_intents(&mut harness);
    let from = tab(&harness, "personnes").0.rect().center();
    drag(&mut harness, from, egui::pos2(100.0, WINDOW.y / 2.0));
    assert!(take_intents(&mut harness).is_empty());
}
