//! The working copy: Apply, Cancel, its problems, and the document changed elsewhere.

use super::*;

/// Scenarios "Valeur saisie dans une ligne" and "Annuler".
#[test]
fn value_typed_in_a_row_then_cancelled() {
    let (_dir, mut state) = bornes();
    let before = revision(&state);
    let compare = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &compare, "Valeur", "-2");
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-2".to_owned())));
    assert_eq!(revision(&state), before);
    assert!(modified(&state));
    // The document keeps its value.
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let value_attr = model
        .class(model.class_id("Compare").expect("Compare"))
        .attribute("value")
        .expect("value");
    let constraint = shown(&state);
    let values: Vec<String> = store
        .descendants(constraint)
        .into_iter()
        .filter(|&obj| store.class_of(obj) == model.class_id("Compare").expect("Compare"))
        .map(|obj| format!("{:?}", store.get(obj, value_attr)))
        .collect();
    assert!(values[0].contains("-1"), "{values:?}");
    form_intent(&mut state, FormIntent::Cancel);
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-1".to_owned())));
    assert!(!modified(&state));
}

/// Scenario "Autre sélection".
#[test]
fn other_selection() {
    let (_dir, mut state) = bornes();
    add(&mut state, 0, "Comparaison");
    let count = rows(&state).len();
    unfold(&mut state, "Classe : Class");
    select(&mut state, "Contrainte : cycleHeritage");
    assert!(state.dialog().is_some());
    assert_eq!(rows(&state).len(), count);
    assert_eq!(nth_row(&state, "Ou", 0).depth, 0);
}

/// Scenario "Nom et condition appliqués ensemble"; the source is modified.
#[test]
fn name_and_condition_applied_together() {
    let dir = crate::tests::model_editor::test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::tests::model_editor::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    let created = revision(&state);
    let name = crate::tests::model_editor::attr(&state, "Constraint", "name");
    crate::tests::model_editor::type_and_leave(&mut state, name, "nomRenseigne");
    choose_empty(&mut state, "Valeur renseignée");
    let is_set = nth_row(&state, "Valeur renseignée", 0);
    choose_path(&mut state, &is_set, "Chemin", "nom");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(revision(&state), created + 1);
    assert!(!modified(&state));
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let constraint = shown(&state);
    assert_eq!(
        format!("{:?}", store.get(constraint, name)),
        format!("{:?}", ortelia_model::value::Value::Str("nomRenseigne"))
    );
    let condition = model
        .class(store.class_of(constraint))
        .reference("condition")
        .expect("condition");
    let [head] = store.children(constraint, condition) else {
        panic!("one condition");
    };
    let is_set_class = model.class_id("IsSet").expect("IsSet");
    assert_eq!(store.class_of(*head), is_set_class);
    let path = model.class(is_set_class).attribute("path").expect("path");
    assert_eq!(
        format!("{:?}", store.get(*head, path)),
        format!("{:?}", ortelia_model::value::Value::Str("nom"))
    );
    assert!(state.is_modified());
    // The rows are read in the document again.
    assert!(
        rows(&state)
            .iter()
            .all(|row| matches!(row.object, crate::form::ContentId::Document(_)))
    );
}

/// Scenario "Valeur parmi construite" (`model-editor`): a condition `In` built in the form,
/// applied, converted back to the declarations of a model file without any compile error.
#[test]
fn value_among_built() {
    use ortelia_model::condition::{InDef, InValueDef};
    let (_dir, mut state) = new_constraint("Valeur parmi");
    let name = crate::tests::model_editor::attr(&state, "Constraint", "name");
    crate::tests::model_editor::type_and_leave(&mut state, name, "peuDEnfants");
    let among = nth_row(&state, "Valeur parmi", 0);
    choose_path(&mut state, &among, "Chemin", "nombre_enfants");
    for value in ["1", "2"] {
        add(&mut state, 0, "Valeur");
        let row = last_row(&state, "Valeur");
        type_in_row(&mut state, &row, "Valeur", value);
    }
    assert_eq!(
        outline(&state),
        [
            ("Valeur parmi".to_owned(), 0),
            ("Valeur".to_owned(), 1),
            ("Valeur".to_owned(), 1)
        ]
    );
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        condition_named(&state, "peuDEnfants"),
        ConditionDef::In(InDef {
            path: "nombre_enfants".to_owned(),
            values: ["1", "2"]
                .map(|value| InValueDef {
                    value: value.to_owned()
                })
                .to_vec(),
        })
    );
    assert!(
        problems(&state)
            .iter()
            .all(|problem| !matches!(problem.kind, ProblemKind::Compile(_))),
        "{:?}",
        problems(&state)
    );
}

