//! Tests of the filters of a table by column (specifications `table-view` and `session-state`), on
//! the ten persons of the directory.

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::*;
use crate::table::choice_tests::{open, position, reopened, send, show, texts};
use crate::table::{choice_tests, class_tests};
use crate::test_support::{
    capture_log, lock_log_tests, person, saved_json, send_to_table, set_person, state_file, table,
    table_view,
};
use crate::tests::label_editor::edit_json;
use crate::{AppState, Intent, TableIntent};

const MARRIED: &str = "Marié(e)";
pub(crate) const EVERYONE: usize = 10;

/// A table of the persons whose columns are filtered.
fn filtered() -> Json {
    let columns = [
        "nom",
        "situation",
        "taille",
        "date_naissance",
        "contact_autorise",
        "inscription",
    ];
    let columns: Vec<Json> = columns.iter().map(|path| json!({ "path": path })).collect();
    json!({ "filter": true, "columnFilter": true, "counter": true, "columnChoice": true,
        "columns": columns })
}

fn open_filtered() -> (TempDir, AppState) {
    open(&filtered())
}

fn ask(state: &mut AppState, intent: FilterIntent) {
    send(state, TableIntent::Filter(intent));
}

/// Opens the filter of the column `name`.
pub(crate) fn open_filter(state: &mut AppState, name: &str) {
    let column = position(state, name);
    ask(state, FilterIntent::Toggle { column });
    assert_eq!(opened(state).column(), column);
}

fn opened(state: &AppState) -> OpenFilterRef<'_> {
    table(state).open_filter().expect("a filter open")
}

fn values(state: &AppState) -> FilterValues<'_> {
    match opened(state).content() {
        FilterContent::Values(values) => values,
        FilterContent::Bounds { .. } | FilterContent::Mixed => panic!("bounds"),
    }
}

