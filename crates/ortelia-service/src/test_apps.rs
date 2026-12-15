//! The applications that the tests open (feature `test-support`): the model editor built into
//! Ortelia, written on the disk next to a copy of the model of the directory, and the test
//! editor, the same with the actions of a source (new, open, save as) that the built-in one
//! does not have.
//!
//! A test writes them in a temporary folder `dir`, in the places of the former example:
//! `dir/model-editor/` (its `app.json`, `editor.model.json`, `base-types.json`, its icons, and a
//! copy of the metamodel) and `dir/annuaire/annuaire.model.json`, the model it edits. Their
//! `app.json` is that of the application of design, whose source `modele` reads
//! `../annuaire/annuaire.model.json`: a test may change it as it changed the former example.

use std::fs;
use std::path::{Path, PathBuf};

use crate::builtin;

/// The folder `examples/` of the repository.
pub fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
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
/// of design, its source `modele` read from `../annuaire/annuaire.model.json`.
pub fn model_editor_app() -> String {
    replaced(
        &design_text("app.json"),
        "      \"format\": \"json\",\n      \"label\": \"source.modele\",",
        "      \"format\": \"json\",\n      \"file\": \"../annuaire/annuaire.model.json\",\n      \
         \"label\": \"source.modele\",",
    )
}

/// The `app.json` of the test editor: that of [`model_editor_app`], with the actions of its
/// source `modele` New model (Ctrl+N), Open a model… (Ctrl+O) and Save as… (Ctrl+Shift+S) in its
/// menu « Fichier », and their labels.
pub fn test_editor_app() -> String {
    let mut text = model_editor_app();
    for (lang_reload, labels) in [
        (
            "        { \"key\": \"action.recharger-modele\", \"text\": \"Recharger le modèle\" }",
            [
                ("nouveau-modele", "Nouveau modèle"),
                ("ouvrir-modele", "Ouvrir un modèle…"),
                ("enregistrer-sous", "Enregistrer sous…"),
            ],
        ),
        (
            "        { \"key\": \"action.recharger-modele\", \"text\": \"Reload the model\" }",
            [
                ("nouveau-modele", "New model"),
                ("ouvrir-modele", "Open a model…"),
                ("enregistrer-sous", "Save as…"),
            ],
        ),
    ] {
        let added: String = labels
            .iter()
            .map(|(key, label)| {
                format!(",\n        {{ \"key\": \"action.{key}\", \"text\": \"{label}\" }}")
            })
            .collect();
        text = replaced(&text, lang_reload, &format!("{lang_reload}{added}"));
    }
    text = replaced(
        &text,
        "    { \"_type_\": \"ReloadSource\",",
        "    { \"_type_\": \"NewSource\", \"id\": \"nouveau-modele\", \"label\": \"action.nouveau-modele\",\n      \
         \"shortcut\": \"Ctrl+N\", \"source\": \"modele\" },\n    \
         { \"_type_\": \"OpenSource\", \"id\": \"ouvrir-modele\", \"label\": \"action.ouvrir-modele\",\n      \
         \"shortcut\": \"Ctrl+O\", \"source\": \"modele\" },\n    \
         { \"_type_\": \"ReloadSource\",",
    );
    text = replaced(
        &text,
        "    { \"_type_\": \"SaveAll\", \"id\": \"enregistrer\", \"shortcut\": \"Ctrl+S\" },",
        "    { \"_type_\": \"SaveAll\", \"id\": \"enregistrer\", \"shortcut\": \"Ctrl+S\" },\n    \
         { \"_type_\": \"SaveSourceAs\", \"id\": \"enregistrer-sous\", \"label\": \"action.enregistrer-sous\",\n      \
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

fn write_editor(dir: &Path, app: &str) -> PathBuf {
    let folder = dir.join("model-editor");
    fs::create_dir_all(folder.join("icons")).expect("create the folder");
    for (name, bytes) in builtin::design_files() {
        if *name != "app.json" {
            fs::write(folder.join(name), bytes).expect("write");
        }
    }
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
