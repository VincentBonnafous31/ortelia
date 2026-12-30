//! Tests of the tab « Bibliothèque » of the dialog of images (specifications `image-chooser` and
//! `icon-library`), with the chooser of icons of the application of design.

use std::sync::Arc;

use ortelia_service::library::Background;
use ortelia_service::test_apps::library_svg;

use super::*;
use crate::{Color, FileImage, ImageLibraryRef, LibraryIntent};

// --- Helpers ---

/// The dialog of the default icon of `Personne`, in a copy of the directory, on the tab of the
/// library.
fn library() -> (Folder, AppState) {
    let (dir, mut state) = section(&[]);
    open_library(&mut state, DEFAULT);
    (dir, state)
}

fn open_library(state: &mut AppState, label: &str) {
    open_library_at(state, At::Shown, label);
}

/// Opens the dialog of the field `label` at `at`, on the tab of the library.
pub(crate) fn open_library_at(state: &mut AppState, at: At<'_>, label: &str) {
    open(state, at, label);
    act(state, Act::ShowTab(ImageTab::Library));
}

fn settings(state: &AppState) -> ImageLibraryRef<'_> {
    dialog_of(state).settings().expect("the tab of the library")
}

fn filter(state: &mut AppState, text: &str) {
    act(state, Act::Filter(text.to_owned()));
}

fn code(state: &mut AppState, text: &str) {
    act(
        state,
        Act::Library(LibraryIntent::ColorCode(text.to_owned())),
    );
}

/// Chooses the colour, or the background, named `name`.
fn color(state: &mut AppState, name: &str) {
    let chosen = settings(state).colors().find(|color| color.name == name);
    let chosen = chosen.expect("a colour").color;
    act(state, Act::Library(LibraryIntent::Color(chosen)));
}

fn background(state: &mut AppState, name: &str) {
    let place = settings(state).backgrounds().position(|(n, _)| n == name);
    act(
        state,
        Act::Library(LibraryIntent::Background(place.expect("a background"))),
    );
}

/// The names of the colour and of the background chosen; no name for another colour.
fn style(state: &AppState) -> (Option<&str>, &str) {
    let settings = settings(state);
    let mut colors = settings.colors().filter(|color| color.selected);
    let color = colors.next().map(|color| color.name);
    assert!(colors.next().is_none());
    let mut backgrounds = settings.backgrounds().filter(|(_, chosen)| *chosen);
    let (background, _) = backgrounds.next().expect("a background");
    assert!(backgrounds.next().is_none());
    (color, background)
}

fn image(state: &AppState, name: &str) -> FileImage {
    let cell = dialog_of(state).cell(place(state, name));
    cell.image.expect("an image")
}

// --- Tabs ---

/// Scenario « Ouverture sur la valeur actuelle »; the texts of the tab of the library.
#[test]
fn tabs_of_the_dialog() {
    let (_dir, mut state) = section(&[]);
    open(&mut state, At::Shown, DEFAULT);
    let dialog = dialog_of(&state);
    let tabs = [
        (ImageTab::Folder, "Mes images"),
        (ImageTab::Library, "Bibliothèque"),
    ];
    assert_eq!(
        (dialog.tabs(), dialog.tab()),
        (Some(tabs), ImageTab::Folder)
    );
    assert!(dialog.settings().is_none());
    assert_eq!(selected(&state), ["personne"]);
    let (_, folder_number) = dialog.revealed();

    act(&mut state, Act::ShowTab(ImageTab::Library));
    let dialog = dialog_of(&state);
    assert_eq!((dialog.tab(), dialog.len()), (ImageTab::Library, 354));
    assert_ne!(
        dialog.revealed().1,
        folder_number,
        "each tab shows its cell"
    );
    let settings = settings(&state);
    let texts = [
        settings.theme_text(),
        settings.color_text(),
        settings.background_text(),
    ];
    assert_eq!(texts, ["Thème", "Couleur", "Fond"]);
    assert!(settings.credits().contains("Fluent UI System Icons"));
    assert!(settings.notices().contains("Microsoft Corporation"));
    assert!(settings.licences().contains("Apache License"));
}

