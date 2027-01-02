//! Tests of the windows beside the main one in the interface (specification `secondary-windows`).
//!
//! Without more, egui draws them inside the main window, and the nodes of both are in one tree.
//! For what depends on the native window (its cross, its keys, its size), [`NativeWindows`] plays
//! the part of eframe: each window has its own input.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use egui::{
    Event, Key, Modifiers, Pos2, RawInput, Rect, Role, Vec2, ViewportCommand, ViewportEvent,
    ViewportInfo,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{FormIntent, TableIntent, ViewRef, WindowGeometry};
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::OrteliaApp;
use crate::content_drag::ContentDrag;
use crate::file_dialog::ScriptedChooser;
use crate::tests::{WINDOW, cell, directory_copy, edited, field_intent, lock_app_tests, show};

// --- The application ---

/// The directory whose form of a person is in the window `fiches`, open at the start, of title
/// `Fiches`, 600 × 500 points, its `app.json` changed by `edit`. Ctrl+S saves everything.
pub(crate) fn with_cards(edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = directory_copy();
    edited(&dir, "app.json", |app| {
        let labels = app["labels"]["items"].as_array_mut().expect("labels");
        for (key, text) in [("fiches-titre", "Fiches"), ("menu-affichage", "Affichage")] {
            let texts: Vec<Json> = (["fr", "en"].iter())
                .map(|lang| json!({ "lang": lang, "text": text }))
                .collect();
            labels.push(json!({ "_type_": "TextLabel", "key": key, "texts": texts }));
        }
        let content = &mut app["window"]["content"];
        let views = content["children"][1]["children"].take();
        content["children"][1] = views[0].clone();
        let mut form = views[1].clone();
        form.as_object_mut().expect("a view").remove("weight");
        let item = |action: &str| json!({ "_type_": "Item", "action": action });
        app["window"]["menu"] = json!([ { "_type_": "Menu", "label": "menu-affichage",
            "entries": [ item("enregistrer"), item("ouvrir-fiches") ] } ]);
        let actions = app["actions"]["items"].as_array_mut().expect("actions");
        actions.push(json!({ "_type_": "SaveAll", "id": "enregistrer", "shortcut": "Ctrl+S" }));
        actions.push(json!({ "_type_": "OpenWindow", "id": "ouvrir-fiches", "window": "fiches" }));
        app["windows"] = json!([ { "id": "fiches", "title": "fiches-titre", "width": 600,
            "height": 500, "openAtStart": true, "content": form } ]);
        edit(app);
    });
    let mut state = AppState::open(&dir.path().join("app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    (dir, state)
}

/// The window `fiches` shows a table of the persons, which has the action of deletion.
fn table_of_persons(app: &mut Json) {
    let delete = json!({ "_type_": "Item", "action": "supprimer-personne" });
    app["windows"][0]["content"] = json!({ "_type_": "View", "id": "liste", "widget": {
        "_type_": "Table", "data": "/annuaire/personnes", "contextMenu": [ delete ] } });
}

fn type_first_name(state: &mut AppState, name: &str) {
    let typed = field_intent(state, "Prénom", |form, field| {
        form.type_intent(field, name.into())
    });
    state.dispatch_from(Some("fiches"), typed);
}

/// A harness of the whole application.
fn application(state: AppState) -> Harness<'static, OrteliaApp> {
    let builder = Harness::builder().with_size(WINDOW);
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness
}

/// The window `title` drawn inside the main one.
fn embedded<'a, State>(harness: &'a Harness<'_, State>, title: &'a str) -> egui_kittest::Node<'a> {
    harness.get_by_role_and_label(Role::Window, title)
}

// --- Drawn inside the main window ---

/// Scenario "Contenu dans les tests".
#[test]
fn content_of_the_window() {
    let _lock = lock_app_tests();
    let (_dir, state) = with_cards(|_| {});
    let harness = application(state);
    let window = embedded(&harness, "Fiches");
    window.get_by_role(Role::Form);
    for role in [Role::Tree, Role::Form] {
        assert_eq!(harness.query_all_by_role(role).count(), 1, "{role:?}");
    }
    harness.get_by_role_and_label(Role::ColumnHeader, "Nom");
    assert!(window.query_by_role(Role::Tree).is_none());
    assert!(window.query_by_role(Role::ColumnHeader).is_none());
}

