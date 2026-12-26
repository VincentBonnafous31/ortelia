//! Tests of the form of a presentation in the window of design (specification
//! `presentation-editor`, and the nodes of a form of `configuration-editor`): its tabs, the boxes
//! of its sections, and what the main window shows once applied, on a copy of the directory.

use std::fs;

use ortelia_model::validation::{Problem, Severity};
use serde_json::json;
use tempfile::TempDir;

use crate::config_paths_tests::{
    At, add, apply, choose_row, content, design, directory, directory_with, field, follow, holder,
    no_problem, open, text,
};
use crate::content_tests::run;
use crate::creator_tests::create_text;
use crate::design_config_tests::{
    APPLICATION, BEHAVIOR, FORM_TAB, LABEL_ICON_TREE, PERSON, TABLE, add_element, drop_element,
    element_buttons, elements, press_element, select_element, show_element, show_presentation,
};
use crate::form::{FormCell, FormIntent, TableDetail};
use crate::label_editor_tests::edit_json;
use crate::model_editor_tests::{
    FORM, choose, create_in, form_intent, menu, problems, select, unfold,
};
use crate::test_support::{
    cells_of, click as click_person, click_box, form, presentation_of, show_tab, shown_labels,
    table,
};
use crate::tree::tests::{labels, row as tree_row, select_row, tree};
use crate::{AppState, Intent, TreeButtons};

const ROOT: &str = "Présentation : Racine";
const DIRECTORY: &str = "Présentation : Annuaire";
/// The view of the main window that shows a person.
const PERSON_FORM: &str = "proprietes";

/// What the form of the window of design shows.
fn shown(state: &AppState) -> Vec<String> {
    shown_labels(&form(state, FORM))
}

/// The headers of the table of the main window.
fn headers(state: &AppState) -> Vec<String> {
    let columns = table(state).columns().iter();
    columns.map(|column| column.header().to_owned()).collect()
}

/// The headers of the table of the content `name`.
fn columns_of(state: &AppState, name: &str) -> Vec<String> {
    let columns = holder(state, name).content_columns(&content(state, name));
    let columns = columns.expect("a table").iter();
    columns.map(|column| column.label.clone()).collect()
}

/// Applies in the window of design: no problem, and the main window follows.
fn applied(state: &mut AppState) {
    apply(design(state));
    no_problem(design(state));
    follow(state);
    assert_eq!(state.preview_stale(), None);
}

/// The messages that frame the box of label `label`.
fn framed(state: &AppState, label: &str) -> Vec<String> {
    let shown = form(state, FORM);
    let problems = shown.problem_set();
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
    assert_eq!(text(editor, At::Shown, "Classe"), "Classe : Personne");
    // The class is chosen in the list, or in the dialog of the classes.
    open(editor, At::Shown, "Classe");
    choose_row(editor, &["[Model]", "annuaire", "Annuaire"]);
    assert_eq!(text(editor, At::Shown, "Classe"), "Classe : Annuaire");
    form_intent(editor, FormIntent::Cancel);
    assert_eq!(
        shown(editor),
        [
            "Classe",
            "|Libellé / Icône / Arbre*|Formulaire|Table|Comportement des champs|",
            "[x] Libellé",
            "Chemin",
            "Texte",
            "[x] Icône",
            "Attribut de l'image",
            "Icône par défaut",
            "Règles",
            "Décorations",
            "[ ] Arbre",
        ]
    );
    show_tab(editor, FORM, TABLE);
    assert_eq!(
        shown(editor),
        [
            "Classe",
            "|Libellé / Icône / Arbre|Formulaire|Table*|Comportement des champs|",
            "[x] Table",
        ]
    );
    assert_eq!(
        columns_of(editor, "columns").first().map(String::as_str),
        Some("Chemin")
    );
    assert_eq!(content(editor, "sort").label(), Some("Tri"));
}

/// Scenario "Présentation d'un jeu".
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
    if !tree(editor).expanded(tree_row(editor, &set)) {
        unfold(editor, &set);
    }
    let node = tree_row(editor, &set) + 1;
    assert_eq!(labels(editor)[node], PERSON);
    select_row(editor, node);
    let tabs = "|Libellé / Icône / Arbre*|Formulaire|Table|Comportement des champs|";
    assert_eq!(
        shown(editor),
        ["Classe", tabs, "[ ] Libellé", "[ ] Icône", "[ ] Arbre"]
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
        shown(editor)[1],
        "|Label / Icon / Tree*|Form|Table|Field behavior|"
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
    assert_eq!(shown(editor)[2..], ["[ ] Table"]);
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

/// Scenario "Case décochée par erreur".
#[test]
fn table_unchecked_by_mistake() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    let paths = |state: &AppState| -> Vec<String> {
        let rows = holder(state, "columns").table_rows(&content(state, "columns"));
        let rows = 0..rows.len();
        rows.map(|n| text(state, At::Row("columns", "Column", n), "Chemin"))
            .collect()
    };
    let before = paths(editor);
    assert_eq!(before.len(), 8);
    click_box(editor, FORM, "Table");
    form_intent(editor, FormIntent::Cancel);
    assert_eq!(shown(editor)[2..], ["[x] Table"]);
    assert_eq!(paths(editor), before);
}

