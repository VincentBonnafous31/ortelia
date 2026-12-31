//! Tests of the drawing of the choice dialog and of the button of a field, without a screen
//! (specifications `object-chooser` and `form-view`): the button `…` after a widget, its intent,
//! the rows of the dialog, and the clicks and keys turned into intents of the dialog. In the
//! model editor on the metamodel, whose constraint `facetteMotif` of `DataType` compares the path
//! `baseType.name`; the dialog is looked for in its node of role `Dialog`, the tree of the window
//! showing the same labels.

use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{
    AppState, ChooserIntent, ContentLine, FieldValue, FormCell, FormIntent, Intent, Owner,
    TreeIntent, ViewRef,
};

use crate::form::tests::content::metamodel_showing;
use crate::form::tests::{editor_showing, form};
use crate::tests::{
    Recorder, WINDOW, directory_with, dispatcher_of, field_intent, recorder_of, show, take_intents,
    test_file,
};

/// The name of the button of a chooser, for the accessibility.
const OPEN: &str = "Choisir…";

/// The editor on the metamodel, its form showing the constraint `facetteMotif` of `DataType`.
pub(crate) fn pattern_constraint() -> AppState {
    metamodel_showing("Classe : DataType <- Type", "Contrainte : facetteMotif")
}

/// The intent of the button of the field `Chemin` whose text is `value`, in a row of the content
/// of the form, as the presentation gives it.
fn path_button_intent(state: &AppState, value: &str) -> Intent {
    let Some(ViewRef::Form(shown)) = state.view("proprietes") else {
        panic!("the form view");
    };
    let content = shown
        .form()
        .expect("a form")
        .cells
        .iter()
        .find_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        })
        .expect("a content field");
    shown
        .content_lines(content)
        .iter()
        .find_map(|line| {
            let ContentLine::Row(row) = line else {
                return None;
            };
            let scoped = shown.row(content, row);
            shown.row_form(row.class)?.fields.iter().find_map(|field| {
                let FormCell::Widget(widget) = &field.cell else {
                    return None;
                };
                let text = matches!(scoped.value(widget), FieldValue::Text(t) if t == value);
                let button =
                    (field.label == "Chemin" && text).then(|| scoped.chooser(widget))??;
                Some(scoped.chooser_intent(&button))
            })
        })
        .unwrap_or_else(|| panic!("no field Chemin {value}"))
}

/// `state`, the dialog of the path `baseType.name` of `facetteMotif` open.
pub(crate) fn with_dialog(mut state: AppState) -> AppState {
    let intent = path_button_intent(&state, "baseType.name");
    state.dispatch(intent);
    state.prepare();
    assert!(state.chooser().is_some());
    state
}

/// A harness that records the intents of `state`, after a first frame.
fn recorder(state: AppState) -> Harness<'static, Recorder> {
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    harness
}

/// The node of the dialog.
fn dialog<'h>(harness: &'h Harness<'_, Recorder>) -> Node<'h> {
    harness.get_by_role(Role::Dialog)
}

/// The node of the tree of the dialog.
fn dialog_tree<'h>(harness: &'h Harness<'_, Recorder>) -> Node<'h> {
    dialog(harness).get_by_role(Role::Tree)
}

/// The labels of the rows of the dialog, from top to bottom, with their left edge.
fn dialog_rows(harness: &Harness<'_, Recorder>) -> Vec<(String, f32)> {
    let mut rows: Vec<(String, f32, f32)> = dialog_tree(harness)
        .query_all_by_role(Role::Label)
        .map(|node| {
            let rect = node.rect();
            (node.value().unwrap_or_default(), rect.top(), rect.left())
        })
        .collect();
    rows.sort_by(|a, b| a.1.total_cmp(&b.1));
    rows.into_iter()
        .map(|(label, _, left)| (label, left))
        .collect()
}

/// The intents of the dialog recorded since the last call.
fn chooser_intents(harness: &mut Harness<'_, Recorder>) -> Vec<ChooserIntent> {
    take_intents(harness)
        .into_iter()
        .filter_map(|intent| match intent {
            Intent::Chooser(intent) => Some(intent),
            _ => None,
        })
        .collect()
}

/// The button of the chooser on the right of `widget`, on its line.
fn button_after<'h>(harness: &'h Harness<'_, Recorder>, widget: &Node<'_>) -> Node<'h> {
    let rect = widget.rect();
    form(harness)
        .query_all_by_label(OPEN)
        .filter(|button| {
            let b = button.rect();
            b.left() >= rect.right() && b.center().y > rect.top() && b.center().y < rect.bottom()
        })
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .unwrap_or_else(|| panic!("no button after {:?}", widget.accesskit_node().label()))
}

fn is_enabled(node: &Node<'_>) -> bool {
    !node.accesskit_node().is_disabled()
}

// --- The button of a field ---

