//! Tests of the selection of the table view (specification `table-view`): clicks, arrows, sort,
//! filter, objects removed from the document, and the events sent.

use ortelia_config::SortOrder;
use ortelia_model::store::{ObjectId, Position};
use ortelia_service::app::AppContext;

use super::tests::{apply, table};
use super::{TableIntent, TableView};
use crate::broker::{Event, EventKind};
use crate::selection::VisibleRows;
use crate::test_support::{directory, directory_copy, name_of};

/// The name (`nom`) of a person.
fn name(context: &AppContext, obj: ObjectId) -> String {
    name_of(context.document().store(), obj)
}

/// The row shown of the person `nom`.
fn row(table: &TableView, context: &AppContext, nom: &str) -> usize {
    (0..table.rows.len())
        .find(|&r| {
            table
                .shown()
                .object_at(r)
                .is_some_and(|o| name(context, o) == nom)
        })
        .unwrap_or_else(|| panic!("no row {nom}"))
}

/// A click on the row of `nom`, with Ctrl (`toggle`) or Shift (`range`); the event sent.
fn click_with(
    table: &mut TableView,
    context: &AppContext,
    nom: &str,
    toggle: bool,
    range: bool,
) -> Option<Event> {
    let row = row(table, context, nom);
    apply(table, context, TableIntent::ClickRow { row, toggle, range })
}

fn click(table: &mut TableView, context: &AppContext, nom: &str) -> Option<Event> {
    click_with(table, context, nom, false, false)
}

/// The names of the persons selected, shown or hidden, in alphabetical order.
fn selected(table: &TableView, context: &AppContext) -> Vec<String> {
    let mut names: Vec<String> = table
        .selection
        .selected()
        .iter()
        .map(|&o| name(context, o))
        .collect();
    names.sort();
    names
}

/// The rows shown that are highlighted.
fn highlighted(table: &TableView, context: &AppContext) -> Vec<usize> {
    let read = table.read(context.document());
    (0..read.row_count())
        .filter(|&r| read.is_selected(r))
        .collect()
}

/// The names of the objects of a `Select`, in their order.
fn event_names(event: &Event, context: &AppContext) -> Vec<String> {
    assert_eq!(event.kind, EventKind::Select);
    event.objects.iter().map(|&o| name(context, o)).collect()
}

/// The name of the anchor and of the current row.
fn anchor_and_cursor(table: &TableView, context: &AppContext) -> (String, String) {
    let name_of = |obj: Option<ObjectId>| name(context, obj.expect("an object"));
    (
        name_of(table.selection.anchor()),
        name_of(table.selection.cursor()),
    )
}

/// Scenario "Deux clics", and the event of each click.
#[test]
fn two_clicks() {
    let context = directory();
    let mut table = table(&context);
    let event = click(&mut table, &context, "Dupont").expect("an event");
    assert_eq!(event_names(&event, &context), ["Dupont"]);
    click(&mut table, &context, "Martin").expect("an event");
    assert_eq!(selected(&table, &context), ["Martin"]);
    assert_eq!(
        anchor_and_cursor(&table, &context),
        ("Martin".into(), "Martin".into())
    );
}

/// Scenarios "Ajout d'une ligne" and "Retrait d'une ligne" (Ctrl+click).
#[test]
fn ctrl_click() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    click_with(&mut table, &context, "Martin", true, false).expect("an event");
    assert_eq!(selected(&table, &context), ["Dupont", "Martin"]);
    let event = click_with(&mut table, &context, "Dupont", true, false).expect("an event");
    assert_eq!(selected(&table, &context), ["Martin"]);
    assert_eq!(event_names(&event, &context), ["Martin"]);
    // The row added or removed becomes the anchor and the current row.
    assert_eq!(
        anchor_and_cursor(&table, &context),
        ("Dupont".into(), "Dupont".into())
    );
}