/// Scenario "Arbre rendu au modèle".
#[test]
fn tree_deduced_again() {
    let (_dir, mut state) = directory();
    let before = labels(&state);
    let editor = design(&mut state);
    select(editor, ROOT);
    let boxes = |state: &AppState| shown(state)[2..].to_vec();
    assert_eq!(
        boxes(editor),
        ["[ ] Libellé", "[ ] Icône", "[x] Arbre", "Enfants"]
    );
    click_box(editor, FORM, "Arbre");
    applied(&mut state);
    let editor = design(&mut state);
    assert_eq!(boxes(editor), ["[ ] Libellé", "[ ] Icône", "[ ] Arbre"]);
    assert_eq!(labels(&state), before);
}

/// Scenario "Section encore vide"; so is a table without column, whose list has no frame.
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
    apply(editor);
    assert_eq!(framed(editor, "Table").len(), 1);
}

/// Scenario "Présentation refaite": applied once only.
#[test]
fn presentation_made_again() {
    let (_dir, mut state) = directory_with(|dir| {
        edit_json(&dir.join("app.json"), |app| {
            let presentations = app["presentations"].as_array_mut().expect("list");
            presentations.retain(|p| p["class"] != "Personne");
        });
    });
    let editor = design(&mut state);
    create_in(editor, APPLICATION, "nouvelle-presentation");
    choose(editor, "Classe", "Classe : Personne");
    click_box(editor, FORM, "Libellé");
    open(editor, At::Shown, "Chemin");
    choose_row(editor, &["nom"]);
    show_tab(editor, FORM, TABLE);
    click_box(editor, FORM, "Table");
    add(editor, "columns", 0, "Column");
    open(editor, At::Row("columns", "Column", 0), "Chemin");
    choose_row(editor, &["prenom"]);
    assert!(!labels(editor).contains(&PERSON.to_owned()));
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
        ["Chemin", "Modifiable", "Sélecteur", "Créateur"]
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
    // The row added is selected: its detail shows the texts of its values.
    let shown = holder(editor, "features");
    let detail = shown.table_detail(&content(editor, "features"));
    let Some(TableDetail::Contents(contents)) = detail else {
        panic!("{detail:?}")
    };
    let labels: Vec<&str> = contents.iter().map(|content| content.label).collect();
    assert_eq!(labels, ["Valeurs"]);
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
    let tabs = "|Libellé / Icône / Arbre|Formulaire|Table*|Comportement des champs|";
    assert_eq!(shown(editor), ["Classe", tabs, "[ ] Table"]);
    show_tab(editor, FORM, LABEL_ICON_TREE);
    select(editor, PERSON);
    assert_eq!(shown(editor)[2], "[x] Libellé");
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
    assert_eq!(elements(editor), Vec::<String>::new());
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

/// Scenario "Références contenantes laissées à l'arbre"; and without class, no button either.
#[test]
fn contents_are_not_missing_fields() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    let active = |state: &AppState| element_buttons(state).fill.expect("the button").1.is_some();
    show_presentation(editor, DIRECTORY, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    assert!(!active(editor));
    form_intent(editor, FormIntent::Cancel);
    create_in(editor, APPLICATION, "nouvelle-presentation");
    show_tab(editor, FORM, FORM_TAB);
    click_box(editor, FORM, "Formulaire");
    assert!(!active(editor));
    // Chosen without applying.
    choose(editor, "Classe", "Classe : Personne");
    assert!(active(editor));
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
    let button = element_buttons(editor).fill.expect("the button").1;
    run(editor, button.expect("missing fields"));
    assert_eq!(elements(editor)[..2], ["Champ : code", "Champ : nom"]);
}

/// Scenarios "Section créée" and "Section déjà déclarée" (`configuration-editor`): a presentation
/// has nothing to create under its node.
#[test]
fn nothing_to_create_under_a_presentation() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    for presentation in [ROOT, PERSON] {
        let entries: Vec<String> = menu(editor, presentation);
        let entries: Vec<&str> = entries.iter().map(|entry| entry.trim()).collect();
        assert_eq!(entries, ["Supprimer"], "{presentation}");
    }
}