/// Scenario "Clic sur le bouton": the button of the field `Chemin` of a row of the condition,
/// after it, on its line, gives the intent that opens the dialog of this field and this row; the
/// field is disabled: a path is only chosen.
#[test]
fn click_on_the_button_of_a_row() {
    let state = pattern_constraint();
    let expected = path_button_intent(&state, "baseType.name");
    let mut harness = recorder(state);
    let field = form(&harness)
        .query_all_by_role_and_label(Role::TextInput, "Chemin")
        .find(|node| node.value().as_deref() == Some("baseType.name"))
        .expect("the field Chemin of the comparison");
    assert!(!is_enabled(&field));
    let button = button_after(&harness, &field);
    assert!(is_enabled(&button));
    button.click();
    harness.run();
    assert_eq!(take_intents(&mut harness), [expected]);
}

/// Scenario "Super-classe": the list of the super class of a class, then its button, active; a
/// click gives the intent that opens the dialog of the field of the object shown.
#[test]
fn click_on_the_button_of_the_super_class() {
    let mut harness = recorder(editor_showing(None, "Classe : Personne"));
    let list = form(&harness).get_by_role_and_label(Role::ComboBox, "Super-classe");
    let button = button_after(&harness, &list);
    assert!(is_enabled(&button));
    button.click();
    harness.run();
    let intents = take_intents(&mut harness);
    assert!(
        matches!(
            intents.as_slice(),
            [Intent::OpenChooser {
                owner: Owner::Shown,
                ..
            }]
        ),
        "{intents:?}"
    );
}

/// The directory whose field `Nom` of a person cites a chooser of the persons of its directory.
fn directory_with_chooser() -> AppState {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    app["choosers"] = serde_json::json!([ { "_type_": "TreeChooser", "id": "essai", "source": "..",
        "selectable": [ { "class": "Personne" } ], "result": "Path" } ]);
    let personne = app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == "Personne")
        .expect("Personne");
    personne["features"] = serde_json::json!([ { "path": "nom", "chooser": "essai" } ]);
    directory_with(&app.to_string(), &test_file("annuaire/personnes.json"))
}

/// Scenario "Formulaire sans objet": the button is drawn after the field, disabled, and active
/// once a person is shown.
#[test]
fn button_disabled_without_object() {
    let state = directory_with_chooser();
    assert_eq!(state.status_bar(), None, "{:?}", state.open_errors());
    let harness = recorder(state);
    let field = form(&harness).get_by_role_and_label(Role::TextInput, "Nom");
    assert!(!is_enabled(&button_after(&harness, &field)));
    let harness = recorder(show(directory_with_chooser(), "Dupont"));
    let field = form(&harness).get_by_role_and_label(Role::TextInput, "Nom");
    let button = button_after(&harness, &field);
    assert!(is_enabled(&button));
    assert!(button.rect().left() > field.rect().right());
}

// --- The dialog ---

/// Scenario "Lignes de la boîte": its title, the row of `DataType`, then its properties
/// indented, those of the type of `baseType` further, each with its icon; « Choisir » active (the
/// row `name` under `baseType` is selected), « Annuler ».
#[test]
fn rows_of_the_dialog() {
    let harness = recorder(with_dialog(pattern_constraint()));
    let dialog = dialog(&harness);
    dialog.get_by_label("Chemin");
    let rows = dialog_rows(&harness);
    let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(labels[0], "Classe : DataType <- Type");
    assert!(labels.contains(&"Attribut pattern : String"), "{labels:?}");
    let base_type = labels
        .iter()
        .position(|l| l.starts_with("Référence baseType"))
        .unwrap_or_else(|| panic!("{labels:?}"));
    assert_eq!(labels[base_type + 1], "Attribut name : Identifier");
    let (root, property, below) = (rows[0].1, rows[1].1, rows[base_type + 1].1);
    assert!(root < property && property < below, "{rows:?}");
    assert_eq!(
        dialog_tree(&harness).query_all_by_role(Role::Image).count(),
        rows.len()
    );
    assert!(is_enabled(
        &dialog.get_by_role_and_label(Role::Button, "Choisir")
    ));
    assert!(is_enabled(
        &dialog.get_by_role_and_label(Role::Button, "Annuler")
    ));
}

/// Scenario "Triangle d'une ligne": the triangle of `baseType` folds it, without selecting it.
#[test]
fn triangle_of_a_row() {
    let mut harness = recorder(with_dialog(pattern_constraint()));
    let mut triangles: Vec<Node<'_>> = dialog_tree(&harness)
        .query_all_by_label("Replier")
        .collect();
    triangles.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    // The root, then `baseType`, the last of the properties of `DataType`.
    assert_eq!(triangles.len(), 2);
    let base_type = dialog_rows(&harness)
        .iter()
        .position(|(l, _)| l.starts_with("Référence baseType"))
        .expect("baseType");
    triangles[1].click();
    harness.run();
    assert_eq!(
        chooser_intents(&mut harness),
        [ChooserIntent::Toggle { row: base_type }]
    );
}

