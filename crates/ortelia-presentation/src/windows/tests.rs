//! Tests of the windows beside the main one (specifications `secondary-windows` and
//! `session-state`), on the directory whose form is in the window `fiches`.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::state::{DEFAULT_SIZE, DialogKind};
use crate::test_support::{
    cell_labelled, click, directory_with_cards, entry, entry_intent, form, open_dir, open_windows,
    open_with_session, person, saved_json, selected_names, send_to_table, state_file, table_view,
};
use crate::tests::saving::{answer, apply_first_name};
use crate::{FieldValue, FormCell, FormIntent, LinkFate, MenuNode, TableIntent, ViewRef};

const CARDS: &str = "fiches";

/// The directory with its window `fiches`, its `app.json` changed by `edit`.
fn opened(edit: impl FnOnce(&mut Json)) -> AppState {
    open_dir(&directory_with_cards(edit))
}

/// The application of `dir`, opened with its session state.
fn reopened(dir: &TempDir) -> AppState {
    open_with_session(&dir.path().join("app.json"))
}

/// Closes the window at the start.
fn closed_at_start(app: &mut Json) {
    app["windows"][0]["openAtStart"] = json!(false);
}

/// The only window open.
fn cards(state: &AppState) -> WindowRef<'_> {
    let mut windows = state.windows();
    assert_eq!(windows.len(), 1);
    windows.remove(0)
}

/// Chooses the entry `ouvrir-fiches` of the menu bar, then prepares the next frame.
fn open_cards(state: &mut AppState) {
    let intent = entry_intent(&state.menu_bar().expect("a menu bar"), "Fiches");
    state.dispatch(intent);
    state.prepare();
}

/// `true` if the menu bar has the entry `label`, and it applies.
fn proposes(state: &AppState, label: &str) -> bool {
    let bar = state.menu_bar().expect("a menu bar");
    matches!(
        entry(&bar, label),
        Some(MenuNode::Item { enabled: true, .. })
    )
}

fn close(state: &mut AppState, window: &str) {
    let close = Intent::CloseWindow {
        window: window.to_owned(),
    };
    state.dispatch_from(Some(window), close);
    state.prepare();
}

/// The window `fiches` takes this place.
fn place(state: &mut AppState, width: f32, height: f32, position: Option<(f32, f32)>) {
    let geometry = WindowGeometry {
        width,
        height,
        position,
    };
    let window = CARDS.to_owned();
    state.dispatch(Intent::SecondaryWindowChanged { window, geometry });
}

/// Types `text` in the first name of the person that `fiches` shows, without Apply.
fn type_first_name(state: &mut AppState, text: &str) {
    let model = state.app.as_ref().expect("app").context.model();
    let personne = model.class(model.class_id("Personne").expect("Personne"));
    let typed = FormIntent::Type {
        attr: personne.attribute("prenom").expect("prenom"),
        text: text.to_owned(),
        format: None,
    };
    state.dispatch_from(Some(CARDS), Intent::form("proprietes", typed));
    state.prepare();
}

/// The first name that `fiches` shows.
fn first_name(state: &AppState) -> FieldValue {
    let (form, cell) = cell_labelled(state, "proprietes", "Prénom");
    let FormCell::Widget(field) = cell else {
        panic!("{cell:?}")
    };
    form.value(field)
}

fn shown_person(state: &AppState) -> Option<ortelia_model::store::ObjectId> {
    form(state, "proprietes").object()
}

/// A second table of the persons, `liste`, which sends and receives the selection.
fn second_table() -> Json {
    json!({ "_type_": "View", "id": "liste", "widget": { "_type_": "Table",
        "data": "/annuaire/personnes", "send": "personne", "receive": ["personne"],
        "contextMenu": [ { "_type_": "Item", "action": "supprimer-personne" } ] } })
}

// --- The windows given to the interface ---

/// Scenario "Fenêtre ouverte au démarrage".
#[test]
fn open_at_start() {
    let state = opened(|_| {});
    let window = cards(&state);
    assert_eq!((window.id, window.title), (CARDS, "Fiches"));
    assert_eq!(
        window.geometry,
        WindowGeometry {
            width: 600.0,
            height: 500.0,
            position: None
        }
    );
    assert_eq!(window.content.map(LayoutNode::id), Some("proprietes"));
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
}

/// Scenario "Fenêtre fermée au démarrage".
#[test]
fn closed_at_the_start() {
    assert_eq!(open_windows(&opened(closed_at_start)), [""; 0]);
}

/// Without size nor content: the size of a window that declares none, and nothing to draw.
#[test]
fn window_without_size_nor_content() {
    let state = opened(|app| {
        app["windows"][0] = json!({ "id": "fiches", "title": "fiches-titre", "openAtStart": true });
    });
    let window = cards(&state);
    assert!(window.content.is_none());
    let size = (window.geometry.width, window.geometry.height);
    assert_eq!(size, DEFAULT_SIZE);
}

