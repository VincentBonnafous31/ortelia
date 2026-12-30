//! Tests of the actions on a source (specifications `data-sources`, `file-chooser`, the
//! deltas of `actions`, `data-saving`, `unsaved-changes`, `tree-view`, `ui-texts`, `labels` and
//! `session-state`), in the model editor and the directory. The tests that write work on copies
//! in temporary folders.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::test_support::{
    capture_log, click, directory_edited, entry_intent, folder, lock_log_tests, open_dir, outline,
    remove_labels, test_data,
};
use crate::tests::model_editor::{
    edit_editor, model_file, open_editor_at, rename, select, test_editor_copy,
};
use crate::tests::saving::{apply_first_name, buttons, modified_copy};
use crate::tree::tests::{labels, row};
use crate::{AppState, Intent, MenuNode};

const TREE: &str = "arbre";

/// Applies `intent`, then prepares the next frame.
fn run(state: &mut AppState, intent: Intent) {
    state.dispatch(intent);
    state.prepare();
}

/// Runs the action of the window `action`.
fn act(state: &mut AppState, action: &str) {
    run(state, Intent::window_action(action));
}

/// Answers the file request that waits with `path`, `None` to cancel it.
pub(crate) fn answer(state: &mut AppState, path: Option<&Path>) {
    let id = state.file_request().expect("a file request").id;
    run(
        state,
        Intent::FileChosen {
            id,
            path: path.map(Path::to_owned),
        },
    );
}

/// The menu « Fichier » of the menu bar, as lines.
fn file_menu(state: &AppState) -> Vec<String> {
    let bar = state.menu_bar().expect("menu bar");
    match &bar[0] {
        MenuNode::Menu { entries, .. } => outline(entries),
        other => panic!("{other:?}"),
    }
}

/// `true` if the entry `label` of the menu « Fichier » can be chosen.
fn enabled(state: &AppState, label: &str) -> bool {
    let menu = file_menu(state);
    let line = menu
        .iter()
        .find(|line| line.trim_start().starts_with(label))
        .unwrap_or_else(|| panic!("no {label} in {menu:?}"));
    !line.ends_with("[off]")
}

/// The state of a source of the application.
fn source<'a>(state: &'a AppState, id: &str) -> &'a ortelia_service::app::SourceState {
    let app = state.app.as_ref().expect("app");
    app.context
        .sources()
        .iter()
        .find(|s| s.id == id)
        .unwrap_or_else(|| panic!("no source {id}"))
}

/// The test editor, on a copy of the model of the directory: its actions of a source never
/// reach the files of the repository.
fn test_editor() -> (TempDir, AppState) {
    let dir = test_editor_copy();
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    (dir, state)
}

fn same_file(a: &Path, b: &Path) -> bool {
    fs::canonicalize(a).expect("a") == fs::canonicalize(b).expect("b")
}

/// The editor of a copy of `test-data`, its class `Personne` renamed `Individu`.
fn modified_editor() -> (TempDir, AppState) {
    let dir = test_editor_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    (dir, state)
}

/// The title of the dialog shown, and the texts of its lines and buttons.
fn dialog(state: &AppState) -> (String, Vec<String>, Vec<String>) {
    let dialog = state.dialog().expect("a dialog");
    (
        dialog.title.to_owned(),
        dialog.lines.to_vec(),
        buttons(&dialog).into_iter().map(|(text, _)| text).collect(),
    )
}

/// Adds to the `app.json` `app` the action `action`, and cites it in the menu « Fichier »
/// declared, or in a new menu bar.
fn add_to_menu_bar(app: &mut Json, action: Json) {
    let id = action["id"].clone();
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(action);
    let item = json!({ "_type_": "Item", "action": id });
    match app["window"]["menu"].as_array_mut() {
        Some(menus) => menus[0]["entries"]
            .as_array_mut()
            .expect("entries")
            .push(item),
        None => {
            app["window"]["menu"] =
                json!([{ "_type_": "Menu", "label": "menu-fichier", "entries": [item] }]);
        }
    }
}

