//! Tests of the drag of a content from a window to another (specification `layout-editor`): with
//! the windows drawn inside the main one, then with native windows, each with its own input. Those
//! of the drag in one window are in `layout::tests`.

use egui::{Event, PointerButton, ViewportInfo, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ortelia_presentation::{ContentPlace, Intent};
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::OrteliaApp;
use crate::layout::tests::{band_of, designed, into, moved};
use crate::tests::{WINDOW, drag, hold, lock_app_tests};
use crate::windows::tests::{
    NativeWindows, Recorder, TITLE_BAR, native, recorder, with_cards, with_title_bar,
};

const CARDS: &str = "Fiches";

/// The directory and its window `fiches`, its `app.json` changed by `edit`, in design mode.
fn in_design(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let (dir, state) = with_cards(edit);
    (dir, designed(state))
}

fn without_content(app: &mut Json) {
    let window = app["windows"][0].as_object_mut().expect("a window");
    window.remove("content");
}

/// `content` in a tab with the view `beside`.
fn in_a_tab(content: &str, beside: &str) -> Vec<Intent> {
    let beside = beside.to_owned();
    let to = ContentPlace::Around {
        content: beside,
        side: None,
    };
    moved(content, to)
}

fn take(harness: &mut Harness<'_, Recorder>) -> Vec<Intent> {
    std::mem::take(&mut harness.state_mut().dropped)
}

/// The mark of the main window, then those of the others.
fn marks(harness: &mut Harness<'_, Recorder>) -> Vec<Option<Rect>> {
    let recorder = harness.state_mut();
    let main = recorder.body.mark;
    let others = recorder.windows.drop_windows().map(|w| w.body.mark);
    std::iter::once(main).chain(others).collect()
}

// --- Drawn inside the main window ---

fn embedded(state: AppState) -> Harness<'static, Recorder> {
    let builder = Harness::builder().with_size(WINDOW);
    let mut harness = builder.build_eframe(|_cc| recorder(state));
    harness.run();
    harness
}

/// The middle of the window `fiches`, in the main one.
fn middle_of_cards(harness: &mut Harness<'_, Recorder>) -> Pos2 {
    let mut others = harness.state_mut().windows.drop_windows();
    others.next().expect("the window").body.place().center()
}

/// A point of the band of `personnes` that the window `fiches` does not cover.
fn grip_of_persons(harness: &Harness<'_, Recorder>) -> Pos2 {
    pos2(WINDOW.x - 100.0, band_of(harness, "personnes").y)
}

/// Scenarios "Geste entre deux fenêtres" and "Relâché hors des fenêtres".
#[test]
fn view_dragged_to_another_window() {
    let _lock = lock_app_tests();
    let (_dir, state) = in_design(|_| {});
    let mut harness = embedded(state);
    let from = grip_of_persons(&harness);
    let to = middle_of_cards(&mut harness);
    hold(&mut harness, from, to);
    assert_eq!(take(&mut harness), []);
    let found = marks(&mut harness);
    assert_eq!(found[0], None);
    assert!(found[1].is_some_and(|mark| mark.contains(to)));
    harness.drop_at(to);
    harness.run();
    assert_eq!(take(&mut harness), in_a_tab("personnes", "proprietes"));
    assert_eq!(marks(&mut harness), [None, None]);

    drag(&mut harness, from, pos2(-20.0, 200.0));
    assert_eq!(take(&mut harness), []);
}

/// Scenario "Fenêtre vide" in the interface: marked as a whole; it has its button before.
#[test]
fn view_dragged_to_an_empty_window() {
    let _lock = lock_app_tests();
    let (_dir, state) = in_design(without_content);
    let mut harness = embedded(state);
    harness.get_by_label("Ajouter une vue");
    let from = grip_of_persons(&harness);
    let to = middle_of_cards(&mut harness);
    hold(&mut harness, from, to);
    let place = harness.state_mut().windows.drop_windows().next();
    let place = place.expect("the window").body.place();
    assert_eq!(marks(&mut harness), [None, Some(place)]);
    harness.drop_at(to);
    harness.run();
    let window = Some("fiches".to_owned());
    assert_eq!(
        take(&mut harness),
        moved("personnes", ContentPlace::Window { window })
    );
}

// --- Native windows ---

/// On the screen: the main window on the left, `fiches` on its right.
fn inside_main() -> Rect {
    Rect::from_min_size(pos2(50.0, 60.0), WINDOW)
}

fn inside_cards() -> Rect {
    Rect::from_min_size(pos2(1300.0, 100.0), vec2(600.0, 500.0))
}

/// Tells the main window where it is.
fn place_main<State>(harness: &mut Harness<'_, State>, inside: Rect) {
    let input = harness.input_mut();
    input.focused = false;
    let info: &mut ViewportInfo = input.viewports.entry(ViewportId::ROOT).or_default();
    info.inner_rect = Some(inside);
    info.outer_rect = Some(with_title_bar(inside));
}