/// Scenarios "Titre traduit" and "Libellé par défaut".
#[test]
fn title_and_entry_in_english() {
    let mut state = opened(|_| {});
    assert!(proposes(&state, "Fiches"));
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(cards(&state).title, "Cards");
    assert!(proposes(&state, "Cards"));
}

/// Scenario "Sans titre".
#[test]
fn without_title() {
    let state = opened(|app| {
        app["windows"][0]
            .as_object_mut()
            .expect("window")
            .remove("title");
    });
    assert_eq!(cards(&state).title, CARDS);
    assert!(proposes(&state, CARDS));
}

// --- Opening and closing ---

/// Scenarios "Fenêtre fermée" and "Fenêtre déjà ouverte".
#[test]
fn opened_by_its_action() {
    let mut state = opened(closed_at_start);
    open_cards(&mut state);
    let fronts = cards(&state).fronts;
    open_cards(&mut state);
    assert_eq!(cards(&state).fronts, fronts + 1);
}

/// The action also opens the window from a toolbar.
#[test]
fn opened_from_a_toolbar() {
    let mut state = opened(|app| {
        closed_at_start(app);
        let item = json!({ "_type_": "Item", "action": "ouvrir-fiches" });
        app["window"]["content"]["children"][1]["widget"]["toolbar"] = json!([item]);
    });
    let intent = entry_intent(&state.toolbar("personnes"), "Fiches");
    state.dispatch(intent);
    assert_eq!(open_windows(&state), [CARDS]);
}

/// Scenario "Saisie gardée": what is typed is read as if the field was left.
#[test]
fn input_kept_while_closed() {
    let mut state = opened(|_| {});
    click(&mut state, "personnes", "Dupont");
    type_first_name(&mut state, "Anne");
    close(&mut state, CARDS);
    assert_eq!(open_windows(&state), [""; 0]);
    assert!(!state.quit_requested());
    open_cards(&mut state);
    assert!(form(&state, "proprietes").modified());
    assert_eq!(first_name(&state), FieldValue::Text("Anne".to_owned()));
    assert!(!state.is_modified());
}

/// Scenario "Modifications non enregistrées".
#[test]
fn closed_with_unsaved_changes() {
    let mut state = opened(|_| {});
    apply_first_name(&mut state);
    close(&mut state, CARDS);
    assert!(state.dialog().is_none());
    assert_eq!(open_windows(&state), [""; 0]);
    assert!(state.is_modified());
}

/// A window that the application does not have: nothing.
#[test]
fn unknown_window() {
    let mut state = opened(|_| {});
    close(&mut state, "carte");
    assert_eq!(open_windows(&state), [CARDS]);
}

// --- The views of a closed window, and the common selection ---

/// Scenario "Sélection reçue fenêtre fermée".
#[test]
fn selection_received_while_closed() {
    let mut state = opened(closed_at_start);
    click(&mut state, "personnes", "Dupont");
    state.prepare();
    assert_eq!(open_windows(&state), [""; 0]);
    open_cards(&mut state);
    assert_eq!(shown_person(&state), Some(person(&state, "Dupont")));
}

/// Scenario "Table d'une fenêtre fermée": the interface scrolls to the current row once the window
/// opens; not again for a row chosen while it is open.
#[test]
fn table_of_a_closed_window() {
    let mut state = opened(|app| {
        closed_at_start(app);
        app["windows"][0]["content"] = second_table();
    });
    click(&mut state, "personnes", "Martin");
    state.prepare();
    open_cards(&mut state);
    assert_eq!(selected_names(&state, "liste"), ["Martin"]);
    assert_eq!(table_view(&state, "liste").cursor_moves(), 1);
    click(&mut state, "personnes", "Dupont");
    assert_eq!(table_view(&state, "liste").cursor_moves(), 1);
}

/// Scenario "De la fenêtre principale à la secondaire".
#[test]
fn selection_from_the_main_window() {
    let mut state = opened(|_| {});
    click(&mut state, "personnes", "Dupont");
    assert_eq!(shown_person(&state), Some(person(&state, "Dupont")));
}

/// Scenario "De la secondaire à la principale".
#[test]
fn selection_from_another_window() {
    let mut state = opened(|app| app["windows"][0]["content"] = second_table());
    click(&mut state, "liste", "Martin");
    state.prepare();
    assert_eq!(selected_names(&state, "personnes"), ["Martin"]);
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("a tree")
    };
    let selected = (0..tree.row_count()).filter(|&row| tree.is_selected(row));
    let objects: Vec<_> = selected.filter_map(|row| tree.object(row)).collect();
    assert_eq!(objects, [person(&state, "Martin")]);
}

