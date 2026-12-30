//! Tests of the drawing of a content field (specification `form-contents`), without a screen:
//! the rows of a condition in the model editor, shifted by their depth, their lists and buttons,
//! and the intents of the interactions.

use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{AppState, ContentLine, FormCell, Intent, Slot, ViewRef};

use super::{driver, editor_showing_in, editor_with, form, form_intents};
use crate::tests::{Recorder, scroll};

/// The editor on a copy of `test-data` whose source `modele` reads the metamodel itself, its form
/// showing the constraint `label` of the class `class`.
pub(crate) fn metamodel_showing(class: &str, label: &str) -> AppState {
    let app = ortelia_service::test_apps::model_editor_app().replace(
        "\"../annuaire/annuaire.model.json\"",
        "\"metamodel.model.json\"",
    );
    editor_showing_in(editor_with(&app), Some(class), label)
}

/// The editor, with a constraint created in `Personne` whose condition is of class `class`.
fn new_constraint(class: &str) -> AppState {
    let mut state = editor_showing_in(crate::tests::model_editor(), None, "Classe : Personne");
    state.dispatch(Intent::Action {
        view: "arbre".into(),
        action: "nouvelle-contrainte".into(),
    });
    state.prepare();
    let intent = {
        let Some(ViewRef::Form(form)) = state.view("proprietes") else {
            panic!("the form view");
        };
        let cell = form
            .form()
            .expect("a form")
            .cells
            .iter()
            .find_map(|cell| match cell {
                FormCell::Content(content) => Some(content),
                _ => None,
            })
            .expect("the field Condition");
        let Some(ContentLine::Empty {
            parent, reference, ..
        }) = form.content_lines(cell).first().cloned()
        else {
            panic!("an empty condition");
        };
        let class = form
            .content_classes(reference)
            .iter()
            .find(|(_, text)| text == class)
            .map(|(class, _)| *class);
        form.class_intent(cell, Slot::Empty { parent, reference }, class)
    };
    state.dispatch(intent);
    state.prepare();
    state
}

/// The lists of the classes of the rows, from top to bottom.
fn class_lists(harness: &Harness<'_, Recorder>) -> Vec<egui::Rect> {
    let mut rects: Vec<egui::Rect> = form(harness)
        .query_all_by_label("Classe")
        .filter(|node| node.accesskit_node().role() == Role::ComboBox)
        .map(|node| node.rect())
        .collect();
    rects.sort_by(|a, b| a.top().total_cmp(&b.top()));
    rects
}

/// Scenario "Lignes décalées".
#[test]
fn rows_shifted() {
    let harness = driver(metamodel_showing(
        "Classe : Class <- ModelElement",
        "Contrainte : cycleHeritage",
    ));
    let lists = class_lists(&harness);
    assert_eq!(lists.len(), 2, "{lists:?}");
    assert!(lists[1].left() > lists[0].left(), "{lists:?}");
    let path = form(&harness).get_by_role_and_label(Role::TextInput, "Chemin");
    assert_eq!(path.value().as_deref(), Some("superClass"));
}

/// Scenario "Ajout depuis l'interface".
#[test]
fn add_from_the_interface() {
    let mut harness = driver(new_constraint("Ou"));
    assert_eq!(class_lists(&harness).len(), 1);
    form(&harness).get_by_label("Ajouter").click();
    harness.run();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Comparaison")
        .click();
    harness.run();
    harness.run();
    let intents = form_intents(&mut harness);
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            Intent::Form {
                intent: ortelia_presentation::FormIntent::ContentAdd { .. },
                ..
            }
        )),
        "{intents:?}"
    );
    assert_eq!(class_lists(&harness).len(), 2);
}

/// The names of the buttons of the rows of `bornes`, in the language `lang`.
fn buttons_of_bornes(lang: &str) -> Harness<'static, Recorder> {
    let mut state = metamodel_showing("Classe : Feature <- ModelElement", "Contrainte : bornes");
    state.dispatch(Intent::SetLanguage(lang.into()));
    state.prepare();
    driver(state)
}

/// Scenario "Boutons d'une ligne en français".
#[test]
fn buttons_of_a_row_in_french() {
    let harness = buttons_of_bornes("fr");
    for name in ["Classe", "Monter", "Descendre", "Retirer", "Ajouter"] {
        assert!(
            form(&harness).query_all_by_label(name).next().is_some(),
            "{name}"
        );
    }
}

