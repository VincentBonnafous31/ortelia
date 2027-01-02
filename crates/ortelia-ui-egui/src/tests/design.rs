//! Tests of the window of design in the interface (specification `design-mode`): egui_kittest
//! cannot open a native window, and egui draws it as an `egui::Window` inside the main one.

use egui::{Key, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use ortelia_presentation::{
    AppState, ContentCell, ContentLine, FormCell, FormGrid, FormIntent, FormRef, Intent, LinkFate,
    MenuNode, Slot, TreeDetail, TreeIntent, ViewRef, WindowGeometry,
};
use serde_json::json;

use crate::OrteliaApp;
use crate::tests::saving::modified;
use crate::tests::{
    WINDOW, assert_near, directory_copy, drag, edited, lock_app_tests, places_in, presentation_of,
    show, unfold_third_level,
};

/// The application of a copy of the directory, entered in design mode, in a harness of the
/// whole egui application, which draws the window of design inside the main one.
pub(crate) fn in_design(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    in_design_with(builder, |_| {})
}

/// The same, the window of design as high as its user would make it to edit the presentations.
pub(crate) fn in_high_design(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    in_design_of(builder, |_| {}, Some((1000.0, 850.0)))
}

/// The same as [`in_design`], the files of the copy changed by `edit` before.
fn in_design_with(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
    edit: impl FnOnce(&tempfile::TempDir),
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    in_design_of(builder, edit, None)
}

fn in_design_of(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
    edit: impl FnOnce(&tempfile::TempDir),
    size: Option<(f32, f32)>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let dir = directory_copy();
    edit(&dir);
    let mut state = AppState::open(&dir.path().join("app.json"));
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "{:?}", state.open_errors());
    if let Some((width, height)) = size {
        state.dispatch(Intent::DesignWindowChanged(WindowGeometry {
            width,
            height,
            position: None,
        }));
    }
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    (dir, harness)
}

/// The entries « Mode design » shown: check boxes whose label starts with it (the shortcut
/// follows).
fn design_entries<'a>(harness: &'a Harness<'static, OrteliaApp>) -> Vec<egui_kittest::Node<'a>> {
    harness
        .query_all_by_role(Role::CheckBox)
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Mode design"))
        })
        .collect()
}

/// The node of the window of design: the window of egui of its title, a star before it or not.
pub(crate) fn design_window<'a>(
    harness: &'a Harness<'static, OrteliaApp>,
) -> egui_kittest::Node<'a> {
    let mut windows = harness.query_all_by_role(Role::Window);
    let titled = |label: String| label.ends_with("Annuaire — Design");
    (windows.find(|node| node.accesskit_node().label().is_some_and(titled)))
        .expect("the window of design")
}

/// Scenario "Champ suivi d'un bouton": the list of the title of a window created takes the focus,
/// and not its button `+`.
#[test]
fn first_field_with_a_button() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size(WINDOW));
    let state = &mut harness.state_mut().state;
    // The window of the directory leaves its place to a new one.
    select_in_design(state, "Fenêtre");
    let mut design = |intent: Intent| {
        state.dispatch(Intent::Design(Box::new(intent)));
        state.prepare();
    };
    design(Intent::action("arbre", "supprimer"));
    design(Intent::ConfirmDelete(ortelia_presentation::LinkFate::Keep));
    select_in_design(state, "* Application : Annuaire des personnes");
    let create = Intent::action("arbre", "nouvelle-fenetre");
    state.dispatch(Intent::Design(Box::new(create)));
    harness.run();
    let focused: Vec<Role> = (harness.query_all_by(|node| node.is_focused()))
        .map(|node| node.accesskit_node().role())
        .collect();
    assert_eq!(focused, [Role::ComboBox]);
}

/// Scenario "Entrée par la bascule" in the interface: the entry « Mode design » of the menu
/// « Affichage », a check box, gives the toggle; the window of design then shows the tree of the
/// editor on the model of the directory.
#[test]
fn entry_by_the_menu() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let state = AppState::open(&dir.path().join("app.json"));
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.get_by_label("Affichage").click();
    harness.run();
    let entries = design_entries(&harness);
    let [entry] = entries.as_slice() else {
        panic!("one entry « Mode design »");
    };
    assert_eq!(
        entry.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False)
    );
    entry.click();
    harness.run();
    harness.run();
    assert!(harness.state().state.design().is_some());
    let window = design_window(&harness);
    window
        .get_by_role(Role::Tree)
        .get_by_label("Package : annuaire");
}

/// The views of the two applications keep their own state: a click on a row of the tree of the
/// editor selects it there, and the tree of the directory, a view of the same identifier
/// `arbre`, keeps its selection.
#[test]
fn views_apart() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    unfold_third_level(&mut harness.state_mut().state);
    harness.run();
    design_window(&harness)
        .get_by_role(Role::Tree)
        .get_by_label("Classe : Personne")
        .click();
    harness.run();
    harness.run();
    let name = design_window(&harness)
        .get_by_role(Role::Form)
        .get_by_role_and_label(Role::TextInput, "Nom")
        .value();
    assert_eq!(name.as_deref(), Some("Personne"));
    // The form of the directory, in the main window, still shows nobody.
    let names: Vec<_> = harness
        .query_all_by_role_and_label(Role::TextInput, "Nom")
        .filter_map(|node| node.value())
        .filter(|value| !value.is_empty())
        .collect();
    assert_eq!(names, ["Personne"], "{names:?}");
}

/// The menu bar of the window of design has its own entry « Mode design », checked; a click
/// leaves the design mode, and the window is no longer drawn.
#[test]
fn exit_by_the_menu_of_the_window_of_design() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    design_window(&harness).get_by_label("Affichage").click();
    harness.run();
    let entries = design_entries(&harness);
    assert_eq!(
        entries.len(),
        1,
        "only the menu of the window of design is open"
    );
    assert_eq!(
        entries[0].accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True)
    );
    entries[0].click();
    harness.run();
    harness.run();
    assert!(harness.state().state.design().is_none());
    assert!(
        harness
            .query_by_role_and_label(Role::Window, "Annuaire — Design")
            .is_none()
    );
}

/// The main window asks for its data after the models: the window of design waits, disabled, and
/// Annuler gives it back.
#[test]
fn window_of_design_waits_for_the_data() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let mut state = modified(&dir);
    state.dispatch(Intent::ToggleDesign);
    let mut harness = Harness::builder()
        .with_size([1200.0, 800.0])
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    let disabled = |harness: &Harness<'static, OrteliaApp>| {
        design_window(harness)
            .get_by_label("Affichage")
            .accesskit_node()
            .is_disabled()
    };
    assert!(!disabled(&harness));
    harness.state_mut().state.dispatch(Intent::RequestClose);
    harness.run();
    assert!(disabled(&harness));
    harness.state_mut().state.dispatch(Intent::CloseDialog);
    harness.run();
    assert!(!disabled(&harness));
}

