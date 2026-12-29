//! Tests of the drawing of a tree view, without a screen (specifications `tree-view` and
//! `ui-texts`): the view-model displayed, the clicks and the keys turned into intents, the focus,
//! the scrolling to the current row, the names of the triangles, the master-detail of the
//! directory. On the directory of `test-data`, whose tree view `arbre` starts from the root, two
//! levels unfolded; the rows are looked for under the node of role `Tree`, the table showing the
//! same names.

use egui::{Key, Modifiers, Role, WidgetText};
use egui_kittest::kittest::{NodeT as _, Queryable};
use egui_kittest::{Harness, Node};
use ortelia_presentation::{AppState, Intent, TreeIntent, ViewRef};

use super::label_text;
use crate::form::tests::content::metamodel_showing;
use crate::tests::selection::{form_value, numbered_persons, press};
use crate::tests::{
    Recorder, WINDOW, cell, directory, directory_with, dispatcher_of, lock_app_tests, recorder_of,
    test_file,
};

/// The directory of `test-data` with the persons `persons`.
fn tree_directory_with(persons: &str) -> AppState {
    directory_with(&test_file("annuaire/app.json"), persons)
}

/// The directory of `test-data`.
fn tree_directory() -> AppState {
    directory()
}

/// Scenario "Partie montrée" (`object-labels`): the part in italics alone is slanted, in the
/// colour of the row.
#[test]
fn part_of_a_label_in_italics() {
    let mut state = metamodel_showing("Classe : Class <- ModelElement", "Classe : Import");
    state.prepare();
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("no tree");
    };
    let node = |label: &str| {
        (0..tree.row_count())
            .find_map(|row| tree.node(row).filter(|node| node.label.text() == label))
            .unwrap_or_else(|| panic!("no row {label}"))
    };
    egui::__run_test_ui(|ui| {
        let WidgetText::LayoutJob(job) =
            label_text(ui, &node("Classe : Class <- ModelElement").label)
        else {
            panic!("a text of several formats");
        };
        let sections: Vec<(&str, bool, egui::Color32)> = (job.sections.iter())
            .map(|section| {
                let range = &section.byte_range;
                let text = &job.text[range.start.0..range.end.0];
                (text, section.format.italics, section.format.color)
            })
            .collect();
        let row = egui::Color32::PLACEHOLDER;
        assert_eq!(
            sections,
            [
                ("Classe : Class ", false, row),
                ("<- ModelElement", true, row)
            ]
        );
        assert!(matches!(
            label_text(ui, &node("Classe : Import").label),
            WidgetText::Text(_)
        ));
    });
}

/// The node of the tree.
fn tree_node<'h>(harness: &'h Harness<'_, Recorder>) -> Node<'h> {
    harness.get_by_role(Role::Tree)
}

/// The label of the row `label` of the tree.
fn row<'h>(harness: &'h Harness<'_, Recorder>, label: &'h str) -> Node<'h> {
    tree_node(harness).get_by_label(label)
}

/// The triangles of the tree named `name`, from top to bottom.
fn triangles<'h>(harness: &'h Harness<'_, Recorder>, name: &'h str) -> Vec<Node<'h>> {
    let mut nodes: Vec<Node<'h>> = tree_node(harness).query_all_by_label(name).collect();
    nodes.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    nodes
}

/// The intents of the tree recorded.
fn tree_intents(harness: &Harness<'_, Recorder>) -> Vec<TreeIntent> {
    harness
        .state()
        .intents
        .iter()
        .filter_map(|intent| match intent {
            Intent::Tree { intent, .. } => Some(intent.clone()),
            _ => None,
        })
        .collect()
}

/// A harness that records the intents of the tree directory, after a first frame.
fn recorder() -> Harness<'static, Recorder> {
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), tree_directory());
    harness.run();
    harness
}

/// A click on the row `label` of the tree, with `modifiers` held, pressed in a frame of their
/// own before the click and released after it.
fn click_holding(harness: &mut Harness<'_, Recorder>, label: &str, modifiers: Modifiers) {
    harness.event(egui::Event::ModifiersChanged(modifiers));
    harness.run();
    row(harness, label).click();
    harness.run();
    harness.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    harness.run();
}