/// Scenario "Pile qui suit la sélection".
#[test]
fn stack_that_follows_the_selection() {
    let mut state = opened(|app| {
        let form = app["windows"][0]["content"].take();
        let empty = json!({ "_type_": "View", "id": "vide", "widget": { "_type_": "Empty" } });
        app["windows"][0]["content"] = json!({ "_type_": "TabStack", "id": "onglets",
            "followSelection": true, "children": [ empty, form ] });
    });
    let current = |state: &AppState| {
        let stack = cards(state)
            .content
            .and_then(|root| root.tab_stack("onglets"));
        stack.expect("the stack").current()
    };
    assert_eq!(current(&state), 0);
    assert_eq!(state.tab_titles("onglets"), ["vide", "proprietes"]);
    click(&mut state, "personnes", "Dupont");
    assert_eq!(current(&state), 1);
}

// --- The dialogs ---

/// Selects `Martin` in the table of the window `fiches`, and asks there to delete the person.
fn ask_deletion(state: &mut AppState) {
    click(state, "liste", "Martin");
    state.prepare();
    let delete = Intent::action("liste", "supprimer-personne");
    state.dispatch_from(Some(CARDS), delete);
    assert_eq!(state.dialog, Some(DialogKind::ConfirmDelete));
}

fn with_second_table() -> AppState {
    opened(|app| app["windows"][0]["content"] = second_table())
}

/// Scenarios "Suppression demandée dans une fenêtre secondaire" and "Croix de la fenêtre de la
/// boîte"; the answer is given there.
#[test]
fn deletion_asked_in_another_window() {
    let mut state = with_second_table();
    assert_eq!(state.dialog_window(), None);
    ask_deletion(&mut state);
    assert_eq!(state.dialog_window(), Some(CARDS));
    // What the system says of the main window moves no dialog.
    state.dispatch(Intent::RefreshImages);
    state.dispatch(Intent::WindowResized {
        width: 900.0,
        height: 600.0,
    });
    assert_eq!(state.dialog_window(), Some(CARDS));
    close(&mut state, CARDS);
    assert_eq!(open_windows(&state), [CARDS]);
    assert_eq!(state.dialog, Some(DialogKind::ConfirmDelete));
    state.dispatch_from(Some(CARDS), Intent::ConfirmDelete(LinkFate::Keep));
    assert!(state.dialog().is_none());
    close(&mut state, CARDS);
    assert_eq!(open_windows(&state), [""; 0]);
}

/// Scenario "Saisie dans une autre fenêtre".
#[test]
fn unapplied_changes_of_another_window() {
    let mut state = opened(|_| {});
    click(&mut state, "personnes", "Dupont");
    type_first_name(&mut state, "Anne");
    click(&mut state, "personnes", "Martin");
    let title = state.dialog().expect("a dialog").title;
    assert_eq!(title, "Modifications non appliquées");
    assert_eq!(state.dialog_window(), None);
}

/// Scenario "Croix de la fenêtre principale".
#[test]
fn main_window_closed_during_a_dialog() {
    let mut state = with_second_table();
    send_to_table(
        &mut state,
        "liste",
        TableIntent::ClickRow {
            row: 0,
            toggle: false,
            range: false,
        },
    );
    ask_deletion(&mut state);
    state.dispatch_from(Some(CARDS), Intent::ConfirmDelete(LinkFate::Keep));
    assert!(state.is_modified());
    click(&mut state, "liste", "Dupont");
    state.prepare();
    let delete = Intent::action("liste", "supprimer-personne");
    state.dispatch_from(Some(CARDS), delete);
    assert_eq!(state.dialog_window(), Some(CARDS));
    state.dispatch(Intent::RequestClose);
    assert_eq!(state.dialog, Some(DialogKind::UnsavedChanges));
    assert_eq!(state.dialog_window(), None);
}

/// A dialog asked by a window that is not open any more is in the main one.
#[test]
fn dialog_of_a_closed_window() {
    let mut state = opened(|_| {});
    let select = Intent::table("personnes", TableIntent::SetFilter(String::new()));
    state.dispatch_from(Some(CARDS), select);
    assert_eq!(state.dialog_window(), Some(CARDS));
    close(&mut state, CARDS);
    assert_eq!(state.dialog_window(), None);
}

/// Scenario "Fermeture annulée".
#[test]
fn closing_given_up() {
    let mut state = opened(|_| {});
    apply_first_name(&mut state);
    state.dispatch(Intent::RequestClose);
    answer(&mut state, "Annuler");
    assert!(!state.quit_requested());
    assert_eq!(open_windows(&state), [CARDS]);
}

