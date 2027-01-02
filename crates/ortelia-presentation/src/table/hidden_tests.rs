//! Tests of a table hidden by a tab (specification `tab-stacks`), on the directory whose table is
//! in a tab stack: its rows are computed when it is shown.

use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;
use serde_json::{Value as Json, json};

use crate::intent::LinkFate;
use crate::test_support::{
    click, directory_edited, directory_with_cards, form, name_of, open_dir, selected_names,
    send_to_table, table_view,
};
use crate::tests::links::confirm;
use crate::{AppState, Intent, TableIntent};

const TABLE: &str = "personnes";

/// The directory whose table and form are in the tabs of `fiches`; `wrap` changes that stack.
fn opened(wrap: impl FnOnce(Json) -> Json) -> AppState {
    open_dir(&directory_edited(|app| {
        let place = &mut app["window"]["content"]["children"][1];
        let views = place["children"].take();
        *place = wrap(json!({ "_type_": "TabStack", "id": "fiches", "children": views }));
    }))
}

/// Shows the tab `tab` of the stack `stack`, then prepares the next frame.
fn show(state: &mut AppState, stack: &str, tab: &str) {
    let (stack, tab) = (stack.into(), tab.into());
    state.dispatch(Intent::ShowTab { stack, tab });
    state.prepare();
}

/// The person `name`, whether the table shows it or not.
fn person(state: &AppState, name: &str) -> ObjectId {
    let store = store(state);
    let class = store.model().class_id("Personne").expect("Personne");
    let annuaire = store.root().expect("the root");
    (store.descendants(annuaire).into_iter())
        .find(|&obj| store.class_of(obj) == class && name_of(store, obj) == name)
        .expect("a person")
}

fn store(state: &AppState) -> &Store {
    let app = state.app.as_ref().expect("the application");
    app.context.document().store()
}

/// Gives the name `new` to the person `name`, out of the interface, then prepares the next frame.
fn rename(state: &mut AppState, name: &str, new: &str) {
    let person = person(state, name);
    state.change_document(|document| {
        let model = document.store().model();
        let nom = model
            .class_id("Personne")
            .and_then(|class| model.class(class).attribute("nom"));
        let edited = document
            .edit()
            .set(person, nom.expect("nom"), Value::Str(new));
        edited.expect("a name");
    });
    state.prepare();
}

fn names(state: &AppState) -> Vec<String> {
    let table = table_view(state, TABLE);
    let name = |row| name_of(store(state), table.object(row).expect("an object"));
    (0..table.row_count()).map(name).collect()
}

fn computations(state: &AppState) -> usize {
    table_view(state, TABLE).table.row_computations()
}

/// Scenarios "Modification pendant que la table est cachée" and "Retour sans modification".
#[test]
fn rows_computed_when_shown() {
    let mut state = opened(|stack| stack);
    send_to_table(&mut state, TABLE, TableIntent::SetFilter("dup".into()));
    let before = computations(&state);
    show(&mut state, "fiches", "proprietes");
    show(&mut state, "fiches", TABLE);
    assert_eq!(names(&state), ["Dupont"]);
    assert_eq!(computations(&state), before);

    show(&mut state, "fiches", "proprietes");
    rename(&mut state, "Martin", "Dupuis");
    rename(&mut state, "Petit", "Duparc");
    assert_eq!(computations(&state), before);
    show(&mut state, "fiches", TABLE);
    assert_eq!(names(&state), ["Duparc", "Dupont", "Dupuis"]);
    assert_eq!(computations(&state), before + 1);
}

/// Scenario "Lignes non calculées" of `secondary-windows`: the table of a window closed since the
/// opening computes its rows when this window opens.
#[test]
fn rows_computed_when_the_window_opens() {
    let mut state = open_dir(&directory_with_cards(|app| {
        let table = app["window"]["content"]["children"][1].take();
        app["window"]["content"] = app["windows"][0]["content"].take();
        app["windows"][0]["content"] = table;
        app["windows"][0]["openAtStart"] = json!(false);
    }));
    rename(&mut state, "Martin", "Dupuis");
    assert_eq!(computations(&state), 0);
    state.dispatch(Intent::window_action("ouvrir-fiches"));
    state.prepare();
    assert_eq!(computations(&state), 1);
    assert!(names(&state).contains(&"Dupuis".to_owned()));
}

/// Scenario "Onglet dans un onglet"; a split in the current tab hides nothing.
#[test]
fn tab_in_a_tab() {
    let mut state = opened(|stack| {
        let empty =
            |id: &str| json!({ "_type_": "View", "id": id, "widget": { "_type_": "Empty" } });
        let split = json!({ "_type_": "Split", "id": "s", "direction": "vertical",
            "children": [ stack, empty("a") ] });
        json!({ "_type_": "TabStack", "id": "dehors", "children": [ split, empty("b") ] })
    });
    let before = computations(&state);
    rename(&mut state, "Martin", "Avril");
    assert_eq!(computations(&state), before + 1);
    assert_eq!(names(&state)[0], "Avril");
    show(&mut state, "dehors", "b");
    rename(&mut state, "Avril", "Zola");
    assert_eq!(computations(&state), before + 1);
    show(&mut state, "dehors", "s");
    assert_eq!(names(&state)[9], "Zola");
}

/// Scenario "Personne supprimée pendant que la table est cachée": the form, which receives the
/// selection of the table, is emptied.
#[test]
fn selection_followed_when_hidden() {
    let mut state = opened(|stack| stack);
    click(&mut state, TABLE, "Martin");
    show(&mut state, "fiches", "proprietes");
    let martin = person(&state, "Martin");
    assert_eq!(form(&state, "proprietes").object(), Some(martin));
    state.change_document(|document| document.edit().delete(martin).expect("deleted"));
    state.prepare();
    assert_eq!(form(&state, "proprietes").object(), None);
}

/// Scenario "Suppression demandée pour une table cachée".
#[test]
fn deletion_in_a_hidden_table() {
    let mut state = opened(|stack| stack);
    click(&mut state, TABLE, "Martin");
    show(&mut state, "fiches", "proprietes");
    // After Martin in the order of the table.
    rename(&mut state, "Bernard", "Mercier");
    state.dispatch(Intent::action(TABLE, "supprimer-personne"));
    confirm(&mut state, LinkFate::Keep);
    show(&mut state, "fiches", TABLE);
    assert_eq!(selected_names(&state, TABLE), ["Mercier"]);
}
