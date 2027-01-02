//! Tests of the windows beside the main one in design mode (specifications `secondary-windows`
//! and `layout-editor`), on the directory whose form is in the window `fiches`.

use ortelia_model::value::OwnedValue;
use serde_json::{Value as Json, json};

use super::arrange::{
    add, arrange, levels, menu, release, remove, resize, selected_label, set_language, shown,
    text_of,
};
use super::configuration::{configure, configured, reasons, revision};
use super::start::save_design;
use super::tab_stacks::filter;
use super::view_config::{
    apply, choose as choose_kind, flip, settings, share, title as band_title, type_id,
};
use super::*;
use crate::test_support::{
    closed_at_start, directory_with_cards, open_windows, outline, presentation_of,
};
use crate::tests::config_paths::{At, add as add_row, link, type_at};
use crate::tests::creator::create_text;
use crate::tests::design_config::{add_element, press_element, select_element};
use crate::tests::label_editor::{row_with, type_label};
use crate::tests::model_editor::{attr, form_intent, select};
use crate::tests::secondary_windows::never_opened;
use crate::{ArrangeIntent, ChildrenLayout, MenuNode, SharedWith, Side, ViewKind, WindowGeometry};

/// The directory with its window `fiches`, its `app.json` changed by `edit`, in design mode.
pub(super) fn with_cards(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = directory_with_cards(edit);
    let state = enter(&dir);
    (dir, state)
}

/// Deletes the window `fiches`, the action that opens it and its entry.
fn without_cards(app: &mut Json) {
    app.as_object_mut().expect("application").remove("windows");
    let menu = &mut app["window"]["menu"][0]["entries"];
    menu.as_array_mut().expect("entries").remove(1);
    let actions = &mut app["actions"]["items"];
    actions.as_array_mut().expect("actions").pop();
}

/// The layout of the window `window`, as [`text_of`] writes it; empty without content.
pub(super) fn shown_in(state: &AppState, window: &str) -> String {
    let windows = state.windows();
    let found = windows.iter().find(|shown| shown.id == window);
    let window = found.unwrap_or_else(|| panic!("{window} is not open"));
    window.content.map(text_of).unwrap_or_default()
}

/// The intent of the entry at the end of `path`, the labels of its submenus and its own, in the
/// menu of the view `view`.
fn entry_at(state: &AppState, view: &str, path: &[&str]) -> Intent {
    fn find(nodes: &[MenuNode<'_>], path: &[&str]) -> Option<Intent> {
        nodes.iter().find_map(|node| match node {
            MenuNode::Menu { label, entries, .. } if label == path[0] => find(entries, &path[1..]),
            MenuNode::Item {
                label,
                intent,
                enabled: true,
                ..
            } if path == [*label] => Some(intent.clone()),
            _ => None,
        })
    }
    let nodes = state.context_menu(view, None);
    find(&nodes, path).unwrap_or_else(|| panic!("no entry {path:?}"))
}

/// Chooses this entry, a gesture that the preview follows.
fn choose(state: &mut AppState, view: &str, path: &[&str]) {
    let intent = entry_at(state, view, path);
    editor(state).prepare();
    state.dispatch(intent);
    state.prepare();
    assert_eq!(reasons(state), [""; 0]);
}

/// Scenarios "Entrée en mode design" and "Vue d'une fenêtre secondaire".
#[test]
fn views_of_another_window_arranged() {
    let (_dir, mut state) = with_cards(|_| {});
    assert_eq!(open_windows(&state), ["fiches"]);
    for view in ["arbre", "personnes", "proprietes"] {
        assert!(state.view_band(view).is_some(), "{view}");
        assert!(state.moves_contents(view), "{view}");
    }
    assert_eq!(
        levels(&state, "proprietes"),
        ["Vue : proprietes", "Fenêtre : Fiches", "Fenêtres"]
    );
    set_language(&mut state, "en");
    assert_eq!(
        levels(&state, "proprietes"),
        ["View: proprietes", "Window: Cards", "Windows"]
    );
    state.dispatch(Intent::ToggleDesign);
    assert!(state.view_band("proprietes").is_none());
    assert_eq!(menu(&state, "proprietes"), [""; 0]);
}

/// While the preview is not up to date, a view of any window gives the reason.
#[test]
fn reason_in_another_window() {
    let (_dir, mut state) = with_cards(|_| {});
    configure(&mut state, |json| json["window"]["width"] = json!(5));
    assert!(state.preview_stale().is_some());
    assert_eq!(menu(&state, "proprietes"), menu(&state, "arbre"));
    assert_eq!(levels(&state, "proprietes").len(), 2);
}

/// The gestures on the contents of a window beside the main one, which does not change.
#[test]
fn another_window_arranged() {
    let (_dir, mut state) = with_cards(|_| {});
    let main = shown(&state);
    add(&mut state, "proprietes", Side::Right);
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 h(proprietes 500, vue-1 500)"
    );
    // The view added shows its configuration.
    assert!(state.view_config("vue-1").is_some());
    let split = || "split-1".to_owned();
    resize(&mut state, "split-1", &[0.3, 0.7]);
    release(&mut state, "split-1");
    arrange(&mut state, ArrangeIntent::Reverse { split: split() });
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 h(vue-1 700, proprietes 300)"
    );
    arrange(&mut state, ArrangeIntent::Equalize { split: split() });
    let layout = ChildrenLayout::Tabs;
    let container = split();
    arrange(&mut state, ArrangeIntent::SetLayout { container, layout });
    let beside = "proprietes".to_owned();
    arrange(&mut state, ArrangeIntent::AddTab { beside });
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 t(vue-1, proprietes, vue-2!)"
    );
    let tab = "vue-2".to_owned();
    arrange(
        &mut state,
        ArrangeIntent::MoveTab {
            tab,
            forward: false,
        },
    );
    remove(&mut state, "vue-1");
    assert_eq!(shown_in(&state, "fiches"), "split-1 t(vue-2!, proprietes)");
    assert_eq!(shown(&state), main);
}

