//! Tests of the edition in a form (specifications `form-editing` and `date-picker`, and the
//! values of the copy of `form-view`): the working copy, the texts typed, Apply and Cancel, the
//! dialog of the unapplied changes, and the calendar.

use jiff::civil::Date;
use ortelia_model::document::Change;
use ortelia_model::value::Value;

use super::*;
use crate::test_support::{describe_children, presentation_of, row_of, selected_names, table};
use crate::{CalendarDay, CalendarViewModel, FormIntent, OwnedValue, Resolution};

const VIEW: &str = "proprietes";

/// The attribute `name` of `Personne`.
fn attr(state: &AppState, name: &str) -> AttrId {
    let model = model(state);
    let personne = model.class_id("Personne").expect("Personne");
    model.class(personne).attribute(name).expect(name)
}

/// The field of the attribute `name` of the form of the view.
fn field_of<'a>(state: &'a AppState, name: &str) -> &'a FieldCell {
    let form = form(state, VIEW).form().expect("a form");
    field(form, model(state), name).unwrap_or_else(|| panic!("no {name}"))
}

/// Applies an intent of the form of the view, then prepares the next frame.
fn form_intent(state: &mut AppState, intent: FormIntent) {
    state.dispatch(Intent::form(VIEW, intent));
    state.prepare();
}

/// Types `text` in the field of `name`.
fn type_in(state: &mut AppState, name: &str, text: &str) {
    let attr = attr(state, name);
    form_intent(
        state,
        FormIntent::Type {
            attr,
            text: text.to_owned(),
            format: None,
        },
    );
}

/// Types `text` in the field of `name`, then leaves the field.
fn type_and_leave(state: &mut AppState, name: &str, text: &str) {
    type_in(state, name, text);
    let attr = attr(state, name);
    form_intent(state, FormIntent::Commit { attr });
}

/// The value of `name` in the working copy: changed, else that of the document.
fn copy(state: &AppState, name: &str) -> OwnedValue {
    let shown = form(state, VIEW);
    OwnedValue::from(shown.copy_value(attr(state, name)))
}

/// The value of `name` of `obj` in the document.
fn stored(state: &AppState, obj: ObjectId, name: &str) -> OwnedValue {
    let store = state.app.as_ref().expect("app").context.document().store();
    OwnedValue::from(store.get(obj, attr(state, name)))
}

fn revision(state: &AppState) -> u64 {
    state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision()
}

fn modified(state: &AppState) -> bool {
    form(state, VIEW).modified()
}

fn date(text: &str) -> Date {
    text.parse().expect("date")
}

// --- The working copy ---

/// Scenario "Modification non appliquée".
#[test]
fn change_not_applied() {
    let mut state = showing("Dupont");
    let dupont = person(&state, "Dupont");
    let before = revision(&state);
    type_in(&mut state, "prenom", "Marie-Anne");
    assert_eq!(value(&state, "prenom"), text("Marie-Anne"));
    assert_eq!(
        stored(&state, dupont, "prenom"),
        OwnedValue::Str("Marie".into())
    );
    assert_eq!(revision(&state), before);
}

/// Scenario "Copie d'un nouvel objet".
#[test]
fn copy_of_a_new_object() {
    let mut state = showing("Dupont");
    click(&mut state, "personnes", "Martin");
    assert_eq!(state.dialog(), None);
    assert_eq!(value(&state, "nom"), text("Martin"));
}

/// Scenario "Champ modifié dans la copie" (`form-view`), on a copy of the directory.
#[test]
fn field_changed_in_the_copy() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    let dupont = show(&mut state, "Dupont");
    type_in(&mut state, "prenom", "Anne");
    let (prenom, nom) = (attr(&state, "prenom"), attr(&state, "nom"));
    let document = state.app.as_mut().expect("app").context.document_mut();
    let mut edit = document.edit();
    edit.set(dupont, prenom, Value::Str("Marie-Anne"))
        .expect("set");
    edit.set(dupont, nom, Value::Str("Durand")).expect("set");
    drop(edit);
    state.prepare();
    assert_eq!(value(&state, "prenom"), text("Anne"));
    assert_eq!(value(&state, "nom"), text("Durand"));
}