/// The directory of a copy in design mode, the attribute `attribute` of `Personne` (the label of
/// its row) changed by `change`, as the user does in the window of design: the intents of its
/// field `field`, then Appliquer.
fn attribute_changed(
    mut state: AppState,
    attribute: &str,
    field: &str,
    change: impl Fn(&FormRef<'_>, &ortelia_presentation::FieldCell) -> Vec<Intent>,
) -> AppState {
    let in_design = |intent| Intent::Design(Box::new(intent));
    state.prepare();
    if state.design().is_none() {
        state.dispatch(Intent::ToggleDesign);
        state.prepare();
    }
    let row_of = |state: &AppState, label: &str| match state.design().and_then(|d| d.view("arbre"))
    {
        Some(ViewRef::Tree(tree)) => (0..tree.row_count()).find(|&row| tree.label(row) == label),
        _ => panic!("no tree"),
    };
    if row_of(&state, attribute).is_none() {
        select_in_design(&mut state, "Classe : Personne");
        let row = row_of(&state, "Classe : Personne").expect("the class");
        state.dispatch(in_design(Intent::tree("arbre", TreeIntent::Toggle { row })));
        state.prepare();
    }
    select_in_design(&mut state, attribute);
    let intents = crate::form::tests::field_intents(
        state.design().expect("design mode"),
        field,
        |form, field| {
            let mut intents = change(form, field);
            intents.push(form.intent(FormIntent::Apply));
            intents
        },
    );
    for intent in intents {
        state.dispatch(in_design(intent));
    }
    state.prepare();
    state
}

/// A copy of the directory whose preview is not up to date: `prenom`, cited by `app.json`,
/// deleted in the window of design.
pub(crate) fn stale_preview(dir: &tempfile::TempDir) -> AppState {
    let state = AppState::open(&dir.path().join("app.json"));
    // Its field `Nom` unchanged: the object is shown, and nothing is applied.
    let mut state = attribute_changed(state, "Attribut prenom : String", "Nom", |_, _| Vec::new());
    let deletion = Intent::Action {
        view: "arbre".into(),
        action: "supprimer".into(),
    };
    for intent in [deletion, Intent::ConfirmDelete(LinkFate::Keep)] {
        state.dispatch(Intent::Design(Box::new(intent)));
        state.prepare();
    }
    assert!(state.preview_stale().is_some());
    state
}

/// Scenarios "Modèle en erreur puis corrigé" and "Erreurs d'`app.json` montrées"
/// (`model-preview`) in the interface: the text in the status bar of both windows; a click opens
/// the reasons in the window clicked.
#[test]
fn stale_preview_in_both_windows() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let state = stale_preview(&dir);
    let mut harness = Harness::builder()
        .with_size([1200.0, 800.0])
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    let text = "Aperçu non à jour";
    let buttons = harness.query_all_by_role_and_label(Role::Button, text);
    assert_eq!(buttons.count(), 2);
    // Its models are modified: the asterisk before its title.
    harness
        .get_by_role_and_label(Role::Window, "*Annuaire — Design")
        .get_by_role_and_label(Role::Button, text)
        .click();
    harness.run();
    let state = &harness.state().state;
    assert!(state.dialog().is_none());
    let dialog = state.design().expect("design").dialog().expect("reasons");
    assert_eq!(dialog.title, text);
    assert!(dialog.lines.iter().any(|line| line.contains("prenom")));
}

/// Scenario "Valeurs absentes comptées" (`model-preview`) in the interface: a label, which
/// opens nothing.
#[test]
fn absent_values_in_the_status_bar() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let state = AppState::open(&dir.path().join("app.json"));
    assert_eq!(state.preview_lost(), None);
    // `nombre_enfants` becomes a date: no whole number is one.
    let mut state = retyped(state, "Attribut nombre_enfants : Int", "Date");
    state.prepare();
    let text = state.preview_lost().expect("values absent").to_owned();
    assert!(text.ends_with("valeurs absentes de l'aperçu"), "{text}");
    let mut harness = Harness::builder()
        .with_size([1200.0, 800.0])
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.get_by_label(&text);
}

/// The attribute of the row `attribute` given the base type `type_name`, in the window of
/// design.
fn retyped(state: AppState, attribute: &str, type_name: &str) -> AppState {
    // Its field `Nom` unchanged: the object is shown, and nothing is applied.
    let mut state = attribute_changed(state, attribute, "Nom", |_, _| Vec::new());
    let intents = {
        let design = state.design().expect("design mode");
        let Some(ViewRef::Form(form)) = design.view("proprietes") else {
            panic!("no form");
        };
        let grid = form.form().expect("a form");
        let (cell, entry) = (grid.cells.iter())
            .filter_map(|cell| match cell {
                ortelia_presentation::FormCell::Link(link) => Some(link),
                _ => None,
            })
            .find_map(|link| {
                let mut entries = form.link_candidates(link).into_iter();
                let entry = entries.find(|entry| entry.text.ends_with(type_name))?;
                Some((link, entry))
            })
            .expect("the list of the types");
        vec![
            form.link_intent(cell, entry.target).expect("a choice"),
            form.intent(FormIntent::Apply),
        ]
    };
    for intent in intents {
        state.dispatch(Intent::Design(Box::new(intent)));
    }
    state
}

/// Scenario "Sélection et tri gardés" (`model-preview`) in the interface: after a rebuild, the
/// table keeps the focus and the selection, and the tiles their shares.
#[test]
fn focus_and_tiles_kept_after_a_rebuild() {
    let _lock = lock_app_tests();
    let dir = directory_copy();
    let state = show(AppState::open(&dir.path().join("app.json")), "Dupont");
    let mut harness = Harness::builder()
        .with_size(WINDOW)
        .build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    // The left of the form, which the shares of the tiles place: its first field is the first
    // of this name, the window of design, where there is one, being drawn after.
    let form_left = |harness: &Harness<'static, OrteliaApp>| {
        let mut names = harness.query_all_by_role_and_label(Role::TextInput, "Nom");
        names.next().expect("the form").rect().left()
    };
    let left = form_left(&harness);
    let table = crate::table::focus_id(&harness.ctx, "personnes");
    harness.ctx.memory_mut(|memory| memory.request_focus(table));
    harness.run();
    assert!(harness.ctx.memory(|memory| memory.has_focus(table)));

    let state = std::mem::replace(
        &mut harness.state_mut().state,
        AppState::open(&dir.path().join("app.json")),
    );
    let layout = |state: &AppState| match state.view("personnes") {
        Some(ViewRef::Table(table)) => table.layout(),
        _ => panic!("a table"),
    };
    let before = layout(&state);
    let state = attribute_changed(
        state,
        "Attribut nom : String",
        "Borne inférieure",
        |f, c| vec![f.type_intent(c, "0".into()), f.commit_intent(c)],
    );
    assert_ne!(layout(&state), before, "built again");
    harness.state_mut().state = state;
    harness.run();
    assert!(harness.ctx.memory(|memory| memory.has_focus(table)));
    assert!((form_left(&harness) - left).abs() < 0.5);
    match harness.state().state.view("personnes") {
        Some(ViewRef::Table(table)) => {
            assert!((0..table.row_count()).any(|row| table.is_selected(row)));
        }
        _ => panic!("a table"),
    }
}

/// Selects the node `label` of the tree of the window of design; if it is not shown, the third level
/// is unfolded first.
pub(crate) fn select_in_design(state: &mut AppState, label: &str) {
    if let Some(action) = label.strip_prefix("Action : ") {
        select_in_design(state, "Actions");
        return select_row_in_design(state, action);
    }
    let row_of = |state: &AppState| match state.design().and_then(|d| d.view("arbre")) {
        Some(ViewRef::Tree(tree)) => (0..tree.row_count()).find(|&row| tree.label(row) == label),
        _ => panic!("no tree"),
    };
    let row = row_of(state).or_else(|| {
        unfold_third_level(state);
        row_of(state)
    });
    let click = TreeIntent::ClickRow {
        row: row.unwrap_or_else(|| panic!("no {label}")),
        toggle: false,
        range: false,
    };
    state.dispatch(Intent::Design(Box::new(Intent::tree("arbre", click))));
    state.prepare();
}

/// Selects the row `name` in the table that shows the form of its row: that of the actions.
fn select_row_in_design(state: &mut AppState, name: &str) {
    let Some(ViewRef::Form(form)) = state.design().and_then(|d| d.view("proprietes")) else {
        panic!("no form")
    };
    let table = (form.form().expect("a form").cells.iter()).find_map(|cell| match cell {
        FormCell::Content(content) if content.has_row_form() => Some(content),
        _ => None,
    });
    let table = table.expect("a table with the form of its row");
    let column = &form.content_columns(table).expect("columns")[0];
    let named = |row: &&&ortelia_presentation::RowLine| {
        let shown = form.table_cell(table, row, column).expect("a cell");
        match shown.cell {
            FormCell::Widget(widget) => {
                matches!(shown.form.value(widget), ortelia_presentation::FieldValue::Text(text) if text == name)
            }
            _ => false,
        }
    };
    let rows = form.table_rows(table);
    let row = rows
        .iter()
        .find(named)
        .unwrap_or_else(|| panic!("no {name}"));
    let intent = form.select_intent(table, row);
    state.dispatch(Intent::Design(Box::new(intent)));
    state.prepare();
}