fn bounds(state: &AppState) -> ([BoundView<'_>; 2], ValueChoice) {
    match opened(state).content() {
        FilterContent::Bounds { bounds, absent, .. } => (bounds, absent),
        FilterContent::Values(_) | FilterContent::Mixed => panic!("values"),
    }
}

/// The values listed by the filter open, with their numbers of rows and their boxes.
pub(crate) fn listed(state: &AppState) -> Vec<(String, usize, bool)> {
    let values = values(state);
    let choice = |place| {
        let choice = values.value(place).expect("listed");
        (choice.label.unwrap_or_default(), choice.count, choice.kept)
    };
    (0..values.count()).map(choice).collect()
}

/// Checks or unchecks the box of the value `label`, empty for the rows without value.
fn keep(state: &mut AppState, label: &str, kept: bool) {
    let value = listed(state).iter().position(|(text, ..)| text == label);
    let value = value.unwrap_or_else(|| panic!("no value {label}"));
    ask(state, FilterIntent::Keep { value, kept });
}

/// Keeps only the value `label` of the column `name`, then closes its filter.
fn keep_only(state: &mut AppState, name: &str, label: &str) {
    open_filter(state, name);
    ask(state, FilterIntent::KeepAll { kept: false });
    keep(state, label, true);
    ask(state, FilterIntent::Close);
}

pub(crate) fn set_bound(state: &mut AppState, bound: Bound, text: &str) {
    let text = text.to_owned();
    ask(state, FilterIntent::SetBound { bound, text });
}

/// Keeps the sizes from 1,80 m.
fn keep_tall(state: &mut AppState) {
    open_filter(state, "taille");
    set_bound(state, Bound::From, "1,8");
    ask(state, FilterIntent::Close);
}

pub(crate) fn persons(state: &AppState) -> Vec<String> {
    let mut names = texts(state, "nom");
    names.sort();
    names
}

fn is_filtered(state: &AppState, name: &str) -> bool {
    table(state).is_filtered(position(state, name))
}

/// Gives `value` to the attribute `attribute` of the person `name`.
fn set(state: &mut AppState, name: &str, attribute: &str, value: Value<'_>) {
    let obj = person(state, name);
    let context = &mut state.app.as_mut().expect("opened").context;
    set_person(context, obj, attribute, value);
    state.prepare();
}

/// Gives `situation`, a position in its enum, to the person `name`.
pub(crate) fn set_situation(state: &mut AppState, name: &str, situation: u32) {
    set(state, name, "situation", Value::Enum(situation));
}

const CIVIL_UNION: u32 = 2;

// --- The filters together ---

/// Scenario "Deux colonnes filtrées".
#[test]
fn two_columns_filtered() {
    let (_dir, mut state) = open_filtered();
    keep_only(&mut state, "situation", MARRIED);
    open_filter(&mut state, "taille");
    set_bound(&mut state, Bound::From, "1,7");
    assert_eq!(persons(&state), ["Durand", "Moreau"]);
}

/// Scenarios "Filtre de colonne et filtre de texte" and "Tous les filtres effacés".
#[test]
fn filter_of_text_too() {
    let (_dir, mut state) = open_filtered();
    keep_only(&mut state, "situation", MARRIED);
    send(&mut state, TableIntent::SetFilter("dup".to_owned()));
    assert_eq!(persons(&state), ["Dupont"]);
    assert_eq!(table(&state).counter().as_deref(), Some("1 / 10"));

    keep_tall(&mut state);
    assert!(persons(&state).is_empty());
    open_filter(&mut state, "nom");
    assert!(opened(&state).has_others() && !opened(&state).is_active());
    ask(&mut state, FilterIntent::ClearAll);
    assert_eq!(persons(&state).len(), EVERYONE);
    assert_eq!(table(&state).filter(), Some(""));
    assert!(table(&state).open_filter().is_none());
    assert!(!is_filtered(&state, "situation") && !is_filtered(&state, "taille"));
}

/// Scenarios "Colonne filtrée déplacée" and "Colonne filtrée masquée".
#[test]
fn column_moved_then_hidden() {
    let (_dir, mut state) = open_filtered();
    keep_only(&mut state, "situation", MARRIED);
    send(&mut state, TableIntent::MoveColumn { from: 1, to: 0 });
    assert!(table(&state).is_filtered(0) && !table(&state).is_filtered(1));
    assert_eq!(persons(&state).len(), 3);

    open_filter(&mut state, "situation");
    show(&mut state, "situation", false);
    assert_eq!(persons(&state).len(), EVERYONE);
    assert!(table(&state).open_filter().is_none());
    show(&mut state, "situation", true);
    assert_eq!(persons(&state).len(), EVERYONE);
    assert!(!is_filtered(&state, "situation"));
}

/// Scenario "Langue changée".
#[test]
fn language_changed() {
    let (_dir, mut state) = open_filtered();
    keep_only(&mut state, "situation", MARRIED);
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    state.prepare();
    assert_eq!(persons(&state), ["Dupont", "Durand", "Moreau"]);
    open_filter(&mut state, "situation");
    assert_eq!(listed(&state)[1], ("Married".to_owned(), 3, true));
}

/// Scenario "Colonnes sans filtre".
#[test]
fn columns_without_filter() {
    let mut section = filtered();
    section["columnFilter"] = json!(false);
    let (_dir, mut state) = open(&section);
    assert!(!table(&state).has_column_filters());
    ask(&mut state, FilterIntent::Toggle { column: 0 });
    assert!(table(&state).open_filter().is_none());
}

/// Scenario "Compteur d'une colonne filtrée".
#[test]
fn counter_of_a_column_filtered() {
    let mut section = filtered();
    section["filter"] = json!(false);
    let (_dir, mut state) = open(&section);
    assert_eq!(table(&state).counter().as_deref(), Some("10 / 10"));
    keep_only(&mut state, "situation", MARRIED);
    assert_eq!(table(&state).counter().as_deref(), Some("3 / 10"));
}

/// The click on a funnel opens the filter of its column, then closes it, or replaces it.
#[test]
fn one_filter_open() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "nom");
    open_filter(&mut state, "situation");
    let column = position(&state, "situation");
    ask(&mut state, FilterIntent::Toggle { column });
    assert!(table(&state).open_filter().is_none());
    // Without filter open, and past the last column, nothing happens.
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    ask(&mut state, FilterIntent::Toggle { column: 99 });
    assert!(table(&state).open_filter().is_none());
    assert_eq!(persons(&state).len(), EVERYONE);
}

// --- The values ---