/// Scenario "Annuaire au lancement" (`form-editing`): nothing to edit without object.
#[test]
fn form_without_object() {
    let mut state = open_directory();
    assert!(!form(&state, VIEW).editable());
    assert!(!modified(&state));
    type_in(&mut state, "prenom", "Anne");
    let shown = form(&state, VIEW);
    assert!(shown.view.edits.is_empty());
    assert!(!shown.modified());
    assert_eq!(value(&state, "prenom"), text(""));
}

// --- The texts typed ---

/// Scenarios "Prénom saisi", "Notes sur deux lignes" and "Prénom vidé".
#[test]
fn texts_typed() {
    let mut state = showing("Dupont");
    type_in(&mut state, "prenom", "Marie-Anne");
    assert_eq!(copy(&state, "prenom"), OwnedValue::Str("Marie-Anne".into()));
    type_in(&mut state, "notes", "Ligne 1\nLigne 2");
    assert_eq!(
        copy(&state, "notes"),
        OwnedValue::Str("Ligne 1\nLigne 2".into())
    );
    assert_eq!(value(&state, "notes"), text("Ligne 1\nLigne 2"));
    type_in(&mut state, "prenom", "");
    assert_eq!(copy(&state, "prenom"), OwnedValue::Unset);
    assert_eq!(value(&state, "prenom"), text(""));
}

/// Scenarios "Taille saisie avec un point", "Date saisie dans le motif du champ" and "Nombre
/// d'enfants vidé".
#[test]
fn texts_read_when_leaving_the_field() {
    let mut state = showing("Dupont");
    type_in(&mut state, "taille", "1.7");
    // Kept as typed while the field has the focus.
    assert_eq!(value(&state, "taille"), text("1.7"));
    assert_eq!(copy(&state, "taille"), OwnedValue::Float(1.68));
    let taille = attr(&state, "taille");
    form_intent(&mut state, FormIntent::Commit { attr: taille });
    assert_eq!(copy(&state, "taille"), OwnedValue::Float(1.7));
    assert_eq!(value(&state, "taille"), text("1,7"));

    type_and_leave(&mut state, "date_naissance", "3 avril 1990");
    assert_eq!(
        copy(&state, "date_naissance"),
        OwnedValue::Date(date("1990-04-03"))
    );
    assert_eq!(value(&state, "date_naissance"), text("3 avril 1990"));

    type_and_leave(&mut state, "nombre_enfants", "");
    assert_eq!(copy(&state, "nombre_enfants"), OwnedValue::Unset);
    assert_eq!(value(&state, "nombre_enfants"), text(""));
}

/// Scenarios "Lettres dans un nombre" and "Date impossible".
#[test]
fn unreadable_texts() {
    let mut state = showing("Dupont");
    type_and_leave(&mut state, "nombre_enfants", "abc");
    assert_eq!(value(&state, "nombre_enfants"), text("2"));
    assert_eq!(copy(&state, "nombre_enfants"), OwnedValue::Int(2));
    type_and_leave(&mut state, "date_naissance", "31 février 1990");
    assert_eq!(value(&state, "date_naissance"), text("12 mars 1985"));
    assert!(!modified(&state));
}

/// A text typed in another field first reads the text being typed.
#[test]
fn typing_in_another_field() {
    let mut state = showing("Dupont");
    type_in(&mut state, "nombre_enfants", "4");
    type_in(&mut state, "taille", "1,9");
    assert_eq!(copy(&state, "nombre_enfants"), OwnedValue::Int(4));
    assert_eq!(value(&state, "taille"), text("1,9"));
    // The commit of a field that is not the one being typed changes nothing.
    let nom = attr(&state, "nom");
    form_intent(&mut state, FormIntent::Commit { attr: nom });
    assert_eq!(value(&state, "taille"), text("1,9"));
    assert_eq!(copy(&state, "taille"), OwnedValue::Float(1.68));
}

