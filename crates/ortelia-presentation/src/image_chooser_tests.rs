//! Tests of the dialog of images (specifications `image-chooser`, `form-view`, `file-chooser` and
//! `ui-texts`), with the chooser of icons of the application of design, in the window of design
//! of a copy of the directory.

mod library;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use ortelia_config::{CitedChooser, SetId};
use ortelia_model::validation::{Feature, Severity};

use crate::chooser::tests::store;

use crate::config_paths_tests::{
    At, add, apply, button, design, directory_with, field, file_edited, follow, no_problem, text,
    texts,
};
use crate::content_tests::revision;
use crate::design_config_tests::{PERSON, editor, select_under};
use crate::form::{FormCell, FormIntent};
use crate::model_editor_tests::{FORM, create_in, form_intent, problems, select};
use crate::test_support::{
    declared, directory_edited, file_names, form, open_dir, presentation_of, svg, widget_of,
};
use crate::tree::tests::{select_row, tree};
use crate::{
    AppState, FileMode, FileRequest, ImageChooserIntent as Act, ImageChooserRef, ImageTab, Intent,
};

const SECTION: &str = "Icône d'objet";
const DEFAULT: &str = "Icône par défaut";
const PERSON_ICON: &str = "Icône : personne";
const FILE: &str = "Fichier";

// --- Helpers ---

/// The folder of a copy of the directory, removed at the end of the test.
struct Folder(TempDir);

impl Folder {
    fn path(&self) -> PathBuf {
        self.0.path().join("annuaire")
    }
}

/// The value of the field `Icône par défaut`, in the copy of the form.
fn chosen(state: &mut AppState) -> String {
    text(design(state), At::Shown, DEFAULT)
}

/// A copy of the directory in design mode, changed by `edit` before, the section icon of
/// `Personne` selected.
fn section_with(edit: impl FnOnce(&Path)) -> (Folder, AppState) {
    let (dir, mut state) = directory_with(|app| edit(app));
    select_under(design(&mut state), PERSON, SECTION);
    (Folder(dir), state)
}

/// The same, with the files `files` more in the folder `icons`.
fn section(files: &[&str]) -> (Folder, AppState) {
    section_with(|dir| images(dir, "icons", files))
}

/// Writes an SVG of its own content under each name of `files` in `folder`.
pub(crate) fn images(dir: &Path, folder: &str, files: &[&str]) {
    fs::create_dir_all(dir.join(folder)).expect("a folder");
    for file in files {
        fs::write(
            dir.join(folder).join(file),
            svg(&format!("#{:06x}", file.len())),
        )
        .expect("file");
    }
}

/// `true` if the button `…` of the field `label` is active.
fn enabled(state: &mut AppState, at: At<'_>, label: &str) -> bool {
    button(design(state), at, label).is_some()
}

/// Opens the dialog of the field `label` of the form of the window of design.
pub(crate) fn open(state: &mut AppState, at: At<'_>, label: &str) {
    let intent = button(design(state), at, label).expect("an active button");
    state.dispatch(Intent::Design(Box::new(intent)));
    assert!(design(state).image_chooser().is_some(), "no dialog open");
}

fn is_open(state: &AppState) -> bool {
    let design = state.design().expect("design mode");
    design.image_chooser().is_some()
}

/// An intent of the dialog.
fn act(state: &mut AppState, intent: Act) {
    let intent = Intent::ImageChooser(intent);
    state.dispatch(Intent::Design(Box::new(intent)));
}

/// The dialog of images of the window of design.
fn dialog_of(state: &AppState) -> ImageChooserRef<'_> {
    let design = state.design().expect("design mode");
    design.image_chooser().expect("a dialog")
}

/// The names of the cells shown.
fn cells(state: &AppState) -> Vec<String> {
    let dialog = dialog_of(state);
    (0..dialog.len())
        .map(|index| dialog.cell(index).name.to_owned())
        .collect()
}

/// The place of the cell `name`.
fn place(state: &AppState, name: &str) -> usize {
    let cells = cells(state);
    let found = cells.iter().position(|cell| cell == name);
    found.unwrap_or_else(|| panic!("no cell {name} in {cells:?}"))
}

fn click(state: &mut AppState, name: &str) {
    let cell = place(state, name);
    act(state, Act::Click { cell });
}

/// Selects the cell `name`, then « Choisir ».
pub(crate) fn choose(state: &mut AppState, name: &str) {
    click(state, name);
    assert!(can_choose(state));
    act(state, Act::Choose);
    assert!(!is_open(state));
}

