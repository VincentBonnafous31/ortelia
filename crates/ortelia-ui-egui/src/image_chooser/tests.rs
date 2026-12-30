//! Tests of the drawing of the dialog of images, without a screen (specifications
//! `image-chooser`, `file-chooser` and `form-view`): its cells, and the clicks and keys turned
//! into intents, for the photo of a person of the directory; then, in the window of design, the
//! file asked to the system and the image opened in another program, both replaced by scripts.

mod library;

use std::io;

use egui::accesskit::Toggled;
use egui::{Key, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{AppState, ImageChooserIntent, Intent};
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::file_dialog::{FileChooser, ScriptedChooser};
use crate::file_opener::{FileOpener, ScriptedOpener};
use crate::tests::design::{column_texts, design_window, show_icons};
use crate::tests::{
    Recorder, WINDOW, directory_copy, edited, lock_app_tests, recorder_of, scroll, show,
    take_intents,
};
use crate::{OrteliaApp, default_chooser, default_opener};

const OPEN: &str = "Choisir…";
const IMPORT: &str = "Importer un fichier…";
const EDIT: &str = "Modifier…";

fn named<'j>(list: &'j mut Json, key: &str, name: &str) -> &'j mut Json {
    let mut items = list.as_array_mut().expect("a list").iter_mut();
    items.find(|item| item[key] == name).expect("an item")
}

/// A directory whose persons have a photo, chosen among the images of its folder `icons`.
fn photo_directory() -> TempDir {
    let dir = directory_copy();
    edited(&dir, "annuaire.model.json", |model| {
        let person = named(&mut model["packages"][0]["classes"], "name", "Personne");
        person["attributes"][0]["identifier"] = json!(true);
        let attributes = person["attributes"].as_array_mut().expect("attributes");
        attributes.push(json!({ "name": "photo", "type": "String" }));
    });
    edited(&dir, "app.json", |app| {
        app["choosers"] = json!([ { "_type_": "ImageChooser", "id": "photo", "file": "photo",
            "target": "/annuaire/personnes", "class": "Personne", "folder": "icons" } ]);
        let person = named(&mut app["presentations"]["items"], "class", "Personne");
        person["features"] = json!([ { "path": "photo", "chooser": "photo" } ]);
        person["form"] = json!({ "elements": [ { "_type_": "Field", "path": "photo" } ] });
    });
    dir
}

/// This directory, the person `Dupont` shown, without photo, and the dialog open.
fn photo_dialog() -> (TempDir, AppState) {
    let dir = photo_directory();
    let state = dialog_open(&dir);
    (dir, state)
}

/// The application of `dir`, the person `Dupont` shown, the dialog of the photo open by its
/// button.
fn dialog_open(dir: &TempDir) -> AppState {
    let open = || {
        let state = AppState::open(&dir.path().join("app.json"));
        assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
        show(state, "Dupont")
    };
    let mut harness = recorder(open());
    harness.get_by_label(OPEN).click();
    harness.run();
    let [intent] = <[Intent; 1]>::try_from(take_intents(&mut harness)).expect("one intent");
    let mut state = open();
    state.dispatch(intent);
    state.prepare();
    assert!(state.image_chooser().is_some());
    state
}

fn recorder(state: AppState) -> Harness<'static, Recorder> {
    // Small steps, so that two clicks make a double click.
    let builder = Harness::builder().with_size(WINDOW).with_step_dt(0.05);
    let mut harness = recorder_of(builder, state);
    harness.run();
    harness
}

fn dialog<'h, S>(harness: &'h Harness<'_, S>) -> Node<'h> {
    harness.get_by_role(Role::Dialog)
}

fn cell<'h, S>(harness: &'h Harness<'_, S>, name: &'h str) -> Node<'h> {
    dialog(harness).get_by_role_and_label(Role::ListBoxOption, name)
}

/// The cells drawn, from left to right: their names, and whether they are selected.
fn cells<S>(harness: &Harness<'_, S>) -> Vec<(String, bool)> {
    let grid = dialog(harness).get_by_role(Role::ListBox);
    let mut cells: Vec<_> = grid.query_all_by_role(Role::ListBoxOption).collect();
    let place = |node: &Node<'_>| (node.rect().top(), node.rect().left());
    cells.sort_by(|a, b| place(a).partial_cmp(&place(b)).expect("ordered"));
    let described = |node: Node<'_>| {
        let node = node.accesskit_node();
        let selected = node.toggled() == Some(Toggled::True);
        (node.label().unwrap_or_default(), selected)
    };
    cells.into_iter().map(described).collect()
}

