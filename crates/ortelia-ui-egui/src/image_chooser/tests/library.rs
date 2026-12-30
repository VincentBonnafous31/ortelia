//! Tests of the drawing of the tab « Bibliothèque »: its settings turned into intents, the size
//! of the dialog, and the images released when it closes.

use egui::Rect;
use ortelia_presentation::{Color, ImageTab, LibraryIntent};

use super::*;

/// The dialog of the photo of a person, whose chooser has the library, on the tab `tab`.
fn library_dialog(tab: ImageTab) -> (TempDir, AppState) {
    let dir = photo_directory();
    edited(&dir, "app.json", |app| {
        app["choosers"][0]["library"] = json!("ortelia:icons");
    });
    let mut state = dialog_open(&dir);
    dispatch(&mut state, ImageChooserIntent::ShowTab(tab));
    (dir, state)
}

fn dispatch(state: &mut AppState, intent: ImageChooserIntent) {
    state.dispatch(Intent::ImageChooser(intent));
}

fn library() -> (TempDir, Harness<'static, Recorder>) {
    let (dir, state) = library_dialog(ImageTab::Library);
    (dir, recorder(state))
}

/// The node of role `role` named `name` of the dialog.
fn node<'h, S>(harness: &'h Harness<'_, S>, role: Role, name: &'h str) -> Node<'h> {
    dialog(harness).get_by_role_and_label(role, name)
}

fn selected<S>(harness: &Harness<'_, S>, role: Role, name: &str) -> bool {
    node(harness, role, name).accesskit_node().toggled() == Some(Toggled::True)
}

/// Scenario « Clic sur un onglet »: its intent, and no other; the filter then has the focus.
#[test]
fn tabs() {
    let (_dir, state) = library_dialog(ImageTab::Folder);
    let mut harness = recorder(state);
    assert!(selected(&harness, Role::Tab, "Mes images"));
    assert!(!selected(&harness, Role::Tab, "Bibliothèque"));
    node(&harness, Role::Tab, "Mes images").click();
    harness.run();
    assert_eq!(intents(&mut harness), []);
    node(&harness, Role::Tab, "Bibliothèque").click();
    harness.run();
    let shown = ImageChooserIntent::ShowTab(ImageTab::Library);
    assert_eq!(intents(&mut harness), [shown]);
    harness.event(egui::Event::Text("u".to_owned()));
    harness.run();
    let typed = ImageChooserIntent::Filter("u".to_owned());
    assert_eq!(intents(&mut harness), [typed]);
}

/// A dialog without library has no tab.
#[test]
fn without_library() {
    let (_dir, state) = photo_dialog();
    let harness = recorder(state);
    assert!(dialog(&harness).query_by_role(Role::Tab).is_none());
}

/// Scenario « Clic sur une couleur »; the theme and the background; the state of each.
#[test]
fn settings() {
    let (_dir, mut harness) = library();
    assert_eq!(cells(&harness)[0], ("personne".to_owned(), false));
    assert!(selected(&harness, Role::RadioButton, "bleu"));
    assert!(!selected(&harness, Role::RadioButton, "rouge"));
    assert!(selected(&harness, Role::RadioButton, "Aucun"));
    for (name, intent) in [
        (
            "rouge",
            ImageChooserIntent::Library(LibraryIntent::Color(Color([0xd6, 0x45, 0x45]))),
        ),
        (
            "Disque",
            ImageChooserIntent::Library(LibraryIntent::Background(2)),
        ),
    ] {
        node(&harness, Role::RadioButton, name).click_accesskit();
        harness.run();
        assert_eq!(intents(&mut harness), [intent]);
    }
    let list = node(&harness, Role::ComboBox, "Thème");
    assert_eq!(list.value().as_deref(), Some("Tous les thèmes"));
    list.click();
    harness.run();
    let entry = harness.get_by_label("Personnes");
    entry.click();
    harness.run();
    assert_eq!(
        intents(&mut harness),
        [ImageChooserIntent::Library(LibraryIntent::Theme(1))]
    );
    // The buttons of the folder are not there.
    for name in [IMPORT, EDIT] {
        assert!(dialog(&harness).query_by_label(name).is_none(), "{name}");
    }
}

/// The field of the colour: its text, what is typed in it, and the reason why it is refused.
#[test]
fn code_of_the_color() {
    let (_dir, mut harness) = library();
    let field = node(&harness, Role::TextInput, "Couleur");
    assert_eq!(field.value().as_deref(), Some("#2f7fd6"));
    assert_eq!(field.accesskit_node().description(), None);
    field.focus();
    harness.run();
    harness.key_press(Key::End);
    harness.event(egui::Event::Text("0".to_owned()));
    harness.run();
    let typed = ImageChooserIntent::Library(LibraryIntent::ColorCode("#2f7fd60".to_owned()));
    assert_eq!(intents(&mut harness), std::slice::from_ref(&typed));

    let (_dir, mut state) = library_dialog(ImageTab::Library);
    dispatch(&mut state, ImageChooserIntent::Click { cell: 0 });
    dispatch(&mut state, typed);
    let harness = recorder(state);
    let field = node(&harness, Role::TextInput, "Couleur");
    let reason = field.accesskit_node().description().unwrap_or_default();
    assert!(reason.contains("Six chiffres"), "{reason}");
    assert!(!enabled(&harness, "Choisir"));
}

