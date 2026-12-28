//! Tests of the visibility of the elements of a form (specification `form-view`): the cells
//! shown for the object shown and its working copy, placed among themselves, the empty form,
//! and the values of the hidden fields, kept.

use ortelia_model::value::Value;
use serde_json::json;

use super::*;
use crate::FormIntent;

const VIEW: &str = "proprietes";

/// The directory whose form of `Personne` has the elements `elements`.
fn directory_with_elements(elements: serde_json::Value) -> TempDir {
    directory_edited(|app| *self::elements(app) = elements)
}

/// The cells shown of the form of the view, as `(what, row, col, span)`, groups not opened.
fn shown(state: &AppState) -> Vec<Described> {
    let form = form(state, VIEW);
    let grid = form.form().expect("a form");
    let layout = form.layout().expect("a layout");
    describe(grid, model(state))
        .into_iter()
        .enumerate()
        .filter_map(|(index, (what, ..))| {
            layout
                .placement(index)
                .map(|place| (what, place.row, place.col, place.span))
        })
        .collect()
}

/// `true` if the label `label` is among the cells shown, groups included.
fn label_shown(state: &AppState, label: &str) -> bool {
    crate::test_support::shown_labels(&form(state, VIEW)).contains(&label.to_owned())
}

/// The condition "`nom` has no value": false for every person of the directory.
fn without_name() -> serde_json::Value {
    json!({ "_type_": "Not", "condition": { "_type_": "IsSet", "path": "nom" } })
}

fn field_json(path: &str) -> serde_json::Value {
    json!({ "_type_": "Field", "path": path })
}

/// Scenario "Champ masqué entre deux champs".
#[test]
fn hidden_field_between_two() {
    let dir = directory_with_elements(json!([
        field_json("nom"),
        { "_type_": "Field", "path": "prenom", "visible": without_name() },
        field_json("taille"),
    ]));
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    assert_eq!(
        shown(&state),
        [
            cell("Nom", 0, 0, 1),
            cell("nom:TextField", 0, 1, 1),
            cell("Taille (m)", 1, 0, 1),
            cell("taille:NumberField", 1, 1, 1),
        ]
    );
    let form = form(&state, VIEW);
    let layout = form.layout().expect("layout");
    assert_eq!((layout.placement(2), layout.placement(3)), (None, None));
}

/// Scenario "Groupe masqué": neither the group nor its fields are placed.
#[test]
fn hidden_group() {
    let dir = directory_with_elements(json!([
        { "_type_": "Group", "label": "personne-identite", "visible": without_name(),
          "elements": [ field_json("nom"), field_json("prenom"), field_json("date_naissance") ] },
        field_json("taille"),
    ]));
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    assert_eq!(
        shown(&state),
        [
            cell("Taille (m)", 0, 0, 1),
            cell("taille:NumberField", 0, 1, 1),
        ]
    );
    let form = form(&state, VIEW);
    assert_eq!(form.layout().expect("layout").group(0), None);
    assert!(!label_shown(&state, "Nom"));
}

/// Scenarios "Formulaire vide avec une condition" and "Annuaire au lancement": without object,
/// only the cells with a condition are hidden.
#[test]
fn empty_form_with_a_condition() {
    let dir = directory_edited(|app| {
        let elements = self::elements(app).as_array_mut().expect("elements");
        let notes = elements
            .iter_mut()
            .find(|e| e["path"] == "notes")
            .expect("notes");
        notes["visible"] = json!({ "_type_": "IsSet", "path": "nom" });
    });
    let state = open_dir(&dir);
    assert_eq!(form(&state, VIEW).object(), None);
    assert!(!label_shown(&state, "Notes"));
    for label in ["Nom", "Prénom", "Taille (m)"] {
        assert!(label_shown(&state, label), "{label}");
    }
    // Without condition, every cell of the directory is shown.
    let state = open_directory();
    let form = form(&state, VIEW);
    let (grid, layout) = (form.form().expect("form"), form.layout().expect("layout"));
    assert!((0..grid.cells.len()).all(|index| layout.placement(index).is_some()));
}

/// The directory whose field `notes` is shown only while `contact_autorise` is false: hidden
/// for Dupont, who agrees to be contacted.
fn notes_without_contact() -> TempDir {
    directory_with_elements(json!([
        field_json("nom"),
        field_json("contact_autorise"),
        { "_type_": "Field", "path": "notes", "visible":
          { "_type_": "Compare", "path": "contact_autorise", "op": "EQ", "value": "false" } },
    ]))
}

/// Toggles the check box `contact_autorise` of the view, in the working copy.
fn toggle_contact(state: &mut AppState) {
    let form = form(state, VIEW);
    let field = field(form.form().expect("form"), model(state), "contact_autorise")
        .expect("contact_autorise");
    let intent = form.toggle_intent(field);
    state.dispatch(intent);
    state.prepare();
}

/// Scenarios "Type de base choisi dans le formulaire" and "Annuler rétablit la visibilité", on
/// a check box of the directory: the working copy shows the field before Apply, Cancel hides it
/// again.
#[test]
fn visibility_follows_the_working_copy() {
    let dir = notes_without_contact();
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    assert!(!label_shown(&state, "Notes"));
    toggle_contact(&mut state);
    assert!(label_shown(&state, "Notes"));
    state.dispatch(Intent::form(VIEW, FormIntent::Cancel));
    state.prepare();
    assert!(!label_shown(&state, "Notes"));
}

