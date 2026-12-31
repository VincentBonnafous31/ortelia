//! Tests of the configuration edited in the window of design (specification
//! `configuration-editor`), on a copy of the directory or of the application of design itself.

use ortelia_model::elements::Element;
use ortelia_model::metamodel::Model;
use ortelia_model::value::OwnedValue;
use ortelia_service::test_apps::{copy_design, copy_directory};
use tempfile::TempDir;

use crate::state::DEFAULT_SIZE;
use crate::test_support::{cell_labelled, cells_of, entry_intent, form, show_tab};
use crate::tests::model_editor::{FORM, link_value, list_entries, menu, select, unfold};
use crate::tree::tests::{labels, tree};
use crate::*;

pub(crate) const APPLICATION: &str = "Application : Annuaire des personnes";
pub(crate) const PERSON: &str = "Présentation : Personne";

// The tabs of the form of a presentation.
pub(crate) const LABEL_ICON_TREE: &str = "Libellé / Icône / Style / Arbre";
pub(crate) const TABLE: &str = "Table";
pub(crate) const BEHAVIOR: &str = "Comportement des champs";

/// The window of design of the application `app`, repaired if it does not open.
pub(crate) fn design_of(app: &std::path::Path) -> AppState {
    let mut state = AppState::open(app);
    let enter = match state.can_repair() {
        true => Intent::Repair,
        false => Intent::ToggleDesign,
    };
    state.dispatch(enter);
    let mut design = state.design.take().expect("design mode").state;
    assert!(
        design.open_errors().is_empty(),
        "{:?}",
        design.open_errors()
    );
    design.prepare();
    design
}

/// The window of design of a copy of the directory.
pub(crate) fn editor() -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let state = design_of(&copy_directory(dir.path()));
    (dir, state)
}

/// The window of design of a copy of the application of design.
fn editor_of_the_design() -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let state = design_of(&copy_design(dir.path()));
    (dir, state)
}

/// The labels of the children shown of the node `label`, in their order.
pub(crate) fn children(state: &AppState, label: &str) -> Vec<String> {
    let shown = labels(state);
    let tree = tree(state);
    let node = (shown.iter().position(|l| l == label)).unwrap_or_else(|| panic!("no {label}"));
    (node + 1..shown.len())
        .take_while(|&row| tree.depth(row) > tree.depth(node))
        .filter(|&row| tree.depth(row) == tree.depth(node) + 1)
        .map(|row| shown[row].clone())
        .collect()
}

/// The tab of the elements of a form.
pub(crate) const FORM_TAB: &str = "Formulaire";

/// The tree of the elements of the form shown.
fn elements_tree(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    (cells_of(form(state, FORM)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.is_tree() => Some((form, content)),
            _ => None,
        })
        .expect("the tree of the elements")
}

/// The elements of the form shown, two spaces per level, a star after the one selected.
pub(crate) fn elements(state: &AppState) -> Vec<String> {
    let (form, cell) = elements_tree(state);
    let mut tree = form.content_tree(cell);
    (0..tree.len())
        .filter_map(|row| tree.node(row))
        .map(|node| {
            let star = if node.selected { "*" } else { "" };
            format!(
                "{}{}{star}",
                "  ".repeat(node.depth as usize),
                node.label.text()
            )
        })
        .collect()
}

fn element_row(state: &AppState, label: &str) -> usize {
    let shown = elements(state);
    let named = |line: &String| line.trim().trim_end_matches('*') == label;
    let row = shown.iter().position(named);
    row.unwrap_or_else(|| panic!("no {label} in {shown:?}"))
}

/// Selects the element of label `label` in the tree of the form shown.
pub(crate) fn select_element(state: &mut AppState, label: &str) {
    let row = element_row(state, label);
    let (form, cell) = elements_tree(state);
    let intent = form.content_tree(cell).select_intent(row).expect("a row");
    crate::tests::content::run(state, intent);
}

/// Drops the element `held` at the height `height` of the row of `over`, at the level `depth`.
pub(crate) fn drop_element(state: &mut AppState, held: &str, over: &str, height: f32, depth: u32) {
    let (form, cell) = elements_tree(state);
    let tree = form.content_tree(cell);
    let held = tree.key(element_row(state, held)).expect("a row");
    let row = element_row(state, over);
    let place = tree.drop_place(held, crate::TreePointer { row, height, depth });
    crate::tests::content::run(state, place.expect("a place").1);
}