/// The directory with an action `ReloadSource` without source, `recharger`, cited in the context
/// menus of its table and of its tree.
fn directory_with_reload() -> TempDir {
    directory_edited(|app| {
        app["actions"]["items"]
            .as_array_mut()
            .expect("actions")
            .push(json!({ "_type_": "ReloadSource", "id": "recharger" }));
        for view in ["personnes", "arbre"] {
            crate::test_support::widget_of(app, view)["contextMenu"]
                .as_array_mut()
                .expect("context menu")
                .push(json!({ "_type_": "Item", "action": "recharger" }));
        }
    })
}

/// The context menu of a right click on the node `label` of the tree.
fn tree_menu(state: &AppState, label: &str) -> Vec<String> {
    outline(&state.context_menu(TREE, Some(row(state, label))))
}

// --- Source deduced from the selection, applicability ---

/// Scenarios "Personne sélectionnée", "Objet qui tient la liste" and "Objet hors de toute
/// source".
#[test]
fn source_deduced_from_the_selection() {
    let dir = directory_with_reload();
    let mut state = open_dir(&dir);
    click(&mut state, "personnes", "Dupont");
    let row = crate::test_support::row_of(&state, "personnes", "Dupont");
    assert!(
        outline(&state.context_menu("personnes", Some(row)))
            .iter()
            .any(|line| line.contains("Recharger"))
    );
    assert!(
        tree_menu(&state, "Annuaire")
            .iter()
            .any(|l| l.contains("Recharger"))
    );
    assert!(
        !tree_menu(&state, "Racine")
            .iter()
            .any(|l| l.contains("Recharger"))
    );
}

/// Scenario "Types de base en lecture seule".
#[test]
fn base_types_in_read_only_mode() {
    let dir = test_editor_copy();
    let path = edit_editor(&dir, |app| {
        for (kind, id) in [
            ("NewSource", "types-nouveau"),
            ("SaveSourceAs", "types-sous"),
            ("ReloadSource", "types-recharger"),
            ("OpenSource", "types-ouvrir"),
        ] {
            add_to_menu_bar(
                app,
                json!({ "_type_": kind, "id": id, "source": "types-de-base" }),
            );
        }
    });
    let state = open_editor_at(&path);
    let menu = file_menu(&state);
    assert_eq!(
        menu[menu.len() - 4..],
        [
            "Nouveau [off]",
            "Enregistrer sous… [off]",
            "Recharger",
            "Ouvrir…",
        ]
    );
}

/// Scenario "Enregistrer sans modification".
#[test]
fn save_without_modification() {
    let dir = test_editor_copy();
    let path = edit_editor(&dir, |app| {
        add_to_menu_bar(
            app,
            json!({ "_type_": "SaveSource", "id": "sauver", "source": "modele" }),
        );
    });
    let mut state = open_editor_at(&path);
    let last = |state: &AppState| file_menu(state).last().cloned().expect("entry");
    assert_eq!(last(&state), "Enregistrer [off]");
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    assert_eq!(last(&state), "Enregistrer");
}

/// Scenarios "Recharger sans emplacement", "Nouveau modèle", "Source non modifiée" and
/// "Sélection abandonnée".
#[test]
fn new_model() {
    let (_dir, mut state) = test_editor();
    select(&mut state, "Classe : Personne");
    assert!(enabled(&state, "Recharger le modèle"));
    act(&mut state, "nouveau-modele");
    assert!(state.dialog().is_none());
    assert_eq!(
        labels(&state)[..3],
        ["Espace de travail", "Modèle", "Types de base"]
    );
    assert_eq!(source(&state, "modele").location, None);
    assert!(!state.is_modified());
    assert!(!enabled(&state, "Recharger le modèle"));
    assert!(crate::tree::tests::selected(&state).is_empty());
    assert!(
        crate::test_support::form(&state, "proprietes")
            .object()
            .is_none()
    );
}

// --- File requests ---

