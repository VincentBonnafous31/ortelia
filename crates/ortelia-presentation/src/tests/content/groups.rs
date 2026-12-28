//! A small application: groups, their members (two at most) and their rules (not ordered).

use super::*;

/// Scenario "Formulaire sans objet".
#[test]
fn form_without_object() {
    let dir = groups_app("members");
    let state = open_dir(&dir);
    assert_eq!(form(&state, GROUP).object(), None);
    assert_eq!(lines_of(&state, GROUP), []);
}

/// Scenario "Liste à sa borne supérieure".
#[test]
fn list_at_its_upper_bound() {
    let (_dir, mut state) = group_selected("members", "g");
    let members = rows_of(&state, GROUP);
    assert_eq!(members.len(), 2);
    assert_eq!(add_line(&state).map(|add| add.full), Some(true));
    let intent = form(&state, GROUP).remove_intent(&content_cell_of(&state, GROUP), &members[0]);
    run(&mut state, intent);
    assert_eq!(rows_of(&state, GROUP).len(), 1);
    assert_eq!(add_line(&state).map(|add| add.full), Some(false));
}

/// Scenario "Liste non ordonnée".
#[test]
fn unordered_list() {
    let (_dir, state) = group_selected("rules", "g");
    let rules = rows_of(&state, GROUP);
    assert_eq!(rules.len(), 2);
    assert!(rules.iter().all(|row| row.moves.is_none() && row.removable));
}

/// Scenario "Source en lecture seule": nothing can change, and an intent that would is ignored.
#[test]
fn read_only_source() {
    let (_dir, mut state) = group_selected("members", "f");
    let members = rows_of(&state, GROUP);
    assert_eq!(members.len(), 2);
    assert!(
        members
            .iter()
            .all(|row| row.moves.is_none() && !row.removable)
    );
    assert_eq!(add_line(&state), None);
    let shown = form(&state, GROUP);
    assert!(!shown.content_editable());
    let cell = content_cell_of(&state, GROUP);
    let scoped = shown.row(&cell, &members[0]);
    let row_form = shown.row_form(members[0].class).expect("row form");
    let FormCell::Widget(name) = &row_form.fields[0].cell else {
        panic!("a field");
    };
    assert!(!scoped.field_editable(name));
    let intents = [
        shown.remove_intent(&cell, &members[0]),
        scoped.type_intent(name, "x".into()),
    ];
    for intent in intents {
        run(&mut state, intent);
    }
    assert_eq!(rows_of(&state, GROUP).len(), 2);
    assert!(!form(&state, GROUP).modified());
}

/// Scenario "Objet ajouté à un contenu" (`default-values`).
#[test]
fn object_added_to_a_content() {
    let (_dir, mut state) = group_selected("rules", "g");
    let before = revision(&state);
    let add = add_line(&state).expect("button that adds");
    let regle = form(&state, GROUP).content_classes(add.reference)[0].0;
    let intent = form(&state, GROUP).add_intent(&content_cell_of(&state, GROUP), &add, regle);
    run(&mut state, intent);
    let rules = rows_of(&state, GROUP);
    assert_eq!(rules.len(), 3);
    let values = row_values_of(&state, GROUP, &rules[2]);
    assert!(
        values.contains(&("Actif".to_owned(), "Some(true)".to_owned()))
            || values.iter().any(|(_, v)| v == "Some(true)"),
        "{values:?}"
    );
    assert_eq!(revision(&state), before);
    assert!(form(&state, GROUP).modified());
}