/// Scenario "Boutons d'une ligne en anglais".
#[test]
fn buttons_of_a_row_in_english() {
    let harness = buttons_of_bornes("en");
    for name in ["Class", "Move up", "Move down", "Remove", "Add"] {
        assert!(
            form(&harness).query_all_by_label(name).next().is_some(),
            "{name}"
        );
    }
}

/// The first field `Valeur` of the form, from the top.
fn first_value<'h>(harness: &'h Harness<'_, Recorder>) -> egui_kittest::Node<'h> {
    let mut nodes: Vec<_> = form(harness)
        .query_all_by_label("Valeur")
        .filter(|node| node.accesskit_node().role() == Role::TextInput)
        .collect();
    nodes.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    nodes.into_iter().next().expect("a field Valeur")
}

/// Typing in a field of a row copies the content at the first character: the field keeps the
/// focus and the text typed.
#[test]
fn typing_in_a_row_keeps_the_focus() {
    let mut harness = driver(metamodel_showing(
        "Classe : Feature <- ModelElement",
        "Contrainte : bornes",
    ));
    first_value(&harness).click();
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    for c in "-2".chars() {
        first_value(&harness).type_text(&c.to_string());
        harness.run();
    }
    let field = first_value(&harness);
    assert_eq!(field.value().as_deref(), Some("-2"));
    assert!(field.is_focused());
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Appliquer")
            .accesskit_node()
            .is_disabled()
    );
}

/// Gives the row of the condition of the form of `state`, its cell and its scoped form, to
/// `make`, which builds an intent; dispatches it.
fn in_row(
    state: &mut AppState,
    make: impl Fn(ortelia_presentation::FormRef<'_>, &ortelia_presentation::RowForm) -> Intent,
) {
    let intent = {
        let Some(ViewRef::Form(form)) = state.view("proprietes") else {
            panic!("the form view");
        };
        let cell = form
            .form()
            .expect("a form")
            .cells
            .iter()
            .find_map(|cell| match cell {
                FormCell::Content(content) => Some(content.clone()),
                _ => None,
            })
            .expect("the field Condition");
        let Some(ContentLine::Row(row)) = form.content_lines(&cell).first().cloned() else {
            panic!("a row");
        };
        let row_form = form.row_form(row.class).expect("a row form");
        make(form.row(&cell, &row), row_form)
    };
    state.dispatch(intent);
    state.prepare();
}

/// The fields of a row as wide as their value: a long path is not cut, and the list of the
/// class of an `Instance d'une classe` shows its target on one line, like every list.
#[test]
fn fields_of_a_row_as_wide_as_their_value() {
    let mut state = new_constraint("Instance d'une classe");
    let path = "superClass.superClass.superClass.name";
    in_row(&mut state, |row, row_form| {
        let field = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Widget(widget) if f.label == "Chemin" => Some(widget),
                _ => None,
            })
            .expect("the field Chemin");
        row.chosen_intent(field, path.to_owned())
    });
    in_row(&mut state, |row, row_form| {
        let link = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Link(link) => Some(link),
                _ => None,
            })
            .expect("the list Classe");
        let target = row
            .link_candidates(link)
            .into_iter()
            .find(|entry| entry.text == "Classe : Annuaire")
            .expect("the class Annuaire")
            .target;
        row.link_intent(link, target).expect("an intent")
    });
    let harness = driver(state);
    let lists: Vec<egui::Rect> = form(&harness)
        .query_all(egui_kittest::kittest::by().role(Role::ComboBox))
        .map(|node| node.rect())
        .collect();
    assert!(lists.len() >= 3, "{lists:?}");
    let height = harness.ctx.global_style().spacing.interact_size.y;
    for list in &lists {
        assert!(list.height() <= height + 0.5, "{lists:?}");
    }
    let field = form(&harness).get_by_role_and_label(Role::TextInput, "Chemin");
    assert_eq!(field.value().as_deref(), Some(path));
    let font = egui::FontId::proportional(
        harness.ctx.global_style().text_styles[&egui::TextStyle::Body].size,
    );
    let text = harness
        .ctx
        .fonts_mut(|fonts| fonts.layout_no_wrap(path.to_owned(), font, egui::Color32::WHITE))
        .size()
        .x;
    assert!(
        field.rect().width() > text,
        "{} {text}",
        field.rect().width()
    );
}

