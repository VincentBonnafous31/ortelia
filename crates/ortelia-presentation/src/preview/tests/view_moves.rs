//! Tests of the contents dragged in design mode, in a window or from one to another (specification
//! `layout-editor`).

use serde_json::json;

use super::arrange::{add, arrange, content, resize, shown};
use super::configuration::{configure, revision};
use super::start::save_design;
use super::tab_stacks::{designed, filter, filter_text, show};
use super::view_config::title as band_title;
use super::windows::{shown_in, with_cards};
use super::*;
use crate::test_support::closed_at_start;
use crate::{Area, ArrangeIntent, ChildrenLayout, DropTarget, Side, ViewConfigIntent};

const WINDOW: Area = Area {
    left: 0.0,
    top: 0.0,
    right: 1000.0,
    bottom: 800.0,
};
/// The place given to the view or to the title under the pointer, away from the edges.
const OVER: Area = Area {
    left: 200.0,
    top: 100.0,
    right: 600.0,
    bottom: 500.0,
};
const LEFT: (f32, f32) = (210.0, 300.0);
const RIGHT: (f32, f32) = (590.0, 300.0);
const BOTTOM: (f32, f32) = (400.0, 490.0);
const MIDDLE: (f32, f32) = (400.0, 300.0);

fn over(id: &str) -> DropTarget<'_> {
    DropTarget::View { id, area: OVER }
}

fn title(tab: &str) -> DropTarget<'_> {
    DropTarget::Title { tab, area: OVER }
}

fn mark(state: &AppState, held: &str, target: DropTarget<'_>, at: (f32, f32)) -> Option<Area> {
    (state.drop_content(held, target, at, WINDOW)).map(|(mark, _)| mark)
}

/// Drops `held` at the point `at` of `target`; gives the layout then shown.
fn drop_on(state: &mut AppState, held: &str, target: DropTarget<'_>, at: (f32, f32)) -> String {
    let place = state.drop_content(held, target, at, WINDOW);
    let (_, Intent::Arrange(intent)) = place.expect("a place") else {
        panic!("a gesture");
    };
    arrange(state, intent);
    shown(state)
}

/// The layout of the directory once `held` is dropped at `at` of `target`.
fn dropped(held: &str, target: DropTarget<'_>, at: (f32, f32)) -> String {
    let (_dir, mut state) = directory();
    drop_on(&mut state, held, target, at)
}

/// Scenarios "Sous une autre vue", "Ordre changé", "Direction changée" and "Le long de la
/// fenêtre".
#[test]
fn dropped_beside() {
    assert_eq!(
        dropped("proprietes", over("arbre"), BOTTOM),
        "general h(split-1 v(arbre 500, proprietes 500) 200, personnes 800)"
    );
    assert_eq!(
        dropped("proprietes", over("personnes"), LEFT),
        "general h(arbre 200, principal h(proprietes 350, personnes 650) 800)"
    );
    assert_eq!(
        dropped("proprietes", over("personnes"), BOTTOM),
        "general h(arbre 200, split-1 v(personnes 500, proprietes 500) 800)"
    );
    // Whatever view is under the pointer.
    assert_eq!(
        dropped("arbre", over("personnes"), (400.0, 795.0)),
        "split-1 v(principal h(personnes 650, proprietes 350) 500, arbre 500)"
    );
    assert_eq!(
        dropped("arbre", over("personnes"), (995.0, 300.0)),
        "general h(principal h(personnes 650, proprietes 350) 800, arbre 200)"
    );
}

