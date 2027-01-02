//! Tests of the form of a presentation in the window of design (specification
//! `presentation-editor`, and the nodes of a form of `configuration-editor`): its tabs, the boxes
//! of its sections, and what the main window shows once applied, on a copy of the directory.

use std::fs;

use ortelia_model::validation::{Problem, Severity};
use ortelia_model::value::Value;
use serde_json::json;
use tempfile::TempDir;

use crate::form::{ContentLine, FieldValue, FormCell, FormIntent, Slot};
use crate::test_support::{
    cells_of, click as click_person, click_box, content_table, declare_prepared_filters, form,
    outline, presentation_of, problems_shown, row_name, select_named_row, send_to_table, show_tab,
    shown_labels, table,
};
use crate::tests::column_icon::change;
use crate::tests::config_paths::{
    At, add, applied, apply, choose_entry, choose_row, content, design, directory, directory_with,
    field, fill, follow, holder, no_problem, open, row, text, texts, type_at,
};
use crate::tests::content::{content_cell_of, run};
use crate::tests::creator::create_text;
use crate::tests::design_config::{
    BEHAVIOR, FORM_TAB, LABEL_ICON_TREE, PERSON, TABLE, add_element, drop_element, element_buttons,
    elements, press_element, select_element, show_element, show_presentation,
};
use crate::tests::label_editor::edit_json;
use crate::tests::model_editor::{
    FORM, attr, choose, create_in, form_intent, menu, problems, rename, select, type_and_leave,
    unfold,
};
use crate::tests::saving::answer;
use crate::tree::selection_tests::highlighted;
use crate::tree::tests::{labels, row as tree_row, select_row, tree};
use crate::{
    AppState, ContentCell, FormRef, FormSide, Intent, RowHeight, TableIntent, TreeButtons,
};

const ROOT: &str = "Présentation : Racine";
const DIRECTORY: &str = "Présentation : Annuaire";
/// The node of the presentations.
const NODE: &str = "Présentations";
/// The tab of the options of a table section.
const OPTIONS: &str = "Options";
/// The view of the main window that shows a person.
const PERSON_FORM: &str = "proprietes";

/// What the form of a presentation shows under its class.
fn shown(state: &AppState) -> Vec<String> {
    let mut labels = shown_labels(&form(state, FORM));
    assert_eq!(labels.remove(0), "Classe");
    labels
}

/// The headers of the table of the main window.
fn headers(state: &AppState) -> Vec<String> {
    let headers = crate::test_support::headers(table(state)).into_iter();
    headers.map(str::to_owned).collect()
}

/// The headers of the table of the content `name`.
fn columns_of(state: &AppState, name: &str) -> Vec<String> {
    let columns = holder(state, name).content_columns(&content(state, name));
    let columns = columns.expect("a table").iter();
    columns.map(|column| column.label.clone()).collect()
}

/// The messages that frame the box of label `label`.
fn framed(state: &AppState, label: &str) -> Vec<String> {
    let shown = form(state, FORM);
    let problems = problems_shown(shown);
    (cells_of(shown).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.is_form() && content.label() == Some(label) => {
                Some(problems.content(content, &form.content_form(content)))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no box {label}"))
        .map_or(Vec::new(), |problems| problems.lines)
}

/// Scenarios "Présentation de l'annuaire", "Onglet de la table" and "Section de table"
/// (`form-contents`).
#[test]
fn presentation_of_a_class() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, PERSON);
    assert_eq!(
        shown(editor),
        [
            "|Libellé / Icône / Style / Arbre*|Formulaire|Table|Comportement des champs|",
            "[x] Libellé",
            "Chemin",
            "Texte",
            "[x] Icône",
            "Icône par défaut",
            "Règles",
            "Décorations",
            "Image lue dans l'attribut",
            "[ ] Style",
            "[ ] Arbre",
        ]
    );
    // The class is decided by the table of the classes.
    let editable = (cells_of(form(editor, FORM)).into_iter()).find_map(|(form, cell)| match cell {
        FormCell::Link(link) => Some(form.link_editable(link)),
        _ => None,
    });
    assert_eq!(editable, Some(false));
    show_tab(editor, FORM, TABLE);
    assert_eq!(
        shown(editor),
        [
            "|Libellé / Icône / Style / Arbre|Formulaire|Table*|Comportement des champs|",
            "[x] Table",
            "|Colonnes*|Filtres préparés|Tri|Options|",
            "<Colonnes>",
        ]
    );
    assert_eq!(
        columns_of(editor, "columns").first().map(String::as_str),
        Some("Conteneur")
    );
    show_tab(editor, FORM, "Tri");
    assert_eq!(content(editor, "sort").label(), Some("Tri"));
}

/// Scenario "Options rangées dans leur onglet".
#[test]
fn options_in_their_tab() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, OPTIONS);
    assert_eq!(
        shown(editor)[2..],
        [
            "|Colonnes|Filtres préparés|Tri|Options*|",
            "[Affichage]",
            "En-tête",
            "Icône de l'objet",
            "Fond alterné",
            "Hauteur des lignes",
            "[Bandeau et filtres]",
            "Filtre",
            "Nombre d'éléments",
            "Filtre par colonne",
            "[Ce que l'utilisateur peut faire]",
            "Trier",
            "Élargir",
            "Déplacer",
            "Choisir les colonnes",
            "Garder les réglages",
        ]
    );
}

/// Scenarios "Présentation d'un jeu" and "Jeu de présentations".
#[test]
fn presentation_of_a_set() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app["presentationSets"] = json!([ { "name": "compact", "presentations": [
                { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] } } ] } ]);
        });
    });
    let editor = design(&mut state);
    let set = (labels(editor).iter())
        .find(|label| label.contains("compact"))
        .expect("the set")
        .clone();
    let node = tree_row(editor, &set);
    assert!(tree(editor).expandable(node));
    unfold(editor, &set);
    select(editor, &set);
    assert_eq!(classes(editor), ["Racine", "Annuaire", "Personne Table"]);
    assert_eq!(labels(editor)[node + 1], PERSON);
    select_row(editor, node + 1);
    let tabs = "|Libellé / Icône / Style / Arbre*|Formulaire|Table|Comportement des champs|";
    assert_eq!(
        shown(editor),
        [tabs, "[ ] Libellé", "[ ] Icône", "[ ] Style", "[ ] Arbre"]
    );
}

/// Scenario "Onglets en anglais".
#[test]
fn tabs_in_english() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    editor.dispatch(Intent::SetLanguage("en".into()));
    select(editor, "Presentation: Personne");
    assert_eq!(
        shown_labels(&form(editor, FORM))[1],
        "|Label / Icon / Style / Tree*|Form|Table|Field behavior|"
    );
}

/// Scenario "Table retirée": the table deduced from the model takes its place.
#[test]
fn table_removed() {
    let (dir, mut state) = directory();
    assert_eq!(headers(&state).len(), 8);
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    click_box(editor, FORM, "Table");
    assert_eq!(shown(editor)[1..], ["[ ] Table"]);
    applied(&mut state);
    let expected = [
        "Nom",
        "Prénom",
        "Né le",
        "Enfants",
        "Taille (m)",
        "Contact",
        "Situation",
        "Inscription",
        "Notes",
    ];
    assert_eq!(headers(&state), expected);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let app = fs::read_to_string(dir.path().join("annuaire/app.json")).expect("read");
    let mut app = serde_json::from_str(&app).expect("JSON");
    assert!(presentation_of(&mut app, "Personne").get("table").is_none());
}