/// Scenario "Valeurs proposées".
#[test]
fn values_listed() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "situation");
    let expected = [
        ("Célibataire", 3),
        (MARRIED, 3),
        ("Pacsé(e)", 1),
        ("Divorcé(e)", 1),
        ("Veuf, veuve", 1),
        ("", 1),
    ];
    assert_eq!(
        listed(&state),
        expected.map(|(label, count)| (label.to_owned(), count, true))
    );
    assert_eq!(
        (values(&state).all(), values(&state).search()),
        (Some(true), None)
    );
    assert_eq!(values(&state).value(6), None);
    open_filter(&mut state, "nom");
    assert_eq!(values(&state).search(), Some(""), "ten names");
}

/// Scenarios "Valeur décochée" and "Valeur cochée de nouveau".
#[test]
fn value_left_out() {
    let (_dir, mut state) = open_filtered();
    // Nobody has a civil union any more.
    set_situation(&mut state, "Robert", 0);
    open_filter(&mut state, "situation");
    keep(&mut state, MARRIED, false);
    assert_eq!(values(&state).all(), None);
    assert!(opened(&state).is_active() && !opened(&state).has_others());
    assert_eq!(persons(&state).len(), 7);
    set_situation(&mut state, "Petit", CIVIL_UNION);
    assert!(persons(&state).contains(&"Petit".to_owned()));
    assert!(listed(&state).contains(&("Pacsé(e)".to_owned(), 1, true)));

    keep(&mut state, MARRIED, true);
    assert_eq!(values(&state).all(), Some(true));
    assert!(!is_filtered(&state, "situation"));
}

/// Scenario "Valeur écartée que la liste ne montre pas": it stays out when the values listed are all
/// kept again, as a value never seen stays out of the only ones kept.
#[test]
fn value_hidden_by_another_filter() {
    for (only, hidden) in [(false, "Dupont"), (true, "Moreau")] {
        let (_dir, mut state) = open_filtered();
        open_filter(&mut state, "nom");
        match only {
            true => {
                ask(&mut state, FilterIntent::KeepAll { kept: false });
                keep(&mut state, "Martin", true);
            }
            false => keep(&mut state, "Dupont", false),
        }
        send(&mut state, TableIntent::SetFilter("martin".to_owned()));
        assert_eq!(listed(&state), [("Martin".to_owned(), 1, true)]);
        keep(&mut state, "Martin", false);
        keep(&mut state, "Martin", true);
        assert!(is_filtered(&state, "nom"), "{hidden}");
        send(&mut state, TableIntent::SetFilter(String::new()));
        assert!(!persons(&state).contains(&hidden.to_owned()));
    }
}

/// Scenario "Une seule valeur".
#[test]
fn only_one_value() {
    let (_dir, mut state) = open_filtered();
    set_situation(&mut state, "Robert", 0);
    open_filter(&mut state, "situation");
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    assert_eq!(values(&state).all(), Some(false));
    assert!(persons(&state).is_empty());
    keep(&mut state, MARRIED, true);
    assert_eq!(persons(&state), ["Dupont", "Durand", "Moreau"]);
    set_situation(&mut state, "Dupont", CIVIL_UNION);
    assert_eq!(persons(&state), ["Durand", "Moreau"]);
    // Every value checked again one by one: no filter.
    for (label, _, kept) in listed(&state) {
        if !kept {
            keep(&mut state, &label, true);
        }
    }
    assert!(!is_filtered(&state, "situation"));
    assert_eq!(persons(&state).len(), EVERYONE);
}

/// Scenario "Valeurs laissées par les autres filtres".
#[test]
fn values_left_by_the_others() {
    let (_dir, mut state) = open_filtered();
    keep_only(&mut state, "situation", MARRIED);
    open_filter(&mut state, "nom");
    let names: Vec<String> = listed(&state).into_iter().map(|(name, ..)| name).collect();
    assert_eq!(names, ["Dupont", "Durand", "Moreau"]);
    open_filter(&mut state, "situation");
    assert_eq!(listed(&state).len(), 6);
    // The filter of text counts too, even typed while this one is open.
    send(&mut state, TableIntent::SetFilter("petit".to_owned()));
    assert_eq!(listed(&state), [("Célibataire".to_owned(), 1, false)]);
}