/// Scenario "Barres de la fenêtre principale".
#[test]
fn bars_in_the_main_window_alone() {
    let _lock = lock_app_tests();
    let (_dir, mut state) = with_cards(|_| {});
    state = show(state, "Dupont");
    let typed = field_intent(&state, "Nom", |form, field| {
        form.type_intent(field, String::new())
    });
    state.dispatch_from(Some("fiches"), typed);
    state.dispatch_from(
        Some("fiches"),
        Intent::form("proprietes", FormIntent::Apply),
    );
    let harness = application(state);
    let window = embedded(&harness, "Fiches");
    // The form has its own count of errors, a text and not a button.
    for label in ["Affichage", "✖ 1 erreur"] {
        let buttons = |role| harness.query_all_by_role_and_label(role, label).count();
        assert_eq!(buttons(Role::Button), 1, "{label}");
        let inside = window.query_all_by_role_and_label(Role::Button, label);
        assert_eq!(inside.count(), 0, "{label}");
    }
}

/// An empty window: nothing in it, and nothing fails.
#[test]
fn window_without_content() {
    let _lock = lock_app_tests();
    let (_dir, state) = with_cards(|app| {
        app["windows"][0]
            .as_object_mut()
            .expect("a window")
            .remove("content");
    });
    let harness = application(state);
    assert_eq!(
        embedded(&harness, "Fiches")
            .query_all_by_role(Role::Form)
            .count(),
        0
    );
}

/// Scenario "Autres fenêtres en attente": the dialog is over `fiches`, and the widgets of the main
/// window are disabled, its menu bar too.
#[test]
fn main_window_waits_for_the_dialog_of_another() {
    let _lock = lock_app_tests();
    let (_dir, mut state) = with_cards(table_of_persons);
    state = show(state, "Dupont");
    let row = TableIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    state.dispatch_from(Some("fiches"), Intent::table("liste", row));
    let delete = Intent::action("liste", "supprimer-personne");
    state.dispatch_from(Some("fiches"), delete);
    assert_eq!(state.dialog_window(), Some("fiches"));
    let mut harness = application(state);
    assert_eq!(harness.query_all_by_label("Annuler").count(), 1);
    let disabled = |harness: &Harness<'_, OrteliaApp>, label: &str| {
        (harness.get_by_label(label).accesskit_node()).is_disabled()
    };
    assert!(disabled(&harness, "Affichage"));
    harness.get_by_label("Annuler").click();
    harness.run();
    assert!(harness.state().state.dialog().is_none());
    assert!(!disabled(&harness, "Affichage"));
}

/// The dialog of the system asked from `fiches` is not attached to the main window.
#[test]
fn file_dialog_of_another_window() {
    let _lock = lock_app_tests();
    let (dir, state) = with_cards(|app| {
        let actions = app["actions"]["items"].as_array_mut().expect("actions");
        actions.push(json!({ "_type_": "OpenSource", "id": "ouvrir", "source": "personnes" }));
        let menu = app["window"]["menu"][0]["entries"].as_array_mut();
        menu.expect("a menu")
            .push(json!({ "_type_": "Item", "action": "ouvrir" }));
    });
    let state = show(state, "Dupont");
    let chooser = ScriptedChooser::default();
    let script = chooser.clone();
    let mut harness = Harness::builder().with_size(WINDOW).build_eframe(|_cc| {
        OrteliaApp::with_system(state, Box::new(chooser), crate::default_opener())
    });
    let ask = Intent::window_action("ouvrir");
    for window in [None, Some("fiches")] {
        let state = &mut harness.state_mut().state;
        state.dispatch_from(window, ask.clone());
        let id = state.file_request().expect("a request").id;
        harness.run();
        // Scenario "Fenêtre qui attend un fichier": nothing else keeps the user from changing
        // what the file will replace.
        let form = embedded(&harness, "Fiches").get_by_role(Role::Form);
        let fields: Vec<_> = form.query_all_by_role(Role::TextInput).collect();
        assert!(!fields.is_empty());
        assert!(
            fields
                .iter()
                .all(|field| field.accesskit_node().is_disabled()),
            "{window:?}"
        );
        // A file that is not one of data, the second time: its error is told where it was asked.
        let path = window.map(|_| dir.path().join("app.json"));
        script.0.borrow_mut().answers.push_back((id, path));
        harness.run();
    }
    assert_eq!(script.0.borrow().attached, [true, false]);
    let state = &harness.state().state;
    assert!(state.dialog().is_some());
    assert_eq!(state.dialog_window(), Some("fiches"));
}