/// Shows the tab of the form of the presentation `presentation`, and selects its element
/// `label`.
pub(crate) fn show_element(state: &mut AppState, presentation: &str, label: &str) {
    show_presentation(state, presentation, FORM_TAB);
    select_element(state, label);
}

/// The buttons above the tree of the elements.
pub(crate) fn element_buttons(state: &AppState) -> TreeButtons<'_> {
    let (form, cell) = elements_tree(state);
    form.tree_buttons(cell).expect("the buttons")
}

/// Clicks on one of these buttons.
pub(crate) fn press_element(state: &mut AppState, of: impl Fn(&TreeButtons<'_>) -> Option<Intent>) {
    let intent = of(&element_buttons(state));
    crate::tests::content::run(state, intent.expect("an active button"));
}

/// The messages that frame the field `label` of the element selected.
pub(crate) fn element_problems(state: &AppState, label: &str) -> Vec<String> {
    let shown = form(state, FORM);
    let section = (cells_of(shown).into_iter()).find_map(|(form, cell)| match cell {
        FormCell::Content(content) if content.label() == Some(FORM_TAB) => Some((form, content)),
        _ => None,
    });
    let (holder, section) = section.expect("the box of the form");
    let (form, tree) = elements_tree(state);
    let Some(TreeDetail::Object { object, .. }) = form.tree_detail(tree) else {
        panic!("no element selected")
    };
    let problems = crate::test_support::problems_shown(shown);
    let problems = problems.content_object(section, holder.content_form(section).slot);
    let problems = problems.content_object(tree, Slot::Object(object));
    let (_, cell) = crate::test_support::cell_labelled(state, FORM, label);
    let FormCell::Widget(field) = cell else {
        panic!("{cell:?}")
    };
    problems
        .field(field)
        .map_or(Vec::new(), |found| found.lines)
}

/// Adds an element of the class of label `class`, at its place.
pub(crate) fn add_element(state: &mut AppState, class: &str) {
    let buttons = element_buttons(state).add;
    let proposed: Vec<_> = buttons.iter().map(|add| add.class).collect();
    let button = (buttons.iter()).find(|add| add.class == Some(class));
    let button = button.unwrap_or_else(|| panic!("no {class} in {proposed:?}"));
    let intent = button.intent.clone().expect("an active button");
    crate::tests::content::run(state, intent);
}

/// Selects the presentation of label `label`, then shows the tab `tab` of its form.
pub(crate) fn show_presentation(state: &mut AppState, label: &str, tab: &str) {
    select(state, label);
    show_tab(state, FORM, tab);
}

/// Scenario "Annuaire en mode design": and the application of design on itself.
#[test]
fn opening_in_both_languages() {
    for (design, (_dir, mut state)) in [(false, editor()), (true, editor_of_the_design())] {
        for lang in ["fr", "en"] {
            state.dispatch(Intent::SetLanguage(lang.into()));
            state.prepare();
            assert!(state.warnings.is_empty(), "{:?}", state.warnings);
            // The names of its model are English: a label that is one of them counts as to
            // translate, an information.
            let to_translate = crate::tests::label_editor::to_translate(&state);
            assert_eq!(to_translate.is_empty(), !design);
            assert!(to_translate.iter().all(|language| language == "en"));
        }
    }
}

/// Scenarios "Enfants de l'application" and "Arbre en anglais".
#[test]
fn application_in_the_tree() {
    let (_dir, mut state) = editor();
    assert_eq!(
        children(&state, "Espace de travail"),
        ["Modèle", APPLICATION, "Types de base", "Modèles importés"]
    );
    let shown = children(&state, APPLICATION);
    assert_eq!(shown[0], "Libellés");
    let place = |label: &str| shown.iter().position(|l| l == label).expect(label);
    assert!(place("Présentations") < place("Fenêtre"));
    assert_eq!(place("Fenêtre"), shown.len() - 1);

    // Each node has its icon.
    let tree = tree(&state);
    let bare: Vec<String> = (0..tree.row_count())
        .filter(|&row| tree.icon(row).is_none())
        .map(|row| tree.label(row))
        .collect();
    assert!(bare.is_empty(), "{bare:?}");

    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(labels(&state).contains(&"Presentations".to_owned()));
}

/// Scenario "Éléments du formulaire de l'annuaire" (`content-tree`): in the order of the file, the
/// group unfolded.
#[test]
fn elements_of_a_form() {
    let (_dir, mut state) = editor();
    show_presentation(&mut state, PERSON, FORM_TAB);
    let shown = elements(&state);
    assert_eq!(
        shown[..2],
        ["Groupe : personne-identite", "  Champ : nom"],
        "{shown:?}"
    );
    assert!(
        shown.contains(&"Champ : nombre_enfants".to_owned()),
        "{shown:?}"
    );
}

/// The headers and the number of rows of each table of a content of the form shown.
fn tables(state: &AppState) -> Vec<(Vec<String>, usize)> {
    (cells_of(form(state, FORM)).into_iter())
        .filter_map(|(form, cell)| match cell {
            FormCell::Content(content) => {
                let columns =
                    (form.content_columns(content)).filter(|_| content.row_per().is_none())?;
                let headers = columns.iter().map(|c| c.label.clone()).collect();
                let rows = (form.content_lines(content).iter())
                    .filter(|line| matches!(line, ContentLine::Row(_)))
                    .count();
                Some((headers, rows))
            }
            _ => None,
        })
        .collect()
}

/// Scenario "Colonnes de l'annuaire".
#[test]
fn form_of_a_table() {
    let (dir, mut state) = editor();
    show_presentation(&mut state, PERSON, TABLE);
    let app = std::fs::read_to_string(dir.path().join("annuaire/app.json")).expect("read");
    let file = ortelia_config::AppFile::parse(&app).expect("parse");
    let person = file
        .presentations
        .items
        .iter()
        .find(|p| p.class == "Personne");
    let section = person.expect("Personne").table.as_ref().expect("table");
    let headers = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect::<Vec<_>>();
    let columns = headers(&[
        "Conteneur",
        "Chemin",
        "Largeur",
        "Alignement",
        "Format",
        "Valeur masquée",
        "Masquée",
    ]);
    assert_eq!(tables(&state), [(columns, section.columns.len())]);
    show_tab(&mut state, FORM, "Filtres préparés");
    let filters = headers(&["Nom", "Libellé", "Actif à l'ouverture"]);
    assert_eq!(tables(&state), [(filters, 0)]);
    show_tab(&mut state, FORM, "Tri");
    let sort = headers(&["Conteneur", "Chemin", "Ordre"]);
    assert_eq!(tables(&state), [(sort, section.sort.len())]);
}

/// Scenario "Widget d'une vue".
#[test]
fn widget_of_a_view() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Split : general");
    unfold(&mut state, "Split : principal");
    select(&mut state, "Vue : personnes");
    let (form, cell) = cell_labelled(&state, FORM, "Données");
    let FormCell::Widget(data) = cell else {
        panic!("{cell:?}")
    };
    assert_eq!(
        form.value(data),
        FieldValue::Text("/annuaire/personnes".into())
    );
    let store = crate::chooser::tests::store(&state);
    let widget = crate::tests::config_paths::content(&state, "widget");
    let shown = crate::tests::config_paths::holder(&state, "widget").content_form(&widget);
    let class = shown.class.expect("the widget");
    assert_eq!(store.model().class(class).name(), "Table");
}