/// The size of the dialog does not change from a tab to the other, even with fewer icons.
#[test]
fn size_of_the_dialog() {
    let size = |tab: ImageTab, filter: &str| -> Rect {
        let (_dir, mut state) = library_dialog(tab);
        dispatch(&mut state, ImageChooserIntent::Filter(filter.to_owned()));
        let harness = recorder(state);
        // The dialog itself covers the window: from its title to its last button.
        let title = dialog(&harness).get_by_label("#Personne.photo#").rect();
        title.union(node(&harness, Role::Button, "Annuler").rect())
    };
    let library = size(ImageTab::Library, "");
    assert_eq!(size(ImageTab::Folder, ""), library);
    assert_eq!(size(ImageTab::Library, "zzz"), library);
}

/// The notices are in the tooltip of the origin of the icons, and a click shows the licences;
/// Escape, or a click outside, closes them before the dialog.
#[test]
fn licences() {
    let (_dir, mut harness) = library();
    let credits = dialog(&harness).get_by_label_contains("Fluent UI System Icons (MIT)");
    let notices = credits.accesskit_node().description().unwrap_or_default();
    assert!(notices.contains("Pictogrammers"), "{notices}");
    credits.click();
    harness.run();
    harness.get_by_label_contains("TERMS AND CONDITIONS FOR USE");
    harness.key_press(Key::Escape);
    harness.run();
    let shown = harness.query_by_label_contains("TERMS AND CONDITIONS FOR USE");
    assert!(shown.is_none());
    assert_eq!(intents(&mut harness), []);
}

/// Turns the wheel over the cells, down to the last ones.
fn scroll_down(harness: &mut Harness<'_, OrteliaApp>) {
    let over = cell(harness, "personne").rect().center();
    for _ in 0..3 {
        scroll(harness, over, -20_000.0);
    }
}

/// Another theme, or another opening, shows its first icons, wherever the cells were scrolled; a
/// tab keeps its place while the dialog is open.
#[test]
fn first_icons_shown() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = icon_dialog(&ScriptedChooser::default(), None);
    let first = |harness: &Harness<'_, OrteliaApp>| cells(harness)[0].0.clone();
    node(&harness, Role::Tab, "Bibliothèque").click();
    harness.run();
    assert_eq!(first(&harness), "personne");
    scroll_down(&mut harness);
    let last = first(&harness);
    assert_ne!(last, "personne");
    for tab in ["Mes images", "Bibliothèque"] {
        node(&harness, Role::Tab, tab).click();
        harness.run();
    }
    assert_eq!(first(&harness), last);

    let theme = Intent::ImageChooser(ImageChooserIntent::Library(LibraryIntent::Theme(1)));
    let state = &mut harness.state_mut().state;
    state.dispatch(Intent::Design(Box::new(theme)));
    harness.run_steps(1);
    assert_eq!(first(&harness), "personne");

    let all = Intent::ImageChooser(ImageChooserIntent::Library(LibraryIntent::Theme(0)));
    let state = &mut harness.state_mut().state;
    state.dispatch(Intent::Design(Box::new(all)));
    harness.run();
    scroll_down(&mut harness);
    assert_ne!(first(&harness), "personne");
    button(&mut harness, "Annuler");
    open_dialog(&mut harness);
    node(&harness, Role::Tab, "Bibliothèque").click();
    harness.run();
    assert_eq!(first(&harness), "personne");
}

/// Scenarios « Fermeture de la boîte » and « Image montrée dans l'arbre »: the images of the
/// dialog are released, and the tree draws its own ones again.
#[test]
fn images_released() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = icon_dialog(&ScriptedChooser::default(), None);
    let in_the_tree = |harness: &Harness<'_, OrteliaApp>| textures(harness, 16);
    let shown = in_the_tree(&harness);
    assert!(shown > 0);
    node(&harness, Role::Tab, "Bibliothèque").click();
    harness.run();
    assert!(large(&harness) > 20);
    // Another colour takes the place of the first one.
    let before = large(&harness);
    node(&harness, Role::RadioButton, "rouge").click_accesskit();
    harness.run();
    assert_eq!(large(&harness), before);

    button(&mut harness, "Annuler");
    harness.run();
    assert_eq!((large(&harness), in_the_tree(&harness)), (0, shown));
}

/// The window of design closes with its dialog open.
#[test]
fn images_released_with_the_window() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = icon_dialog(&ScriptedChooser::default(), None);
    assert_eq!(large(&harness), 2);
    let state = &mut harness.state_mut().state;
    state.dispatch(Intent::ToggleDesign);
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    assert_eq!(large(&harness), 0);
}