// --- Native windows ---

/// The height of the title bar of a window placed on the screen.
pub(crate) const TITLE_BAR: f32 = 30.0;

/// A window of inside `inside`, with its title bar.
pub(crate) fn with_title_bar(inside: Rect) -> Rect {
    Rect::from_min_max(inside.min - egui::vec2(0.0, TITLE_BAR), inside.max)
}

/// What the system gives to a window at its next frame, and what its builder asked.
#[derive(Default)]
pub(crate) struct Native {
    pub(crate) events: Vec<Event>,
    close: bool,
    size: Option<Vec2>,
    position: Option<Pos2>,
    asked_size: Vec2,
    /// Its inside on the screen; `None`: the system does not tell it.
    pub(crate) inside: Option<Rect>,
    /// Another window has the focus.
    pub(crate) is_behind: bool,
}

/// Plays the part of eframe for the windows beside the main one: runs each in its own viewport,
/// with its own input, by its title.
#[derive(Clone, Default)]
pub(crate) struct NativeWindows(Rc<RefCell<HashMap<String, Native>>>);

impl NativeWindows {
    /// Installed for the thread of the test.
    pub(crate) fn install(&self, ctx: &egui::Context) {
        let windows = self.0.clone();
        ctx.set_embed_viewports(false);
        egui::Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
            let title = viewport.builder.title.clone().unwrap_or_default();
            let mut info = ViewportInfo {
                title: Some(title.clone()),
                ..Default::default()
            };
            let input = {
                let mut windows = windows.borrow_mut();
                let native = windows.entry(title.clone()).or_default();
                native.asked_size = viewport.builder.inner_size.unwrap_or_default();
                if std::mem::take(&mut native.close) {
                    info.events.push(ViewportEvent::Close);
                }
                let size = native.size.unwrap_or(native.asked_size);
                info.inner_rect = native.inside;
                info.outer_rect = (native.position.map(|at| Rect::from_min_size(at, size)))
                    .or(native.inside.map(with_title_bar));
                RawInput {
                    viewport_id: viewport.ids.this,
                    viewports: std::iter::once((viewport.ids.this, info)).collect(),
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                    events: std::mem::take(&mut native.events),
                    focused: !native.is_behind,
                    ..Default::default()
                }
            };
            let mut output = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
            // Nothing is painted.
            output.textures_delta.clear();
        });
    }

    /// Gives `change` to the window `title` for its next frame.
    pub(crate) fn give(&self, title: &str, change: impl FnOnce(&mut Native)) {
        change(self.0.borrow_mut().entry(title.to_owned()).or_default());
    }

    fn press(&self, title: &str, key: Key, modifiers: Modifiers) {
        self.give(title, |native| {
            for pressed in [true, false] {
                native.events.push(Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
            }
        });
    }

    fn click(&self, title: &str, at: Pos2) {
        self.give(title, |native| {
            native.events.push(Event::PointerMoved(at));
            for pressed in [true, false] {
                native.events.push(Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                });
            }
        });
    }
}

/// Draws the main window and the others, as the application, and records the intents of each
/// window; gives them to the state if `dispatch`.
pub(crate) struct Recorder {
    pub(crate) state: AppState,
    pub(crate) body: WindowBody,
    pub(crate) windows: Windows,
    drag: ContentDrag,
    main: Vec<Intent>,
    others: Vec<(String, Intent)>,
    /// The intents of the contents dropped, not given to the state.
    pub(crate) dropped: Vec<Intent>,
}

impl eframe::App for Recorder {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.state.prepare();
        let main = crate::draw_main_window(ui, &self.state, &mut self.body);
        let others = self.windows.draw(ui.ctx(), frame, &self.state);
        let (body, windows) = (&mut self.body, &mut self.windows);
        (self.dropped).extend((self.drag).follow(ui.ctx(), &self.state, body, windows, None));
        for intent in &main {
            self.state.dispatch(intent.clone());
        }
        for (window, intent) in &others {
            self.state.dispatch_from(Some(window), intent.clone());
        }
        self.main.extend(main);
        self.others.extend(others);
    }
}