/// The paths of the columns of the section shown.
fn column_paths(state: &AppState) -> Vec<String> {
    let rows = holder(state, "columns").table_rows(&content(state, "columns"));
    let rows = 0..rows.len();
    rows.map(|n| text(state, At::Row("columns", "Column", n), "Chemin"))
        .collect()
}

/// Scenario "Case décochée par erreur".
#[test]
fn table_unchecked_by_mistake() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    let before = column_paths(editor);
    assert_eq!(before.len(), 8);
    click_box(editor, FORM, "Table");
    form_intent(editor, FormIntent::Cancel);
    assert_eq!(shown(editor)[1], "[x] Table");
    assert_eq!(column_paths(editor), before);
}

/// Scenario "Arbre rendu au modèle".
#[test]
fn tree_deduced_again() {
    let (_dir, mut state) = directory();
    let before = labels(&state);
    let editor = design(&mut state);
    select(editor, ROOT);
    let boxes = |state: &AppState| shown(state)[1..].to_vec();
    assert_eq!(
        boxes(editor),
        [
            "[ ] Libellé",
            "[ ] Icône",
            "[ ] Style",
            "[x] Arbre",
            "Enfants"
        ]
    );
    click_box(editor, FORM, "Arbre");
    applied(&mut state);
    let editor = design(&mut state);
    let none = ["[ ] Libellé", "[ ] Icône", "[ ] Style", "[ ] Arbre"];
    assert_eq!(boxes(editor), none);
    assert_eq!(labels(&state), before);
}

/// Scenario "Section encore vide"; a table without column is not an error.
#[test]
fn empty_section_framed() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, ROOT);
    click_box(editor, FORM, "Libellé");
    assert_eq!(framed(editor, "Libellé"), Vec::<String>::new());
    apply(editor);
    assert_eq!(framed(editor, "Libellé").len(), 1);
    assert_eq!(framed(editor, "Arbre"), Vec::<String>::new());
    choose(editor, "Texte", "Texte : annuaire-titre");
    applied(&mut state);
    let editor = design(&mut state);
    assert_eq!(framed(editor, "Libellé"), Vec::<String>::new());
    show_tab(editor, FORM, TABLE);
    click_box(editor, FORM, "Table");
    applied(&mut state);
    assert_eq!(framed(design(&mut state), "Table"), Vec::<String>::new());
}

/// Scenario "Présentation refaite": its sections made and filled, then applied once only.
#[test]
fn presentation_made_again() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let presentations = app["presentations"]["items"].as_array_mut().expect("list");
            presentations.retain(|p| p["class"] != "Personne");
        });
    });
    let editor = design(&mut state);
    select(editor, NODE);
    check(editor, "Personne", "Libellé");
    apply(editor);
    select(editor, PERSON);
    assert_eq!(text(editor, At::Shown, "Chemin"), "nom");
    show_tab(editor, FORM, TABLE);
    click_box(editor, FORM, "Table");
    remove_rows(editor, "columns");
    add(editor, "columns", 0, "Column");
    open(editor, At::Row("columns", "Column", 0), "Chemin");
    choose_row(editor, &["prenom"]);
    apply(editor);
    // The titles of the groups of the form removed are used no more.
    let errors = |p: &Problem| p.severity == Severity::Error;
    assert!(
        !problems(editor).iter().any(errors),
        "{:?}",
        problems(editor)
    );
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(headers(&state), ["Prénom"]);
    let shown = labels(&state);
    assert!(shown.contains(&"Dupont".to_owned()), "{shown:?}");
}

/// Scenario "Champ rendu non modifiable", and the table of the descriptors with its detail.
#[test]
fn field_made_read_only() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, BEHAVIOR);
    assert_eq!(
        columns_of(editor, "features"),
        [
            "Chemin",
            "Modifiable",
            "Suppression permise",
            "Sélecteur",
            "Créateur"
        ]
    );
    add(editor, "features", 0, "PropertyDescriptor");
    let at = At::Row("features", "PropertyDescriptor", 0);
    open(editor, at, "Chemin");
    choose_row(editor, &["inscription"]);
    // Without value, the property can be edited: the first click says so, the second one not.
    for _ in 0..2 {
        let intent = field(editor, at, "Modifiable", |form, cell| match cell {
            FormCell::Widget(widget) => form.toggle_intent(widget),
            other => panic!("{other:?}"),
        });
        run(editor, intent);
    }
    // The row added is selected: its form shows the texts of its values.
    let texts = shown_labels(&form(editor, FORM));
    assert_eq!(texts.last().map(String::as_str), Some("Valeurs"));
    applied(&mut state);
    click_person(&mut state, "personnes", "Dupont");
    let editable = |label: &str| {
        let (form, cell) = crate::test_support::cell_labelled(&state, PERSON_FORM, label);
        match cell {
            FormCell::Widget(widget) => form.field_editable(widget),
            other => panic!("{other:?}"),
        }
    };
    assert!(!editable("Inscription"));
    assert!(editable("Nom"));
}

/// Scenario "Tables comparées".
#[test]
fn tab_kept_for_another_presentation() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    select(editor, DIRECTORY);
    let tabs = "|Libellé / Icône / Style / Arbre|Formulaire|Table*|Comportement des champs|";
    assert_eq!(shown(editor), [tabs, "[ ] Table"]);
    show_tab(editor, FORM, LABEL_ICON_TREE);
    select(editor, PERSON);
    assert_eq!(shown(editor)[1], "[x] Libellé");
}

/// Scenario "Onglets ajoutés au formulaire de l'annuaire": applied once only.
#[test]
fn tabs_made_without_json() {
    let (_dir, mut state): (TempDir, AppState) = directory();
    let editor = design(&mut state);
    show_element(editor, PERSON, "Champ : notes");
    press_element(editor, |buttons| buttons.remove.clone());
    // Out of any group: just after the last element.
    let last = (elements(editor).into_iter()).rfind(|line| !line.starts_with(' '));
    let last = last.expect("an element");
    select_element(editor, last.trim_end_matches('*'));
    add_element(editor, "Onglets");
    for key in ["onglet-notes", "onglet-aide"] {
        add_element(editor, "Onglet");
        create_text(editor, At::Shown, "Titre", key);
    }
    select_element(editor, "Onglet : onglet-notes");
    add_element(editor, "Champ");
    open(editor, At::Shown, "Chemin");
    choose_row(editor, &["notes"]);
    select_element(editor, "Onglet : onglet-aide");
    add_element(editor, "Texte fixe");
    choose(editor, "Libellé", "Texte : annuaire-titre");
    let shown = elements(editor);
    assert_eq!(
        shown[shown.len() - 5..],
        [
            "Onglets",
            "  Onglet : onglet-notes",
            "    Champ : notes",
            "  Onglet : onglet-aide",
            "    Texte fixe : annuaire-titre*"
        ]
    );
    apply(editor);
    assert_eq!(elements(editor), shown);
    // The texts created have no English text yet.
    let missing = problems(editor);
    assert!(
        missing.iter().all(|p| p.severity == Severity::Info),
        "{missing:?}"
    );
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let shown = shown_labels(&form(&state, PERSON_FORM));
    let place = (shown.iter().position(|label| label.starts_with('|'))).expect("tabs");
    assert_eq!(shown[place + 1..], ["Notes"]);
    let title = &shown[place];
    assert!(
        title.contains('*') && title.matches('|').count() == 3,
        "{title}"
    );
    show_tab(
        &mut state,
        PERSON_FORM,
        title.trim_matches('|').rsplit('|').next().expect("two"),
    );
}

