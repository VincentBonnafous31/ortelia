//! Tests of the drawing of a content field (specification `form-contents`), without a screen:
//! the rows of a condition in the model editor, shifted by their depth, their lists and buttons,
//! and the intents of the interactions.

use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{AppState, ContentLine, FormCell, Intent, Slot, ViewRef};

use super::{driver, editor_showing_in, editor_with, form, form_intents};
use crate::tests::Recorder;

/// The editor on a copy of `examples` whose source `modele` reads the metamodel itself, its form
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
        "Classe : Class",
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
    let mut state = metamodel_showing("Classe : Feature", "Contrainte : bornes");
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
    let mut harness = driver(metamodel_showing("Classe : Feature", "Contrainte : bornes"));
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
    let mut app: serde_json::Value =
        serde_json::from_str(&crate::tests::example("annuaire/app.json")).expect("JSON");
    // A form of any class: the directory is shown.
    let form_view = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
    assert_eq!(form_view["_type_"], "Form");
    form_view.as_object_mut().expect("widget").remove("class");
    let presentations = app["presentations"].as_array_mut().expect("presentations");
    let form_of = |fields: &[&str], widget: Option<&str>| {
        let elements: Vec<serde_json::Value> = (fields.iter())
            .map(|path| match widget {
                Some(widget) => serde_json::json!({ "_type_": "Field", "path": path,
                    "widget": { "_type_": widget } }),
                None => serde_json::json!({ "_type_": "Field", "path": path }),
            })
            .collect();
        serde_json::json!({ "elements": elements })
    };
    for presentation in presentations {
        match presentation["class"].as_str() {
            Some("Annuaire") => {
                presentation["form"] = form_of(&["personnes"], Some("ContentTable"));
            }
            Some("Personne") => {
                presentation["form"] = form_of(&["nom", "prenom", "taille"], None);
            }
            _ => {}
        }
    }
    let mut state = crate::tests::directory_with(
        &app.to_string(),
        &serde_json::json!([ { "nom": "Dupont", "prenom": "Jean", "taille": 1.8 },
             { "nom": second, "prenom": "A" } ])
        .to_string(),
    );
    state.prepare();
    state.dispatch(Intent::Tree {
        view: "arbre".into(),
        intent: ortelia_presentation::TreeIntent::ClickRow {
            row: 1,
            toggle: false,
            range: false,
        },
    });
    state.prepare();
    driver(state)
}

/// The header `label` of the table of the form, then its cells from top to bottom.
fn column(harness: &Harness<'_, Recorder>, label: &str) -> (egui::Rect, Vec<egui::Rect>) {
    let header = form(harness).get_by_role_and_label(Role::Label, label);
    let mut cells: Vec<egui::Rect> = form(harness)
        .query_all_by_label(label)
        .filter(|node| node.accesskit_node().role() == Role::TextInput)
        .map(|node| node.rect())
        .collect();
    cells.sort_by(|a, b| a.top().total_cmp(&b.top()));
    (header.rect(), cells)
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
            crate::tests::assert_near(cell.left(), header.left());
            crate::tests::assert_near(cell.right(), cells[0].right());
            assert!(cell.top() >= header.bottom(), "{label}");
            rows[row].push(*cell);
        }
        // The columns do not overlap.
        assert!(header.left() >= right, "{label}");
        right = cells[0].right();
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
                intent: ortelia_presentation::FormIntent::Row { .. },
                ..
            }
        )),
        "{intents:?}"
    );
}
