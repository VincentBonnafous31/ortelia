//! The rows added, removed, moved, wrapped and changed of class.

use super::*;

/// Scenario "Condition d'une contrainte neuve".
#[test]
fn condition_of_a_new_constraint() {
    let dir = crate::tests::model_editor::test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::tests::model_editor::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    let created = revision(&state);
    assert!(matches!(
        lines(&state)[..],
        [ContentLine::Empty { depth: 0, .. }]
    ));
    choose_empty(&mut state, "Ou");
    let lines = lines(&state);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(matches!(&lines[0], ContentLine::Row(row) if row.depth == 0));
    assert!(matches!(&lines[1], ContentLine::Add(add) if add.depth == 1));
    assert_eq!(outline(&state), [("Ou".to_owned(), 0)]);
    assert_eq!(revision(&state), created);
    assert!(modified(&state));
}

/// Scenario "Condition retirée".
#[test]
fn condition_removed() {
    let (_dir, mut state) = cycle();
    let not = nth_row(&state, "Non", 0);
    choose_class(&mut state, &not, None);
    assert!(matches!(
        lines(&state)[..],
        [ContentLine::Empty { depth: 0, .. }]
    ));
}

/// Scenarios "Comparaison ajoutée à un `Ou`" and "Ligne retirée".
#[test]
fn comparison_added_then_removed() {
    let (_dir, mut state) = new_constraint("Ou");
    add(&mut state, 0, "Comparaison");
    assert_eq!(
        outline(&state),
        [("Ou".to_owned(), 0), ("Comparaison".to_owned(), 1)]
    );
    assert!(matches!(lines(&state).last(), Some(ContentLine::Add(add)) if add.depth == 1));
    let compare = nth_row(&state, "Comparaison", 0);
    let intent = form(&state, FORM).remove_intent(&content_cell(&state), &compare);
    run(&mut state, intent);
    assert_eq!(outline(&state), [("Ou".to_owned(), 0)]);
    assert!(matches!(lines(&state).last(), Some(ContentLine::Add(_))));
}

/// Scenario "Une seule classe possible".
#[test]
fn single_class_possible() {
    let (_dir, mut state) = new_constraint("Unicité");
    let add = lines(&state)
        .into_iter()
        .find_map(|line| match line {
            ContentLine::Add(add) => Some(add),
            _ => None,
        })
        .expect("button that adds");
    let classes = form(&state, FORM).content_classes(add.reference);
    assert_eq!(classes.len(), 1);
    let intent = form(&state, FORM).add_intent(&content_cell(&state), &add, classes[0].0);
    run(&mut state, intent);
    assert_eq!(
        outline(&state),
        [("Unicité".to_owned(), 0), ("Voisinage".to_owned(), 1)]
    );
}

/// Scenario "Chemin gardé".
#[test]
fn path_kept() {
    let (_dir, mut state) = new_constraint("Comparaison");
    let compare = nth_row(&state, "Comparaison", 0);
    choose_path(&mut state, &compare, "Chemin", "nom");
    let compare = nth_row(&state, "Comparaison", 0);
    choose_class(&mut state, &compare, Some("Valeur renseignée"));
    let is_set = nth_row(&state, "Valeur renseignée", 0);
    assert_eq!(row_values(&state, &is_set), pairs(&[("Chemin", "nom")]));
}

/// Scenario "Conditions gardées".
#[test]
fn conditions_kept() {
    let (_dir, mut state) = bornes();
    let before: Vec<Vec<(String, String)>> = rows(&state)
        .iter()
        .skip(1)
        .map(|row| row_values(&state, row))
        .collect();
    let shape: Vec<(String, usize)> = outline(&state).into_iter().skip(1).collect();
    let or = nth_row(&state, "Ou", 0);
    choose_class(&mut state, &or, Some("Et"));
    let after = outline(&state);
    assert_eq!(after[0], ("Et".to_owned(), 0));
    assert_eq!(after[1..], shape[..]);
    let values: Vec<Vec<(String, String)>> = rows(&state)
        .iter()
        .skip(1)
        .map(|row| row_values(&state, row))
        .collect();
    assert_eq!(values, before);
}

/// Scenario "Comparaison enveloppée".
#[test]
fn comparison_wrapped() {
    let (_dir, mut state) = bornes();
    let compare = nth_row(&state, "Comparaison", 0);
    let values = row_values(&state, &compare);
    choose_class(&mut state, &compare, Some("Non"));
    let all = rows(&state);
    let index = all
        .iter()
        .position(|row| row.depth == 1 && class_text(&state, row) == "Non" && row != &all[1])
        .expect("the new Non");
    let inner = &all[index + 1];
    assert_eq!(class_text(&state, inner), "Comparaison");
    assert_eq!(inner.depth, 2);
    assert_eq!(row_values(&state, inner), values);
}

/// Scenario "Enveloppement non défait".
#[test]
fn wrapping_not_undone() {
    let (_dir, mut state) = cycle();
    let not = nth_row(&state, "Non", 0);
    choose_class(&mut state, &not, Some("Cycle"));
    assert_eq!(outline(&state), [("Cycle".to_owned(), 0)]);
    let cycle = nth_row(&state, "Cycle", 0);
    assert_eq!(row_values(&state, &cycle), pairs(&[("Chemin", "")]));
}

/// Scenario "Condition descendue".
#[test]
fn condition_moved_down() {
    let (_dir, mut state) = bornes();
    let not = nth_row(&state, "Non", 0);
    let intent = form(&state, FORM).move_intent(&content_cell(&state), &not, false);
    run(&mut state, intent);
    let of_or: Vec<String> = rows(&state)
        .iter()
        .filter(|row| row.depth == 1)
        .map(|row| class_text(&state, row))
        .collect();
    assert_eq!(
        of_or,
        ["Comparaison", "Non", "Comparaison d'attributs", "Et"]
    );
    let outline = outline(&state);
    assert_eq!(outline[2], ("Non".to_owned(), 1));
    assert_eq!(outline[3], ("Valeur renseignée".to_owned(), 2));
}