/// Scenario "Classe d'une instance".
#[test]
fn class_of_an_instance() {
    let (_dir, mut state) = new_constraint("Instance d'une classe");
    choose_instance_class(&mut state, "Classe : Annuaire");
    let instance = nth_row(&state, "Instance d'une classe", 0);
    assert!(
        row_values(&state, &instance)
            .contains(&("Classe".to_owned(), "Classe : Annuaire".to_owned())),
        "{:?}",
        row_values(&state, &instance)
    );
    form_intent(&mut state, FormIntent::Apply);
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let constraint = shown(&state);
    let condition = model
        .class(store.class_of(constraint))
        .reference("condition")
        .expect("condition");
    let [head] = store.children(constraint, condition) else {
        panic!("one condition");
    };
    let class_ref = model
        .class(store.class_of(*head))
        .reference("class")
        .expect("class");
    let Some(ortelia_model::store::LinkRef::Object(target)) = store.link(*head, class_ref) else {
        panic!("a linked class");
    };
    assert_eq!(store.identifier_of(target), Some("Annuaire"));
}

/// Chooses the class `target` in the list of the first instance row: copies the content.
fn choose_instance_class(state: &mut AppState, target: &str) {
    let instance = nth_row(state, "Instance d'une classe", 0);
    let intent = {
        let shown = form(state, FORM);
        let cell = content_cell(state);
        let scoped = shown.row(&cell, &instance);
        let row_form = shown.row_form(instance.class).expect("row form");
        let link = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Link(link) if link.list() => Some(link),
                _ => None,
            })
            .expect("the list of the class");
        let entry = scoped
            .link_candidates(link)
            .into_iter()
            .find(|entry| entry.text == target)
            .unwrap_or_else(|| panic!("no entry {target}"));
        scoped.link_intent(link, entry.target).expect("intent")
    };
    run(state, intent);
}

/// The target chosen in a row of a draft follows the document, as Apply will resolve it: a later
/// transaction that gives its full name to a second class makes it designate nothing, and the
/// draft is given up, as for a target copied from the document.
#[test]
fn target_of_a_draft_follows_the_document() {
    let (_dir, mut state) = new_constraint("Instance d'une classe");
    choose_instance_class(&mut state, "Classe : Annuaire");
    let class_value = |state: &AppState| {
        let instance = nth_row(state, "Instance d'une classe", 0);
        row_values(state, &instance)
            .into_iter()
            .find(|(label, _)| label == "Classe")
            .map(|(_, value)| value)
    };
    assert_eq!(class_value(&state).as_deref(), Some("Classe : Annuaire"));
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let store = document.store();
        let model = store.model();
        let class = model.class_id("Class").expect("Class");
        let name = model.class(class).attribute("name").expect("name");
        let other = store
            .descendants(document.root())
            .into_iter()
            .find(|&obj| {
                store.class_of(obj) == class && store.identifier_of(obj) != Some("Annuaire")
            })
            .expect("another class");
        let mut edit = document.edit();
        edit.set(other, name, Value::Str("Annuaire")).expect("name");
    }
    state.prepare();
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Contenu modifié ailleurs"
    );
    assert!(!modified(&state));
}

/// Scenario "Contenu non modifié".
#[test]
fn content_not_changed() {
    let (_dir, mut state) = cycle();
    let constraint = shown(&state);
    let store = state.app.as_ref().expect("app").context.document().store();
    let before = store.descendants(constraint);
    let severity = crate::tests::model_editor::attr(&state, "Constraint", "severity");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: severity,
            value: ortelia_model::document::OwnedValue::Enum(1),
        },
    );
    form_intent(&mut state, FormIntent::Apply);
    let document = state.app.as_ref().expect("app").context.document();
    let changes = &document.journal().last().expect("a transaction").changes;
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(document.store().descendants(constraint), before);
}