/// Scenario "Dernière vue d'une fenêtre secondaire", then a view put back.
#[test]
fn last_view_of_another_window() {
    let (_dir, mut state) = with_cards(|_| {});
    let main = shown(&state);
    assert_eq!(state.first_view_button(Some("fiches")), None);
    remove(&mut state, "proprietes");
    assert_eq!(shown_in(&state, "fiches"), "");
    assert_eq!(configured(&state)["windows"][0]["content"], Json::Null);
    assert_eq!(
        outline(&state.window_menu(Some("fiches"))),
        [
            "Fenêtre : Fiches",
            "  Garder cette taille [off]",
            "  Configurer…",
            "Fenêtres",
            "  Fiches",
            "  ---",
            "  Ajouter une fenêtre"
        ]
    );
    let button = state.first_view_button(Some("fiches")).expect("a button");
    assert!(button.enabled);
    let intent = button.intent;
    state.dispatch_from(Some("fiches"), intent);
    assert_eq!(shown_in(&state, "fiches"), "vue-1");
    assert_eq!(shown(&state), main);
}

/// Scenario "Taille d'une fenêtre secondaire".
#[test]
fn size_of_another_window_kept() {
    let (_dir, mut state) = with_cards(|_| {});
    let keep = ["Fenêtre : Fiches", "Garder cette taille"];
    assert!(menu(&state, "proprietes").contains(&"  Garder cette taille [off]".into()));
    let geometry = WindowGeometry {
        width: 640.0,
        height: 480.0,
        position: None,
    };
    let window = "fiches".to_owned();
    state.dispatch(Intent::SecondaryWindowChanged { window, geometry });
    choose(&mut state, "proprietes", &keep);
    let app = configured(&state);
    let size = |window: &Json| (window["width"].clone(), window["height"].clone());
    assert_eq!(size(&app["windows"][0]), (json!(640), json!(480)));
    assert_eq!(size(&app["window"]), (json!(1000), json!(700)));
    assert!(menu(&state, "proprietes").contains(&"  Garder cette taille [off]".into()));
}