/// Shows the form of the labels in the window of design of the directory.
pub(crate) fn show_labels(harness: &mut Harness<'static, OrteliaApp>) {
    select_in_design(&mut harness.state_mut().state, "Libellés");
    harness.run();
}

/// The same, of the icons.
pub(crate) fn show_icons(harness: &mut Harness<'static, OrteliaApp>) {
    select_in_design(&mut harness.state_mut().state, "Icônes");
    harness.run();
}

/// The table of the icons in the window of design of a copy of the directory that declares, after
/// its own, the icons `ids` of the library, each in a colour of its own.
pub(crate) fn icons_shown(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
    ids: &[(&str, &str)],
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    use ortelia_service::library::Background;
    let (dir, mut harness) = in_design_with(builder, |dir| {
        edited(dir, "app.json", |app| {
            let icons = app["icons"]["items"].as_array_mut().expect("icons");
            for (id, color) in ids {
                let file = format!("icons/{id}.svg");
                let svg = ortelia_service::test_apps::library_svg(id, color, Background::None);
                std::fs::write(dir.path().join(&file), svg).expect("written");
                icons.push(serde_json::json!({ "id": id, "file": file }));
            }
        });
    });
    show_icons(&mut harness);
    (dir, harness)
}

/// The node of the units, in the window of design of a copy of the directory that declares a
/// quantity and the units shown at first; the quantity is selected.
pub(crate) fn units_shown(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let (dir, mut harness) = in_design_with(builder, |dir| {
        edited(dir, "app.json", |app| {
            app["units"] = serde_json::json!({
                "quantities": [ { "name": "debit", "units": [
                    { "name": "m3/s", "symbol": "m³/s" },
                    { "name": "m3/h", "symbol": "m³/h", "factor": 0.000_277_777_777_777_777_8 },
                    { "name": "L/s", "symbol": "l/s", "factor": 0.001 } ] } ],
                "shown": [ { "unit": "km" }, { "unit": "m3/h" } ] });
        });
    });
    select_in_design(&mut harness.state_mut().state, "Unités");
    harness.run();
    let state = &mut harness.state_mut().state;
    let intent = {
        let Some(ViewRef::Form(form)) = state.design().and_then(|d| d.view("proprietes")) else {
            panic!("the form of the units");
        };
        let cells = &form.form().expect("a form").cells;
        // In the first tab.
        let tab = cells.iter().find_map(|cell| match cell {
            FormCell::Tabs(tabs) => Some(&tabs.tabs[0].grid),
            _ => None,
        });
        let cells = &tab.expect("tabs").cells;
        let quantities = cells.iter().find_map(|cell| match cell {
            FormCell::Content(cell) => Some(cell),
            _ => None,
        });
        let quantities = quantities.expect("the table of the quantities");
        form.select_intent(quantities, form.table_rows(quantities)[0])
    };
    state.dispatch(Intent::Design(Box::new(intent)));
    harness.run();
    (dir, harness)
}

/// Opens the dialog that creates a text, for the label of the action `ajouter-personne`.
pub(crate) fn show_new_text(harness: &mut Harness<'static, OrteliaApp>) {
    select_in_design(&mut harness.state_mut().state, "Action : ajouter-personne");
    harness.run();
    let state = &mut harness.state_mut().state;
    let intent = {
        let Some(ViewRef::Form(form)) = state.design().and_then(|d| d.view("proprietes")) else {
            panic!("the form of the action");
        };
        let cells = &form.form().expect("a form").cells;
        let table = cells.iter().find_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        });
        let table = table.expect("the table of the actions");
        let row = form.table_rows(table)[form.selected_row(table).expect("a row")];
        // Its label.
        let column = &form.content_columns(table).expect("columns")[1];
        let shown = form.table_cell(table, row, column).expect("a cell");
        let FormCell::Link(link) = shown.cell else {
            panic!("a reference")
        };
        let button = shown.form.link_creator(link);
        (shown.form).creator_intent(&button.expect("the button that creates a text"))
    };
    state.dispatch(Intent::Design(Box::new(intent)));
    state.prepare();
    harness.run();
}

/// Selects the presentation of `Personne` in the window of design of the directory: the first tab
/// of its form shows the field « Icône par défaut ».
pub(crate) fn show_default_icon(harness: &mut Harness<'static, OrteliaApp>) {
    select_in_design(&mut harness.state_mut().state, "Présentation : Personne");
    harness.run();
}

/// Selects the row `index` of the last table of the form, that of the labels or of the icons,
/// without giving the focus to a cell.
pub(crate) fn select_line(harness: &mut Harness<'static, OrteliaApp>, index: usize) {
    let state = &mut harness.state_mut().state;
    let intent = {
        let Some(ViewRef::Form(form)) = state.design().and_then(|d| d.view("proprietes")) else {
            panic!("the form of the node");
        };
        let cells = &form.form().expect("a form").cells;
        let mut tables = cells.iter().filter_map(|cell| match cell {
            FormCell::Content(cell) => Some(cell),
            _ => None,
        });
        let cell = tables.next_back().expect("a table");
        form.select_intent(cell, form.table_rows(cell)[index])
    };
    state.dispatch(Intent::Design(Box::new(intent)));
    harness.run();
}

/// The texts of the column `header` of the table `table` of the form, from top to bottom.
pub(crate) fn column_texts(
    harness: &Harness<'static, OrteliaApp>,
    table: &str,
    header: &str,
) -> Vec<String> {
    let table = design_window(harness).get_by_role_and_label(Role::Table, table);
    let mut cells: Vec<(f32, String)> = table
        .query_all_by_role_and_label(Role::TextInput, header)
        .map(|node| (node.rect().top(), node.value().unwrap_or_default()))
        .collect();
    cells.sort_by(|a, b| a.0.total_cmp(&b.0));
    cells.into_iter().map(|(_, text)| text).collect()
}

/// Scenarios "Tri croissant puis décroissant" and "Liste ordonnée" in the interface: a click on
/// a header sorts the labels; that of the languages, whose order matters, does nothing.
#[test]
fn labels_sorted_by_a_click() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1600.0, 1200.0]));
    show_labels(&mut harness);
    let click = |harness: &mut Harness<'static, OrteliaApp>, table: &str, header: &str| {
        let table = design_window(harness).get_by_role_and_label(Role::Table, table);
        let header = table.get_by_role_and_label(Role::ColumnHeader, header);
        header.click();
        harness.run();
    };
    let indicator = |harness: &Harness<'static, OrteliaApp>, table: &str, header: &str| {
        let table = design_window(harness).get_by_role_and_label(Role::Table, table);
        let header = table.get_by_role_and_label(Role::ColumnHeader, header);
        header.value()
    };
    let before = column_texts(&harness, "Libellés", "fr");
    assert!(before.len() > 5 && !before.is_sorted(), "{before:?}");
    click(&mut harness, "Libellés", "fr");
    let sorted = column_texts(&harness, "Libellés", "fr");
    assert_eq!(sorted[0], "Ajouter une personne");
    assert_eq!(indicator(&harness, "Libellés", "fr").as_deref(), Some("⏶"));
    click(&mut harness, "Libellés", "fr");
    assert_ne!(column_texts(&harness, "Libellés", "fr")[0], sorted[0]);
    assert_eq!(indicator(&harness, "Libellés", "fr").as_deref(), Some("⏷"));
    click(&mut harness, "Libellés", "fr");
    assert_eq!(column_texts(&harness, "Libellés", "fr"), before);

    click(&mut harness, "Langues", "Code");
    assert_eq!(indicator(&harness, "Langues", "Code"), None);
}