/// Scenarios "Contact retiré" and "Case indéterminée".
#[test]
fn check_box() {
    let mut state = showing("Dupont");
    let intent = form(&state, VIEW).toggle_intent(field_of(&state, "contact_autorise"));
    state.dispatch(intent);
    assert_eq!(copy(&state, "contact_autorise"), OwnedValue::Bool(false));
    assert_eq!(
        value(&state, "contact_autorise"),
        FieldValue::Check(Some(false))
    );
    let intent = form(&state, VIEW).toggle_intent(field_of(&state, "contact_autorise"));
    state.dispatch(intent);
    assert_eq!(
        value(&state, "contact_autorise"),
        FieldValue::Check(Some(true))
    );
    // Back to the value of the object: no longer a change.
    assert!(!modified(&state));

    let dir = directory_with(&test_file("annuaire/app.json"), &one_person(""));
    let mut state = open_dir(&dir);
    show(&mut state, "Seul");
    let intent = form(&state, VIEW).toggle_intent(field_of(&state, "contact_autorise"));
    state.dispatch(intent);
    assert_eq!(copy(&state, "contact_autorise"), OwnedValue::Bool(true));
}

/// Scenarios "Situation changée", "Situation retirée" and "Bouton radio".
#[test]
fn literal_chosen() {
    let mut state = showing("Dupont");
    let intent = form(&state, VIEW).choose_intent(field_of(&state, "situation"), Some(2));
    state.dispatch(intent);
    assert_eq!(copy(&state, "situation"), OwnedValue::Enum(2));
    assert_eq!(value(&state, "situation"), choice(Some(2), "Pacsé(e)"));
    let intent = form(&state, VIEW).choose_intent(field_of(&state, "situation"), None);
    state.dispatch(intent);
    assert_eq!(copy(&state, "situation"), OwnedValue::Unset);
    assert_eq!(value(&state, "situation"), choice(None, ""));

    let dir = directory_edited_with(
        |app| elements(app)[4]["widget"] = serde_json::json!({ "_type_": "RadioGroup" }),
        &test_file("annuaire/personnes.json"),
    );
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    let intent = form(&state, VIEW).choose_intent(field_of(&state, "situation"), Some(4));
    state.dispatch(intent);
    assert_eq!(copy(&state, "situation"), OwnedValue::Enum(4));
    assert_eq!(value(&state, "situation"), choice(Some(4), "Veuf, veuve"));
}

/// Scenarios "Boutons grisés sans modification", "Boutons actifs pendant une saisie" and
/// "Retour à la valeur de l'objet".
#[test]
fn buttons_apply_and_cancel() {
    let mut state = showing("Dupont");
    assert!(form(&state, VIEW).editable());
    assert!(!modified(&state));
    type_in(&mut state, "nombre_enfants", "3");
    assert!(modified(&state));
    // The same text as the value: not a change.
    type_in(&mut state, "nombre_enfants", "2");
    assert!(!modified(&state));
    type_in(&mut state, "prenom", "Marie-Anne");
    assert!(modified(&state));
    type_in(&mut state, "prenom", "Marie");
    assert!(!modified(&state));
}

/// Scenario "Format de date non réversible" (`form-view`).
#[test]
fn date_pattern_not_reversible() {
    let dir = directory_edited(|app| {
        elements(app)[0]["elements"][2]["widget"]["format"] = serde_json::json!("MMMM yyyy");
    });
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    assert_eq!(value(&state, "date_naissance"), text("12/03/1985"));
    type_and_leave(&mut state, "date_naissance", "3/4/1990");
    assert_eq!(
        copy(&state, "date_naissance"),
        OwnedValue::Date(date("1990-04-03"))
    );
}

// --- Apply and Cancel ---