/// Scenarios "Demande d'Ouvrir un modèle" and "Demande d'Enregistrer sous", and "Filtre en
/// anglais" (`ui-texts`).
#[test]
fn file_requests() {
    let (dir, mut state) = test_editor();
    act(&mut state, "ouvrir-modele");
    let request = state.file_request().expect("request").clone();
    assert_eq!(request.mode, FileMode::Open);
    let filter = request.filter.expect("a filter");
    assert_eq!(
        (&filter.name[..], &filter.extension[..]),
        ("Fichiers JSON", "json")
    );
    assert_eq!(request.file_name, None);
    let annuaire = dir.path().join("annuaire");
    assert!(same_file(request.folder.as_path(), &annuaire));
    answer(&mut state, None);

    act(&mut state, "enregistrer-sous");
    let request = state.file_request().expect("request").clone();
    assert_eq!(request.mode, FileMode::Save);
    assert_eq!(request.file_name.as_deref(), Some("annuaire.model.json"));
    assert!(same_file(request.folder.as_path(), &annuaire));
    assert!(request.id > 1);
    answer(&mut state, None);

    run(&mut state, Intent::SetLanguage("en".to_owned()));
    act(&mut state, "ouvrir-modele");
    let request = state.file_request().expect("request");
    assert_eq!(
        request.filter.as_ref().expect("a filter").name,
        "JSON files"
    );
}

/// Scenarios "Raccourci pendant la demande" and "Réponse sans demande".
#[test]
fn request_acts_as_a_dialog() {
    let (_dir, mut state) = test_editor();
    run(
        &mut state,
        Intent::FileChosen {
            id: 1,
            path: Some(ortelia_service::test_apps::metamodel_file()),
        },
    );
    assert_eq!(labels(&state)[2], "Package : annuaire");
    act(&mut state, "ouvrir-modele");
    assert!(state.window_shortcuts(false).is_empty());
    act(&mut state, "nouveau-modele");
    assert_eq!(labels(&state)[2], "Package : annuaire");
    // A stale answer is ignored.
    let id = state.file_request().expect("request").id;
    run(
        &mut state,
        Intent::FileChosen {
            id: id + 1,
            path: None,
        },
    );
    assert!(state.file_request().is_some());
}

/// Scenario "Fermeture pendant Enregistrer sous".
#[test]
fn closing_during_save_as() {
    let (dir, mut state) = modified_editor();
    act(&mut state, "enregistrer-sous");
    let id = state.file_request().expect("request").id;
    run(&mut state, Intent::RequestClose);
    assert!(state.file_request().is_none());
    assert_eq!(dialog(&state).0, "Modifications non enregistrées");
    let copy = dir.path().join("copie.model.json");
    run(
        &mut state,
        Intent::FileChosen {
            id,
            path: Some(copy.clone()),
        },
    );
    assert!(!copy.exists());
}

// --- Execution ---

/// Scenarios "Modèle ouvert" and "Ouverture journalisée".
#[test]
fn model_opened() {
    let _lock = lock_log_tests();
    let (_dir, mut state) = test_editor();
    act(&mut state, "ouvrir-modele");
    let metamodel = ortelia_service::test_apps::metamodel_file();
    let ((), log) = capture_log(|| answer(&mut state, Some(&metamodel)));
    assert_eq!(labels(&state)[2], "Package : ortelia");
    assert_eq!(source(&state, "modele").location, Some(metamodel));
    assert!(!state.is_modified());
    assert!(
        log.lines().any(|line| line.contains("source opened")
            && line.contains("modele")
            && line.contains("metamodel.model.json")
            && line.contains("objects=")),
        "{log}"
    );
}

/// Scenarios "Boîte annulée" and "Fichier invalide", and "Boîte de l'échec en français"
/// (`ui-texts`).
#[test]
fn opening_cancelled_or_failed() {
    let dir = TempDir::new().expect("temporary folder");
    let invalid = dir.path().join("mauvais.json");
    fs::write(&invalid, "{ ").expect("write");
    let (_dir, mut state) = test_editor();
    let location = source(&state, "modele").location.clone();
    act(&mut state, "ouvrir-modele");
    answer(&mut state, None);
    assert_eq!(labels(&state)[2], "Package : annuaire");
    assert_eq!(source(&state, "modele").location, location);

    act(&mut state, "ouvrir-modele");
    answer(&mut state, Some(&invalid));
    let (title, lines, buttons) = dialog(&state);
    assert_eq!(title, "Ouverture du fichier impossible");
    assert_eq!(buttons, ["Fermer"]);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("modele"), "{lines:?}");
    assert_eq!(labels(&state)[2], "Package : annuaire");
    assert_eq!(source(&state, "modele").location, location);

    run(&mut state, Intent::CloseDialog);
    act(&mut state, "ouvrir-modele");
    answer(&mut state, Some(&dir.path().join("absent.json")));
    assert_eq!(dialog(&state).0, "Ouverture du fichier impossible");
}

