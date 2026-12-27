//! The applications that the tests open (feature `test-support`): the model editor built into
//! Ortelia, written on the disk next to a copy of the model of the directory, the test
//! editor, the same with the actions of a source (new, open, save as) that the built-in one
//! does not have, and the copies of the two applications whose configuration the tests edit.
//!
//! A test writes them in a temporary folder `dir`, in the places of the former example:
//! `dir/model-editor/` (its `app.json`, `editor.model.json`, `base-types.json`, its icons, and a
//! copy of the metamodel) and `dir/annuaire/annuaire.model.json`, the model it edits. Their
//! `app.json` is that of the application of design, whose source `modele` reads
//! `../annuaire/annuaire.model.json`: a test may change it as it changed the former example.

use std::fs;
use std::path::{Path, PathBuf};

use crate::builtin;
use crate::library::{self, Background, Color};

/// The folder `examples/` of the repository.
pub fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// An SVG file: a square of the color `color`, so that two colors are two images.
pub fn svg(color: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="{color}" d="M0 0h16v16H0z"/></svg>"#
    )
}

/// The SVG of the icon `id` of the library, in the colour of code `code` on `background`.
pub fn library_svg(id: &str, code: &str, background: Background) -> String {
    let library = library::icons();
    let mut icons = library.themes.iter().flat_map(|theme| &theme.icons);
    let icon = icons.find(|icon| icon.id == id).expect("an icon");
    library.svg(icon, Color::parse(code).expect("a colour"), background)
}

/// The metamodel of Ortelia in the repository, a model file that a test may open as data.
pub fn metamodel_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../ortelia-model/builtin/metamodel.model.json")
}

