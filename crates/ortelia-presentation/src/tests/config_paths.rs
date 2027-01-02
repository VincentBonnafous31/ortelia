//! Tests of the paths of the configuration (specifications `configuration-editor`,
//! `object-chooser`, `typed-comparisons` and `model-preview`): chosen in the dialogs, typed in
//! the conditions, and followed when a property is renamed, in the window of design of a copy
//! of the directory.

use std::fs;

use ortelia_model::value::Value;
use ortelia_service::test_apps::copy_directory;
use tempfile::TempDir;

use crate::chooser::tests::{apply_intent, click, model, row_at, rows, selected, store, toggle};
use crate::chooser::{ChooserIntent, PathChoosers};
use crate::form::{
    ContentCell, ContentLine, FieldValue, FormCell, FormIntent, FormRef, LinkTarget, RowLine, Slot,
};
use crate::format::Cell;
use crate::test_support::{
    cell_labelled, cells_of, click as click_person, folder, form, open_dir, shown_labels, table,
};
use crate::tests::content::run;
use crate::tests::design_config::{APPLICATION, PERSON, TABLE, show_element, show_presentation};
use crate::tests::model_editor::{
    FORM, choose, create_in, form_intent, metamodel_in_the_editor, problems, rename, select, shown,
    unfold,
};
use crate::{AppState, Intent};

/// A field of the form: of the object shown, or of the `n`-th row of the class `class` of the
/// content `content`.
#[derive(Clone, Copy)]
pub(crate) enum At<'t> {
    Shown,
    Row(&'t str, &'t str, usize),
}

/// The directory of a copy in design mode, its files changed by `edit` before (the folder).
pub(crate) fn directory_with(edit: impl FnOnce(&std::path::Path)) -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let app = copy_directory(dir.path());
    edit(app.parent().expect("folder"));
    let mut state = AppState::open(&app);
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "{:?}", state.open_errors());
    state.prepare();
    (dir, state)
}

/// A new application in design mode, in an empty folder.
pub(crate) fn new_application() -> (TempDir, AppState) {
    let dir = tempfile::tempdir().expect("temporary folder");
    let mut state = AppState::new_application(dir.path(), &["fr-FR".into()]);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    design(&mut state).prepare();
    (dir, state)
}

pub(crate) fn directory() -> (TempDir, AppState) {
    directory_with(|_| {})
}

/// Changes one text of the model of the directory.
pub(crate) fn model_edited(dir: &std::path::Path, from: &str, to: &str) {
    let path = dir.join("annuaire.model.json");
    let text = fs::read_to_string(&path).expect("read");
    assert_eq!(text.matches(from).count(), 1, "{from}");
    fs::write(path, text.replace(from, to)).expect("write");
}

/// The application of design.
pub(crate) fn design(state: &mut AppState) -> &mut AppState {
    &mut state.design.as_mut().expect("design mode").state
}

/// The main window follows what was applied in the window of design, as after any intent.
pub(crate) fn follow(state: &mut AppState) {
    state.dispatch(Intent::Design(Box::new(Intent::CloseDialog)));
    state.prepare();
}

/// Applies in the window of design: no problem, and the main window follows.
pub(crate) fn applied(state: &mut AppState) {
    apply(design(state));
    no_problem(design(state));
    follow(state);
    assert_eq!(state.preview_stale(), None);
}

/// The content of the reference `name`, with the form that shows it: that of the view, or of an
/// object that it contains.
fn content_in<'a>(state: &'a AppState, name: &str) -> (FormRef<'a>, &'a ContentCell) {
    (cells_of(form(state, FORM)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content)
                if model(state).reference(content.reference()).name() == name =>
            {
                Some((form, content))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no content {name}"))
}

pub(crate) fn content(state: &AppState, name: &str) -> ContentCell {
    content_in(state, name).1.clone()
}

/// The form that shows the content `name`.
pub(crate) fn holder<'a>(state: &'a AppState, name: &str) -> FormRef<'a> {
    content_in(state, name).0
}

/// The lines of the content `name`.
fn all_lines(state: &AppState, name: &str) -> Vec<ContentLine> {
    let (form, cell) = content_in(state, name);
    form.content_lines(cell).into_owned()
}