/// Scenarios "Plage vers le bas", "Plage vers le haut" and "Plage réduite depuis la même
/// ancre"; with Ctrl and Shift, Shift wins.
#[test]
fn shift_click() {
    let context = directory();
    let range = ["Dupont", "Durand", "Garcia", "Lefebvre"];
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    click_with(&mut table, &context, "Lefebvre", false, true);
    assert_eq!(selected(&table, &context), range);
    assert_eq!(
        anchor_and_cursor(&table, &context),
        ("Dupont".into(), "Lefebvre".into())
    );
    click_with(&mut table, &context, "Durand", false, true);
    assert_eq!(selected(&table, &context), ["Dupont", "Durand"]);

    let mut table = self::table(&context);
    click(&mut table, &context, "Lefebvre");
    click_with(&mut table, &context, "Dupont", true, true);
    assert_eq!(selected(&table, &context), range);
}

/// Scenario "Ancrage caché par le filtre".
#[test]
fn anchor_hidden_by_the_filter() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    apply(
        &mut table,
        &context,
        TableIntent::SetFilter("martin".into()),
    );
    click_with(&mut table, &context, "Martin", false, true);
    assert_eq!(selected(&table, &context), ["Martin"]);
    assert_eq!(
        anchor_and_cursor(&table, &context),
        ("Martin".into(), "Martin".into())
    );
}

/// Scenarios "Flèche bas", "Flèche haut sur la première ligne" and "Sans ligne courante"; the
/// arrow at the end of the table changes nothing. Each move of the current row is counted.
#[test]
fn arrows() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    assert_eq!(table.selection.cursor_moves(), 0);
    let event = apply(&mut table, &context, TableIntent::SelectNext).expect("an event");
    assert_eq!(event_names(&event, &context), ["Durand"]);
    assert_eq!(selected(&table, &context), ["Durand"]);
    assert_eq!(
        anchor_and_cursor(&table, &context),
        ("Durand".into(), "Durand".into())
    );
    assert_eq!(table.selection.cursor_moves(), 1);
    assert_eq!(table.read(context.document()).cursor_row(), Some(2));

    click(&mut table, &context, "Bernard");
    assert_eq!(
        apply(&mut table, &context, TableIntent::SelectPrevious),
        None
    );
    assert_eq!(selected(&table, &context), ["Bernard"]);
    assert_eq!(table.selection.cursor_moves(), 1);

    click(&mut table, &context, "Robert");
    assert_eq!(apply(&mut table, &context, TableIntent::SelectNext), None);
    assert_eq!(selected(&table, &context), ["Robert"]);

    let mut table = self::table(&context);
    apply(&mut table, &context, TableIntent::SelectNext).expect("an event");
    assert_eq!(selected(&table, &context), ["Bernard"]);
    let mut table = self::table(&context);
    apply(&mut table, &context, TableIntent::SelectPrevious).expect("an event");
    assert_eq!(selected(&table, &context), ["Bernard"]);
}

/// Scenario "Nouveau tri": the selection follows its object.
#[test]
fn selection_kept_by_object() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    assert_eq!(highlighted(&table, &context), [1]);
    // Sorted by `prenom` alone, ascending: a click on its header, sorted already after `nom`,
    // would make it descending. Dupont, Marie, is then the ninth.
    table.sort = vec![(table.columns[1].shown, SortOrder::Asc)];
    table.prepare(context.document());
    assert_eq!(selected(&table, &context), ["Dupont"]);
    assert_eq!(
        highlighted(&table, &context),
        [row(&table, &context, "Dupont")]
    );
    assert_eq!(row(&table, &context, "Dupont"), 8);
    // A sort by a click sends nothing either.
    let sort = TableIntent::SortBy {
        column: 0,
        add: false,
    };
    assert_eq!(apply(&mut table, &context, sort), None);
}

