//! Tests of the prepared filters of a table (specifications `table-view` and `session-state`), on
//! the ten persons of the directory, of whom three are married and six can be called.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::table::filters::tests::{
    EVERYONE, listed, open_filter, persons, set_bound, set_situation,
};
use crate::table::filters::{Bound, FilterIntent};
use crate::table::{choice_tests, class_tests};
use crate::test_support::{
    declare_prepared_filters, directory_edited, equal, presentation_of, saved_json, send_to_table,
    state_file, table,
};
use crate::tests::label_editor::edit_json;
use crate::{AppState, Intent, TableIntent};

const CALLED: usize = 0;
const MARRIED: usize = 1;
const MARRIED_ONLY: [&str; 3] = ["Dupont", "Durand", "Moreau"];

/// The directory with its prepared filters, `active` being the one chosen at first, and the
/// options `options` of its table.
fn directory(active: &str, options: &Json) -> TempDir {
    directory_edited(|app| {
        declare_prepared_filters(app, active);
        let table = &mut presentation_of(app, "Personne")["table"];
        for (key, value) in options.as_object().expect("options") {
            table[key] = value.clone();
        }
    })
}

fn open(active: &str) -> (TempDir, AppState) {
    let dir = directory(active, &json!({ "columnFilter": true }));
    let state = choice_tests::opened(&dir);
    (dir, state)
}

fn choose(state: &mut AppState, place: Option<usize>) {
    choice_tests::send(state, TableIntent::ChooseFilter(place));
}

fn labels(state: &AppState) -> Vec<&str> {
    let filters = table(state).prepared_filters().iter();
    filters.map(|filter| filter.text()).collect()
}

/// Scenario "Filtre choisi".
#[test]
fn filter_chosen() {
    let (_dir, mut state) = open("");
    assert_eq!(labels(&state), ["Joignables", "Mariés"]);
    assert_eq!(table(&state).chosen_filter(), None);
    assert_eq!(persons(&state).len(), EVERYONE);
    choose(&mut state, Some(MARRIED));
    assert_eq!(persons(&state), MARRIED_ONLY);
    choose(&mut state, Some(CALLED));
    assert_eq!(persons(&state).len(), 6);
    // Past the last one, nothing happens.
    choose(&mut state, Some(2));
    assert_eq!(table(&state).chosen_filter(), Some(CALLED));
    choose(&mut state, None);
    assert_eq!(persons(&state).len(), EVERYONE);
}

/// Scenario "Actif à l'ouverture".
#[test]
fn filter_active_at_first() {
    let (_dir, state) = open("maries");
    assert_eq!(table(&state).chosen_filter(), Some(MARRIED));
    assert_eq!(persons(&state), MARRIED_ONLY);
}

/// Scenarios "Avec les autres filtres" and "Tous les filtres effacés".
#[test]
fn with_the_other_filters() {
    let (_dir, mut state) = open("");
    choose(&mut state, Some(MARRIED));
    open_filter(&mut state, "taille");
    set_bound(&mut state, Bound::From, "1,7");
    assert_eq!(persons(&state), ["Durand", "Moreau"]);
    choice_tests::send(&mut state, TableIntent::SetFilter("mor".to_owned()));
    assert_eq!(persons(&state), ["Moreau"]);

    choice_tests::send(&mut state, TableIntent::Filter(FilterIntent::ClearAll));
    assert_eq!(persons(&state).len(), EVERYONE);
    assert_eq!(table(&state).chosen_filter(), None);
}

/// Scenario "Valeurs d'une colonne": those of a filter already open too.
#[test]
fn values_of_a_column() {
    let (_dir, mut state) = open("");
    open_filter(&mut state, "situation");
    assert_eq!(listed(&state).len(), 6);
    choose(&mut state, Some(MARRIED));
    assert_eq!(listed(&state), [("Marié(e)".to_owned(), 3, true)]);
    let open = table(&state).open_filter().expect("open");
    assert!(open.has_others() && !open.is_active());
}

/// Scenario "Objet modifié".
#[test]
fn object_changed() {
    const WIDOWED: u32 = 4;
    let (_dir, mut state) = open("");
    choose(&mut state, Some(MARRIED));
    set_situation(&mut state, "Durand", WIDOWED);
    assert_eq!(persons(&state), ["Dupont", "Moreau"]);
}