/// Scenario "Troisième enfant", then the share given by the user to the others.
#[test]
fn mean_share() {
    let (_dir, mut state) = directory();
    assert_eq!(
        drop_on(&mut state, "proprietes", over("arbre"), RIGHT),
        "general h(arbre 140, proprietes 330, personnes 530)"
    );
    let weights = |state: &AppState| {
        let children = content(state)["children"].clone();
        let weights = children.as_array().expect("children").iter();
        weights
            .map(|child| child["weight"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(weights(&state), [json!(14.0), json!(33.0), json!(53.0)]);
    // In its own split, a content keeps its share, and so do the others.
    assert_eq!(
        drop_on(&mut state, "arbre", over("personnes"), RIGHT),
        "general h(proprietes 330, personnes 530, arbre 140)"
    );
    // The split left keeps the proportions of the two others.
    assert_eq!(
        drop_on(&mut state, "arbre", over("personnes"), BOTTOM),
        "general h(proprietes 380, split-1 v(personnes 500, arbre 500) 620)"
    );
}

/// The shares that the user gave before the design mode are those that the gesture starts from.
#[test]
fn shares_of_the_user_moved() {
    let (dir, _state) = directory();
    let mut state = open_dir(&dir);
    resize(&mut state, "principal", &[0.55, 0.45]);
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(
        drop_on(&mut state, "proprietes", over("personnes"), LEFT),
        "general h(arbre 200, principal h(proprietes 450, personnes 550) 800)"
    );
}

/// Scenario "Pile créée", then the views put side by side again.
#[test]
fn dropped_in_a_new_stack() {
    let (_dir, mut state) = directory();
    assert_eq!(
        drop_on(&mut state, "proprietes", over("personnes"), MIDDLE),
        "general h(arbre 200, onglets-1 t(personnes, proprietes!) 800)"
    );
    // Beside the stack that it leaves, which disappears.
    assert_eq!(
        drop_on(&mut state, "proprietes", over("proprietes"), BOTTOM),
        "general h(arbre 200, split-1 v(personnes 500, proprietes 500) 800)"
    );
}

/// Scenarios "Onglets rangés", "Vue ajoutée entre deux onglets" and "Onglet sorti de sa pile".
#[test]
fn dropped_on_a_stack() {
    let (_dir, mut state) = designed();
    assert_eq!(
        drop_on(&mut state, "personnes", title("proprietes"), RIGHT),
        "general h(arbre 200, fiches t(proprietes, personnes!) 800)"
    );
    let (_dir, mut state) = designed();
    // One view is left in the window beside the stack: `general` disappears.
    assert_eq!(
        drop_on(&mut state, "arbre", title("proprietes"), LEFT),
        "fiches t(personnes, arbre!, proprietes)"
    );
    let (_dir, mut state) = designed();
    assert_eq!(
        drop_on(&mut state, "personnes", over("personnes"), RIGHT),
        "general h(arbre 140, proprietes 530, personnes 330)"
    );
}

/// A split in a tab is taken by its title; it does not go inside itself, nor a stack in another.
#[test]
fn containers_moved() {
    let (_dir, mut state) = directory();
    drop_on(&mut state, "arbre", over("personnes"), (400.0, 795.0));
    let layout = ChildrenLayout::Tabs;
    let container = "split-1".to_owned();
    arrange(&mut state, ArrangeIntent::SetLayout { container, layout });
    let whole = "split-1 t(principal h(personnes 650, proprietes 350)!, arbre)";
    assert_eq!(shown(&state), whole);
    assert_eq!(mark(&state, "principal", over("personnes"), LEFT), None);
    assert_eq!(mark(&state, "principal", over("personnes"), MIDDLE), None);
    assert_eq!(
        drop_on(&mut state, "principal", title("arbre"), RIGHT),
        "split-1 t(arbre, principal h(personnes 650, proprietes 350)!)"
    );

    let (_dir, state) = designed();
    assert_eq!(mark(&state, "fiches", over("arbre"), MIDDLE), None);
    assert!(mark(&state, "fiches", over("arbre"), BOTTOM).is_some());
}

/// Scenario "Pile fondue dans une autre": the stack left follows the selection if one of them did.
#[test]
fn stack_merged_into_another() {
    for (outer, inner) in [(false, true), (true, false), (false, false)] {
        let (_dir, mut state) = designed();
        configure(&mut state, |app| {
            let split = app["window"]["content"].take();
            let mut fiches = split["children"][1].clone();
            fiches["followSelection"] = json!(inner);
            let empty = json!({ "_type_": "View", "id": "b", "widget": { "_type_": "Empty" } });
            let right = json!({ "_type_": "Split", "id": "droite", "direction": "vertical",
                "children": [ empty, fiches ] });
            app["window"]["content"] = json!({ "_type_": "TabStack", "id": "pile",
                "followSelection": outer, "children": [ split["children"][0], right ] });
        });
        assert_eq!(
            drop_on(&mut state, "b", title("arbre"), RIGHT),
            "pile t(arbre, b!, personnes, proprietes)"
        );
        assert_eq!(
            content(&state)["followSelection"] == json!(true),
            outer || inner
        );
    }
}

/// Scenarios "Place sans effet" and "Côté marqué", then the other marks.
#[test]
fn places_marked() {
    let (_dir, state) = directory();
    let of = |held, target, at| mark(&state, held, target, at);
    assert_eq!(of("proprietes", over("personnes"), RIGHT), None);
    for at in [LEFT, RIGHT, BOTTOM, MIDDLE] {
        assert_eq!(of("proprietes", over("proprietes"), at), None);
    }
    assert_eq!(of("arbre", over("personnes"), (5.0, 300.0)), None);
    let half = Area {
        right: 400.0,
        ..OVER
    };
    assert_eq!(of("proprietes", over("personnes"), LEFT), Some(half));
    assert_eq!(of("proprietes", over("personnes"), MIDDLE), Some(OVER));
    let band = Area {
        top: 640.0,
        ..WINDOW
    };
    assert_eq!(of("arbre", over("personnes"), (400.0, 795.0)), Some(band));

    let (_dir, state) = designed();
    let bar = Area {
        left: 596.0,
        ..OVER
    };
    assert_eq!(mark(&state, "arbre", title("personnes"), RIGHT), Some(bar));
    // Its own title, and the near side of its neighbour's.
    assert_eq!(mark(&state, "personnes", title("personnes"), RIGHT), None);
    assert_eq!(mark(&state, "personnes", title("proprietes"), LEFT), None);
    assert_eq!(mark(&state, "personnes", over("personnes"), MIDDLE), None);
}

/// Scenarios "Vue gardée" and "Une seule transaction".
#[test]
fn view_kept_when_moved() {
    let (dir, mut state) = directory();
    let written = std::fs::read(dir.path().join("app.json")).expect("read");
    filter(&mut state, "dup");
    let flip = Intent::view_config("personnes", ViewConfigIntent::Flip);
    state.dispatch(flip);
    let typed = ViewConfigIntent::Id("gens".into());
    state.dispatch(Intent::view_config("personnes", typed));
    assert_eq!(band_title(&state, "personnes"), "personnes *");
    let before = revision(editor(&mut state));
    drop_on(&mut state, "personnes", over("proprietes"), BOTTOM);
    assert_eq!(revision(editor(&mut state)), before + 1);
    assert_eq!(band_title(&state, "personnes"), "personnes *");
    assert_eq!(filter_text(&state), "dup");
    let now = std::fs::read(dir.path().join("app.json")).expect("read");
    assert_eq!(now, written);
}

/// The title of a tab follows its content.
#[test]
fn title_moved_with_its_content() {
    let (_dir, mut state) = designed();
    configure(&mut state, |app| {
        app["window"]["content"]["children"][1]["children"][0]["title"] = json!("annuaire-titre");
    });
    drop_on(&mut state, "personnes", over("arbre"), MIDDLE);
    let titles = state.tab_titles("onglets-1");
    assert_eq!(titles[0], "arbre");
    assert_ne!(titles[1], "personnes");
}

/// Scenario "Disposition non modifiable", then out of the design mode and with one view.
#[test]
fn nothing_held() {
    let (_dir, mut state) = directory();
    assert!(state.moves_contents("arbre"));
    let place = state.drop_content("arbre", over("proprietes"), RIGHT, WINDOW);
    let (_, intent) = place.expect("a place");
    click(&mut state, "personnes", "Dupont");
    type_first_name(&mut state, "proprietes", "Jeanne");
    assert!(!state.moves_contents("arbre"));
    assert_eq!(mark(&state, "arbre", over("proprietes"), RIGHT), None);
    let before = shown(&state);
    state.dispatch(intent);
    assert_eq!(shown(&state), before);
    state.dispatch(Intent::form("proprietes", FormIntent::Cancel));

    for view in ["proprietes", "personnes"] {
        super::arrange::remove(&mut state, view);
    }
    assert_eq!(shown(&state), "arbre");
    assert!(!state.moves_contents("arbre"));

    let (dir, _state) = directory();
    assert!(!open_dir(&dir).moves_contents("arbre"));
    // A place that is not there any more.
    let (_dir, mut state) = designed();
    show(&mut state, "fiches", "proprietes");
    let to = crate::ContentPlace::Into {
        container: "nulle".into(),
        index: 0,
    };
    let content = "arbre".to_owned();
    let before = shown(&state);
    arrange(&mut state, ArrangeIntent::MoveContent { content, to });
    assert_eq!(shown(&state), before);
}

/// Scenario "Titre en haut de la fenêtre": a title is not the edge of the window.
#[test]
fn title_at_the_top_of_the_window() {
    let (_dir, mut state) = designed();
    let area = Area {
        top: 0.0,
        bottom: 24.0,
        ..OVER
    };
    let tab = "proprietes";
    let target = DropTarget::Title { tab, area };
    assert_eq!(
        drop_on(&mut state, "personnes", target, (590.0, 4.0)),
        "general h(arbre 200, fiches t(proprietes, personnes!) 800)"
    );
}

/// Scenario "Tailles de l'utilisateur": those of the split left, of which a child is now in a new
/// split, then those of the split above.
#[test]
fn shares_of_the_user_kept_around() {
    let (dir, mut state) = directory();
    drop_on(&mut state, "proprietes", over("arbre"), RIGHT);
    save_design(&mut state);
    let mut state = open_dir(&dir);
    resize(&mut state, "general", &[0.5, 0.25, 0.25]);
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(
        drop_on(&mut state, "personnes", over("arbre"), BOTTOM),
        "general h(split-1 v(arbre 500, personnes 500) 670, proprietes 330)"
    );

    let (dir, _state) = directory();
    let mut state = open_dir(&dir);
    resize(&mut state, "general", &[0.4, 0.6]);
    state.dispatch(Intent::ToggleDesign);
    assert_eq!(
        drop_on(&mut state, "proprietes", over("personnes"), BOTTOM),
        "general h(arbre 400, split-1 v(personnes 500, proprietes 500) 600)"
    );
}

/// Scenario "Pas de split imbriqué".
#[test]
fn no_split_in_another_of_the_same_direction() {
    let (_dir, mut state) = directory();
    drop_on(&mut state, "proprietes", over("personnes"), BOTTOM);
    // What is left of `general` is already a vertical split.
    assert_eq!(
        drop_on(&mut state, "arbre", over("personnes"), (400.0, 795.0)),
        "split-1 v(personnes 340, proprietes 330, arbre 330)"
    );
    assert_eq!(
        drop_on(&mut state, "arbre", over("personnes"), LEFT),
        "split-1 v(split-2 h(arbre 500, personnes 500) 510, proprietes 490)"
    );
    // `split-3`, in `split-2`, then takes its place in `split-1`, which gets its children.
    add(&mut state, "arbre", Side::Below);
    assert_eq!(
        shown(&state),
        "split-1 v(split-2 h(split-3 v(arbre 500, vue-1 500) 500, personnes 500) 510, \
         proprietes 490)"
    );
    assert_eq!(
        drop_on(&mut state, "personnes", over("proprietes"), BOTTOM),
        "split-1 v(arbre 190, vue-1 190, proprietes 370, personnes 250)"
    );
}

// --- From a window to another ---

const CARDS: Option<&str> = Some("fiches");

/// Scenario "Place dans une autre fenêtre", then the two other levels: a title, and the edge.
#[test]
fn dropped_in_another_window() {
    let (_dir, mut state) = with_cards(|_| {});
    let half = Area {
        right: 400.0,
        ..OVER
    };
    assert_eq!(
        mark(&state, "personnes", over("proprietes"), LEFT),
        Some(half)
    );
    let before = revision(editor(&mut state));
    drop_on(&mut state, "personnes", over("proprietes"), LEFT);
    assert_eq!(revision(editor(&mut state)), before + 1);
    assert_eq!(shown(&state), "arbre");
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 h(personnes 500, proprietes 500)"
    );

    let (_dir, mut state) = with_cards(|_| {});
    drop_on(&mut state, "personnes", over("proprietes"), MIDDLE);
    assert_eq!(
        shown_in(&state, "fiches"),
        "onglets-1 t(proprietes, personnes!)"
    );
    drop_on(&mut state, "arbre", title("personnes"), LEFT);
    assert_eq!(shown(&state), "");
    assert_eq!(
        shown_in(&state, "fiches"),
        "onglets-1 t(proprietes, arbre!, personnes)"
    );
    // Along the edge of the window, whatever it holds; the stack goes back as a whole.
    drop_on(&mut state, "arbre", over("arbre"), (400.0, 795.0));
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 v(onglets-1 t(proprietes, personnes!) 500, arbre 500)"
    );
    assert_eq!(
        drop_on(&mut state, "onglets-1", DropTarget::Window(None), MIDDLE),
        "onglets-1 t(proprietes, personnes!)"
    );
    assert_eq!(shown_in(&state, "fiches"), "arbre");
}

/// Scenario "Fenêtre vide"; a window that has a content is not a place as a whole.
#[test]
fn dropped_in_an_empty_window() {
    let (_dir, mut state) = with_cards(|app| {
        let window = app["windows"][0].as_object_mut().expect("window");
        window.remove("content");
    });
    let window = DropTarget::Window(CARDS);
    assert_eq!(mark(&state, "personnes", window, MIDDLE), Some(WINDOW));
    assert_eq!(
        mark(&state, "personnes", DropTarget::Window(None), MIDDLE),
        None
    );
    assert_eq!(drop_on(&mut state, "personnes", window, MIDDLE), "arbre");
    assert_eq!(shown_in(&state, "fiches"), "personnes");
    assert_eq!(mark(&state, "arbre", window, MIDDLE), None);
}

/// Scenario "Seule vue de sa fenêtre", which can go to the other one while it is open.
#[test]
fn only_view_of_a_window_held() {
    let (_dir, state) = with_cards(|_| {});
    assert!(state.moves_contents("proprietes"));
    for at in [LEFT, RIGHT, BOTTOM, MIDDLE, (995.0, 300.0)] {
        assert_eq!(mark(&state, "proprietes", over("proprietes"), at), None);
    }
    assert!(mark(&state, "proprietes", over("arbre"), BOTTOM).is_some());

    let only = |app: &mut serde_json::Value| {
        let tree = app["window"]["content"]["children"][0].take();
        app["window"]["content"] = tree;
    };
    let (_dir, state) = with_cards(only);
    assert!(state.moves_contents("arbre"));
    let (_dir, state) = with_cards(|app| {
        only(app);
        closed_at_start(app);
    });
    assert!(!state.moves_contents("arbre"));
}