/// Scenario "Fenêtre secondaire configurée".
#[test]
fn another_window_configured() {
    let (_dir, mut state) = with_cards(|_| {});
    let configure = entry_at(&state, "proprietes", &["Fenêtre : Fiches", "Configurer…"]);
    editor(&mut state).prepare();
    state.dispatch(configure);
    assert_eq!(selected_label(&mut state), "Fenêtre : fiches");
}

// --- The windows of the menu ---

/// Scenarios "Fenêtre rouverte" and, for a window open, the demand of the first plan.
#[test]
fn window_opened_from_the_layout() {
    let (_dir, mut state) = with_cards(closed_at_start);
    let before = revision(editor(&mut state));
    for fronts in [0, 1] {
        choose(&mut state, "arbre", &["Fenêtres", "Fiches"]);
        let windows = state.windows();
        assert_eq!((windows.len(), windows[0].fronts), (1, fronts));
    }
    assert_eq!(revision(editor(&mut state)), before);
}

/// Scenario "Saisie dans une fenêtre fermée": the input of a window closed waits there, so the
/// window can still be opened; and while the preview is not up to date too.
#[test]
fn window_opened_while_nothing_can_be_arranged() {
    for is_busy in [true, false] {
        let (_dir, mut state) = with_cards(closed_at_start);
        if is_busy {
            click(&mut state, "personnes", "Dupont");
            type_first_name(&mut state, "proprietes", "Zoé");
        } else {
            configure(&mut state, |json| json["window"]["width"] = json!(5));
        }
        let lines = menu(&state, "arbre");
        assert!(
            lines.ends_with(&["Fenêtres", "  Fiches"].map(str::to_owned)),
            "{lines:?}"
        );
        let open = entry_at(&state, "arbre", &["Fenêtres", "Fiches"]);
        state.dispatch(open);
        assert_eq!(open_windows(&state), ["fiches"]);
    }
}

/// Scenarios "Première fenêtre" and "Première vue de la fenêtre".
#[test]
fn window_added() {
    let (_dir, mut state) = directory();
    let main = shown(&state);
    choose(&mut state, "arbre", &["Fenêtres", "Ajouter une fenêtre"]);
    assert_eq!(
        configured(&state)["windows"],
        json!([ { "id": "fenetre-1" } ])
    );
    assert_eq!(shown_in(&state, "fenetre-1"), "");
    assert_eq!(state.windows()[0].title, "fenetre-1");
    assert_eq!(never_opened(editor(&mut state)), ["fenetre-1"]);
    let intent = state
        .first_view_button(Some("fenetre-1"))
        .expect("a button")
        .intent;
    state.dispatch_from(Some("fenetre-1"), intent);
    assert_eq!(shown_in(&state, "fenetre-1"), "vue-1");
    assert!(state.view_config("vue-1").is_some());
    assert_eq!(shown(&state), main);
    // The first free number, in the language of the application.
    set_language(&mut state, "en");
    choose(&mut state, "arbre", &["Windows", "Add a window"]);
    assert_eq!(open_windows(&state), ["fenetre-1", "window-1"]);
}