/// Scenario "Modifications abandonnées".
#[test]
fn changes_given_up() {
    let (_dir, mut state) = modified_editor();
    act(&mut state, "recharger-modele");
    run(&mut state, Intent::DiscardSourceChanges);
    assert!(labels(&state).contains(&"Classe : Personne".to_owned()));
    assert!(!state.is_modified());
}

/// Scenarios "Ne pas enregistrer", "Annuler" and "Enregistrer d'abord", and "Boîte de l'éditeur
/// en français" (`ui-texts`).
#[test]
fn save_first_dialog() {
    let (dir, mut state) = modified_editor();
    let file = model_file(&dir);
    let before = fs::read_to_string(&file).expect("read");
    act(&mut state, "nouveau-modele");
    assert_eq!(
        dialog(&state),
        (
            "Enregistrer les modifications ?".to_owned(),
            vec!["La source « Modèle » a des modifications non enregistrées.".to_owned()],
            vec![
                "Enregistrer".to_owned(),
                "Ne pas enregistrer".to_owned(),
                "Annuler".to_owned()
            ]
        )
    );
    run(&mut state, Intent::CloseDialog);
    assert!(labels(&state).contains(&"Classe : Individu".to_owned()));
    assert!(state.is_modified());

    act(&mut state, "nouveau-modele");
    run(&mut state, Intent::DiscardSourceChanges);
    assert_eq!(labels(&state)[1], "Modèle");
    assert_eq!(fs::read_to_string(&file).expect("read"), before);

    let (dir, mut state) = modified_editor();
    act(&mut state, "nouveau-modele");
    run(&mut state, Intent::SaveSourceFirst);
    let file = model_file(&dir);
    assert!(
        fs::read_to_string(&file)
            .expect("read")
            .contains("Individu")
    );
    assert!(!labels(&state).iter().any(|l| l.starts_with("Package")));
    assert!(!state.is_modified());
}

/// Scenario "Enregistrer sous", and "Modèle de l'éditeur modifié puis enregistré"
/// (`tree-view`).
#[test]
fn save_as() {
    let (dir, mut state) = modified_editor();
    assert_eq!(labels(&state)[1], "* Modèle");
    let before = fs::read_to_string(model_file(&dir)).expect("read");
    act(&mut state, "enregistrer-sous");
    let new = dir.path().join("nouveau.model.json");
    answer(&mut state, Some(&new));
    assert!(fs::read_to_string(&new).expect("read").contains("Individu"));
    assert_eq!(fs::read_to_string(model_file(&dir)).expect("read"), before);
    assert_eq!(source(&state, "modele").location, Some(new));
    assert!(!state.is_modified());
    assert_eq!(labels(&state)[1], "Modèle");
}

/// Scenario "Échec de l'écriture".
#[test]
fn save_as_failed() {
    let (dir, mut state) = modified_editor();
    let location = source(&state, "modele").location.clone();
    act(&mut state, "enregistrer-sous");
    answer(&mut state, Some(&dir.path().join("absent/copie.json")));
    assert_eq!(dialog(&state).0, "Enregistrement impossible");
    assert_eq!(source(&state, "modele").location, location);
    assert!(state.is_modified());
}