/// Scenarios « Dossier sans image » and « Application neuve »: the tab of the folder stays
/// offered, with its import.
#[test]
fn folder_without_image() {
    let (_dir, mut state) = section_with(|dir| {
        without_icons(dir, Some(json!({ "image": "nom" })));
    });
    open(&mut state, At::Shown, DEFAULT);
    assert_eq!(dialog_of(&state).tab(), ImageTab::Library);
    assert_eq!(cells(&state)[0], "personne");
    act(&mut state, Act::ShowTab(ImageTab::Folder));
    let empty = dialog_of(&state).empty_text();
    assert_eq!(empty, Some("Aucune image dans ce dossier."));
    act(&mut state, Act::Import);
    assert!(request(&state).file_name.is_none());
}

/// Scenario « Filtre gardé », and the cell selected in each tab.
#[test]
fn tabs_keep_the_filter_and_their_selection() {
    let (_dir, mut state) = section(&["essai.svg"]);
    open(&mut state, At::Shown, DEFAULT);
    click(&mut state, "essai");
    act(&mut state, Act::ShowTab(ImageTab::Library));
    assert!(selected(&state).is_empty() && !can_choose(&state));
    click(&mut state, "usine");
    act(&mut state, Act::ShowTab(ImageTab::Folder));
    assert_eq!(selected(&state), ["essai"]);
    act(&mut state, Act::ShowTab(ImageTab::Library));
    assert_eq!(selected(&state), ["usine"]);
    let (_, number) = dialog_of(&state).revealed();
    for tab in [ImageTab::Folder, ImageTab::Library] {
        act(&mut state, Act::ShowTab(tab));
    }
    assert_eq!(dialog_of(&state).revealed().1, number, "the same cells");

    act(&mut state, Act::ShowTab(ImageTab::Folder));
    filter(&mut state, "usi");
    assert!(cells(&state).is_empty());
    act(&mut state, Act::ShowTab(ImageTab::Library));
    assert_eq!(dialog_of(&state).filter(), "usi");
    assert_eq!(cells(&state), ["usine"]);
    assert_eq!(selected(&state), ["usine"]);
}

/// A file imported empties the filter of both tabs.
#[test]
fn filter_emptied_by_an_import() {
    let (dir, mut state) = library();
    filter(&mut state, "usine");
    act(&mut state, Act::ShowTab(ImageTab::Folder));
    let file = dir.path().join("essai.svg");
    fs::write(&file, svg("red")).expect("written");
    act(&mut state, Act::Import);
    import(&mut state, Some(file));
    assert_eq!(selected(&state), ["essai"]);
    act(&mut state, Act::ShowTab(ImageTab::Library));
    let dialog = dialog_of(&state);
    assert_eq!((dialog.filter(), dialog.len()), ("", 354));
}

/// Scenario « Sélecteur sans bibliothèque »: an intent of the library does nothing either.
#[test]
fn chooser_without_library() {
    let dir = with_photos(|_| ());
    let mut state = open_at(&dir, 1);
    let person = At::Row("personnes", "Personne", 0);
    state.dispatch(button(&state, person, PHOTO).expect("an active button"));
    for intent in [
        Act::ShowTab(ImageTab::Library),
        Act::Library(LibraryIntent::Color(Color::BLACK)),
        Act::Library(LibraryIntent::Theme(1)),
    ] {
        state.dispatch(Intent::ImageChooser(intent));
        let dialog = state.image_chooser().expect("a dialog");
        assert_eq!((dialog.tabs(), dialog.tab()), (None, ImageTab::Folder));
        assert!(dialog.settings().is_none());
    }
}

// --- Cells ---

/// Scenario « Case d'une icône »; the file of an icon is not in the folder yet.
#[test]
fn cells_of_the_library() {
    let (_dir, mut state) = library();
    let first = dialog_of(&state).cell(0);
    assert_eq!(first.name, "personne");
    assert_eq!(first.tooltip, "personne\nPersonnes");
    let image = first.image.expect("an image");
    let expected = library_svg("person", "#2f7fd6", Background::None);
    assert_eq!(*image.bytes, *expected.as_bytes());
    let again = dialog_of(&state).cell(0).image.expect("an image");
    assert!(Arc::ptr_eq(&image.bytes, &again.bytes), "built once");
    click(&mut state, "personne");
    assert!(can_choose(&state) && !can_edit(&state));
    // The buttons of the folder are not in this tab.
    act(&mut state, Act::Import);
    act(&mut state, Act::Edit);
    let design = design(&mut state);
    assert!(design.file_request().is_none() && design.open_request().is_none());
}