/// The attributes of a person, in the order of the model.
fn person_fields(state: &AppState) -> Vec<String> {
    let app = state.app.as_ref().expect("app");
    let model = app.context.document().model();
    let person = model.class(model.class_id("Personne").expect("Personne"));
    (person.attributes().iter())
        .map(|a| format!("Champ : {}", a.name()))
        .collect()
}

/// Scenarios "Formulaire refait en une fois", "Formulaire enregistré et rouvert" and "Formulaire
/// neuf" (`content-tree`): the criterion of the change, applied once only.
#[test]
fn form_made_again() {
    let (dir, mut state) = directory();
    let fields = person_fields(&state);
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    click_box(editor, FORM, "Formulaire");
    assert_eq!(elements(editor), fields);
    while let Some(first) = elements(editor).first().cloned() {
        select_element(editor, first.trim_end_matches('*'));
        press_element(editor, |buttons| buttons.remove.clone());
    }
    let fill = |buttons: &TreeButtons<'_>| buttons.fill.as_ref().expect("the button").1.clone();
    let button = fill(&element_buttons(editor));
    run(editor, button.expect("missing fields"));
    assert_eq!(elements(editor), fields);
    assert_eq!(fill(&element_buttons(editor)), None);

    // A group before the first two fields, which enter it.
    select_element(editor, &fields[0]);
    add_element(editor, "Groupe");
    create_text(editor, At::Shown, "Libellé", "etat-civil");
    press_element(editor, |buttons| buttons.moves[0].clone());
    for field in &fields[..2] {
        select_element(editor, field);
        press_element(editor, |buttons| buttons.nest[0].clone());
    }
    let mut expected = vec!["Groupe : etat-civil".to_owned()];
    expected.extend(fields[..2].iter().map(|field| format!("  {field}")));
    expected.extend(fields[2..].iter().cloned());
    let plain = |state: &AppState| -> Vec<String> {
        let lines = elements(state).into_iter();
        lines
            .map(|line| line.trim_end_matches('*').to_owned())
            .collect()
    };
    assert_eq!(plain(editor), expected);
    apply(editor);
    let errors = |p: &Problem| p.severity == Severity::Error;
    assert!(
        !problems(editor).iter().any(errors),
        "{:?}",
        problems(editor)
    );
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let labels = shown_labels(&form(&state, PERSON_FORM));
    assert_eq!(
        labels[..4],
        ["[Essai]", "Nom", "Prénom", "Né le"],
        "{labels:?}"
    );
    assert_eq!(labels.len(), fields.len() + 1);

    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let mut state = AppState::open(&dir.path().join("annuaire/app.json"));
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    assert_eq!(elements(editor), expected);
}

/// Scenario "Formulaire de `Personne` rangé": the criterion of the drag and drop, applied once only.
#[test]
fn form_arranged_with_the_mouse() {
    let (dir, mut state) = directory();
    let editor = design(&mut state);
    show_element(editor, PERSON, "Champ : notes");
    add_element(editor, "Groupe");
    create_text(editor, At::Shown, "Libellé", "etat-civil");
    let group = "Groupe : etat-civil";
    add_element(editor, "Onglets");
    // Out of the group, by the bottom.
    drop_element(editor, "Onglets", "Onglets", 0.9, 0);
    add_element(editor, "Onglet");
    create_text(editor, At::Shown, "Titre", "onglet-notes");
    let (notes, children, size) = ("Champ : notes", "Champ : nombre_enfants", "Champ : taille");
    drop_element(editor, size, group, 0.5, 0);
    drop_element(editor, notes, "Onglet : onglet-notes", 0.5, 0);
    drop_element(editor, children, notes, 0.9, 9);
    drop_element(editor, "Champ : prenom", "Champ : nom", 0.1, 1);
    // Out of the tab.
    drop_element(editor, children, children, 0.9, 0);
    let expected = [
        "Groupe : personne-identite",
        "  Champ : prenom",
        "  Champ : nom",
        "  Champ : date_naissance",
        "Champ : contact_autorise",
        "Champ : situation",
        "Champ : inscription",
        "Séparateur",
        "Groupe : etat-civil",
        "  Champ : taille",
        "Onglets",
        "  Onglet : onglet-notes",
        "    Champ : notes",
        "Champ : nombre_enfants*",
    ];
    assert_eq!(elements(editor), expected);
    apply(editor);
    let errors = |p: &Problem| p.severity == Severity::Error;
    assert!(
        !problems(editor).iter().any(errors),
        "{:?}",
        problems(editor)
    );
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let labels = shown_labels(&form(&state, PERSON_FORM));
    let tabs = (labels.iter().position(|label| label.starts_with('|'))).expect("tabs");
    assert_eq!(labels[1..3], ["Prénom", "Nom"], "{labels:?}");
    assert_eq!(labels[tabs + 1..], ["Notes", "Enfants"]);

    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let mut state = AppState::open(&dir.path().join("annuaire/app.json"));
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    let opened = elements(editor);
    assert_eq!(opened[..13], expected[..13]);
    assert_eq!(opened[13], children);
}

/// Scenario "Références contenantes laissées à l'arbre".
#[test]
fn contents_are_not_missing_fields() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    let active = |state: &AppState| element_buttons(state).fill.expect("the button").1.is_some();
    show_presentation(editor, DIRECTORY, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    assert!(!active(editor));
}

/// Scenario "Attributs hérités" (`content-tree`): before those of the class itself.
#[test]
fn inherited_attributes_are_missing_fields() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("annuaire.model.json"), |model| {
            let classes = model["packages"][0]["classes"]
                .as_array_mut()
                .expect("list");
            let person = classes.iter_mut().find(|c| c["name"] == "Personne");
            person.expect("Personne")["superClass"] = json!("Fiche");
            classes.push(json!({ "name": "Fiche",
                "attributes": [ { "name": "code", "type": "String" } ] }));
        });
    });
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    click_box(editor, FORM, "Formulaire");
    // The section deduced from the model has them already.
    for _ in 0..2 {
        select_element(editor, elements(editor)[0].clone().trim_end_matches('*'));
        press_element(editor, |buttons| buttons.remove.clone());
    }
    assert!(
        !elements(editor)
            .iter()
            .any(|field| field.contains(" : code"))
    );
    let button = element_buttons(editor).fill.expect("the button").1;
    run(editor, button.expect("missing fields"));
    let shown = elements(editor);
    // Added after the node selected, that took the place of those removed.
    assert_eq!(shown[1..3], ["Champ : code", "Champ : nom"]);
}

/// Scenarios "Section créée" and "Section déjà déclarée" (`configuration-editor`): nothing to create
/// under the node of the presentations, nor under a set.
#[test]
fn nothing_to_create_under_the_presentations() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app["presentationSets"] = json!([ { "name": "compact" } ]);
        });
    });
    let editor = design(&mut state);
    let set = (labels(editor).into_iter()).find(|label| label.contains("compact"));
    for node in [NODE.to_owned(), set.expect("the set")] {
        let entries: Vec<String> = menu(editor, &node);
        let entries: Vec<&str> = entries.iter().map(|entry| entry.trim()).collect();
        assert_eq!(entries, ["Supprimer"], "{node}");
    }
}

/// A set `compact` with a presentation of the directory and one of the persons.
fn directory_with_a_set() -> (TempDir, AppState) {
    directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app["presentationSets"] = json!([ { "name": "compact", "presentations": [
                { "class": "Annuaire", "icon": { "default": "annuaire" } },
                { "class": "Personne", "label": { "path": "nom" } } ] } ]);
        });
    })
}