/// Scenarios "`Ou` sans condition" and "Chemin vide".
#[test]
fn problems_of_a_content() {
    let dir = crate::tests::model_editor::test_data_copy();
    let app = dir.path().join("model-editor/app.json");
    let mut state = crate::tests::model_editor::open_editor_at(&app);
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    let alone = form(&state, FORM).problems().map_or(0, |p| p.count);
    choose_empty(&mut state, "Ou");
    let or = nth_row(&state, "Ou", 0);
    let set = form(&state, FORM).problem_set();
    let list = set
        .row(&content_cell(&state), &or)
        .class_list()
        .expect("problem on Ou");
    assert_eq!(list.severity, Severity::Error);
    // The condition is set, but the `Ou` lacks its conditions: one error for another.
    assert_eq!(set.banner().map_or(0, |p| p.count), alone);
    add(&mut state, 0, "Comparaison");
    let set = form(&state, FORM).problem_set();
    let or = nth_row(&state, "Ou", 0);
    assert_eq!(set.row(&content_cell(&state), &or).class_list(), None);
    let compare = nth_row(&state, "Comparaison", 0);
    let row_set = set.row(&content_cell(&state), &compare);
    let shown = form(&state, FORM);
    let row_form = shown.row_form(compare.class).expect("row form");
    let FormCell::Widget(path) = &row_form.fields[0].cell else {
        panic!("Chemin");
    };
    assert!(row_set.field(path).is_some());
}

/// Scenario "Objet d'un contenu" (`validation`): the comparison made from the cycle keeps
/// its path, but has no value.
#[test]
fn object_of_a_content() {
    let (_dir, mut state) = cycle();
    let cycle = nth_row(&state, "Cycle", 0);
    choose_class(&mut state, &cycle, Some("Comparaison"));
    let compare = nth_row(&state, "Comparaison", 0);
    let shown = form(&state, FORM);
    let row_form = shown.row_form(compare.class).expect("row form");
    let value = row_form
        .fields
        .iter()
        .find_map(|f| match &f.cell {
            FormCell::Widget(widget) if f.label == "Valeur" => Some(widget),
            _ => None,
        })
        .expect("Valeur");
    let set = shown.problem_set();
    assert!(
        set.row(&content_cell(&state), &compare)
            .field(value)
            .is_some()
    );
    let validation = &state.app.as_ref().expect("app").validation;
    assert_eq!(validation.counts().total(), 0);
}

/// Fills the last comparison: its path, its operator and its value (or other path).
fn fill(state: &mut AppState, class: &str, path: &str, op: &str, last: (&str, &str)) {
    let row = last_row(state, class);
    choose_path(state, &row, "Chemin", path);
    let row = last_row(state, class);
    choose_in_row(state, &row, "Opérateur", op);
    let row = last_row(state, class);
    match last.0 {
        "Autre chemin" => choose_path(state, &row, last.0, last.1),
        _ => type_in_row(state, &row, last.0, last.1),
    }
}