/// Scenarios « Couleur changée » and « Fond carré »: another version of the same image.
#[test]
fn style_of_the_cells() {
    let (_dir, mut state) = library();
    let blue = image(&state, "usine");
    color(&mut state, "rouge");
    background(&mut state, "Disque");
    assert_eq!(style(&state), (Some("rouge"), "Disque"));
    let red = image(&state, "usine");
    let expected = library_svg("building-factory", "#d64545", Background::Disc);
    assert_eq!(*red.bytes, *expected.as_bytes());
    assert!(red.number == blue.number && red.version > blue.version);
    assert_ne!(red.number, image(&state, "personne").number);
    background(&mut state, "Carré");
    let expected = library_svg("building-factory", "#d64545", Background::Square);
    assert_eq!(*image(&state, "usine").bytes, *expected.as_bytes());
}

// --- Filter, theme ---

/// Scenarios « Mot-clé », « Plusieurs mots », « Mot-clé anglais courant en français », « Début
/// d'un mot » and « Thème ».
#[test]
fn filter_and_theme() {
    let (_dir, mut state) = library();
    for (text, expected) in [
        ("indus", &["usine"][..]),
        ("sat rad", &["satellite radar"]),
        ("warning", &["avertissement"]),
        ("eau", &["eau", "goutte"]),
    ] {
        filter(&mut state, text);
        let cells = cells(&state);
        for name in expected {
            assert!(cells.iter().any(|cell| cell == name), "{text}: {cells:?}");
        }
    }
    let cells_of_water = cells(&state);
    for name in ["bateau", "tableau"] {
        assert!(!cells_of_water.iter().any(|cell| cell == name), "{name}");
    }
    filter(&mut state, "sat rad");
    assert_eq!(cells(&state), ["satellite radar"]);
    click(&mut state, "satellite radar");

    let themes: Vec<&str> = settings(&state).themes().collect();
    assert_eq!((themes.len(), themes[0]), (16, "Tous les thèmes"));
    let transport = themes.iter().position(|theme| *theme == "Transport");
    let transport = transport.expect("the theme");
    let (_, number) = dialog_of(&state).revealed();
    act(&mut state, Act::Library(LibraryIntent::Theme(transport)));
    assert_ne!(dialog_of(&state).revealed().1, number, "other cells");
    assert_eq!(settings(&state).theme(), transport);
    let empty = dialog_of(&state).empty_text();
    assert_eq!(empty, Some("Aucune icône ne correspond."));
    filter(&mut state, "");
    let cells = cells(&state);
    assert_eq!((cells.len(), &cells[0][..]), (12, "voiture"));
    act(&mut state, Act::Library(LibraryIntent::Theme(0)));
    assert_eq!(dialog_of(&state).len(), 354);
    assert!(selected(&state).is_empty(), "the icon was hidden meanwhile");
    act(&mut state, Act::Library(LibraryIntent::Theme(99)));
    assert_eq!(settings(&state).theme(), 0);
}

// --- Colour ---

/// Scenarios « Couleur proposée », « Autre couleur » and « Code illisible ».
#[test]
fn code_of_the_color() {
    let (_dir, mut state) = library();
    assert_eq!(style(&state), (Some("bleu"), "Aucun"));
    color(&mut state, "vert");
    assert_eq!(settings(&state).code(), "#2f9a57");
    assert_eq!(style(&state), (Some("vert"), "Aucun"));

    click(&mut state, "usine");
    code(&mut state, "1A2B3C");
    assert_eq!(settings(&state).code(), "1A2B3C", "as it was typed");
    assert_eq!(
        (settings(&state).code_error(), style(&state).0),
        (None, None)
    );
    let shown = image(&state, "usine");
    let expected = library_svg("building-factory", "#1a2b3c", Background::None);
    assert_eq!(*shown.bytes, *expected.as_bytes());
    assert!(can_choose(&state));

    code(&mut state, "#12");
    let error = settings(&state).code_error().expect("an error");
    assert!(error.contains("#2f7fd6"), "{error}");
    assert!(!can_choose(&state));
    assert_eq!(image(&state, "usine"), shown);
    act(&mut state, Act::Choose);
    assert!(is_open(&state));

    // The next dialog starts from the last colour.
    act(&mut state, Act::Cancel);
    open_library(&mut state, DEFAULT);
    assert_eq!(settings(&state).code(), "#1a2b3c");
}