/// A click on a row gives the click of the dialog on this row.
#[test]
fn click_on_a_row() {
    let mut harness = recorder(with_dialog(pattern_constraint()));
    dialog_tree(&harness)
        .get_by_label("Attribut pattern : String")
        .click();
    harness.run();
    assert_eq!(
        chooser_intents(&mut harness),
        [ChooserIntent::Click { row: 3 }]
    );
}

/// A double click on a row: its first click, then the double click of the dialog.
#[test]
fn double_click_on_a_row() {
    // One frame per event: at the default step of 0.25 s, the two clicks would be too far apart.
    let mut harness = recorder_of(
        Harness::builder().with_size(WINDOW).with_step_dt(0.05),
        with_dialog(pattern_constraint()),
    );
    harness.run();
    let pattern = dialog_tree(&harness).get_by_label("Attribut pattern : String");
    pattern.click();
    pattern.click();
    harness.run();
    assert_eq!(
        chooser_intents(&mut harness),
        [
            ChooserIntent::Click { row: 3 },
            ChooserIntent::DoubleClick { row: 3 }
        ]
    );
}

/// « Choisir » and « Annuler » give their intents.
#[test]
fn choose_and_cancel() {
    let mut harness = recorder(with_dialog(pattern_constraint()));
    dialog(&harness)
        .get_by_role_and_label(Role::Button, "Choisir")
        .click();
    harness.run();
    assert_eq!(chooser_intents(&mut harness), [ChooserIntent::Choose]);
    dialog(&harness)
        .get_by_role_and_label(Role::Button, "Annuler")
        .click();
    harness.run();
    assert_eq!(chooser_intents(&mut harness), [ChooserIntent::Cancel]);
}

/// Escape cancels the dialog.
#[test]
fn escape_cancels() {
    let mut harness = recorder(with_dialog(pattern_constraint()));
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(chooser_intents(&mut harness), [ChooserIntent::Cancel]);
}

/// Ctrl+S, which saves the modified model, does nothing while the dialog is open.
#[test]
fn shortcuts_of_the_window_ignored() {
    let mut state = pattern_constraint();
    for make in [
        |form: ortelia_presentation::FormRef<'_>, field: &_| {
            form.type_intent(field, "autre".to_owned())
        },
        |form: ortelia_presentation::FormRef<'_>, field: &_| form.commit_intent(field),
    ] {
        let intent = field_intent(&state, "Nom", make);
        state.dispatch(intent);
        state.prepare();
    }
    state.dispatch(Intent::form("proprietes", FormIntent::Apply));
    state.prepare();
    let mut harness = recorder(state);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert!(!take_intents(&mut harness).is_empty(), "Ctrl+S saves");
    {
        let state = &mut harness.state_mut().state;
        let intent = path_button_intent(state, "baseType.name");
        state.dispatch(intent);
        state.prepare();
    }
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert_eq!(take_intents(&mut harness), []);
}

/// The labels of the rows of the dialog drawn, from top to bottom: those in view.
fn labels_in_view(harness: &Harness<'_, Recorder>) -> Vec<String> {
    dialog_rows(harness)
        .into_iter()
        .map(|(label, _)| label)
        .collect()
}

/// The dialog of the super class of the class shown, opened by its button.
fn open_super_class(harness: &mut Harness<'_, Recorder>) {
    let list = form(harness).get_by_role_and_label(Role::ComboBox, "Super-classe");
    button_after(harness, &list).click();
    harness.run();
    assert!(harness.state().state.chooser().is_some());
}

/// The first time an opening is drawn, the row selected comes into view: a dialog that opens
/// after another one scrolled to its end still shows its current value, egui keeping the
/// offset under the same identifier.
#[test]
fn current_value_in_view() {
    let state = metamodel_showing("Classe : Not <- Condition", "Classe : Not <- Condition");
    let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    open_super_class(&mut harness);
    assert!(
        labels_in_view(&harness)
            .iter()
            .any(|l| l == "Classe : Condition")
    );
    // To the end of the classes, then closed.
    let first = dialog_tree(&harness)
        .query_all_by_role(Role::Label)
        .next()
        .expect("a row")
        .rect();
    harness.hover_at(first.center());
    harness.run();
    for _ in 0..5 {
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -10.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
    harness.run_steps(30);
    assert!(
        labels_in_view(&harness)
            .iter()
            .all(|l| l != "Classe : Feature <- ModelElement")
    );
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().state.chooser().is_none());

    let row = |state: &AppState| match state.view("arbre") {
        Some(ViewRef::Tree(tree)) => (0..tree.row_count())
            .find(|&row| tree.label(row) == "Classe : Attribute <- Feature")
            .expect("Attribute"),
        _ => panic!("no tree"),
    };
    let row = row(&harness.state().state);
    harness.state_mut().state.dispatch(Intent::tree(
        "arbre",
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    ));
    harness.state_mut().state.prepare();
    harness.run();
    open_super_class(&mut harness);
    harness.run();
    assert!(
        labels_in_view(&harness)
            .iter()
            .any(|l| l == "Classe : Feature <- ModelElement"),
        "{:?}",
        labels_in_view(&harness)
    );
}
