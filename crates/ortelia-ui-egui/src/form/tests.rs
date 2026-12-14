//! Tests of the drawing of a form view (specifications `form-view`, `form-editing` and `date-picker`), without a screen: the
//! values read through the accessibility tree, the places of the widgets read in the bounds of
//! their nodes, never written as numbers.

use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, HarnessBuilder, Node};
use ortelia_presentation::{AppState, FormIntent, Intent};

use super::GRID_MARGIN;
use crate::layout::VIEW_MARGIN;
use crate::tests::{
    Recorder, WINDOW, assert_near, cell, directory, directory_with, dispatcher_of, example,
    field_intent, filter_field, recorder_of, settle, show, take_intents,
};

/// The annuaire, its form showing the person `name`, found in its table.
fn showing(name: &str) -> AppState {
    show(directory(), name)
}

/// A harness of size `size` that draws `state` and records its intents, after its first
/// frames: the widths the table measures then are given to the presentation and forgotten, so
/// that only the intents of the interactions of the test remain.
fn harness_of(state: AppState, size: egui::Vec2) -> Harness<'static, Recorder> {
    let mut harness = recorder_of(HarnessBuilder::default().with_size(size), state);
    harness.run();
    settle(&mut harness);
    harness.run();
    harness
}

/// The window of the annuaire.
fn harness(state: AppState) -> Harness<'static, Recorder> {
    harness_of(state, WINDOW)
}

/// The node of the form view: its widgets are looked for in it, apart from those of the table
/// (whose check boxes are named by their column, `Contact`).
pub(crate) fn form<'h>(harness: &'h Harness<'_, Recorder>) -> Node<'h> {
    harness.get_by_role(Role::Form)
}

/// The widget of role `role` and label `label` of the form.
fn widget<'h>(harness: &'h Harness<'_, Recorder>, role: Role, label: &'h str) -> Node<'h> {
    form(harness).get_by_role_and_label(role, label)
}

fn rect(harness: &Harness<'_, Recorder>, role: Role, label: &str) -> egui::Rect {
    widget(harness, role, label).rect()
}

/// The right edge of the grid of the form view, the last of the window: that of the window,
/// less the margins of the view and of the grid.
fn view_right(harness: &Harness<'_, Recorder>) -> f32 {
    harness.ctx.content_rect().right() - f32::from(VIEW_MARGIN) - f32::from(GRID_MARGIN)
}

/// Scenario "Formulaire de Dupont affiché".
#[test]
fn form_of_dupont_displayed() {
    let harness = harness(showing("Dupont"));
    let nom = widget(&harness, Role::TextInput, "Nom");
    assert_eq!(nom.value().as_deref(), Some("Dupont"));
    let contact = widget(&harness, Role::CheckBox, "Contact");
    assert_eq!(contact.accesskit_node().toggled(), Some(Toggled::True));
    let situation = widget(&harness, Role::ComboBox, "Situation");
    assert_eq!(situation.value().as_deref(), Some("Marié(e)"));
    assert_eq!(
        widget(&harness, Role::TextInput, "Taille (m)")
            .value()
            .as_deref(),
        Some("1,68")
    );
    let notes = widget(&harness, Role::MultilineTextInput, "Notes");
    assert!(notes.value().is_some_and(|v| !v.is_empty()), "{notes:?}");
    form(&harness).get_by_label("Identité");
}

/// Scenario "Formulaire vide affiché".
#[test]
fn empty_form_displayed() {
    let mut harness = recorder_of(HarnessBuilder::default(), directory());
    harness.run();
    form(&harness).get_by_role_and_label(Role::Label, "Nom");
    let nom = widget(&harness, Role::TextInput, "Nom");
    assert_eq!(nom.value().as_deref(), Some(""));
    let contact = widget(&harness, Role::CheckBox, "Contact");
    // Without value: neither checked nor unchecked.
    assert_eq!(contact.accesskit_node().toggled(), Some(Toggled::Mixed));
}

/// Scenario "Champs alignés".
#[test]
fn fields_aligned() {
    let harness = harness(showing("Dupont"));
    let enfants = rect(&harness, Role::TextInput, "Enfants");
    let taille = rect(&harness, Role::TextInput, "Taille (m)");
    assert_near(enfants.left(), taille.left());
    assert_near(enfants.right(), view_right(&harness));
    assert_near(taille.right(), view_right(&harness));
    // Their labels on their left, in the same rows.
    let label = rect(&harness, Role::Label, "Enfants");
    assert!(label.right() <= enfants.left(), "{label:?} {enfants:?}");
    assert!(enfants.y_range().contains(label.center().y), "{label:?}");
}