/// Scenario « Série d'icônes »: in the dialog of another field, until the window of design
/// closes; the filter is empty again.
#[test]
fn settings_kept() {
    let (_dir, mut state) = library();
    color(&mut state, "orange");
    background(&mut state, "Disque");
    act(&mut state, Act::Library(LibraryIntent::Theme(3)));
    filter(&mut state, "usine");
    act(&mut state, Act::Cancel);
    select(design(&mut state), ICONS);
    open_library_at(&mut state, PERSON_ICON, FILE);
    assert_eq!(style(&state), (Some("orange"), "Disque"));
    assert_eq!(settings(&state).theme(), 3);
    assert_eq!(dialog_of(&state).filter(), "");

    act(&mut state, Act::Cancel);
    for _ in 0..2 {
        state.dispatch(Intent::ToggleDesign);
        state.prepare();
    }
    select(design(&mut state), PERSON);
    open_library(&mut state, DEFAULT);
    assert_eq!(style(&state), (Some("bleu"), "Aucun"));
    assert_eq!(settings(&state).theme(), 0);
}

// --- Icon chosen ---

/// Scenarios « Icône choisie pour une classe » and « Même icône choisie deux fois ».
#[test]
fn icon_chosen() {
    let (dir, mut state) = library();
    color(&mut state, "rouge");
    choose(&mut state, "usine");
    let written = fs::read(dir.path().join("icons/usine.svg")).expect("written");
    let expected = library_svg("building-factory", "#d64545", Background::None);
    assert_eq!(written, expected.as_bytes());
    let declared_icon = ("usine".to_owned(), "icons/usine.svg".to_owned());
    assert_eq!(icons(&mut state).last(), Some(&declared_icon));
    assert_eq!(chosen(&mut state), "Icône : usine");
    apply(design(&mut state));
    follow(&mut state);
    let icon = tree(&state).icon(2).and_then(|icon| icon.icon);
    let icon = declared(icon.expect("an image"));
    assert_eq!(state.icons()[icon.0].id, "usine");

    let before = revision(design(&mut state));
    let files = folder(&dir);
    open_library(&mut state, DEFAULT);
    let cell = place(&state, "usine");
    act(&mut state, Act::DoubleClick { cell });
    assert!(!is_open(&state));
    assert_eq!(chosen(&mut state), "Icône : usine");
    assert_eq!((folder(&dir), icons(&mut state).len()), (files, 3));
    assert_eq!(revision(design(&mut state)), before);
}

/// Scenario « Nom pris par une autre image ».
#[test]
fn name_of_an_icon_taken() {
    let (dir, mut state) = library();
    let person = dir.path().join("icons/personne.svg");
    let before = fs::read(&person).expect("read");
    choose(&mut state, "personne");
    assert_eq!(fs::read(&person).expect("read"), before);
    let declared = ("personne-2".to_owned(), "icons/personne-2.svg".to_owned());
    assert_eq!(icons(&mut state).last(), Some(&declared));
    assert_eq!(chosen(&mut state), "Icône : personne-2");
}

/// Scenario « Fichier d'une icône »; an application that had no folder gets one.
#[test]
fn icon_chosen_for_a_text() {
    let (_dir, mut state) = section(&[]);
    select(design(&mut state), ICONS);
    open_library_at(&mut state, PERSON_ICON, FILE);
    choose(&mut state, "usine");
    assert_eq!(
        text(design(&mut state), PERSON_ICON, FILE),
        "icons/usine.svg"
    );
    assert_eq!(icons(&mut state).len(), 2);

    let (dir, mut state) = section_with(|dir| {
        without_icons(dir, Some(json!({ "image": "nom" })));
    });
    open(&mut state, At::Shown, DEFAULT);
    choose(&mut state, "usine");
    assert_eq!(folder(&dir), ["usine.svg"]);
    assert_eq!(icons(&mut state).len(), 1);
    assert_eq!(chosen(&mut state), "Icône : usine");
}

