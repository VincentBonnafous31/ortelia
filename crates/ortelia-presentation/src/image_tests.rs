//! Tests of the images read from the files that the objects designate (specification `icons`,
//! requirements « Image lue dans un attribut » and « Images relues au retour du focus »;
//! `configuration-preview`, requirement « Image modifiée suivie »), on copies of the directory.

use std::fs;
use std::path::Path;

use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::config_paths_tests::{design, follow};
use crate::design_config_tests::{PERSON, editor, select_under};
use crate::model_editor_tests::{FORM, link_cell, rename, select, unfold};
use crate::test_support::{
    declared, directory_copy, directory_edited, example, form, open_dir, presentation_of, svg,
};
use crate::tree::tests::{row, tree};

const PERSON_ICON: &str = "Icône : personne";

/// The icon of the row `label` of the tree.
fn icon_of(state: &AppState, label: &str) -> IconImage {
    let icon = tree(state).icon(row(state, label)).expect("icon");
    icon.icon.expect("an image")
}

/// The content of the file that the image `image` shows.
fn content(image: IconImage) -> String {
    let IconImage::File(image) = image else {
        panic!("an icon declared: {image:?}")
    };
    String::from_utf8(image.bytes.to_vec()).expect("text")
}

/// The identifier of the icon declared `image`, in the application `state`.
fn name(state: &AppState, image: IconImage) -> String {
    state.icons()[declared(image).0].id.clone()
}

fn read(dir: &Path, file: &str) -> String {
    fs::read_to_string(dir.join(file)).expect("read")
}

fn write(dir: &Path, file: &str, text: &str) {
    fs::write(dir.join(file), text).expect("written");
}

/// Scenarios « Icône de la configuration » and « Image dans une liste ».
#[test]
fn icon_of_the_configuration() {
    let (dir, mut state) = editor();
    let dir = dir.path().join("annuaire");
    let person = read(&dir, "icons/personne.svg");
    assert_eq!(content(icon_of(&state, PERSON_ICON)), person);

    select_under(&mut state, PERSON, "Icône d'objet");
    let entries = form(&state, FORM).link_candidates(link_cell(&state, "Icône par défaut"));
    let images: Vec<(String, String)> = (entries.into_iter())
        .filter(|entry| matches!(entry.target, LinkTarget::Object(_)))
        .map(|entry| {
            let icon = entry.icon.expect("icon").icon.expect("an image");
            (entry.text, content(icon))
        })
        .collect();
    let directory = read(&dir, "icons/annuaire.svg");
    let expected = [
        ("Icône : annuaire".to_owned(), directory),
        (PERSON_ICON.to_owned(), person.clone()),
    ];
    assert_eq!(images, expected);

    select(&mut state, PERSON_ICON);
    let banner = form(&state, FORM).banner().expect("banner");
    let icon = banner.icon.expect("icon").icon.expect("an image");
    assert_eq!(content(icon), person);
}

/// Scenarios « Image modifiée par un autre programme » and « Image devenue illisible »; the file
/// is not read again before the focus comes back.
#[test]
fn image_changed_on_the_disk() {
    let (dir, mut state) = editor();
    let dir = dir.path().join("annuaire");
    let before = icon_of(&state, PERSON_ICON);
    write(&dir, "icons/personne.svg", &svg("red"));
    assert_eq!(icon_of(&state, PERSON_ICON), before);
    state.dispatch(Intent::RefreshImages);
    assert_eq!(content(icon_of(&state, PERSON_ICON)), svg("red"));

    write(&dir, "icons/personne.svg", "pas du svg");
    state.dispatch(Intent::RefreshImages);
    let shown = icon_of(&state, PERSON_ICON);
    assert_eq!(name(&state, shown), "icone");
}

/// A directory in design mode.
fn in_design_mode() -> (TempDir, AppState) {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    assert!(state.preview_stale().is_none());
    (dir, state)
}

/// The bytes that the application draws for its icon `id`.
fn drawn(state: &AppState, id: &str) -> String {
    let icon = state.icons().iter().find(|icon| icon.id == id);
    String::from_utf8(icon.expect("icon").bytes.to_vec()).expect("text")
}

/// Scenario « Icône redessinée »: whichever window has the focus again, and nothing to save.
#[test]
fn icon_drawn_again_in_the_main_window() {
    let refresh = Intent::RefreshImages;
    for intent in [refresh.clone(), Intent::Design(Box::new(refresh))] {
        let (dir, mut state) = in_design_mode();
        let generation = state.icons_generation();
        state.dispatch(intent.clone());
        assert_eq!(state.icons_generation(), generation, "no file changed");
        write(dir.path(), "icons/personne.svg", &svg("red"));
        state.dispatch(intent);
        assert_eq!(drawn(&state, "personne"), svg("red"));
        assert_ne!(state.icons_generation(), generation);
        assert!(!state.is_modified());
        assert!(!state.design().expect("design mode").is_modified());

        // The image is that of the file: leaving the design mode keeps it.
        state.dispatch(Intent::ToggleDesign);
        assert!(state.design().is_none());
        assert_eq!(drawn(&state, "personne"), svg("red"));
    }
}