/// The gestures of the second window of the walkthrough of the weather network
/// (`docs/guide-utilisation.md`), on the directory: added and filled in the main window, set in the
/// window of design, opened by an entry of the menu, then found again as its description tells.
#[test]
fn second_window_of_the_walkthrough() {
    let (dir, mut state) = directory();
    choose(
        &mut state,
        "personnes",
        &["Fenêtres", "Ajouter une fenêtre"],
    );
    let first = state.first_view_button(Some("fenetre-1"));
    let first = first.expect("a button").intent;
    state.dispatch_from(Some("fenetre-1"), first);
    choose_kind(&mut state, "vue-1", ViewKind::Table);
    type_id(&mut state, "vue-1", "liste");
    share(&mut state, "vue-1", SharedWith::Channel("personne".into()));
    apply(&mut state, "vue-1");
    add(&mut state, "liste", Side::Below);
    choose_kind(&mut state, "vue-1", ViewKind::Form);
    type_id(&mut state, "vue-1", "fiche");
    share(&mut state, "vue-1", SharedWith::Channel("personne".into()));
    apply(&mut state, "vue-1");

    let editor = editor(&mut state);
    select(editor, "Fenêtre : fenetre-1");
    type_at(editor, At::Shown, "Identifiant", "fenetre-liste");
    create_text(editor, At::Shown, "Titre", "titre-liste");
    type_at(editor, At::Shown, "Largeur", "900");
    type_at(editor, At::Shown, "Hauteur", "700");
    let attr = attr(editor, "SecondaryWindow", "openAtStart");
    let value = OwnedValue::Bool(true);
    form_intent(editor, FormIntent::Set { attr, value });
    form_intent(editor, FormIntent::Apply);
    assert_eq!(never_opened(editor), ["fenetre-liste"]);

    select(editor, "Actions");
    add_row(editor, "items", 0, "OpenWindow");
    let line = row_with(editor, "Identifiant", "");
    type_label(editor, line, "Identifiant", "ouvrir-liste");
    link(editor, At::Shown, "Fenêtre", "Fenêtre : fenetre-liste");
    form_intent(editor, FormIntent::Apply);
    select(editor, "Fenêtre");
    press_element(editor, |buttons| buttons.menu_bar.as_ref()?.intent.clone());
    select_element(editor, "Menu : menu-affichage");
    add_element(editor, "Entrée d'action");
    link(editor, At::Shown, "Action", "Action : ouvrir-liste");
    form_intent(editor, FormIntent::Apply);
    assert_eq!(never_opened(editor), [""; 0]);
    crate::tests::config_paths::follow(&mut state);
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(open_windows(&state), ["fenetre-liste"]);
    save_design(&mut state);

    let state = open_dir(&dir);
    let window = &state.windows()[0];
    assert_eq!((window.id, window.title), ("fenetre-liste", "Essai"));
    assert_eq!(
        (window.geometry.width, window.geometry.height),
        (900.0, 700.0)
    );
    assert_eq!(
        window.content.map(text_of).unwrap_or_default(),
        "split-1 v(liste 500, fiche 500)"
    );
    let menu = outline(&state.menu_bar().expect("the bar"));
    assert!(menu.contains(&"  Essai".to_owned()), "{menu:?}");
}

// --- Another window for a content ---

/// Scenarios "Vers une fenêtre qui a un contenu" and "Vers une fenêtre fermée": the view keeps its
/// state, its settings and its title.
#[test]
fn moved_to_another_window() {
    let (_dir, mut state) = with_cards(closed_at_start);
    filter(&mut state, "dup");
    flip(&mut state, "personnes");
    type_id(&mut state, "personnes", "gens");
    flip(&mut state, "personnes");
    let before = revision(editor(&mut state));
    choose(
        &mut state,
        "personnes",
        &["Vue : personnes", "Déplacer vers", "Fiches"],
    );
    assert_eq!(revision(editor(&mut state)), before + 1);
    assert_eq!(shown(&state), "arbre");
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 h(proprietes 500, personnes 500)"
    );
    let Some(ViewRef::Table(people)) = state.view("personnes") else {
        panic!("a table")
    };
    assert_eq!(people.filter(), Some("dup"));
    assert_eq!(band_title(&state, "personnes"), "personnes *");
    // In the direction of the split: at its end, with the mean share.
    choose(
        &mut state,
        "arbre",
        &["Vue : arbre", "Déplacer vers", "Fiches"],
    );
    assert_eq!(shown(&state), "");
    assert_eq!(
        shown_in(&state, "fiches"),
        "split-1 h(proprietes 340, personnes 330, arbre 330)"
    );
    // Already open: asked at the front.
    assert_eq!(state.windows()[0].fronts, 1);
}

/// Scenario "Vers une nouvelle fenêtre", in one transaction; a split goes as a whole.
#[test]
fn moved_to_a_new_window() {
    let (_dir, mut state) = directory();
    let before = revision(editor(&mut state));
    choose(
        &mut state,
        "proprietes",
        &["Vue : proprietes", "Déplacer vers", "Nouvelle fenêtre"],
    );
    assert_eq!(revision(editor(&mut state)), before + 1);
    assert_eq!(shown(&state), "general h(arbre 200, personnes 800)");
    assert_eq!(shown_in(&state, "fenetre-1"), "proprietes");

    let (_dir, mut state) = directory();
    choose(
        &mut state,
        "proprietes",
        &["Split : principal", "Déplacer vers", "Nouvelle fenêtre"],
    );
    assert_eq!(shown(&state), "arbre");
    assert_eq!(
        shown_in(&state, "fenetre-1"),
        "principal h(personnes 650, proprietes 350)"
    );
}