/// Scenario « Dossier impossible à créer »: the message stays until the next action.
#[test]
fn icon_not_written() {
    let (_dir, mut state) = section_with(|dir| {
        without_icons(dir, Some(json!({ "image": "nom" })));
        fs::write(dir.join("icons"), "not a folder").expect("written");
    });
    open(&mut state, At::Shown, DEFAULT);
    let before = revision(design(&mut state));
    click(&mut state, "usine");
    act(&mut state, Act::Choose);
    assert!(is_open(&state));
    let shown = failure(&state).expect("a message");
    assert!(
        shown.starts_with("Écriture de usine.svg impossible : "),
        "{shown}"
    );
    assert_eq!(selected(&state), ["usine"]);
    assert_eq!(revision(design(&mut state)), before);
    assert!(icons(&mut state).is_empty());
    color(&mut state, "vert");
    assert_eq!(failure(&state), None);
}

/// An icon whose declared file is missing is corrected by the same icon of the library, chosen
/// for it.
#[test]
fn missing_file_written() {
    let (dir, mut state) = library();
    choose(&mut state, "usine");
    apply(design(&mut state));
    fs::remove_file(dir.path().join("icons/usine.svg")).expect("removed");
    state.dispatch(Intent::RefreshImages);
    assert!(state.preview_stale().is_some());
    open_library(&mut state, DEFAULT);
    choose(&mut state, "usine");
    assert_eq!(chosen(&mut state), "Icône : usine");
    assert_eq!(icons(&mut state).len(), 3);
    assert_eq!(state.preview_stale(), None);
}

// --- The application of design ---

/// Scenario « Icônes de l'annuaire refaites avec la bibliothèque » (`configuration-editor`):
/// saved, then opened again.
#[test]
fn icons_of_the_directory_made_with_the_library() {
    let (dir, mut state) = directory_with(|dir| {
        without_icons(dir, None);
        fs::remove_dir_all(dir.join("autres")).expect("removed");
    });
    for (presentation, icon) in [("Présentation : Annuaire", "livre"), (PERSON, "personne")] {
        select(design(&mut state), presentation);
        click_box(design(&mut state), FORM, SECTION);
        open(&mut state, At::Shown, DEFAULT);
        // The first time, the folder has no image: the library is shown.
        act(&mut state, Act::ShowTab(ImageTab::Library));
        choose(&mut state, icon);
        apply(design(&mut state));
    }
    no_problem(design(&mut state));
    state.dispatch(Intent::Design(Box::new(Intent::Save)));

    let dir = dir.path().join("annuaire");
    assert_eq!(
        file_names(&dir.join("icons")),
        ["livre.svg", "personne.svg"]
    );
    let mut state = AppState::open(&dir.join("app.json"));
    state.prepare();
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    let ids: Vec<&str> = state.icons().iter().map(|icon| icon.id.as_str()).collect();
    assert_eq!(ids, ["livre", "personne"]);
    let icon = |row: usize| tree(&state).icon(row).and_then(|icon| icon.icon);
    let id = |row: usize| ids[declared(icon(row).expect("an icon")).0];
    assert_eq!((id(1), id(2), id(11)), ("livre", "personne", "personne"));
}

// --- Languages ---

/// Scenario « Nom dans les deux langues » (`icon-library`); the dialog open follows the
/// language, its icon selected too.
#[test]
fn library_in_english() {
    let (dir, mut state) = library();
    click(&mut state, "usine");
    state.dispatch(Intent::Design(Box::new(Intent::SetLanguage(
        "en".to_owned(),
    ))));
    assert_eq!(selected(&state), ["factory"]);
    let dialog = dialog_of(&state);
    let tabs = dialog.tabs().expect("tabs").map(|(_, text)| text);
    assert_eq!(tabs, ["My images", "Library"]);
    let shown = settings(&state);
    let themes: Vec<&str> = shown.themes().take(2).collect();
    assert_eq!(themes, ["All themes", "People"]);
    assert_eq!(style(&state), (Some("blue"), "None"));
    act(&mut state, Act::Choose);
    assert!(folder(&dir).contains(&"factory.svg".to_owned()));
}