/// The names of the cells selected: one at most.
fn selected(state: &AppState) -> Vec<String> {
    let dialog = dialog_of(state);
    let selected: Vec<String> = (0..dialog.len())
        .map(|index| dialog.cell(index))
        .filter(|cell| cell.selected)
        .map(|cell| cell.name.to_owned())
        .collect();
    let (revealed, _) = dialog.revealed();
    assert_eq!(
        revealed.map(|i| dialog.cell(i).name.to_owned()),
        selected.first().cloned()
    );
    selected
}

fn can_choose(state: &AppState) -> bool {
    dialog_of(state).can_choose()
}

fn can_edit(state: &AppState) -> bool {
    dialog_of(state).can_edit()
}

fn failure(state: &AppState) -> Option<String> {
    dialog_of(state).failure()
}

/// The tooltip of the cell `name`, and whether it has an image.
fn described(state: &AppState, name: &str) -> (String, bool) {
    let index = place(state, name);
    let cell = dialog_of(state).cell(index);
    (cell.tooltip, cell.image.is_some())
}

fn modified(state: &AppState) -> bool {
    form(state.design().expect("design mode"), FORM).modified()
}

/// The icon `personne`, no longer cited, is the only thing reported: by a warning.
fn only_personne_unused(state: &mut AppState) {
    let found = problems(design(state));
    let [problem] = found.as_slice() else {
        panic!("{found:?}")
    };
    assert_eq!(problem.severity, Severity::Warning);
    let store = store(design(state));
    assert_eq!(store.identifier_of(problem.object), Some("personne"));
}

/// The identifiers and the files of the icons of the configuration edited.
fn icons(state: &mut AppState) -> Vec<(String, String)> {
    let names = texts(design(state), "Icon", "id");
    let files = texts(design(state), "Icon", "file");
    names.into_iter().zip(files).collect()
}

fn request(state: &AppState) -> FileRequest {
    let design = state.design().expect("design mode");
    design.file_request().expect("a file request").clone()
}

/// « Importer un fichier… », answered by the file `path`.
fn import(state: &mut AppState, path: Option<PathBuf>) {
    act(state, Act::Import);
    let id = request(state).id;
    state.dispatch(Intent::FileChosen { id, path });
    assert!(
        state
            .design()
            .expect("design mode")
            .file_request()
            .is_none()
    );
}

fn folder(dir: &Folder) -> Vec<String> {
    file_names(&dir.path().join("icons"))
}

// --- Opening ---

/// Scenarios « Icône par défaut » and « Boîte en français »: the current value is selected, the
/// rest of the window receives nothing.
#[test]
fn value_selected_at_the_opening() {
    let (_dir, mut state) = section(&[]);
    open(&mut state, At::Shown, DEFAULT);
    assert_eq!(cells(&state), ["annuaire", "personne"]);
    assert_eq!(selected(&state), ["personne"]);
    assert!(can_choose(&state));
    let dialog = dialog_of(&state);
    assert_eq!(dialog.title(), DEFAULT);
    let buttons = [
        dialog.import_text(),
        dialog.edit_text(),
        dialog.choose_text(),
        dialog.cancel_text(),
    ];
    assert_eq!(
        buttons,
        ["Importer un fichier…", "Modifier…", "Choisir", "Annuler"]
    );
    assert_eq!(dialog.empty_text(), None);

    // Another button, or a shortcut, does nothing meanwhile.
    assert!(design(&mut state).window_shortcuts(false).is_empty());
    let revision = revision(design(&mut state));
    form_intent(design(&mut state), FormIntent::Apply);
    assert_eq!(crate::content_tests::revision(design(&mut state)), revision);
}

/// Scenario « Boîte en anglais ».
#[test]
fn dialog_in_english() {
    let (_dir, mut state) = section(&[]);
    state.dispatch(Intent::Design(Box::new(Intent::SetLanguage(
        "en".to_owned(),
    ))));
    open(&mut state, At::Shown, "Default icon");
    let dialog = dialog_of(&state);
    let texts = [
        dialog.title(),
        dialog.import_text(),
        dialog.edit_text(),
        dialog.choose_text(),
        dialog.cancel_text(),
    ];
    let expected = [
        "Default icon",
        "Import a file…",
        "Edit…",
        "Choose",
        "Cancel",
    ];
    assert_eq!(texts, expected);
}

