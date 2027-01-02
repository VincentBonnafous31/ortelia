//! Tests of the interface without a screen (egui_kittest, through the AccessKit tree): what is
//! shown comes from the presentation, and the interactions give the expected intents.

mod action;
pub(super) mod design;
mod saving;
pub(super) mod selection;
mod snapshot;
mod source;
pub(super) mod table_icon;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use egui::Role;
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_config::ConfigError;
use ortelia_presentation::{
    AppState, Cell, Intent, TableIntent, TextLanguage, TreeIntent, ViewRef,
};
use ortelia_service::app::OpenError;
use serde_json::Value as Json;

use super::*;

/// Serialises the tests that run `OrteliaApp`.
///
/// `tracing` caches, for each `info!` call site, whether a subscriber is interested in it.
/// While a single subscriber exists, that interest is taken from the subscriber of the
/// thread that reaches the call site first: if a test without subscriber reaches "main
/// window shown" first, the cache says "nobody is interested" and the event is lost for
/// the test that captures it. Running these tests one at a time avoids that.
static APP_TESTS: Mutex<()> = Mutex::new(());

/// Also taken by the snapshots of the whole application (`tests::snapshot`).
pub(crate) fn lock_app_tests() -> MutexGuard<'static, ()> {
    // A test that panicked while holding the lock "poisons" it; the lock is still usable.
    APP_TESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) fn test_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data")
}

pub(crate) fn test_file(path: &str) -> String {
    let path = test_data().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The state of an application whose `app.json` has two errors, in French: the lines
/// ``app.json : model.root : aucune classe `Annuaire2` dans le modèle`` and
/// ``app.json : présentation de `Persone` : aucune classe `Persone` dans le modèle``.
pub(crate) fn open_failed() -> AppState {
    let error = OpenError::App {
        file: PathBuf::from("app.json"),
        errors: vec![
            ConfigError::UnknownRoot {
                class: "Annuaire2".into(),
            },
            ConfigError::UnknownPresentationClass {
                class: "Persone".into(),
            },
        ],
    };
    AppState::with_open_error(error, TextLanguage::French)
}

/// The state of `test-data/annuaire`.
pub(crate) fn directory() -> AppState {
    AppState::open(&test_data().join("annuaire/app.json"))
}

/// The model editor, the application of design opened on
/// `test-data/annuaire/annuaire.model.json`, its package unfolded: a test never saves it.
pub(crate) fn model_editor() -> AppState {
    let mut state = AppState::open_design_on(&test_data().join("annuaire/annuaire.model.json"));
    unfold_third_level(&mut state);
    state
}

/// Unfolds the nodes of the third level of the tree of the window of design, or of the model editor
/// `state`: the packages with their classes, the presentations, the window.
pub(crate) fn unfold_third_level(state: &mut AppState) {
    state.prepare();
    let editor = state.design().unwrap_or(state);
    let Some(ViewRef::Tree(tree)) = editor.view("arbre") else {
        panic!("no tree")
    };
    let folded = |&row: &usize| tree.depth(row) == 2 && tree.expandable(row) && !tree.expanded(row);
    // From the last one: the rows before it do not move.
    let rows: Vec<usize> = (0..tree.row_count()).rev().filter(folded).collect();
    let in_design = state.design().is_some();
    for row in rows {
        let toggle = Intent::tree("arbre", TreeIntent::Toggle { row });
        state.dispatch(if in_design {
            Intent::Design(Box::new(toggle))
        } else {
            toggle
        });
        state.prepare();
    }
}

/// The test editor (the model editor with the actions New, Open and Save as), on a copy of the
/// model of the directory: its actions of a source never reach the files of the repository.
pub(crate) fn test_editor() -> (tempfile::TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let app = ortelia_service::test_apps::copy_test_editor(dir.path());
    let state = AppState::open(&app);
    (dir, state)
}

/// The directory application with another `app.json` and `personnes.json`, written in a
/// temporary folder.
pub(crate) fn folder_with(app: &str, persons: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temporary folder");
    for (name, content) in [
        ("app.json", app.to_owned()),
        (
            "annuaire.model.json",
            test_file("annuaire/annuaire.model.json"),
        ),
        ("personnes.json", persons.to_owned()),
    ] {
        std::fs::write(dir.path().join(name), content).expect("write");
    }
    copy_icons(dir.path());
    dir
}

/// The state of the directory application with another `app.json` and `personnes.json`.
pub(crate) fn directory_with(app: &str, persons: &str) -> AppState {
    // Everything is read at the opening: the folder can go.
    AppState::open(&folder_with(app, persons).path().join("app.json"))
}

/// A state and the intents its drawing gave, not dispatched: the tests check what the
/// interface asks, not what the presentation does of it.
pub(crate) struct Recorder {
    pub(crate) state: AppState,
    body: WindowBody,
    drag: ContentDrag,
    pub(crate) intents: Vec<Intent>,
    /// `true`: the intents are also dispatched after each frame, as `OrteliaApp` does, for the
    /// tests of an interaction over several frames (several characters typed).
    pub(crate) dispatch: bool,
}

/// A harness that draws the main window of `state` and records its intents.
fn recorder(state: AppState) -> Harness<'static, Recorder> {
    recorder_of(Harness::builder(), state)
}