/// Scenario "Cellule vide remplie" in the interface: the first key typed in an empty cell
/// creates its text, and the cell keeps the focus for the next ones.
#[test]
fn text_typed_in_an_empty_cell() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1600.0, 900.0]));
    show_labels(&mut harness);
    // The first label, emptied of its English text by the presentation.
    let cell = |harness: &Harness<'static, OrteliaApp>| {
        let form = design_window(harness).get_by_role(Role::Form);
        let mut cells: Vec<(egui::Rect, Option<String>, bool)> = form
            .query_all_by_role_and_label(Role::TextInput, "en")
            .map(|node| (node.rect(), node.value(), node.is_focused()))
            .collect();
        cells.sort_by(|a, b| a.0.top().total_cmp(&b.0.top()));
        cells.swap_remove(0)
    };
    let press = |harness: &mut Harness<'static, OrteliaApp>, key: Key| {
        harness.key_press(key);
        harness.run();
    };
    let (place, text, _) = cell(&harness);
    assert!(text.is_some_and(|text| !text.is_empty()));
    harness.hover_at(place.center());
    harness.run();
    harness.drag_at(place.center());
    harness.drop_at(place.center());
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    harness.run();
    press(&mut harness, Key::Delete);
    press(&mut harness, Key::Enter);
    let (_, text, focused) = cell(&harness);
    assert_eq!((text.as_deref(), focused), (Some(""), false));

    harness.drag_at(place.center());
    harness.drop_at(place.center());
    harness.run();
    for c in "Trial".chars() {
        harness.event(egui::Event::Text(c.to_string()));
        harness.run();
    }
    let (_, text, focused) = cell(&harness);
    assert_eq!((text.as_deref(), focused), (Some("Trial"), true));
}

/// Shows the table of the presentation of `Personne` in the form of the window of design of
/// the directory: its tab « Table ». By the arrows, which scroll the tree, down to the node after
/// this one then back: it is in sight.
pub(crate) fn show_table_form(harness: &mut Harness<'static, OrteliaApp>) {
    select_in_design(&mut harness.state_mut().state, "Présentation : Personne");
    for arrow in [TreeIntent::SelectNext, TreeIntent::SelectPrevious] {
        let arrow = Intent::Design(Box::new(Intent::tree("arbre", arrow)));
        harness.state_mut().state.dispatch(arrow);
        // The scrolling is animated.
        harness.run_steps(10);
    }
    show_tab(harness, "Table");
}

/// Shows the options of the table of `Personne` in the window of design.
pub(crate) fn show_table_options(harness: &mut Harness<'static, OrteliaApp>) {
    show_table_form(harness);
    show_tab(harness, "Options");
}

/// Clicks on the tab `title` of the form of the window of design.
pub(crate) fn show_tab(harness: &mut Harness<'static, OrteliaApp>, title: &str) {
    design_window(harness)
        .get_by_role_and_label(Role::Tab, title)
        .click();
    harness.run();
    harness.event(egui::Event::PointerGone);
    harness.run();
}

/// Shows the elements of the form of `Personne` in the window of design, the field `nom` selected
/// by a click: its settings are under the tree.
pub(crate) fn show_form_elements(harness: &mut Harness<'static, OrteliaApp>) {
    show_form_tab(harness);
    form_elements(harness).get_by_label("Champ : nom").click();
    harness.run();
    harness.event(egui::Event::PointerGone);
    harness.run();
}

/// The tree of the elements of the form shown.
fn form_elements<'a>(harness: &'a Harness<'static, OrteliaApp>) -> egui_kittest::Node<'a> {
    let form = design_window(harness).get_by_role(Role::Form);
    form.get_by_role_and_label(Role::Tree, "Éléments")
}

/// Shows the elements of the form of `Personne`, none of which is selected.
fn show_form_tab(harness: &mut Harness<'static, OrteliaApp>) {
    select_in_design(&mut harness.state_mut().state, "Présentation : Personne");
    harness.run();
    show_tab(harness, "Formulaire");
}

/// Holds the field `date_naissance` of the form of `Personne` between two fields of its group.
pub(crate) fn hold_form_element(harness: &mut Harness<'static, OrteliaApp>) {
    show_form_tab(harness);
    let place = |harness: &Harness<'static, OrteliaApp>, label: &str| {
        form_elements(harness).get_by_label(label).rect()
    };
    let from = place(harness, "Champ : date_naissance").center();
    let over = place(harness, "Champ : prenom");
    let to = egui::pos2(over.center().x, over.top());
    crate::tests::hold(harness, from, to);
}

/// Shows the form of the table of `Personne`, then gives to its second column an icon by
/// conditions, with a rule: the form of the column is under the table.
pub(crate) fn show_column_icon(harness: &mut Harness<'static, OrteliaApp>) {
    show_table_form(harness);
    act_on_columns(harness, |form, cell| {
        form.select_intent(cell, form.table_rows(cell)[1])
    });
    act_on_columns(harness, |form, cell| {
        let Some(TreeDetail::Object { form, .. }) = form.row_detail(cell) else {
            panic!("the form of a column");
        };
        let icon = form.form().expect("a form").cells.iter();
        let mut icon = icon.filter_map(|cell| match cell {
            FormCell::Content(cell) => Some(cell),
            _ => None,
        });
        let cell = icon.next().expect("the icon");
        let ContentLine::Empty {
            parent, reference, ..
        } = form.content_lines(cell)[0]
        else {
            panic!("a column without icon");
        };
        let mut classes = form.content_classes(reference).iter();
        let class = classes.find(|(_, text)| text == "Selon des conditions");
        let class = class.map(|(class, _)| *class);
        form.class_intent(cell, Slot::Empty { parent, reference }, class)
    });
    design_window(harness)
        .get_by_role_and_label(Role::Button, "+ Règles")
        .click();
    harness.run();
    harness.event(egui::Event::PointerGone);
    harness.run();
}

/// Applies the intent that `act` makes for the table of the columns, in the tab « Table » of the
/// presentation shown in the window of design.
fn act_on_columns(
    harness: &mut Harness<'static, OrteliaApp>,
    act: impl Fn(FormRef<'_>, &ContentCell) -> Intent,
) {
    let state = &mut harness.state_mut().state;
    let Some(ViewRef::Form(form)) = state.design().and_then(|d| d.view("proprietes")) else {
        panic!("the form of the presentation");
    };
    fn content(grid: &FormGrid) -> &ContentCell {
        let content = grid.cells.iter().find_map(|cell| match cell {
            FormCell::Content(cell) => Some(cell),
            _ => None,
        });
        content.expect("a content")
    }
    fn tab(grid: &FormGrid, tab: usize) -> &FormGrid {
        let tabs = grid.cells.iter().find_map(|cell| match cell {
            FormCell::Tabs(tabs) => Some(tabs),
            _ => None,
        });
        &tabs.expect("the tabs").tabs[tab].grid
    }
    let section = form.content_form(content(tab(form.form().expect("a form"), 2)));
    let section = section.object.expect("the table");
    let columns = content(tab(section.form().expect("its form"), 0));
    let intent = act(section, columns);
    state.dispatch(Intent::Design(Box::new(intent)));
    harness.run();
}

/// Scenario "Colonnes d'une présentation": the buttons of the list are under one another at its left,
/// each with its name, and none is above it.
#[test]
fn buttons_of_the_columns_at_their_left() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 1000.0]));
    show_table_form(&mut harness);
    let form = design_window(&harness).get_by_role(Role::Form);
    let columns = form.get_by_role_and_label(Role::Table, "Colonnes").rect();
    let mut last = columns.top() - 1.0;
    for name in ["Ajouter", "Supprimer", "Monter", "Descendre"] {
        let button = (form.query_all_by_role_and_label(Role::Button, name))
            .map(|node| node.rect())
            .find(|place| place.top() >= last)
            .unwrap_or_else(|| panic!("no button {name}"));
        assert!(
            button.right() <= columns.left(),
            "{name} {button:?} {columns:?}"
        );
        last = button.bottom();
    }
}