/// Scenario « Icône devenue illisible » of the preview, then the file corrected.
#[test]
fn unreadable_icon_stops_the_preview() {
    let (dir, mut state) = in_design_mode();
    let before = drawn(&state, "personne");
    write(dir.path(), "icons/personne.svg", "pas du svg");
    let refresh = Intent::Design(Box::new(Intent::RefreshImages));
    state.dispatch(refresh.clone());
    assert_eq!(state.preview_stale(), Some("Aperçu non à jour"));
    assert_eq!(drawn(&state, "personne"), before);
    // The table of the problems says it, though the document has the same revision.
    let design = state.design().expect("design mode");
    let Some(ViewRef::Table(problems)) = design.view("problemes") else {
        panic!("no table")
    };
    let cited = |row| {
        (0..problems.columns().len()).any(|column| {
            let cell = problems.cell(row, column);
            cell.text()
                .is_some_and(|text| text.contains("personne.svg"))
        })
    };
    assert!((0..problems.row_count()).any(cited));

    write(dir.path(), "icons/personne.svg", &svg("red"));
    state.dispatch(refresh);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(drawn(&state, "personne"), svg("red"));
}

/// Scenario « Image corrigée avant la modification suivante »: a file still being written when the
/// focus came back is whole at the next change of the document, and the application keeps its
/// image once the design mode is left without saving.
#[test]
fn icon_corrected_before_the_next_change() {
    let (dir, mut state) = in_design_mode();
    write(dir.path(), "icons/personne.svg", "pas du svg");
    state.dispatch(Intent::RefreshImages);
    write(dir.path(), "icons/personne.svg", &svg("red"));
    state.prepare();
    unfold(design(&mut state), "Classe : Personne");
    rename(
        design(&mut state),
        "Attribut prenom : String",
        "Feature",
        "surnom",
    );
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(drawn(&state, "personne"), svg("red"));
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(Intent::Design(Box::new(Intent::Quit)));
    assert!(state.design().is_none());
    assert_eq!(drawn(&state, "personne"), svg("red"));
}

/// A directory whose persons have a photo, its path from the folder of `personnes.json`, which is
/// not that of `app.json`.
fn with_photos(photo: &str) -> TempDir {
    let mut persons: serde_json::Value =
        serde_json::from_str(&example("annuaire/personnes.json")).expect("JSON");
    persons[0]["photo"] = json!(photo);
    let dir = directory_edited(|app| {
        app["sources"][0]["file"] = json!("donnees/personnes.json");
        presentation_of(app, "Personne")["icon"] =
            json!({ "image": "photo", "default": "personne" });
    });
    let model = read(dir.path(), "annuaire.model.json");
    let mut model: serde_json::Value = serde_json::from_str(&model).expect("JSON");
    let classes = model["packages"][0]["classes"].as_array_mut();
    let person = (classes.expect("classes").iter_mut()).find(|class| class["name"] == "Personne");
    let attributes = person.expect("Personne")["attributes"].as_array_mut();
    (attributes.expect("attributes")).push(json!({ "name": "photo", "type": "String" }));
    write(dir.path(), "annuaire.model.json", &model.to_string());
    fs::create_dir_all(dir.path().join("donnees/photos")).expect("folders");
    write(dir.path(), "donnees/personnes.json", &persons.to_string());
    dir
}

/// An image in the data of any application: from the folder of the file of the source, the
/// persons without photo keeping the icon by default (scenario « Fichier absent »).
#[test]
fn photo_of_a_person() {
    let dir = with_photos("photos/dupont.svg");
    write(dir.path(), "donnees/photos/dupont.svg", &svg("red"));
    let mut state = open_dir(&dir);
    state.prepare();
    let tree = tree(&state);
    let images: Vec<IconImage> = (2..tree.row_count())
        .map(|row| tree.icon(row).expect("icon").icon.expect("an image"))
        .collect();
    assert_eq!(images.len(), 10);
    let (photos, icons): (Vec<_>, Vec<_>) =
        (images.into_iter()).partition(|image| matches!(image, IconImage::File(_)));
    assert_eq!(photos.len(), 1);
    assert_eq!(content(photos[0].clone()), svg("red"));
    assert!(
        icons
            .into_iter()
            .all(|icon| name(&state, icon) == "personne")
    );

    let missing = with_photos("photos/absent.svg");
    let mut state = open_dir(&missing);
    state.prepare();
    let icon = crate::tree::tests::tree(&state).icon(2).expect("icon");
    assert_eq!(name(&state, icon.icon.expect("an image")), "personne");
}
