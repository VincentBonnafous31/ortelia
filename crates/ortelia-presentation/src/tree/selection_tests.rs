//! Tests of the selection of the tree view (specification `tree-view`): the mouse, the arrows,
//! the nodes folded over the selection, the objects removed, the events sent and received, on a
//! copy of the directory whose window has a tree view.

use serde_json::json;

use super::TreeIntent;
use super::tests::{
    labels, names, open_directory_tree, open_tree, row, selected, toggle, tree, tree_intent,
    tree_view,
};
use crate::AppState;
use crate::test_support::{click, form, name_of, person};

/// A click on the row `label` of the tree, with Ctrl (`toggle`) or Shift (`range`).
pub(crate) fn click_tree(state: &mut AppState, label: &str, toggle: bool, range: bool) {
    let row = row(state, label);
    tree_intent(state, TreeIntent::ClickRow { row, toggle, range });
}

/// The number of events the tree sent.
fn sent_count(state: &AppState) -> usize {
    tree_view(state).sent.len()
}

/// The labels of the objects of the last event the tree sent, in their order. Only the last:
/// an earlier event may hold an object removed since, which has no label.
fn last_sent(state: &AppState) -> Vec<String> {
    let event = tree_view(state).sent.last().expect("an event");
    names(state, &event.objects)
}

/// The name of the person the form `proprietes` shows.
fn shown(state: &AppState) -> Option<String> {
    let object = form(state, "proprietes").object()?;
    let store = state.app.as_ref().expect("app").context.document().store();
    Some(name_of(store, object))
}

/// The rows highlighted, by their label.
pub(super) fn highlighted(state: &AppState) -> Vec<String> {
    let tree = tree(state);
    (0..tree.row_count())
        .filter(|&row| tree.is_selected(row))
        .map(|row| tree.label(row))
        .collect()
}

/// Scenario "Clic sur une personne".
#[test]
fn click_on_a_person() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Dupont", false, false);
    click_tree(&mut state, "Martin", false, false);
    assert_eq!(selected(&state), ["Martin"]);
}

/// Scenario "Ctrl+clic".
#[test]
fn ctrl_click() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Dupont", false, false);
    click_tree(&mut state, "Annuaire", true, false);
    assert_eq!(selected(&state), ["Annuaire", "Dupont"]);
}

/// Scenario "Plage sur plusieurs profondeurs".
#[test]
fn range_over_depths() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Annuaire", false, false);
    click_tree(&mut state, "Martin", false, true);
    assert_eq!(selected(&state), ["Annuaire", "Dupont", "Martin"]);
}

/// Scenario "Flèche bas depuis l'annuaire".
#[test]
fn arrow_down_from_the_directory() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Annuaire", false, false);
    tree_intent(&mut state, TreeIntent::SelectNext);
    assert_eq!(selected(&state), ["Dupont"]);
    assert_eq!(tree(&state).cursor_row(), Some(2));
}

/// Scenario "Flèche haut sur la racine".
#[test]
fn arrow_up_on_the_root() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Racine", false, false);
    let events = sent_count(&state);
    tree_intent(&mut state, TreeIntent::SelectPrevious);
    assert_eq!(selected(&state), ["Racine"]);
    assert_eq!(sent_count(&state), events);
}

/// Scenario "Droite sur un nœud replié".
#[test]
fn right_on_a_folded_node() {
    let (_dir, mut state) = open_directory_tree();
    toggle(&mut state, "Annuaire");
    click_tree(&mut state, "Annuaire", false, false);
    tree_intent(&mut state, TreeIntent::ExpandOrFirstChild);
    assert!(tree(&state).expanded(1));
    assert_eq!(selected(&state), ["Annuaire"]);
}

/// Scenario "Droite sur un nœud déplié".
#[test]
fn right_on_an_unfolded_node() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Annuaire", false, false);
    tree_intent(&mut state, TreeIntent::ExpandOrFirstChild);
    assert_eq!(selected(&state), ["Dupont"]);
}

