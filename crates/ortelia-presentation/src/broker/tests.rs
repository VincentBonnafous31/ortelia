//! Tests of the broker (specification `event-broker`), and of the selection received by a
//! table or a form (`table-view`, `form-view`): applications of the persons whose views send
//! and receive channels.

use tempfile::TempDir;

use super::*;
use crate::test_support::{
    annuaire, capture_log, click, click_with, directory_edited, form, layout, lock_log_tests,
    name_of, open_dir, open_directory, person, selected_names,
};
use crate::{AppState, Intent, TableIntent};

/// A table of the persons, sending on `send` if given, and receiving `receive`, as JSON.
fn table(id: &str, send: Option<&str>, receive: &[&str]) -> serde_json::Value {
    let mut widget = serde_json::json!({
        "_type_": "Table", "data": "/annuaire/personnes", "receive": receive
    });
    if let Some(send) = send {
        widget["send"] = send.into();
    }
    serde_json::json!({ "_type_": "View", "id": id, "widget": widget })
}

/// A form of `Personne` receiving `receive`, as JSON.
fn form_view(id: &str, receive: &[&str]) -> serde_json::Value {
    serde_json::json!({ "_type_": "View", "id": id,
        "widget": { "_type_": "Form", "class": "Personne", "receive": receive } })
}

/// The directory whose window is a split of `views`, with the channels `channels`, opened and
/// prepared. The folder is returned with the state: it is removed when dropped.
fn open(channels: &[&str], views: Vec<serde_json::Value>) -> (TempDir, AppState) {
    let channels: Vec<serde_json::Value> = channels
        .iter()
        .map(|id| serde_json::json!({ "id": id }))
        .collect();
    let dir = directory_edited(|app| {
        app["channels"] = channels.into();
        app["window"]["content"] = serde_json::json!({
            "_type_": "Split", "id": "principal", "direction": "horizontal", "children": views
        });
    });
    let state = open_dir(&dir);
    assert!(state.dialog().is_none(), "{:?}", state.open_errors());
    (dir, state)
}

/// The name (`nom`) of the person shown by the form `id`; `None` without object.
fn shown(state: &AppState, id: &str) -> Option<String> {
    let object = form(state, id).object()?;
    let store = state.app.as_ref().expect("app").context.document().store();
    Some(name_of(store, object))
}

/// The number of events received by the view `id`.
fn received(state: &AppState, id: &str) -> usize {
    layout(state)
        .view(id)
        .unwrap_or_else(|| panic!("no view {id}"))
        .received
}

/// The directory, with a second table `temoin` that receives the channel `personne` of the
/// table `personnes`: its selection shows the objects of the events.
fn directory_with_witness() -> (TempDir, AppState) {
    open(
        &["personne"],
        vec![
            table("personnes", Some("personne"), &[]),
            form_view("proprietes", &["personne"]),
            table("temoin", None, &["personne"]),
        ],
    )
}

/// Scenarios "Personne sélectionnée" and "Sélection effacée".
#[test]
fn generic_event() {
    let (_dir, mut state) = directory_with_witness();
    click(&mut state, "personnes", "Dupont");
    assert_eq!(selected_names(&state, "temoin"), ["Dupont"]);
    assert_eq!(shown(&state, "proprietes").as_deref(), Some("Dupont"));
    click_with(&mut state, "personnes", "Dupont", true, false);
    assert!(selected_names(&state, "temoin").is_empty());
    assert_eq!(shown(&state, "proprietes"), None);
    assert_eq!(received(&state, "temoin"), 2);
}

/// Scenario "Deux couples maître-détail indépendants".
#[test]
fn two_independent_master_details() {
    let (_dir, mut state) = open(
        &["c1", "c2"],
        vec![
            table("a", Some("c1"), &[]),
            table("b", Some("c2"), &[]),
            form_view("fa", &["c1"]),
            form_view("fb", &["c2"]),
        ],
    );
    click(&mut state, "a", "Dupont");
    click(&mut state, "b", "Martin");
    assert_eq!(shown(&state, "fa").as_deref(), Some("Dupont"));
    assert_eq!(shown(&state, "fb").as_deref(), Some("Martin"));
}

/// Scenario "Émetteur exclu".
#[test]
fn sender_excluded() {
    let (_dir, mut state) = open(
        &["c"],
        vec![table("a", Some("c"), &["c"]), table("b", Some("c"), &["c"])],
    );
    click(&mut state, "a", "Dupont");
    assert_eq!(received(&state, "b"), 1);
    assert_eq!(received(&state, "a"), 0);
}