/// The constraint created in `Personne` with a condition of class `class` whose path is `path`.
pub(crate) fn condition_on(class: &str, path: &str) -> AppState {
    let mut state = new_constraint(class);
    in_row(&mut state, |row, row_form| {
        let field = row_form
            .fields
            .iter()
            .find_map(|f| match &f.cell {
                FormCell::Widget(widget) if f.label == "Chemin" => Some(widget),
                _ => None,
            })
            .expect("the field Chemin");
        row.chosen_intent(field, path.to_owned())
    });
    state
}

/// Scenarios "Nombre décimal en français" and "Date choisie dans le calendrier" in the
/// interface: the value of a comparison of `taille` is a number field, that of a comparison of
/// `date_naissance` a date field with its calendar button.
#[test]
fn typed_value_of_a_comparison() {
    let harness = driver(condition_on("Comparaison", "taille"));
    assert!(
        form(&harness)
            .query_all_by_label("Calendrier")
            .next()
            .is_none()
    );
    let value = form(&harness).get_by_role_and_label(Role::TextInput, "Valeur");
    assert_eq!(value.value().as_deref(), Some(""));
    let mut harness = driver(condition_on("Comparaison", "date_naissance"));
    form(&harness)
        .get_by_role_and_label(Role::Button, "Calendrier")
        .click();
    harness.run();
    harness.run();
    assert!(harness.query_by_label("Mois précédent").is_some());
}

/// Scenarios "Cases cochées" and "Cocher et décocher" in the interface: a value among of
/// `situation` shows one box per literal, without a button that adds; a click checks it.
#[test]
fn boxes_of_the_literals() {
    let mut harness = driver(condition_on("Valeur parmi", "situation"));
    for literal in ["CELIBATAIRE", "MARIE", "PACSE", "DIVORCE", "VEUF"] {
        let node = form(&harness).get_by_role_and_label(Role::CheckBox, literal);
        assert_eq!(
            node.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
    }
    assert!(
        form(&harness)
            .query_all_by_label("Ajouter")
            .next()
            .is_none()
    );
    form(&harness)
        .get_by_role_and_label(Role::CheckBox, "MARIE")
        .click();
    harness.run();
    harness.run();
    let marie = form(&harness).get_by_role_and_label(Role::CheckBox, "MARIE");
    assert_eq!(
        marie.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    assert!(
        !harness
            .get_by_role_and_label(Role::Button, "Appliquer")
            .accesskit_node()
            .is_disabled()
    );
}

/// The directory, its form showing the persons in a table (widget `ContentTable`): name, first
/// name and size; the second person is named `second`.
fn persons_in_a_table(second: &str) -> Harness<'static, Recorder> {
    let persons = serde_json::json!([ { "nom": "Dupont", "prenom": "Jean", "taille": 1.8 },
         { "nom": second, "prenom": "A" } ]);
    let mut state = persons_table(&persons, false);
    click_node(&mut state, 1);
    driver(state)
}

/// Clicks on the row `row` of the tree of the directory.
pub(crate) fn click_node(state: &mut AppState, row: usize) {
    state.dispatch(Intent::Tree {
        view: "arbre".into(),
        intent: ortelia_presentation::TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    });
    state.prepare();
}

/// The directory of `persons`, whose form of any class shows them in a table, with a filter or
/// not.
fn persons_table(persons: &serde_json::Value, filter: bool) -> AppState {
    let field = |path: &str| serde_json::json!({ "_type_": "Field", "path": path });
    let columns = serde_json::json!([field("nom"), field("prenom"), field("taille")]);
    persons_table_of(persons, filter, &columns)
}

/// As [`persons_table`], the form of a person having the elements `columns`, which the table shows
/// without a table section.
fn persons_table_of(
    persons: &serde_json::Value,
    filter: bool,
    columns: &serde_json::Value,
) -> AppState {
    let mut app: serde_json::Value =
        serde_json::from_str(&crate::tests::test_file("annuaire/app.json")).expect("JSON");
    // A form of any class: the directory is shown.
    let form_view = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
    assert_eq!(form_view["_type_"], "Form");
    form_view.as_object_mut().expect("widget").remove("class");
    let presentations = app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations");
    for presentation in presentations {
        match presentation["class"].as_str() {
            Some("Annuaire") => {
                presentation["form"] = serde_json::json!({ "elements": [
                    { "_type_": "Field", "path": "personnes",
                      "widget": { "_type_": "ContentTable" } } ] });
            }
            Some("Personne") => {
                presentation["form"] = serde_json::json!({ "elements": columns });
                presentation["table"] = serde_json::json!({ "filter": filter, "counter": filter });
            }
            _ => {}
        }
    }
    let mut state = crate::tests::directory_with(&app.to_string(), &persons.to_string());
    state.prepare();
    state
}

/// A directory of 400 persons, `P000` to `P399`.
fn many_persons() -> serde_json::Value {
    let person = |i: usize| serde_json::json!({ "nom": format!("P{i:03}"), "prenom": "A" });
    (0..400).map(person).collect()
}

/// The names in the cells drawn of the first column, from top to bottom, with their rectangles.
fn names_drawn(harness: &Harness<'_, Recorder>) -> Vec<(String, egui::Rect)> {
    fields(harness, "Nom")
}

/// The text fields of name `label` drawn in the form, from top to bottom: their texts and their
/// rectangles.
pub(super) fn fields(harness: &Harness<'_, Recorder>, label: &str) -> Vec<(String, egui::Rect)> {
    let mut fields: Vec<(String, egui::Rect)> = form(harness)
        .query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::TextInput)
        .map(|node| (node.value().unwrap_or_default(), node.rect()))
        .collect();
    fields.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    fields
}