/// Scenarios "Recharger depuis la barre" (`actions`) and "Types de base relus".
#[test]
fn reload_from_the_menu_bar() {
    let dir = test_editor_copy();
    let path = edit_editor(&dir, |app| {
        add_to_menu_bar(
            app,
            json!({ "_type_": "ReloadSource", "id": "types-recharger",
                    "source": "types-de-base" }),
        );
    });
    let mut state = open_editor_at(&path);
    select(&mut state, "Types de base");
    let bar = state.menu_bar().expect("menu bar");
    assert_eq!(
        entry_intent(&bar, "Recharger le modèle"),
        Intent::window_action("recharger-modele")
    );
    act(&mut state, "types-recharger");
    let app = state.app.as_ref().expect("app");
    assert_eq!(app.context.document().store().unresolved_count(), 0);
    assert!(app.validation.problems().is_empty());
    assert!(!state.is_modified());
    act(&mut state, "recharger-modele");
    assert!(state.dialog().is_none());
    assert!(labels(&state).contains(&"Classe : Personne".to_owned()));
}

/// Scenario "Recharger depuis le menu de la table" (`actions`).
#[test]
fn reload_from_the_menu_of_the_table() {
    let dir = directory_with_reload();
    let mut state = open_dir(&dir);
    apply_first_name(&mut state);
    click(&mut state, "personnes", "Dupont");
    run(&mut state, Intent::action("personnes", "recharger"));
    run(&mut state, Intent::DiscardSourceChanges);
    let row = crate::test_support::row_of(&state, "personnes", "Dupont");
    // The first name, in the second column.
    assert_ne!(
        crate::test_support::table(&state).cell(row, 1).value,
        crate::Cell::Text("Anne".to_owned())
    );
    assert!(!state.is_modified());
}

/// A network application of two sources in a temporary folder: `stations`, read from
/// `data/stations.json`, and `zones`, without file.
fn network() -> TempDir {
    let model = crate::test_support::test_file("reseau-meteo/reseau.model.json");
    let app = r#"{ "formatVersion": "0.57", "id": "test", "name": "Test", "presentations": {}, "icons": {}, "styles": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "reseau.model.json", "root": "Reseau" },
        "sources": [
            { "_type_": "File", "id": "stations", "format": "json", "file": "data/stations.json",
              "target": "/stations" },
            { "_type_": "File", "id": "zones", "format": "json", "target": "/zones" } ],
        "actions": { "items": [
            { "_type_": "SaveSource", "id": "sauver-stations", "source": "stations" } ] },
        "window": { "content": { "_type_": "View", "id": "v",
            "widget": { "_type_": "Table", "data": "/stations" } } } }"#;
    let dir = folder(&[("app.json", app), ("reseau.model.json", &model)]);
    fs::create_dir(dir.path().join("data")).expect("folder");
    fs::write(
        dir.path().join("data/stations.json"),
        r#"[ { "code": "S1", "nom": "Brest" } ]"#,
    )
    .expect("write");
    dir
}

/// Adds an object to the list `reference` of the root, in one transaction.
fn add_to(state: &mut AppState, reference: &str, class: &str) {
    let app = state.app.as_mut().expect("app");
    let document = app.context.document_mut();
    let store = document.store();
    let root = document.root();
    let model = store.model();
    let reference = model
        .class(store.class_of(root))
        .reference(reference)
        .expect("reference");
    let class = model.class_id(class).expect("class");
    document
        .edit()
        .create_child(root, reference, ortelia_model::store::Position::End, class)
        .expect("create");
    state.refresh_modified();
}

/// Scenario "Une source écrite".
#[test]
fn one_source_written() {
    let dir = network();
    let mut state = open_dir(&dir);
    add_to(&mut state, "stations", "Station");
    add_to(&mut state, "zones", "ZoneAlerte");
    let app = state.app.as_ref().expect("app");
    assert_eq!(app.modified, [true, true]);
    state.run_source_action(SourceOp::Save, 0);
    let app = state.app.as_ref().expect("app");
    assert_eq!(app.modified, [false, true]);
    assert!(state.file_request().is_none());
}