// --- The session state ---

/// What the session state says of `fiches`.
fn saved_cards(state: &AppState) -> Json {
    let session = state.session().expect("a session state");
    let [window] = &session.windows[..] else {
        panic!("{:?}", session.windows)
    };
    serde_json::to_value(window).expect("JSON")
}

/// Scenarios "Fenêtre ouverte et déplacée" and "Fenêtre fermée par l'utilisateur".
#[test]
fn window_in_the_session_state() {
    let mut state = opened(|_| {});
    place(&mut state, 700.0, 400.0, Some((1950.0, 80.0)));
    let open = json!({ "id": "fiches", "open": true, "width": 700.0, "height": 400.0,
        "x": 1950.0, "y": 80.0 });
    assert_eq!(saved_cards(&state), open);
    // Not a size: the last one stays.
    place(&mut state, 0.0, f32::NAN, None);
    assert_eq!(saved_cards(&state), open);
    close(&mut state, CARDS);
    let mut closed = open;
    closed["open"] = json!(false);
    assert_eq!(saved_cards(&state), closed);
}

/// A copy of the directory with its window `fiches`, its session state `windows` beside it.
fn with_session(windows: &Json, edit: impl FnOnce(&mut Json)) -> TempDir {
    let dir = directory_with_cards(edit);
    let saved = json!({ "formatVersion": "1", "views": [], "windows": windows });
    std::fs::write(state_file(&dir), saved.to_string()).expect("write");
    dir
}

/// Scenarios "Application fermée avec ses fenêtres" and "Table d'une fenêtre secondaire".
#[test]
fn saved_with_its_windows() {
    let dir = directory_with_cards(|app| app["windows"][0]["content"] = second_table());
    let mut state = reopened(&dir);
    state.prepare();
    // The presentation sorts by name, then by first name: two clicks give the descending order.
    for column in [1, 0, 0] {
        let sort = TableIntent::SortBy { column, add: false };
        send_to_table(&mut state, "liste", sort);
    }
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    state.save_session();
    let saved = saved_json(&dir);
    assert_eq!(saved["windows"][0]["open"], json!(true));
    let views = saved["views"].as_array().expect("views");
    let table = views.iter().find(|view| view["id"] == "liste");
    let sort = &table.expect("the table")["table"]["sort"];
    assert_eq!(*sort, json!([ { "path": "nom", "order": "desc" } ]));
}

/// Scenario "Fenêtre retrouvée".
#[test]
fn window_restored() {
    let saved = json!([ { "id": "fiches", "open": true, "width": 700, "height": 400, "x": 12,
        "y": 34 } ]);
    let dir = with_session(&saved, closed_at_start);
    let state = reopened(&dir);
    let geometry = WindowGeometry {
        width: 700.0,
        height: 400.0,
        position: Some((12.0, 34.0)),
    };
    assert_eq!(cards(&state).geometry, geometry);
}

/// Scenario "Fenêtre fermée retrouvée".
#[test]
fn closed_window_restored() {
    let dir = with_session(&json!([ { "id": "fiches", "open": false } ]), |_| {});
    assert_eq!(open_windows(&reopened(&dir)), [""; 0]);
}

/// Scenarios "Fenêtre nouvelle" and "Fenêtre disparue"; a file written before the windows is read.
#[test]
fn windows_new_and_gone() {
    let saved = json!([ { "id": "carte", "open": false, "width": 300, "height": 300 } ]);
    for saved in [saved, Json::Null] {
        let dir = with_session(&json!([]), |_| {});
        let mut file = json!({ "formatVersion": "1", "window": { "width": 1200, "height": 800 } });
        if !saved.is_null() {
            file["windows"] = saved;
        }
        std::fs::write(state_file(&dir), file.to_string()).expect("write");
        let state = reopened(&dir);
        let window = cards(&state);
        let size = (window.geometry.width, window.geometry.height);
        assert_eq!(size, (600.0, 500.0));
        assert_eq!(state.window().width, 1200.0);
        assert!(state.status_bar().is_none());
    }
}

/// Scenario "Taille illisible"; a size out of the bounds is brought back in them.
#[test]
fn unreadable_size() {
    let size_of = |width: Json| {
        let saved = json!([ { "id": "fiches", "open": true, "width": width, "height": 400 } ]);
        let state = reopened(&with_session(&saved, |_| {}));
        let geometry = cards(&state).geometry;
        (geometry.width, geometry.height)
    };
    assert_eq!(size_of(json!(-5)), (600.0, 500.0));
    assert_eq!(size_of(Json::Null), (600.0, 500.0));
    assert_eq!(size_of(json!(20)), (200.0, 400.0));
}