/// As [`driver`], in a window large enough for the form to show the whole width of the table.
pub(super) fn wide_driver(state: AppState) -> Harness<'static, Recorder> {
    let builder = egui_kittest::HarnessBuilder::default().with_size([1600.0, 700.0]);
    let mut harness = crate::tests::dispatcher_of(builder, state);
    harness.run();
    harness
}

/// The part of the window where the form scrolls: between its banner, whose first element has the
/// role `first`, and its buttons.
pub(super) fn view(harness: &Harness<'_, Recorder>, first: Role) -> egui::Rect {
    let banner = harness.get_by_role(Role::Banner);
    let banner = banner.get_by_role(first).rect();
    let apply = harness
        .get_by_role_and_label(Role::Button, "Appliquer")
        .rect();
    let right = harness.ctx.content_rect().right();
    egui::Rect::from_x_y_ranges(banner.left()..=right, banner.bottom()..=apply.top())
}

/// Scenario "Longue table": the table stops at the bottom of the view and scrolls alone: only the
/// rows in sight are drawn, under the headers, which do not move.
#[test]
fn long_table_scrolled() {
    let mut state = persons_table(&many_persons(), false);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    let view = view(&harness, Role::Image);
    let top = column(&harness, "Nom").0;
    let shown = names_drawn(&harness);
    assert_eq!(shown[0].0, "P000");
    let expected = (view.height() / shown[0].1.height()) as usize + 1;
    assert!(
        shown.len() > 3 && shown.len() <= expected,
        "{}",
        shown.len()
    );

    let table = form(&harness).get_by_role(Role::Table).rect();
    assert!(table.bottom() <= view.bottom(), "{table:?} {view:?}");
    assert!(table.bottom() > view.bottom() - 12.0, "{table:?} {view:?}");

    scroll(&mut harness, shown[1].1.center(), -4000.0);
    let shown = names_drawn(&harness);
    assert!(shown.len() <= expected + 1, "{}", shown.len());
    let first: usize = shown[0].0[1..].parse().expect("a number");
    assert!((100..300).contains(&first), "{first}");
    let header = column(&harness, "Nom").0;
    assert_eq!(header, top);
    // The first row may be half under the headers, never wholly; one more row than those in
    // sight may be drawn below.
    assert!(shown[0].1.bottom() > header.bottom());
    let last = shown[shown.len() - 2].1;
    assert!(last.top() < table.bottom());
}