pub(crate) fn row(
    state: &AppState,
    (name, class, n): (&str, &str, usize),
) -> (ContentCell, RowLine) {
    let cell = content(state, name);
    let found = (all_lines(state, name).into_iter())
        .filter_map(|line| match line {
            ContentLine::Row(row) if model(state).class(row.class).name() == class => Some(row),
            _ => None,
        })
        .nth(n);
    (cell, found.unwrap_or_else(|| panic!("no row {class} {n}")))
}

/// Reads the field of label `label` at `at`, with the form of its object.
pub(crate) fn field<R>(
    state: &AppState,
    at: At<'_>,
    label: &str,
    f: impl Fn(&FormRef, &FormCell) -> R,
) -> R {
    match at {
        At::Shown => {
            let (form, cell) = cell_labelled(state, FORM, label);
            f(&form, cell)
        }
        At::Row(name, class, n) => {
            let form = holder(state, name);
            let (cell, row) = row(state, (name, class, n));
            let fields = &form.row_form(row.class).expect("a row form").fields;
            let field = fields.iter().find(|f| f.label == label);
            let cell_of_row = &field.unwrap_or_else(|| panic!("no field {label}")).cell;
            f(&form.row(&cell, &row), cell_of_row)
        }
    }
}

/// The intent of the button of a field, if it is active.
pub(crate) fn button(state: &AppState, at: At<'_>, label: &str) -> Option<Intent> {
    field(state, at, label, |form, cell| {
        let button = match cell {
            FormCell::Widget(widget) => form.chooser(widget),
            FormCell::Link(link) => form.link_chooser(link),
            _ => None,
        };
        let button = button.expect("a chooser button");
        button.enabled.then(|| form.chooser_intent(&button))
    })
}

/// Opens the dialog of a field.
pub(crate) fn open(state: &mut AppState, at: At<'_>, label: &str) {
    let intent = button(state, at, label).expect("an active button");
    run(state, intent);
    assert!(state.chooser().is_some(), "no dialog open");
}

/// Chooses the row `path` in the dialog open.
pub(crate) fn choose_row(state: &mut AppState, path: &[&str]) {
    click(state, path);
    assert!(state.chooser().expect("a dialog").can_choose(), "{path:?}");
    apply_intent(state, ChooserIntent::Choose);
    assert!(state.chooser().is_none());
}

pub(crate) fn text(state: &AppState, at: At<'_>, label: &str) -> String {
    field(state, at, label, |form, cell| match cell {
        FormCell::Widget(widget) => match form.value(widget) {
            FieldValue::Text(text) | FieldValue::Choice { text, .. } => text,
            other => panic!("{other:?}"),
        },
        FormCell::Link(link) => form.link_choice(link).text,
        other => panic!("{other:?}"),
    })
}

/// The entries of the list of a typed field; none for a text field.
pub(crate) fn entries(state: &AppState, at: At<'_>, label: &str) -> Vec<String> {
    field(state, at, label, |form, cell| match cell {
        FormCell::Widget(widget) => form.shown_field(widget).choices().to_vec(),
        other => panic!("{other:?}"),
    })
}

/// Gives the target of text `entry` to the list of a row.
pub(crate) fn link(state: &mut AppState, at: At<'_>, label: &str, entry: &str) {
    let intent = field(state, at, label, |form, cell| {
        let FormCell::Link(link) = cell else {
            panic!("{cell:?}")
        };
        let found = form
            .link_candidates(link)
            .into_iter()
            .find(|e| e.text == entry);
        let target = found.unwrap_or_else(|| panic!("no entry {entry}")).target;
        form.link_intent(link, target).expect("intent")
    });
    run(state, intent);
}

/// Chooses the entry `entry` in the list of the field `label` at `at`.
pub(crate) fn choose_entry(state: &mut AppState, at: At<'_>, label: &str, entry: &str) {
    let place = entries(state, at, label).iter().position(|e| e == entry);
    let place = place.unwrap_or_else(|| panic!("no entry {entry}"));
    let intent = field(state, at, label, |form, cell| match cell {
        FormCell::Widget(widget) => form.choose_intent(form.shown_field(widget), Some(place)),
        other => panic!("{other:?}"),
    });
    run(state, intent);
}

/// Types `text` in the field `label` at `at`, then leaves it.
pub(crate) fn type_at(state: &mut AppState, at: At<'_>, label: &str, text: &str) {
    let intents = field(state, at, label, |form, cell| match cell {
        FormCell::Widget(cell) => [
            form.type_intent(cell, text.to_owned()),
            form.commit_intent(cell),
        ],
        other => panic!("{other:?}"),
    });
    for intent in intents {
        run(state, intent);
    }
}