fn click_row(row: usize, toggle: bool, range: bool) -> TreeIntent {
    TreeIntent::ClickRow { row, toggle, range }
}

/// Scenario "Arbre de l'annuaire affiché".
#[test]
fn tree_of_the_directory_displayed() {
    let harness = recorder();
    let left = |label| row(&harness, label).rect().left();
    assert!(left("Racine") < left("Annuaire"));
    assert!(left("Annuaire") < left("Dupont"));
    // The root and the directory are unfolded: their triangles fold them.
    assert_eq!(triangles(&harness, "Replier").len(), 2);
    assert!(triangles(&harness, "Déplier").is_empty());
}

/// A label wider than the tree is neither cut nor wrapped: it widens the column, which scrolls
/// sideways, and its end goes beyond the view of the tree (here, under the table).
#[test]
fn long_label_not_cut() {
    let long = "Nom très long qui ne tient pas dans la largeur de l arbre";
    let persons = format!(r#"[{{ "nom": "{long}", "prenom": "P" }}]"#);
    let mut harness = recorder_of(
        Harness::builder().with_size(WINDOW),
        tree_directory_with(&persons),
    );
    harness.run();
    let label = row(&harness, long).rect();
    // The first widget of the table view: the first button of its toolbar.
    let table = harness
        .get_by_role_and_label(Role::Button, "Ajouter une personne")
        .rect();
    assert!(label.right() > table.left(), "{label:?} {table:?}");
}

/// Scenario "Clic sur le triangle de l'annuaire".
#[test]
fn click_on_the_triangle_of_the_directory() {
    let mut harness = recorder();
    triangles(&harness, "Replier")[1].click();
    harness.run();
    assert_eq!(tree_intents(&harness), [TreeIntent::Toggle { row: 1 }]);
}

/// Scenario "Clic, Ctrl+clic et Maj+clic sur des lignes": the rows are Racine, Annuaire, then
/// the persons in their order (Dupont, Martin, Bernard, Petit...).
#[test]
fn click_ctrl_click_and_shift_click_on_rows() {
    let mut harness = recorder();
    click_holding(&mut harness, "Dupont", Modifiers::NONE);
    click_holding(&mut harness, "Petit", Modifiers::COMMAND);
    click_holding(&mut harness, "Martin", Modifiers::SHIFT);
    assert_eq!(
        tree_intents(&harness),
        [
            click_row(2, false, false),
            click_row(5, true, false),
            click_row(3, false, true),
        ]
    );
}

/// Scenario "Double-clic sur une ligne".
#[test]
fn double_click_on_a_row() {
    // One frame per event: at the default step of 0.25 s, the two releases would be 0.75 s
    // apart, past the delay of a double click (0.3 s).
    let mut harness = recorder_of(
        Harness::builder().with_size(WINDOW).with_step_dt(0.05),
        tree_directory(),
    );
    harness.run();
    let annuaire = row(&harness, "Annuaire");
    annuaire.click();
    annuaire.click();
    harness.run();
    assert!(
        tree_intents(&harness).contains(&TreeIntent::Toggle { row: 1 }),
        "{:?}",
        tree_intents(&harness)
    );
}

/// Scenario "Focus après un clic".
#[test]
fn focus_after_a_click() {
    let mut harness = recorder();
    row(&harness, "Annuaire").click();
    harness.run();
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::ArrowLeft);
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::ArrowUp);
    assert_eq!(
        tree_intents(&harness),
        [
            click_row(1, false, false),
            TreeIntent::SelectNext,
            TreeIntent::CollapseOrParent,
            TreeIntent::ExpandOrFirstChild,
            TreeIntent::SelectPrevious,
        ]
    );
}