/// The table of the actions (`form-contents`, `action-editor`): the kind of a row in the tooltip of
/// its icon, the settings of the row selected under the table, and what is typed in them, which the
/// cells show.
#[test]
fn table_of_the_actions() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    select_in_design(&mut harness.state_mut().state, "Actions");
    harness.run();
    harness.get_by_label("Sélectionnez une ligne pour voir ses propriétés");
    let kinds = |harness: &Harness<'static, OrteliaApp>| -> Vec<String> {
        let table = harness.get_by_role_and_label(Role::Table, "Actions");
        let mut icons: Vec<(f32, String)> = (table.query_all_by_role(Role::Image))
            .filter_map(|node| Some((node.rect().top(), node.accesskit_node().description()?)))
            .collect();
        icons.sort_by(|a, b| a.0.total_cmp(&b.0));
        icons.into_iter().map(|(_, kind)| kind).collect()
    };
    assert_eq!(kinds(&harness), ["Créer", "Supprimer"]);
    let cell = |harness: &Harness<'static, OrteliaApp>, text: &str| {
        let table = harness.get_by_role_and_label(Role::Table, "Actions");
        let cell = table.query_by_role_and_label(Role::Label, text);
        cell.map(|node| node.rect())
    };
    let setting = |harness: &Harness<'static, OrteliaApp>, label: &str| {
        let form = design_window(harness).get_by_role(Role::Form);
        let field = form.get_by_role_and_label(Role::TextInput, label);
        (field.rect(), field.value().unwrap_or_default())
    };
    let first = cell(&harness, "Ctrl+N").expect("the first shortcut");
    click_at(&mut harness, first.center());
    let last = cell(&harness, "Delete").expect("the second one");
    let (reference, value) = setting(&harness, "Référence");
    assert!(reference.top() > last.bottom());
    assert_eq!(value, "personnes");
    for (label, typed) in [("Raccourci", "1"), ("Référence", "2")] {
        let place = setting(&harness, label).0;
        click_at(&mut harness, place.left_center() + egui::vec2(4.0, 0.0));
        harness.key_press(egui::Key::End);
        harness.run();
        harness.event(egui::Event::Text(typed.to_owned()));
        harness.run();
    }
    assert_eq!(setting(&harness, "Référence").1, "personnes2");
    assert_eq!(setting(&harness, "Raccourci").1, "Ctrl+N1");
    assert!(cell(&harness, "Ctrl+N1").is_some());
}

/// The window of design on the styles `discret`, with colours, and `alerte`, without; the palette of
/// the background of the second one is open.
pub(crate) fn palette_of_a_style(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
    size: Option<(f32, f32)>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let edit = |dir: &tempfile::TempDir| {
        edited(dir, "app.json", |app| {
            app["styles"]["items"] = json!([
                { "name": "discret", "color": "#808080", "backgroundColor": "#2f9a57" },
                { "name": "alerte" } ]);
        });
    };
    let (dir, mut harness) = in_design_of(builder, edit, size);
    select_in_design(&mut harness.state_mut().state, "Styles");
    harness.run();
    let window = design_window(&harness);
    let swatches: Vec<_> = window
        .query_all_by_role_and_label(Role::Button, "Palette")
        .collect();
    // Two styles, each with the colour of its text and that of its background.
    assert_eq!(swatches.len(), 4);
    let last = swatches[3].rect().center();
    click_at(&mut harness, last);
    harness.run();
    (dir, harness)
}

/// Scenario "Couleur prise dans la palette" (`configuration-editor`).
#[test]
fn background_taken_in_the_palette() {
    let _lock = lock_app_tests();
    let builder = Harness::builder().with_size([1400.0, 900.0]);
    let (_dir, mut harness) = palette_of_a_style(builder, Some((1300.0, 850.0)));
    let choice = harness.get_by_role_and_label(Role::RadioButton, "rouge clair");
    let place = choice.rect().center();
    click_at(&mut harness, place);
    harness.run();
    assert!(!egui::Popup::is_any_open(&harness.ctx));
    let state = &harness.state().state;
    let light_red = (state.texts().palette.rows()[0].iter())
        .find(|named| named.name == "rouge clair")
        .expect("in the palette");
    let code = light_red.color.to_string();
    let shown = design_window(&harness)
        .query_all_by_role(Role::TextInput)
        .filter(|field| field.value().as_deref() == Some(&code[..]))
        .count();
    assert_eq!(shown, 1);
}

/// Scenario "Règle montrée d'un clic" (`presentation-editor`): the settings of the rule are beside
/// the table, and nothing opens.
#[test]
fn rule_of_a_style_shown_by_a_click() {
    let _lock = lock_app_tests();
    let builder = Harness::builder().with_size([1400.0, 900.0]);
    let edit = |dir: &tempfile::TempDir| {
        edited(dir, "app.json", |app| {
            app["styles"]["items"] = json!([ { "name": "discret" }, { "name": "alerte" } ]);
            let rule = |value: &str, style: &str| {
                json!({ "style": style, "when": { "_type_": "Compare", "path": "nom", "op": "EQ",
                    "value": value } })
            };
            // Nothing above it in the form.
            let person = presentation_of(app, "Personne").as_object_mut();
            let person = person.expect("an object");
            for section in ["label", "icon"] {
                person.remove(section);
            }
            let rules = [rule("A", "discret"), rule("B", "alerte")];
            person.insert("style".to_owned(), json!({ "rules": rules }));
        });
    };
    let (_dir, mut harness) = in_design_of(builder, edit, Some((1300.0, 850.0)));
    select_in_design(&mut harness.state_mut().state, "Présentation : Personne");
    harness.run();
    let rules = |harness: &Harness<'static, OrteliaApp>| {
        let table = design_window(harness).get_by_role_and_label(Role::Table, "Règles");
        let second = table.get_by_role_and_label(Role::Label, "Style : alerte");
        (table.rect(), second.rect())
    };
    let (table, second) = rules(&harness);
    click_at(&mut harness, second.center());
    assert!(!egui::Popup::is_any_open(&harness.ctx));
    let form = design_window(&harness).get_by_role(Role::Form);
    let style = (form.query_all_by_role(Role::ComboBox))
        .find(|list| list.value().as_deref() == Some("Style : alerte"));
    let style = style.expect("the style of the rule").rect();
    assert!(style.left() > table.right(), "{style:?} {table:?}");
    assert_eq!(rules(&harness).0, table);
    let design = harness.state().state.design().expect("design");
    assert!(!design.is_modified());
}