fn enabled<S>(harness: &Harness<'_, S>, button: &str) -> bool {
    let button = dialog(harness).get_by_role_and_label(Role::Button, button);
    !button.accesskit_node().is_disabled()
}

fn button<S>(harness: &mut Harness<'_, S>, name: &str) {
    dialog(harness)
        .get_by_role_and_label(Role::Button, name)
        .click();
    harness.run();
}

/// The intents of the dialog recorded since the last call.
fn intents(harness: &mut Harness<'_, Recorder>) -> Vec<ImageChooserIntent> {
    let of_dialog = |intent| match intent {
        Intent::ImageChooser(intent) => intent,
        other => panic!("{other:?}"),
    };
    take_intents(harness).into_iter().map(of_dialog).collect()
}

// --- Drawing and intents ---

/// The title, the cells with their tooltips, and the buttons without selection.
#[test]
fn cells_without_selection() {
    let (_dir, state) = photo_dialog();
    let harness = recorder(state);
    let expected = ["annuaire", "personne"].map(|name| (name.to_owned(), false));
    assert_eq!(cells(&harness), expected);
    dialog(&harness).get_by_label("#Personne.photo#");
    let tooltip = cell(&harness, "personne").accesskit_node().description();
    assert_eq!(tooltip.as_deref(), Some("icons/personne.svg"));
    assert!(enabled(&harness, IMPORT) && enabled(&harness, "Annuler"));
    assert!(!enabled(&harness, EDIT) && !enabled(&harness, "Choisir"));
}

/// Scenario « Clic sur une case », then a double click and the buttons.
#[test]
fn clicks() {
    let (_dir, mut state) = photo_dialog();
    state.dispatch(Intent::ImageChooser(ImageChooserIntent::Click { cell: 1 }));
    let mut harness = recorder(state);
    cell(&harness, "annuaire").click();
    harness.run();
    assert_eq!(
        intents(&mut harness),
        [ImageChooserIntent::Click { cell: 0 }]
    );
    harness.run_steps(20);
    cell(&harness, "personne").click();
    cell(&harness, "personne").click();
    harness.run();
    let click = ImageChooserIntent::Click { cell: 1 };
    let double = ImageChooserIntent::DoubleClick { cell: 1 };
    assert_eq!(intents(&mut harness), [click, double]);
    for (name, intent) in [
        (IMPORT, ImageChooserIntent::Import),
        (EDIT, ImageChooserIntent::Edit),
        ("Choisir", ImageChooserIntent::Choose),
        ("Annuler", ImageChooserIntent::Cancel),
    ] {
        button(&mut harness, name);
        assert_eq!(intents(&mut harness), [intent]);
    }
}

/// An image that is not square keeps its proportions.
#[test]
fn wide_image() {
    let (dir, mut state) = photo_dialog();
    let wide = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 50"><path fill="red" d="M0 0h200v50H0z"/></svg>"#;
    std::fs::write(dir.path().join("icons/wide.svg"), wide).expect("written");
    state.dispatch(Intent::RefreshImages);
    let harness = recorder(state);
    cell(&harness, "wide");
    let manager = harness.ctx.tex_manager();
    let manager = manager.read();
    let mut sizes: Vec<_> = (manager.allocated())
        .filter(|(_, meta)| meta.name.starts_with("bytes://ortelia/file/"))
        .map(|(_, meta)| meta.size)
        .collect();
    sizes.sort();
    assert_eq!(sizes, [[32, 8], [32, 32], [32, 32]]);
}

/// The filter has the focus at the opening; Escape cancels the dialog.
#[test]
fn keys() {
    let (_dir, state) = photo_dialog();
    let mut harness = recorder(state);
    harness.event(egui::Event::Text("p".to_owned()));
    harness.run();
    let typed = ImageChooserIntent::Filter("p".to_owned());
    assert_eq!(intents(&mut harness), [typed]);
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(intents(&mut harness), [ImageChooserIntent::Cancel]);
}

/// A click outside cancels the dialog.
#[test]
fn click_outside() {
    let (_dir, state) = photo_dialog();
    let mut harness = recorder(state);
    let outside = egui::pos2(5.0, WINDOW[1] - 5.0);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerMoved(outside));
        harness.event(egui::Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run();
    assert_eq!(intents(&mut harness), [ImageChooserIntent::Cancel]);
}