/// Scenario "Flèche bas sous la dernière ligne visible": a directory of 50 persons in a window
/// where the tree shows only its first rows.
#[test]
fn arrow_down_below_the_last_visible_row() {
    let _lock = lock_app_tests();
    let state = tree_directory_with(&numbered_persons(50));
    let mut harness = dispatcher_of(
        Harness::builder().with_size(egui::vec2(800.0, 300.0)),
        state,
    );
    harness.run();
    let bottom = harness.ctx.content_rect().bottom();
    let last = tree_node(&harness)
        .get_all_by_role(Role::Label)
        .filter(|label| label.rect().bottom() <= bottom)
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .and_then(|label| label.accesskit_node().value())
        .expect("a visible row");
    let number: usize = last["Nom ".len()..].parse().expect("a number");
    assert!(number < 40, "only the first rows are visible: {number}");
    row(&harness, &last).click();
    harness.run();
    for _ in 0..3 {
        press(&mut harness, Key::ArrowDown);
    }
    let selected = format!("Nom {:02}", number + 3);
    let Some(ViewRef::Tree(tree)) = harness.state().state.view("arbre") else {
        panic!("a tree")
    };
    // The rows of the persons follow the root and the directory.
    assert!(tree.is_selected(number + 3 + 2), "{selected}");
    let label = row(&harness, &selected).rect();
    assert!(label.bottom() <= bottom + 0.5, "{label:?}, bottom {bottom}");
}

/// Scenario "Triangles en français" (`ui-texts`).
#[test]
fn triangles_in_french() {
    let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), tree_directory());
    harness.run();
    triangles(&harness, "Replier")[1].click();
    harness.run();
    harness.run();
    let left = |nodes: Vec<Node<'_>>| nodes.iter().map(|n| n.rect().top()).collect::<Vec<_>>();
    let collapse = left(triangles(&harness, "Replier"));
    let expand = left(triangles(&harness, "Déplier"));
    assert_eq!((collapse.len(), expand.len()), (1, 1));
    // The root, above, folds; the directory, below, unfolds.
    assert!(collapse[0] < expand[0]);
}

/// Scenario "Triangles en anglais" (`ui-texts`).
#[test]
fn triangles_in_english() {
    let mut state = tree_directory();
    state.dispatch(Intent::SetLanguage("en".into()));
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    assert_eq!(triangles(&harness, "Collapse").len(), 2);
}

/// A harness that runs the directory as the executable: the intents are dispatched.
fn driver() -> Harness<'static, Recorder> {
    let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), tree_directory());
    harness.run();
    harness
}

/// The names of the rows selected in the table `personnes`, as the presentation gives them to
/// the interface for their highlighting.
fn table_selection(harness: &Harness<'_, Recorder>) -> Vec<String> {
    let Some(ViewRef::Table(table)) = harness.state().state.view("personnes") else {
        panic!("the table personnes")
    };
    (0..table.row_count())
        .filter(|&row| table.is_selected(row))
        .map(|row| match table.cell(row, 0).value {
            ortelia_presentation::Cell::Text(text) => text,
            cell => panic!("{cell:?}"),
        })
        .collect()
}

/// The labels of the rows highlighted in the tree.
fn tree_selection(harness: &Harness<'_, Recorder>) -> Vec<String> {
    let Some(ViewRef::Tree(tree)) = harness.state().state.view("arbre") else {
        panic!("the tree arbre")
    };
    (0..tree.row_count())
        .filter(|&row| tree.is_selected(row))
        .map(|row| tree.label(row))
        .collect()
}

/// Scenario "Clic sur une personne de l'arbre".
#[test]
fn click_on_a_person_of_the_tree() {
    let _lock = lock_app_tests();
    let mut harness = driver();
    row(&harness, "Dupont").click();
    harness.run();
    assert_eq!(form_value(&harness, "Nom"), "Dupont");
    assert_eq!(table_selection(&harness), ["Dupont"]);
}

/// Scenario "Clic sur l'annuaire".
#[test]
fn click_on_the_directory() {
    let _lock = lock_app_tests();
    let mut harness = driver();
    cell(&harness, "Dupont").click();
    harness.run();
    assert_eq!(form_value(&harness, "Nom"), "Dupont");
    row(&harness, "Annuaire").click();
    harness.run();
    assert_eq!(form_value(&harness, "Nom"), "");
    assert!(table_selection(&harness).is_empty());
}

/// Scenario "Personne choisie dans la table", in the interface.
#[test]
fn person_chosen_in_the_table() {
    let _lock = lock_app_tests();
    let mut harness = driver();
    cell(&harness, "Martin").click();
    harness.run();
    assert_eq!(tree_selection(&harness), ["Martin"]);
}