/// Scenario "Liste de plusieurs classes".
#[test]
fn list_of_several_classes() {
    let good = equal("etat", "BON");
    let not_good = json!({ "_type_": "Not", "condition": good });
    let filter = |name: &str, when: &Json| json!({ "name": name, "label": name, "when": when });
    let filters = json!([filter("bons", &good), filter("autres", &not_good)]);
    let (_dir, mut state) = class_tests::open(json!([
        { "class": "Releve", "table": { "preparedFilters": filters } } ]));
    let mut instants = |place| {
        let intent = TableIntent::ChooseFilter(place);
        send_to_table(&mut state, "mesures", intent);
        class_tests::texts(&state, "instant")
    };
    assert_eq!(instants(Some(0)), ["3"]);
    // A gap has no quality that is not good: its class does not have what the condition reads.
    assert_eq!(instants(Some(1)), ["2", "5"]);
    assert_eq!(instants(None).len(), 5);
}

/// Scenario "Langue changée".
#[test]
fn language_changed() {
    let (_dir, mut state) = open("");
    choose(&mut state, Some(MARRIED));
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    state.prepare();
    assert_eq!(labels(&state), ["Can be called", "Married"]);
    assert_eq!(table(&state).chosen_filter(), Some(MARRIED));
    assert_eq!(persons(&state), MARRIED_ONLY);
}

/// Scenario "Condition gardée"; the sort keeps it too.
#[test]
fn condition_evaluated_once() {
    let (_dir, mut state) = open("");
    choose(&mut state, Some(MARRIED));
    for text in ["m", "mo", "mor"] {
        choice_tests::send(&mut state, TableIntent::SetFilter(text.to_owned()));
    }
    let column = choice_tests::position(&state, "taille");
    let sort = TableIntent::SortBy { column, add: false };
    choice_tests::send(&mut state, sort);
    assert_eq!(persons(&state), ["Moreau"]);
    assert_eq!(table(&state).table.prepared.computations, 1);
}

/// Scenario "Compteur d'un filtre préparé".
#[test]
fn counter_with_prepared_filters() {
    let dir = directory("", &json!({ "filter": false, "counter": true }));
    let mut state = choice_tests::opened(&dir);
    assert_eq!(table(&state).counter().as_deref(), Some("10 / 10"));
    choose(&mut state, Some(MARRIED));
    assert_eq!(table(&state).counter().as_deref(), Some("3 / 10"));
}

/// A table without prepared filter has none, and says nothing of them in the session state.
#[test]
fn table_without_prepared_filter() {
    let dir = directory_edited(|_| {});
    let mut state = choice_tests::opened(&dir);
    assert!(table(&state).prepared_filters().is_empty());
    choose(&mut state, Some(0));
    assert_eq!(table(&state).chosen_filter(), None);
    state.save_session();
    assert_eq!(saved_choice(&dir), None);
}

// --- The session state ---

/// The prepared filter that the session state gives for the table.
fn saved_choice(dir: &TempDir) -> Option<Json> {
    saved_json(dir)["views"][0]["table"]
        .get("preparedFilter")
        .cloned()
}

/// Scenario "Filtre préparé" (`session-state`).
#[test]
fn choice_saved() {
    let (dir, mut state) = open("");
    for (place, name) in [(Some(MARRIED), "maries"), (None, "")] {
        choose(&mut state, place);
        state.save_session();
        assert_eq!(saved_choice(&dir), Some(json!(name)));
    }
}

/// Scenario "Filtre préparé restauré"; and "All rows" in the place of the filter active at first.
#[test]
fn choice_restored() {
    for (place, count) in [(Some(CALLED), 6), (None, EVERYONE)] {
        let (dir, mut state) = open("maries");
        choose(&mut state, place);
        state.save_session();
        let state = choice_tests::opened(&dir);
        assert_eq!(table(&state).chosen_filter(), place);
        assert_eq!(persons(&state).len(), count);
    }
}

/// Scenario "Filtre préparé disparu".
#[test]
fn choice_gone() {
    let (dir, mut state) = open("maries");
    choose(&mut state, Some(CALLED));
    state.save_session();
    edit_json(&state_file(&dir), |file| {
        file["views"][0]["table"]["preparedFilter"] = json!("veufs");
    });
    let state = choice_tests::opened(&dir);
    assert_eq!(table(&state).chosen_filter(), Some(MARRIED));
    assert_eq!(persons(&state), MARRIED_ONLY);
}
