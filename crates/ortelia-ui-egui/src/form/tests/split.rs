//! Tests of the size of a list and of the form of its row (specification `form-contents`,
//! requirements « Place de la fiche », « Séparation entre une liste et sa fiche », « Poignée d'une
//! liste avec fiche » and « Taille choisie d'une liste »).

use egui::{Rect, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::{Value as Json, json};

use super::content::{fields, type_at, view};
use super::form;
use super::row_form::items_with;
use crate::tests::{Recorder, assert_near, double_click, drag, hold, places_in, scroll};

/// `count` texts, one per line, from `first`.
fn lines(first: usize, count: usize) -> Json {
    let line =
        |i| json!({ "_type_": "Text", "label": format!("ligne{i}"), "cell": { "newRow": true } });
    (first..first + count).map(line).collect()
}

/// Declares the texts of `lines`, and the form of an item made of `elements`.
fn declare_items(app: &mut Json, elements: Json) {
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    labels.extend((0..40).map(|i| {
        json!({ "_type_": "TextLabel", "key": format!("ligne{i}"),
            "texts": [ { "lang": "fr", "text": format!("Ligne {i}") } ] })
    }));
    let item = json!({ "class": "Item", "form": { "elements": elements },
        "table": { "columns": [ { "path": "name" } ] } });
    let presentations = app["presentations"]["items"].as_array_mut().expect("list");
    presentations.push(item);
}

/// `count` items in a table with the form of the one selected: its name, then `lines`, those of
/// the first item only if `first_only`.
fn items(count: usize, lines: &Json, first_only: bool) -> Harness<'static, Recorder> {
    items_with(count, |app| {
        let mut group = json!({ "_type_": "Group", "elements": lines });
        if first_only {
            group["visible"] =
                json!({ "_type_": "Compare", "path": "name", "op": "EQ", "value": "I000" });
        }
        let name = json!({ "_type_": "Field", "path": "name" });
        declare_items(app, json!([name, group]));
    })
}

/// The place of the first table of the form.
fn table(harness: &Harness<'_, Recorder>) -> Rect {
    places_in(&form(harness), Role::Table)[0]
}

/// Clicks in the row of rank `row` among those drawn.
fn select(harness: &mut Harness<'_, Recorder>, row: usize) {
    // The names of the table come before that of the form under it.
    let place = fields(harness, "name")[row].1;
    type_at(harness, place, "");
}

/// Scenario "Ligne choisie après une autre": the height of the table does not depend on the form
/// under it.
#[test]
fn height_kept_from_a_row_to_another() {
    let mut harness = items(100, &lines(0, 10), true);
    let before = table(&harness);
    select(&mut harness, 0);
    form(&harness).get_by_label("Ligne 0");
    assert_eq!(table(&harness), before);
    assert!(view(&harness, Role::Label).contains_rect(before));
    select(&mut harness, 1);
    assert!(form(&harness).query_by_label("Ligne 0").is_none());
    assert_eq!(table(&harness), before);
}

/// Scenario "Liste courte": fewer rows leave the height as it is.
#[test]
fn height_kept_without_rows() {
    let mut harness = items(2, &lines(0, 1), false);
    let before = table(&harness);
    assert_eq!(before, table(&items(100, &lines(0, 1), false)));
    select(&mut harness, 0);
    form(&harness)
        .get_by_role_and_label(Role::Button, "Supprimer")
        .click();
    harness.run();
    assert_eq!(fields(&harness, "name").len(), 1);
    assert_eq!(table(&harness), before);
}

/// The place of the separator of rank `rank`, from top to bottom.
fn separator(harness: &Harness<'_, Recorder>, rank: usize) -> Rect {
    places_in(&form(harness), Role::Splitter)[rank]
}

/// Drags the separator of rank `rank` by `offset`.
fn drag_separator(harness: &mut Harness<'_, Recorder>, rank: usize, offset: egui::Vec2) {
    let from = separator(harness, rank).center();
    drag(harness, from, from + offset);
}

/// The form under the list keeps its 80 points, to the frame of the view.
fn assert_least_form(harness: &Harness<'_, Recorder>) {
    let left = view(harness, Role::Label).bottom() - separator(harness, 0).bottom();
    assert!((75.0..90.0).contains(&left), "{left}");
}