/// Scenario "Personne cachée sous l'annuaire replié", in the interface.
#[test]
fn person_hidden_under_the_folded_directory() {
    let _lock = lock_app_tests();
    let mut harness = driver();
    triangles(&harness, "Replier")[1].click();
    harness.run();
    cell(&harness, "Martin").click();
    harness.run();
    assert!(tree_selection(&harness).is_empty());
    assert!(tree_node(&harness).query_by_label("Martin").is_none());
    let Some(ViewRef::Tree(tree)) = harness.state().state.view("arbre") else {
        panic!("the tree arbre")
    };
    assert!(!tree.expanded(1));
}

/// The images of the tree whose vertical middle is within the row of the label `label`, left of
/// it.
fn images_of_row(harness: &Harness<'_, Recorder>, label: &str) -> usize {
    let label = row(harness, label).rect();
    tree_node(harness)
        .query_all_by_role(Role::Image)
        .filter(|image| {
            let rect = image.rect();
            (label.top()..=label.bottom()).contains(&rect.center().y)
                && rect.right() <= label.left()
        })
        .count()
}

/// Scenarios "Icônes affichées" (`tree-view`) and "Icône dans la première image" (`icons`): the
/// harness has drawn one frame only when it is built.
#[test]
fn icons_displayed_in_the_first_frame() {
    let harness = recorder_of(Harness::builder().with_size(WINDOW), tree_directory());
    assert_eq!(images_of_row(&harness, "Racine"), 0);
    assert_eq!(images_of_row(&harness, "Annuaire"), 1);
    assert_eq!(images_of_row(&harness, "Dupont"), 1);
    // The image is drawn at once: the texture of the icon is already loaded.
    let loaded = harness
        .ctx
        .tex_manager()
        .read()
        .allocated()
        .filter(|(_, meta)| meta.name.starts_with("bytes://ortelia/icon/"))
        .count();
    assert_eq!(loaded, 2);
}

// --- Button "Follow selection" ---

/// The button "Follow selection" named `name`, if drawn.
fn follow_button<'h>(harness: &'h Harness<'_, Recorder>, name: &'h str) -> Option<Node<'h>> {
    harness.query_by_role_and_label(Role::Button, name)
}