/// Scenarios "Création dans l'application", "Section créée" and "Section déjà déclarée".
#[test]
fn creations_in_the_configuration() {
    let (_dir, mut state) = editor();
    select(&mut state, APPLICATION);
    let entries = menu(&state, APPLICATION);
    let has = |entries: &[String], label: &str| entries.iter().any(|l| l.trim() == label);
    for entry in ["Nouveau jeu de présentations", "Unités de l'application"] {
        assert!(has(&entries, entry), "{entry}: {entries:#?}");
    }
    // The labels, the icons, the styles and the actions are there, and what they hold is added in their form.
    for entry in [
        "Nouvelle icône",
        "Icônes de l'application",
        "Nouveau style",
        "Styles de l'application",
        "Supprimer",
        "Nouvelle classe",
        "Nouvelle fenêtre",
        "Libellés de l'application",
        "Actions de l'application",
        "Nouvelle action",
    ] {
        assert!(!has(&entries, entry), "{entry}: {entries:#?}");
    }
    let entries = menu(&state, "Présentations");
    assert!(has(&entries, "Supprimer"), "{entries:#?}");
}

/// Scenario "Pile créée" (`configuration-editor`), and the button that creates the text of a title.
#[test]
fn tab_stack_created() {
    let (_dir, mut state) = editor();
    unfold(&mut state, "Split : general");
    select(&mut state, "Split : principal");
    let nodes = state.context_menu("arbre", None);
    let intent = entry_intent(&nodes, "Nouvelle pile d'onglets");
    drop(nodes);
    state.dispatch(intent);
    state.prepare();
    // Named by its class, without identifier yet.
    let entries = menu(&state, "Pile d'onglets");
    for entry in ["Nouvelle vue", "Nouveau split", "Nouvelle pile d'onglets"] {
        assert!(entries.iter().any(|l| l.trim() == entry), "{entries:#?}");
    }
    select(&mut state, "Vue : personnes");
    let model = state.app.as_ref().expect("app").context.document().model();
    let creator = (cells_of(form(&state, FORM)).into_iter()).find_map(|(form, cell)| match cell {
        FormCell::Link(link) if model.reference(link.reference()).name() == "title" => {
            Some(form.link_creator(link).is_some())
        }
        _ => None,
    });
    assert_eq!(creator, Some(true));
}