/// A harness of `builder` (size, time step) that draws the main window of `state`, by the
/// tiles of its layout, and records its intents. A harness of an eframe application, as the
/// executable: without the outer margin that egui_kittest puts around a drawing function, the
/// positions are those of the window.
pub(crate) fn recorder_of(
    builder: egui_kittest::HarnessBuilder<Recorder>,
    state: AppState,
) -> Harness<'static, Recorder> {
    harness_of(builder, state, false)
}

/// A harness of `builder` like [`recorder_of`], which also dispatches the intents after each
/// frame, as the executable does.
pub(crate) fn dispatcher_of(
    builder: egui_kittest::HarnessBuilder<Recorder>,
    state: AppState,
) -> Harness<'static, Recorder> {
    harness_of(builder, state, true)
}

fn harness_of(
    builder: egui_kittest::HarnessBuilder<Recorder>,
    state: AppState,
    dispatch: bool,
) -> Harness<'static, Recorder> {
    builder.build_eframe(|_cc| Recorder::new(state, dispatch))
}

impl Recorder {
    fn new(state: AppState, dispatch: bool) -> Recorder {
        Recorder {
            body: WindowBody::of(&state, crate::Scope::Main),
            drag: ContentDrag::default(),
            state,
            intents: Vec::new(),
            dispatch,
        }
    }
}

/// Draws as `OrteliaApp` does, but records the intents, and dispatches them only with
/// `dispatch`.
impl eframe::App for Recorder {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.state.prepare();
        let mut intents = draw_main_window(ui, &self.state, &mut self.body);
        let (main, others) = (&mut self.body, &mut Windows::default());
        intents.extend((self.drag).follow(ui.ctx(), &self.state, main, others, None));
        if self.dispatch {
            for intent in &intents {
                self.state.dispatch(intent.clone());
            }
            if !intents.is_empty() {
                ui.ctx().request_repaint();
            }
        }
        self.intents.extend(intents);
    }
}

/// The intents recorded since the last call.
pub(crate) fn take_intents(harness: &mut Harness<'_, Recorder>) -> Vec<Intent> {
    std::mem::take(&mut harness.state_mut().intents)
}

/// The presentation of the class `class` in `app`, an `app.json`.
pub(crate) fn presentation_of<'a>(app: &'a mut Json, class: &str) -> &'a mut Json {
    let presentations = app["presentations"]["items"].as_array_mut();
    (presentations.expect("presentations").iter_mut())
        .find(|presentation| presentation["class"] == class)
        .unwrap_or_else(|| panic!("no presentation of {class}"))
}

/// `state`, an application of the persons, the person `name` selected in its table
/// `personnes` by the intent of a click on her row: its form view `proprietes` shows her, through
/// the channel of the table.
pub(crate) fn show(mut state: AppState, name: &str) -> AppState {
    // The rows of the table, sorted.
    state.prepare();
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("the table of the persons")
    };
    let row = (0..table.row_count())
        .find(|&row| table.cell(row, 0).value == Cell::Text(name.to_owned()))
        .unwrap_or_else(|| panic!("no person {name}"));
    state.dispatch(Intent::table(
        "personnes",
        TableIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    ));
    state
}

/// The filter fields of the tables of the window: its text fields outside the form views.
pub(crate) fn filter_fields<'h, State>(
    harness: &'h Harness<'_, State>,
) -> impl Iterator<Item = egui_kittest::Node<'h>> {
    // The nodes of the form views: the node of a view, a `Ui`, has no bounds of its own.
    let in_forms: Vec<_> = harness
        .query_all_by_role(Role::Form)
        .flat_map(|form| {
            form.children_recursive()
                .map(|node| node.accesskit_node().id())
                .collect::<Vec<_>>()
        })
        .collect();
    harness
        .query_all_by_role(Role::TextInput)
        .filter(move |field| !in_forms.contains(&field.accesskit_node().id()))
}

/// The filter field of the only table of the window.
pub(crate) fn filter_field<'h, State>(harness: &'h Harness<'_, State>) -> egui_kittest::Node<'h> {
    let mut fields = filter_fields(harness);
    let field = fields.next().expect("a filter field");
    assert!(fields.next().is_none(), "a single table");
    field
}