/// Both windows at their places, `fiches` behind.
fn placed(edit: impl FnOnce(&mut Json)) -> (TempDir, NativeWindows, Harness<'static, Recorder>) {
    let (dir, state) = in_design(edit);
    let (windows, mut harness) = native(state);
    place_main(&mut harness, inside_main());
    windows.give(CARDS, |cards| {
        cards.inside = Some(inside_cards());
        cards.is_behind = true;
    });
    harness.run_steps(2);
    (dir, windows, harness)
}

/// The point of the main window where the point `at` of `fiches` is on the screen.
fn from_main(at: Pos2) -> Pos2 {
    at + (inside_cards().min - inside_main().min)
}

/// Drags `view` in the main window, which keeps the pointer, to the point `to`, out of it.
fn drag_out<State>(harness: &mut Harness<'_, State>, view: &str, to: Pos2) {
    let from = band_of(harness, view);
    for event in [
        Event::PointerMoved(from),
        button(from, true),
        Event::PointerMoved(from + vec2(20.0, 20.0)),
        Event::PointerMoved(to),
        button(to, false),
    ] {
        harness.event(event);
        harness.run_steps(2);
    }
}

/// Takes the band of `proprietes` in `fiches`, which keeps the pointer, to the point `to`.
fn hold_from_cards(windows: &NativeWindows, harness: &mut Harness<'_, Recorder>, to: Pos2) {
    let grip = pos2(200.0, 18.0);
    for event in [
        Event::PointerMoved(grip),
        button(grip, true),
        Event::PointerMoved(grip + vec2(20.0, 20.0)),
        Event::PointerMoved(to),
    ] {
        windows.give(CARDS, |cards| cards.events.push(event));
        harness.run_steps(2);
    }
}