/// Scenario "Prénom appliqué".
#[test]
fn first_name_applied() {
    let mut state = showing("Dupont");
    let dupont = person(&state, "Dupont");
    let before = revision(&state);
    type_in(&mut state, "prenom", "Marie-Anne");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        stored(&state, dupont, "prenom"),
        OwnedValue::Str("Marie-Anne".into())
    );
    assert_eq!(revision(&state), before + 1);
    let document = state.app.as_ref().expect("app").context.document();
    let last = document.journal().last().expect("a transaction");
    assert_eq!(
        last.changes,
        [Change::Set {
            obj: dupont,
            attr: attr(&state, "prenom"),
            old: OwnedValue::Str("Marie".into()),
            new: OwnedValue::Str("Marie-Anne".into()),
        }]
    );
    assert!(!modified(&state));
    assert_eq!(value(&state, "prenom"), text("Marie-Anne"));
    // Without change, no transaction.
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(revision(&state), before + 1);
}

/// Scenario "Saisie en cours appliquée".
#[test]
fn text_being_typed_applied() {
    let mut state = showing("Dupont");
    let dupont = person(&state, "Dupont");
    type_in(&mut state, "nombre_enfants", "3");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(stored(&state, dupont, "nombre_enfants"), OwnedValue::Int(3));
    assert!(!modified(&state));
}

/// Scenario "Nom modifié dans l'annuaire": the table, sorted by `nom`, shows the new name at its
/// place, still selected.
#[test]
fn name_changed_in_the_directory() {
    let mut state = showing("Bernard");
    let bernard = person(&state, "Bernard");
    type_in(&mut state, "nom", "Zola");
    form_intent(&mut state, FormIntent::Apply);
    let table = table(&state);
    let last = table.row_count() - 1;
    assert_eq!(table.cell(last, 0).value, crate::Cell::Text("Zola".into()));
    assert_eq!(table.object(last), Some(bernard));
    assert_eq!(selected_names(&state, "personnes"), ["Zola"]);
    assert_eq!(row_of(&state, "personnes", "Zola"), last);
    assert_eq!(form(&state, VIEW).object(), Some(bernard));
    assert_eq!(state.dialog(), None);
}

/// Scenario "Prénom annulé".
#[test]
fn first_name_cancelled() {
    let mut state = showing("Dupont");
    let before = revision(&state);
    type_in(&mut state, "prenom", "Marie-Anne");
    type_in(&mut state, "taille", "1,9");
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(value(&state, "prenom"), text("Marie"));
    assert_eq!(value(&state, "taille"), text("1,68"));
    assert_eq!(revision(&state), before);
    assert!(!modified(&state));
}

/// Scenario "Taille modifiée, puis anglais".
#[test]
fn copy_kept_at_a_change_of_language() {
    let mut state = showing("Dupont");
    type_and_leave(&mut state, "taille", "1,75");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(value(&state, "taille"), text("1.75"));
    assert!(modified(&state));
}

/// The text of a date-time typed back unchanged is not read again: the pattern shows no
/// fraction of a second, which reading would lose.
#[test]
fn text_put_back_unchanged() {
    let dir = directory_copy();
    let mut state = open_dir(&dir);
    let dupont = show(&mut state, "Dupont");
    let inscription = attr(&state, "inscription");
    let instant: jiff::Timestamp = "2024-01-15T09:30:45.123Z".parse().expect("an instant");
    let document = state.app.as_mut().expect("app").context.document_mut();
    let mut edit = document.edit();
    edit.set(dupont, inscription, Value::DateTime(instant))
        .expect("set");
    drop(edit);
    state.prepare();
    let FieldValue::Text(shown) = value(&state, "inscription") else {
        panic!("a text")
    };
    type_in(&mut state, "inscription", &format!("{shown}0"));
    type_and_leave(&mut state, "inscription", &shown);
    assert_eq!(copy(&state, "inscription"), OwnedValue::DateTime(instant));
    assert!(!modified(&state));
}