/// The node named `label` outside the tree and the banner of the form, which show the same names
/// as the table: a cell of the table, or a widget of the form.
pub(crate) fn cell<'h, State>(
    harness: &'h Harness<'_, State>,
    label: &'h str,
) -> egui_kittest::Node<'h> {
    let mut nodes = harness
        .get_all_by_label(label)
        .filter(|node| !in_role(node, Role::Tree) && !in_role(node, Role::Banner));
    let node = nodes
        .next()
        .unwrap_or_else(|| panic!("no {label} outside the tree and the banner"));
    assert!(
        nodes.next().is_none(),
        "two {label} outside the tree and the banner"
    );
    node
}

/// `true` if `node` is within a node of role `role`.
fn in_role(node: &egui_kittest::Node<'_>, role: Role) -> bool {
    let mut parent = node.accesskit_node().parent();
    while let Some(node) = parent {
        if node.role() == role {
            return true;
        }
        parent = node.parent();
    }
    false
}

/// The size of the window of the annuaire, in points.
pub(crate) const WINDOW: egui::Vec2 = egui::vec2(1000.0, 700.0);

/// The tolerance on a width or a position, in points: positions are rounded to the pixel, and
/// the separator of egui_tiles is a gap of one point between two tiles.
pub(crate) const TOLERANCE: f32 = 2.0;

pub(crate) fn assert_near(value: f32, expected: f32) {
    assert!(
        (value - expected).abs() <= TOLERANCE,
        "{value} is not {expected}, to {TOLERANCE} points"
    );
}

/// Gives the presentation the intents of the frames drawn so far, as the application does, and
/// forgets them: the widths the table measures at its first frames. Only the intents of what the
/// test does next remain.
pub(crate) fn settle(harness: &mut Harness<'_, Recorder>) {
    for intent in std::mem::take(&mut harness.state_mut().intents) {
        harness.state_mut().state.dispatch(intent);
    }
}

/// Presses the button at `from` and moves the pointer to `to`, in steps, the button still held.
/// Counted frames: what is held may make its view scroll on and on.
pub(crate) fn hold<State>(harness: &mut Harness<'_, State>, from: egui::Pos2, to: egui::Pos2) {
    harness.hover_at(from);
    harness.run();
    harness.drag_at(from);
    harness.run();
    for step in 1..=4 {
        harness.hover_at(from + (to - from) * (step as f32 / 4.0));
        harness.run_steps(2);
    }
}

/// Drags the pointer from `from` to `to`, in steps, as a real pointer: a drag starts beyond a
/// small distance.
pub(crate) fn drag<State>(harness: &mut Harness<'_, State>, from: egui::Pos2, to: egui::Pos2) {
    hold(harness, from, to);
    harness.run();
    harness.drop_at(to);
    harness.run();
}

/// Clicks twice at `at`.
pub(crate) fn double_click<State>(harness: &mut Harness<'_, State>, at: egui::Pos2) {
    // One frame per event, of 0.25 s by default: the two clicks would be too far apart.
    (harness.ctx).options_mut(|options| options.input_options.max_double_click_delay = 2.0);
    harness.hover_at(at);
    harness.run();
    for pressed in [true, false, true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run();
}

/// The places of the nodes of role `role` in `node`, from top to bottom.
pub(crate) fn places_in(node: &Node<'_>, role: Role) -> Vec<egui::Rect> {
    let mut places: Vec<egui::Rect> = (node.query_all_by_role(role))
        .map(|node| node.rect())
        .collect();
    places.sort_by(|a, b| a.top().total_cmp(&b.top()));
    places
}

/// Types `text` in the widget that has the focus.
pub(crate) fn type_text<State>(harness: &mut Harness<'_, State>, text: &str) {
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run();
}

/// Turns the wheel over `at`: the content moves by `delta`, down if it is positive.
pub(crate) fn scroll<State>(harness: &mut Harness<'_, State>, at: egui::Pos2, delta: f32) {
    harness.hover_at(at);
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, delta),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(30);
}

/// The intents of the table recorded, without the resizes (a first layout may adjust widths).
pub(crate) fn table_intents(harness: &Harness<'_, Recorder>) -> Vec<TableIntent> {
    harness
        .state()
        .intents
        .iter()
        .filter_map(|intent| match intent {
            Intent::Table {
                intent: TableIntent::ResizeColumn { .. },
                ..
            } => None,
            Intent::Table { intent, .. } => Some(intent.clone()),
            _ => None,
        })
        .collect()
}

/// Scenario "Titre de la fenêtre native".
#[test]
fn native_window_title_and_size() {
    let options = native_options(&directory());
    assert_eq!(options.viewport.title.as_deref(), Some("Annuaire"));
    assert_eq!(options.viewport.inner_size, Some(egui::vec2(1000.0, 700.0)));
}