/// The table of the presentations (`form-contents`, `presentation-editor`): a row, which a double
/// click opens, and the boxes, two clicks on which open nothing.
#[test]
fn table_of_the_presentations() {
    let _lock = lock_app_tests();
    // The form of the row opened takes a few frames to settle.
    let builder = Harness::builder().with_size([1200.0, 800.0]);
    let builder = builder.with_max_steps(10);
    let (_dir, mut harness) = in_design(builder);
    select_in_design(&mut harness.state_mut().state, "Présentations");
    harness.run();
    // The boxes of a column, from top to bottom.
    let boxes = |harness: &Harness<'static, OrteliaApp>, section: &str| -> Vec<bool> {
        let table = harness.get_by_role_and_label(Role::Table, "Classes");
        let mut boxes: Vec<(f32, bool)> = (table.query_all_by_role(Role::CheckBox))
            .filter(|node| node.accesskit_node().label().as_deref() == Some(section))
            .map(|node| {
                let on = node.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True);
                (node.rect().top(), on)
            })
            .collect();
        boxes.sort_by(|a, b| a.0.total_cmp(&b.0));
        boxes.into_iter().map(|(_, on)| on).collect()
    };
    assert_eq!(boxes(&harness, "Arbre"), [true, true, false]);
    assert_eq!(boxes(&harness, "Table"), [false, false, true]);
    // The third box of its column: the class `Personne`.
    let person = {
        let table = harness.get_by_role_and_label(Role::Table, "Classes");
        let mut found: Vec<_> = (table.query_all_by_role(Role::CheckBox))
            .filter(|node| node.accesskit_node().label().as_deref() == Some("Table"))
            .map(|node| node.rect().center())
            .collect();
        found.sort_by(|a, b| a.y.total_cmp(&b.y));
        found[2]
    };
    let tab = |harness: &Harness<'static, OrteliaApp>| {
        let design = design_window(harness);
        (design.query_by_role_and_label(Role::Tab, "Comportement des champs")).is_some()
    };
    assert!(!tab(&harness));
    let name = {
        let table = harness.get_by_role_and_label(Role::Table, "Classes");
        let left = table.rect().left() + 60.0;
        egui::pos2(left, person.y)
    };
    crate::tests::double_click(&mut harness, name);
    harness.run();
    assert!(tab(&harness));

    // The two clicks are now close enough to make a double click.
    select_in_design(&mut harness.state_mut().state, "Présentations");
    harness.run();
    click_at(&mut harness, person);
    assert_eq!(boxes(&harness, "Table"), [false, false, false]);
    click_at(&mut harness, person);
    assert_eq!(boxes(&harness, "Table"), [false, false, true]);
    assert!(!tab(&harness));
}

fn click_at(harness: &mut Harness<'static, OrteliaApp>, pos: egui::Pos2) {
    harness.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run();
}

/// The dialog of a configuration that would prevent the opening (`configuration-editor`), in the
/// window of design: its text and its buttons, which write or give up.
#[test]
fn configuration_in_error_saved() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    let state = &mut harness.state_mut().state;
    select_in_design(state, "Application : Annuaire des personnes");
    let to_design = |intent| Intent::Design(Box::new(intent));
    // A set of presentations without name.
    state.dispatch(to_design(Intent::Action {
        view: "arbre".into(),
        action: "nouveau-jeu".into(),
    }));
    state.dispatch(to_design(Intent::Save));
    harness.run();
    let modified = |harness: &Harness<'static, OrteliaApp>| {
        harness.state().state.design().map(AppState::is_modified)
    };
    harness.get_by_label("Configuration en erreur");
    harness.get_by_label("L'application ne s'ouvrira plus avec cette configuration.");
    harness
        .get_by_role(Role::Dialog)
        .get_by_label("Annuler")
        .click();
    harness.run();
    assert!(harness.query_by_label("Configuration en erreur").is_none());
    assert_eq!(modified(&harness), Some(true));
    harness.state_mut().state.dispatch(to_design(Intent::Save));
    harness.run();
    harness.get_by_label("Enregistrer quand même").click();
    harness.run();
    assert_eq!(modified(&harness), Some(false));
}

/// Changes the `app.json` of `dir` by `change`, then reads it again by « Recharger la
/// configuration » of the window of design: the main window follows.
fn configuration_changed(
    dir: &tempfile::TempDir,
    harness: &mut Harness<'static, OrteliaApp>,
    change: impl FnOnce(&mut serde_json::Value),
) {
    edited(dir, "app.json", change);
    let intent = {
        let design = harness.state().state.design().expect("design mode");
        let bar = design.menu_bar().expect("menu bar");
        let entries = bar.iter().find_map(|node| match node {
            MenuNode::Menu { label, entries, .. } if *label == "Fichier" => Some(entries),
            _ => None,
        });
        let mut entries = entries.expect("the menu").iter();
        let intent = entries.find_map(|node| match node {
            MenuNode::Item { label, intent, .. } if *label == "Recharger la configuration" => {
                Some(intent.clone())
            }
            _ => None,
        });
        intent.expect("the entry")
    };
    let app = harness.state_mut();
    app.state.dispatch(Intent::Design(Box::new(intent)));
    assert_eq!(app.state.preview_stale(), None);
}

/// The left top corners of the form and of the table: their first field and their filter.
fn places(harness: &Harness<'static, OrteliaApp>) -> (egui::Pos2, egui::Pos2) {
    // The views of the main window are drawn first.
    let form = harness.query_all_by_role(Role::Form).next().expect("form");
    let field = form.get_by_role_and_label(Role::TextInput, "Nom").rect();
    let mut buttons = harness.query_all_by_label_contains("Ajouter une personne");
    (field.min, buttons.next().expect("toolbar").rect().min)
}

/// Scenario "Direction d'un split" (`configuration-preview`).
#[test]
fn direction_of_a_split_changed() {
    let _lock = lock_app_tests();
    let (dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    let (form, table) = places(&harness);
    assert!(form.x > table.x + 100.0 && form.y < 200.0, "{form} {table}");
    configuration_changed(&dir, &mut harness, |json| {
        json["window"]["content"]["children"][1]["direction"] = "vertical".into();
    });
    harness.run();
    let (form, table) = places(&harness);
    assert!(
        form.x < table.x + 200.0 && form.y > table.y + 200.0,
        "{form} {table}"
    );
}

/// Scenario "Parts d'un split" (`configuration-preview`): the tiles take the shares declared,
/// and do not give the former ones back to the presentation.
#[test]
fn shares_of_a_split_changed() {
    let _lock = lock_app_tests();
    let (dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    let before = places(&harness).0;
    configuration_changed(&dir, &mut harness, |json| {
        let children = &mut json["window"]["content"]["children"][1]["children"];
        children[0]["weight"] = 35.into();
        children[1]["weight"] = 65.into();
    });
    harness.run();
    harness.run();
    let after = places(&harness).0;
    assert!(after.x < before.x - 200.0, "{before} {after}");
    let session = harness.state().state.session().expect("session");
    let split = session.containers.iter().find(|c| c.id == "principal");
    let weights = &split
        .expect("split")
        .split
        .as_ref()
        .expect("shares")
        .weights;
    assert!((weights[0] - 0.35).abs() < 0.001, "{weights:?}");
}

/// Scenario "Icône changée" (`configuration-preview`): the icon drawn is that of the new file,
/// under the same URI, and its former texture is forgotten.
#[test]
fn icon_changed() {
    let _lock = lock_app_tests();
    let (dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    let index = |harness: &Harness<'static, OrteliaApp>, id: &str| {
        let mut icons = harness.state().state.icons().iter();
        icons.position(|icon| icon.id == id).expect("icon")
    };
    let (person, directory) = (index(&harness, "personne"), index(&harness, "annuaire"));
    let texture = |harness: &Harness<'static, OrteliaApp>, index: usize| {
        let uri = format!("bytes://ortelia/icon/{index}.svg");
        let manager = harness.ctx.tex_manager();
        let manager = manager.read();
        let found: Vec<_> = (manager.allocated())
            .filter(|(_, meta)| meta.name == uri)
            .map(|(&id, _)| id)
            .collect();
        assert_eq!(found.len(), 1, "{uri}");
        found[0]
    };
    let bytes = |harness: &Harness<'static, OrteliaApp>, index: usize| {
        let uri = format!("bytes://ortelia/icon/{index}.svg");
        match harness.ctx.try_load_bytes(&uri) {
            Ok(egui::load::BytesPoll::Ready { bytes, .. }) => bytes.to_vec(),
            _ => panic!("{uri} not registered"),
        }
    };
    let (former, other) = (texture(&harness, person), bytes(&harness, directory));
    assert_ne!(bytes(&harness, person), other);
    configuration_changed(&dir, &mut harness, |json| {
        json["icons"]["items"][person]["file"] = "icons/annuaire.svg".into();
    });
    harness.run();
    assert_eq!(bytes(&harness, person), other);
    assert_ne!(texture(&harness, person), former);
}