/// A text being typed at a change of language is read in the language it was typed in.
#[test]
fn text_being_typed_at_a_change_of_language() {
    let mut state = showing("Dupont");
    type_in(&mut state, "taille", "1,75");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(copy(&state, "taille"), OwnedValue::Float(1.75));
    assert_eq!(value(&state, "taille"), text("1.75"));
}

/// Scenario "Quitter avec une copie modifiée".
#[test]
fn quit_with_a_modified_copy() {
    let mut state = showing("Dupont");
    let before = revision(&state);
    type_in(&mut state, "prenom", "Marie-Anne");
    state.dispatch(Intent::Quit);
    assert!(state.quit_requested());
    assert_eq!(revision(&state), before);
    assert_eq!(state.dialog(), None);
}

// --- The dialog of the unapplied changes ---

/// The directory showing `Dupont`, whose `prenom` became `Marie-Anne` in the copy, then a click
/// on `Martin`.
fn unapplied_then_martin() -> AppState {
    let mut state = showing("Dupont");
    type_in(&mut state, "prenom", "Marie-Anne");
    click(&mut state, "personnes", "Martin");
    state
}

/// Scenarios "Clic sur une autre personne" and "Boîte des modifications non appliquées en
/// français" (`ui-texts`).
#[test]
fn click_on_another_person() {
    let state = unapplied_then_martin();
    assert_eq!(selected_names(&state, "personnes"), ["Martin"]);
    let dialog = state.dialog().expect("the dialog");
    assert_eq!(dialog.title, "Modifications non appliquées");
    assert_eq!(
        dialog.lines,
        ["Les modifications du formulaire n'ont pas été appliquées."]
    );
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(buttons, ["Appliquer", "Abandonner"]);
    assert_eq!(value(&state, "prenom"), text("Marie-Anne"));
    assert_eq!(value(&state, "nom"), text("Dupont"));
}

/// Scenario "Sélection effacée"; a `Select` of the object shown alone keeps the copy.
#[test]
fn selection_cleared() {
    let mut state = showing("Dupont");
    let dupont = person(&state, "Dupont");
    type_in(&mut state, "prenom", "Marie-Anne");
    state.publish_on("personne", &Event::select(vec![dupont]));
    state.prepare();
    assert_eq!(state.dialog(), None);
    state.publish_on("personne", &Event::select(vec![]));
    state.prepare();
    assert!(state.dialog().is_some());
}

/// A selection kept for the dialog no longer applies once the object shown is selected again:
/// the dialog goes away, and the copy stays.
#[test]
fn selection_back_to_the_object_shown() {
    let mut state = showing("Dupont");
    let (dupont, martin) = (person(&state, "Dupont"), person(&state, "Martin"));
    type_in(&mut state, "prenom", "Marie-Anne");
    state.publish_on("personne", &Event::select(vec![martin]));
    assert!(state.dialog().is_some());
    state.publish_on("personne", &Event::select(vec![dupont]));
    assert_eq!(state.dialog(), None);
    assert_eq!(copy(&state, "prenom"), OwnedValue::Str("Marie-Anne".into()));
}

/// Scenario "Appliquer, puis Martin".
#[test]
fn apply_then_martin() {
    let mut state = unapplied_then_martin();
    let dupont = person(&state, "Dupont");
    let apply = state.dialog().expect("the dialog").buttons[0]
        .intent
        .clone();
    assert_eq!(
        apply,
        Intent::Form {
            view: VIEW.into(),
            intent: FormIntent::Resolve(Resolution::Apply)
        }
    );
    state.dispatch(apply);
    assert_eq!(
        stored(&state, dupont, "prenom"),
        OwnedValue::Str("Marie-Anne".into())
    );
    assert_eq!(state.dialog(), None);
    assert_eq!(value(&state, "nom"), text("Martin"));
    assert!(!modified(&state));
}