/// Adds an object of the class `class` by the `n`-th button `+` of a content.
pub(crate) fn add(state: &mut AppState, name: &str, n: usize, class: &str) {
    let class = model(state).class_id(class).expect("class");
    let (form, cell) = content_in(state, name);
    let line = (all_lines(state, name).into_iter())
        .filter_map(|line| match line {
            ContentLine::Add(add) => Some(add),
            _ => None,
        })
        .nth(n)
        .expect("a button that adds");
    let intent = form.add_intent(cell, &line, class);
    run(state, intent);
}

/// Gives the class `class` to the `n`-th empty single reference of a content.
pub(crate) fn fill(state: &mut AppState, name: &str, n: usize, class: &str) {
    let class = model(state).class_id(class).expect("class");
    let (form, cell) = content_in(state, name);
    let slot = (all_lines(state, name).into_iter())
        .filter_map(|line| match line {
            ContentLine::Empty {
                parent, reference, ..
            } => Some(Slot::Empty { parent, reference }),
            _ => None,
        })
        .nth(n)
        .expect("an empty reference");
    let intent = form.class_intent(cell, slot, Some(class));
    run(state, intent);
}

pub(crate) fn apply(state: &mut AppState) {
    form_intent(state, FormIntent::Apply);
}

/// The texts of the attribute `attr` of the objects of the class `class`, in the document order.
pub(crate) fn texts(state: &AppState, class: &str, attr: &str) -> Vec<String> {
    let store = store(state);
    let class = store.model().class_id(class).expect(class);
    let attr = store.model().class(class).attribute(attr).expect(attr);
    (store.descendants(store.root().expect("root")).into_iter())
        .filter(|&obj| store.model().is_subclass_of(store.class_of(obj), class))
        .filter_map(|obj| match store.get(obj, attr) {
            Value::Str(text) => Some(text.to_owned()),
            _ => None,
        })
        .collect()
}

pub(crate) fn no_problem(state: &AppState) {
    assert_eq!(problems(state), []);
}

// --- Chosen in the dialogs ---

/// Every path of the configuration has a chooser, but the key of an origin.
#[test]
fn every_path_has_a_chooser() {
    let (_dir, mut state) = directory();
    let context = &design(&mut state).app.as_ref().expect("app").context;
    let model = context.document().model();
    let choosers = PathChoosers::new(context.app(), model);
    let mut missing = Vec::new();
    for class in model.classes().iter().filter(|c| !c.is_abstract()) {
        for attribute in class.attributes() {
            let path = ["path", "other", "data", "target"].contains(&attribute.name())
                || (class.name() == "Create" && attribute.name() == "reference")
                || ["Series", "Gap"].contains(&class.name());
            if path && !(choosers.of(class.id()).iter()).any(|(a, _)| *a == attribute.id()) {
                missing.push(format!("{}.{}", class.name(), attribute.name()));
            }
        }
    }
    assert_eq!(missing, ["Origin.path"]);
}

/// Scenarios "Colonne d'une présentation" and "Colonne ajoutée sans saisie".
#[test]
fn column_added() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    add(editor, "columns", 0, "Column");
    let at = At::Row("columns", "Column", 8);
    open(editor, at, "Chemin");
    assert_eq!(rows(editor)[0], "Personne");
    assert_eq!(selected(editor), None);
    choose_row(editor, &["notes"]);
    assert_eq!(text(editor, at, "Chemin"), "notes");
    apply(editor);
    no_problem(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    let headers: Vec<&str> = table(&state).columns().iter().map(|c| c.header()).collect();
    assert_eq!((headers.len(), headers[8]), (9, "Notes"));
}