const SET: &str = "Jeu de présentations : compact";

fn has_deletion(state: &AppState, node: &str) -> bool {
    let entries = menu(state, node);
    entries.iter().any(|entry| entry.trim() == "Supprimer")
}

/// Scenarios "Présentation supprimée depuis l'arbre" (`configuration-editor`) and "Présentation
/// d'un jeu".
#[test]
fn presentation_of_a_set_deleted_in_the_tree() {
    let (_dir, mut state) = directory_with_a_set();
    let editor = design(&mut state);
    unfold(editor, SET);
    assert!(has_deletion(editor, DIRECTORY));
    crate::tests::model_editor::ask_deletion(editor, DIRECTORY);
    crate::tests::links::confirm(editor, crate::LinkFate::Clear);
    assert!(!labels(editor).iter().any(|label| label == DIRECTORY));
    select(editor, SET);
    assert_eq!(classes(editor)[1], "Annuaire");
    assert_eq!(classes(editor)[2], "Personne Libellé");
}

/// Scenario "Présentation par défaut": neither the menu nor the key deletes it.
#[test]
fn default_presentation_not_deleted() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    unfold(editor, NODE);
    assert!(!has_deletion(editor, PERSON));
    // What the key does too.
    crate::tests::model_editor::ask_deletion(editor, PERSON);
    assert!(editor.dialog().is_none());
    assert!(labels(editor).iter().any(|label| label == PERSON));
}

/// Scenarios "Boutons de la table des classes" and "Boutons de la table d'un jeu".
#[test]
fn buttons_of_the_classes() {
    let (_dir, mut state) = directory_with_a_set();
    let editor = design(&mut state);
    let buttons = |editor: &mut AppState, node: &str| {
        select(editor, node);
        select_named_row(editor, "Personne");
        let (form, cell) = classes_cell(editor);
        let remove = form.table_buttons(cell).expect("buttons").remove;
        (
            remove.map(|intent| intent.is_some()),
            form.table_toolbar(cell).len(),
        )
    };
    assert_eq!(buttons(editor, NODE), (None, 1));
    assert_eq!(buttons(editor, SET), (Some(true), 0));
}

/// Takes every row of the table `name` out.
fn remove_rows(state: &mut AppState, name: &str) {
    loop {
        let (shown, cell) = (holder(state, name), content(state, name));
        let rows = shown.table_rows(&cell);
        let Some(row) = rows.first() else { return };
        let select = shown.select_intent(&cell, row);
        run(state, select);
        let buttons = holder(state, name).table_buttons(&content(state, name));
        let remove = buttons.expect("buttons").remove.flatten();
        run(state, remove.expect("a row selected"));
    }
}

/// The table of the classes of the form shown.
fn classes_cell(state: &AppState) -> (FormRef<'_>, &ContentCell) {
    content_table(state, FORM)
}

/// The rows of the table of the classes: the name of the class, then the headers of the columns
/// whose box is checked.
fn classes(state: &AppState) -> Vec<String> {
    let (form, cell) = classes_cell(state);
    let columns = form.content_columns(cell).expect("a table");
    (form.table_rows(cell).into_iter())
        .map(|row| {
            let mut line = vec![row_name(form, cell, row)];
            for column in columns.iter().filter(|column| column.is_check()) {
                let shown = form.table_cell(cell, row, column).expect("a box");
                let FormCell::Content(content) = shown.cell else {
                    panic!("a content")
                };
                if shown.form.content_form(content).object.is_some() {
                    line.push(column.label.clone());
                }
            }
            line.join(" ")
        })
        .collect()
}

/// Clicks on the box `section` of the row of `class`, in the table.
pub(crate) fn check(state: &mut AppState, class: &str, section: &str) {
    let (form, cell) = classes_cell(state);
    let columns = form.content_columns(cell).expect("a table");
    let column = (columns.iter().find(|c| c.is_check() && c.label == section)).expect(section);
    let rows = form.table_rows(cell);
    let row = (rows.iter().find(|row| row_name(form, cell, row) == class)).expect(class);
    let shown = form.table_cell(cell, row, column).expect("a box");
    let FormCell::Content(content) = shown.cell else {
        panic!("a content")
    };
    let intent = shown.form.content_form(content).toggle.expect("one class");
    run(state, intent);
}

/// Double-clicks on the row of `class`, in the table: the first click selects it.
pub(crate) fn open_class(state: &mut AppState, class: &str) {
    select_named_row(state, class);
    let (form, cell) = classes_cell(state);
    let row = form.selected_row(cell).expect("a row");
    let intent = form.open_intent(cell, form.table_rows(cell)[row]);
    run(state, intent.expect("a table whose rows open"));
}

/// The name of the row selected.
fn selected_class(state: &AppState) -> Option<String> {
    let (form, cell) = classes_cell(state);
    let row = form.selected_row(cell)?;
    Some(row_name(form, cell, form.table_rows(cell)[row]))
}

const DIRECTORY_CLASSES: [&str; 3] = [
    "Racine Arbre",
    "Annuaire Icône Arbre",
    "Personne Libellé Icône Formulaire Table",
];

/// Scenarios "Nœud de l'annuaire" and "Classes de l'annuaire".
#[test]
fn classes_of_the_directory() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    let node = tree_row(editor, NODE);
    assert!(!tree(editor).expanded(node));
    unfold(editor, NODE);
    assert_eq!(
        labels(editor)[node + 1..node + 4],
        [ROOT, DIRECTORY, PERSON]
    );
    assert!((1..4).all(|child| !tree(editor).expandable(node + child)));
    select(editor, NODE);
    assert_eq!(classes(editor), DIRECTORY_CLASSES);
    let (shown, cell) = classes_cell(editor);
    let headers: Vec<&str> = (shown.content_columns(cell).expect("a table").iter())
        .map(|column| column.label.as_str())
        .collect();
    assert_eq!(
        headers,
        [
            "Classe",
            "Libellé",
            "Icône",
            "Style",
            "Arbre",
            "Formulaire",
            "Table"
        ]
    );
    // Scenario "Table à une ligne par objet" (`form-contents`).
    assert_eq!(shown.content_filter(cell), Some(""));
    let count = DIRECTORY_CLASSES.len();
    assert_eq!(
        shown.content_counter(cell),
        Some(format!("{count} / {count}"))
    );
    assert!(shown.row_detail(cell).is_none());
    let buttons = shown.table_buttons(cell).expect("buttons");
    assert!(buttons.add.is_empty());
    assert!(buttons.remove.is_none());
    assert!(!shown.modified());
    assert!(!editor.is_modified());
}

/// Scenarios "Classe ajoutée au modèle", "Présentation d'une classe ajoutée", and "Cible ajoutée"
/// (`form-contents`).
#[test]
fn class_added_to_the_model() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, NODE);
    let package = (labels(editor).into_iter()).find(|label| label.starts_with("Package"));
    create_in(editor, &package.expect("the package"), "nouvelle-classe");
    let name = attr(editor, "Class", "name");
    type_and_leave(editor, name, "Service");
    form_intent(editor, FormIntent::Apply);
    select(editor, NODE);
    let mut expected = DIRECTORY_CLASSES.map(str::to_owned).to_vec();
    expected.push("Service".to_owned());
    assert_eq!(classes(editor), expected);
    assert!(!form(editor, FORM).modified());
    unfold(editor, NODE);
    let node = "Présentation : Service".to_owned();
    select_named_row(editor, "Service");
    check(editor, "Service", "Table");
    // Created with the class, without any section.
    assert!(labels(editor).contains(&node));
    apply(editor);
    assert!(labels(editor).contains(&node));
    assert_eq!(selected_class(editor).as_deref(), Some("Service"));
    assert_eq!(classes(editor)[3], "Service Table");
}