/// Scenarios "Texte central affiché" (`app-launch`) and "Table de l'annuaire affichée"
/// (`table-view`): headers, sort indicators, a cell, the counter, a check box.
#[test]
fn table_of_the_directory_is_displayed() {
    let _lock = lock_app_tests();
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(directory()));
    harness.run();
    let nom = harness.get_by_role_and_label(Role::ColumnHeader, "Nom");
    // Sorted by `nom` then `prenom` (the indicators come from the presentation).
    assert_eq!(nom.value().as_deref(), Some("⏶ 1"));
    let prenom = harness.get_by_role_and_label(Role::ColumnHeader, "Prénom");
    assert_eq!(prenom.value().as_deref(), Some("⏶ 2"));
    let taille = harness.get_by_role_and_label(Role::ColumnHeader, "Taille (m)");
    assert_eq!(taille.value(), None);
    cell(&harness, "Dupont");
    harness.get_by_label("10 / 10");
    // The check boxes, disabled.
    let boxes = harness.get_all_by_role(Role::CheckBox).collect::<Vec<_>>();
    assert!(!boxes.is_empty());
    // No status bar without warning (scenario "Aucun avertissement").
    assert!(harness.query_by_label_contains("avertissement").is_none());
}

/// Scenario "Clic et Maj+clic".
#[test]
fn click_and_shift_click() {
    let mut harness = recorder(directory());
    harness.run();
    harness
        .get_by_role_and_label(Role::ColumnHeader, "Nom")
        .click();
    harness.run();
    // Shift held during the click, as a user does.
    harness.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
    harness
        .get_by_role_and_label(Role::ColumnHeader, "Prénom")
        .click();
    harness.run();
    harness.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    harness.run();
    assert_eq!(
        table_intents(&harness),
        [
            TableIntent::SortBy {
                column: 0,
                add: false
            },
            TableIntent::SortBy {
                column: 1,
                add: true
            }
        ]
    );
}

/// Scenario "Saisie du filtre".
#[test]
fn filter_typed() {
    let mut harness = recorder(directory());
    harness.run();
    filter_field(&harness).focus();
    harness.run();
    filter_field(&harness).type_text("dup");
    harness.run();
    assert_eq!(
        table_intents(&harness),
        [TableIntent::SetFilter("dup".into())]
    );
}

/// The clear button of the filter, shown when there is a filter.
#[test]
fn filter_cleared() {
    let mut state = directory();
    state.dispatch(Intent::table(
        "personnes",
        TableIntent::SetFilter("dup".into()),
    ));
    let mut harness = recorder(state);
    harness.run();
    harness.get_by_label("1 / 10");
    harness.get_by_label("✖").click();
    harness.run();
    assert_eq!(
        table_intents(&harness),
        [TableIntent::SetFilter(String::new())]
    );
}

/// Scenario "Glisser-déposer d'un en-tête": `Né le` (third) dropped on `Nom` (first).
#[test]
fn header_dragged_and_dropped() {
    let mut harness = recorder(directory());
    harness.run();
    let from = harness
        .get_by_role_and_label(Role::ColumnHeader, "Né le")
        .rect()
        .center();
    let to = harness
        .get_by_role_and_label(Role::ColumnHeader, "Nom")
        .rect()
        .center();
    drag(&mut harness, from, to);
    assert_eq!(
        table_intents(&harness),
        [TableIntent::MoveColumn { from: 2, to: 0 }]
    );
}

/// A resize of a column by the user gives its new width.
#[test]
fn column_resized() {
    let mut harness = recorder(directory());
    harness.run();
    let nom = harness
        .get_by_role_and_label(Role::ColumnHeader, "Nom")
        .rect();
    // The resize handle is the right edge of the column, half the spacing further.
    let edge = egui::pos2(nom.right() + 4.0, nom.center().y);
    drag(&mut harness, edge, edge + egui::vec2(60.0, 0.0));
    let resized: Vec<(usize, f32)> = harness
        .state()
        .intents
        .iter()
        .filter_map(|intent| match intent {
            Intent::Table {
                intent: TableIntent::ResizeColumn { column, width },
                ..
            } => Some((*column, *width)),
            _ => None,
        })
        .collect();
    let (column, width) = *resized.last().expect("a resize");
    assert_eq!(column, 0);
    assert!(width > 180.0, "{width}");
    // No sort: the handle is not the header.
    assert!(
        table_intents(&harness).is_empty(),
        "{:?}",
        harness.state().intents
    );
}

/// Scenario "Bouton Quitter": the intent, then the closing of the window.
#[test]
fn quit_button() {
    let _lock = lock_app_tests();
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(open_failed()));
    harness.run();
    harness.get_by_label("Impossible d'ouvrir l'application");
    harness.get_by_label("app.json : model.root : aucune classe `Annuaire2` dans le modèle");
    harness.get_by_label(
        "app.json : présentation de `Persone` : aucune classe `Persone` dans le modèle",
    );
    harness.get_by_label("Quitter").click();
    harness.run();
    let app = harness.state();
    assert!(app.state.quit_requested());
    assert!(app.close_sent);
}