/// Scenarios "Colonne d'un conteneur sans JSON" and "Attribut du conteneur renommé": the class of
/// the rows has a column of the same name.
#[test]
fn column_of_a_container() {
    let (_dir, mut state) = directory_with(|dir| {
        let attributes =
            r#""name": "Annuaire", "attributes": [ { "name": "nom", "type": "String" } ],"#;
        model_edited(dir, r#""name": "Annuaire","#, attributes);
    });
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    add(editor, "columns", 0, "Column");
    let at = At::Row("columns", "Column", 8);
    link(editor, at, "Conteneur", "Classe : Annuaire");
    open(editor, at, "Chemin");
    assert_eq!(rows(editor), ["Annuaire", "  nom", "  personnes"]);
    choose_row(editor, &["nom"]);
    apply(editor);
    no_problem(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(table(&state).columns().len(), 9);

    let editor = design(&mut state);
    unfold(editor, "Classe : Annuaire");
    rename(editor, "Attribut nom : String", "Feature", "titre");
    let paths = texts(editor, "Column", "path");
    assert!(paths.contains(&"nom".to_owned()), "{paths:?}");
    assert_eq!(paths.iter().filter(|path| *path == "titre").count(), 1);
    no_problem(editor);
}

/// Scenario "Chemin saisi".
#[test]
fn path_typed() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    add(editor, "columns", 0, "Column");
    let (_, row) = row(editor, ("columns", "Column", 8));
    crate::tests::content::type_in_row(editor, &row, "Chemin", "notes");
    apply(editor);
    assert_eq!(
        texts(editor, "Column", "path").last().expect("column"),
        "notes"
    );
    no_problem(editor);
}

/// Scenario "Présentation sans classe".
#[test]
fn presentation_without_class() {
    let (_dir, mut state) = directory_with(|dir| {
        crate::tests::label_editor::edit_json(&dir.join("app.json"), |app| {
            app["presentationSets"] = serde_json::json!([ { "name": "compact", "presentations": [
                { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] },
                  "form": { "elements": [ { "_type_": "Field", "path": "nom" } ] } } ] } ]);
        });
    });
    let editor = design(&mut state);
    // Only a class deleted leaves a presentation without any, that of a set.
    crate::tests::model_editor::ask_deletion(editor, "Classe : Personne");
    crate::tests::links::confirm(editor, crate::LinkFate::Clear);
    select(editor, "Présentation");
    crate::test_support::show_tab(editor, FORM, crate::tests::design_config::FORM_TAB);
    let fill = crate::tests::design_config::element_buttons(editor).fill;
    assert_eq!(fill.expect("the button").1, None);
    crate::test_support::show_tab(editor, FORM, TABLE);
    assert_eq!(
        button(editor, At::Row("columns", "Column", 0), "Chemin"),
        None
    );
}

/// Empties the reference of a list.
fn empty_link(state: &mut AppState, at: At<'_>, label: &str) {
    let intent = field(state, at, label, |form, cell| match cell {
        FormCell::Link(link) => form.link_intent(link, LinkTarget::Empty).expect("intent"),
        other => panic!("{other:?}"),
    });
    run(state, intent);
}

pub(crate) fn select_view(state: &mut AppState, view: &str) {
    unfold(state, "Split : general");
    if view != "arbre" {
        unfold(state, "Split : principal");
    }
    select(state, &format!("Vue : {view}"));
}

/// Scenario "Classe d'une vue formulaire": shown only while it is declared; emptied, it goes away.
#[test]
fn class_of_a_form_view() {
    let (_dir, mut state) = directory_with(|_| {});
    let editor = design(&mut state);
    select_view(editor, "proprietes");
    let shown = |state: &AppState| shown_labels(&form(state, FORM)).contains(&"Classe".to_owned());
    assert!(shown(editor));
    empty_link(editor, At::Shown, "Classe");
    assert!(!shown(editor));
    apply(editor);
    assert!(!shown(editor));
    assert!(problems(editor).is_empty(), "{:?}", problems(editor));
}

/// Scenarios "Données d'une table", in both specifications.
#[test]
fn data_of_a_table() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select_view(editor, "personnes");
    let at = At::Shown;
    open(editor, at, "Données");
    assert_eq!(rows(editor), ["Racine", "  annuaire", "    personnes"]);
    assert_eq!(
        selected(editor),
        Some(vec!["annuaire".into(), "personnes".into()])
    );
    let selectable = |path: &[&str]| {
        let dialog = editor.chooser().expect("a dialog");
        dialog.selectable(row_at(editor, path))
    };
    assert!(selectable(&["annuaire", "personnes"]));
    assert!(!selectable(&["annuaire"]) && !selectable(&[]));
    choose_row(editor, &["annuaire", "personnes"]);
    assert_eq!(text(editor, at, "Données"), "/annuaire/personnes");
}