/// Scenario "Taille de la fenêtre" (`configuration-preview`): the size declared is asked to the
/// window, once.
#[test]
fn size_of_the_window_asked_once() {
    let _lock = lock_app_tests();
    let (dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    let asked = |harness: &Harness<'static, OrteliaApp>| -> Vec<egui::Vec2> {
        let output = &harness.output().viewport_output[&egui::ViewportId::ROOT];
        let sizes = output.commands.iter().filter_map(|command| match command {
            egui::ViewportCommand::InnerSize(size) => Some(*size),
            _ => None,
        });
        sizes.collect()
    };
    configuration_changed(&dir, &mut harness, |json| {
        json["window"]["width"] = 1100.into();
    });
    harness.step();
    assert_eq!(asked(&harness), [egui::vec2(1100.0, 700.0)]);
    harness.step();
    assert!(asked(&harness).is_empty());
}

/// The buttons « Choisir… » of the form of the window of design, from top to bottom.
fn choice_buttons<'a>(harness: &'a Harness<'static, OrteliaApp>) -> Vec<egui_kittest::Node<'a>> {
    let form = design_window(harness).get_by_role(Role::Form);
    let mut buttons: Vec<_> = form.query_all_by_label("Choisir…").collect();
    buttons.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    buttons
}

/// The labels of the rows of the tree of the choice dialog, from top to bottom.
fn choice_rows(harness: &Harness<'static, OrteliaApp>) -> Vec<String> {
    let tree = harness.get_by_role(Role::Dialog).get_by_role(Role::Tree);
    let mut rows: Vec<_> = (tree.query_all_by_role(Role::Label))
        .map(|node| (node.rect().top(), node.value().unwrap_or_default()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, label)| label).collect()
}

/// Scenario "Colonne d'une présentation" (`object-chooser`) in the interface: the button of a
/// column, under the table, opens the dialog on the class of the presentation; the choice is shown
/// in its field.
#[test]
fn path_of_a_column_chosen() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_high_design(Harness::builder().with_size([1200.0, 900.0]));
    show_table_form(&mut harness);
    let first = |harness: &Harness<'static, OrteliaApp>| {
        design_window(harness)
            .get_by_role(Role::Form)
            .query_all_by_role_and_label(Role::TextInput, "Chemin")
            .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
            .and_then(|field| field.value())
    };
    act_on_columns(&mut harness, |form, cell| {
        form.select_intent(cell, form.table_rows(cell)[0])
    });
    assert_eq!(first(&harness).as_deref(), Some("nom"));
    // Below the part of the form in sight.
    // After the button of the class of the container.
    choice_buttons(&harness)[1].click_accesskit();
    harness.run();
    assert_eq!(choice_rows(&harness)[0], "Classe : Personne");
    let dialog = harness.get_by_role(Role::Dialog);
    dialog
        .get_by_role(Role::Tree)
        .get_by_label("Attribut notes : TexteLong")
        .click();
    harness.run();
    harness
        .get_by_role(Role::Dialog)
        .get_by_label("Choisir")
        .click();
    harness.run();
    assert!(harness.query_by_role(Role::Dialog).is_none());
    assert_eq!(first(&harness).as_deref(), Some("notes"));
}

/// Scenario "Poignée glissée" (`form-contents`): the table of the columns of `Personne`, in the
/// form of its presentation, is sized by its edge.
#[test]
fn table_of_the_columns_resized() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_high_design(Harness::builder().with_size([1200.0, 900.0]));
    show_table_form(&mut harness);
    let places = |harness: &Harness<'static, OrteliaApp>, role: Role| {
        places_in(&design_window(harness).get_by_role(Role::Form), role)
    };
    let before = places(&harness, Role::Table);
    assert_eq!(before.len(), 1);
    let from = places(&harness, Role::Splitter)[0].center();
    drag(&mut harness, from, from + egui::vec2(0.0, 40.0));
    let after = places(&harness, Role::Table);
    assert_near(after[0].height(), before[0].height() + 40.0);
}

/// Scenario "Données d'une table" (`object-chooser`) in the interface: the data of a view are
/// chosen from the root of the data; a row that is not a list cannot be chosen.
#[test]
fn data_of_a_view_chosen() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    let state = &mut harness.state_mut().state;
    for split in ["Split : general", "Split : principal"] {
        select_in_design(state, split);
        let toggle = TreeIntent::ExpandOrFirstChild;
        state.dispatch(Intent::Design(Box::new(Intent::tree("arbre", toggle))));
        state.prepare();
    }
    select_in_design(state, "Vue : personnes");
    harness.run();
    choice_buttons(&harness)[0].click();
    harness.run();
    assert_eq!(
        choice_rows(&harness),
        [
            "Classe : Racine",
            "Référence annuaire : Annuaire",
            "Référence personnes : Personne"
        ]
    );
    let choose = |harness: &Harness<'static, OrteliaApp>| {
        let dialog = harness.get_by_role(Role::Dialog);
        !dialog
            .get_by_label("Choisir")
            .accesskit_node()
            .is_disabled()
    };
    assert!(choose(&harness), "the present value is selected");
    let dialog = harness.get_by_role(Role::Dialog);
    dialog
        .get_by_role(Role::Tree)
        .get_by_label("Référence annuaire : Annuaire")
        .click();
    harness.run();
    assert!(!choose(&harness));
}

/// A copy of the directory whose class of the root is renamed in its model: it does not open, and
/// can be repaired.
fn repairable() -> (tempfile::TempDir, AppState) {
    let dir = directory_copy();
    let state = open_broken(&dir.path().join("app.json"));
    (dir, state)
}

/// The directory of `app_file`, opened once the class of its root is renamed in its model.
pub(crate) fn open_broken(app_file: &std::path::Path) -> AppState {
    let model = app_file.with_file_name("annuaire.model.json");
    let text = std::fs::read_to_string(&model).expect("read");
    std::fs::write(&model, text.replace("\"Racine\"", "\"Base\"")).expect("written");
    AppState::open_with_session(app_file, &["fr".into()])
}

/// Scenario "Bouton du mode design" (`app-launch`).
#[test]
fn repair_button() {
    let _lock = lock_app_tests();
    let (_dir, state) = repairable();
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    let title = "Impossible d'ouvrir l'application";
    harness.get_by_label(title);
    harness.get_by_label("Ouvrir en mode design").click();
    harness.run();
    assert!(harness.query_by_label(title).is_none());
    harness.get_by_label_contains("— Design");
}

/// The window of design of a new application, in an empty folder, draws its configuration.
#[test]
fn window_of_a_new_application() {
    let _lock = lock_app_tests();
    let dir = tempfile::tempdir().expect("temporary folder");
    let mut state = AppState::new_application(dir.path(), &["fr".into()]);
    state.dispatch(Intent::ToggleDesign);
    let mut harness = Harness::new_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    harness.get_by_label_contains("— Design");
    // In the tree of the window of design.
    let name = dir.path().file_name().expect("name").to_string_lossy();
    let label = format!("Application : {name}");
    let shown = |node: &egui_kittest::Node<'_>| {
        let node = node.accesskit_node();
        node.value()
            .or_else(|| node.label())
            .is_some_and(|text| text == label)
    };
    assert!(harness.query_all_by(|_| true).any(|node| shown(&node)));
}

/// Opens the dialog of the synchronization in the window of design of a copy of the directory,
/// with two elements without label, a label without element and a text that nothing cites.
pub(crate) fn label_sync_open(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let (dir, mut harness) = in_design_with(builder, |dir| {
        edited(dir, "app.json", |app| {
            let labels = app["labels"]["items"].as_array_mut().expect("labels");
            let texts = json!([ { "lang": "fr", "text": "T" }, { "lang": "en", "text": "T" } ]);
            labels.push(json!(
                { "_type_": "ElementLabel", "element": "Personne.age", "texts": texts }));
            labels.push(json!({ "_type_": "TextLabel", "key": "essai", "texts": texts }));
        });
    });
    show_labels(&mut harness);
    design_window(&harness)
        .get_by_role_and_label(Role::Button, "Synchroniser…")
        .click();
    harness.run();
    (dir, harness)
}