/// Scenario "Zone de texte sous son libellé".
#[test]
fn text_area_under_its_label() {
    let harness = harness(showing("Dupont"));
    let label = rect(&harness, Role::Label, "Notes");
    let notes = rect(&harness, Role::MultilineTextInput, "Notes");
    assert!(notes.top() >= label.bottom(), "{label:?} {notes:?}");
    assert_near(notes.left(), label.left());
    // On the two columns of the form: to the right edge of the view.
    assert_near(notes.right(), view_right(&harness));
}

/// Scenario "Groupe dans son cadre".
#[test]
fn group_in_its_frame() {
    let harness = harness(showing("Dupont"));
    let title = form(&harness).get_by_label("Identité").rect();
    let nom = rect(&harness, Role::TextInput, "Nom");
    let ne_le = rect(&harness, Role::TextInput, "Né le");
    let enfants = rect(&harness, Role::TextInput, "Enfants");
    assert!(title.bottom() <= nom.top(), "{title:?} {nom:?}");
    assert!(enfants.top() > ne_le.bottom(), "{ne_le:?} {enfants:?}");
    // Inside its frame: the labels of the group start further right than those outside.
    let label_nom = rect(&harness, Role::Label, "Nom");
    let label_enfants = rect(&harness, Role::Label, "Enfants");
    assert!(
        label_nom.left() > label_enfants.left(),
        "{label_nom:?} {label_enfants:?}"
    );
}

// --- The edition ---

/// A harness of the window that dispatches its intents, as the executable: the presentation
/// follows the interactions, frame after frame.
fn driver(state: AppState) -> Harness<'static, Recorder> {
    let mut harness = dispatcher_of(HarnessBuilder::default().with_size(WINDOW), state);
    harness.run();
    harness
}

/// The button `label` of the window (Apply and Cancel are under the form, out of its node).
fn button<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> Node<'h> {
    harness.get_by_role_and_label(Role::Button, label)
}

fn is_enabled(node: &Node<'_>) -> bool {
    !node.accesskit_node().is_disabled()
}

/// Clicks in the field `label` of the form, selects its whole text, and types `text` one
/// character per frame, as a user does.
fn retype(harness: &mut Harness<'_, Recorder>, label: &str, text: &str) {
    widget(harness, Role::TextInput, label).click();
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    for c in text.chars() {
        widget(harness, Role::TextInput, label).type_text(&c.to_string());
        harness.run();
    }
}

/// Scenario "Saisie dans un champ": several characters typed one after the other, each one
/// given back by the presentation before the next one.
#[test]
fn typing_in_a_field() {
    let mut harness = driver(showing("Dupont"));
    assert!(!is_enabled(&button(&harness, "Appliquer")));
    assert!(!is_enabled(&button(&harness, "Annuler")));
    retype(&mut harness, "Prénom", "Anne");
    let prenom = widget(&harness, Role::TextInput, "Prénom");
    assert_eq!(prenom.value().as_deref(), Some("Anne"));
    assert!(!prenom.accesskit_node().is_read_only());
    assert!(is_enabled(&button(&harness, "Appliquer")));
    assert!(is_enabled(&button(&harness, "Annuler")));
}

/// Scenario "Appliquer depuis l'interface": the table shows the new first name in the row of
/// Dupont, and the button Apply is greyed out again.
#[test]
fn apply_from_the_interface() {
    let mut harness = driver(showing("Dupont"));
    retype(&mut harness, "Prénom", "Anne");
    button(&harness, "Appliquer").click();
    harness.run();
    harness.run();
    // The cells of the table are labels whose value is their text; the form has none.
    let cells: Vec<String> = harness
        .query_all_by_role(Role::Label)
        .filter_map(|node| node.accesskit_node().value())
        .collect();
    assert!(cells.iter().any(|c| c == "Anne"), "{cells:?}");
    assert!(!cells.iter().any(|c| c == "Marie"), "{cells:?}");
    assert!(!is_enabled(&button(&harness, "Appliquer")));
}

/// An unreadable number is given up when the field loses the focus: the field shows its value
/// again. The intents of the typing and of the loss of the focus are those of the field.
#[test]
fn unreadable_number_given_up() {
    let mut harness = driver(showing("Dupont"));
    retype(&mut harness, "Enfants", "abc");
    assert_eq!(
        widget(&harness, Role::TextInput, "Enfants")
            .value()
            .as_deref(),
        Some("abc")
    );
    harness.key_press(Key::Enter);
    harness.run();
    harness.run();
    assert_eq!(
        widget(&harness, Role::TextInput, "Enfants")
            .value()
            .as_deref(),
        Some("2")
    );
    let commits = harness
        .state()
        .intents
        .iter()
        .filter(|i| {
            matches!(
                i,
                Intent::Form {
                    intent: FormIntent::Commit { .. },
                    ..
                }
            )
        })
        .count();
    assert!(commits >= 1);
    assert!(!is_enabled(&button(&harness, "Appliquer")));
}