/// Releases there what `fiches` holds.
fn drop_from_cards(windows: &NativeWindows, harness: &mut Harness<'_, Recorder>, to: Pos2) {
    windows.give(CARDS, |cards| cards.events.push(button(to, false)));
    harness.run_steps(2);
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Scenario "Geste entre deux fenêtres" with native windows, from the main one.
#[test]
fn from_the_main_window() {
    let _lock = lock_app_tests();
    let (_dir, _windows, mut harness) = placed(|_| {});
    drag_out(&mut harness, "personnes", from_main(pos2(300.0, 250.0)));
    assert_eq!(take(&mut harness), in_a_tab("personnes", "proprietes"));
    // Between the two windows.
    drag_out(&mut harness, "personnes", pos2(WINDOW.x + 20.0, 200.0));
    assert_eq!(take(&mut harness), []);
}

/// The way back: the main window, whose button is up, forgets nothing of what `fiches` holds.
#[test]
fn from_another_window() {
    let _lock = lock_app_tests();
    let (_dir, windows, mut harness) = placed(|_| {});
    let to = {
        // The left of the table.
        let table = harness.state_mut().body.target_at(pos2(600.0, 300.0));
        let Some(ortelia_presentation::DropTarget::View { id, area }) = table else {
            panic!("the table")
        };
        assert_eq!(id, "personnes");
        pos2(area.left + 4.0, 300.0)
    };
    let to = to + (inside_main().min - inside_cards().min);
    hold_from_cards(&windows, &mut harness, to);
    assert!(marks(&mut harness)[0].is_some());
    drop_from_cards(&windows, &mut harness, to);
    // `general` has the two views side by side.
    assert_eq!(take(&mut harness), moved("proprietes", into("general", 1)));
}

/// Scenario "Barre de titre"; and that of another window.
#[test]
fn title_bar_hides_what_is_behind() {
    let _lock = lock_app_tests();
    let (_dir, windows, mut harness) = placed(|_| {});
    drag_out(
        &mut harness,
        "personnes",
        from_main(pos2(300.0, -TITLE_BAR / 2.0)),
    );
    assert_eq!(take(&mut harness), []);
    // `fiches`, over the main window.
    let over = Rect::from_min_size(pos2(300.0, 300.0), vec2(600.0, 300.0));
    windows.give(CARDS, |cards| cards.inside = Some(over));
    harness.run_steps(2);
    let to = pos2(200.0, -TITLE_BAR / 2.0);
    hold_from_cards(&windows, &mut harness, to);
    drop_from_cards(&windows, &mut harness, to);
    assert_eq!(take(&mut harness), []);
}

/// Scenario "Places inconnues", as under Wayland.
#[test]
fn places_unknown() {
    let _lock = lock_app_tests();
    let (_dir, windows, mut harness) = placed(|_| {});
    let to = from_main(pos2(300.0, 250.0));
    windows.give(CARDS, |cards| cards.inside = None);
    drag_out(&mut harness, "personnes", to);
    assert_eq!(take(&mut harness), []);
    // In its window, the drag works all the same.
    let info = harness.input_mut().viewports.get_mut(&ViewportId::ROOT);
    info.expect("the main window").inner_rect = None;
    let from = band_of(&harness, "personnes");
    let tree = pos2(30.0, WINDOW.y / 2.0);
    drag(&mut harness, from, tree);
    assert_eq!(take(&mut harness), moved("personnes", into("general", 0)));
}

/// Scenario "Fenêtres qui se recouvrent": the last one that had the focus.
#[test]
fn windows_over_each_other() {
    let _lock = lock_app_tests();
    let (_dir, windows, mut harness) = placed(|app| {
        let empty = json!({ "_type_": "Empty" });
        let view = json!({ "_type_": "View", "id": "carte", "widget": empty });
        let other = json!({ "id": "cartes", "openAtStart": true, "content": view });
        app["windows"].as_array_mut().expect("windows").push(other);
    });
    let other = "cartes";
    windows.give(other, |window| window.inside = Some(inside_cards()));
    for (front, behind, view) in [(CARDS, other, "proprietes"), (other, CARDS, "carte")] {
        // The focus then goes back to the main window, where the button is pressed.
        windows.give(behind, |window| window.is_behind = true);
        windows.give(front, |window| window.is_behind = false);
        harness.run_steps(2);
        windows.give(front, |window| window.is_behind = true);
        drag_out(&mut harness, "personnes", from_main(pos2(300.0, 250.0)));
        assert_eq!(take(&mut harness), in_a_tab("personnes", view), "{front}");
    }
}

/// The whole application with native windows, and the title of the window of design, at the place
/// of `fiches`.
fn whole_application() -> (TempDir, NativeWindows, Harness<'static, OrteliaApp>, String) {
    let (dir, state) = in_design(|_| {});
    let title = state.design_title().expect("design mode");
    let windows = NativeWindows::default();
    let installed = windows.clone();
    let mut harness = Harness::builder().with_size(WINDOW).build_eframe(|cc| {
        installed.install(&cc.egui_ctx);
        OrteliaApp::new(state)
    });
    place_main(&mut harness, inside_main());
    for name in [CARDS, &title] {
        windows.give(name, |window| window.inside = Some(inside_cards()));
    }
    (dir, windows, harness, title)
}

/// The number of the views of `fiches`.
fn views_of_cards(harness: &Harness<'_, OrteliaApp>) -> usize {
    let shown = harness.state().state.windows();
    shown[0].content.map_or(0, |content| content.views().len())
}

/// A view that has the identifier of one of the window of design: this other one is not held.
#[test]
fn view_named_as_one_of_the_design() {
    let _lock = lock_app_tests();
    let (_dir, windows, mut harness, title) = whole_application();
    for (name, is_behind) in [(title.as_str(), true), (CARDS, false)] {
        windows.give(name, |window| window.is_behind = is_behind);
        harness.run_steps(3);
    }
    windows.give(CARDS, |window| window.is_behind = true);
    drag_out(&mut harness, "arbre", from_main(pos2(300.0, 250.0)));
    harness.run_steps(2);
    assert_eq!(views_of_cards(&harness), 2);
}

/// Scenario "Fenêtre de design devant", in the whole application: behind, it hides nothing.
#[test]
fn window_of_design_in_front() {
    let _lock = lock_app_tests();
    let (_dir, windows, mut harness, title) = whole_application();
    for (front, behind, expected) in [(title.as_str(), CARDS, 1), (CARDS, title.as_str(), 2)] {
        windows.give(behind, |window| window.is_behind = true);
        windows.give(front, |window| window.is_behind = false);
        harness.run_steps(3);
        windows.give(front, |window| window.is_behind = true);
        drag_out(&mut harness, "personnes", from_main(pos2(300.0, 250.0)));
        harness.run_steps(2);
        assert_eq!(views_of_cards(&harness), expected, "{front} in front");
    }
}

// --- From the points of a window to those of another ---

#[test]
fn points_of_two_scales() {
    let near = |a: Pos2, b: Pos2| assert!((a - b).length() < 0.01, "{a:?} {b:?}");
    // The second monitor, at 150 %, on the left of the first one.
    let frame = |inside, scale| Frame {
        inside,
        outer: with_title_bar(inside),
        scale,
    };
    let first = Rect::from_min_size(pos2(100.0, 50.0), vec2(800.0, 600.0));
    let second = Rect::from_min_size(pos2(-1500.0, 30.0), vec2(900.0, 600.0));
    let (first, second) = (frame(first, 1.0), frame(second, 1.5));
    let on_screen = first.to_screen(pos2(-1300.0, 280.0));
    near(on_screen, pos2(-1200.0, 330.0));
    assert!(second.inside.contains(on_screen));
    near(second.point_at(on_screen), pos2(200.0, 200.0));
    near(second.to_screen(pos2(200.0, 200.0)), on_screen);
}
