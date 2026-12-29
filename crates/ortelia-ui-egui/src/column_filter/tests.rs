//! Tests of the drawing of the filters of the columns, without a screen (specification
//! `table-view`), on the directory whose window is its table alone.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, HarnessBuilder, Node};
use ortelia_presentation::{Bound, FilterIntent, TableIntent};
use serde_json::json;

use crate::tests::table_icon::app_with_table;
use crate::tests::{
    Recorder, cell, directory_with, dispatcher_of, table_intents, test_file, type_text,
};

const PERSONS: &str = "annuaire/personnes.json";

/// The names, the situations and the sizes of the persons, whose columns are filtered or not, the
/// intents being applied.
fn persons(filtered: bool) -> Harness<'static, Recorder> {
    persons_in(Harness::builder(), filtered)
}

fn persons_in(builder: HarnessBuilder<Recorder>, filtered: bool) -> Harness<'static, Recorder> {
    let app = app_with_table(json!({ "columnFilter": filtered, "columns": [
        { "path": "nom", "width": 140 }, { "path": "situation", "width": 120 },
        { "path": "taille", "width": 60 } ] }));
    let mut harness = dispatcher_of(
        builder,
        directory_with(&app.to_string(), &test_file(PERSONS)),
    );
    harness.run();
    harness
}

/// The funnel of the header `header`.
fn funnel<'h>(harness: &'h Harness<'_, Recorder>, header: &str) -> Node<'h> {
    harness
        .query_all_by_role_and_label(Role::Button, "Filtrer la colonne")
        .find(|node| node.accesskit_node().value().as_deref() == Some(header))
        .unwrap_or_else(|| panic!("no funnel on {header}"))
}

fn is_full(harness: &Harness<'_, Recorder>, header: &str) -> bool {
    funnel(harness, header).accesskit_node().toggled() == Some(Toggled::True)
}

fn open(harness: &mut Harness<'_, Recorder>, header: &str) {
    funnel(harness, header).click();
    harness.run();
}

fn is_open(harness: &Harness<'_, Recorder>) -> bool {
    harness.query_by_label("Effacer le filtre").is_some()
}

/// The table with the names and the situations filtered, the filter of the latter open.
pub(crate) fn values_open(builder: HarnessBuilder<Recorder>) -> Harness<'static, Recorder> {
    let mut harness = persons_in(builder, true);
    for (header, value) in [("Nom", "Petit"), ("Situation", "Marié(e)")] {
        open(&mut harness, header);
        harness.get_by_role_and_label(Role::CheckBox, value).click();
        harness.run();
    }
    harness
}

/// The table with the filter of the sizes open, and its bounds typed.
pub(crate) fn bounds_open(builder: HarnessBuilder<Recorder>) -> Harness<'static, Recorder> {
    let mut harness = persons_in(builder, true);
    open(&mut harness, "Taille (m)");
    type_text(&mut harness, "1,7");
    let to = harness.get_all_by_role(Role::TextInput).last();
    to.expect("the upper bound").focus();
    harness.run();
    type_text(&mut harness, "haut");
    harness
}

/// The last change of the filters asked.
fn last(harness: &Harness<'_, Recorder>) -> Option<FilterIntent> {
    match table_intents(harness).pop() {
        Some(TableIntent::Filter(intent)) => Some(intent),
        _ => None,
    }
}

/// Scenario "Valeur décochée à l'écran".
#[test]
fn value_unchecked() {
    let mut harness = persons(true);
    assert!(!is_full(&harness, "Situation"));
    open(&mut harness, "Situation");
    harness
        .get_by_role_and_label(Role::CheckBox, "Marié(e)")
        .click();
    harness.run();
    let expected = [
        FilterIntent::Toggle { column: 1 },
        FilterIntent::Keep {
            value: 1,
            kept: false,
        },
    ];
    assert_eq!(table_intents(&harness), expected.map(TableIntent::Filter));
    assert!(is_open(&harness) && is_full(&harness, "Situation"));
    assert!(!is_full(&harness, "Nom"));
    harness.get_by_label("Aucune valeur");

    harness.get_by_label("Effacer le filtre").click();
    harness.run();
    assert!(!is_open(&harness) && !is_full(&harness, "Situation"));
}

/// Scenario "Filtre fermé"; the funnel closes it too.
#[test]
fn filter_closed() {
    let mut harness = persons(true);
    open(&mut harness, "Situation");
    cell(&harness, "Richard").click();
    harness.run();
    let closed = TableIntent::Filter(FilterIntent::Close);
    assert!(table_intents(&harness).contains(&closed));
    assert!(!is_open(&harness));

    open(&mut harness, "Situation");
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(last(&harness), Some(FilterIntent::Close));
    assert!(!is_open(&harness));

    open(&mut harness, "Situation");
    open(&mut harness, "Situation");
    assert_eq!(last(&harness), Some(FilterIntent::Toggle { column: 1 }));
    assert!(!is_open(&harness));
    // From one filter to another.
    open(&mut harness, "Situation");
    open(&mut harness, "Nom");
    assert!(is_open(&harness));
    harness.get_by_role_and_label(Role::CheckBox, "Dupont");
}

/// Scenario "Borne saisie à l'écran": the first field has the focus.
#[test]
fn bound_typed() {
    let mut harness = persons(true);
    open(&mut harness, "Taille (m)");
    type_text(&mut harness, "1,8");
    let from = Bound::From;
    let text = "1,8".to_owned();
    assert_eq!(
        last(&harness),
        Some(FilterIntent::SetBound { bound: from, text })
    );
    assert!(is_open(&harness));
    harness.key_press(Key::Enter);
    harness.run();
    assert!(!is_open(&harness) && is_full(&harness, "Taille (m)"));
    assert!(harness.query_by_label("Dupont").is_none());
    cell(&harness, "Martin");
    // Opened again on the same column, the focus is taken again.
    open(&mut harness, "Taille (m)");
    type_text(&mut harness, "5");
    let text = "1,85".to_owned();
    assert_eq!(
        last(&harness),
        Some(FilterIntent::SetBound { bound: from, text })
    );
}

/// The values searched: only those found are listed; the box of all of them applies to them.
#[test]
fn values_searched() {
    let mut harness = persons(true);
    open(&mut harness, "Nom");
    harness
        .get_by_role_and_label(Role::CheckBox, "(tout)")
        .click();
    harness.run();
    // The box took the focus: the search gets it back.
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    type_text(&mut harness, "du");
    assert!(harness.query_by_label("Petit").is_none());
    harness
        .get_by_role_and_label(Role::CheckBox, "(tout)")
        .click();
    harness.run();
    assert_eq!(last(&harness), Some(FilterIntent::KeepAll { kept: true }));
    harness.key_press(Key::Escape);
    harness.run();
    cell(&harness, "Dupont");
    cell(&harness, "Durand");
}

/// Scenario "Table sans filtre de colonne".
#[test]
fn table_without_funnel() {
    let harness = persons(false);
    let mut funnels = harness.query_all_by_label("Filtrer la colonne");
    assert!(funnels.next().is_none());
}

/// A click on the header, beside the funnel, still sorts.
#[test]
fn header_still_sorts() {
    let mut harness = persons(true);
    harness
        .get_by_role_and_label(Role::ColumnHeader, "Nom")
        .click();
    harness.run();
    let sort = TableIntent::SortBy {
        column: 0,
        add: false,
    };
    assert_eq!(table_intents(&harness), [sort]);
}