/// The text of the file `name` of the application of design (`app.json`, `editor.model.json`…).
pub fn design_text(name: &str) -> String {
    builtin::read_to_string(&builtin::design_app().with_file_name(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The text of `name` with `from` replaced by `to`, once; panics if `from` is not there once: a
/// change of the application of design that the tests do not follow.
fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replacen(from, to, 1)
}

/// The `app.json` of the model editor written by [`copy_model_editor`]: that of the application
/// of design, its source `modele` read from `../annuaire/annuaire.model.json`, without its source
/// `application` nor what cites it: it edits a model alone.
pub fn model_editor_app() -> String {
    let mut text = design_text("app.json");
    for left_out in [
        "    {\n      \"_type_\": \"File\",\n      \"id\": \"application\",\n      \
         \"format\": \"json\",\n      \"label\": \"source-application\",\n      \
         \"target\": \"/application\"\n    },\n",
        ",\n      { \"_type_\": \"ReloadSource\", \"id\": \"recharger-configuration\", \
         \"label\": \"action-recharger-configuration\",\n        \"source\": \"application\" }",
        "          { \"_type_\": \"Item\", \"action\": \"recharger-configuration\" },\n",
        ",\n      { \"_type_\": \"TextLabel\", \"key\": \"source-application\", \"texts\": [\n          \
         { \"lang\": \"fr\", \"text\": \"Configuration\" },\n          \
         { \"lang\": \"en\", \"text\": \"Configuration\" } ] }",
        ",\n      { \"_type_\": \"TextLabel\", \"key\": \"action-recharger-configuration\", \"texts\": [\n          \
         { \"lang\": \"fr\", \"text\": \"Recharger la configuration\" },\n          \
         { \"lang\": \"en\", \"text\": \"Reload the configuration\" } ] }",
    ] {
        text = replaced(&text, left_out, "");
    }
    replaced(
        &text,
        "      \"format\": \"json\",\n      \"label\": \"source-modele\",",
        "      \"format\": \"json\",\n      \"file\": \"../annuaire/annuaire.model.json\",\n      \
         \"label\": \"source-modele\",",
    )
}

/// The `app.json` of the test editor: that of [`model_editor_app`], with the actions of its
/// source `modele` New model (Ctrl+N), Open a model… (Ctrl+O) and Save as… (Ctrl+Shift+S) in its
/// menu « Fichier », and their labels.
pub fn test_editor_app() -> String {
    let mut text = model_editor_app();
    let reload = "      { \"_type_\": \"TextLabel\", \"key\": \"action-recharger-modele\",";
    let added: String = [
        ("nouveau-modele", "Nouveau modèle", "New model"),
        ("ouvrir-modele", "Ouvrir un modèle…", "Open a model…"),
        ("enregistrer-sous", "Enregistrer sous…", "Save as…"),
    ]
    .iter()
    .map(|(key, fr, en)| {
        format!(
            "      {{ \"_type_\": \"TextLabel\", \"key\": \"action-{key}\", \"texts\": [\n          \
             {{ \"lang\": \"fr\", \"text\": \"{fr}\" }},\n          \
             {{ \"lang\": \"en\", \"text\": \"{en}\" }} ] }},\n"
        )
    })
    .collect();
    text = replaced(&text, reload, &format!("{added}{reload}"));
    text = replaced(
        &text,
        "      { \"_type_\": \"ReloadSource\", \"id\": \"recharger-modele\",",
        "      { \"_type_\": \"NewSource\", \"id\": \"nouveau-modele\", \"label\": \"action-nouveau-modele\",\n        \
         \"shortcut\": \"Ctrl+N\", \"source\": \"modele\" },\n      \
         { \"_type_\": \"OpenSource\", \"id\": \"ouvrir-modele\", \"label\": \"action-ouvrir-modele\",\n        \
         \"shortcut\": \"Ctrl+O\", \"source\": \"modele\" },\n      \
         { \"_type_\": \"ReloadSource\", \"id\": \"recharger-modele\",",
    );
    text = replaced(
        &text,
        "      { \"_type_\": \"SaveAll\", \"id\": \"enregistrer\", \"shortcut\": \"Ctrl+S\" },",
        "      { \"_type_\": \"SaveAll\", \"id\": \"enregistrer\", \"shortcut\": \"Ctrl+S\" },\n      \
         { \"_type_\": \"SaveSourceAs\", \"id\": \"enregistrer-sous\", \"label\": \"action-enregistrer-sous\",\n        \
         \"shortcut\": \"Ctrl+Shift+S\", \"source\": \"modele\" },",
    );
    text = replaced(
        &text,
        "          { \"_type_\": \"Item\", \"action\": \"recharger-modele\" },",
        "          { \"_type_\": \"Item\", \"action\": \"nouveau-modele\" },\n          \
         { \"_type_\": \"Item\", \"action\": \"ouvrir-modele\" },\n          \
         { \"_type_\": \"Item\", \"action\": \"recharger-modele\" },",
    );
    replaced(
        &text,
        "          { \"_type_\": \"Item\", \"action\": \"enregistrer\" },",
        "          { \"_type_\": \"Item\", \"action\": \"enregistrer\" },\n          \
         { \"_type_\": \"Item\", \"action\": \"enregistrer-sous\" },",
    )
}

/// Writes in `dir` the model editor (see the module) and the model of the directory it edits.
/// Returns its `app.json`. Panics on an error, as a test does.
pub fn copy_model_editor(dir: &Path) -> PathBuf {
    write_editor(dir, &model_editor_app())
}

/// Writes in `dir` the test editor, as [`copy_model_editor`] writes the model editor. Returns
/// its `app.json`.
pub fn copy_test_editor(dir: &Path) -> PathBuf {
    write_editor(dir, &test_editor_app())
}

/// Writes the files of the application of design in `folder`, created if needed.
fn write_design_files(folder: &Path) {
    fs::create_dir_all(folder.join("icons")).expect("create the folder");
    for (name, bytes) in builtin::design_files() {
        fs::write(folder.join(name), bytes).expect("write");
    }
}

fn write_editor(dir: &Path, app: &str) -> PathBuf {
    let folder = dir.join("model-editor");
    write_design_files(&folder);
    fs::copy(metamodel_file(), folder.join("metamodel.model.json")).expect("copy");
    fs::create_dir_all(dir.join("annuaire")).expect("create the folder");
    fs::copy(
        examples().join("annuaire/annuaire.model.json"),
        dir.join("annuaire/annuaire.model.json"),
    )
    .expect("copy");
    let path = folder.join("app.json");
    fs::write(&path, app).expect("write");
    path
}

/// Writes in `dir/design` the files of the application of design, to edit its own configuration.
/// Returns its `app.json`. Panics on an error, as a test does.
pub fn copy_design(dir: &Path) -> PathBuf {
    let folder = dir.join("design");
    write_design_files(&folder);
    folder.join("app.json")
}

/// Writes in `dir/annuaire` a copy of the directory: its `app.json`, its model, its persons and
/// its icons. Returns its `app.json`.
pub fn copy_directory(dir: &Path) -> PathBuf {
    let directory = examples().join("annuaire");
    let target = dir.join("annuaire");
    fs::create_dir_all(&target).expect("create the folder");
    for name in ["app.json", "annuaire.model.json", "personnes.json"] {
        fs::copy(directory.join(name), target.join(name)).expect("copy");
    }
    crate::copy_files(&directory.join("icons"), &target.join("icons"));
    target.join("app.json")
}