/// Scenario "Valeurs cherchées".
#[test]
fn values_searched() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "nom");
    ask(&mut state, FilterIntent::KeepAll { kept: false });
    ask(&mut state, FilterIntent::Search("DU".to_owned()));
    let found = [
        ("Dupont".to_owned(), 1, false),
        ("Durand".to_owned(), 1, false),
    ];
    assert_eq!(listed(&state), found);
    assert_eq!(
        (values(&state).all(), values(&state).search()),
        (Some(false), Some("DU"))
    );
    ask(&mut state, FilterIntent::KeepAll { kept: true });
    assert_eq!(values(&state).all(), Some(true));
    assert_eq!(persons(&state), ["Dupont", "Durand"]);
}

/// Scenario "Lignes sans valeur"; an empty text is one.
#[test]
fn rows_without_value() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "situation");
    keep(&mut state, "", false);
    assert_eq!(persons(&state).len(), 9);
    assert!(!persons(&state).contains(&"Lefebvre".to_owned()));

    ask(&mut state, FilterIntent::ClearAll);
    set(&mut state, "Petit", "nom", Value::Str(""));
    open_filter(&mut state, "nom");
    assert_eq!(listed(&state).last(), Some(&(String::new(), 1, true)));
}

/// Scenario "Booléens".
#[test]
fn booleans() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "contact_autorise");
    let labels: Vec<String> = listed(&state)
        .into_iter()
        .map(|(label, ..)| label)
        .collect();
    assert_eq!(labels, ["faux", "vrai", ""]);
    keep(&mut state, "faux", false);
    keep(&mut state, "", false);
    let column = position(&state, "contact_autorise");
    let checked = |row| table(&state).cell(row, column).value == Cell::Check(true);
    assert!((0..table(&state).row_count()).all(checked));
    assert_eq!(persons(&state).len(), 6);
}

/// Scenario "Colonne partagée"; the types of `note` differ: its values are listed.
#[test]
fn column_of_several_classes() {
    let table = json!({ "class": "Mesure", "table": { "columnFilter": true } });
    let (_dir, mut state) = class_tests::open(json!([table]));
    let open_filter = |state: &mut AppState, name: &str| {
        let column = class_tests::position(state, "mesures", name);
        let toggle = TableIntent::Filter(FilterIntent::Toggle { column });
        send_to_table(state, "mesures", toggle);
    };
    open_filter(&mut state, "valeur");
    let content = |state: &AppState| {
        let open = table_view(state, "mesures").open_filter().expect("open");
        match open.content() {
            FilterContent::Bounds { absent, .. } => Err(absent.count),
            FilterContent::Values(values) => Ok(values.count()),
            FilterContent::Mixed => panic!("units"),
        }
    };
    assert_eq!(content(&state), Err(2));
    open_filter(&mut state, "note");
    assert_eq!(content(&state), Ok(5), "7, 5, two dates and nothing");
    let leave_out = FilterIntent::Keep {
        value: 4,
        kept: false,
    };
    send_to_table(&mut state, "mesures", TableIntent::Filter(leave_out));
    assert!(!class_tests::texts(&state, "note").contains(&String::new()));
}

// --- The bounds ---

/// Scenarios "Borne basse", "Lignes sans valeur gardées" and "Bornes effacées".
#[test]
fn lower_bound() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "taille");
    assert_eq!(
        bounds(&state).1,
        ValueChoice {
            label: None,
            count: 1,
            kept: true
        }
    );
    set_bound(&mut state, Bound::From, "1,8");
    assert_eq!(persons(&state), ["Martin", "Moreau"]);
    assert!(!bounds(&state).1.kept);
    ask(&mut state, FilterIntent::KeepAbsent { kept: true });
    assert_eq!(persons(&state), ["Lefebvre", "Martin", "Moreau"]);
    ask(&mut state, FilterIntent::Clear);
    assert!(table(&state).open_filter().is_none());

    keep_tall(&mut state);
    open_filter(&mut state, "taille");
    assert_eq!(bounds(&state).0[0].text, "1,8");
    set_bound(&mut state, Bound::From, "");
    assert!(!is_filtered(&state, "taille"));
    assert_eq!(persons(&state).len(), EVERYONE);
}