/// Scenario "Échec puis demande" (`data-saving`).
#[cfg(unix)]
#[test]
fn failure_then_request() {
    let dir = network();
    let mut state = open_dir(&dir);
    add_to(&mut state, "stations", "Station");
    add_to(&mut state, "zones", "ZoneAlerte");
    // The folder of the first source disappears: its writing fails.
    fs::remove_dir_all(dir.path().join("data")).expect("remove");
    run(&mut state, Intent::Save);
    assert!(state.dialog().is_none());
    let request = state.file_request().expect("request").clone();
    assert_eq!(request.file_name.as_deref(), Some("zones.json"));
    let zones = dir.path().join("zones.json");
    answer(&mut state, Some(&zones));
    assert!(zones.exists());
    let (title, lines, _) = dialog(&state);
    assert_eq!(title, "Enregistrement impossible");
    assert_eq!(lines.len(), 1);
    assert_eq!(state.app.as_ref().expect("app").modified, [true, false]);
}

/// Scenarios "Nouveau modèle enregistré" and "Demande annulée" (`data-saving`).
#[test]
fn new_model_saved() {
    let (_dir, mut state) = test_editor();
    act(&mut state, "nouveau-modele");
    add_package(&mut state);
    assert!(state.is_modified());
    run(&mut state, Intent::Save);
    answer(&mut state, None);
    assert!(state.is_modified());
    assert!(state.dialog().is_none());

    let dir = TempDir::new().expect("temporary folder");
    let file = dir.path().join("annuaire.model.json");
    run(&mut state, Intent::Save);
    answer(&mut state, Some(&file));
    assert!(
        fs::read_to_string(&file)
            .expect("read")
            .contains("packages")
    );
    assert_eq!(source(&state, "modele").location, Some(file));
    assert!(!state.is_modified());
}

/// Creates a package in the model, by the context menu of the tree.
fn add_package(state: &mut AppState) {
    select(state, "Modèle");
    run(state, Intent::action(TREE, "nouveau-package-du-modele"));
}

/// Scenarios "Nouveau modèle à la fermeture" and "Nouveau modèle enregistré à la fermeture"
/// (`unsaved-changes`).
#[test]
fn new_model_at_the_closing() {
    let (_dir, mut state) = test_editor();
    act(&mut state, "nouveau-modele");
    add_package(&mut state);
    run(&mut state, Intent::RequestClose);
    run(&mut state, Intent::SaveAndClose);
    answer(&mut state, None);
    assert!(!state.quit_requested());

    run(&mut state, Intent::RequestClose);
    run(&mut state, Intent::SaveAndClose);
    let dir = TempDir::new().expect("temporary folder");
    let file = dir.path().join("neuf.model.json");
    answer(&mut state, Some(&file));
    assert!(file.exists());
    assert!(state.quit_requested());
}

// --- Texts and labels ---

/// Scenario "Enregistrer sous sans libellé" (`ui-texts`).
#[test]
fn save_as_without_label() {
    let dir = directory_edited(|app| {
        app["labels"]["languages"] = json!([{ "code": "fr" }, { "code": "en" }]);
        add_to_menu_bar(
            app,
            json!({ "_type_": "SaveSourceAs", "id": "sous", "source": "personnes" }),
        );
    });
    let mut state = open_dir(&dir);
    run(&mut state, Intent::SetLanguage("en".to_owned()));
    assert_eq!(file_menu(&state), ["Save as…"]);
}

/// Scenario "Source sans libellé en anglais" (`ui-texts`).
#[test]
fn source_without_label_in_english() {
    let dir = directory_edited(|app| {
        add_to_menu_bar(
            app,
            json!({ "_type_": "NewSource", "id": "vider", "source": "personnes" }),
        );
    });
    let mut state = open_dir(&dir);
    run(&mut state, Intent::SetLanguage("en".to_owned()));
    apply_first_name(&mut state);
    act(&mut state, "vider");
    assert_eq!(
        dialog(&state).1,
        ["The source “personnes” has unsaved changes."]
    );
}

/// Scenario "Libellé de la source manquant" (`labels`).
#[test]
fn missing_label_of_the_source() {
    let dir = test_editor_copy();
    let path = edit_editor(&dir, |app| remove_labels(app, "fr", &["source-modele"]));
    let mut state = open_editor_at(&path);
    assert!(
        state
            .warnings
            .iter()
            .any(|w| w.contains("source-modele") && w.contains("fr")),
        "{:?}",
        state.warnings
    );
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    act(&mut state, "nouveau-modele");
    assert_eq!(
        dialog(&state).1,
        ["La source « #source-modele# » a des modifications non enregistrées."]
    );
}