/// Scenario "Clic sur une case": the intent of the next value, given by the presentation.
#[test]
fn click_on_a_check_box() {
    let mut harness = harness(showing("Dupont"));
    widget(&harness, Role::CheckBox, "Contact").click();
    harness.run();
    let toggle = field_intent(&harness.state().state, "Contact", |form, field| {
        form.toggle_intent(field)
    });
    assert_eq!(harness.state().intents, [toggle]);
    assert!(is_enabled(&widget(&harness, Role::CheckBox, "Contact")));
}

/// A choice in the list of `situation`, then its empty entry.
#[test]
fn choice_in_the_list() {
    let mut harness = driver(showing("Dupont"));
    widget(&harness, Role::ComboBox, "Situation").click();
    harness.run();
    // In the list, not in the table, which shows the situation of Robert.
    harness
        .query_all_by_label("Pacsé(e)")
        .find(|node| node.accesskit_node().role() != Role::Label)
        .expect("the entry of the list")
        .click();
    harness.run();
    harness.run();
    assert_eq!(
        widget(&harness, Role::ComboBox, "Situation")
            .value()
            .as_deref(),
        Some("Pacsé(e)")
    );
    widget(&harness, Role::ComboBox, "Situation").click();
    harness.run();
    harness.get_by_label("Aucune valeur").click();
    harness.run();
    harness.run();
    assert_eq!(
        widget(&harness, Role::ComboBox, "Situation")
            .value()
            .as_deref(),
        Some("")
    );
}

/// The annuaire showing Dupont, the situation in radio buttons.
fn with_radio_buttons() -> AppState {
    let app = example("annuaire/app.json").replace(
        r#""_type_": "Field", "path": "situation""#,
        r#""_type_": "Field", "path": "situation", "widget": { "_type_": "RadioGroup" }"#,
    );
    let state = directory_with(&app, &example("annuaire/personnes.json"));
    show(state, "Dupont")
}

/// The radio buttons of an enum: one per literal, that of the value selected, in a group named
/// by the label of the field; a click on another one chooses its literal.
#[test]
fn radio_buttons() {
    let mut harness = driver(with_radio_buttons());
    let selected = |harness: &Harness<'_, Recorder>| -> Vec<String> {
        widget(harness, Role::RadioGroup, "Situation")
            .get_all_by_role(Role::RadioButton)
            .filter(|b| b.accesskit_node().toggled() == Some(Toggled::True))
            .filter_map(|b| b.accesskit_node().label())
            .collect()
    };
    let group = widget(&harness, Role::RadioGroup, "Situation");
    assert_eq!(group.get_all_by_role(Role::RadioButton).count(), 5);
    assert_eq!(selected(&harness), ["Marié(e)"]);
    group
        .get_by_role_and_label(Role::RadioButton, "Veuf, veuve")
        .click_accesskit();
    harness.run();
    harness.run();
    assert_eq!(selected(&harness), ["Veuf, veuve"]);
}

/// Scenario "Annuaire au lancement" (`form-editing`): without object, the widgets are disabled
/// and the buttons greyed out.
#[test]
fn widgets_disabled_without_object() {
    let harness = harness(directory());
    assert!(!is_enabled(&widget(&harness, Role::TextInput, "Nom")));
    assert!(!is_enabled(&widget(&harness, Role::CheckBox, "Contact")));
    assert!(!is_enabled(&widget(&harness, Role::ComboBox, "Situation")));
    assert!(!is_enabled(&button(&harness, "Appliquer")));
    assert!(!is_enabled(&button(&harness, "Annuler")));
}

/// Scenario "Champ désactivé dans l'interface" (`form-editing`): the field of `nom`, described
/// read-only, is disabled; a click in it then a key give no intent of typing.
#[test]
fn read_only_field_disabled() {
    let mut app: serde_json::Value =
        serde_json::from_str(&example("annuaire/app.json")).expect("JSON");
    let personne = app["presentations"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == "Personne")
        .expect("Personne");
    personne["features"] = serde_json::json!([ { "path": "nom", "editable": false } ]);
    let state = directory_with(&app.to_string(), &example("annuaire/personnes.json"));
    let mut harness = driver(show(state, "Dupont"));
    take_intents(&mut harness);
    assert!(!is_enabled(&widget(&harness, Role::TextInput, "Nom")));
    assert!(is_enabled(&widget(&harness, Role::TextInput, "Prénom")));
    widget(&harness, Role::TextInput, "Nom").click();
    harness.run();
    widget(&harness, Role::TextInput, "Nom").type_text("X");
    harness.run();
    assert_eq!(
        widget(&harness, Role::TextInput, "Nom").value().as_deref(),
        Some("Dupont")
    );
    let typed: Vec<Intent> = take_intents(&mut harness)
        .into_iter()
        .filter(|intent| {
            matches!(
                intent,
                Intent::Form {
                    intent: FormIntent::Type { .. },
                    ..
                }
            )
        })
        .collect();
    assert!(typed.is_empty(), "{typed:?}");
}