/// Only the rows in view are drawn, and the cell selected is brought into view.
#[test]
fn rows_in_view() {
    let (dir, mut state) = photo_dialog();
    let icons = dir.path().join("icons");
    for number in 0..200 {
        let copy = icons.join(format!("a-{number:03}.svg"));
        std::fs::copy(icons.join("personne.svg"), copy).expect("copied");
    }
    state.dispatch(Intent::RefreshImages);
    assert_eq!(state.image_chooser().expect("a dialog").len(), 202);
    let harness = recorder(state);
    let shown = cells(&harness);
    assert!((10..40).contains(&shown.len()), "{}", shown.len());
    assert_eq!(shown[0].0, "a-000");

    // The cell of the person, who designates one of them, is far below: the dialog opens on it.
    let mut state = harness_state(&dir, "icons/personne.svg");
    state.prepare();
    let harness = recorder(state);
    assert!(cells(&harness).contains(&("Dupont".to_owned(), true)));
    let shown = cell(&harness, "Dupont").rect();
    let dialog = dialog(&harness);
    let filter = dialog.get_by_role(Role::TextInput).rect();
    let buttons = dialog.get_by_label(IMPORT).rect();
    assert!(filter.bottom() <= shown.top() && shown.bottom() <= buttons.top());
}

/// The directory of `dir`, the photo of `Dupont` being `photo`, its dialog open.
fn harness_state(dir: &TempDir, photo: &str) -> AppState {
    edited(dir, "personnes.json", |data| {
        named(data, "nom", "Dupont")["photo"] = json!(photo);
    });
    dialog_open(dir)
}

// --- In the window of design ---

/// The window of design of a copy of the directory, the dialog of the icon by default of
/// `Personne` open; the files are chosen by `chooser`, and opened by `opener`.
fn icon_dialog(
    chooser: &ScriptedChooser,
    opener: Option<&ScriptedOpener>,
) -> (TempDir, Harness<'static, OrteliaApp>) {
    let dir = directory_copy();
    let builder = Harness::builder().with_size([1600.0, 1000.0]);
    let chooser = Box::new(chooser.clone());
    let opener = opener.map_or_else(default_opener, |opener| Box::new(opener.clone()));
    let harness = opened(&dir, builder, chooser, opener);
    (dir, harness)
}

/// The same, drawn by `builder`, with more images in the folder of the icons: `essai`, that of
/// `annuaire`, and `faux`, which is not an image.
pub(crate) fn icons_open(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (TempDir, Harness<'static, OrteliaApp>) {
    let dir = directory_copy();
    let icons = dir.path().join("icons");
    std::fs::copy(icons.join("annuaire.svg"), icons.join("essai.svg")).expect("copied");
    std::fs::write(icons.join("faux.svg"), "pas du svg").expect("written");
    let harness = opened(&dir, builder, default_chooser(), default_opener());
    (dir, harness)
}

fn opened(
    dir: &TempDir,
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
    chooser: Box<dyn FileChooser>,
    opener: Box<dyn FileOpener>,
) -> Harness<'static, OrteliaApp> {
    let mut state = AppState::open(&dir.path().join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::with_system(state, chooser, opener));
    harness.run();
    crate::tests::design::show_default_icon(&mut harness);
    open_dialog(&mut harness);
    harness
}

/// Opens the dialog of the icon by default, by its button, that the form scrolls to.
fn open_dialog(harness: &mut Harness<'static, OrteliaApp>) {
    const LIST: &str = "Icône par défaut";
    (design_window(harness).get_by_role_and_label(Role::ComboBox, LIST)).scroll_to_me();
    // The scrolling is animated.
    harness.run_steps(10);
    let form = design_window(harness).get_by_role(Role::Form);
    let list = form.get_by_role_and_label(Role::ComboBox, LIST);
    let line = list.rect().y_range();
    let mut buttons = form.query_all_by_label(OPEN);
    let button = buttons.find(|button| line.contains(button.rect().center().y));
    button.expect("a button").click();
    drop(buttons);
    harness.run();
}

/// The number of textures of images of files loaded, `width` wide.
fn textures<S>(harness: &Harness<'_, S>, width: usize) -> usize {
    let manager = harness.ctx.tex_manager();
    let manager = manager.read();
    let of_files = |name: &str| name.starts_with("bytes://ortelia/file/");
    (manager.allocated())
        .filter(|(_, meta)| of_files(&meta.name) && meta.size[0] == width)
        .count()
}