/// Unchecks every section of the row `row` of the table of the classes.
fn uncheck_all(state: &mut AppState, row: usize) {
    let line = classes(state)[row].clone();
    let mut words = line.split(' ');
    let class = words.next().expect("a class").to_owned();
    for section in words {
        check(state, &class, section);
    }
    assert_eq!(classes(state)[row], class);
}

/// Scenarios "Présentation vidée", and "Objet vidé" and "Ligne sans objet" (`form-contents`).
#[test]
fn presentation_emptied() {
    let (dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let presentations = app["presentations"]["items"].as_array_mut().expect("list");
            presentations.retain(|p| p["class"] != "Racine");
        });
    });
    let editor = design(&mut state);
    select(editor, NODE);
    select_named_row(editor, "Annuaire");
    uncheck_all(editor, 1);
    apply(editor);
    assert_eq!(selected_class(editor).as_deref(), Some("Annuaire"));
    assert_eq!(classes(editor)[1], "Annuaire");
    unfold(editor, NODE);
    assert!(labels(editor).iter().any(|label| label == DIRECTORY));
    // The row of `Racine`, without object, made none.
    assert!(!labels(editor).iter().any(|label| label == ROOT));
    editor.dispatch(Intent::Save);
    let app = fs::read_to_string(dir.path().join("annuaire/app.json")).expect("read");
    let app: serde_json::Value = serde_json::from_str(&app).expect("JSON");
    let items = app["presentations"]["items"].as_array().expect("a list");
    assert_eq!(items[0], json!({ "class": "Annuaire" }));
    assert_eq!(items.len(), 2);
}

/// Scenarios "Présentation retirée", and "Ligne vidée" and "Ligne vide remplie" (`form-contents`),
/// in a set.
#[test]
fn presentation_removed_and_made() {
    let (_dir, mut state) = directory_with_a_set();
    let editor = design(&mut state);
    unfold(editor, SET);
    select(editor, SET);
    select_named_row(editor, "Personne");
    check(editor, "Personne", "Libellé");
    apply(editor);
    assert_eq!(selected_class(editor).as_deref(), Some("Personne"));
    assert_eq!(classes(editor), ["Racine", "Annuaire Icône", "Personne"]);
    assert!(!labels(editor).iter().any(|label| label == PERSON));

    // The button empties the row, which stays.
    select_named_row(editor, "Annuaire");
    let (shown, cell) = classes_cell(editor);
    let remove = shown.table_buttons(cell).expect("buttons").remove.flatten();
    run(editor, remove.expect("a presentation"));
    assert_eq!(selected_class(editor).as_deref(), Some("Annuaire"));
    check(editor, "Racine", "Arbre");
    apply(editor);
    assert_eq!(classes(editor), ["Racine Arbre", "Annuaire", "Personne"]);
    assert!(labels(editor).iter().any(|label| label == ROOT));
    assert!(!labels(editor).iter().any(|label| label == DIRECTORY));
}

/// Scenario "Présentation ouverte": from its node folded too.
#[test]
fn presentation_opened() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, NODE);
    assert!(!labels(editor).iter().any(|label| label == PERSON));
    open_class(editor, "Personne");
    assert_eq!(highlighted(editor), [PERSON]);
    assert_eq!(shown(editor)[1], "[x] Libellé");
    // The selection of the node itself shows it too, and that of its parent the table.
    select(editor, NODE);
    assert_eq!(classes(editor), DIRECTORY_CLASSES);
    select(editor, PERSON);
    assert_eq!(shown(editor)[1], "[x] Libellé");
}

/// Scenario "Cases cochées puis présentation ouverte": a presentation that the document has once
/// the copy is applied; with others checked in the same table.
#[test]
fn presentation_checked_then_opened() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let presentations = app["presentations"]["items"].as_array_mut().expect("list");
            presentations.retain(|p| p["class"] == "Racine");
        });
    });
    let editor = design(&mut state);
    select(editor, NODE);
    check(editor, "Personne", "Formulaire");
    check(editor, "Annuaire", "Libellé");
    check(editor, "Annuaire", "Table");
    open_class(editor, "Annuaire");
    // The question first: nothing is opened behind it.
    assert_eq!(highlighted(editor), [NODE]);
    assert_eq!(classes(editor)[1], "Annuaire Libellé Table");
    answer(editor, "Appliquer");
    assert_eq!(highlighted(editor), [DIRECTORY]);
    assert_eq!(shown(editor)[1], "[x] Libellé");
    show_tab(editor, FORM, TABLE);
    assert_eq!(shown(editor)[1], "[x] Table");
    assert!(labels(editor).iter().any(|label| label == PERSON));
}

/// Scenario "Classe sans présentation": with and without changes to apply.
#[test]
fn class_without_presentation_opened() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let presentations = app["presentations"]["items"].as_array_mut().expect("list");
            presentations.retain(|p| p["class"] != "Annuaire");
        });
    });
    let editor = design(&mut state);
    select(editor, NODE);
    open_class(editor, "Annuaire");
    assert_eq!(highlighted(editor), [NODE]);
    assert_eq!(selected_class(editor).as_deref(), Some("Annuaire"));
    check(editor, "Racine", "Icône");
    open_class(editor, "Annuaire");
    assert!(editor.dialog().is_none());
    assert_eq!(highlighted(editor), [NODE]);
    assert_eq!(classes(editor)[0], "Racine Icône Arbre");
}

/// Scenario "Plusieurs classes cochées": applied once, the table shown all along.
#[test]
fn several_classes_checked() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app["presentations"] = json!({});
        });
    });
    let editor = design(&mut state);
    select(editor, NODE);
    for (class, section) in [
        ("Personne", "Libellé"),
        ("Personne", "Table"),
        ("Annuaire", "Arbre"),
    ] {
        check(editor, class, section);
    }
    let expected = ["Racine", "Annuaire Arbre", "Personne Libellé Table"];
    assert_eq!(classes(editor), expected);
    apply(editor);
    assert_eq!(classes(editor), expected);
    assert_eq!(highlighted(editor), [NODE]);
    unfold(editor, NODE);
    let node = tree_row(editor, NODE);
    let mut presentations = labels(editor)[node + 1..node + 3].to_vec();
    presentations.sort();
    assert_eq!(presentations, [DIRECTORY, PERSON]);
    assert!(!labels(editor).iter().any(|label| label == ROOT));
}

/// A class deleted while its presentation in a set is kept: its row comes after the others, and
/// the button takes it out.
#[test]
fn class_deleted() {
    let (_dir, mut state) = directory_with_a_set();
    let editor = design(&mut state);
    crate::tests::model_editor::ask_deletion(editor, "Classe : Annuaire");
    crate::tests::links::confirm(editor, crate::LinkFate::Keep);
    select(editor, NODE);
    assert_eq!(
        classes(editor),
        [DIRECTORY_CLASSES[0], DIRECTORY_CLASSES[2]]
    );
    select(editor, SET);
    let rows = classes(editor);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[..2], ["Racine", "Personne Libellé"]);
    assert!(rows[2].ends_with("Icône"), "{}", rows[2]);
    let (shown, cell) = classes_cell(editor);
    let select = shown.select_intent(cell, shown.table_rows(cell)[2]);
    run(editor, select);
    let (shown, cell) = classes_cell(editor);
    let remove = shown.table_buttons(cell).expect("buttons").remove.flatten();
    run(editor, remove.expect("a presentation"));
    assert_eq!(classes(editor), ["Racine", "Personne Libellé"]);
}