/// The button of the dialog of an opening that failed emits `Quit`.
#[test]
fn quit_button_intent() {
    let mut harness = recorder(open_failed());
    harness.run();
    harness.get_by_label("Quitter").click();
    harness.run();
    assert!(harness.state().intents.contains(&Intent::Quit));
}

/// Scenario "Bouton Continuer".
#[test]
fn continue_button() {
    let _lock = lock_app_tests();
    let state = directory_with(&test_file("annuaire/app.json"), "[ { \"nom\": ");
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    let title = "Certaines données n'ont pas pu être chargées";
    harness.get_by_label(title);
    harness.get_by_label("0 / 0");
    harness.get_by_label("Continuer").click();
    harness.run();
    assert!(harness.query_by_label(title).is_none());
}

/// Scenario "Libellés manquants": the status bar, then the list of the warnings.
#[test]
fn missing_labels() {
    let _lock = lock_app_tests();
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    let missing = ["Personne.prenom", "SituationFamiliale.VEUF"];
    for label in app["labels"]["items"].as_array_mut().expect("labels") {
        if missing.iter().any(|name| label["element"] == *name) {
            let texts = label["texts"].as_array_mut().expect("texts");
            texts.retain(|text| text["lang"] != "fr");
        }
    }
    let app = serde_json::to_string(&app).expect("JSON");
    let state = directory_with(&app, &test_file("annuaire/personnes.json"));
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness
        .get_by_label("⚠ 2 avertissements de configuration")
        .click();
    harness.run();
    harness.get_by_label("Avertissements");
    harness.get_by_label("libellé manquant : `Personne.prenom` (fr)");
    harness.get_by_label("libellé manquant : `SituationFamiliale.VEUF` (fr)");
    harness.get_by_label("Fermer").click();
    harness.run();
    assert!(harness.query_by_label("Avertissements").is_none());
}

/// In-memory log output shared between the subscriber and the test.
#[derive(Clone, Default)]
struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

impl io::Write for SharedBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn first_frame_is_logged_once() {
    let _lock = lock_app_tests();
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    // A closure returning a writer is a `MakeWriter` for tracing-subscriber.
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    // Installed for this thread only: no global subscriber shared with other tests.
    tracing::subscriber::with_default(subscriber, || {
        let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(directory()));
        harness.run();
        harness.run_steps(5);
    });
    let log = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    assert_eq!(log.matches("main window shown").count(), 1, "{log}");
}

// --- Session state ---

fn viewport(
    maximized: Option<bool>,
    fullscreen: Option<bool>,
    minimized: Option<bool>,
) -> egui::ViewportInfo {
    egui::ViewportInfo {
        maximized,
        fullscreen,
        minimized,
        ..Default::default()
    }
}

/// A new size is signalled; the same one, within half a point, is not.
#[test]
fn window_intent_of_a_new_size() {
    let normal = viewport(None, Some(false), None);
    assert_eq!(
        window_intent(egui::vec2(1200.0, 800.0), &normal, (1000.0, 700.0)),
        Some(Intent::WindowResized {
            width: 1200.0,
            height: 800.0
        })
    );
    assert_eq!(
        window_intent(egui::vec2(1000.4, 699.6), &normal, (1000.0, 700.0)),
        None
    );
    assert!(window_intent(egui::vec2(1000.0, 700.6), &normal, (1000.0, 700.0)).is_some());
}

/// Maximized, in full screen, minimized or of a null surface: no intent.
#[test]
fn window_intent_ignored() {
    let size = egui::vec2(1920.0, 1080.0);
    let reported = (1000.0, 700.0);
    for info in [
        viewport(Some(true), None, None),
        viewport(None, Some(true), None),
        viewport(None, None, Some(true)),
    ] {
        assert_eq!(window_intent(size, &info, reported), None, "{info:?}");
    }
    let normal = viewport(Some(false), Some(false), Some(false));
    assert_eq!(window_intent(egui::vec2(0.0, 0.0), &normal, reported), None);
    assert_eq!(
        window_intent(egui::vec2(800.0, 0.0), &normal, reported),
        None
    );
}

/// A harness of the size of the window of the directory (1000 × 700) that signals the size of
/// the window as the application does, and records the intents.
fn window_recorder(state: AppState) -> Harness<'static, Recorder> {
    let mut tracker = WindowTracker::default();
    Harness::builder()
        .with_size(egui::vec2(1000.0, 700.0))
        .build_ui_state(
            move |ui, recorder: &mut Recorder| {
                if let Some(intent) = tracker.intent(ui.ctx(), &recorder.state) {
                    recorder.intents.push(intent.clone());
                    recorder.state.dispatch(intent);
                }
            },
            Recorder::new(state, false),
        )
}

/// The intents of size: the only ones `window_recorder` records.
fn window_intents(harness: &Harness<'_, Recorder>) -> Vec<Intent> {
    harness.state().intents.clone()
}