/// Scenario "Abandonner, puis Martin".
#[test]
fn discard_then_martin() {
    let mut state = unapplied_then_martin();
    let dupont = person(&state, "Dupont");
    let before = revision(&state);
    let discard = state.dialog().expect("the dialog").buttons[1]
        .intent
        .clone();
    state.dispatch(discard);
    assert_eq!(
        stored(&state, dupont, "prenom"),
        OwnedValue::Str("Marie".into())
    );
    assert_eq!(revision(&state), before);
    assert_eq!(state.dialog(), None);
    assert_eq!(value(&state, "nom"), text("Martin"));
}

/// Escape and a click outside the dialog do not close it.
#[test]
fn dialog_closed_by_an_answer_only() {
    let mut state = unapplied_then_martin();
    state.dispatch(Intent::CloseDialog);
    assert!(state.dialog().is_some());
    // An answer of a form that waits for nothing changes nothing.
    let mut state = showing("Dupont");
    form_intent(&mut state, FormIntent::Resolve(Resolution::Discard));
    assert_eq!(value(&state, "nom"), text("Dupont"));
}

// --- The calendar ---

/// Opens the calendar of `date_naissance`.
fn open_calendar(state: &mut AppState) {
    let attr = attr(state, "date_naissance");
    form_intent(state, FormIntent::OpenCalendar { attr });
}

fn calendar(state: &AppState) -> Option<CalendarViewModel> {
    form(state, VIEW).calendar(field_of(state, "date_naissance"))
}

/// Scenario "Calendrier de Dupont"; the button closes the calendar open.
#[test]
fn calendar_of_dupont() {
    let mut state = showing("Dupont");
    assert_eq!(calendar(&state), None);
    let button = form(&state, VIEW).calendar_button_intent(field_of(&state, "date_naissance"));
    state.dispatch(button);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (1985, 3));
    let button = form(&state, VIEW).calendar_button_intent(field_of(&state, "date_naissance"));
    state.dispatch(button);
    assert_eq!(calendar(&state), None);
}

/// Scenario "Calendrier sans date".
#[test]
fn calendar_without_date() {
    let dir = directory_with(&test_file("annuaire/app.json"), &one_person(""));
    let mut state = open_dir(&dir);
    show(&mut state, "Seul");
    open_calendar(&mut state);
    let today = jiff::tz::Offset::UTC
        .to_datetime(jiff::Timestamp::now())
        .date();
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (today.year(), today.month()));
    assert!(
        shown
            .weeks
            .iter()
            .flatten()
            .flatten()
            .all(|day| !day.selected)
    );
}

fn day(day: i8, selected: bool) -> Option<CalendarDay> {
    Some(CalendarDay { day, selected })
}

/// Scenarios "Mars 1985" and "12 mars marqué".
#[test]
fn march_1985() {
    let mut state = showing("Dupont");
    open_calendar(&mut state);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!(
        shown.weekdays,
        &["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."]
    );
    assert_eq!(
        shown.weeks[0],
        [
            None,
            None,
            None,
            None,
            day(1, false),
            day(2, false),
            day(3, false)
        ]
    );
    assert_eq!(shown.weeks.len(), 5);
    assert_eq!(shown.weeks[4][6], day(31, false));
    let selected: Vec<i8> = shown
        .weeks
        .iter()
        .flatten()
        .flatten()
        .filter(|d| d.selected)
        .map(|d| d.day)
        .collect();
    assert_eq!(selected, [12]);
    assert_eq!(shown.month_names[2], "mars");
    assert_eq!(shown.years.first(), Some(&1900));
    assert_eq!(shown.years.last(), Some(&2100));
    // Another month: no day marked.
    let next = shown.next.clone().expect("next");
    state.dispatch(next);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (1985, 4));
    assert!(shown.weeks.iter().flatten().flatten().all(|d| !d.selected));
}