/// The columns of boxes sort like booleans, and the headers follow the language.
#[test]
fn classes_sorted_by_a_box() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, NODE);
    let (shown, cell) = classes_cell(editor);
    let columns = shown.content_columns(cell).expect("a table");
    let column = columns.iter().position(|column| column.label == "Libellé");
    let sort = shown.sort_intent(cell, column.expect("the column"));
    run(editor, sort.expect("a list without order"));
    assert_eq!(classes(editor)[2], DIRECTORY_CLASSES[2]);
    let (shown, cell) = classes_cell(editor);
    let sort = shown.sort_intent(cell, column.expect("the column"));
    run(editor, sort.expect("a list without order"));
    assert_eq!(classes(editor)[0], DIRECTORY_CLASSES[2]);
    assert!(!form(editor, FORM).modified());
    editor.dispatch(Intent::SetLanguage("en".into()));
    let (shown, cell) = classes_cell(editor);
    let headers: Vec<&str> = (shown.content_columns(cell).expect("a table").iter())
        .map(|column| column.label.as_str())
        .collect();
    assert_eq!(
        headers,
        ["Class", "Label", "Icon", "Style", "Tree", "Form", "Table"]
    );
}

/// Scenario "Case décochée" (`form-contents`), and a value given back without any change.
#[test]
fn box_unchecked_then_cancelled() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, NODE);
    check(editor, "Personne", "Table");
    assert!(form(editor, FORM).modified());
    form_intent(editor, FormIntent::Cancel);
    assert_eq!(classes(editor), DIRECTORY_CLASSES);
    assert!(!form(editor, FORM).modified());
    show_presentation(editor, PERSON, TABLE);
    assert_eq!(column_paths(editor).len(), 8);
}

/// Scenario "Widget d'une date".
#[test]
fn widget_of_a_date() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, NODE);
    for _ in 0..2 {
        check(editor, "Personne", "Formulaire");
    }
    apply(editor);
    let store = editor.app.as_ref().expect("app").context.document().store();
    let widgets: Vec<&str> = (store.descendants(store.root().expect("root")).into_iter())
        .map(|obj| store.model().class(store.class_of(obj)).name())
        .filter(|name| ["DateField", "DateTimeField", "TextArea"].contains(name))
        .collect();
    assert_eq!(widgets, ["DateField", "DateTimeField"]);
}

/// The directory whose persons have a first attribute more, a list of values.
fn directory_with_a_list(name: &str, attr_type: &str) -> (TempDir, AppState) {
    directory_with(|dir| {
        edit_json(&dir.join("annuaire.model.json"), |model| {
            let classes = model["packages"][0]["classes"].as_array_mut();
            let class = (classes.expect("classes").iter_mut())
                .find(|class| class["name"] == "Personne")
                .expect("Personne");
            let attributes = class["attributes"].as_array_mut().expect("attributes");
            let list = json!({ "name": name, "type": attr_type, "upperBound": -1 });
            attributes.insert(0, list);
        });
    })
}

/// Scenario "Libellé sans liste".
#[test]
fn label_without_a_list() {
    let (_dir, mut state) = directory_with_a_list("tags", "String");
    let editor = design(&mut state);
    select(editor, NODE);
    for _ in 0..2 {
        check(editor, "Personne", "Libellé");
    }
    apply(editor);
    let store = editor.app.as_ref().expect("app").context.document().store();
    let labels: Vec<&str> = (store.descendants(store.root().expect("root")).into_iter())
        .filter_map(|obj| {
            let class = store.model().class(store.class_of(obj));
            let path = (class.name() == "LabelSection").then(|| class.attribute("path"))?;
            match store.get(obj, path?) {
                Value::Str(path) => Some(path),
                _ => None,
            }
        })
        .collect();
    assert_eq!(labels, ["nom"]);
}

/// Scenario "Liste de dates": its field has no widget, as it would accept only that of a text.
#[test]
fn widget_of_a_list_of_dates() {
    let (_dir, mut state) = directory_with_a_list("conges", "Date");
    let editor = design(&mut state);
    select(editor, NODE);
    for _ in 0..2 {
        check(editor, "Personne", "Formulaire");
    }
    apply(editor);
    state.prepare();
    assert_eq!(state.preview_stale(), None);
    let editor = design(&mut state);
    let store = editor.app.as_ref().expect("app").context.document().store();
    let widgets = (store.descendants(store.root().expect("root")).into_iter())
        .filter(|&obj| store.model().class(store.class_of(obj)).name() == "DateField");
    assert_eq!(widgets.count(), 1);
}

/// Shows the list of the widget « Contenu et fiche » of the element selected by the class `class`,
/// that of the line after the widget.
fn choose_viewer(state: &mut AppState, class: &str) {
    let class = crate::chooser::tests::model(state).class_id(class);
    let (form, cell) = (holder(state, "widget"), content(state, "widget"));
    let slot = match form.content_lines(&cell)[1] {
        ContentLine::Empty {
            parent, reference, ..
        } => Slot::Empty { parent, reference },
        ContentLine::Row(ref row) => Slot::Object(row.object),
        ref line => panic!("{line:?}"),
    };
    let intent = form.class_intent(&cell, slot, Some(class.expect("class")));
    run(state, intent);
}

/// The directory whose form shows an object of any class, in design mode: a field of its persons is
/// added to the form of the directories, with the widget `widget`.
fn persons_shown_by(widget: &str) -> (TempDir, AppState) {
    let (dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let view = &mut app["window"]["content"]["children"][1]["children"][1]["widget"];
            view.as_object_mut().expect("a form").remove("class");
            view["send"] = json!("personne");
        });
    });
    let editor = design(&mut state);
    show_presentation(editor, DIRECTORY, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    add_element(editor, "Champ");
    type_at(editor, At::Shown, "Chemin", "personnes");
    fill(editor, "widget", 0, widget);
    (dir, state)
}

/// Scenarios "Fiche à droite" and "Case selon la liste".
#[test]
fn list_with_the_form_of_its_row() {
    let (_dir, mut state) = persons_shown_by("ContentWithForm");
    let editor = design(&mut state);
    let widget = At::Row("widget", "ContentWithForm", 0);
    // Whether the box is checked, if it is shown.
    let in_place = |state: &AppState| {
        let (_, line) = row(state, ("widget", "ContentWithForm", 0));
        let form = holder(state, "widget");
        let fields = &form.row_form(line.class).expect("its form").fields;
        let shown = (line.fields.iter()).any(|&i| fields[i].label == "Table modifiable sur place");
        shown.then(|| {
            field(
                state,
                widget,
                "Table modifiable sur place",
                |form, cell| match cell {
                    FormCell::Widget(widget) => form.value(widget) == FieldValue::Check(Some(true)),
                    other => panic!("{other:?}"),
                },
            )
        })
    };
    for (viewer, shown) in [
        ("ContentTable", Some(false)),
        ("ContentTree", None),
        ("ContentTable", Some(false)),
    ] {
        choose_viewer(editor, viewer);
        assert_eq!(in_place(editor), shown, "{viewer}");
    }
    choose_entry(editor, widget, "Place de la fiche", "À droite");
    applied(&mut state);

    select(&mut state, "Annuaire");
    let (shown, list) = content_table(&state, PERSON_FORM);
    assert!(list.is_text_table());
    assert_eq!(list.form_side(), Some(FormSide::Right));
    assert_eq!(shown.table_rows(list).len(), 10);
}