/// Each concrete class of a containment shown in the tree has its action `Create`, except the
/// elements of a form and the entries of a menu, which are created above their tree.
#[test]
fn every_node_can_be_created() {
    let (_dir, state) = editor();
    let context = &state.app.as_ref().expect("app").context;
    let file = ortelia_config::AppFile::parse(&ortelia_service::test_apps::design_text("app.json"));
    let file = file.expect("parse");
    let model: &Model = context.document().model();
    let mut missing = Vec::new();
    for presentation in &file.presentations.items {
        let owner = model.class_id(&presentation.class).expect("class");
        if !model.full_name(owner).starts_with("ortelia.app.")
            || ["Group", "Tabs", "Tab", "Menu"].contains(&presentation.class.as_str())
            // The boxes of the table of the classes create the presentations.
            || ["Presentations", "PresentationSet"].contains(&presentation.class.as_str())
        {
            continue;
        }
        for child in presentation.tree.iter().flat_map(|tree| &tree.children) {
            let reference = model
                .class(owner)
                .reference(&child.path)
                .expect("reference");
            let target = model.reference(reference).target();
            for class in model.classes() {
                if class.is_abstract() || !model.is_subclass_of(class.id(), target) {
                    continue;
                }
                let found = file.actions.items.iter().any(|action| match action {
                    ortelia_config::ActionDef::Create(create) => {
                        create.owner == presentation.class
                            && create.reference == child.path
                            && create
                                .class
                                .as_deref()
                                .unwrap_or(model.class(target).name())
                                == class.name()
                    }
                    _ => false,
                });
                if !found {
                    missing.push(format!(
                        "{}.{}: {}",
                        presentation.class,
                        child.path,
                        class.name()
                    ));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// Every class and every property of the configuration has a label of the editor, in both
/// languages: no technical name is shown.
#[test]
fn labels_of_the_configuration() {
    let (_dir, state) = editor();
    let context = &state.app.as_ref().expect("app").context;
    let model: &Model = context.document().model();
    let labels = &context.app().labels;
    let mut missing = Vec::new();
    for class in model.classes() {
        if !model.full_name(class.id()).starts_with("ortelia.app.") {
            continue;
        }
        for lang in ["fr", "en"] {
            let mut check = |name: &str, element| {
                if labels.element(lang, element, None).is_none() {
                    missing.push(format!("{lang} {}.{name}", class.name()));
                }
            };
            check("", Element::Class(class.id()));
            for attribute in class.attributes() {
                check(attribute.name(), Element::Attribute(attribute.id()));
            }
            for reference in class.references() {
                check(reference.name(), Element::Reference(reference.id()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

/// Scenario "Icône choisie dans une liste" (`configuration-model`).
#[test]
fn icon_chosen_in_a_list() {
    let (_dir, mut state) = editor();
    select(&mut state, PERSON);
    assert_eq!(link_value(&state, "Icône par défaut"), "personne");
    assert_eq!(
        list_entries(&state, "Icône par défaut"),
        ["", "Icône : annuaire", "Icône : personne"]
    );
}

/// The size of a new window is the one that Ortelia gives to a window without size.
#[test]
fn default_size_of_a_window() {
    let model = Model::load_texts("ortelia:app", &[]).expect("ortelia:app");
    let window = model.class(model.class_id("Window").expect("Window"));
    let default = |name: &str| {
        let attribute = window.attribute(name).expect(name);
        model.default_value(attribute).cloned()
    };
    let size = |value: f32| Some(OwnedValue::Int(value as i64));
    assert_eq!(default("width"), size(DEFAULT_SIZE.0));
    assert_eq!(default("height"), size(DEFAULT_SIZE.1));
}