/// Scenario "Gauche sur une feuille".
#[test]
fn left_on_a_leaf() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Martin", false, false);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(selected(&state), ["Annuaire"]);
    assert!(tree(&state).expanded(1));
}

/// Scenario "Gauche sur un nœud déplié".
#[test]
fn left_on_an_unfolded_node() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Annuaire", false, false);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert!(!tree(&state).expanded(1));
    assert_eq!(selected(&state), ["Annuaire"]);
}

/// Scenario "Gauche sur le nœud de départ replié"; also from a start object that has a
/// container, the directory.
#[test]
fn left_on_the_folded_start() {
    let (_dir, mut state) = open_directory_tree();
    toggle(&mut state, "Racine");
    click_tree(&mut state, "Racine", false, false);
    let events = sent_count(&state);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(labels(&state), ["Racine"]);
    assert_eq!(selected(&state), ["Racine"]);
    assert_eq!(sent_count(&state), events);

    let (_dir, mut state) = open_tree(
        json!({ "_type_": "Tree", "data": "/annuaire", "expandLevels": 0 }),
        |_| {},
    );
    click_tree(&mut state, "Annuaire", false, false);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert_eq!(selected(&state), ["Annuaire"]);
}

/// Without current row shown, the arrows left and right do nothing.
#[test]
fn left_and_right_without_current_row() {
    let (_dir, mut state) = open_directory_tree();
    tree_intent(&mut state, TreeIntent::ExpandOrFirstChild);
    tree_intent(&mut state, TreeIntent::CollapseOrParent);
    assert!(selected(&state).is_empty());
    assert_eq!(tree(&state).row_count(), 12);
}

/// Scenario "Personne cachée puis montrée".
#[test]
fn person_hidden_then_shown() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Martin", false, false);
    let events = sent_count(&state);
    toggle(&mut state, "Annuaire");
    assert_eq!(selected(&state), ["Martin"]);
    assert!(highlighted(&state).is_empty());
    assert_eq!(sent_count(&state), events);
    assert_eq!(shown(&state).as_deref(), Some("Martin"));
    toggle(&mut state, "Annuaire");
    assert_eq!(highlighted(&state), ["Martin"]);
    assert_eq!(sent_count(&state), events);
}

/// Scenario "Flèche haut après avoir replié": the folded node became the current row.
#[test]
fn arrow_up_after_folding() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Martin", false, false);
    toggle(&mut state, "Annuaire");
    assert_eq!(tree(&state).cursor_row(), Some(1));
    tree_intent(&mut state, TreeIntent::SelectPrevious);
    assert_eq!(selected(&state), ["Racine"]);
}

/// Scenario "Personne supprimée".
#[test]
fn person_deleted() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Dupont", false, false);
    click_tree(&mut state, "Martin", true, false);
    let dupont = person(&state, "Dupont");
    let app = state.app.as_mut().expect("app");
    app.context
        .document_mut()
        .edit()
        .delete(dupont)
        .expect("delete");
    state.prepare();
    assert_eq!(selected(&state), ["Martin"]);
    assert_eq!(last_sent(&state), &["Martin"]);
}

/// Scenario "Plage dans l'ordre de l'arbre".
#[test]
fn range_in_the_order_of_the_tree() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Martin", false, false);
    click_tree(&mut state, "Annuaire", false, true);
    assert_eq!(last_sent(&state), &["Annuaire", "Dupont", "Martin"]);
}

/// The order of the event counts the objects hidden under a folded node.
#[test]
fn order_with_hidden_objects() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Martin", false, false);
    toggle(&mut state, "Annuaire");
    click_tree(&mut state, "Racine", true, false);
    assert_eq!(last_sent(&state), &["Racine", "Martin"]);
}

/// Scenario "Clic sur la ligne déjà sélectionnée".
#[test]
fn click_on_the_selected_row() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Dupont", false, false);
    let events = sent_count(&state);
    click_tree(&mut state, "Dupont", false, false);
    assert_eq!(sent_count(&state), events);
}