/// The values are compared as in a condition: a negative zero is equal to zero.
#[test]
fn bound_of_zero() {
    let (_dir, mut state) = open_filtered();
    set(&mut state, "Petit", "taille", Value::Float(-0.0));
    open_filter(&mut state, "taille");
    set_bound(&mut state, Bound::From, "0");
    assert!(persons(&state).contains(&"Petit".to_owned()));
    set_bound(&mut state, Bound::To, "0");
    assert_eq!(persons(&state), ["Petit"]);
}

/// A text searched among the values changes no row: they are not computed again.
#[test]
fn search_keeps_the_rows() {
    let (_dir, mut state) = open_filtered();
    keep_only(&mut state, "nom", "Dupont");
    open_filter(&mut state, "nom");
    let computed = table(&state).table.row_computations();
    ask(&mut state, FilterIntent::Search("du".to_owned()));
    assert_eq!(listed(&state).len(), 2);
    assert_eq!(table(&state).table.row_computations(), computed);
}

/// The rows without value can be left out alone.
#[test]
fn only_absent_left_out() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "taille");
    ask(&mut state, FilterIntent::KeepAbsent { kept: false });
    assert_eq!(persons(&state).len(), 9);
    assert!(is_filtered(&state, "taille"));
    ask(&mut state, FilterIntent::KeepAbsent { kept: true });
    assert!(!is_filtered(&state, "taille"));
}

/// Scenarios "Deux bornes d'une date", "Borne illisible" and "Valeurs extrêmes montrées".
#[test]
fn bounds_of_a_date() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "date_naissance");
    let hints = bounds(&state).0.map(|bound| bound.hint);
    assert_eq!(hints, ["02/06/1969", "14/08/2003"]);
    set_bound(&mut state, Bound::From, "12/03");
    assert!(bounds(&state).0[0].unreadable && !bounds(&state).0[1].unreadable);
    assert_eq!(persons(&state).len(), EVERYONE);
    set_bound(&mut state, Bound::From, "12/03/1985");
    assert!(!bounds(&state).0[0].unreadable);
    set_bound(&mut state, Bound::To, "12/03/1985");
    assert_eq!(persons(&state), ["Dupont"]);
}

/// Scenario "Jour d'une date-heure"; the instant itself is accepted too.
#[test]
fn day_of_a_date_time() {
    let (_dir, mut state) = open_filtered();
    open_filter(&mut state, "inscription");
    set_bound(&mut state, Bound::From, "11/03/2024");
    assert_eq!(persons(&state).len(), 7);
    set_bound(&mut state, Bound::To, "11/03/2024");
    assert_eq!(persons(&state), ["Petit"]);
    let hint = bounds(&state).0[0].hint.to_owned();
    set_bound(&mut state, Bound::To, "");
    set_bound(&mut state, Bound::From, &hint);
    assert!(!bounds(&state).0[0].unreadable, "{hint}");
    assert_eq!(persons(&state).len(), EVERYONE);
}

/// Scenarios "Borne haute d'une date-heure sans secondes" and "Jour dans le format de la colonne".
#[test]
fn bounds_without_seconds() {
    let mut section = filtered();
    section["columns"][5]["format"] = json!("yyyy-MM-dd HH:mm");
    let (_dir, mut state) = open(&section);
    let instant = "2024-03-11T17:20:45.5Z".parse().expect("an instant");
    set(&mut state, "Petit", "inscription", Value::DateTime(instant));
    open_filter(&mut state, "inscription");
    for text in ["2024-03-11 17:20", "2024-03-11", "11/03/2024"] {
        set_bound(&mut state, Bound::To, text);
        assert!(!bounds(&state).0[1].unreadable, "{text}");
        assert_eq!(persons(&state).len(), 4, "{text}");
    }
    // The greatest value shown keeps its own row.
    let greatest = bounds(&state).0[1].hint.to_owned();
    set_bound(&mut state, Bound::To, &greatest);
    assert_eq!(persons(&state).len(), EVERYONE);
    set_bound(&mut state, Bound::From, "2024-03-11 17:21");
    assert_eq!(persons(&state).len(), 6);
}