/// `true` if the button is shown active: its state for AccessKit.
fn is_active(button: &Node<'_>) -> bool {
    button.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// Scenario "Bouton de l'éditeur" (`tree-view`): active before the click, the click gives the
/// intent of the tree `arbre`, inactive after.
#[test]
fn button_of_the_editor() {
    let mut harness = dispatcher_of(
        Harness::builder().with_size(WINDOW),
        crate::tests::model_editor(),
    );
    harness.run();
    let button = follow_button(&harness, "Suivre la sélection").expect("button");
    assert!(is_active(&button));
    assert_eq!(
        button.accesskit_node().description().as_deref(),
        Some("Suivre la sélection"),
        "the tooltip"
    );
    button.click();
    harness.run();
    assert!(harness.state().intents.iter().any(|intent| matches!(
        intent,
        Intent::Tree { view, intent: TreeIntent::ToggleFollow } if view == "arbre"
    )));
    harness.run();
    let button = follow_button(&harness, "Suivre la sélection").expect("button");
    assert!(!is_active(&button));
}

/// Scenario "Bouton en anglais" (`ui-texts`).
#[test]
fn button_in_english() {
    let mut state = crate::tests::model_editor();
    state.dispatch(Intent::SetLanguage("en".into()));
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    assert!(follow_button(&harness, "Follow selection").is_some());
}

/// Scenario "Arbre sans bouton" (`tree-view`): the directory has none.
#[test]
fn directory_without_button() {
    let harness = recorder();
    for name in ["Suivre la sélection", "Tout déplier", "Tout replier"] {
        assert!(follow_button(&harness, name).is_none(), "{name}");
    }
}

/// The directory whose tree has the two folding buttons.
fn directory_with_folding() -> AppState {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    let tree = &mut app["window"]["content"]["children"][0]["widget"];
    tree["expandAll"] = true.into();
    tree["collapseAll"] = true.into();
    directory_with(&app.to_string(), &numbered_persons(3))
}

/// Scenario "Boutons de dépliage" (`tree-view`).
#[test]
fn folding_buttons() {
    let _lock = lock_app_tests();
    let mut harness = dispatcher_of(
        Harness::builder().with_size(WINDOW),
        directory_with_folding(),
    );
    harness.run();
    for name in ["Tout replier", "Tout déplier"] {
        follow_button(&harness, name).expect(name).click();
        harness.run();
    }
    let given: Vec<&TreeIntent> = (harness.state().intents.iter())
        .filter_map(|intent| match intent {
            Intent::Tree { view, intent } if view == "arbre" => Some(intent),
            _ => None,
        })
        .collect();
    assert_eq!(given, [&TreeIntent::CollapseAll, &TreeIntent::ExpandAll]);
    // The arrows still move in the rows.
    press(&mut harness, Key::ArrowDown);
    assert!(harness.state().intents.iter().any(|intent| matches!(
        intent,
        Intent::Tree {
            intent: TreeIntent::SelectNext,
            ..
        }
    )));
}

/// Scenario "Saisie dans l'arbre" (`tree-view`): typed letter by letter, the field keeps the focus.
#[test]
fn filter_typed_in_a_tree() {
    let _lock = lock_app_tests();
    let fields = |app: &str| {
        let state = directory_with(app, &numbered_persons(3));
        let mut harness = dispatcher_of(Harness::builder().with_size(WINDOW), state);
        harness.run();
        let count = harness.query_all_by_role(Role::TextInput).count();
        (harness, count)
    };
    let app = test_file("annuaire/app.json");
    let mut with_filter: serde_json::Value = serde_json::from_str(&app).expect("JSON");
    with_filter["window"]["content"]["children"][0]["widget"]["filter"] = true.into();
    let (_, without) = fields(&app);
    let (mut harness, count) = fields(&with_filter.to_string());
    assert_eq!(count, without + 1);

    let field = |harness: &Harness<'_, _>| {
        let inputs = harness.query_all_by_role(Role::TextInput);
        let left = |a: &egui_kittest::Node<'_>, b: &egui_kittest::Node<'_>| {
            a.rect().left().total_cmp(&b.rect().left())
        };
        inputs.min_by(left).expect("the field of the tree").click();
    };
    field(&harness);
    harness.run();
    for letter in ["d", "u", "p"] {
        harness.event(egui::Event::Text(letter.into()));
        harness.run();
    }
    let Some(ViewRef::Tree(tree)) = harness.state().state.view("arbre") else {
        panic!("a tree")
    };
    assert_eq!(tree.filter(), Some("dup"));
}

/// Scenario "Boutons en anglais" of the folding buttons (`ui-texts`).
#[test]
fn folding_buttons_in_english() {
    let _lock = lock_app_tests();
    let mut state = directory_with_folding();
    state.dispatch(Intent::SetLanguage("en".into()));
    let mut harness = recorder_of(Harness::builder().with_size(WINDOW), state);
    harness.run();
    for name in ["Expand all", "Collapse all"] {
        assert!(follow_button(&harness, name).is_some(), "{name}");
    }
}

/// The state in a window too low for 50 persons, drawn once.
fn low_window(state: AppState) -> Harness<'static, Recorder> {
    window_of(state, 450.0)
}

/// The state in a window of height `height`, drawn once.
fn window_of(state: AppState, height: f32) -> Harness<'static, Recorder> {
    let size = egui::vec2(800.0, height);
    let mut harness = dispatcher_of(Harness::builder().with_size(size), state);
    harness.run();
    harness
}

/// Runs the frames of a scroll: it is animated, a few frames of 0.25 s.
fn run_scroll(harness: &mut Harness<'_, Recorder>) {
    for _ in 0..6 {
        harness.run();
    }
}

fn assert_above_the_bottom(harness: &Harness<'_, Recorder>, label: &Node<'_>) {
    let (label, bottom) = (label.rect(), harness.ctx.content_rect().bottom());
    assert!(label.bottom() <= bottom + 0.5, "{label:?}, bottom {bottom}");
}

/// Scenario "Personne révélée hors de la zone visible" (`tree-view`): the tree of a directory
/// of 50 persons that follows the selection scrolls to the fiftieth, chosen in the table.
#[test]
fn person_revealed_outside_the_visible_area() {
    person_revealed_in_a_window_of(450.0);
}

/// Scenario "Arbre bas": the rows scroll in the height of the view, however low.
#[test]
fn person_revealed_in_a_low_tree() {
    person_revealed_in_a_window_of(170.0);
}