/// Scenario "Formulaire de deux tables".
#[test]
fn form_of_two_tables() {
    let (_dir, mut state) = open(
        &["c1", "c2"],
        vec![
            table("a", Some("c1"), &[]),
            table("b", Some("c2"), &[]),
            form_view("f", &["c1", "c2"]),
        ],
    );
    click(&mut state, "a", "Dupont");
    assert_eq!(shown(&state, "f").as_deref(), Some("Dupont"));
    click(&mut state, "b", "Martin");
    assert_eq!(shown(&state, "f").as_deref(), Some("Martin"));
}

/// Scenario "Deux tables synchronisées": `b` applies the event and sends nothing back.
#[test]
fn two_synchronized_tables() {
    let (_dir, mut state) = open(
        &["c"],
        vec![
            table("a", Some("c"), &["c"]),
            table("b", Some("c"), &["c"]),
            form_view("f", &["c"]),
        ],
    );
    click(&mut state, "a", "Dupont");
    state.prepare();
    assert_eq!(selected_names(&state, "b"), ["Dupont"]);
    assert_eq!(received(&state, "f"), 1);
    assert_eq!(received(&state, "a"), 0);
}

/// Scenario "Pas de relais entre canaux".
#[test]
fn no_relay_between_channels() {
    let (_dir, mut state) = open(
        &["c1", "c2"],
        vec![
            table("a", Some("c1"), &[]),
            table("b", Some("c2"), &["c1"]),
            form_view("f", &["c2"]),
        ],
    );
    click(&mut state, "a", "Dupont");
    state.prepare();
    assert_eq!(selected_names(&state, "b"), ["Dupont"]);
    assert_eq!(shown(&state, "f"), None);
    assert_eq!(received(&state, "f"), 0);
}

/// Scenario "Personne montrée sans attendre une image": no preparation between the intent and
/// the reading.
#[test]
fn immediate_delivery() {
    let mut state = open_directory();
    click(&mut state, "personnes", "Dupont");
    assert_eq!(shown(&state, "proprietes").as_deref(), Some("Dupont"));
}

/// Scenario "Table sans canal d'envoi".
#[test]
fn table_without_channel() {
    let (_dir, mut state) = open(
        &["personne"],
        vec![
            table("personnes", None, &[]),
            form_view("proprietes", &["personne"]),
        ],
    );
    click(&mut state, "personnes", "Dupont");
    assert_eq!(selected_names(&state, "personnes"), ["Dupont"]);
    assert_eq!(shown(&state, "proprietes"), None);
    assert_eq!(received(&state, "proprietes"), 0);
}

/// Scenario "Table synchronisée" (`table-view`): the rows of `b` are highlighted.
#[test]
fn synchronized_table() {
    let (_dir, mut state) = open(
        &["c"],
        vec![table("a", Some("c"), &[]), table("b", None, &["c"])],
    );
    click(&mut state, "a", "Dupont");
    click_with(&mut state, "a", "Martin", true, false);
    state.prepare();
    // `selected_names` reads the highlighting of the rows shown.
    assert_eq!(selected_names(&state, "b"), ["Dupont", "Martin"]);
}

/// Scenario "Objet hors de la liste" (`table-view`).
#[test]
fn object_out_of_the_list() {
    let (_dir, mut state) = open(
        &["c"],
        vec![table("a", Some("c"), &[]), table("b", None, &["c"])],
    );
    let event = Event::select(vec![annuaire(&state), person(&state, "Dupont")]);
    state.publish_on("c", &event);
    assert_eq!(selected_names(&state, "b"), ["Dupont"]);
}

/// Scenario "Personne cachée puis montrée" (`table-view`), with the form of the directory.
#[test]
fn selected_person_hidden_by_the_filter() {
    let mut state = open_directory();
    click(&mut state, "personnes", "Martin");
    let filter = |text: &str| Intent::table("personnes", TableIntent::SetFilter(text.into()));
    state.dispatch(filter("dup"));
    state.prepare();
    assert!(selected_names(&state, "personnes").is_empty());
    assert_eq!(shown(&state, "proprietes").as_deref(), Some("Martin"));
    assert_eq!(received(&state, "proprietes"), 1);
    state.dispatch(filter(""));
    state.prepare();
    assert_eq!(selected_names(&state, "personnes"), ["Martin"]);
}

/// One line of log per event, at the level `DEBUG`: its channel, its source, its kind and the
/// number of its objects, without identifier of object nor value of data.
#[test]
fn event_logged_without_data() {
    let _lock = lock_log_tests();
    let mut state = open_directory();
    let ((), log) = capture_log(|| click(&mut state, "personnes", "Dupont"));
    let line = log
        .lines()
        .find(|line| line.contains("event sent"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(line.contains("DEBUG"), "{line}");
    for expected in [
        "channel=personne",
        "source=personnes",
        "Select",
        "objects=1",
    ] {
        assert!(line.contains(expected), "{line}");
    }
    assert!(
        !log.contains("Dupont") && !log.contains("ObjectId"),
        "{log}"
    );
}