/// Turns the wheel over the form under the list, to its end.
fn scroll_form_to_its_end(harness: &mut Harness<'_, Recorder>) {
    let view = view(harness, Role::Label);
    let at = egui::pos2(table(harness).center().x, view.bottom() - 30.0);
    scroll(harness, at, -2000.0);
}

/// Scenario "Fiche qui défile seule".
#[test]
fn form_scrolls_alone() {
    let mut harness = items(100, &lines(0, 30), false);
    select(&mut harness, 0);
    let before = table(&harness);
    let view = view(&harness, Role::Label);
    let last = |harness: &Harness<'_, Recorder>| {
        let last = form(harness).query_by_label("Ligne 29");
        last.is_some_and(|last| view.contains_rect(last.rect()))
    };
    assert!(!last(&harness));
    scroll_form_to_its_end(&mut harness);
    assert!(last(&harness));
    assert_eq!(table(&harness), before);
    assert_eq!(fields(&harness, "name")[0].0, "I000");
}

/// The form of another row is shown from its top, whatever the scrolling of the former one.
#[test]
fn form_of_another_row_from_its_top() {
    let mut harness = items(100, &lines(0, 30), false);
    select(&mut harness, 0);
    let mut place = view(&harness, Role::Label);
    place.min.y = separator(&harness, 0).bottom();
    let shown = |harness: &Harness<'_, Recorder>, line: &str| {
        place.contains_rect(form(harness).get_by_label(line).rect())
    };
    scroll_form_to_its_end(&mut harness);
    assert!(shown(&harness, "Ligne 29") && !shown(&harness, "Ligne 0"));
    select(&mut harness, 1);
    assert!(shown(&harness, "Ligne 0") && !shown(&harness, "Ligne 29"));
}

/// `count` texts, then the parts of the item.
fn lines_and_parts(count: usize) -> Json {
    let mut elements = lines(0, count);
    let parts = json!({ "_type_": "Field", "path": "parts", "cell": { "newRow": true } });
    elements.as_array_mut().expect("lines").push(parts);
    elements
}

/// Gives the focus to the code of the first part, in the form of the item; gives its place then.
fn focus_code(harness: &mut Harness<'_, Recorder>) -> Rect {
    form(harness)
        .get_by_role_and_label(Role::TextInput, "code")
        .focus();
    // The scrolling is animated.
    harness.run_steps(12);
    fields(harness, "code")[0].1
}

/// The view follows the focus down to a field of the form on the right of a list, which scrolls
/// sideways alone.
#[test]
fn focus_followed_beside_a_list() {
    let mut harness = items_with(3, |app| {
        declare_items(app, lines_and_parts(40));
        let elements = &mut app["presentations"]["items"][0]["form"]["elements"];
        elements[0]["widget"]["side"] = json!("right");
        let last = json!({ "_type_": "Text", "label": "ligne0" });
        elements.as_array_mut().expect("elements").push(last);
    });
    select(&mut harness, 0);
    let view = view(&harness, Role::Label);
    assert!(!view.contains_rect(fields(&harness, "code")[0].1));
    let code = focus_code(&mut harness);
    assert!(view.contains_rect(code), "{code:?} {view:?}");
}

/// The same in a view too low for the list and for its form, which scrolls alone.
#[test]
fn focus_followed_in_a_low_view() {
    let mut harness = items(100, &lines_and_parts(30), false);
    select(&mut harness, 0);
    let width = harness.ctx.content_rect().width();
    harness.set_size(vec2(width, 230.0));
    harness.run_steps(4);
    let view = view(&harness, Role::Label);
    assert!(separator(&harness, 0).bottom() + 80.0 > view.bottom());
    let code = focus_code(&mut harness);
    assert!(view.contains_rect(code), "{code:?} {view:?}");
}