/// The size of the window of the session state.
fn saved_window(harness: &Harness<'_, Recorder>) -> (Option<f32>, Option<f32>) {
    let saved = harness.state().state.session().expect("open");
    let window = saved.window.expect("window");
    (window.width, window.height)
}

/// Scenario "Fenêtre redimensionnée": a single intent.
#[test]
fn window_resized_once() {
    let mut harness = window_recorder(directory());
    // The user is in the window.
    harness.hover_at(egui::pos2(10.0, 10.0));
    harness.run();
    assert_eq!(window_intents(&harness), []);
    harness.set_size(egui::vec2(1200.0, 800.0));
    harness.run_steps(5);
    assert_eq!(
        window_intents(&harness),
        [Intent::WindowResized {
            width: 1200.0,
            height: 800.0
        }]
    );
    assert_eq!(saved_window(&harness), (Some(1200.0), Some(800.0)));
}

/// Scenario "Fenêtre maximisée".
#[test]
fn window_maximized() {
    let mut harness = window_recorder(directory());
    harness.hover_at(egui::pos2(10.0, 10.0));
    harness.set_size(egui::vec2(1100.0, 750.0));
    harness.run();
    harness
        .input_mut()
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .expect("root viewport")
        .maximized = Some(true);
    harness.set_size(egui::vec2(1920.0, 1080.0));
    harness.run_steps(5);
    assert_eq!(
        window_intents(&harness),
        [Intent::WindowResized {
            width: 1100.0,
            height: 750.0
        }]
    );
    assert_eq!(saved_window(&harness), (Some(1100.0), Some(750.0)));
}

/// Scenario "Taille provisoire avant toute action": nothing is signalled before the first
/// action of the user; then, the size the user sees.
#[test]
fn provisional_size_before_any_action() {
    let mut harness = window_recorder(directory());
    harness.set_size(egui::vec2(640.0, 480.0));
    harness.run_steps(5);
    // The gain of the focus is not an action of the user.
    harness.event(egui::Event::WindowFocused(true));
    harness.run_steps(2);
    assert_eq!(window_intents(&harness), []);
    assert_eq!(saved_window(&harness), (Some(1000.0), Some(700.0)));
    harness.hover_at(egui::pos2(10.0, 10.0));
    harness.run();
    assert_eq!(
        window_intents(&harness),
        [Intent::WindowResized {
            width: 640.0,
            height: 480.0
        }]
    );
}

/// The zoom of egui (Ctrl+plus) changes the points of egui, not the size of the window: no
/// intent, and the size signalled is the one of the window.
#[test]
fn zoom_is_not_a_resize() {
    let mut harness = window_recorder(directory());
    harness.hover_at(egui::pos2(10.0, 10.0));
    harness.run();
    harness.ctx.set_zoom_factor(1.25);
    harness.run_steps(3);
    assert_eq!(window_intents(&harness), []);
    harness.set_size(egui::vec2(960.0, 640.0));
    harness.run_steps(3);
    assert_eq!(
        window_intents(&harness),
        [Intent::WindowResized {
            width: 1200.0,
            height: 800.0
        }]
    );
}

/// The events that only the user causes.
#[test]
fn user_actions() {
    assert!(is_user_action(&egui::Event::PointerMoved(egui::pos2(
        1.0, 1.0
    ))));
    assert!(is_user_action(&egui::Event::Text("a".into())));
    assert!(!is_user_action(&egui::Event::WindowFocused(true)));
    assert!(!is_user_action(&egui::Event::PointerGone));
}

/// A copy of the application of `test-data/annuaire` in a temporary folder.
pub(crate) fn directory_copy() -> tempfile::TempDir {
    folder_with(
        &test_file("annuaire/app.json"),
        &test_file("annuaire/personnes.json"),
    )
}

/// Changes the JSON file `name` of `dir`.
pub(crate) fn edited(
    dir: &tempfile::TempDir,
    name: &str,
    edit: impl FnOnce(&mut serde_json::Value),
) {
    let path = dir.path().join(name);
    let text = std::fs::read_to_string(&path).expect("read");
    let mut json = serde_json::from_str(&text).expect("JSON");
    edit(&mut json);
    std::fs::write(&path, json.to_string()).expect("written");
}

/// The width of the column of header `header` of the table of the annuaire, and the indicator
/// of its sort.
fn column_state(state: &AppState, header: &str) -> (f32, Option<String>) {
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("no table personnes");
    };
    let column = table
        .columns()
        .iter()
        .position(|c| c.header() == header)
        .expect("column");
    (
        table.columns()[column].width(),
        table.sort_indicator(column),
    )
}