/// Scenario "Défilement": the person selected in the tree is the last one; the form of the
/// directory, which shows it in line, scrolls to its row, once.
#[test]
fn scrolled_to_the_object_received() {
    let mut state = persons_table(&many_persons(), false);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    click_node(&mut harness.state_mut().state, 401);
    harness.run_steps(30);
    let view = view(&harness, Role::Image);
    let shown = names_drawn(&harness);
    let last = shown.last().expect("a row");
    assert_eq!(last.0, "P399");
    assert!(view.contains_rect(last.1), "{view:?} {:?}", last.1);
    // Scrolled away, it does not come back.
    scroll(&mut harness, shown[1].1.center(), 3000.0);
    assert!(names_drawn(&harness).iter().all(|(name, _)| name != "P399"));
}

/// The first text field at the top of the form: the filter of its table.
fn filter_place(harness: &Harness<'_, Recorder>) -> egui::Rect {
    let fields = form(harness).query_all_by_role(Role::TextInput);
    let tops = fields.map(|node| node.rect());
    tops.min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the filter")
}

/// Clicks in the text field at `place`, then types `text`, one character per frame.
pub(super) fn type_at(harness: &mut Harness<'_, Recorder>, place: egui::Rect, text: &str) {
    let left = egui::pos2(place.left() + 10.0, place.center().y);
    harness.hover_at(left);
    harness.run();
    harness.drag_at(left);
    harness.drop_at(left);
    harness.run();
    for c in text.chars() {
        harness.event(egui::Event::Text(c.to_string()));
        harness.run();
    }
}

/// Ctrl+Z in the row that a filter put at the place of another: it never gives the text of the
/// other object.
#[test]
fn undo_after_a_filter() {
    let mut state = persons_table(&many_persons(), true);
    click_node(&mut state, 1);
    let mut harness = driver(state);
    let place = names_drawn(&harness)[0].1;
    type_at(&mut harness, place, "xy");
    assert_ne!(names_drawn(&harness)[0].0, "P000");
    let filter = filter_place(&harness);
    type_at(&mut harness, filter, "p399");
    let shown = names_drawn(&harness);
    assert_eq!((shown.len(), shown[0].0.as_str()), (1, "P399"));
    assert_eq!(shown[0].1, place);
    type_at(&mut harness, place, "");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run();
    assert_eq!(names_drawn(&harness)[0].0, "P399");
}

/// The filter of a table, above it, with the button that adds: typed one character per frame,
/// then cleared by its button.
#[test]
fn filter_typed_and_cleared() {
    let mut state = persons_table(&many_persons(), true);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    let place = filter_place(&harness);
    assert!(place.bottom() <= column(&harness, "Nom").0.top());
    let add = form(&harness)
        .get_by_role_and_label(Role::Button, "+ Ajouter")
        .rect();
    assert!(add.bottom() <= place.bottom(), "{add:?} {place:?}");
    form(&harness).get_by_label("400 / 400");
    let node = |harness: &Harness<'_, Recorder>, act: &dyn Fn(egui_kittest::Node<'_>)| {
        let fields = form(harness).query_all_by_role(Role::TextInput);
        act(fields
            .into_iter()
            .find(|n| n.rect() == place)
            .expect("the filter"));
    };
    node(&harness, &|node| node.click());
    harness.run();
    for c in "p399".chars() {
        node(&harness, &|node| node.type_text(&c.to_string()));
        harness.run();
    }
    let names: Vec<String> = names_drawn(&harness).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["P399"]);
    form(&harness).get_by_label("1 / 400");
    form(&harness)
        .get_by_role_and_label(Role::Button, "✖")
        .click();
    harness.run();
    assert_eq!(names_drawn(&harness)[0].0, "P000");
}

/// The place of the row selected of the table of the form.
fn selected_row(harness: &Harness<'_, Recorder>) -> Option<usize> {
    let Some(ViewRef::Form(form)) = harness.state().state.view("proprietes") else {
        panic!("the form view");
    };
    let cells = &form.form()?.cells;
    let cell = cells.iter().find_map(|cell| match cell {
        FormCell::Content(cell) => Some(cell),
        _ => None,
    })?;
    form.selected_row(cell)
}

/// The button `label` above the table of the form.
fn table_button<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> egui_kittest::Node<'h> {
    form(harness).get_by_role_and_label(Role::Button, label)
}