/// The first of three items in a tree, selected: its form, on the side `side`, is made of
/// `elements`, and shows its name, that a table would leave out. With `followed`, a text comes
/// after the tree, and the view scrolls.
fn item_in_a_tree(elements: Json, side: &str, followed: bool) -> Harness<'static, Recorder> {
    let mut harness = items_with(3, |app| {
        declare_items(app, elements);
        let presentations = &mut app["presentations"]["items"];
        presentations[1]["label"] = json!({ "path": "name" });
        let elements = &mut presentations[0]["form"]["elements"];
        elements[0]["widget"] = json!({ "_type_": "ContentWithForm", "side": side,
            "viewer": { "_type_": "ContentTree" } });
        if followed {
            let last = json!({ "_type_": "Text", "label": "ligne0" });
            elements.as_array_mut().expect("elements").push(last);
        }
    });
    let tree = form(&harness).get_by_role(Role::Tree);
    tree.get_by_label("I000").click();
    harness.run();
    harness
}

/// Scenario "Champ atteint au clavier", where the form is drawn in the view itself.
#[test]
fn focus_followed_in_the_view() {
    let mut elements = lines(0, 40);
    let name = json!({ "_type_": "Field", "path": "name", "cell": { "newRow": true } });
    elements.as_array_mut().expect("lines").push(name);
    let mut harness = item_in_a_tree(elements, "below", true);
    let view = view(&harness, Role::Label);
    let before = fields(&harness, "name")[0].1;
    assert!(!view.contains_rect(before), "{before:?} {view:?}");
    form(&harness)
        .get_by_role_and_label(Role::TextInput, "name")
        .focus();
    harness.run_steps(12);
    let name = fields(&harness, "name")[0].1;
    assert!(view.contains_rect(name), "{name:?} {view:?}");
}

/// Typing at the end of a text higher than the view shows this end, not the top of the field: in
/// a form that scrolls alone, then in the view itself, under the list and on its right.
#[test]
fn cursor_of_a_long_text_followed() {
    for (side, followed) in [("below", false), ("below", true), ("right", true)] {
        let name = json!({ "_type_": "Field", "path": "name",
            "widget": { "_type_": "TextArea", "rows": 2 } });
        let mut harness = item_in_a_tree(json!([name]), side, followed);
        let view = view(&harness, Role::Label);
        let text = |harness: &Harness<'_, Recorder>| {
            let text = form(harness).get_by_role(Role::MultilineTextInput);
            text.rect()
        };
        let place = text(&harness);
        type_at(&mut harness, place, "");
        harness.event(egui::Event::Paste("x\n".repeat(60)));
        harness.run_steps(12);
        let shown = text(&harness);
        assert!(shown.height() > view.height(), "{shown:?} {view:?}");
        let end = shown.bottom() - 10.0;
        assert!(view.y_range().contains(end), "{side} {shown:?} {view:?}");
    }
}

/// Scenario "Séparation glissée": the size is the same for another row, and the form still goes to
/// the bottom of the view.
#[test]
fn separator_dragged() {
    let mut harness = items(100, &lines(0, 30), false);
    let before = table(&harness);
    drag_separator(&mut harness, 0, vec2(0.0, 60.0));
    let after = table(&harness);
    assert_eq!(after.top(), before.top());
    assert_near(after.height(), before.height() + 60.0);
    select(&mut harness, 1);
    assert_eq!(table(&harness), after);
    // Its last line is still reached at the bottom of the view.
    scroll_form_to_its_end(&mut harness);
    let view = view(&harness, Role::Label);
    let last = form(&harness).get_by_label("Ligne 29").rect();
    assert!(view.contains_rect(last), "{last:?} {view:?}");
    assert!(view.bottom() - last.bottom() < 40.0, "{last:?} {view:?}");
}

/// Scenario "Butées": two rows of the table, then 80 points of the form; the pointer that comes
/// back finds the separator where it left it.
#[test]
fn limits_of_the_separator() {
    let mut harness = items(100, &lines(0, 30), false);
    let view = view(&harness, Role::Label);
    let from = separator(&harness, 0).center();
    hold(&mut harness, from, egui::pos2(from.x, view.top()));
    let shown = table(&harness);
    let rows = fields(&harness, "name");
    let whole = rows.iter().filter(|(_, rect)| shown.contains_rect(*rect));
    assert_eq!(whole.count(), 2, "{shown:?} {rows:?}");
    // Back under the pointer.
    harness.hover_at(from);
    harness.run_steps(2);
    assert_near(separator(&harness, 0).center().y, from.y);
    harness.drop_at(from);
    harness.run();

    drag_separator(&mut harness, 0, vec2(0.0, 2000.0));
    assert_least_form(&harness);
}