/// Scenario "Données à travers une liste": a creator, whose objects go in one list, crosses none.
#[test]
fn data_across_a_list() {
    let (_dir, mut state) = directory_with(|dir| {
        let class = r#""name": "Adresse" }, { "name": "Annuaire","#;
        model_edited(dir, r#""name": "Annuaire","#, class);
        let list = r#""name": "Personne", "references": [
            { "name": "adresses", "type": "Adresse", "upperBound": -1 } ],"#;
        model_edited(dir, r#""name": "Personne","#, list);
    });
    let editor = design(&mut state);
    select_view(editor, "personnes");
    open(editor, At::Shown, "Données");
    toggle(editor, &["annuaire", "personnes"]);
    let path = ["annuaire", "personnes", "adresses"];
    let list = row_at(editor, &path);
    assert!(editor.chooser().expect("a dialog").selectable(list));
    choose_row(editor, &path);
    assert_eq!(
        text(editor, At::Shown, "Données"),
        "/annuaire/personnes/adresses"
    );
}

/// Scenario "Données d'une table sans classe de départ": from the root, then, once a class of the
/// object received is chosen, without applying, from this class.
#[test]
fn data_of_the_object_received() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select_view(editor, "personnes");
    let at = At::Shown;
    open(editor, at, "Données");
    assert_eq!(rows(editor)[0], "Racine");
    apply_intent(editor, ChooserIntent::Cancel);
    choose(editor, "Classe de l'objet reçu", "Classe : Annuaire");
    open(editor, at, "Données");
    assert_eq!(rows(editor), ["Annuaire", "  personnes"]);
    choose_row(editor, &["personnes"]);
    assert_eq!(text(editor, at, "Données"), "/personnes");
}

/// Scenario "Racine choisie": the root row, then a single reference.
#[test]
fn data_of_a_tree() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select_view(editor, "arbre");
    let at = At::Shown;
    open(editor, at, "Données");
    assert_eq!(selected(editor), Some(Vec::new()));
    toggle(editor, &["annuaire"]);
    let list = row_at(editor, &["annuaire", "personnes"]);
    assert!(!editor.chooser().expect("a dialog").selectable(list));
    choose_row(editor, &["annuaire"]);
    assert_eq!(text(editor, at, "Données"), "/annuaire");
    open(editor, at, "Données");
    assert_eq!(selected(editor), Some(vec!["annuaire".into()]));
    choose_row(editor, &[]);
    assert_eq!(text(editor, at, "Données"), "/");
}

/// Scenario "Application sans classe racine".
#[test]
fn without_root() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, APPLICATION);
    empty_link(editor, At::Row("model", "ModelSection", 0), "Racine");
    apply(editor);
    select_view(editor, "personnes");
    assert_eq!(button(editor, At::Shown, "Données"), None);
}

/// Scenario "Classe choisie sans appliquer".
#[test]
fn owner_chosen_without_applying() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    select(editor, "Actions");
    add(editor, "items", 0, "Create");
    assert_eq!(button(editor, At::Shown, "Référence"), None);
    choose(editor, "Classe du contenant", "Classe : Annuaire");
    open(editor, At::Shown, "Référence");
    assert_eq!(rows(editor), ["Annuaire", "  personnes"]);
    choose_row(editor, &["personnes"]);
    assert_eq!(text(editor, At::Shown, "Référence"), "personnes");
}

// --- Conditions ---

/// Scenarios "Condition d'un champ de la configuration" and "Condition `visible` construite
/// sans saisir de chemin".
#[test]
fn visible_condition() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_element(editor, PERSON, "Champ : notes");
    fill(editor, "visible", 0, "Compare");
    let at = At::Row("visible", "Compare", 0);
    open(editor, at, "Chemin");
    assert_eq!(rows(editor)[0], "Personne");
    choose_row(editor, &["situation"]);
    let literals = entries(editor, at, "Valeur");
    assert!(literals.contains(&"MARIE".to_owned()), "{literals:?}");
    assert_eq!(
        entries(editor, at, "Opérateur").last().expect("operator"),
        "parmi…"
    );
    open(editor, at, "Chemin");
    choose_row(editor, &["contact_autorise"]);
    assert_eq!(entries(editor, at, "Valeur"), ["vrai", "faux"]);
    choose_entry(editor, at, "Valeur", "vrai");
    apply(editor);
    no_problem(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    for (person, visible) in [("Dupont", true), ("Martin", false)] {
        click_person(&mut state, "personnes", person);
        state.prepare();
        let labels = shown_labels(&form(&state, "proprietes"));
        assert_eq!(labels.contains(&"Notes".to_owned()), visible, "{person}");
    }
}