/// Scenario "Dernière vue d'une fenêtre", then the way back to the empty window.
#[test]
fn only_view_of_a_window_moved() {
    let (_dir, mut state) = with_cards(|_| {});
    assert!(menu(&state, "proprietes").contains(&"    Nouvelle fenêtre [off]".into()));
    choose(
        &mut state,
        "proprietes",
        &["Vue : proprietes", "Déplacer vers", "Fenêtre principale"],
    );
    assert_eq!(shown_in(&state, "fiches"), "");
    assert_eq!(
        shown(&state),
        "general h(arbre 160, personnes 510, proprietes 330)"
    );
    choose(
        &mut state,
        "proprietes",
        &["Vue : proprietes", "Déplacer vers", "Fiches"],
    );
    assert_eq!(shown_in(&state, "fiches"), "proprietes");
    assert_eq!(shown(&state), "general h(arbre 240, personnes 760)");
}

// --- What the configuration edited adds and renames ---

/// Scenarios "Fenêtre créée dans la fenêtre de design", "Fenêtre renommée" and "Fenêtre
/// supprimée".
#[test]
fn windows_of_the_configuration_followed() {
    let (_dir, mut state) = with_cards(closed_at_start);
    configure(&mut state, |json| {
        json["windows"][0]["id"] = json!("details");
        json["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .iter_mut()
            .filter(|action| action["window"] == "fiches")
            .for_each(|action| action["window"] = json!("details"));
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(open_windows(&state), [""; 0]);
    let windows = |json: &mut Json| json["windows"].as_array_mut().expect("windows").clone();
    configure(&mut state, |json| {
        let mut all = windows(json);
        all.push(json!({ "id": "cartes" }));
        json["windows"] = json!(all);
    });
    assert_eq!(open_windows(&state), ["cartes"]);
    assert_eq!(configured(&state)["windows"][1], json!({ "id": "cartes" }));
    // Renamed while open.
    configure(&mut state, |json| json["windows"][1]["id"] = json!("plans"));
    assert_eq!(open_windows(&state), ["plans"]);
    configure(&mut state, |json| {
        let mut all = windows(json);
        all.pop();
        json["windows"] = json!(all);
    });
    assert_eq!(open_windows(&state), [""; 0]);
}

/// Scenario "Suppression abandonnée": a window closed comes back closed.
#[test]
fn window_back_from_the_file() {
    let (_dir, mut state) = with_cards(closed_at_start);
    configure(&mut state, without_cards);
    assert_eq!(state.preview_stale(), None);
    leave(&mut state);
    assert!(state.windows().is_empty());
    state.dispatch(Intent::window_action("ouvrir-fiches"));
    assert_eq!(open_windows(&state), ["fiches"]);
}

/// An application repaired opens the windows that it declares, as at its opening.
#[test]
fn windows_of_an_application_repaired() {
    let dir = directory_with_cards(|app| {
        closed_at_start(app);
        let mut second = app["windows"][0].clone();
        second["id"] = json!("ouverte");
        second["openAtStart"] = json!(true);
        second.as_object_mut().expect("window").remove("content");
        let windows = app["windows"].as_array_mut().expect("windows");
        windows.push(second);
        app["window"]["width"] = json!(5);
    });
    let mut state = open_dir(&dir);
    state.dispatch(Intent::Repair);
    state.prepare();
    assert!(state.preview_stale().is_some());
    configure(&mut state, |json| json["window"]["width"] = json!(1000));
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(open_windows(&state), ["ouverte"]);
}

/// Scenarios "Configuration changée" and "Configuration enregistrée": the window stays open, at its
/// place, with the state of its views, and its description is written as it was.
#[test]
fn windows_kept_by_the_preview() {
    let (dir, mut state) = with_cards(closed_at_start);
    let before: Json = serde_json::from_str(&read(&dir, "app.json")).expect("JSON");
    for _ in 0..2 {
        state.dispatch(Intent::window_action("ouvrir-fiches"));
    }
    let geometry = WindowGeometry {
        width: 700.0,
        height: 400.0,
        position: Some((1950.0, 80.0)),
    };
    let window = "fiches".to_owned();
    state.dispatch(Intent::SecondaryWindowChanged { window, geometry });
    click(&mut state, "personnes", "Dupont");
    let generation = state.generation();

    configure(&mut state, |json| {
        presentation_of(json, "Personne")["table"]["columns"][0]["width"] = json!(200);
    });
    assert_ne!(state.generation(), generation);
    let windows = state.windows();
    assert_eq!(windows.len(), 1);
    assert_eq!((windows[0].geometry, windows[0].fronts), (geometry, 1));
    let dupont = person(&state, "Dupont");
    assert_eq!(form(&state, "proprietes").object(), Some(dupont));

    save_design(&mut state);
    let after: Json = serde_json::from_str(&read(&dir, "app.json")).expect("JSON");
    assert_ne!(after, before);
    assert_eq!(after["windows"], before["windows"]);
}

/// A window whose opening at the start changes stays as the user left it; one removed goes.
#[test]
fn window_changed_and_removed() {
    let (_dir, mut state) = with_cards(|_| {});
    configure(&mut state, closed_at_start);
    assert_eq!(open_windows(&state), ["fiches"]);
    configure(&mut state, without_cards);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(open_windows(&state), [""; 0]);
}

/// Scenario "Nombre pris dans une autre fenêtre".
#[test]
fn identifier_of_another_window() {
    let (_dir, mut state) = with_cards(|app| {
        app["window"]["content"]["children"][0]["id"] = json!("vue-1");
        app["windows"][0]["content"]["id"] = json!("vue-2");
    });
    add(&mut state, "vue-1", Side::Right);
    assert!(state.view_band("vue-3").is_some());
}

/// A channel that only a view of another window still uses is kept, and can be joined again.
#[test]
fn channel_of_another_window() {
    let (_dir, mut state) = with_cards(|app| {
        let tree = app["window"]["content"]["children"][0].take();
        app["window"]["content"] = tree;
    });
    flip(&mut state, "arbre");
    share(&mut state, "arbre", SharedWith::Nobody);
    apply(&mut state, "arbre");
    assert_eq!(
        configured(&state)["channels"],
        json!([ { "id": "personne" } ])
    );
    flip(&mut state, "arbre");
    let selection = settings(&state, "arbre")
        .selection
        .as_ref()
        .expect("a selection");
    let choices: Vec<_> = (selection.choices.iter())
        .map(|choice| &choice.value)
        .collect();
    assert!(
        choices.contains(&&SharedWith::Channel("personne".into())),
        "{choices:?}"
    );
}

/// Scenario "Vue d'une autre fenêtre": its selection can be shared, and its table gets the channel.
#[test]
fn selection_shared_between_windows() {
    let (_dir, mut state) = with_cards(|app| {
        for view in app["window"]["content"]["children"]
            .as_array_mut()
            .expect("views")
        {
            let widget = view["widget"].as_object_mut().expect("a widget");
            for key in ["send", "receive", "followSelection"] {
                widget.remove(key);
            }
        }
        app["windows"][0]["content"]["widget"] = json!({ "_type_": "Empty" });
        app.as_object_mut().expect("application").remove("channels");
    });
    flip(&mut state, "proprietes");
    choose_kind(&mut state, "proprietes", ViewKind::Form);
    share(
        &mut state,
        "proprietes",
        SharedWith::View("personnes".into()),
    );
    apply(&mut state, "proprietes");
    let app = configured(&state);
    assert_eq!(app["channels"], json!([ { "id": "selection" } ]));
    let table = &app["window"]["content"]["children"][1]["widget"];
    assert_eq!(
        (&table["send"], &table["receive"]),
        (&json!("selection"), &json!(["selection"]))
    );
    let form = &app["windows"][0]["content"]["widget"];
    assert_eq!(form["receive"], json!(["selection"]));
}