/// Scenario "Copie de `bornes`" (`model-editor`): a whole constraint built in the form, applied,
/// saved, and compiled with the same condition as `bornes`.
#[test]
fn copy_of_bornes() {
    let (dir, mut state) = metamodel_in_the_editor();
    create_in(&mut state, "Classe : Feature", "nouvelle-contrainte");
    let name = crate::tests::model_editor::attr(&state, "Constraint", "name");
    crate::tests::model_editor::type_and_leave(&mut state, name, "bornesCopie");
    choose_empty(&mut state, "Ou");
    // The `Ou` has one button that adds until the `Et`, whose own comes first.
    add(&mut state, 0, "Non");
    choose_empty(&mut state, "Valeur renseignée");
    let is_set = last_row(&state, "Valeur renseignée");
    choose_path(&mut state, &is_set, "Chemin", "lowerBound");
    add(&mut state, 0, "Comparaison");
    fill(
        &mut state,
        "Comparaison",
        "upperBound",
        "=",
        ("Valeur", "-1"),
    );
    add(&mut state, 0, "Comparaison d'attributs");
    fill(
        &mut state,
        "Comparaison d'attributs",
        "lowerBound",
        "≤",
        ("Autre chemin", "upperBound"),
    );
    add(&mut state, 0, "Et");
    add(&mut state, 0, "Non");
    choose_empty(&mut state, "Valeur renseignée");
    let is_set = last_row(&state, "Valeur renseignée");
    choose_path(&mut state, &is_set, "Chemin", "upperBound");
    add(&mut state, 0, "Comparaison");
    fill(
        &mut state,
        "Comparaison",
        "lowerBound",
        "≤",
        ("Valeur", "1"),
    );
    form_intent(&mut state, FormIntent::Apply);
    assert!(!modified(&state));
    let constraint = shown(&state);
    {
        let app = state.app.as_ref().expect("app");
        let store = app.context.document().store();
        for obj in store.descendants(constraint) {
            assert_eq!(app.validation.of(obj), [], "{obj:?}");
        }
    }
    state.dispatch(Intent::Save);
    state.prepare();
    let text = std::fs::read_to_string(dir.path().join("model-editor/metamodel.model.json"))
        .expect("the model written");
    let file = ortelia_model::metamodel::ModelFile::parse(&text).expect("parse");
    let model = ortelia_model::metamodel::Model::compile(&[file]).expect("compile");
    let feature = model.class_id("Feature").expect("Feature");
    let condition_of = |name: &str| {
        model
            .constraints_of(feature)
            .find(|c| c.name() == name)
            .map(|c| c.condition().clone())
            .unwrap_or_else(|| panic!("no constraint {name}"))
    };
    assert_eq!(condition_of("bornesCopie"), condition_of("bornes"));
}

/// The objects of class `class` in the content of the constraint shown, in the document.
fn document_objects(state: &AppState, class: &str) -> Vec<ObjectId> {
    let store = state.app.as_ref().expect("app").context.document().store();
    let class = store.model().class_id(class).expect(class);
    store
        .descendants(shown(state))
        .into_iter()
        .filter(|&obj| store.class_of(obj) == class)
        .collect()
}

/// Scenario "Contenu modifié ailleurs": a transaction that changes the copied content gives the
/// draft up, with a dialog; Apply would have brought back the object deleted elsewhere.
#[test]
fn content_changed_elsewhere() {
    let (_dir, mut state) = bornes();
    let compare = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &compare, "Valeur", "-2");
    assert!(modified(&state));
    let [deleted] = document_objects(&state, "CompareAttributes")[..] else {
        panic!("one CompareAttributes");
    };
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let mut edit = document.edit();
        edit.delete(deleted).expect("delete");
    }
    state.prepare();
    assert_eq!(
        state.dialog().expect("dialog").title,
        "Contenu modifié ailleurs"
    );
    assert!(!modified(&state));
    assert!(
        !outline(&state)
            .iter()
            .any(|(c, _)| c == "Comparaison d'attributs")
    );
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-1".to_owned())));
}

/// A transaction outside the copied content keeps the draft, without dialog.
#[test]
fn change_outside_the_content_keeps_the_draft() {
    let (_dir, mut state) = bornes();
    let compare = nth_row(&state, "Comparaison", 0);
    type_in_row(&mut state, &compare, "Valeur", "-2");
    {
        let document = state.app.as_mut().expect("app").context.document_mut();
        let store = document.store();
        let model = store.model();
        let class = model.class_id("Class").expect("Class");
        let name = model.class(class).attribute("name").expect("name");
        let other = store
            .descendants(document.root())
            .into_iter()
            .find(|&obj| store.class_of(obj) == class)
            .expect("a class");
        let mut edit = document.edit();
        edit.set(other, name, Value::Str("Renommee")).expect("name");
    }
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert!(modified(&state));
    let compare = nth_row(&state, "Comparaison", 0);
    assert!(row_values(&state, &compare).contains(&("Valeur".to_owned(), "-2".to_owned())));
}