/// Scenarios "Conteneur le plus proche" and "Deux classes dans un même formulaire": all in the
/// draft of the content, nothing applied.
#[test]
fn two_selectable_classes() {
    let (_dir, mut state) = directory_with(|dir| {
        model_edited(
            dir,
            r#""name": "Annuaire","#,
            r#""name": "Annuaire", "attributes": [ { "name": "ouvert", "type": "Boolean" } ],"#,
        );
    });
    let editor = design(&mut state);
    create_in(editor, APPLICATION, "nouveau-selecteur");
    for (n, (class, path)) in [("Personne", "situation"), ("Annuaire", "ouvert")]
        .into_iter()
        .enumerate()
    {
        add(editor, "selectable", 0, "Selectable");
        let class_text = format!("Classe : {class}");
        link(
            editor,
            At::Row("selectable", "Selectable", n),
            "Classe",
            &class_text,
        );
        fill(editor, "selectable", 0, "Compare");
        let at = At::Row("selectable", "Compare", n);
        open(editor, at, "Chemin");
        assert_eq!(rows(editor)[0], class);
        choose_row(editor, &[path]);
    }
    let values = |n| entries(editor, At::Row("selectable", "Compare", n), "Valeur");
    assert!(values(0).contains(&"MARIE".to_owned()), "{:?}", values(0));
    assert_eq!(values(1), ["vrai", "faux"]);
}

// --- Renamed ---

/// Scenario "Attribut cité par une colonne", up to the main window and to the files.
#[test]
fn attribute_renamed() {
    let (dir, mut state) = directory();
    let editor = design(&mut state);
    let before = store(editor)
        .descendants(store(editor).root().expect("root"))
        .len();
    unfold(editor, "Classe : Personne");
    rename(editor, "Attribut prenom : String", "Feature", "prenoms");
    for class in ["Column", "SortCriterion", "Field"] {
        let paths = texts(editor, class, "path");
        assert!(paths.contains(&"prenoms".to_owned()), "{class}: {paths:?}");
        assert!(!paths.contains(&"prenom".to_owned()), "{class}: {paths:?}");
    }
    no_problem(editor);
    assert_eq!(
        store(editor)
            .descendants(store(editor).root().expect("root"))
            .len(),
        before
    );
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(table(&state).cell(0, 1).value, Cell::Text("Camille".into()));

    // Scenario "Modèle et configuration enregistrés".
    for intent in [Intent::Save, Intent::SaveModelAndData] {
        state.dispatch(Intent::Design(Box::new(intent)));
    }
    assert!(state.design().expect("design").dialog().is_none());
    assert!(!state.is_modified());
    let mut state = AppState::open(&dir.path().join("annuaire/app.json"));
    state.prepare();
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert_eq!(table(&state).cell(0, 1).value, Cell::Text("Camille".into()));
}

/// Scenario "Renommage défait" (`model-preview`).
#[test]
fn renaming_undone() {
    let (_dir, mut state) = directory();
    unfold(design(&mut state), "Classe : Personne");
    for (label, name) in [
        ("Attribut prenom : String", "prenoms"),
        ("Attribut prenoms : String", "prenom"),
    ] {
        rename(design(&mut state), label, "Feature", name);
        follow(&mut state);
        assert_eq!(state.preview_stale(), None);
        assert_eq!(table(&state).cell(0, 1).value, Cell::Text("Camille".into()));
    }
}

/// Scenario "Référence citée par des données".
#[test]
fn reference_renamed() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    unfold(editor, "Classe : Annuaire");
    rename(
        editor,
        "Référence personnes : Personne",
        "Feature",
        "membres",
    );
    assert_eq!(texts(editor, "Source", "target"), ["/annuaire/membres"]);
    assert_eq!(texts(editor, "Table", "data"), ["/annuaire/membres"]);
    assert_eq!(texts(editor, "Tree", "data"), ["/"]);
    assert_eq!(texts(editor, "Create", "reference"), ["membres"]);
    no_problem(editor);
    follow(&mut state);
    assert_eq!(state.preview_stale(), None);
    assert_eq!(table(&state).row_count(), 10);
}