/// Scenarios « Champ sans valeur » and « Icône d'une règle » (`configuration-editor`): the field
/// of a row of a content.
#[test]
fn icon_of_a_new_row() {
    let (_dir, mut state) = section(&[]);
    add(design(&mut state), "decorations", 0, "Decoration");
    let at = At::Row("decorations", "Decoration", 0);
    open(&mut state, at, "Icône");
    assert_eq!(selected(&state), [""; 0]);
    assert!(!can_choose(&state) && !can_edit(&state));
    act(&mut state, Act::Choose);
    assert!(is_open(&state), "nothing to choose");
    choose(&mut state, "annuaire");
    let chosen = field(design(&mut state), at, "Icône", |form, cell| match cell {
        FormCell::Link(link) => form.link_text(link),
        other => panic!("{other:?}"),
    });
    assert_eq!(chosen, "annuaire");

    add(design(&mut state), "rules", 0, "IconRule");
    open(&mut state, At::Row("rules", "IconRule", 0), "Icône");
}

// --- Cells ---

/// Scenarios « Fichier non déclaré », « Autre fichier du dossier » and « Objet au fichier rangé
/// ailleurs »; the case and the accents do not count in the order.
#[test]
fn cells_of_the_folder_and_of_the_icons() {
    let (_dir, mut state) = section_with(|dir| {
        images(dir, "icons", &["essai.svg", "Éolienne.SVG"]);
        images(dir, "icons/vieux", &["ancien.svg"]);
        images(dir, "autres", &["station.svg"]);
        fs::write(dir.join("icons/notes.txt"), "x").expect("written");
        let app = dir.join("app.json");
        file_edited(
            &app,
            "\"icons\": [",
            "\"icons\": [
            { \"id\": \"station\", \"file\": \"autres/station.svg\" },",
        );
    });
    open(&mut state, At::Shown, DEFAULT);
    let expected = ["annuaire", "Éolienne", "essai", "personne", "station"];
    assert_eq!(cells(&state), expected);
    let file = |name| described(&state, name);
    assert_eq!(file("station"), ("autres/station.svg".to_owned(), true));
    assert_eq!(file("Éolienne"), ("icons/Éolienne.SVG".to_owned(), true));
}

/// Scenario « Fichier qui n'est pas un SVG » of the unreadable images: its cell stays, says why,
/// and cannot be chosen, even by a double click. Its file can be corrected.
#[test]
fn unreadable_image() {
    let (dir, mut state) = section_with(|dir| {
        fs::write(dir.join("icons/faux.svg"), "pas du svg").expect("written");
    });
    open(&mut state, At::Shown, DEFAULT);
    let (tooltip, drawn) = described(&state, "faux");
    assert!(!drawn);
    assert_eq!(
        tooltip,
        "icons/faux.svg\nle fichier n'est pas un SVG valide"
    );
    click(&mut state, "faux");
    assert_eq!(selected(&state), ["faux"]);
    assert!(!can_choose(&state) && can_edit(&state));
    let cell = place(&state, "faux");
    act(&mut state, Act::DoubleClick { cell });
    assert!(is_open(&state));

    fs::write(dir.path().join("icons/faux.svg"), svg("red")).expect("written");
    state.dispatch(Intent::RefreshImages);
    assert_eq!(selected(&state), ["faux"]);
    assert!(can_choose(&state));
}

/// Removes the icons of the directory of `dir`, whose files go to the folder `autres`; `Personne`
/// has the section icon `person`.
fn without_icons(dir: &Path, person: Option<Json>) {
    fs::rename(dir.join("icons"), dir.join("autres")).expect("renamed");
    let path = dir.join("app.json");
    let mut app: Json = serde_json::from_slice(&fs::read(&path).expect("read")).expect("JSON");
    app.as_object_mut().expect("object").remove("icons");
    for presentation in app["presentations"].as_array_mut().expect("presentations") {
        presentation.as_object_mut().expect("object").remove("icon");
    }
    if let Some(section) = person {
        presentation_of(&mut app, "Personne")["icon"] = section;
    }
    fs::write(path, app.to_string()).expect("written");
}

/// Scenarios « Application neuve », « Dossier créé » and « Dossier vide » (`ui-texts`).
#[test]
fn application_without_folder() {
    let (dir, mut state) = section_with(|dir| {
        without_icons(dir, Some(json!({ "image": "nom" })));
    });
    open(&mut state, At::Shown, DEFAULT);
    act(&mut state, Act::ShowTab(ImageTab::Folder));
    assert_eq!(cells(&state), [""; 0]);
    assert_eq!(
        dialog_of(&state).empty_text(),
        Some("Aucune image dans ce dossier.")
    );
    import(&mut state, Some(dir.path().join("autres/personne.svg")));
    assert_eq!(folder(&dir), ["personne.svg"]);
    assert_eq!(selected(&state), ["personne"]);
}

// --- Filter, selection ---

/// Scenarios « Filtre sur le nom » and « Sélection cachée »; the filter is empty at each opening.
#[test]
fn filter_on_the_names() {
    let (_dir, mut state) = section(&["essai.svg"]);
    open(&mut state, At::Shown, DEFAULT);
    act(&mut state, Act::Filter("PERS".to_owned()));
    assert_eq!(cells(&state), ["personne"]);
    assert_eq!(selected(&state), ["personne"]);
    act(&mut state, Act::Filter("ess".to_owned()));
    assert_eq!(cells(&state), ["essai"]);
    assert!(selected(&state).is_empty() && !can_choose(&state));
    act(&mut state, Act::Filter("zzz".to_owned()));
    let dialog = dialog_of(&state);
    assert!(dialog.is_empty());
    assert_eq!(dialog.empty_text(), None, "the folder has images");
    act(&mut state, Act::Cancel);
    open(&mut state, At::Shown, DEFAULT);
    let dialog = dialog_of(&state);
    assert_eq!((dialog.filter(), dialog.len()), ("", 3));
}

/// Scenarios « Double-clic » and « Autre icône déclarée ».
#[test]
fn declared_icon_chosen() {
    let (_dir, mut state) = section(&[]);
    let before = revision(design(&mut state));
    open(&mut state, At::Shown, DEFAULT);
    let cell = place(&state, "annuaire");
    act(&mut state, Act::DoubleClick { cell });
    assert!(!is_open(&state));
    assert!(modified(&state));
    assert_eq!(revision(design(&mut state)), before);
    assert_eq!(chosen(&mut state), "Icône : annuaire");
    apply(design(&mut state));
    only_personne_unused(&mut state);
    // The first person, in the main window.
    follow(&mut state);
    let icon = tree(&state).icon(2).and_then(|icon| icon.icon);
    let icon = declared(icon.expect("an image"));
    assert_eq!(state.icons()[icon.0].id, "annuaire");
}

/// Scenarios « Même icône » and « Annuler ».
#[test]
fn nothing_changed() {
    let (_dir, mut state) = section(&["essai.svg"]);
    open(&mut state, At::Shown, DEFAULT);
    choose(&mut state, "personne");
    assert!(!modified(&state));
    let before = revision(design(&mut state));
    open(&mut state, At::Shown, DEFAULT);
    click(&mut state, "essai");
    act(&mut state, Act::Cancel);
    assert!(!is_open(&state) && !modified(&state));
    assert_eq!(revision(design(&mut state)), before);
}

// --- Image declared ---

/// Scenarios « Fichier choisi puis appliqué », « Formulaire annulé », and the rest of what is
/// typed, kept.
#[test]
fn file_declared_by_its_choice() {
    let (_dir, mut state) = section(&["essai.svg"]);
    add(design(&mut state), "decorations", 0, "Decoration");
    open(&mut state, At::Shown, DEFAULT);
    choose(&mut state, "essai");
    let declared = ("essai".to_owned(), "icons/essai.svg".to_owned());
    assert_eq!(icons(&mut state).last(), Some(&declared));
    assert_eq!(chosen(&mut state), "Icône : essai");
    let decorations = At::Row("decorations", "Decoration", 0);
    assert!(enabled(&mut state, decorations, "Icône"), "the row is kept");
    form_intent(design(&mut state), FormIntent::Cancel);
    assert_eq!(chosen(&mut state), "Icône : personne");
    assert_eq!(icons(&mut state).last(), Some(&declared));
    let warned = problems(design(&mut state));
    assert_eq!(warned.len(), 1, "{warned:?}");

    // Declared now: chosen as any other.
    open(&mut state, At::Shown, DEFAULT);
    assert_eq!(cells(&state), ["annuaire", "essai", "personne"]);
    choose(&mut state, "essai");
    assert_eq!(icons(&mut state).len(), 3);
    apply(design(&mut state));
    only_personne_unused(&mut state);
    assert_eq!(state.icons().len(), 3, "the main window follows");
}

/// Scenarios « Identifiant déjà pris » and « Point dans le nom du fichier ».
#[test]
fn identifier_of_a_file() {
    let (_dir, mut state) = section_with(|dir| {
        images(dir, "icons", &["station.svg", "pompe.v2.svg"]);
        images(dir, "autres", &["station.svg"]);
        file_edited(
            &dir.join("app.json"),
            "\"icons\": [",
            "\"icons\": [
            { \"id\": \"station\", \"file\": \"autres/station.svg\" },",
        );
    });
    open(&mut state, At::Shown, DEFAULT);
    assert_eq!(
        cells(&state),
        ["annuaire", "personne", "pompe.v2", "station", "station"]
    );
    choose(&mut state, "pompe.v2");
    assert_eq!(icons(&mut state).last().expect("icon").0, "pompe-v2");
    open(&mut state, At::Shown, DEFAULT);
    // The files decide between equal names: `autres/…`, then `icons/…`.
    act(&mut state, Act::DoubleClick { cell: 4 });
    let declared = ("station-2".to_owned(), "icons/station.svg".to_owned());
    assert_eq!(icons(&mut state).last(), Some(&declared));
}

/// Scenario « Fichier d'une icône »: an attribute gets the path, and nothing is declared. The
/// current value is found by its file, and an empty one has no cell.
#[test]
fn path_chosen_for_a_text() {
    let (_dir, mut state) = section(&["essai.svg"]);
    select(design(&mut state), PERSON_ICON);
    open(&mut state, At::Shown, FILE);
    assert_eq!(selected(&state), ["personne"]);
    choose(&mut state, "essai");
    assert_eq!(text(design(&mut state), At::Shown, FILE), "icons/essai.svg");
    assert!(modified(&state));
    assert_eq!(icons(&mut state).len(), 2);
    open(&mut state, At::Shown, FILE);
    assert_eq!(selected(&state), ["essai"], "the value of the copy");
}

// --- Import ---

/// Scenarios « Première image », « Image importée », « Annuler après un import » and « Image
/// suivante »: the document does not change.
#[test]
fn image_imported() {
    let (dir, mut state) = section(&[]);
    let other = tempfile::tempdir().expect("a folder");
    images(other.path(), "Images", &["station.svg"]);
    let before = revision(design(&mut state));
    open(&mut state, At::Shown, DEFAULT);
    act(&mut state, Act::Filter("pers".to_owned()));
    act(&mut state, Act::Import);
    let asked = request(&state);
    assert_eq!((asked.mode, asked.folder), (FileMode::Open, dir.path()));
    assert_eq!(
        (asked.filter_name.as_str(), asked.extensions),
        ("Images SVG", vec!["svg".to_owned()])
    );
    assert_eq!(asked.file_name, None);
    // Nothing while the file is asked.
    act(&mut state, Act::Cancel);
    assert!(is_open(&state));

    let path = other.path().join("Images/station.svg");
    state.dispatch(Intent::FileChosen {
        id: asked.id,
        path: Some(path.clone()),
    });
    assert_eq!(
        folder(&dir),
        ["annuaire.svg", "personne.svg", "station.svg"]
    );
    let copy = fs::read(dir.path().join("icons/station.svg")).expect("read");
    assert_eq!(copy, fs::read(path).expect("read"));
    assert_eq!(cells(&state), ["annuaire", "personne", "station"]);
    assert_eq!(selected(&state), ["station"]);
    assert_eq!(failure(&state), None);

    act(&mut state, Act::Import);
    assert_eq!(request(&state).folder, other.path().join("Images"));
    let id = request(&state).id;
    state.dispatch(Intent::FileChosen { id, path: None });
    assert_eq!(selected(&state), ["station"], "nothing changed");
    act(&mut state, Act::Cancel);
    assert_eq!(revision(design(&mut state)), before);
    assert!(!modified(&state));
    assert!(dir.path().join("icons/station.svg").exists());
}

/// Scenarios « Nom pris par une autre image » and « Image déjà là ».
#[test]
fn imported_name_already_taken() {
    let (dir, mut state) = section(&[]);
    let other = tempfile::tempdir().expect("a folder");
    let person = dir.path().join("icons/personne.svg");
    let same = other.path().join("copie/personne.svg");
    fs::create_dir(other.path().join("copie")).expect("a folder");
    fs::copy(&person, &same).expect("copied");
    open(&mut state, At::Shown, DEFAULT);
    click(&mut state, "annuaire");
    import(&mut state, Some(same));
    assert_eq!(folder(&dir), ["annuaire.svg", "personne.svg"]);
    assert_eq!(selected(&state), ["personne"]);
    images(other.path(), "autre", &["personne.svg"]);
    import(&mut state, Some(other.path().join("autre/personne.svg")));
    assert_eq!(
        folder(&dir),
        ["annuaire.svg", "personne-2.svg", "personne.svg"]
    );
    assert_eq!(selected(&state), ["personne-2"]);
}

/// Scenario « Fichier qui n'est pas un SVG » of the import: the dialog says it until the next
/// action.
#[test]
fn import_refused() {
    let (dir, mut state) = section(&[]);
    let photo = dir.path().join("photo.svg");
    fs::write(&photo, "pas du svg").expect("written");
    open(&mut state, At::Shown, DEFAULT);
    import(&mut state, Some(photo));
    let refused = "Import de photo.svg impossible : le fichier n'est pas un SVG valide.";
    assert_eq!(failure(&state).as_deref(), Some(refused));
    assert_eq!(folder(&dir), ["annuaire.svg", "personne.svg"]);
    assert_eq!(selected(&state), ["personne"]);
    click(&mut state, "annuaire");
    assert_eq!(failure(&state), None);
}

/// An icon whose file was missing is corrected by its import, in both windows.
#[test]
fn missing_icon_imported() {
    let (dir, mut state) = section(&[]);
    let person = dir.path().join("icons/personne.svg");
    let aside = dir.path().join("personne.svg");
    fs::rename(&person, &aside).expect("moved");
    state.dispatch(Intent::RefreshImages);
    assert!(state.preview_stale().is_some());
    open(&mut state, At::Shown, DEFAULT);
    assert!(!can_choose(&state) && !can_edit(&state), "no file");
    import(&mut state, Some(aside));
    assert!(can_choose(&state));
    act(&mut state, Act::Cancel);
    assert_eq!(state.preview_stale(), None);
    no_problem(design(&mut state));
}

// --- Another program ---

/// Scenarios « Demande d'ouverture » and « Lancement impossible ».
#[test]
fn image_opened_in_another_program() {
    let (dir, mut state) = section(&[]);
    assert!(design(&mut state).open_request().is_none());
    open(&mut state, At::Shown, DEFAULT);
    assert!(can_edit(&state));
    act(&mut state, Act::Edit);
    let request = design(&mut state).open_request().expect("asked").clone();
    assert_eq!(request.path, dir.path().join("icons/personne.svg"));
    assert!(is_open(&state));
    // Told to the main window, which hands it over.
    let failed = |id| Intent::OpenFailed {
        id,
        error: io::Error::from(io::ErrorKind::NotFound).into(),
    };
    state.dispatch(failed(request.id + 1));
    assert_eq!(failure(&state), None, "another request");
    state.dispatch(failed(request.id));
    let shown = failure(&state).expect("a message");
    assert!(
        shown.starts_with("Ouverture de personne.svg impossible : "),
        "{shown}"
    );
    state.dispatch(failed(request.id));
    assert!(failure(&state).is_some(), "told once");
    act(&mut state, Act::Edit);
    assert_eq!(failure(&state), None);
    let next = design(&mut state).open_request().expect("asked").id;
    assert!(next > request.id);
}

/// Scenario « Fichier qui n'est pas une image »: a script that the document designates is not
/// opened.
#[test]
fn only_an_image_is_opened() {
    let dir = with_photos(|_| ());
    let data = dir.path().join("donnees/personnes.json");
    let mut persons: Json = serde_json::from_slice(&fs::read(&data).expect("read")).expect("JSON");
    persons[0]["photo"] = json!("photos/setup.bat");
    fs::write(&data, persons.to_string()).expect("written");
    fs::write(dir.path().join("donnees/photos/setup.bat"), "exit").expect("written");
    let mut state = open_at(&dir, 1);
    let person = At::Row("personnes", "Personne", 0);
    let intent = button(&state, person, PHOTO).expect("an active button");
    state.dispatch(intent);
    let dialog = state.image_chooser().expect("a dialog");
    let selected = (0..dialog.len()).find(|&cell| dialog.cell(cell).selected);
    assert!(selected.is_some(), "the cell of the script");
    assert!(!dialog.can_edit() && !dialog.can_choose());
    state.dispatch(Intent::ImageChooser(Act::Edit));
    assert!(state.open_request().is_none());
}

/// Scenario « Image ajoutée par un autre programme »: the filter and the selection stay, unless
/// the file selected is gone.
#[test]
fn folder_read_again() {
    let (dir, mut state) = section(&["essai.svg"]);
    open(&mut state, At::Shown, DEFAULT);
    images(&dir.path(), "icons", &["vanne.svg"]);
    assert_eq!(cells(&state).len(), 3);
    state.dispatch(Intent::Design(Box::new(Intent::RefreshImages)));
    assert_eq!(cells(&state), ["annuaire", "essai", "personne", "vanne"]);
    assert_eq!(selected(&state), ["personne"]);
    act(&mut state, Act::Filter("ess".to_owned()));
    click(&mut state, "essai");
    state.dispatch(Intent::RefreshImages);
    assert_eq!(
        (cells(&state), selected(&state)),
        (vec!["essai".to_owned()], vec!["essai".to_owned()])
    );
    fs::remove_file(dir.path().join("icons/essai.svg")).expect("removed");
    state.dispatch(Intent::RefreshImages);
    assert!(cells(&state).is_empty());
    act(&mut state, Act::Filter(String::new()));
    assert!(selected(&state).is_empty());
}

// --- The application of design ---

/// Every property that designates an icon has the button, and the file of an icon (design
/// D312).
#[test]
fn every_icon_can_be_chosen() {
    let (_dir, state) = editor();
    let context = &state.app.as_ref().expect("app").context;
    let (app, model) = (context.app(), context.document().model());
    let icon = model.class_id("Icon").expect("Icon");
    let mut missing = Vec::new();
    let mut count = 0;
    for class in model.classes().iter().filter(|c| !c.is_abstract()) {
        let links = (class.references().iter())
            .filter(|r| !r.is_containment() && r.target() == icon)
            .map(|r| (Feature::Reference(r.id()), r.name()));
        let file = (class.attributes().iter())
            .filter(|a| class.id() == icon && a.name() == "file")
            .map(|a| (Feature::Attribute(a.id()), a.name()));
        for (feature, name) in links.chain(file) {
            count += 1;
            let described = app.feature_of(model, SetId::DEFAULT, class.id(), feature);
            let chooser = described.and_then(|described| described.chooser);
            if !matches!(chooser, Some(CitedChooser::Image(_))) {
                missing.push(format!("{}.{name}", class.name()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(count, 5);
}

/// Scenario « Icônes de l'annuaire refaites sans JSON » (`configuration-editor`): saved, then
/// opened again.
#[test]
fn icons_of_the_directory_made_again() {
    let (dir, mut state) = directory_with(|dir| without_icons(dir, None));
    let dir = Folder(dir);
    create_in(design(&mut state), PERSON, "nouvelle-section-icone");
    open(&mut state, At::Shown, DEFAULT);
    act(&mut state, Act::ShowTab(ImageTab::Folder));
    import(&mut state, Some(dir.path().join("autres/personne.svg")));
    act(&mut state, Act::Choose);
    apply(design(&mut state));
    no_problem(design(&mut state));
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    assert_eq!(folder(&dir), ["personne.svg"]);

    let mut state = AppState::open(&dir.path().join("app.json"));
    state.prepare();
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    let icons: Vec<&str> = state.icons().iter().map(|icon| icon.id.as_str()).collect();
    assert_eq!(icons, ["personne"]);
    let persons = tree(&state).row_count();
    assert_eq!(persons, 12);
    for row in 0..persons {
        let icon = tree(&state).icon(row).and_then(|icon| icon.icon);
        assert_eq!(icon.is_some(), row >= 2, "{row}");
    }
}

// --- Another application ---

/// A directory whose persons have a photo, chosen among the images of the folder `photos` next
/// to `donnees/personnes.json`, and a friend; its form shows any object, and the persons of the
/// directory in rows. `edit` changes its `app.json` further.
fn with_photos(edit: impl FnOnce(&mut Json)) -> TempDir {
    let dir = directory_edited(|app| {
        app["sources"][0]["file"] = json!("donnees/personnes.json");
        app["choosers"] = json!([ { "_type_": "ImageChooser", "id": "photo",
            "target": "/annuaire/personnes", "class": "Personne", "file": "photo",
            "folder": "photos" } ]);
        let widget = widget_of(app, "proprietes").as_object_mut();
        widget.expect("widget").remove("class");
        let person = presentation_of(app, "Personne");
        person["features"] = json!([ { "path": "photo", "chooser": "photo" },
            { "path": "ami", "chooser": "photo" } ]);
        person["form"] = json!({ "elements": [ { "_type_": "Field", "path": "nom" },
            { "_type_": "Field", "path": "photo" }, { "_type_": "Field", "path": "ami" } ] });
        let directory = presentation_of(app, "Annuaire");
        directory["features"] = json!([ { "path": "logo", "chooser": "photo" },
            { "path": "chef", "chooser": "photo" } ]);
        directory["form"] = json!({ "elements": [ { "_type_": "Field", "path": "logo" }, { "_type_": "Field", "path": "chef" },
            { "_type_": "Field", "path": "personnes" } ] });
        edit(app);
    });
    let path = dir.path().join("annuaire.model.json");
    let mut model: Json = serde_json::from_slice(&fs::read(&path).expect("read")).expect("JSON");
    let class = |model: &mut Json, name: &str, attribute: Json, reference: Json| {
        let classes = model["packages"][0]["classes"].as_array_mut();
        let class = classes
            .expect("classes")
            .iter_mut()
            .find(|c| c["name"] == name);
        let class = class.expect(name).as_object_mut().expect("object");
        for (key, added) in [("attributes", attribute), ("references", reference)] {
            let list = class.entry(key).or_insert(json!([]));
            list.as_array_mut().expect("a list").push(added);
        }
        if name == "Personne" {
            class["attributes"][0]["identifier"] = json!(true);
        }
    };
    let link = |name: &str| json!({ "name": name, "type": "Personne", "containment": false });
    class(
        &mut model,
        "Personne",
        json!({ "name": "photo", "type": "String" }),
        link("ami"),
    );
    class(
        &mut model,
        "Annuaire",
        json!({ "name": "logo", "type": "String" }),
        link("chef"),
    );
    fs::write(path, model.to_string()).expect("written");
    let data = dir.path().join("donnees");
    images(&data, "photos", &["dupont.svg"]);
    fs::rename(
        dir.path().join("personnes.json"),
        data.join("personnes.json"),
    )
    .expect("moved");
    dir
}

const PHOTO: &str = "#Personne.photo#";
const FRIEND: &str = "#Personne.ami#";
const LOGO: &str = "#Annuaire.logo#";
const CHIEF: &str = "#Annuaire.chef#";

/// The application of `dir`, the row `row` of its tree selected.
fn open_at(dir: &TempDir, row: usize) -> AppState {
    let mut state = open_dir(dir);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    select_row(&mut state, row);
    state
}

/// Scenario « Dossier de la source »: the images of the folder of the data, not of the
/// application; a person without photo has no cell.
#[test]
fn folder_of_the_source() {
    let dir = with_photos(|_| ());
    let mut state = open_at(&dir, 1);
    let person = |n| At::Row("personnes", "Personne", n);
    let intent = button(&state, person(0), PHOTO).expect("an active button");
    state.dispatch(intent);
    let dialog = state.image_chooser().expect("a dialog");
    assert_eq!(dialog.len(), 1);
    let cell = dialog.cell(0);
    assert_eq!(
        (cell.name, cell.tooltip.as_str()),
        ("dupont", "photos/dupont.svg")
    );
    state.dispatch(Intent::ImageChooser(Act::DoubleClick { cell: 0 }));
    assert_eq!(text(&state, person(0), PHOTO), "photos/dupont.svg");
    form_intent(&mut state, FormIntent::Apply);

    // Its photo is now that of an object: another person can designate it.
    let intent = button(&state, person(1), FRIEND).expect("an active button");
    state.dispatch(intent);
    let dialog = state.image_chooser().expect("a dialog");
    assert_eq!((dialog.len(), dialog.cell(0).name), (1, "Dupont"));
}

/// Scenario « Images sans emplacement »: the source that holds the list has no file.
#[test]
fn list_without_folder() {
    let dir = with_photos(|_| ());
    assert!(button(&open_at(&dir, 1), At::Shown, LOGO).is_some());
    let dir = with_photos(|app| {
        app["sources"][0]
            .as_object_mut()
            .expect("source")
            .remove("file");
    });
    assert!(button(&open_at(&dir, 1), At::Shown, LOGO).is_none());
}

/// The button of a reference is disabled once the form edits the list that would receive the
/// object declared; that of a text only needs the images.
#[test]
fn list_edited_by_the_form() {
    let dir = with_photos(|_| ());
    let mut state = open_at(&dir, 1);
    let at = At::Row("personnes", "Personne", 0);
    assert!(button(&state, at, FRIEND).is_some());
    let typed = field(&state, at, PHOTO, |form, cell| match cell {
        FormCell::Widget(widget) => form.type_intent(widget, "x.svg".to_owned()),
        other => panic!("{other:?}"),
    });
    state.dispatch(typed);
    assert!(button(&state, at, FRIEND).is_none());
    assert!(button(&state, at, PHOTO).is_some());
    form_intent(&mut state, FormIntent::Apply);
    assert!(button(&state, at, FRIEND).is_some());
}

/// A list in a source in read-only mode receives no object, but its images can still be read.
#[test]
fn list_in_read_only_mode() {
    let dir = with_photos(|app| app["sources"][0]["readOnly"] = json!(true));
    let state = open_at(&dir, 1);
    assert!(button(&state, At::Shown, LOGO).is_some());
    assert!(
        button(&state, At::Shown, CHIEF).is_none(),
        "no person to declare"
    );
    assert!(button(&state, At::Row("personnes", "Personne", 0), FRIEND).is_none());
}