/// Scenario "Boutons du formulaire en anglais" (`ui-texts`).
#[test]
fn buttons_of_the_form_in_english() {
    let mut state = showing("Dupont");
    state.dispatch(Intent::SetLanguage("en".into()));
    let harness = harness(state);
    button(&harness, "Apply");
    button(&harness, "Cancel");
    button(&harness, "Calendar");
}

// --- The dialog of the unapplied changes ---

/// The annuaire after `Anne` typed in the first name of Dupont, then a click on Martin.
fn unapplied_changes(harness: &mut Harness<'_, Recorder>) {
    retype(harness, "Prénom", "Anne");
    cell(harness, "Martin").click();
    harness.run();
    harness.run();
}

/// Scenario "Échap dans la boîte"; then Discard shows Martin.
#[test]
fn escape_in_the_dialog() {
    let mut harness = driver(showing("Dupont"));
    unapplied_changes(&mut harness);
    harness.get_by_label("Modifications non appliquées");
    harness.key_press(Key::Escape);
    harness.run();
    harness.run();
    harness.get_by_label("Modifications non appliquées");
    button(&harness, "Abandonner").click();
    harness.run();
    harness.run();
    assert!(
        harness
            .query_by_label("Modifications non appliquées")
            .is_none()
    );
    assert_eq!(
        widget(&harness, Role::TextInput, "Nom").value().as_deref(),
        Some("Martin")
    );
}

// --- The calendar ---

/// Scenarios "Calendrier ouvert dans l'interface" and "Jour cliqué dans l'interface".
#[test]
fn calendar_opened_then_day_clicked() {
    let mut harness = driver(showing("Dupont"));
    button(&harness, "Calendrier").click();
    harness.run();
    harness.run();
    let month = harness.get_by_role_and_label(Role::ComboBox, "Mois");
    assert_eq!(month.value().as_deref(), Some("mars"));
    harness.get_by_label("12");
    harness.get_by_label("20").click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("12").is_none());
    assert_eq!(
        widget(&harness, Role::TextInput, "Né le")
            .value()
            .as_deref(),
        Some("20 mars 1985")
    );
}

/// Scenario "Échap dans le calendrier".
#[test]
fn escape_in_the_calendar() {
    let mut harness = driver(showing("Dupont"));
    button(&harness, "Calendrier").click();
    harness.run();
    harness.run();
    harness.get_by_label("12");
    harness.key_press(Key::Escape);
    harness.run();
    harness.run();
    assert!(harness.query_by_label("12").is_none());
    assert_eq!(
        widget(&harness, Role::TextInput, "Né le")
            .value()
            .as_deref(),
        Some("12 mars 1985")
    );
}

/// A click outside the calendar closes it, without choice.
#[test]
fn click_outside_the_calendar() {
    let mut harness = driver(showing("Dupont"));
    button(&harness, "Calendrier").click();
    harness.run();
    harness.run();
    harness.get_by_label("12");
    filter_field(&harness).click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("12").is_none());
    assert_eq!(
        widget(&harness, Role::TextInput, "Né le")
            .value()
            .as_deref(),
        Some("12 mars 1985")
    );
}

/// A choice in the list of the years, then the next month: the calendar stays open.
#[test]
fn year_chosen_in_the_calendar() {
    let mut harness = driver(showing("Dupont"));
    button(&harness, "Calendrier").click();
    harness.run();
    harness.run();
    harness
        .get_by_role_and_label(Role::ComboBox, "Année")
        .click();
    harness.run();
    harness.get_by_label("1990").scroll_to_me();
    harness.run();
    harness.get_by_label("1990").click();
    harness.run();
    harness.run();
    // Still open, on March 1990.
    let year = harness.get_by_role_and_label(Role::ComboBox, "Année");
    assert_eq!(year.value().as_deref(), Some("1990"));
    harness.get_by_label("12");
    button(&harness, "Mois suivant").click();
    harness.run();
    harness.run();
    let month = harness.get_by_role_and_label(Role::ComboBox, "Mois");
    assert_eq!(month.value().as_deref(), Some("avril"));
    assert_eq!(
        widget(&harness, Role::TextInput, "Né le")
            .value()
            .as_deref(),
        Some("12 mars 1985")
    );
}