// --- Tree ---

/// Scenarios "Annuaire modifié" and "Source en lecture seule" (`tree-view`).
#[test]
fn asterisk_of_the_tree() {
    let (_dir, state) = modified_copy();
    let labels = labels(&state);
    assert_eq!(labels[1], "* Annuaire");
    assert!(labels[2..].iter().all(|l| !l.starts_with('*')));
    let (_dir, state) = modified_editor();
    assert!(crate::tree::tests::labels(&state).contains(&"Types de base".to_owned()));
}

// --- Session state ---

/// Scenarios "Modèle enregistré ailleurs" and "Emplacement de `app.json`".
#[test]
fn locations_in_the_session_state() {
    let (dir, mut state) = modified_editor();
    assert!(state.session().expect("session").sources.is_empty());
    act(&mut state, "enregistrer-sous");
    let other = dir.path().join("autre.model.json");
    answer(&mut state, Some(&other));
    let sources = state.session().expect("session").sources;
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].id, "modele");
    assert!(sources[0].file.is_absolute());
    assert!(same_file(&sources[0].file, &other));
}

/// Writes the session state of the editor of `dir`, with the file `file` for `modele`.
fn session_with(dir: &TempDir, file: &Path) -> PathBuf {
    let app = dir.path().join("model-editor/app.json");
    let session = json!({ "formatVersion": crate::session::FORMAT_VERSION,
                          "sources": [ { "id": "modele", "file": file } ] });
    fs::write(
        crate::session::file_for(&app),
        serde_json::to_string(&session).expect("JSON"),
    )
    .expect("write");
    app
}

/// Scenarios "Modèle retrouvé" and "Fichier supprimé" (`session-state`), and "Avertissement en
/// français" (`ui-texts`).
#[test]
fn locations_restored() {
    let dir = test_editor_copy();
    let other = dir.path().join("autre.model.json");
    fs::copy(dir.path().join("model-editor/metamodel.model.json"), &other).expect("copy");
    let app = session_with(&dir, &other);
    let state = AppState::open_with_session(&app, &[]);
    assert_eq!(source(&state, "modele").location, Some(other.clone()));

    let gone = dir.path().join("disparu.model.json");
    let app = session_with(&dir, &gone);
    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    assert!(same_file(
        source(&state, "modele")
            .location
            .as_deref()
            .expect("location"),
        &model_file(&dir)
    ));
    let warning = state
        .warnings
        .iter()
        .find(|w| w.starts_with("Le fichier"))
        .expect("warning");
    assert!(warning.contains(&gone.display().to_string()), "{warning}");
    assert!(warning.ends_with("retenu pour la source modele n'existe plus."));
}

// --- The loop of the editor ---

/// Scenario "Modèle de l'annuaire réenregistré" (`model-editor`): the model of the directory,
/// opened by the editor and saved as another file, is read by the directory as it is.
#[test]
fn model_of_the_directory_saved_again() {
    let dir = test_editor_copy();
    // The whole directory beside the model: its application, its persons and its icons.
    let directory = dir.path().join("annuaire");
    for file in ["app.json", "personnes.json"] {
        fs::copy(
            test_data().join("annuaire").join(file),
            directory.join(file),
        )
        .expect("copy");
    }
    ortelia_service::copy_files(
        &test_data().join("annuaire/icons"),
        &directory.join("icons"),
    );
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    act(&mut state, "ouvrir-modele");
    answer(&mut state, Some(&directory.join("annuaire.model.json")));
    act(&mut state, "enregistrer-sous");
    let copy = directory.join("copie.model.json");
    answer(&mut state, Some(&copy));
    assert!(state.dialog().is_none());

    let app_file = directory.join("app.json");
    let mut app: Json =
        serde_json::from_str(&fs::read_to_string(&app_file).expect("read")).expect("JSON");
    app["model"]["file"] = json!("copie.model.json");
    fs::write(&app_file, serde_json::to_string_pretty(&app).expect("JSON")).expect("write");
    let directory = open_editor_at(&app_file);
    assert!(directory.dialog().is_none(), "{:?}", directory.dialog());
    assert_eq!(crate::test_support::table(&directory).row_count(), 10);
}