/// Scenario "Option choisie" of the rows that open (`configuration-editor`): the table of the persons
/// opens them once it is applied.
#[test]
fn rows_that_open_chosen() {
    let (_dir, mut state) = persons_shown_by("ContentTable");
    let opens = |state: &mut AppState| {
        select(state, "Annuaire");
        let shown = form(state, PERSON_FORM);
        let list = content_cell_of(state, PERSON_FORM);
        shown
            .open_intent(&list, shown.table_rows(&list)[0])
            .is_some()
    };
    applied(&mut state);
    assert!(!opens(&mut state));
    let widget = At::Row("widget", "ContentTable", 0);
    change(
        design(&mut state),
        widget,
        "Lignes qui s'ouvrent",
        |form, field| form.toggle_intent(field),
    );
    applied(&mut state);
    assert!(opens(&mut state));
}

/// Scenario "Place choisie" of the buttons of a list, for a table and for a tree.
#[test]
fn buttons_of_a_list_at_its_left() {
    for viewer in ["ContentTable", "ContentTree"] {
        let (_dir, mut state) = persons_shown_by(viewer);
        let editor = design(&mut state);
        let widget = At::Row("widget", viewer, 0);
        choose_entry(editor, widget, "Place des boutons", "À gauche");
        applied(&mut state);

        select(&mut state, "Annuaire");
        let list = content_cell_of(&state, PERSON_FORM);
        assert!(
            form(&state, PERSON_FORM).has_button_column(&list),
            "{viewer}"
        );
    }
}

/// The boxes checked among the options of the table section shown.
fn options_checked(state: &AppState) -> Vec<&'static str> {
    let options = [
        "Filtre",
        "Filtre par colonne",
        "Nombre d'éléments",
        "Icône de l'objet",
        "En-tête",
        "Trier",
        "Élargir",
        "Déplacer",
        "Choisir les colonnes",
        "Garder les réglages",
        "Fond alterné",
    ];
    (options.into_iter())
        .filter(|label| {
            field(state, At::Shown, label, |form, cell| match cell {
                FormCell::Widget(widget) => form.value(widget) == FieldValue::Check(Some(true)),
                other => panic!("{other:?}"),
            })
        })
        .collect()
}

/// Scenario "Filtre retiré"; the header, without value in the file, is not checked.
#[test]
fn options_of_a_table() {
    let (_dir, mut state) = directory();
    assert_eq!(table(&state).filter(), Some(""));
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, OPTIONS);
    assert_eq!(options_checked(editor), ["Filtre", "Nombre d'éléments"]);
    change(editor, At::Shown, "Filtre", |form, field| {
        form.toggle_intent(field)
    });
    applied(&mut state);
    assert_eq!(table(&state).filter(), None);
    assert_eq!(table(&state).counter().as_deref(), Some("10"));
}

/// What the height of the rows shows, in the table section shown.
fn height_chosen(state: &AppState) -> String {
    field(
        state,
        At::Shown,
        "Hauteur des lignes",
        |form, cell| match cell {
            FormCell::Widget(widget) => match form.value(widget) {
                FieldValue::Choice { text, .. } => text,
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        },
    )
}

/// Scenario "Grandes lignes sans fond alterné".
#[test]
fn look_of_the_rows() {
    let (_dir, mut state) = directory();
    let look = |state: &AppState| (table(state).row_height(), table(state).is_striped());
    assert_eq!(look(&state), (RowHeight::Normal, true));
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, OPTIONS);
    choose_entry(editor, At::Shown, "Hauteur des lignes", "Grande");
    // Without value in the file, the box is not checked: checked, then unchecked.
    for _ in 0..2 {
        change(editor, At::Shown, "Fond alterné", |form, field| {
            form.toggle_intent(field)
        });
    }
    applied(&mut state);
    assert_eq!(look(&state), (RowHeight::Large, false));
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, OPTIONS);
    choose_entry(editor, At::Shown, "Hauteur des lignes", "Serrée");
    applied(&mut state);
    assert_eq!(look(&state), (RowHeight::Compact, false));
}

/// Scenario "Colonnes mises au choix".
#[test]
fn columns_to_choose() {
    let (_dir, mut state) = directory();
    assert!(state.column_menu("personnes").is_empty());
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, OPTIONS);
    change(editor, At::Shown, "Choisir les colonnes", |form, field| {
        form.toggle_intent(field)
    });
    applied(&mut state);
    let menu = outline(&state.column_menu("personnes"));
    assert_eq!(menu.len(), 9 + 2);
    assert_eq!((&*menu[0], &*menu[8]), ("Nom [x]", "Notes [ ]"));
}

/// Scenario "Colonnes filtrées".
#[test]
fn columns_to_filter() {
    let (_dir, mut state) = directory();
    assert!(!table(&state).has_column_filters());
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, OPTIONS);
    change(editor, At::Shown, "Filtre par colonne", |form, field| {
        form.toggle_intent(field)
    });
    applied(&mut state);
    assert!(table(&state).has_column_filters());
}

/// The place of the prepared filters in the form of a table section.
const FILTERS: &str = "preparedFilters";

/// Scenario "Filtre préparé déclaré".
#[test]
fn prepared_filter_declared() {
    let (_dir, mut state) = directory();
    assert!(table(&state).prepared_filters().is_empty());
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    show_tab(editor, FORM, "Filtres préparés");
    add(editor, FILTERS, 0, "PreparedFilter");
    let filter = At::Row(FILTERS, "PreparedFilter", 0);
    type_at(editor, filter, "Nom", "maries");
    create_text(editor, filter, "Libellé", "maries");
    fill(editor, "when", 0, "Compare");
    let condition = At::Row("when", "Compare", 0);
    open(editor, condition, "Chemin");
    choose_row(editor, &["situation"]);
    choose_entry(editor, condition, "Valeur", "MARIE");
    // The text has no English yet: a note, which does not prevent the preview.
    apply(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let filters = table(&state).prepared_filters();
    assert_eq!((filters.len(), filters[0].text()), (1, "Essai"));
    assert_eq!(table(&state).row_count(), 10);
    let choose = TableIntent::ChooseFilter(Some(0));
    send_to_table(&mut state, "personnes", choose);
    assert_eq!(table(&state).row_count(), 3);
}

/// Scenario "Attribut renommé".
#[test]
fn attribute_of_a_prepared_filter_renamed() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            declare_prepared_filters(app, "maries")
        });
    });
    let editor = design(&mut state);
    unfold(editor, "Classe : Personne");
    let label = "Attribut situation : SituationFamiliale";
    rename(editor, label, "Feature", "statut");
    let paths = texts(editor, "Compare", "path");
    assert!(paths.contains(&"statut".to_owned()), "{paths:?}");
    assert!(!paths.contains(&"situation".to_owned()), "{paths:?}");
    no_problem(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(table(&state).row_count(), 3);
}

/// Scenario "Colonne masquée au départ" (`configuration-editor`).
#[test]
fn column_hidden_at_first() {
    let (_dir, mut state) = directory();
    let before = headers(&state);
    assert_eq!(before[1], "Prénom");
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    let column = At::Row("columns", "Column", 1);
    change(editor, column, "Masquée", |form, field| {
        form.toggle_intent(field)
    });
    applied(&mut state);
    let after = headers(&state);
    assert_eq!(after.len(), before.len() - 1);
    assert!(!after.contains(&before[1]));
}