/// Scenario "Personne choisie dans la table".
#[test]
fn person_chosen_in_the_table() {
    let (_dir, mut state) = open_directory_tree();
    let moves = tree(&state).cursor_moves();
    click(&mut state, "personnes", "Martin");
    assert_eq!(selected(&state), ["Martin"]);
    assert_eq!(highlighted(&state), ["Martin"]);
    assert_eq!(tree(&state).cursor_moves(), moves);
    assert_eq!(sent_count(&state), 0);
}

/// Scenario "Personne cachée sous l'annuaire replié".
#[test]
fn person_hidden_under_the_folded_directory() {
    let (_dir, mut state) = open_directory_tree();
    toggle(&mut state, "Annuaire");
    click(&mut state, "personnes", "Martin");
    assert_eq!(selected(&state), ["Martin"]);
    assert!(!tree(&state).expanded(1));
    assert!(highlighted(&state).is_empty());
}

/// Scenario "Objet que l'arbre ne montre pas": the root, above the start object.
#[test]
fn object_the_tree_does_not_show() {
    let (_dir, mut state) = open_tree(
        json!({ "_type_": "Tree", "data": "/annuaire", "receive": ["c"] }),
        |app| {
            app["channels"]
                .as_array_mut()
                .expect("channels")
                .push(json!({ "id": "c" }));
        },
    );
    let root = state.app.as_ref().expect("app").context.document().root();
    let dupont = person(&state, "Dupont");
    let app = state.app.as_mut().expect("app");
    let channel = app.broker.channel("c").expect("channel c").clone();
    let event = crate::Event::select(vec![root, dupont]);
    crate::broker::deliver(
        &mut app.layout,
        app.context.document().store(),
        &channel,
        None,
        &event,
    );
    assert_eq!(selected(&state), ["Dupont"]);
    assert_eq!(tree_view(&state).selection.cursor(), Some(dupont));
}

/// Scenario "Deux lignes sélectionnées".
#[test]
fn two_rows_selected() {
    let (_dir, mut state) = open_directory_tree();
    click_tree(&mut state, "Annuaire", false, false);
    click_tree(&mut state, "Martin", true, false);
    let tree = tree(&state);
    let rows: Vec<usize> = (0..tree.row_count())
        .filter(|&row| tree.is_selected(row))
        .collect();
    assert_eq!(rows, [1, 3]);
}

/// Scenario "Objet hors de l'arbre" (`tree-view`): a tree that follows the selection ignores
/// the root, above its start object, and unfolds nothing more for `Dupont`.
#[test]
fn object_outside_the_tree_followed() {
    let (_dir, mut state) = open_tree(
        json!({
            "_type_": "Tree",
            "data": "/annuaire",
            "receive": ["c"],
            "followSelection": true
        }),
        |app| {
            app["channels"]
                .as_array_mut()
                .expect("channels")
                .push(json!({ "id": "c" }));
        },
    );
    assert_eq!(tree(&state).follow(), Some(true));
    let root = state.app.as_ref().expect("app").context.document().root();
    let dupont = person(&state, "Dupont");
    let app = state.app.as_mut().expect("app");
    let channel = app.broker.channel("c").expect("channel c").clone();
    let event = crate::Event::select(vec![root, dupont]);
    crate::broker::deliver(
        &mut app.layout,
        app.context.document().store(),
        &channel,
        None,
        &event,
    );
    state.prepare();
    assert_eq!(selected(&state), ["Dupont"]);
    assert_eq!(highlighted(&state), ["Dupont"]);
    assert_eq!(tree_view(&state).selection.cursor(), Some(dupont));
    assert_eq!(sent_count(&state), 0);
}

/// Scenario "Arbre sans bouton" (`tree-view`).
#[test]
fn tree_without_button() {
    let (_dir, state) = open_directory_tree();
    assert_eq!(tree(&state).follow(), None);
}