/// Types `name` in the field `name` of the object shown, of class `class`, and applies it.
fn name_shown(state: &mut AppState, class: &str, name: &str) {
    let attr = crate::tests::model_editor::attr(state, class, "name");
    crate::tests::model_editor::type_and_leave(state, attr, name);
    crate::tests::model_editor::form_intent(state, crate::FormIntent::Apply);
}

/// Scenario "Modèle neuf enregistré" (`model-editor`).
#[test]
fn new_model_saved_as() {
    let (_dir, mut state) = test_editor();
    act(&mut state, "nouveau-modele");
    add_package(&mut state);
    name_shown(&mut state, "Package", "essai");
    run(&mut state, Intent::action(TREE, "nouvelle-classe"));
    name_shown(&mut state, "Class", "Chose");
    let dir = TempDir::new().expect("temporary folder");
    let file = dir.path().join("essai.model.json");
    act(&mut state, "enregistrer-sous");
    answer(&mut state, Some(&file));
    assert!(!state.is_modified());

    let parsed =
        ortelia_model::metamodel::ModelFile::parse(&fs::read_to_string(&file).expect("read"))
            .expect("parse");
    let model = ortelia_model::metamodel::Model::compile(&[parsed]).expect("compile");
    let chose = model.class_id("Chose").expect("Chose");
    assert!(!model.class(chose).is_abstract());
    let text: Json = serde_json::from_str(&fs::read_to_string(&file).expect("read")).expect("JSON");
    assert_eq!(text["formatVersion"], "0.10");
    assert_eq!(text["packages"][0]["name"], "essai");
}

/// A selection of objects of several branches, or with one outside any branch, has no source,
/// whatever the order of the set: the model and the base types of the editor; the annuaire and
/// a person in the directory.
#[test]
fn mixed_selection_without_source() {
    let (_dir, state) = test_editor();
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let root = app.context.document().root();
    let child = |name: &str| {
        let reference = store
            .model()
            .class(store.class_of(root))
            .reference(name)
            .expect(name);
        store.children(root, reference)[0]
    };
    let set: std::collections::HashSet<_> = [child("model"), child("baseTypes")].into();
    assert_eq!(source_of(Selected::Set(&set), &app.context), None);
    assert_eq!(
        source_of(Selected::One(child("model")), &app.context),
        Some(0)
    );

    let dir = crate::test_support::directory_copy();
    let state = open_dir(&dir);
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let root = app.context.document().root();
    let reference = |obj, name: &str| {
        store
            .model()
            .class(store.class_of(obj))
            .reference(name)
            .expect(name)
    };
    let directory = store.children(root, reference(root, "annuaire"))[0];
    let person = store.children(directory, reference(directory, "personnes"))[0];
    let set: std::collections::HashSet<_> = [directory, person].into();
    assert_eq!(source_of(Selected::Set(&set), &app.context), None);
    assert_eq!(source_of(Selected::One(directory), &app.context), Some(0));
}

/// Nouveau, Ouvrir and Recharger do not apply to a source whose holder object was deleted.
#[test]
fn source_without_holder() {
    let dir = crate::test_support::directory_copy();
    let mut state = open_dir(&dir);
    let app = state.app.as_mut().expect("app");
    let document = app.context.document_mut();
    let store = document.store();
    let root = document.root();
    let reference = store
        .model()
        .class(store.class_of(root))
        .reference("annuaire")
        .expect("annuaire");
    let directory = store.children(root, reference)[0];
    document.edit().delete(directory).expect("delete");
    let app = state.app.as_ref().expect("app");
    for op in [SourceOp::New, SourceOp::Open, SourceOp::Reload] {
        assert!(!applies(op, 0, &app.context, app.source_flags()), "{op:?}");
    }
}