/// Scenario "Personne cachée puis montrée", for the table: no event for the filter.
#[test]
fn selected_object_hidden_by_the_filter() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Martin");
    let event = apply(&mut table, &context, TableIntent::SetFilter("dup".into()));
    assert_eq!(event, None);
    assert_eq!(selected(&table, &context), ["Martin"]);
    assert!(highlighted(&table, &context).is_empty());
    assert_eq!(table.read(context.document()).cursor_row(), None);
    apply(&mut table, &context, TableIntent::SetFilter(String::new()));
    assert_eq!(highlighted(&table, &context), [5]);
}

/// Scenario "Deux lignes sélectionnées".
#[test]
fn highlighted_rows() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    click_with(&mut table, &context, "Martin", true, false);
    assert_eq!(highlighted(&table, &context), [1, 5]);
}

/// Scenarios "Plage dans l'ordre du document" and "Clic sur la ligne déjà sélectionnée".
#[test]
fn events_sent() {
    let context = directory();
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    let event = click_with(&mut table, &context, "Lefebvre", false, true).expect("an event");
    // The order of `personnes.json`.
    assert_eq!(
        event_names(&event, &context),
        ["Dupont", "Durand", "Lefebvre", "Garcia"]
    );
    click(&mut table, &context, "Dupont");
    assert_eq!(click(&mut table, &context, "Dupont"), None);
}

/// The context of a copy of the directory, its table, and the persons `Dupont` and `Martin`
/// selected.
fn two_selected() -> (tempfile::TempDir, AppContext, TableView) {
    let dir = directory_copy();
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    let mut table = table(&context);
    click(&mut table, &context, "Dupont");
    click_with(&mut table, &context, "Martin", true, false);
    (dir, context, table)
}

/// Scenarios "Personne supprimée" and "Retrait envoyé": a transaction of the document deletes
/// Dupont, the anchor and current row.
#[test]
fn person_removed() {
    let (_dir, mut context, mut table) = two_selected();
    click_with(&mut table, &context, "Dupont", true, false);
    click_with(&mut table, &context, "Dupont", true, false);
    let dupont = table.selection.anchor().expect("anchor");
    assert_eq!(name(&context, dupont), "Dupont");
    context
        .document_mut()
        .edit()
        .delete(dupont)
        .expect("delete");
    let event = table.prepare(context.document()).expect("an event");
    assert_eq!(event_names(&event, &context), ["Martin"]);
    assert_eq!(selected(&table, &context), ["Martin"]);
    assert_eq!(
        (table.selection.anchor(), table.selection.cursor()),
        (None, None)
    );
    // Nothing changed at the next preparation: no event.
    assert_eq!(table.prepare(context.document()), None);
}

/// Scenario "Liste remplacée": the list of the persons replaced by another one. The new objects
/// get new identifiers: none was selected.
#[test]
fn list_replaced() {
    let (_dir, mut context, mut table) = two_selected();
    let martin = table.selection.anchor().expect("anchor");
    let document = context.document_mut();
    let personne = document.store().class_of(martin);
    let (annuaire, personnes) = document.store().container(martin).expect("container");
    let persons = document.store().children(annuaire, personnes).to_vec();
    let mut edit = document.edit();
    edit.delete_many(&persons).expect("delete");
    edit.create_child(annuaire, personnes, Position::End, personne)
        .expect("create");
    drop(edit);
    let event = table.prepare(context.document()).expect("an event");
    assert!(event.objects.is_empty());
    assert!(table.selection.selected().is_empty());
}

/// A transaction that removes no selected object sends nothing.
#[test]
fn other_person_removed() {
    let (_dir, mut context, mut table) = two_selected();
    let bernard = table.shown().object_at(0).expect("Bernard");
    assert_eq!(name(&context, bernard), "Bernard");
    context
        .document_mut()
        .edit()
        .delete(bernard)
        .expect("delete");
    assert_eq!(table.prepare(context.document()), None);
    assert_eq!(selected(&table, &context), ["Dupont", "Martin"]);
}