pub(super) fn is_enabled(harness: &Harness<'_, Recorder>, label: &str) -> bool {
    !table_button(harness, label).accesskit_node().is_disabled()
}

/// The value of the text field of the form that has the focus, with its rectangle.
pub(super) fn focused_field(harness: &Harness<'_, Recorder>) -> Option<(String, egui::Rect)> {
    (form(harness).query_all_by_role(Role::TextInput))
        .find(|node| node.is_focused())
        .map(|node| (node.value().unwrap_or_default(), node.rect()))
}

/// Scenario "Clic dans une cellule": the row is selected, the cell has the focus, and nothing is
/// to apply; the buttons above the table act on this row (scenario "Ligne supprimée").
#[test]
fn row_selected_by_a_click_then_removed() {
    let mut harness = persons_in_a_table("Durand");
    assert!(is_enabled(&harness, "+ Ajouter"));
    for button in ["Supprimer", "Monter", "Descendre"] {
        assert!(!is_enabled(&harness, button), "{button}");
    }
    let place = column(&harness, "Nom").1[1];
    type_at(&mut harness, place, "");
    assert_eq!(selected_row(&harness), Some(1));
    assert_eq!(
        focused_field(&harness).map(|(text, _)| text).as_deref(),
        Some("Durand")
    );
    let apply = harness.get_by_role_and_label(Role::Button, "Appliquer");
    assert!(apply.accesskit_node().is_disabled());
    assert!(is_enabled(&harness, "Supprimer") && is_enabled(&harness, "Monter"));
    assert!(!is_enabled(&harness, "Descendre"));

    table_button(&harness, "Monter").click();
    harness.run();
    let names = |harness: &Harness<'_, Recorder>| -> Vec<String> {
        names_drawn(harness).into_iter().map(|(n, _)| n).collect()
    };
    assert_eq!(names(&harness), ["Durand", "Dupont"]);
    assert_eq!(selected_row(&harness), Some(0));
    table_button(&harness, "Supprimer").click();
    harness.run();
    assert_eq!(names(&harness), ["Dupont"]);
    assert_eq!(selected_row(&harness), Some(0));
}

/// Scenario "Ligne ajoutée": the row added at the end of a long table is shown, and what is typed
/// next goes to its first cell.
#[test]
fn row_added_then_typed() {
    let mut state = persons_table(&many_persons(), false);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    table_button(&harness, "+ Ajouter").click();
    harness.run_steps(40);
    assert_eq!(selected_row(&harness), Some(400));
    for c in "Zoé".chars() {
        harness.event(egui::Event::Text(c.to_string()));
        harness.run();
    }
    let (text, place) = focused_field(&harness).expect("the focus");
    assert_eq!(text, "Zoé");
    let last = names_drawn(&harness).pop().expect("a row");
    assert_eq!(last, ("Zoé".to_owned(), place));
    let table = form(&harness).get_by_role(Role::Table).rect();
    assert!(table.contains_rect(place), "{table:?} {place:?}");
}

/// Scenario "Tab": from the last cell of a row to the first of the next, whose row is selected;
/// then down to rows that were not in sight, and back.
#[test]
fn tab_from_cell_to_cell() {
    let mut state = persons_table(&many_persons(), false);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    let place = column(&harness, "Taille (m)").1[0];
    type_at(&mut harness, place, "");
    assert_eq!(selected_row(&harness), Some(0));
    harness.key_press(Key::Tab);
    harness.run();
    let (text, _) = focused_field(&harness).expect("the focus");
    assert_eq!((text.as_str(), selected_row(&harness)), ("P001", Some(1)));

    // From a row at an edge of the table, four rows further, of three cells each.
    let table = form(&harness).get_by_role(Role::Table).rect();
    let in_sight = |harness: &Harness<'_, Recorder>| -> Vec<(usize, egui::Rect)> {
        (names_drawn(harness).into_iter())
            .filter(|(_, rect)| table.contains_rect(*rect))
            .map(|(name, rect)| (name[1..].parse().expect("a number"), rect))
            .collect()
    };
    let go = |harness: &mut Harness<'_, Recorder>, down: bool| {
        let rows = in_sight(harness);
        let (start, place) = if down { rows[rows.len() - 1] } else { rows[1] };
        type_at(harness, place, "");
        assert_eq!(selected_row(harness), Some(start));
        let modifiers = if down {
            Modifiers::NONE
        } else {
            Modifiers::SHIFT
        };
        for _ in 0..3 * 4 {
            harness.key_press_modifiers(modifiers, Key::Tab);
            harness.run_steps(8);
        }
        let end = if down { start + 4 } else { start - 4 };
        let (text, place) = focused_field(harness).expect("the focus");
        assert_eq!(text, format!("P{end:03}"));
        assert_eq!(selected_row(harness), Some(end));
        assert!(table.contains_rect(place), "{table:?} {place:?}");
    };
    go(&mut harness, true);
    go(&mut harness, true);
    go(&mut harness, false);
}