/// Opens the dialog « Créer le modèle » on the example of the network of stations, alone in the
/// folder of a new application, in design mode.
pub(crate) fn model_import_open(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    import_open(builder, network_to_import())
}

/// The same box on a network whose first station has also a list of lists and a key without value,
/// which the model does not take.
pub(crate) fn incomplete_import_open(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    let (dir, file, state) = network_to_import();
    let text = std::fs::read_to_string(&file).expect("read");
    let code = r#""code": "BRS-01","#;
    assert_eq!(text.matches(code).count(), 1);
    let more = format!(r#"{code} "contour": [[48.4, -4.4], [48.5, -4.5]], "exploitant": null,"#);
    std::fs::write(&file, text.replace(code, &more)).expect("written");
    import_open(builder, (dir, file, state))
}

fn import_open(
    builder: egui_kittest::HarnessBuilder<OrteliaApp>,
    (dir, file, mut state): (tempfile::TempDir, std::path::PathBuf, AppState),
) -> (tempfile::TempDir, Harness<'static, OrteliaApp>) {
    select_in_design(&mut state, "Modèle");
    let import = Intent::action("arbre", "importer-modele");
    state.dispatch(Intent::Design(Box::new(import)));
    let design = state.design().expect("design mode");
    let id = design.file_request().expect("a request").id;
    let path = Some(file);
    state.dispatch(Intent::FileChosen { id, path });
    let mut harness = builder.build_eframe(|_cc| OrteliaApp::new(state));
    harness.run();
    (dir, harness)
}

/// The example of the network of stations, alone in the folder of a new application in design
/// mode.
pub(crate) fn network_to_import() -> (tempfile::TempDir, std::path::PathBuf, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let folder = dir.path().join("meteo");
    std::fs::create_dir(&folder).expect("created");
    let file = folder.join("reseau-exemple.json");
    let source = crate::tests::test_data().join("reseau-meteo/reseau-exemple.json");
    std::fs::copy(source, &file).expect("copied");
    let mut state = AppState::new_application(&folder, &["fr".into()]);
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    (dir, file, state)
}

/// Scenarios « Image modifiée par un autre programme » (`icons`) and « Icône redessinée »
/// (`configuration-preview`): when the focus comes back, both windows draw the new image, and
/// the texture of the former one is forgotten.
#[test]
fn image_changed_by_another_program() {
    let _lock = lock_app_tests();
    let (dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    show_icons(&mut harness);
    // The names of the textures of the images of files, sorted.
    let textures = |harness: &Harness<'static, OrteliaApp>| {
        let manager = harness.ctx.tex_manager();
        let manager = manager.read();
        let mut names: Vec<String> = (manager.allocated())
            .map(|(_, meta)| meta.name.clone())
            .filter(|name| name.starts_with("bytes://ortelia/file/"))
            .collect();
        names.sort();
        names
    };
    // The icons `annuaire` and `personne` of the configuration, in their table.
    let before = textures(&harness);
    assert_eq!(before.len(), 2, "{before:?}");
    let generation = harness.state().state.icons_generation();

    let red = ortelia_service::test_apps::svg("red");
    std::fs::write(dir.path().join("icons/personne.svg"), red).expect("written");
    harness.run();
    assert_eq!(textures(&harness), before, "not looked at yet");
    harness.event(egui::Event::WindowFocused(true));
    harness.run();
    let after = textures(&harness);
    assert_eq!(after.len(), 2, "{after:?}");
    assert_eq!(after.iter().filter(|name| before.contains(name)).count(), 1);
    assert_ne!(harness.state().state.icons_generation(), generation);
}

/// Scenario "Clic sur le bouton" (`menu-editor`): the button of the default bar, with its tooltip,
/// then disabled over the bar that it wrote.
#[test]
fn default_menu_bar_written() {
    let _lock = lock_app_tests();
    let (_dir, mut harness) = in_design(Harness::builder().with_size([1200.0, 800.0]));
    select_in_design(&mut harness.state_mut().state, "Fenêtre");
    harness.run();
    let tree_of = |harness: &Harness<'static, OrteliaApp>, entry: &str| {
        design_window(harness)
            .get_by_role(Role::Form)
            .query_by_role_and_label(Role::Tree, "Barre de menus")
            .is_some_and(|tree| tree.query_by_label(entry).is_some())
    };
    let entry = "Entrée : enregistrer";
    assert!(!tree_of(&harness, entry));
    let button = design_window(&harness).get_by_label("Barre par défaut");
    assert!(!button.accesskit_node().is_disabled());
    button.click();
    harness.run();
    harness.run();
    assert!(tree_of(&harness, entry));
    let button = design_window(&harness).get_by_label("Barre par défaut");
    assert!(button.accesskit_node().is_disabled());
    button.hover();
    harness.run();
    let window = harness.root();
    let tip = window.query_by_label_contains("Écrit dans la configuration");
    assert!(tip.is_some(), "the tooltip of a disabled button");
}

/// Scenario "Largeur changée en mode design" (`form-contents`): the columns of a content table already
/// drawn take the widths of the new configuration.
#[test]
fn width_of_a_column_changed() {
    let _lock = lock_app_tests();
    let (dir, mut harness) = in_design_with(Harness::builder().with_size([1200.0, 800.0]), |dir| {
        edited(dir, "app.json", |json| {
            let items = json["presentations"]["items"].as_array_mut();
            let items = items.expect("presentations");
            let widget = serde_json::json!({ "_type_": "ContentTable" });
            let form = serde_json::json!({ "elements": [
                    { "_type_": "Field", "path": "personnes", "widget": widget } ] });
            match items.iter_mut().find(|item| item["class"] == "Annuaire") {
                Some(item) => item["form"] = form,
                None => items.push(serde_json::json!({ "class": "Annuaire", "form": form })),
            }
            // Two columns: the narrow form has room for a wider one.
            let person = items.iter_mut().find(|item| item["class"] == "Personne");
            person.expect("the class")["table"]["columns"] =
                serde_json::json!([ { "path": "nom" }, { "path": "prenom" } ]);
            without_class(&mut json["window"]);
        });
    });
    crate::form::tests::content::click_node(&mut harness.state_mut().state, 1);
    harness.run();
    let width = |harness: &Harness<'static, OrteliaApp>| {
        let form = harness.query_all_by_role(Role::Form).next().expect("form");
        let header = form.get_by_role_and_label(Role::ColumnHeader, "Nom");
        header.rect().width()
    };
    let before = width(&harness);
    configuration_changed(&dir, &mut harness, |json| {
        let items = json["presentations"]["items"]
            .as_array_mut()
            .expect("items");
        let person = items.iter_mut().find(|item| item["class"] == "Personne");
        let columns = &mut person.expect("the class")["table"]["columns"];
        let columns = columns.as_array_mut().expect("columns");
        let name = columns.iter_mut().find(|column| column["path"] == "nom");
        name.expect("the column")["width"] = 200.into();
    });
    harness.run();
    harness.run();
    let after = width(&harness);
    assert!(after > before + 30.0, "{before} {after}");
}

/// Removes the class that the form of a view declares.
fn without_class(json: &mut serde_json::Value) {
    match json {
        serde_json::Value::Object(object) => {
            if object.get("_type_").is_some_and(|kind| kind == "Form") {
                object.remove("class");
            }
            object.values_mut().for_each(without_class);
        }
        serde_json::Value::Array(values) => values.iter_mut().for_each(without_class),
        _ => {}
    }
}