/// Scenario "Notes atteintes par défilement".
#[test]
fn notes_reached_by_scrolling() {
    // Low enough for the notes to be below the view: the form is about 350 points high.
    let mut harness = harness_of(showing("Dupont"), egui::vec2(640.0, 240.0));
    // The form view, at the bottom right of the window: from its top to its bottom margins.
    let size = harness.ctx.content_rect().size();
    let margin = f32::from(VIEW_MARGIN);
    let view = egui::Rangef::new(margin, size.y - margin);
    let notes = rect(&harness, Role::MultilineTextInput, "Notes");
    assert!(notes.top() >= view.max, "{view:?} {notes:?}");

    let label = rect(&harness, Role::Label, "Enfants");
    harness.hover_at(label.center());
    harness.run();
    for _ in 0..5 {
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -10.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run();
    }
    // The scroll is smoothed over a few frames.
    harness.run_steps(30);
    let notes = rect(&harness, Role::MultilineTextInput, "Notes");
    assert!(
        notes.top() < view.max && notes.bottom() > view.min,
        "{view:?} {notes:?}"
    );
}

/// Scenario "Vue sans classe et sans objet": the view `proprietes` declares no class, and shows
/// no object; it draws no label and no widget.
#[test]
fn view_without_class_draws_nothing() {
    let app = example("annuaire/app.json").replace(
        r#""widget": { "_type_": "Form", "class": "Personne", "receive": ["personne"] }"#,
        r#""widget": { "_type_": "Form", "receive": ["personne"] }"#,
    );
    assert!(app.contains(r#"{ "_type_": "Form", "receive""#));
    let harness = harness(directory_with(&app, &example("annuaire/personnes.json")));
    assert!(harness.query_by_role(Role::Form).is_none());
    // The only text field is the filter of the table, and the title of the group is not drawn.
    assert_eq!(harness.query_all_by_role(Role::TextInput).count(), 1);
    assert!(harness.query_by_label("Identité").is_none());
    assert!(harness.query_by_label("Notes").is_none());
}

/// Scenario "Bandeau de Dupont affiché": an image, then the label, above the title `Identité`.
#[test]
fn banner_of_dupont_displayed() {
    let harness = harness(showing("Dupont"));
    let banner = harness.get_by_role(Role::Banner);
    let image = banner.get_by_role(Role::Image).rect();
    let label = banner.get_by_label("Dupont").rect();
    assert!(image.right() <= label.left(), "{image:?} {label:?}");
    let title = form(&harness).get_by_label("Identité").rect();
    assert!(label.bottom() <= title.top(), "{label:?} {title:?}");
}

/// Scenario "Bandeau vide affiché": neither an image nor a label, at the first frame.
#[test]
fn empty_banner_displayed() {
    let harness = recorder_of(HarnessBuilder::default().with_size(WINDOW), directory());
    let banner = harness.get_by_role(Role::Banner);
    assert!(banner.query_by_role(Role::Image).is_none());
    assert!(banner.query_by_role(Role::Label).is_none());
}

/// The model editor, its tree unfolded on `unfold` (if any), its form showing the row `label`.
pub(crate) fn editor_showing(unfold: Option<&str>, label: &str) -> AppState {
    editor_showing_in(crate::tests::model_editor(), unfold, label)
}

/// The editor `state`, its tree unfolded on `unfold` (if any), its form showing the row
/// `label`.
pub(crate) fn editor_showing_in(
    mut state: AppState,
    unfold: Option<&str>,
    label: &str,
) -> AppState {
    use ortelia_presentation::{TreeIntent, ViewRef};
    state.prepare();
    let row_of = |state: &AppState, label: &str| match state.view("arbre") {
        Some(ViewRef::Tree(tree)) => (0..tree.row_count())
            .find(|&row| tree.label(row) == label)
            .unwrap_or_else(|| panic!("no row {label}")),
        _ => panic!("no tree"),
    };
    if let Some(unfold) = unfold {
        let row = row_of(&state, unfold);
        state.dispatch(Intent::tree("arbre", TreeIntent::Toggle { row }));
        state.prepare();
    }
    let row = row_of(&state, label);
    state.dispatch(Intent::tree(
        "arbre",
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    ));
    state.prepare();
    state
}

/// The intents of the form among those the drawing gave.
fn form_intents(harness: &mut Harness<'_, Recorder>) -> Vec<Intent> {
    take_intents(harness)
        .into_iter()
        .filter(|intent| matches!(intent, Intent::Form { .. }))
        .collect()
}

/// Scenario "Référence sélectionnée" (`model-editor`) in the interface: the field of a single
/// non-containment reference is a list, active, which shows the label of its target, with its
/// icon.
#[test]
fn reference_list_displayed() {
    let harness = driver(editor_showing(
        Some("Classe : Annuaire"),
        "Référence personnes : Personne",
    ));
    let list = widget(&harness, Role::ComboBox, "Type");
    assert!(is_enabled(&list));
    assert_eq!(list.value().as_deref(), Some("Classe : Personne"));
}

/// Scenario "Choix depuis l'interface": a click on the list of the type of `taille`, then on
/// the entry `Type de base : Int`, emits the intent of the choice; the list shows it at the
/// next frame, and Apply is active.
#[test]
fn choice_in_the_list_of_a_reference() {
    let mut harness = driver(editor_showing(
        Some("Classe : Personne"),
        "Attribut taille : Float",
    ));
    take_intents(&mut harness);
    widget(&harness, Role::ComboBox, "Type").click();
    harness.run();
    // In the list, not in the tree, which shows the same label.
    harness
        .query_all_by_label("Type de base : Int")
        .find(|node| node.accesskit_node().role() != Role::Label)
        .expect("the entry of the list")
        .click();
    harness.run();
    let intents = form_intents(&mut harness);
    assert_eq!(intents.len(), 1, "{intents:?}");
    assert!(
        matches!(
            &intents[0],
            Intent::Form {
                intent: FormIntent::Link {
                    target: Some(_),
                    ..
                },
                ..
            }
        ),
        "{intents:?}"
    );
    harness.run();
    assert_eq!(
        widget(&harness, Role::ComboBox, "Type").value().as_deref(),
        Some("Type de base : Int")
    );
    assert!(is_enabled(&button(&harness, "Appliquer")));
}

/// The field of a reference declared as a `TextField`: the identifier of its target, disabled;
/// a click in it then a key give no intent (scenario "Champ non modifiable", for a single
/// reference shown as a text).
#[test]
fn reference_field_disabled() {
    // The first occurrence: the presentation of `Reference`, before the sets and the choosers.
    let app = example("model-editor/app.json").replacen(
        r#""class": "Reference","#,
        r#""class": "Reference", "form": { "elements": [
            { "_type_": "Field", "path": "name" },
            { "_type_": "Field", "path": "type", "widget": { "_type_": "TextField" } } ] },"#,
        1,
    );
    let state = editor_showing_in(
        editor_with(&app),
        Some("Classe : Annuaire"),
        "Référence personnes : Personne",
    );
    let mut harness = driver(state);
    take_intents(&mut harness);
    let field = widget(&harness, Role::TextInput, "Type");
    assert!(!is_enabled(&field));
    assert_eq!(field.value().as_deref(), Some("Personne"));
    assert!(is_enabled(&widget(&harness, Role::TextInput, "Nom")));
    widget(&harness, Role::TextInput, "Type").click();
    harness.run();
    widget(&harness, Role::TextInput, "Type").type_text("X");
    harness.run();
    let intents = form_intents(&mut harness);
    assert!(intents.is_empty(), "{intents:?}");
}

