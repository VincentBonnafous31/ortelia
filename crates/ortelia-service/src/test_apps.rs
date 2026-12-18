//! The applications that the tests open (feature `test-support`): the model editor built into
//! Ortelia, written on the disk next to a copy of the model of the directory, the test
//! editor, the same with the actions of a source (new, open, save as) that the built-in one
//! does not have, and the configuration editor, which edits an `app.json` beside its model
//! ([`copy_config_editor`]).
//!
//! A test writes them in a temporary folder `dir`, in the places of the former example:
//! `dir/model-editor/` (its `app.json`, `editor.model.json`, `base-types.json`, its icons, and a
//! copy of the metamodel) and `dir/annuaire/annuaire.model.json`, the model it edits. Their
//! `app.json` is that of the application of design, whose source `modele` reads
//! `../annuaire/annuaire.model.json`: a test may change it as it changed the former example.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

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
    let reload = "    { \"_type_\": \"TextLabel\", \"key\": \"action-recharger-modele\",";
    let added: String = [
        ("nouveau-modele", "Nouveau modèle", "New model"),
        ("ouvrir-modele", "Ouvrir un modèle…", "Open a model…"),
        ("enregistrer-sous", "Enregistrer sous…", "Save as…"),
    ]
    .iter()
    .map(|(key, fr, en)| {
        format!(
            "    {{ \"_type_\": \"TextLabel\", \"key\": \"action-{key}\", \"texts\": [\n        \
             {{ \"lang\": \"fr\", \"text\": \"{fr}\" }},\n        \
             {{ \"lang\": \"en\", \"text\": \"{en}\" }} ] }},\n"
        )
    })
    .collect();
    text = replaced(&text, reload, &format!("{added}{reload}"));
    text = replaced(
        &text,
        "    { \"_type_\": \"ReloadSource\",",
        "    { \"_type_\": \"NewSource\", \"id\": \"nouveau-modele\", \"label\": \"action-nouveau-modele\",\n      \
         \"shortcut\": \"Ctrl+N\", \"source\": \"modele\" },\n    \
         { \"_type_\": \"OpenSource\", \"id\": \"ouvrir-modele\", \"label\": \"action-ouvrir-modele\",\n      \
         \"shortcut\": \"Ctrl+O\", \"source\": \"modele\" },\n    \
         { \"_type_\": \"ReloadSource\",",
    );
    text = replaced(
        &text,
        "    { \"_type_\": \"SaveAll\", \"id\": \"enregistrer\", \"shortcut\": \"Ctrl+S\" },",
        "    { \"_type_\": \"SaveAll\", \"id\": \"enregistrer\", \"shortcut\": \"Ctrl+S\" },\n    \
         { \"_type_\": \"SaveSourceAs\", \"id\": \"enregistrer-sous\", \"label\": \"action-enregistrer-sous\",\n      \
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

/// The folder of the files of the configuration editor that the model editor does not have.
fn config_editor_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test-apps/config-editor")
}

/// The `app.json` of the configuration editor, on the configuration `app` and its model
/// `model`, paths relative to the folder of the editor: that of the model editor, whose root is
/// `ConfigWorkspace`, with the source, the labels and the presentations of
/// `config.app.json`. Built rather than written whole: it follows the model editor.
fn config_editor_app(app: &str, model: &str) -> String {
    let parse = |text: &str| serde_json::from_str::<Value>(text).expect("JSON");
    let mut editor = parse(&design_text("app.json"));
    let added = fs::read_to_string(config_editor_folder().join("config.app.json")).expect("read");
    let added = parse(&added);
    editor["model"] = json!({ "file": "config.model.json", "root": "ConfigWorkspace" });
    for list in ["sources", "labels", "presentations"] {
        let added = added[list].as_array().expect(list);
        (editor[list].as_array_mut().expect(list)).extend(added.iter().cloned());
    }
    // A path of a condition is only chosen in a dialog in the model editor; the dialog starts from
    // the class of a constraint, which a condition of the configuration does not have: here, the
    // path can also be typed.
    let presentations = editor["presentations"].as_array_mut();
    for presentation in presentations.expect("presentations") {
        // Not `presentation["features"]`, which would add the key to a presentation without it.
        let features = presentation.get_mut("features");
        for feature in features.and_then(Value::as_array_mut).into_iter().flatten() {
            let feature = feature.as_object_mut().expect("a descriptor");
            if feature.contains_key("chooser") {
                feature.remove("editable");
            }
        }
    }
    for source in editor["sources"].as_array_mut().expect("sources") {
        match source["id"].as_str() {
            Some(builtin::DESIGN_MODEL_SOURCE) => source["file"] = json!(model),
            Some("application") => source["file"] = json!(app),
            _ => {}
        }
    }
    serde_json::to_string_pretty(&editor).expect("JSON")
}

/// Writes in `dir/config-editor` the configuration editor, on the configuration `app` and its
/// model `model`, paths relative to that folder. Returns its `app.json`.
fn write_config_editor(dir: &Path, app: &str, model: &str) -> PathBuf {
    let folder = dir.join("config-editor");
    write_design_files(&folder);
    let config_model = "config.model.json";
    fs::copy(
        config_editor_folder().join(config_model),
        folder.join(config_model),
    )
    .expect("copy");
    let path = folder.join("app.json");
    fs::write(&path, config_editor_app(app, model)).expect("write");
    path
}

/// Writes in `dir` the configuration editor (`config-editor/`) and the directory it edits
/// (`annuaire/`: its `app.json`, its model, its persons and its icons). Returns the `app.json`
/// of the editor. Panics on an error, as a test does.
pub fn copy_config_editor(dir: &Path) -> PathBuf {
    let directory = examples().join("annuaire");
    let target = dir.join("annuaire");
    fs::create_dir_all(&target).expect("create the folder");
    for name in ["app.json", "annuaire.model.json", "personnes.json"] {
        fs::copy(directory.join(name), target.join(name)).expect("copy");
    }
    crate::copy_files(&directory.join("icons"), &target.join("icons"));
    write_config_editor(
        dir,
        "../annuaire/app.json",
        "../annuaire/annuaire.model.json",
    )
}

/// Writes in `dir` the configuration editor, as [`copy_config_editor`] does, on a copy of the
/// application of design (`design/`).
pub fn copy_config_editor_on_design(dir: &Path) -> PathBuf {
    let target = dir.join("design");
    write_design_files(&target);
    write_config_editor(dir, "../design/app.json", "../design/editor.model.json")
}