fn person_revealed_in_a_window_of(height: f32) {
    let _lock = lock_app_tests();
    let app = test_file("annuaire/app.json").replacen(
        r#""receive": ["personne"],
            "contextMenu""#,
        r#""receive": ["personne"],
            "followSelection": true,
            "contextMenu""#,
        1,
    );
    assert!(app.contains("followSelection"));
    let state = directory_with(&app, &numbered_persons(50));
    let mut harness = window_of(state, height);
    let bottom = harness.ctx.content_rect().bottom();
    assert!(
        tree_node(&harness)
            .query_by_label("Nom 49")
            .is_none_or(|label| label.rect().top() > bottom),
        "the fiftieth person, `Nom 49`, is not visible at first"
    );
    // The fiftieth person chosen in the table, sorted by name: its last row.
    harness.state_mut().state.dispatch(Intent::table(
        "personnes",
        ortelia_presentation::TableIntent::ClickRow {
            row: 49,
            toggle: false,
            range: false,
        },
    ));
    harness.state_mut().state.prepare();
    run_scroll(&mut harness);
    let Some(ViewRef::Tree(tree)) = harness.state().state.view("arbre") else {
        panic!("a tree")
    };
    assert!(tree.is_selected(49 + 2));
    assert_above_the_bottom(&harness, &row(&harness, "Nom 49"));
}

/// Scenario "Personne révélée dans un onglet caché" (`tab-stacks`): the person was chosen before
/// the tree was ever drawn; the first time its tab is shown, the tree scrolls to this person.
#[test]
fn person_revealed_in_a_hidden_tab() {
    let _lock = lock_app_tests();
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    let split = &mut app["window"]["content"];
    split["children"][0]["widget"]["followSelection"] = serde_json::json!(true);
    // The tree is the second tab: the first is current.
    let mut children = split["children"].take();
    children.as_array_mut().expect("children").reverse();
    *split = serde_json::json!({ "_type_": "TabStack", "id": "general", "children": children });
    let mut state = directory_with(&app.to_string(), &numbered_persons(50));
    state.prepare();
    state.dispatch(Intent::table(
        "personnes",
        ortelia_presentation::TableIntent::ClickRow {
            row: 49,
            toggle: false,
            range: false,
        },
    ));
    state.prepare();
    let mut harness = low_window(state);
    harness.state_mut().state.dispatch(Intent::ShowTab {
        stack: "general".to_owned(),
        tab: "arbre".to_owned(),
    });
    run_scroll(&mut harness);
    assert_above_the_bottom(&harness, &row(&harness, "Nom 49"));
}

/// The directory of 50 persons, whose table is in a hidden tab of the stack `pile`, which follows
/// the selection if `follows`, after a click on the fiftieth person in the tree.
fn chosen_beside_a_hidden_table(follows: bool) -> Harness<'static, Recorder> {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    let split = &mut app["window"]["content"]["children"][1];
    let table = split["children"][0].take();
    *split = serde_json::json!({ "_type_": "TabStack", "id": "pile", "weight": 80,
        "followSelection": follows, "children": [
            { "_type_": "View", "id": "vide", "widget": { "_type_": "Empty" } }, table ] });
    let state = directory_with(&app.to_string(), &numbered_persons(50));
    let mut harness = low_window(state);
    let click = Intent::tree("arbre", click_row(49 + 2, false, false));
    harness.state_mut().state.dispatch(click);
    run_scroll(&mut harness);
    harness
}

/// Scenario "Ligne visible" (`tab-stacks`).
#[test]
fn row_visible_in_the_tab_shown() {
    let _lock = lock_app_tests();
    let harness = chosen_beside_a_hidden_table(true);
    assert_above_the_bottom(&harness, &cell(&harness, "Nom 49"));
}

/// Scenario "Ligne changée dans une table cachée" (`tab-stacks`).
#[test]
fn row_visible_in_the_tab_chosen() {
    let _lock = lock_app_tests();
    let mut harness = chosen_beside_a_hidden_table(false);
    harness.state_mut().state.dispatch(Intent::ShowTab {
        stack: "pile".to_owned(),
        tab: "personnes".to_owned(),
    });
    run_scroll(&mut harness);
    assert_above_the_bottom(&harness, &cell(&harness, "Nom 49"));
}