/// Scenario "Liste d'une référence désactivée" (`read-only-sources`) in the interface: the model
/// read in read-only mode, the list of the type of an attribute is disabled, and a click on it
/// gives no intent.
#[test]
fn reference_list_disabled_in_read_only_mode() {
    let app = example("model-editor/app.json").replace(
        r#""file": "../annuaire/annuaire.model.json","#,
        r#""file": "../annuaire/annuaire.model.json", "readOnly": true,"#,
    );
    let state = editor_showing_in(
        editor_with(&app),
        Some("Classe : Personne"),
        "Attribut taille : Float",
    );
    let mut harness = driver(state);
    take_intents(&mut harness);
    let list = widget(&harness, Role::ComboBox, "Type");
    assert!(!is_enabled(&list));
    assert_eq!(list.value().as_deref(), Some("Type de base : Float"));
    widget(&harness, Role::ComboBox, "Type").click();
    harness.run();
    // No list opened: only the node of the tree has this label.
    assert_eq!(harness.query_all_by_label("Type de base : Int").count(), 1);
    let intents = form_intents(&mut harness);
    assert!(intents.is_empty(), "{intents:?}");
}

/// The model editor with another `app.json`, in a temporary folder that keeps the places of
/// `examples`.
fn editor_with(app: &str) -> AppState {
    let dir = tempfile::tempdir().expect("temporary folder");
    for (folder, file) in [
        ("model-editor", "metamodel.model.json"),
        ("model-editor", "editor.model.json"),
        ("model-editor", "base-types.json"),
        ("annuaire", "annuaire.model.json"),
    ] {
        std::fs::create_dir_all(dir.path().join(folder)).expect("folder");
        std::fs::write(
            dir.path().join(folder).join(file),
            example(&format!("{folder}/{file}")),
        )
        .expect("write");
    }
    std::fs::write(dir.path().join("model-editor/app.json"), app).expect("write");
    ortelia_service::copy_files(
        &crate::tests::examples().join("model-editor/icons"),
        &dir.path().join("model-editor/icons"),
    );
    // Everything is read at the opening: the folder can go.
    AppState::open(&dir.path().join("model-editor/app.json"))
}