/// Scenarios "Homonyme d'une autre classe" and "Attribut hérité".
#[test]
fn same_name_and_inherited_name() {
    let (_dir, mut state) = directory_with(|dir| {
        model_edited(
            dir,
            r#""name": "Annuaire","#,
            r#""name": "Annuaire", "attributes": [ { "name": "taille", "type": "Int" } ],"#,
        );
        model_edited(
            dir,
            r#""name": "Personne","#,
            r#""name": "Base", "attributes": [ { "name": "surnom", "type": "String" } ] },
        { "name": "Personne", "superClass": "Base","#,
        );
        let app = dir.join("app.json");
        let text = fs::read_to_string(&app).expect("read");
        let column = r#"{ "path": "situation" },"#;
        assert_eq!(text.matches(column).count(), 1);
        let columns = format!(r#"{column} {{ "path": "surnom" }},"#);
        fs::write(&app, text.replace(column, &columns)).expect("write");
    });
    let editor = design(&mut state);
    let before = texts(editor, "Column", "path");
    unfold(editor, "Classe : Annuaire");
    rename(editor, "Attribut taille : Int", "Feature", "nombre");
    assert_eq!(texts(editor, "Column", "path"), before);
    unfold(editor, "Classe : Base");
    rename(editor, "Attribut surnom : String", "Feature", "pseudo");
    let expected: Vec<String> = (before.iter())
        .map(|path| path.replace("surnom", "pseudo"))
        .collect();
    assert_ne!(expected, before);
    assert_eq!(texts(editor, "Column", "path"), expected);
    no_problem(editor);
}

/// Scenario "Chemin déjà faux", and a name that no path can write.
#[test]
fn paths_not_followed() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    let (_, row) = row(editor, ("columns", "Column", 2));
    crate::tests::content::type_in_row(editor, &row, "Chemin", "inconnu");
    apply(editor);
    unfold(editor, "Classe : Personne");
    rename(editor, "Attribut taille : Float", "Feature", "stature");
    let paths = texts(editor, "Column", "path");
    assert_eq!((&paths[2][..], &paths[4][..]), ("inconnu", "stature"));
    rename(editor, "Attribut stature : Float", "Feature", "a.b");
    assert_eq!(texts(editor, "Column", "path"), paths);
}

/// Scenario "Segment du milieu", in the constraints of a model.
#[test]
fn middle_of_a_path_renamed() {
    let (_dir, mut state) = metamodel_in_the_editor();
    let count = |state: &AppState, path: &str| {
        let paths = texts(state, "Compare", "path").into_iter();
        paths
            .chain(texts(state, "In", "path"))
            .filter(|p| p == path)
            .count()
    };
    let before = count(&state, "baseType.name");
    assert!(before > 0);
    unfold(&mut state, "Classe : DataType");
    rename(
        &mut state,
        "Référence baseType : BaseType",
        "Feature",
        "base",
    );
    assert_eq!(count(&state, "baseType.name"), 0);
    assert_eq!(count(&state, "base.name"), before);
    no_problem(&state);
}

/// Scenario "Nom déjà pris": neither the duplicate nor its correction moves a path to another
/// attribute.
#[test]
fn name_already_taken() {
    for (label, name) in [
        ("Attribut prenom : String", "nom"),
        ("Attribut nom : String", "prenom"),
    ] {
        let (_dir, mut state) = directory();
        let editor = design(&mut state);
        let before = texts(editor, "Column", "path");
        unfold(editor, "Classe : Personne");
        rename(editor, label, "Feature", name);
        let renamed = shown(editor);
        assert_eq!(texts(editor, "Column", "path"), before, "{name}");
        // The object renamed stays shown: its name is corrected.
        let attr = crate::tests::model_editor::attr(editor, "Feature", "name");
        crate::tests::model_editor::type_and_leave(editor, attr, "autre");
        apply(editor);
        assert_eq!(shown(editor), renamed);
        assert_eq!(texts(editor, "Column", "path"), before, "{name}");
    }
}

/// An application whose items hold rules, each with the path of an item, chosen by a chooser of
/// answer `result` that the set `set` describes (the default set if empty).
fn items(set: &str, result: &str, data: &str) -> (TempDir, AppState) {
    let model = r#"{ "formatVersion": "0.13", "packages": [ { "name": "p", "classes": [
        { "name": "Box", "references": [ { "name": "items", "type": "Item", "upperBound": -1 } ] },
        { "name": "Item",
          "attributes": [ { "name": "name", "type": "String", "identifier": true } ],
          "references": [ { "name": "rules", "type": "Rule", "upperBound": -1 } ] },
        { "name": "Rule", "attributes": [ { "name": "path", "type": "String" },
            { "name": "note", "type": "String" } ] } ] } ] }"#;
    let rule = r#"{ "class": "Rule", "features": [ { "path": "path", "chooser": "item" } ] }"#;
    let (default, sets, view) = if set.is_empty() {
        (format!(", {rule}"), String::new(), String::new())
    } else {
        (
            String::new(),
            format!(
                r#""presentationSets": [ {{ "name": "{set}", "presentations": [ {rule} ] }} ],"#
            ),
            format!(r#""presentations": "{set}","#),
        )
    };
    let app = r#"{ "formatVersion": "0.73", "id": "m", "name": "M", "icons": {}, "styles": {}, "actions": {}, "labels": { "languages": [{ "code": "fr" }] },
        "model": { "file": "m.model.json", "root": "Box" },
        "sources": [ { "_type_": "File", "id": "s", "format": "json", "file": "s.json",
            "target": "/items" } ],
        "channels": [ { "id": "c" } ],
        "presentations": { "items": [
            { "class": "Item", "form": { "elements": [ { "_type_": "Field", "path": "name" },
                { "_type_": "Field", "path": "rules" } ] } }DEFAULT ] },
        SETS
        "choosers": [ { "_type_": "TreeChooser", "id": "item", "source": "/", "selectable": [ { "class": "Item" } ],
            "result": "RESULT" } ],
        "window": { "content": { "_type_": "Split", "id": "s", "direction": "horizontal",
            "children": [
            { "_type_": "View", "id": "items", "widget": { "_type_": "Table", "data": "/items",
                "send": "c" } },
            { "_type_": "View", "id": "proprietes",
              "widget": { "_type_": "Form", VIEW "receive": [ "c" ] } } ] } } }"#;
    let app = (app.replace("DEFAULT", &default).replace("SETS", &sets))
        .replace("RESULT", result)
        .replace("VIEW", &view);
    let dir = folder(&[
        ("app.json", &app),
        ("m.model.json", model),
        ("s.json", data),
    ]);
    let mut state = open_dir(&dir);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    (dir, state)
}