/// Tab stops on a radio button: its row is selected, as for any widget.
#[test]
fn tab_to_a_radio_button() {
    let persons = serde_json::json!([ { "nom": "A" }, { "nom": "B" } ]);
    let columns = serde_json::json!([
        { "_type_": "Field", "path": "nom" },
        { "_type_": "Field", "path": "situation", "widget": { "_type_": "RadioGroup" } } ]);
    let mut state = persons_table_of(&persons, false, &columns);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    let place = names_drawn(&harness)[1].1;
    type_at(&mut harness, place, "");
    assert_eq!(selected_row(&harness), Some(1));
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    let radios = form(&harness).query_all_by_role(Role::RadioButton);
    assert_eq!(radios.filter(|radio| radio.is_focused()).count(), 1);
    assert_eq!(selected_row(&harness), Some(0));
}

/// The rows are high enough for the longest text of a text area, wrapped in its column; the
/// height follows the rows that the filter shows.
#[test]
fn long_text_in_a_table() {
    let long = "un texte sans retour à la ligne ".repeat(12);
    let persons = serde_json::json!([ { "nom": "Aa", "notes": "court" },
        { "nom": "Bb", "notes": long }, { "nom": "Cc" } ]);
    let columns = serde_json::json!([ { "_type_": "Field", "path": "nom" },
        { "_type_": "Field", "path": "notes", "widget": { "_type_": "TextArea", "rows": 1 } } ]);
    let mut state = persons_table_of(&persons, true, &columns);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    let pitch = |harness: &Harness<'_, Recorder>| {
        let names = names_drawn(harness);
        names[1].1.top() - names[0].1.top()
    };
    let text_height = |harness: &Harness<'_, Recorder>| {
        let nodes = form(harness).query_all_by_label("Notes");
        let texts = nodes.filter(|n| n.accesskit_node().role() == Role::MultilineTextInput);
        texts.map(|n| n.rect().height()).fold(0.0, f32::max)
    };
    let all = pitch(&harness);
    assert!(all > 100.0, "{all}");
    // The rectangle of the field is that of its whole text.
    assert!(
        text_height(&harness) <= all,
        "{} {all}",
        text_height(&harness)
    );
    let filter = filter_place(&harness);
    type_at(&mut harness, filter, "c");
    assert_eq!(names_drawn(&harness).len(), 2);
    assert!(pitch(&harness) < 40.0, "{}", pitch(&harness));
    let cell = names_drawn(&harness)[0].1;
    type_at(&mut harness, cell, "x");
    form(&harness)
        .get_by_role_and_label(Role::Button, "✖")
        .click();
    harness.run();
    crate::tests::assert_near(pitch(&harness), all);
}

/// A table whose rows have problems and no column is drawn all the same.
#[test]
fn table_without_column() {
    let persons = serde_json::json!([ { "prenom": "A" }, { "prenom": "B" } ]);
    let mut state = persons_table_of(&persons, false, &serde_json::json!([]));
    click_node(&mut state, 1);
    let harness = wide_driver(state);
    assert!(is_enabled(&harness, "+ Ajouter"));
}

/// Scenario "Colonnes dans la largeur": a very long value does not push the other columns out.
#[test]
fn columns_within_the_width_of_the_form() {
    let harness = persons_in_a_table(&"Un nom interminable ".repeat(30));
    let view = view(&harness, Role::Image);
    for label in ["Nom", "Prénom", "Taille (m)"] {
        let (header, _) = column(&harness, label);
        assert!(
            view.x_range().contains(header.left()),
            "{label}: {header:?}"
        );
        assert!(header.right() <= view.right(), "{label}: {header:?}");
    }
}