/// The windows of `state`, nothing recorded yet.
pub(crate) fn recorder(state: AppState) -> Recorder {
    Recorder {
        body: WindowBody::of(&state, crate::Scope::Main),
        state,
        windows: Windows::default(),
        drag: ContentDrag::default(),
        main: Vec::new(),
        others: Vec::new(),
        dropped: Vec::new(),
    }
}

/// The application `state` with native windows, drawn until nothing moves, nothing recorded.
pub(crate) fn native(state: AppState) -> (NativeWindows, Harness<'static, Recorder>) {
    let windows = NativeWindows::default();
    let installed = windows.clone();
    let mut harness = Harness::builder().with_size(WINDOW).build_eframe(|cc| {
        installed.install(&cc.egui_ctx);
        recorder(state)
    });
    harness.run_steps(4);
    forget(&mut harness);
    (windows, harness)
}

/// Draws `frames` frames, and gives the commands sent to the window `fiches`: egui gives them with
/// the output of the main window.
fn commands_in(harness: &mut Harness<'_, Recorder>, frames: usize) -> Vec<ViewportCommand> {
    let id = viewport_id("fiches");
    let mut commands = Vec::new();
    for _ in 0..frames {
        harness.run_steps(1);
        let output = harness.output().viewport_output.get(&id);
        commands.extend(
            output
                .into_iter()
                .flat_map(|output| output.commands.clone()),
        );
    }
    commands
}

fn forget(harness: &mut Harness<'_, Recorder>) {
    harness.state_mut().main.clear();
    harness.state_mut().others.clear();
}

/// The intents of the windows beside the main one, without the widths measured.
fn others(harness: &Harness<'_, Recorder>) -> Vec<(String, Intent)> {
    (harness.state().others.iter())
        .filter(|(_, intent)| {
            let resize = |intent: &TableIntent| matches!(intent, TableIntent::ResizeColumn { .. });
            !matches!(intent, Intent::Table { intent, .. } if resize(intent))
        })
        .cloned()
        .collect()
}

fn from_cards(intent: Intent) -> (String, Intent) {
    ("fiches".to_owned(), intent)
}

fn close_cards() -> Intent {
    Intent::CloseWindow {
        window: "fiches".into(),
    }
}

/// Scenario "Croix"; and the title and the size of the window.
#[test]
fn cross_of_the_window() {
    let (_dir, state) = with_cards(|_| {});
    let (windows, mut harness) = native(state);
    windows.give("Fiches", |native| {
        assert_eq!(native.asked_size, egui::vec2(600.0, 500.0));
        native.close = true;
    });
    let commands = commands_in(&mut harness, 1);
    assert_eq!(others(&harness), [from_cards(close_cards())]);
    assert!(
        commands.contains(&ViewportCommand::CancelClose),
        "{commands:?}"
    );
    let recorder = harness.state_mut();
    assert!(recorder.state.windows().is_empty());
    assert!(!recorder.state.quit_requested());
    windows.0.borrow_mut().clear();
    harness.run_steps(2);
    assert!(windows.0.borrow().is_empty(), "not drawn any more");
}

/// Scenario "Croix de la fenêtre de la boîte".
#[test]
fn cross_during_a_dialog() {
    let (_dir, mut state) = with_cards(table_of_persons);
    let row = TableIntent::ClickRow {
        row: 0,
        toggle: false,
        range: false,
    };
    state.dispatch_from(Some("fiches"), Intent::table("liste", row));
    let delete = Intent::action("liste", "supprimer-personne");
    state.dispatch_from(Some("fiches"), delete);
    let (windows, mut harness) = native(state);
    windows.give("Fiches", |native| native.close = true);
    let commands = commands_in(&mut harness, 2);
    let state = &harness.state().state;
    assert_eq!(state.windows().len(), 1);
    assert_eq!(state.dialog_window(), Some("fiches"));
    assert!(state.dialog().is_some());
    assert!(
        commands.contains(&ViewportCommand::CancelClose),
        "{commands:?}"
    );
}

/// Scenario "Ctrl+S dans une fenêtre secondaire": once, from this window.
#[test]
fn save_from_another_window() {
    let (_dir, state) = with_cards(|_| {});
    let mut state = show(state, "Dupont");
    type_first_name(&mut state, "Anne");
    state.dispatch_from(
        Some("fiches"),
        Intent::form("proprietes", FormIntent::Apply),
    );
    assert!(state.is_modified());
    let (windows, mut harness) = native(state);
    windows.press("Fiches", Key::S, Modifiers::COMMAND);
    harness.run_steps(2);
    assert_eq!(others(&harness), [from_cards(Intent::Save)]);
    assert_eq!(harness.state().main, []);
    assert!(!harness.state().state.is_modified());
}