/// Shows the item `name`, and gives it the name `new`, without applying.
fn show_and_rename(state: &mut AppState, name: &str, new: &str) {
    click_person(state, "items", name);
    state.prepare();
    let attr = crate::tests::model_editor::attr(state, "Item", "name");
    crate::tests::model_editor::type_and_leave(state, attr, new);
}

const ITEMS: &str = r#"[ { "name": "a", "rules": [ { "path": "a" }, { "path": "b" } ] },
    { "name": "b", "rules": [ { "path": "a" } ] } ]"#;

/// Scenario "Chemin changé dans le même Appliquer": the paths of a content changed follow, one
/// chosen just before included, and the content keeps its other changes.
#[test]
fn path_in_a_content_changed() {
    let (_dir, mut state) = items("", "Path", ITEMS);
    show_and_rename(&mut state, "a", "c");
    let (_, second) = row(&state, ("rules", "Rule", 1));
    crate::tests::content::type_in_row(&mut state, &second, "#Rule.note#", "x");
    let at = At::Row("rules", "Rule", 1);
    open(&mut state, at, "#Rule.path#");
    choose_row(&mut state, &["a"]);
    assert_eq!(text(&state, at, "#Rule.path#"), "a", "not renamed yet");
    apply(&mut state);
    assert_eq!(texts(&state, "Rule", "path"), ["c", "c", "c"]);
    assert_eq!(texts(&state, "Rule", "note"), ["x"]);
}

/// The chooser of a path described by a named set only: the path follows too.
#[test]
fn path_of_a_named_set() {
    let (_dir, mut state) = items("compact", "Path", ITEMS);
    show_and_rename(&mut state, "a", "c");
    apply(&mut state);
    assert_eq!(texts(&state, "Rule", "path"), ["c", "b", "c"]);
}

/// Scenario "Identifiant avec le séparateur": a row that a path of data cannot write.
#[test]
fn identifier_with_the_separator() {
    let data = r#"[ { "name": "kg/m", "rules": [ {} ] }, { "name": "b" } ]"#;
    let (_dir, mut state) = items("", "DataPath", data);
    click_person(&mut state, "items", "b");
    click_person(&mut state, "items", "kg/m");
    state.prepare();
    open(&mut state, At::Row("rules", "Rule", 0), "#Rule.path#");
    let dialog = state.chooser().expect("a dialog");
    assert!(!dialog.selectable(row_at(&state, &["kg/m"])));
    assert!(dialog.selectable(row_at(&state, &["b"])));
}