/// A column widened with the mouse keeps its width; the others keep theirs.
#[test]
fn column_resized() {
    let mut state = persons_table(&many_persons(), false);
    click_node(&mut state, 1);
    let mut harness = wide_driver(state);
    let widths = |harness: &Harness<'_, Recorder>| {
        ["Nom", "Prénom", "Taille (m)"].map(|label| column(harness, label).0.width())
    };
    let before = widths(&harness);
    let header = column(&harness, "Nom").0;
    let edge = egui::pos2(header.right() + 4.0, header.center().y);
    harness.hover_at(edge);
    harness.run();
    harness.drag_at(edge);
    harness.run();
    harness.hover_at(edge - egui::vec2(60.0, 0.0));
    harness.run();
    harness.drop_at(edge - egui::vec2(60.0, 0.0));
    harness.run();
    let after = widths(&harness);
    assert!(
        (before[0] - after[0] - 60.0).abs() < 3.0,
        "{before:?} {after:?}"
    );
    assert_eq!(before[1..], after[1..]);
    // Kept when the rows change.
    let place = names_drawn(&harness)[0].1;
    type_at(&mut harness, place, "xyz");
    assert_eq!(widths(&harness), after);
}

/// The header `label` of the table of the form, then its cells from top to bottom.
pub(super) fn column(
    harness: &Harness<'_, Recorder>,
    label: &str,
) -> (egui::Rect, Vec<egui::Rect>) {
    let header = form(harness).get_by_role_and_label(Role::ColumnHeader, label);
    let cells = fields(harness, label);
    (
        header.rect(),
        cells.into_iter().map(|(_, rect)| rect).collect(),
    )
}

/// Scenario "Cellules alignées".
#[test]
fn cells_of_a_table_aligned() {
    let harness = persons_in_a_table("Un nom bien plus long que son en-tête et que les autres");
    let mut rows: Vec<Vec<egui::Rect>> = vec![Vec::new(); 2];
    let mut right = 0.0;
    for label in ["Nom", "Prénom", "Taille (m)"] {
        let (header, cells) = column(&harness, label);
        assert_eq!(cells.len(), 2, "{label}");
        for (row, cell) in cells.iter().enumerate() {
            // The room for the frame of the problems of a cell.
            crate::tests::assert_near(cell.left(), header.left() + 2.0);
            crate::tests::assert_near(cell.right(), header.right() - 2.0);
            assert!(cell.top() >= header.bottom(), "{label}");
            rows[row].push(*cell);
        }
        // The columns do not overlap.
        assert!(header.left() >= right, "{label}");
        right = header.right();
    }
    for row in rows {
        assert!(row.iter().all(|cell| cell.height() == row[0].height()));
    }
}

/// Scenario "Saisie dans une cellule".
#[test]
fn typing_in_a_cell_of_a_table() {
    // In the first column: a cell out of the view, which is narrow, takes no click.
    let mut harness = persons_in_a_table("Bo");
    let second = |harness: &Harness<'_, Recorder>| column(harness, "Nom").1[1];
    let field = |harness: &Harness<'_, Recorder>, rect: egui::Rect| {
        form(harness)
            .query_all_by_label("Nom")
            .find(|node| node.rect() == rect)
            .map(|node| (node.value(), node.is_focused()))
            .expect("the cell")
    };
    let rect = second(&harness);
    let node = |harness: &Harness<'_, Recorder>, act: &dyn Fn(egui_kittest::Node<'_>)| {
        let node = form(harness)
            .query_all_by_label("Nom")
            .find(|node| node.rect() == rect)
            .expect("the cell");
        act(node);
    };
    node(&harness, &|node| node.click());
    harness.run();
    for c in "nn".chars() {
        node(&harness, &|node| node.type_text(&c.to_string()));
        harness.run();
    }
    let (value, focused) = field(&harness, second(&harness));
    assert_eq!(value.map(|v| v.len()), Some(4));
    assert!(focused);
    let intents = form_intents(&mut harness);
    assert!(
        intents.iter().any(|intent| matches!(
            intent,
            Intent::Form {
                intent: ortelia_presentation::FormIntent::Owned { .. },
                ..
            }
        )),
        "{intents:?}"
    );
}