/// Scenario "Type de base sélectionné" (`read-only-sources`) in the interface: the field `Nom`
/// of a base type is disabled, and the buttons stay greyed out.
#[test]
fn base_type_field_disabled() {
    let harness = driver(editor_showing(None, "Type de base : String"));
    let field = widget(&harness, Role::TextInput, "Nom");
    assert!(!is_enabled(&field));
    assert_eq!(field.value().as_deref(), Some("String"));
    assert!(!is_enabled(&button(&harness, "Appliquer")));
}

// --- Validation ---

/// `state` after the action `ajouter-personne` of the table: the person created, without a
/// name, is shown by the form.
fn with_person_created(mut state: AppState) -> AppState {
    state.prepare();
    state.dispatch(Intent::Action {
        view: "personnes".into(),
        action: "ajouter-personne".into(),
    });
    state.prepare();
    state
}

/// The description, for the accessibility, of the widget of role `role` and label `label` of
/// the form: the list of its problems, if it has any.
fn description(harness: &Harness<'_, Recorder>, role: Role, label: &str) -> Option<String> {
    widget(harness, role, label).accesskit_node().description()
}

/// Scenario "Champ encadré" (`form-view`): the number of problems after the label of the
/// banner, and the field `nom` framed, with its problem as its description; `prenom` is not.
#[test]
fn field_framed() {
    let harness = harness(with_person_created(directory()));
    let banner = harness.get_by_role(Role::Banner);
    let label = banner.get_by_label("Personne").rect();
    let count = banner.get_by_label("✖ 1 erreur").rect();
    assert!(label.right() <= count.left(), "{label:?} {count:?}");
    assert_eq!(
        description(&harness, Role::TextInput, "Nom").as_deref(),
        Some("valeur obligatoire absente")
    );
    assert_eq!(description(&harness, Role::TextInput, "Prénom"), None);
}

/// Scenario "Objet sans problème" (`form-view`) in the interface: no number in the banner.
#[test]
fn banner_without_problem() {
    let harness = harness(showing("Dupont"));
    let banner = harness.get_by_role(Role::Banner);
    assert!(banner.query_by_label("✖ 1 erreur").is_none());
    assert_eq!(description(&harness, Role::TextInput, "Nom"), None);
}

/// The intents that `build` makes, as the interface would, for the field of label `label` of
/// the form of `state`.
fn field_intents(
    state: &AppState,
    label: &str,
    build: impl FnOnce(
        &ortelia_presentation::FormRef<'_>,
        &ortelia_presentation::FieldCell,
    ) -> Vec<Intent>,
) -> Vec<Intent> {
    use ortelia_presentation::{FormCell, ViewRef};
    let Some(ViewRef::Form(form)) = state.view("proprietes") else {
        panic!("no form")
    };
    let field = form
        .form()
        .expect("a form")
        .cells
        .windows(2)
        .find_map(|pair| match pair {
            [FormCell::Label(shown), FormCell::Widget(field)] if shown == label => Some(field),
            _ => None,
        })
        .unwrap_or_else(|| panic!("field {label}"));
    build(&form, field)
}

/// The intents of the form of `state` that give the name `name` to the object shown and apply
/// it: through its field `Nom`, as the interface would build them.
pub(crate) fn rename_intents(state: &AppState, name: &str) -> Vec<Intent> {
    field_intents(state, "Nom", |form, field| {
        vec![
            form.type_intent(field, name.to_owned()),
            form.commit_intent(field),
            form.intent(FormIntent::Apply),
        ]
    })
}

/// The editor showing the attribute `prenom` of `Personne`, made an identifier and applied: it
/// has no lower bound, and breaks the constraint `identifiantObligatoire` (`WARNING`).
pub(crate) fn editor_with_optional_identifier() -> AppState {
    let mut state = editor_showing(Some("Classe : Personne"), "Attribut prenom : String");
    let intents = field_intents(&state, "Identifiant", |form, field| {
        vec![form.toggle_intent(field), form.intent(FormIntent::Apply)]
    });
    for intent in intents {
        state.dispatch(intent);
    }
    state.prepare();
    state
}

/// The number of textures loaded under the URI `uri`.
fn loaded(harness: &Harness<'_, Recorder>, uri: &str) -> usize {
    harness
        .ctx
        .tex_manager()
        .read()
        .allocated()
        .filter(|(_, meta)| meta.name == uri)
        .count()
}

