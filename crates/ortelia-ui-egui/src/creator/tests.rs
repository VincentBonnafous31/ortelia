//! Tests of the drawing of the creation dialog and of its button, without a screen
//! (specifications `object-creator` and `form-view`): in the window of design of the directory,
//! drawn inside the main one, with the action `ajouter-personne` selected.

use egui::{Key, Role};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{AppState, Intent, TreeIntent};
use serde_json::{Value as Json, json};

use crate::OrteliaApp;
use crate::tests::design::{design_window, in_design, select_in_design, show_new_text};
use crate::tests::{Recorder, directory_copy, dispatcher_of, lock_app_tests};

const BUTTON: &str = "Nouveau texte";

/// The window of design, wide enough for its forms, the action selected.
fn action() -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let (dir, mut harness) = in_design(Harness::builder().with_size([1600.0, 1000.0]));
    select_in_design(&mut harness.state_mut().state, "Action : ajouter-personne");
    harness.run();
    (dir, harness)
}

/// The same, the dialog open.
fn opened() -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let (dir, mut harness) = in_design(Harness::builder().with_size([1600.0, 1000.0]));
    show_new_text(&mut harness);
    (dir, harness)
}

/// The widget `label` of the first row of the table of the actions, that of `ajouter-personne`.
fn first<'h>(harness: &'h Harness<'static, OrteliaApp>, role: Role, label: &str) -> Node<'h> {
    let table = harness.get_by_role(Role::Window).get_by_role(Role::Table);
    (table.query_all_by_role(role))
        .filter(|node| node.accesskit_node().label().as_deref() == Some(label))
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .unwrap_or_else(|| panic!("no {label}"))
}

fn dialog<'h>(harness: &'h Harness<'static, OrteliaApp>) -> Node<'h> {
    harness.get_by_role(Role::Dialog)
}

/// The text of the field `label` of the dialog.
fn text(harness: &Harness<'static, OrteliaApp>, label: &str) -> String {
    let field = dialog(harness).get_by_role_and_label(Role::TextInput, label);
    field.value().unwrap_or_default()
}

fn type_text(harness: &mut Harness<'static, OrteliaApp>, text: &str) {
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run();
}

fn create_active(harness: &Harness<'static, OrteliaApp>) -> bool {
    let button = dialog(harness).get_by_role_and_label(Role::Button, "Créer");
    !button.accesskit_node().is_disabled()
}

/// Scenario "Clic sur le bouton": the button `+` is after the list of the field, on its line,
/// and opens the dialog.
#[test]
fn click_on_the_button() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = action();
    {
        let list = first(&harness, Role::ComboBox, "Libellé").rect();
        let button = first(&harness, Role::Button, BUTTON);
        let place = button.rect();
        assert!(place.left() >= list.right(), "{list:?} {place:?}");
        assert!((place.center().y - list.center().y).abs() < 1.0);
        assert!(place.right() <= design_window(&harness).rect().right());
        button.click();
    }
    harness.run();
    let dialog = dialog(&harness);
    dialog.get_by_label(BUTTON);
    dialog.get_by_role_and_label(Role::Button, "Annuler");
    assert!(!create_active(&harness));
}

/// Scenarios "Saisie au clavier" and "Clic sur « Créer »": the first field has the focus, Tab
/// goes to the next one, and the text created is chosen in the field.
#[test]
fn typed_then_created() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    type_text(&mut harness, "essai");
    assert_eq!(text(&harness, "Clé"), "essai");
    harness.key_press(Key::Tab);
    harness.run();
    type_text(&mut harness, "Essai");
    assert_eq!(text(&harness, "fr"), "Essai");
    assert_eq!(text(&harness, "Clé"), "essai");
    assert!(create_active(&harness));
    dialog(&harness)
        .get_by_role_and_label(Role::Button, "Créer")
        .click();
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    // The window of design has now something to save.
    let list = first(&harness, Role::ComboBox, "Libellé");
    assert_eq!(list.value().as_deref(), Some("Texte : essai"));
}

/// Scenario "Clic hors de la boîte": the dialog stays open, with what was typed.
#[test]
fn click_outside() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    type_text(&mut harness, "essai");
    let title = dialog(&harness).get_by_label(BUTTON).rect();
    let outside = title.left_top() - egui::vec2(60.0, 60.0);
    harness.drag_at(outside);
    harness.run();
    harness.drop_at(outside);
    harness.run();
    assert_eq!(text(&harness, "Clé"), "essai");
}