/// Scenarios "Table déduite" and "Options d'une section créée".
#[test]
fn table_deduced() {
    let (_dir, mut state) = directory();
    let fields = person_fields(&state);
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    click_box(editor, FORM, "Table");
    click_box(editor, FORM, "Table");
    let paths = column_paths(editor).into_iter();
    let paths: Vec<String> = paths.map(|path| format!("Champ : {path}")).collect();
    assert_eq!(paths, fields);
    show_tab(editor, FORM, OPTIONS);
    assert_eq!(
        options_checked(editor),
        [
            "Filtre",
            "Nombre d'éléments",
            "En-tête",
            "Trier",
            "Élargir",
            "Déplacer",
            "Garder les réglages",
            "Fond alterné"
        ]
    );
    assert_eq!(height_chosen(editor), "Normale");
    applied(&mut state);
    assert_eq!(headers(&state).len(), fields.len());
}

/// Adds to the model of `dir` a class `Employe`, that inherits from `Personne`.
fn add_employee(dir: &std::path::Path) {
    edit_json(&dir.join("annuaire.model.json"), |model| {
        let classes = (model["packages"][0]["classes"].as_array_mut()).expect("list");
        classes.push(json!({ "name": "Employe", "superClass": "Personne",
            "attributes": [ { "name": "matricule", "type": "String" } ] }));
    });
}

/// Scenario "Section de la classe mère": that of the draft, when it is not applied yet.
#[test]
fn section_of_the_super_class() {
    let (_dir, mut state) = directory_with(add_employee);
    let fields = person_fields(&state).len();
    let editor = design(&mut state);
    select(editor, NODE);
    // That of the file has 8 columns, and the one deduced from `Employe` one more than this one.
    for _ in 0..2 {
        check(editor, "Personne", "Table");
    }
    check(editor, "Employe", "Table");
    apply(editor);
    show_presentation(editor, "Présentation : Employe", TABLE);
    assert_eq!(column_paths(editor).len(), fields);
}

/// Scenario "Section héritée dans le formulaire d'une présentation".
#[test]
fn section_of_the_super_class_in_its_form() {
    let (_dir, mut state) = directory_with(|dir| {
        add_employee(dir);
        edit_json(&dir.join("app.json"), |app| {
            let presentations = app["presentations"]["items"].as_array_mut().expect("list");
            presentations.push(json!({ "class": "Employe", "label": { "path": "nom" } }));
        });
    });
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    let expected = column_paths(editor);
    assert_eq!(expected.len(), 8);
    show_presentation(editor, "Présentation : Employe", TABLE);
    click_box(editor, FORM, "Table");
    assert_eq!(column_paths(editor), expected);
}

/// Scenario "Section du jeu parent dans le formulaire d'une présentation", and a section unchecked
/// by mistake, which is not that of the file.
#[test]
fn section_of_the_parent_set_in_its_form() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app["presentationSets"] = json!([ { "name": "compact", "presentations": [
                { "class": "Personne", "label": { "path": "prenom" } } ] } ]);
        });
    });
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    let expected = elements(editor);
    let set = (labels(editor).into_iter()).find(|label| label.contains("compact"));
    let node = tree_row(editor, &set.expect("the set"));
    select_row(editor, node + 1);
    show_tab(editor, FORM, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    assert_eq!(elements(editor), expected);
    show_tab(editor, FORM, LABEL_ICON_TREE);
    assert_eq!(text(editor, At::Shown, "Chemin"), "prenom");
    for _ in 0..2 {
        click_box(editor, FORM, "Libellé");
    }
    assert_eq!(text(editor, At::Shown, "Chemin"), "nom");
    apply(editor);
    no_problem(editor);
}

/// Scenario "Section du jeu parent".
#[test]
fn section_of_the_parent_set() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            app["presentationSets"] = json!([ { "name": "compact" } ]);
        });
    });
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    let expected = elements(editor);
    let set = (labels(editor).into_iter()).find(|label| label.contains("compact"));
    let set = set.expect("the set");
    select(editor, &set);
    check(editor, "Personne", "Formulaire");
    apply(editor);
    no_problem(editor);
    unfold(editor, &set);
    let node = tree_row(editor, &set);
    select_row(editor, node + 1);
    show_tab(editor, FORM, FORM_TAB);
    assert_eq!(elements(editor), expected);
}

/// Scenario "Arbre déduit".
#[test]
fn tree_deduced() {
    let (_dir, mut state) = directory();
    let before = labels(&state);
    let editor = design(&mut state);
    select(editor, ROOT);
    let children = |state: &AppState| {
        let rows = holder(state, "children").table_rows(&content(state, "children"));
        let rows = 0..rows.len();
        rows.map(|n| text(state, At::Row("children", "TreeChild", n), "Chemin"))
            .collect::<Vec<_>>()
    };
    assert_eq!(children(editor), ["annuaire"]);
    click_box(editor, FORM, "Arbre");
    click_box(editor, FORM, "Arbre");
    assert_eq!(children(editor), ["annuaire"]);
    applied(&mut state);
    assert_eq!(labels(&state), before);
}

/// Scenario "Annuaire refait": the criterion of the increment.
#[test]
fn directory_made_again() {
    let (dir, mut state) = directory();
    let before = labels(&state);
    let count = person_fields(&state).len();
    let editor = design(&mut state);
    select(editor, NODE);
    for row in 0..3 {
        uncheck_all(editor, row);
    }
    apply(editor);
    assert_eq!(classes(editor), ["Racine", "Annuaire", "Personne"]);
    for (class, sections) in [
        ("Racine", &["Arbre"][..]),
        ("Annuaire", &["Icône", "Arbre"]),
        ("Personne", &["Libellé", "Icône", "Formulaire", "Table"]),
    ] {
        for section in sections {
            check(editor, class, section);
        }
    }
    apply(editor);
    assert_eq!(classes(editor), DIRECTORY_CLASSES);
    for (class, icon) in [(DIRECTORY, "annuaire"), (PERSON, "personne")] {
        select(editor, class);
        choose(editor, "Icône par défaut", &format!("Icône : {icon}"));
        apply(editor);
    }
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let mut state = AppState::open(&dir.path().join("annuaire/app.json"));
    state.prepare();
    assert!(state.app.is_some());
    assert_eq!(labels(&state), before);
    assert_eq!(headers(&state).len(), count);
    assert_eq!(shown_labels(&form(&state, PERSON_FORM)).len(), count);
}

/// Scenario "Case cochée": the persons go under an intermediate node, whose icon can be chosen.
#[test]
fn intermediate_node_of_the_persons() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, DIRECTORY);
    let child = || At::Row("children", "TreeChild", 0);
    let shown_fields = |state: &AppState| {
        let (_, row) = row(state, ("children", "TreeChild", 0));
        row.fields.len()
    };
    let before = shown_fields(editor);
    let intent = field(
        editor,
        child(),
        "Nœud intermédiaire",
        |form, cell| match cell {
            FormCell::Widget(cell) => form.toggle_intent(cell),
            other => panic!("{other:?}"),
        },
    );
    run(editor, intent);
    assert_eq!(shown_fields(editor), before + 1, "the icon");
    applied(&mut state);
    let texts = labels(&state);
    let node = tree_row(&state, "#Annuaire.personnes#");
    assert_eq!(node, 2, "{texts:?}");
    assert!(tree(&state).expandable(node));
    // The configuration changed: the node begins folded.
    assert_eq!(texts.len(), 3);
}