/// Scenario "Changement par une transaction": a transaction of the document, outside any
/// intent, is seen at the next frame.
#[test]
fn visibility_follows_a_transaction() {
    let dir = directory_with_elements(json!([
        field_json("nom"),
        { "_type_": "Field", "path": "notes", "visible":
          { "_type_": "Compare", "path": "nom", "op": "EQ", "value": "Durand" } },
    ]));
    let mut state = open_dir(&dir);
    let dupont = show(&mut state, "Dupont");
    assert!(!label_shown(&state, "Notes"));
    let document = state.app.as_mut().expect("app").context.document_mut();
    let personne = document.model().class_id("Personne").expect("Personne");
    let nom = document
        .model()
        .class(personne)
        .attribute("nom")
        .expect("nom");
    document
        .edit()
        .set(dupont, nom, Value::Str("Durand"))
        .expect("set");
    state.prepare();
    assert!(label_shown(&state, "Notes"));
}

/// Scenario "Facette masquée après un changement de type de base", on the directory: the value
/// of a field hidden by the copy is kept in the document by Apply.
#[test]
fn hidden_value_kept_by_apply() {
    let dir = directory_with_elements(json!([
        field_json("nom"),
        field_json("contact_autorise"),
        { "_type_": "Field", "path": "notes", "visible":
          { "_type_": "Compare", "path": "contact_autorise", "op": "EQ", "value": "true" } },
    ]));
    let mut state = open_dir(&dir);
    let dupont = show(&mut state, "Dupont");
    let notes_before = value(&state, "notes");
    assert!(label_shown(&state, "Notes"));
    toggle_contact(&mut state);
    assert!(!label_shown(&state, "Notes"));
    state.dispatch(Intent::form(VIEW, FormIntent::Apply));
    state.prepare();
    assert!(!label_shown(&state, "Notes"));
    assert_eq!(value(&state, "notes"), notes_before);
    let store = state.app.as_ref().expect("app").context.document().store();
    let personne = store.model().class_id("Personne").expect("Personne");
    let notes = store
        .model()
        .class(personne)
        .attribute("notes")
        .expect("notes");
    assert_ne!(store.get(dupont, notes), Value::Unset, "notes kept");
}

/// Scenario "Problème d'un champ masqué": the required name, emptied in the copy while its
/// field is hidden, is counted in the banner.
#[test]
fn problem_of_a_hidden_field() {
    let dir = directory_with_elements(json!([
        { "_type_": "Field", "path": "nom", "visible":
          { "_type_": "Compare", "path": "nom", "op": "EQ", "value": "zzz" } },
        field_json("prenom"),
    ]));
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    assert!(!label_shown(&state, "Nom"));
    let view = form(&state, VIEW);
    let nom = field(view.form().expect("form"), model(&state), "nom").expect("nom");
    let intent = view.type_intent(nom, String::new());
    state.dispatch(intent);
    state.prepare();
    let problems = form(&state, VIEW).problems().expect("problems");
    assert_eq!(problems.count, 1);
}

/// Scenario "Frappe dans un champ de texte": a field shown while it has a value stays shown
/// while its text is erased, and is hidden when it is left.
#[test]
fn typing_counts_when_the_field_is_left() {
    let dir = directory_with_elements(json!([
        field_json("nom"),
        { "_type_": "Field", "path": "notes", "visible": { "_type_": "IsSet", "path": "notes" } },
    ]));
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    assert!(label_shown(&state, "Notes"));
    let view = form(&state, VIEW);
    let notes = field(view.form().expect("form"), model(&state), "notes").expect("notes");
    let (intent, attr) = (view.type_intent(notes, String::new()), notes.attr);
    state.dispatch(intent);
    state.prepare();
    assert!(label_shown(&state, "Notes"), "hidden while typing");
    state.dispatch(Intent::form(VIEW, FormIntent::Commit { attr }));
    state.prepare();
    assert!(!label_shown(&state, "Notes"));
}

/// The calendar of a date field hidden by the copy is closed, and does not open again when the
/// field is shown again.
#[test]
fn calendar_of_a_hidden_field_closed() {
    let dir = directory_with_elements(json!([
        field_json("contact_autorise"),
        { "_type_": "Field", "path": "date_naissance", "visible":
          { "_type_": "Compare", "path": "contact_autorise", "op": "EQ", "value": "true" } },
    ]));
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    let open = |state: &AppState| {
        let view = form(state, VIEW);
        let date = field(view.form().expect("form"), model(state), "date_naissance")
            .expect("date_naissance");
        view.calendar(date).is_some()
    };
    let attr = {
        let view = form(&state, VIEW);
        field(view.form().expect("form"), model(&state), "date_naissance")
            .expect("date_naissance")
            .attr
    };
    state.dispatch(Intent::form(VIEW, FormIntent::OpenCalendar { attr }));
    state.prepare();
    assert!(open(&state));
    toggle_contact(&mut state);
    assert!(!label_shown(&state, "Né le"));
    toggle_contact(&mut state);
    assert!(label_shown(&state, "Né le"));
    assert!(!open(&state));
}