/// Scenario "Champs avant la liste": the table and the form fill the view under them, and the form
/// of the view does not scroll.
#[test]
fn texts_before_the_list() {
    let mut harness = items_with(100, |app| {
        declare_items(app, lines(2, 1));
        let elements = &mut app["presentations"]["items"][0]["form"]["elements"];
        let list = elements[0].take();
        *elements = lines(0, 2);
        elements.as_array_mut().expect("lines").push(list);
    });
    let text = form(&harness).get_by_label("Ligne 1").rect();
    let before = table(&harness);
    assert!(before.top() >= text.bottom());
    drag_separator(&mut harness, 0, vec2(0.0, 2000.0));
    assert_least_form(&harness);
    // On the texts, that nothing scrolls.
    scroll(&mut harness, text.center(), -500.0);
    assert_eq!(form(&harness).get_by_label("Ligne 1").rect(), text);
}

/// Scenario "Double-clic".
#[test]
fn double_click_gives_the_first_size() {
    let mut harness = items(100, &lines(0, 1), false);
    let before = table(&harness);
    drag_separator(&mut harness, 0, vec2(0.0, 60.0));
    assert_ne!(table(&harness), before);
    let at = separator(&harness, 0).center();
    double_click(&mut harness, at);
    assert_eq!(table(&harness), before);
}

/// Scenario "Vue devenue trop basse": the size kept does not change.
#[test]
fn view_too_low_then_high_again() {
    let mut harness = items(100, &lines(0, 1), false);
    drag_separator(&mut harness, 0, vec2(0.0, 150.0));
    let (chosen, full) = (table(&harness), harness.ctx.content_rect().size());
    harness.set_size(vec2(full.x, 400.0));
    harness.run_steps(4);
    let low = table(&harness);
    assert!(low.height() < chosen.height(), "{low:?} {chosen:?}");
    assert_least_form(&harness);
    harness.set_size(full);
    harness.run_steps(4);
    assert_eq!(table(&harness), chosen);
}

/// The items with the form of the one selected, which has the table of its parts with the form of
/// the part selected, then a line of text.
fn nested() -> Harness<'static, Recorder> {
    items_with(3, |app| {
        let parts = json!({ "_type_": "Field", "path": "parts", "widget": {
            "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTable" } } });
        declare_items(app, json!([parts, { "_type_": "Text", "label": "ligne0" }]));
    })
}

/// Scenarios "Poignée glissée" and "Autre objet", in the form of a row: what follows the inner
/// table goes down with it, and the outer one does not change.
#[test]
fn separator_of_an_inner_list() {
    let mut harness = nested();
    select(&mut harness, 0);
    let before = places_in(&form(&harness), Role::Table);
    assert_eq!(before.len(), 2);
    let end = form(&harness).get_by_label("Ligne 0").rect();
    drag_separator(&mut harness, 1, vec2(0.0, 40.0));
    let after = places_in(&form(&harness), Role::Table);
    assert_eq!(after[0], before[0]);
    assert_near(after[1].height(), before[1].height() + 40.0);
    let moved = form(&harness).get_by_label("Ligne 0").rect();
    assert_near(moved.top(), end.top() + 40.0);

    select(&mut harness, 1);
    assert_eq!(places_in(&form(&harness), Role::Table), after);
}

/// The form of the row on the right: the separator changes the width of the table, kept from a row
/// to another, whatever the width of the form.
#[test]
fn width_of_the_list() {
    let mut harness = items_with(100, |app| {
        app["presentations"]["items"][0]["form"]["elements"][0]["widget"]["side"] = json!("right");
    });
    let before = separator(&harness, 0);
    drag_separator(&mut harness, 0, vec2(-90.0, 0.0));
    let after = separator(&harness, 0);
    assert_near(after.left(), before.left() - 90.0);
    select(&mut harness, 0);
    assert_eq!(separator(&harness, 0), after);
    let part = fields(&harness, "code")[0].1;
    assert!(part.left() >= after.right(), "{part:?} {after:?}");
    let at = separator(&harness, 0).center();
    double_click(&mut harness, at);
    assert_eq!(separator(&harness, 0), before);
}