/// Those of the cells of the dialog.
fn large(harness: &Harness<'_, OrteliaApp>) -> usize {
    textures(harness, 32)
}

/// Scenario « Cases de la boîte »: an image and a name per icon, that of the field selected.
#[test]
fn icons_of_the_configuration() {
    let _lock = lock_app_tests();
    let (_dir, harness) = icon_dialog(&ScriptedChooser::default(), None);
    let selected = |name: &str| (name.to_owned(), name == "personne");
    assert_eq!(cells(&harness), ["annuaire", "personne"].map(selected));
    assert!(enabled(&harness, EDIT) && enabled(&harness, "Choisir"));
    // At 32 points in the dialog; the tree draws them at 16.
    assert_eq!(large(&harness), 2);
}

/// The file is asked once to the system by the window of design, and its answer selects the
/// image imported, then chosen.
#[test]
fn image_imported() {
    let _lock = lock_app_tests();
    let chooser = ScriptedChooser::default();
    let (dir, mut harness) = icon_dialog(&chooser, None);
    button(&mut harness, IMPORT);
    harness.run();
    let started = chooser.0.borrow().started.clone();
    let [request] = started.as_slice() else {
        panic!("{started:?}")
    };
    assert_eq!(request.folder, dir.path());
    assert_eq!(request.filter.as_ref().expect("a filter").extension, "svg");
    let image = dir.path().join("station.svg");
    std::fs::copy(dir.path().join("icons/annuaire.svg"), &image).expect("copied");
    chooser
        .0
        .borrow_mut()
        .answers
        .push_back((request.id, Some(image)));
    harness.run();
    // The same image as `annuaire`, under another name: copied all the same.
    assert!(dir.path().join("icons/station.svg").exists());
    assert!(cells(&harness).contains(&("station".to_owned(), true)));
    button(&mut harness, "Choisir");
    assert!(harness.query_by_role(Role::Dialog).is_none());
    // The configuration is modified: the title of the window has an asterisk.
    let form = harness.get_by_role(Role::Window).get_by_role(Role::Form);
    let list = form.query_all_by_role(Role::ComboBox);
    let values: Vec<_> = list.filter_map(|list| list.value()).collect();
    assert!(
        values.iter().any(|value| value == "Icône : station"),
        "{values:?}"
    );
    assert_eq!(chooser.0.borrow().started.len(), 1);
}

/// « Modifier… » opens the file once in another program; a failure is shown in the dialog.
#[test]
fn image_opened_in_another_program() {
    let _lock = lock_app_tests();
    let opener = ScriptedOpener::default();
    let (dir, mut harness) = icon_dialog(&ScriptedChooser::default(), Some(&opener));
    button(&mut harness, EDIT);
    harness.run();
    let opened = opener.0.borrow().opened.clone();
    let [request] = opened.as_slice() else {
        panic!("{opened:?}")
    };
    assert_eq!(request.path, dir.path().join("icons/personne.svg"));
    let failure = (request.id, io::Error::from(io::ErrorKind::NotFound));
    opener.0.borrow_mut().failures.push_back(failure);
    harness.run();
    dialog(&harness).get_by_label_contains("Ouverture de personne.svg impossible");
    button(&mut harness, EDIT);
    assert_eq!(opener.0.borrow().opened.len(), 2);
}

/// The icon of an object is chosen from the window of design too, without the help of the
/// label of its form.
#[test]
fn file_of_an_icon() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = icon_dialog(&ScriptedChooser::default(), None);
    button(&mut harness, "Annuler");
    show_icons(&mut harness);
    // Of the first icon, `annuaire`.
    let file = |harness: &Harness<'static, OrteliaApp>| {
        column_texts(harness, "Icônes", "Fichier").swap_remove(0)
    };
    assert_eq!(file(&harness), "icons/annuaire.svg");
    let form = design_window(&harness).get_by_role(Role::Form);
    let first =
        (form.query_all_by_label(OPEN)).min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    first.expect("a button").click();
    harness.run();
    dialog(&harness).get_by_label("Fichier");
    cell(&harness, "personne").click();
    harness.run();
    button(&mut harness, "Choisir");
    assert_eq!(file(&harness), "icons/personne.svg");
}