/// Escape and « Annuler » close the dialog without creating anything; another opening begins
/// with empty fields, the first one with the focus.
#[test]
fn cancelled() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    type_text(&mut harness, "essai");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());

    first(&harness, Role::Button, BUTTON).click();
    harness.run();
    assert_eq!(text(&harness, "Clé"), "");
    type_text(&mut harness, "autre");
    assert_eq!(text(&harness, "Clé"), "autre");
    dialog(&harness)
        .get_by_role_and_label(Role::Button, "Annuler")
        .click();
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    assert!(
        !harness
            .state()
            .state
            .design()
            .expect("design")
            .is_modified()
    );
}

/// The problem of the key is on its field once something was typed, not before.
#[test]
fn problem_of_the_key() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = opened();
    let described = |harness: &Harness<'static, OrteliaApp>| {
        let field = dialog(harness).get_by_role_and_label(Role::TextInput, "Clé");
        field.accesskit_node().description()
    };
    assert_eq!(described(&harness), None);
    type_text(&mut harness, "annuaire-titre");
    assert!(described(&harness).is_some());
    assert!(!create_active(&harness));
}

/// The directory, its form showing the persons in a table of two columns, `nom` citing a creator
/// of persons.
fn persons_with_creator() -> (tempfile::TempDir, AppState) {
    let dir = directory_copy();
    let path = dir.path().join("annuaire.model.json");
    let model = std::fs::read_to_string(&path).expect("read");
    let model = model.replace(
        r#""name": "nom", "#,
        r#""name": "nom", "identifier": true, "#,
    );
    std::fs::write(&path, model).expect("write");

    let path = dir.path().join("app.json");
    let text = std::fs::read_to_string(&path).expect("read");
    let mut app: Json = serde_json::from_str(&text).expect("JSON");
    let form_view = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
    assert_eq!(form_view["_type_"], "Form");
    form_view.as_object_mut().expect("widget").remove("class");
    app["creators"] = json!([ { "id": "personne", "label": "action-ajouter-personne",
        "class": "Personne", "target": "/annuaire/personnes" } ]);
    for presentation in app["presentations"]["items"]
        .as_array_mut()
        .expect("a list")
    {
        let field = |path: &str| json!({ "_type_": "Field", "path": path });
        match presentation["class"].as_str() {
            Some("Annuaire") => {
                presentation["form"] = json!({ "elements": [ { "_type_": "Field",
                    "path": "personnes", "widget": { "_type_": "ContentTable" } } ] });
            }
            Some("Personne") => {
                presentation["form"] = json!({ "elements": [field("nom"), field("prenom")] });
                presentation["features"] = json!([ { "path": "nom", "creator": "personne" } ]);
            }
            _ => {}
        }
    }
    std::fs::write(&path, app.to_string()).expect("write");
    let mut state = AppState::open(&path);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    let click = TreeIntent::ClickRow {
        row: 1,
        toggle: false,
        range: false,
    };
    state.dispatch(Intent::tree("arbre", click));
    state.prepare();
    (dir, state)
}

/// In a cell of a table, the button is after the field, and Tab goes to the next cell without
/// stopping on it.
#[test]
fn tab_in_a_table() {
    let (_dir, state) = persons_with_creator();
    let builder = Harness::builder().with_size([1600.0, 700.0]);
    let mut harness = dispatcher_of(builder, state);
    harness.run();
    let table = |harness: &Harness<'_, Recorder>, label: &str| {
        let table = harness.get_by_role(Role::Table);
        let nodes = table.query_all_by_label(label);
        let first = nodes
            .filter(|node| node.accesskit_node().role() != Role::ColumnHeader)
            .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
        let node = first.unwrap_or_else(|| panic!("no cell {label}"));
        (node.rect(), node.is_focused())
    };
    let (name, button) = (
        table(&harness, "Nom").0,
        table(&harness, "Ajouter une personne").0,
    );
    assert!(button.left() >= name.right() && button.center().y > name.top());
    harness.drag_at(name.center());
    harness.run();
    harness.drop_at(name.center());
    harness.run();
    assert!(table(&harness, "Nom").1);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(table(&harness, "Prénom").1, "the next cell has the focus");
}

/// Scenario "Nom du bouton".
#[test]
fn button_in_english() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = action();
    let state = &mut harness.state_mut().state;
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    harness.run();
    first(&harness, Role::Button, "New text");
}