/// A format that cannot be read back: the bounds are typed in that of the language.
#[test]
fn bounds_of_a_short_format() {
    let mut section = filtered();
    section["columns"][3]["format"] = json!("MMMM yyyy");
    let (_dir, mut state) = open(&section);
    open_filter(&mut state, "date_naissance");
    assert_eq!(bounds(&state).0[0].hint, "02/06/1969");
    set_bound(&mut state, Bound::From, "14/08/2003");
    assert_eq!(persons(&state), ["Lefebvre"]);
}

// --- The session state ---

/// Scenarios "Filtres des colonnes" and "Filtres des colonnes restaurés".
#[test]
fn filters_saved_then_restored() {
    let (dir, mut state) = open_filtered();
    open_filter(&mut state, "situation");
    keep(&mut state, MARRIED, false);
    keep_tall(&mut state);
    assert_eq!(persons(&state), ["Martin"]);
    let state = reopened(&dir, &state, &filtered());
    let table = &saved_json(&dir)["views"][0]["table"];
    assert_eq!(
        table["columns"][1]["filter"],
        json!({ "except": ["MARIE"], "absent": true })
    );
    assert_eq!(table["columns"][2]["filter"], json!({ "from": "1.8" }));
    assert_eq!(table["columns"][0].get("filter"), None);
    assert_eq!(persons(&state), ["Martin"]);
    assert!(is_filtered(&state, "situation") && is_filtered(&state, "taille"));
}

/// The rest of the forms of a filter: the only values kept, both bounds and the rows without value.
#[test]
fn every_form_restored() {
    let (dir, mut state) = open_filtered();
    keep_only(&mut state, "situation", MARRIED);
    open_filter(&mut state, "inscription");
    set_bound(&mut state, Bound::From, "15/01/2024");
    set_bound(&mut state, Bound::To, "14/06/2024");
    ask(&mut state, FilterIntent::KeepAbsent { kept: true });
    let expected = ["Dupont", "Durand", "Moreau"];
    assert_eq!(persons(&state), expected);
    let state = reopened(&dir, &state, &filtered());
    assert_eq!(persons(&state), expected);
    let table = &saved_json(&dir)["views"][0]["table"];
    assert_eq!(
        table["columns"][1]["filter"],
        json!({ "only": ["MARIE"], "absent": false })
    );
    assert_eq!(table["columns"][5]["filter"]["absent"], json!(true));
}

/// Scenario "Filtre de colonne sans son option"; the same for a column now hidden.
#[test]
fn filter_without_its_option() {
    for option in ["columnFilter", "hidden"] {
        let (dir, mut state) = open_filtered();
        keep_only(&mut state, "situation", MARRIED);
        let mut section = filtered();
        match option {
            "hidden" => section["columns"][1][option] = json!(true),
            _ => section[option] = json!(false),
        }
        let state = reopened(&dir, &state, &section);
        assert_eq!(persons(&state).len(), EVERYONE, "{option}");
    }
}

/// Scenario "Borne devenue illisible"; a filter of the other kind is ignored too.
#[test]
fn filter_not_restored() {
    let (dir, mut state) = open_filtered();
    keep_only(&mut state, "nom", "Dupont");
    for saved in [
        json!({ "from": "grand" }),
        json!({ "only": ["1.8"], "absent": false }),
    ] {
        state.save_session();
        edit_json(&state_file(&dir), |file| {
            file["views"][0]["table"]["columns"][2]["filter"] = saved;
        });
        let state = choice_tests::opened(&dir);
        assert!(!is_filtered(&state, "taille"));
        assert_eq!(persons(&state), ["Dupont"]);
    }
}

/// Scenario "Valeurs d'un filtre de colonne" (`session-state`).
#[test]
fn values_not_in_the_log() {
    let _lock = lock_log_tests();
    let (dir, mut state) = open_filtered();
    let ((), log) = capture_log(|| {
        keep_only(&mut state, "nom", "Dupont");
        let state = reopened(&dir, &state, &filtered());
        assert_eq!(persons(&state), ["Dupont"]);
    });
    assert!(log.contains("session state restored"), "{log}");
    assert!(!log.contains("Dupont"), "{log}");
}