/// Scenario "Raccourci d'une table": the key typed in this window acts on its table alone, the
/// table of the main window having the focus of its own window.
#[test]
fn shortcut_of_the_table_of_another_window() {
    let (_dir, state) = with_cards(table_of_persons);
    let (windows, mut harness) = native(state);
    cell(&harness, "Martin").click();
    harness.run_steps(3);
    // The first row, under the filter and the header.
    windows.click("Fiches", egui::pos2(100.0, 80.0));
    harness.run_steps(3);
    let Some(ViewRef::Table(table)) = harness.state().state.view("liste") else {
        panic!("a table")
    };
    assert!((0..table.row_count()).any(|row| table.is_selected(row)));
    forget(&mut harness);
    windows.press("Fiches", Key::Delete, Modifiers::NONE);
    harness.run_steps(2);
    let delete = Intent::action("liste", "supprimer-personne");
    assert_eq!(others(&harness), [from_cards(delete)]);
    assert_eq!(harness.state().main, []);
    assert_eq!(harness.state().state.dialog_window(), Some("fiches"));
}

/// A window open asked again comes to the front, once.
#[test]
fn window_asked_again() {
    let (_dir, state) = with_cards(|_| {});
    let (_windows, mut harness) = native(state);
    let open = Intent::window_action("ouvrir-fiches");
    harness.state_mut().state.dispatch(open);
    let commands = commands_in(&mut harness, 3);
    let wanted = [ViewportCommand::Minimized(false), ViewportCommand::Focus];
    assert_eq!(commands, wanted);
}

/// The size and the position are signalled from the first action of the user in the window, or
/// once it was moved; a window opened again takes the last ones.
#[test]
fn size_and_position_signalled() {
    let (_dir, state) = with_cards(|_| {});
    let (windows, mut harness) = native(state);
    // A provisional size, then a place given by the system.
    windows.give("Fiches", |native| {
        native.size = Some(egui::vec2(640.0, 480.0));
        native.position = Some(Pos2::new(30.0, 40.0));
    });
    harness.run_steps(2);
    assert_eq!(others(&harness), []);
    windows.give("Fiches", |native| {
        native.position = Some(Pos2::new(1950.0, 80.0))
    });
    harness.run_steps(3);
    let geometry = WindowGeometry {
        width: 640.0,
        height: 480.0,
        position: Some((1950.0, 80.0)),
    };
    let window = "fiches".to_owned();
    let changed = Intent::SecondaryWindowChanged { window, geometry };
    assert_eq!(others(&harness), [from_cards(changed)]);
    windows.give("Fiches", |native| {
        native.size = Some(egui::vec2(700.0, 480.0))
    });
    harness.run_steps(2);
    assert_eq!(harness.state().state.windows()[0].geometry.width, 700.0);

    for intent in [close_cards(), Intent::window_action("ouvrir-fiches")] {
        harness.state_mut().state.dispatch(intent);
        harness.run_steps(2);
    }
    windows.give("Fiches", |native| {
        assert_eq!(native.asked_size, egui::vec2(700.0, 480.0));
    });
}

/// The separator of a split of the window gives its intents; the main window is not touched.
#[test]
fn tabs_of_the_window() {
    let (_dir, state) = with_cards(|app| {
        let form = app["windows"][0]["content"].take();
        table_of_persons(app);
        let table = app["windows"][0]["content"].take();
        app["windows"][0]["content"] =
            json!({ "_type_": "TabStack", "id": "onglets", "children": [ table, form ] });
    });
    let (windows, mut harness) = native(state);
    // The second title.
    let shown = |harness: &Harness<'_, Recorder>| {
        let state = &harness.state().state;
        let windows = state.windows();
        let stack = windows[0].content.expect("a content").tab_stack("onglets");
        stack.expect("the stack").current()
    };
    assert_eq!(shown(&harness), 0);
    windows.click("Fiches", egui::pos2(110.0, 14.0));
    harness.run_steps(3);
    assert_eq!(shown(&harness), 1, "{:?}", others(&harness));
}