/// Scenario "Fermeture puis réouverture".
#[test]
fn closed_then_opened_again() {
    use eframe::App as _;
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let app = dir.path().join("app.json");
    let mut harness =
        Harness::new_eframe(|_cc| OrteliaApp::new(AppState::open_with_session(&app, &[])));
    harness.run();
    // `nom` (140 points) widened by its resize handle, as a user does: egui keeps the widths
    // it draws, and gives them to the presentation.
    let nom = harness
        .get_by_role_and_label(Role::ColumnHeader, "Nom")
        .rect();
    let edge = egui::pos2(nom.right() + 4.0, nom.center().y);
    drag(&mut harness, edge, edge + egui::vec2(60.0, 0.0));
    // `prenom` is the second criterion of the presentation: a click sorts on it alone,
    // descending, the next one removes the sort, the third sorts ascending.
    for _ in 0..3 {
        harness
            .get_by_role_and_label(Role::ColumnHeader, "Prénom")
            .click();
        harness.run();
    }
    let (width, sort) = column_state(&harness.state().state, "Nom");
    assert!((190.0..=210.0).contains(&width), "{width}");
    assert_eq!(sort, None);
    harness.state_mut().on_exit();
    assert!(dir.path().join("app.session.json").is_file());

    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    assert_eq!(column_state(&state, "Nom"), (width, None));
    assert_eq!(column_state(&state, "Prénom").1.as_deref(), Some("⏶"));
}

/// The closing of an application opened without session state writes nothing.
#[test]
fn closing_without_session_state() {
    use eframe::App as _;
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let app = dir.path().join("app.json");
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(AppState::open(&app)));
    harness.run();
    harness.state_mut().on_exit();
    assert_eq!(std::fs::read_dir(dir.path()).expect("read").count(), 4);
}

/// Once drawn, a table that nobody touches emits nothing: no intent, so no repaint asked
/// at each frame.
#[test]
fn idle_table_emits_no_intent() {
    let mut harness = recorder(directory());
    harness.run();
    settle(&mut harness);
    harness.run_steps(5);
    assert!(
        harness.state().intents.is_empty(),
        "{:?}",
        harness.state().intents
    );
}

/// The field of label `label` of a form, found in its grid by the cell of its label.
pub(crate) fn form_field<'a>(
    form: ortelia_presentation::FormRef<'a>,
    label: &str,
) -> &'a ortelia_presentation::FieldCell {
    use ortelia_presentation::{FieldCell, FormCell, FormGrid};
    fn find<'a>(grid: &'a FormGrid, label: &str) -> Option<&'a FieldCell> {
        grid.cells.iter().find_map(|cell| match cell {
            FormCell::Widget(field) => match &grid.cells[field.label_cell()] {
                FormCell::Label(text) if text == label => Some(field),
                _ => None,
            },
            FormCell::Group { grid, .. } => find(grid, label),
            FormCell::Tabs(tabs) => tabs.tabs.iter().find_map(|tab| find(&tab.grid, label)),
            _ => None,
        })
    }
    find(form.form().expect("a form"), label).unwrap_or_else(|| panic!("no field {label}"))
}