/// Scenario "Marque d'avertissement peinte" (`tree-view`): the texture of the mark of a warning
/// is loaded, that of an error is not.
#[test]
fn warning_mark_painted() {
    let harness = driver(editor_with_optional_identifier());
    harness
        .get_by_role(Role::Tree)
        .get_by_label("Attribut prenom : String");
    assert_eq!(loaded(&harness, crate::icon::WARNING_MARK_URI), 1);
    assert_eq!(loaded(&harness, crate::icon::ERROR_MARK_URI), 0);
}

/// Scenario "Champ d'un avertissement" (`form-view`): the number of warnings in the banner, and
/// the message of the constraint as the description of the field `lowerBound`.
#[test]
fn field_of_a_warning() {
    let harness = driver(editor_with_optional_identifier());
    harness
        .get_by_role(Role::Banner)
        .get_by_label("⚠ 1 avertissement");
    assert_eq!(
        description(&harness, Role::TextInput, "Borne inférieure").as_deref(),
        Some("Un attribut identifiant devrait être obligatoire (borne inférieure 1).")
    );
}

/// Scenario "Marque peinte" (`tree-view`): the class `Personne` renamed `2Personne` and applied;
/// the texture of the mark of an error is loaded, and the tree drawn without error.
#[test]
fn error_mark_painted() {
    let mut state = editor_showing(None, "Classe : Personne");
    for intent in rename_intents(&state, "2Personne") {
        state.dispatch(intent);
    }
    state.prepare();
    let harness = driver(state);
    harness
        .get_by_role(Role::Tree)
        .get_by_label("Classe : 2Personne");
    assert_eq!(loaded(&harness, crate::icon::ERROR_MARK_URI), 1);
    // The banner gives the number of problems of the class.
    harness.get_by_role(Role::Banner).get_by_label("✖ 1 erreur");
}

/// Scenario "Erreur montrée dans l'éditeur" (`model-analysis`): the attribute `prenom` renamed
/// `nom` and applied; the error of compilation frames the field `Nom`, its message is the
/// description of the field, and the row of the tree carries the mark of an error.
#[test]
fn compile_error_shown() {
    let mut state = editor_showing(Some("Classe : Personne"), "Attribut prenom : String");
    for intent in rename_intents(&state, "nom") {
        state.dispatch(intent);
    }
    state.prepare();
    let harness = driver(state);
    assert_eq!(
        description(&harness, Role::TextInput, "Nom").as_deref(),
        Some("classe `Personne` : `nom` est déjà déclaré dans la classe `Personne`")
    );
    // The first `nom` and the renamed one.
    let rows = harness
        .get_by_role(Role::Tree)
        .query_all_by_label("Attribut nom : String")
        .count();
    assert_eq!(rows, 2);
    assert_eq!(loaded(&harness, crate::icon::ERROR_MARK_URI), 1);
    harness.get_by_role(Role::Banner).get_by_label("✖ 1 erreur");
}

/// Scenario "Affichage des seuls éléments visibles", on the directory: a field hidden by its
/// condition has neither label nor widget in the accessibility tree, and the field after it
/// takes its row.
#[test]
fn hidden_field_not_drawn() {
    let mut app: serde_json::Value =
        serde_json::from_str(&example("annuaire/app.json")).expect("app.json");
    let person = app["presentations"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == "Personne")
        .expect("Personne");
    person["form"]["elements"] = serde_json::json!([
        { "_type_": "Field", "path": "nom" },
        { "_type_": "Field", "path": "prenom", "visible":
          { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "nom" } } },
        { "_type_": "Field", "path": "taille" }
    ]);
    let state = directory_with(
        &serde_json::to_string(&app).expect("JSON"),
        &example("annuaire/personnes.json"),
    );
    let harness = harness(show(state, "Dupont"));
    assert!(form(&harness).query_by_label("Prénom").is_none());
    let nom = rect(&harness, Role::TextInput, "Nom");
    let taille = rect(&harness, Role::TextInput, "Taille (m)");
    // The field after the hidden one is on the next row, right under `nom`.
    assert!(taille.top() > nom.bottom(), "{nom:?} {taille:?}");
    assert!(
        taille.top() - nom.bottom() < nom.height(),
        "{nom:?} {taille:?}"
    );
}

/// Scenario "Groupe masqué absent de l'affichage" (`form-view`): the form of `TexteLong`, of
/// base type `String`, shows the group `Chaîne` and its field `Motif`, and nothing of the hidden
/// group `Nombre`.
#[test]
fn hidden_group_of_a_data_type_not_drawn() {
    let harness = driver(editor_showing(None, "Type de donnée : TexteLong"));
    let form = form(&harness);
    assert!(form.query_by_label("Chaîne").is_some());
    assert!(
        is_enabled(&widget(&harness, Role::TextInput, "Motif")),
        "Motif disabled"
    );
    for label in ["Nombre", "Minimum", "Maximum"] {
        assert!(form.query_by_label(label).is_none(), "{label}");
    }
}

pub(crate) mod content;