/// Scenario "Mois suivant en fin d'année", and the month before January.
#[test]
fn next_month_at_the_end_of_the_year() {
    let mut state = showing("Dupont");
    open_calendar(&mut state);
    form_intent(
        &mut state,
        FormIntent::ShowMonth {
            year: 1985,
            month: 12,
        },
    );
    let next = calendar(&state).expect("a calendar").next.expect("next");
    state.dispatch(next);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (1986, 1));
    let previous = shown.previous.expect("previous");
    state.dispatch(previous);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (1985, 12));
    // A month out of 1 to 12 is ignored; a year out of the list is added to it.
    form_intent(
        &mut state,
        FormIntent::ShowMonth {
            year: 1985,
            month: 13,
        },
    );
    form_intent(
        &mut state,
        FormIntent::ShowMonth {
            year: 1850,
            month: 12,
        },
    );
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (1850, 12));
    assert_eq!(shown.years.first(), Some(&1850));
}

/// Scenarios "Année choisie dans la liste", "20 mars 1990" and "Jour choisi".
#[test]
fn day_chosen() {
    let mut state = showing("Dupont");
    open_calendar(&mut state);
    let year = calendar(&state).expect("a calendar").year_intent(1990);
    state.dispatch(year);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!((shown.year, shown.month), (1990, 3));
    assert_eq!(
        copy(&state, "date_naissance"),
        OwnedValue::Date(date("1985-03-12"))
    );
    state.dispatch(shown.day_intent(20));
    assert_eq!(
        copy(&state, "date_naissance"),
        OwnedValue::Date(date("1990-03-20"))
    );
    assert_eq!(calendar(&state), None);

    let mut state = showing("Dupont");
    open_calendar(&mut state);
    let twenty = calendar(&state).expect("a calendar").day_intent(20);
    state.dispatch(twenty);
    assert_eq!(
        copy(&state, "date_naissance"),
        OwnedValue::Date(date("1985-03-20"))
    );
    assert_eq!(value(&state, "date_naissance"), text("20 mars 1985"));
    // The list of the months, then the closing without choice.
    open_calendar(&mut state);
    let month = calendar(&state).expect("a calendar").month_intent(7);
    state.dispatch(month);
    let close = calendar(&state).expect("a calendar").close_intent();
    state.dispatch(close);
    assert_eq!(calendar(&state), None);
    assert_eq!(
        copy(&state, "date_naissance"),
        OwnedValue::Date(date("1985-03-20"))
    );
}

/// Scenario "Calendrier en anglais".
#[test]
fn calendar_in_english() {
    let mut state = showing("Dupont");
    state.dispatch(Intent::SetLanguage("en".into()));
    open_calendar(&mut state);
    let shown = calendar(&state).expect("a calendar");
    assert_eq!(shown.month_names[2], "March");
    assert_eq!(
        shown.weekdays,
        &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    );
}

/// The calendar is closed when the form shows another object, and does not open without one.
#[test]
fn calendar_of_another_object() {
    let mut state = showing("Dupont");
    open_calendar(&mut state);
    click(&mut state, "personnes", "Martin");
    assert_eq!(calendar(&state), None);
    let mut state = open_directory();
    open_calendar(&mut state);
    assert_eq!(calendar(&state), None);
}

// --- Values described (specification `class-presentations`) ---

/// A copy of the directory whose `nombre_enfants` is described (value 0 shown `Aucun`), opened,
/// showing the person `name`.
fn described_showing(name: &str) -> (TempDir, AppState) {
    let dir = directory_edited(|app| describe_children(app, true));
    let mut state = open_dir(&dir);
    show(&mut state, name);
    state.prepare();
    (dir, state)
}

/// Scenario "Champ du formulaire".
#[test]
fn field_of_the_form_with_a_value_described() {
    let (_dir, state) = described_showing("Martin");
    assert_eq!(value(&state, "nombre_enfants"), text("Aucun"));
}

/// Scenario "Texte saisi": spaces around and case ignored.
#[test]
fn text_of_a_value_typed() {
    let (_dir, mut state) = described_showing("Dupont");
    type_and_leave(&mut state, "nombre_enfants", " aucun ");
    assert_eq!(copy(&state, "nombre_enfants"), OwnedValue::Int(0));
    assert_eq!(value(&state, "nombre_enfants"), text("Aucun"));
}