/// The intent that `make` gives for the field of label `label` of the form `proprietes`.
pub(crate) fn field_intent(
    state: &AppState,
    label: &str,
    make: impl Fn(ortelia_presentation::FormRef<'_>, &ortelia_presentation::FieldCell) -> Intent,
) -> Intent {
    let Some(ViewRef::Form(form)) = state.view("proprietes") else {
        panic!("the form view")
    };
    make(form, form_field(form, label))
}

/// Copies the icons of the directory (`test-data/annuaire/icons/`) into `dir/icons`, beside an
/// `app.json` of the directory written there: an icon missing prevents the opening.
pub(crate) fn copy_icons(dir: &std::path::Path) {
    ortelia_service::copy_files(&test_data().join("annuaire/icons"), &dir.join("icons"));
}

/// An icon missing from a copy of the directory: the dialog of the opening that failed names
/// the icon, its file and the error, in English: without application, `AppState::open` takes
/// no language of the system (specification `icons`, « Fichier absent »).
#[test]
fn dialog_of_a_missing_icon() {
    let _lock = lock_app_tests();
    let dir = folder_with(
        &test_file("annuaire/app.json"),
        &test_file("annuaire/personnes.json"),
    );
    std::fs::remove_file(dir.path().join("icons/personne.svg")).expect("remove");
    let state = AppState::open(&dir.path().join("app.json"));
    assert_eq!(state.exit_code(), 1);
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.get_by_label("Cannot open the application");
    let file = dir.path().join("icons/personne.svg");
    harness.get_by_label(&format!(
        "{}: icon `personne`: file not found",
        file.display()
    ));
}

/// Scenario "Icône nette à l'échelle 2" (`icons`): at the scale 2, the SVG of an icon of 16
/// points is rasterized at 32 pixels.
#[test]
fn icon_sharp_at_scale_2() {
    let mut harness = recorder_of(
        Harness::builder()
            .with_size(WINDOW)
            .with_pixels_per_point(2.0),
        model_editor(),
    );
    harness.run();
    let manager = harness.ctx.tex_manager();
    let manager = manager.read();
    let sizes: Vec<[usize; 2]> = manager
        .allocated()
        .filter(|(_, meta)| meta.name.starts_with("bytes://ortelia/icon/"))
        .map(|(_, meta)| meta.size)
        .collect();
    assert!(!sizes.is_empty());
    assert!(sizes.iter().all(|&size| size == [32, 32]), "{sizes:?}");
}

/// Scenario "Boîte affichée" (`app-launch`): the number of validation errors in the status bar,
/// the intent of a click, the dialog at the next frame, and Fermer, which closes it.
#[test]
fn validation_dialog_displayed() {
    let _lock = lock_app_tests();
    let persons = r#"[ { "nom": "Dupont" }, { "prenom": "Sans nom" } ]"#;
    let state = directory_with(&test_file("annuaire/app.json"), persons);
    let mut recorder = recorder(state);
    recorder.run();
    take_intents(&mut recorder);
    recorder.get_by_label("✖ 1 erreur").click();
    recorder.run();
    assert!(take_intents(&mut recorder).contains(&Intent::ShowValidation));

    let state = directory_with(&test_file("annuaire/app.json"), persons);
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    // Without warning: only the number of errors.
    assert!(harness.query_by_label_contains("avertissement").is_none());
    harness.get_by_label("✖ 1 erreur").click();
    harness.run();
    harness.get_by_label("Problèmes de validation");
    harness.get_by_label("✖ Personne — Nom : valeur obligatoire absente");
    harness.get_by_label("Fermer").click();
    harness.run();
    assert!(harness.query_by_label("Problèmes de validation").is_none());
}

/// The model editor opened from a copy of `test-data` in a temporary folder (the places of
/// `model-editor/` and `annuaire/annuaire.model.json` kept), its `app.json` changed by `edit`, its
/// package unfolded.
pub(crate) fn model_editor_edited(
    edit: impl FnOnce(&mut serde_json::Value),
) -> (tempfile::TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let path = ortelia_service::test_apps::copy_model_editor(dir.path());
    let mut app: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("JSON");
    edit(&mut app);
    std::fs::write(&path, serde_json::to_string_pretty(&app).expect("JSON")).expect("write");
    let mut state = AppState::open(&path);
    unfold_third_level(&mut state);
    (dir, state)
}

/// The table of the problems of the model editor, drawn by the table of a view (`problems-view`):
/// its headers in French and the cells of its only problem, an attribute renamed `pré nom` in
/// the model file of a copy of `test-data`; a click on a row gives the click of the table
/// `problemes`.
#[test]
fn table_of_the_problems_displayed() {
    let dir = tempfile::tempdir().expect("temporary folder");
    ortelia_service::test_apps::copy_model_editor(dir.path());
    let model = dir.path().join("annuaire/annuaire.model.json");
    let text = std::fs::read_to_string(&model).expect("read");
    std::fs::write(
        &model,
        text.replace(r#""name": "prenom""#, r#""name": "pré nom""#),
    )
    .expect("write");
    let mut state = AppState::open(&dir.path().join("model-editor/app.json"));
    state.prepare();
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    for header in ["Sévérité", "Message", "Objet", "Propriété", "Emplacement"] {
        harness.get_by_role_and_label(Role::ColumnHeader, header);
    }
    cell(&harness, "✖ Erreur");
    cell(&harness, "Classe : Personne");
    cell(&harness, "✖ Erreur").click();
    harness.run();
    assert!(harness.state().intents.iter().any(|intent| matches!(
        intent,
        Intent::Table {
            view,
            intent: ortelia_presentation::TableIntent::ClickRow { row: 0, .. }
        } if view == "problemes"
    )));
}

/// Scenario "Fenêtre vide" (`window-layout`): an application without model nor content shows its
/// menus, which open, and nothing else.
#[test]
fn empty_window() {
    let _lock = lock_app_tests();
    let dir = tempfile::tempdir().expect("temporary folder");
    let path = dir.path().join("app.json");
    let app = r#"{ "formatVersion": "0.73", "id": "essai", "name": "Essai", "presentations": {}, "icons": {}, "styles": {}, "actions": {},
        "labels": { "languages": [ { "code": "fr" } ] }, "window": {} }"#;
    std::fs::write(&path, app).expect("write");
    let state = AppState::open(&path);
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    // The names of the nodes that have one, and the texts of the labels.
    let shown = |harness: &Harness<'_, OrteliaApp>| -> Vec<String> {
        harness
            .query_all_by(|_| true)
            .filter_map(|node| {
                let node = node.accesskit_node();
                node.label().or_else(|| node.value())
            })
            .collect()
    };
    assert_eq!(shown(&harness), ["Fichier", "Affichage"]);
    harness.get_by_label("Affichage").click();
    harness.run();
    let design = harness.get_by_label_contains("Mode design");
    assert!(!design.accesskit_node().is_disabled());
}