/// Scenario "Nombre saisi".
#[test]
fn number_typed_with_a_value_described() {
    let (_dir, mut state) = described_showing("Dupont");
    type_and_leave(&mut state, "nombre_enfants", "3");
    assert_eq!(copy(&state, "nombre_enfants"), OwnedValue::Int(3));
    assert_eq!(value(&state, "nombre_enfants"), text("3"));
}

// --- Read-only fields ---

/// A copy of the directory whose presentation of `Personne` describes `name` read-only, changed
/// by `edit`, opened, showing Dupont.
fn read_only(name: &str, edit: impl FnOnce(&mut serde_json::Value)) -> (TempDir, AppState) {
    let dir = directory_edited(|app| {
        presentation_of(app, "Personne")["features"] =
            serde_json::json!([ { "path": name, "editable": false } ]);
        edit(app);
    });
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    state.prepare();
    (dir, state)
}

/// Scenario "Nom non modifiable".
#[test]
fn name_read_only() {
    let (_dir, state) = read_only("nom", |_| {});
    let shown = form(&state, VIEW);
    assert_eq!(value(&state, "nom"), text("Dupont"));
    assert!(!shown.field_editable(field_of(&state, "nom")));
    assert!(shown.field_editable(field_of(&state, "prenom")));
}

/// Scenario "Intention ignorée": neither a text typed nor a value set changes the copy, and the
/// calendar of a read-only date does not open.
#[test]
fn intent_ignored() {
    let (_dir, mut state) = read_only("nom", |_| {});
    type_and_leave(&mut state, "nom", "Durand");
    assert_eq!(copy(&state, "nom"), OwnedValue::Str("Dupont".into()));
    assert!(!modified(&state));
    let nom = attr(&state, "nom");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: nom,
            value: OwnedValue::Str("Durand".into()),
        },
    );
    assert_eq!(copy(&state, "nom"), OwnedValue::Str("Dupont".into()));
    assert!(!modified(&state));

    let (_dir, mut state) = read_only("date_naissance", |_| {});
    open_calendar(&mut state);
    assert_eq!(calendar(&state), None);
}

/// Scenario "Formulaire déduit".
#[test]
fn deduced_form_with_a_read_only_field() {
    let (_dir, state) = read_only("nom", |app| {
        presentation_of(app, "Personne")
            .as_object_mut()
            .expect("presentation")
            .remove("form");
    });
    let shown = form(&state, VIEW);
    assert!(!shown.field_editable(field_of(&state, "nom")));
    assert!(shown.field_editable(field_of(&state, "prenom")));
}

/// Scenario "Entrée redéclarée prise en entier" (`class-presentations`), for the edition: the
/// entry of `Employe`, without `editable`, makes the field of `Employe` editable again.
#[test]
fn entry_declared_again_editable() {
    let editable_name = |presentations: &str| {
        let dir = inherited(presentations);
        let state = open_dir(&dir);
        let grid = form(&state, VIEW).form().expect("a form");
        field(grid, model(&state), "nom").expect("nom").editable
    };
    let personne =
        r#"{ "class": "Personne", "features": [ { "path": "nom", "editable": false } ] }"#;
    assert!(!editable_name(&format!("[ {personne} ]")));
    assert!(editable_name(&format!(
        r#"[ {personne}, {{ "class": "Employe", "features": [ {{ "path": "nom" }} ] }} ]"#
    )));
}

/// An intent for an attribute that the form does not show is ignored, as for a read-only one.
#[test]
fn intent_for_a_field_not_shown_ignored() {
    let dir = directory_edited(|app| {
        *elements(app) = serde_json::json!([ { "_type_": "Field", "path": "prenom" } ]);
    });
    let mut state = open_dir(&dir);
    show(&mut state, "Dupont");
    state.prepare();
    let nom = attr(&state, "nom");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: nom,
            value: OwnedValue::Str("Durand".into()),
        },
    );
    assert_eq!(copy(&state, "nom"), OwnedValue::Str("Dupont".into()));
    assert!(!modified(&state));
}
