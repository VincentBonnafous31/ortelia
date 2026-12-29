//! Tests of the creation dialog (specifications `object-creator`, `form-view`, `ui-texts` and
//! `configuration-editor`), with the creator of texts of the application of design, in the
//! window of design of a copy of the directory.

use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;
use serde_json::json;
use tempfile::TempDir;

use crate::chooser::ChooserIntent;
use crate::chooser::tests::{apply_intent, rows, store};
use crate::form::{FieldValue, FormCell, FormIntent, FormRef};
use crate::test_support::{directory_edited, form, open_dir, presentation_of, widget_of};
use crate::tests::config_paths::{
    At, add, apply, button as chooser_button, choose_row, design, directory, directory_with, field,
    follow, model_edited, open as open_chooser, text,
};
use crate::tests::content::{revision, run};
use crate::tests::design_config::{APPLICATION, show_presentation};
use crate::tests::label_editor::{row_with, type_code, type_label};
use crate::tests::model_editor::{
    FORM, create_in, form_intent, open_editor, problems, select, shown, type_and_leave, unfold,
};
use crate::tree::TreeIntent;
use crate::tree::tests::{labels, row as tree_row, tree};
use crate::{AppState, CreatorIntent, Intent, object_at_path};

const ACTION: &str = "Action : ajouter-personne";
const LABEL: &str = "Libellé";
const MESSAGE: &str = "Message";

// --- Helpers ---

/// The window of design of a copy of the directory.
fn editor() -> (TempDir, AppState) {
    let (dir, mut state) = directory();
    let editor = state.design.take().expect("design mode").state;
    (dir, editor)
}

/// The same, the action `ajouter-personne` selected.
fn action() -> (TempDir, AppState) {
    let (dir, mut state) = editor();
    select(&mut state, ACTION);
    (dir, state)
}

/// The button of creation of a field: whether it is active, its name, its intent.
fn button(state: &AppState, at: At<'_>, label: &str) -> Option<(bool, String, Intent)> {
    field(state, at, label, |form, cell| {
        let button = match cell {
            FormCell::Widget(widget) => form.creator(widget),
            FormCell::Link(link) => form.link_creator(link),
            _ => None,
        }?;
        let intent = form.creator_intent(&button);
        Some((button.enabled, button.name.to_owned(), intent))
    })
}

fn enabled(state: &AppState, at: At<'_>, label: &str) -> bool {
    button(state, at, label).expect("a button of creation").0
}

pub(crate) fn open(state: &mut AppState, at: At<'_>, label: &str) {
    let (enabled, _, intent) = button(state, at, label).expect("a button of creation");
    assert!(enabled);
    run(state, intent);
    assert!(state.creator().is_some(), "no dialog open");
}

/// The labels and the texts of the fields of the dialog.
fn fields(state: &AppState) -> Vec<(String, String)> {
    let dialog = state.creator().expect("a dialog");
    (dialog.fields().iter())
        .map(|field| {
            let FormCell::Widget(widget) = field.cell.cell else {
                panic!("{:?}", field.cell.cell)
            };
            let FieldValue::Text(text) = field.cell.form.value(widget) else {
                panic!("not a text")
            };
            (field.label.to_owned(), text)
        })
        .collect()
}

fn names(state: &AppState) -> Vec<String> {
    fields(state).into_iter().map(|(label, _)| label).collect()
}

/// The intent made by `make` for the field `label` of the dialog.
fn intent_of(
    state: &AppState,
    label: &str,
    make: impl Fn(&FormRef<'_>, &crate::form::FieldCell) -> Intent,
) -> Intent {
    let dialog = state.creator().expect("a dialog");
    let fields = dialog.fields();
    let field = fields.iter().find(|f| f.label == label);
    let field = field.unwrap_or_else(|| panic!("no field {label}"));
    let FormCell::Widget(widget) = field.cell.cell else {
        panic!("{:?}", field.cell.cell)
    };
    make(&field.cell.form, widget)
}

/// Types `text` in a field of the dialog, without leaving it.
pub(crate) fn type_only(state: &mut AppState, label: &str, text: &str) {
    let intent = intent_of(state, label, |form, field| {
        form.type_intent(field, text.to_owned())
    });
    run(state, intent);
}

/// The messages of the problems shown on a field of the dialog.
fn messages(state: &AppState, label: &str) -> Vec<String> {
    let dialog = state.creator().expect("a dialog");
    let fields = dialog.fields();
    let field = (fields.iter().find(|f| f.label == label)).expect("a field");
    let FormCell::Widget(widget) = field.cell.cell else {
        panic!("{:?}", field.cell.cell)
    };
    (field.problems(&dialog.problems()).field(widget)).map_or(Vec::new(), |problems| problems.lines)
}

fn can_create(state: &AppState) -> bool {
    state.creator().expect("a dialog").can_create()
}

pub(crate) fn create(state: &mut AppState) {
    assert!(can_create(state));
    run(state, Intent::Creator(CreatorIntent::Create));
    assert!(state.creator().is_none());
}

/// Creates the text `key`, with a French text, from the field `label` at `at`.
pub(crate) fn create_text(state: &mut AppState, at: At<'_>, label: &str, key: &str) {
    open(state, at, label);
    type_only(state, "Clé", key);
    type_only(state, "fr", "Essai");
    create(state);
}

/// The objects of the labels of the configuration.
fn items(store: &Store) -> Vec<ObjectId> {
    let model = store.model();
    let reference = |class: &str, name: &str| {
        let class = model.class(model.class_id(class).expect(class));
        class.reference(name).expect(name)
    };
    let path = [
        reference("Workspace", "application"),
        reference("Application", "labels"),
    ];
    let holder = object_at_path(store, &path).expect("the labels");
    store
        .children(holder, reference("Labels", "items"))
        .to_vec()
}

/// The texts of the last label by language, and its key.
fn last_text(state: &AppState) -> (String, Vec<(String, String)>) {
    let store = store(state);
    let last = *items(store).last().expect("a label");
    let class = store.model().class(store.class_of(last));
    let texts = store.children(last, class.reference("texts").expect("texts"));
    let texts = texts.iter().map(|&obj| {
        let class = store.model().class(store.class_of(obj));
        let language = match store.link(obj, class.reference("lang").expect("lang")) {
            Some(LinkRef::Object(language)) => store.identifier_of(language).expect("a code"),
            other => panic!("{other:?}"),
        };
        let Value::Str(text) = store.get(obj, class.attribute("text").expect("text")) else {
            panic!("no text")
        };
        (language.to_owned(), text.to_owned())
    });
    let key = store.identifier_of(last).expect("a key").to_owned();
    (key, texts.collect())
}

/// The identifier of the target of the reference `name` of the action `ajouter-personne`, in the
/// document.
fn target(state: &AppState, name: &str) -> Option<String> {
    let store = store(state);
    let obj = (store.descendants(store.root().expect("root")).into_iter())
        .find(|&obj| {
            let class = store.model().class(store.class_of(obj)).name();
            class == "Create" && store.identifier_of(obj) == Some("ajouter-personne")
        })
        .expect("the action");
    let reference = store.model().class(store.class_of(obj)).reference(name);
    match store.link(obj, reference.expect(name))? {
        LinkRef::Object(target) => store.identifier_of(target).map(str::to_owned),
        LinkRef::Unresolved(name) => panic!("unresolved {name}"),
    }
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|&(a, b)| (a.into(), b.into())).collect()
}

/// Creates a constraint in `Personne`, and selects it.
fn new_constraint(state: &mut AppState) {
    create_in(state, "Classe : Personne", "nouvelle-contrainte");
}

// --- The button ---

/// Scenarios "Libellé d'une action" (`form-view`) and "Nom du bouton".
#[test]
fn button_of_an_action() {
    let (_dir, mut state) = action();
    let (enabled, name, _) = button(&state, At::Shown, LABEL).expect("a button");
    assert!(enabled);
    assert_eq!(name, "Nouveau texte");
    run(&mut state, Intent::SetLanguage("en".into()));
    let (enabled, name, _) = button(&state, At::Shown, "Label").expect("a button");
    assert!(enabled);
    assert_eq!(name, "New text");
}

/// Scenario "Modèle en lecture seule".
#[test]
fn button_in_a_read_only_model() {
    let (_dir, mut state) = directory_with(|dir| {
        model_edited(
            dir,
            "\"packages\": [",
            "\"imports\": [ { \"model\": \"ortelia:metamodel\" } ], \"packages\": [",
        );
    });
    let state = design(&mut state);
    unfold(state, "Package : ortelia");
    unfold(state, "Classe : Feature");
    let bornes = (labels(state).iter()).position(|label| label.contains("bornes"));
    let bornes = bornes.unwrap_or_else(|| panic!("{:?}", labels(state)));
    crate::tree::tests::select_row(state, bornes);
    assert!(!enabled(state, At::Shown, MESSAGE));
}

/// Scenario "Sans configuration".
#[test]
fn button_without_configuration() {
    let mut state = open_editor();
    new_constraint(&mut state);
    assert!(!enabled(&state, At::Shown, MESSAGE));
    let (_, _, intent) = button(&state, At::Shown, MESSAGE).expect("a button");
    run(&mut state, intent);
    assert!(state.creator().is_none());
}

// --- The dialog ---

/// Scenarios "Nouveau texte", "Boîte en français", "Document inchangé" and "Clé vide".
#[test]
fn new_text() {
    let (_dir, mut state) = action();
    open(&mut state, At::Shown, LABEL);
    let dialog = state.creator().expect("a dialog");
    assert_eq!(dialog.title(), "Nouveau texte");
    assert_eq!(
        (dialog.create_text(), dialog.cancel_text()),
        ("Créer", "Annuler")
    );
    assert_eq!(
        fields(&state),
        pairs(&[("Clé", ""), ("fr", ""), ("en", "")])
    );
    assert!(!can_create(&state));
    assert!(messages(&state, "Clé").is_empty());

    let before = revision(&state);
    type_only(&mut state, "Clé", "action-essai");
    assert_eq!(fields(&state)[0].1, "action-essai");
    assert_eq!(revision(&state), before);
    assert!(!form(&state, FORM).modified());
}

/// Scenario "Boîte en anglais", and what was typed is kept when the language changes.
#[test]
fn dialog_in_english() {
    let (_dir, mut state) = action();
    open(&mut state, At::Shown, LABEL);
    type_only(&mut state, "Clé", "action-essai");
    run(&mut state, Intent::SetLanguage("en".into()));
    let dialog = state.creator().expect("a dialog");
    assert_eq!(dialog.title(), "New text");
    assert_eq!(
        (dialog.create_text(), dialog.cancel_text()),
        ("Create", "Cancel")
    );
    let shown = fields(&state);
    assert_eq!(
        shown,
        pairs(&[("Key", "action-essai"), ("fr", ""), ("en", "")])
    );
}

/// Scenario "Un champ par langue".
#[test]
fn field_for_each_language() {
    let (_dir, mut state) = editor();
    select(&mut state, "Libellés");
    add(&mut state, "languages", 0, "Language");
    type_code(&mut state, 2, "es");
    apply(&mut state);
    select(&mut state, ACTION);
    open(&mut state, At::Shown, LABEL);
    assert_eq!(names(&state), ["Clé", "fr", "en", "es"]);
}

/// Scenarios "Clé déjà prise", "Clé avec un point" and "Traduction absente".
#[test]
fn creation_refused() {
    let (_dir, mut state) = action();
    open(&mut state, At::Shown, LABEL);
    type_only(&mut state, "Clé", "annuaire-titre");
    assert!(!can_create(&state));
    let taken = messages(&state, "Clé");
    assert_eq!(taken.len(), 1, "{taken:?}");

    type_only(&mut state, "Clé", "action.essai");
    assert!(!can_create(&state));
    let point = messages(&state, "Clé");
    assert!(!point.is_empty() && point != taken, "{point:?}");
    // Nothing is created, whatever the interface emits.
    let before = revision(&state);
    run(&mut state, Intent::Creator(CreatorIntent::Create));
    assert!(state.creator().is_some());
    assert_eq!(revision(&state), before);

    type_only(&mut state, "Clé", "action-essai");
    type_only(&mut state, "fr", "Essai");
    assert!(can_create(&state));
    assert!(messages(&state, "Clé").is_empty());

    type_only(&mut state, "Clé", "");
    assert!(!can_create(&state));
    assert_eq!(messages(&state, "Clé").len(), 1);
}

/// Scenarios "Texte créé dans deux langues", "Libellés existants gardés" and "Libellé d'une
/// action" (`object-creator`).
#[test]
fn text_in_two_languages() {
    let (_dir, mut state) = action();
    let former = target(&state, "label");
    let labels = items(store(&state));
    open(&mut state, At::Shown, LABEL);
    type_only(&mut state, "Clé", "action-essai");
    type_only(&mut state, "fr", "Essai");
    type_only(&mut state, "en", "Trial");
    create(&mut state);

    let after = items(store(&state));
    assert_eq!(after[..labels.len()], labels, "the same objects");
    assert_eq!(after.len(), labels.len() + 1);
    let (key, texts) = last_text(&state);
    assert_eq!(key, "action-essai");
    assert_eq!(texts, pairs(&[("fr", "Essai"), ("en", "Trial")]));
    assert!(state.is_modified());

    assert_eq!(text(&state, At::Shown, LABEL), "Texte : action-essai");
    assert_eq!(target(&state, "label"), former);
    apply(&mut state);
    assert_eq!(target(&state, "label").as_deref(), Some("action-essai"));
    // Only the former text is left without use.
    let left: Vec<ObjectId> = problems(&state).iter().map(|p| p.object).collect();
    let store = store(&state);
    let unused: Vec<_> = left.iter().map(|&obj| store.identifier_of(obj)).collect();
    assert_eq!(unused, [former.as_deref()]);
}

/// Scenario "Texte créé dans une langue": a text typed then erased leaves no object either.
#[test]
fn text_in_one_language() {
    let (_dir, mut state) = action();
    open(&mut state, At::Shown, LABEL);
    type_only(&mut state, "en", "Trial");
    type_only(&mut state, "en", "");
    type_only(&mut state, "Clé", "action-essai");
    type_only(&mut state, "fr", "Essai");
    create(&mut state);
    assert_eq!(last_text(&state).1, pairs(&[("fr", "Essai")]));
}

/// Scenario "Saisie en cours gardée".
#[test]
fn typing_of_the_form_kept() {
    let (_dir, mut state) = action();
    let row = row_with(&state, "Identifiant", "ajouter-personne");
    type_label(&mut state, row, "Identifiant", "ajout");
    create_text(&mut state, At::Shown, LABEL, "action-essai");
    assert_eq!(text(&state, At::Shown, "Identifiant"), "ajout");
    assert_eq!(text(&state, At::Shown, LABEL), "Texte : action-essai");
}

fn attribute(state: &AppState, name: &str) -> ortelia_model::metamodel::AttrId {
    let store = store(state);
    let class = store.class_of(shown(state));
    store.model().class(class).attribute(name).expect(name)
}

/// Scenario "Ligne d'un contenu".
#[test]
fn row_of_a_content() {
    let (_dir, mut state) = editor();
    show_presentation(
        &mut state,
        "Présentation : Personne",
        "Comportement des champs",
    );
    add(&mut state, "features", 0, "PropertyDescriptor");
    add(&mut state, "values", 0, "ValueText");
    let at = At::Row("values", "ValueText", 0);
    create_text(&mut state, at, LABEL, "menu-essai");
    assert_eq!(text(&state, at, LABEL), "Texte : menu-essai");
    assert!(form(&state, FORM).modified());
}

/// Scenario "Attribut texte".
#[test]
fn message_of_a_constraint() {
    let (_dir, mut state) = editor();
    new_constraint(&mut state);
    create_text(&mut state, At::Shown, MESSAGE, "contrainte-essai");
    assert_eq!(text(&state, At::Shown, MESSAGE), "contrainte-essai");
}

/// Scenarios "Texte existant choisi" (`configuration-editor`), and "Textes sans les libellés
/// d'éléments" (`object-chooser`): the message is chosen among the texts, by their keys.
#[test]
fn message_chosen_among_the_texts() {
    let (_dir, mut state) = directory_with(|dir| {
        model_edited(
            dir,
            "\"name\": \"Personne\",",
            r#""name": "Personne", "constraints": [ { "name": "essai",
                "condition": { "_type_": "IsSet", "path": "nom" } } ],"#,
        );
    });
    let editor = design(&mut state);
    unfold(editor, "Classe : Personne");
    select(editor, "Contrainte : essai");
    open_chooser(editor, At::Shown, MESSAGE);
    let shown_rows = rows(editor).len() - 1;
    let texts: Vec<String> = {
        let store = store(editor);
        let class = store.model().class_id("TextLabel").expect("TextLabel");
        let items = items(store);
        assert!(items.iter().any(|&obj| store.class_of(obj) != class));
        (items.into_iter())
            .filter(|&obj| store.class_of(obj) == class)
            .map(|obj| store.identifier_of(obj).expect("a key").to_owned())
            .collect()
    };
    assert_eq!(shown_rows, texts.len());
    choose_row(editor, &[&texts[1]]);
    assert_eq!(text(editor, At::Shown, MESSAGE), texts[1]);
    form_intent(editor, FormIntent::Apply);
    assert_eq!(target_message(editor), texts[1]);
    let constraint = shown(editor);
    assert!(!problems(editor).iter().any(|p| p.object == constraint));
}

/// Scenario "Formulaire annulé après la création".
#[test]
fn form_cancelled_after_the_creation() {
    let (_dir, mut state) = action();
    let former = text(&state, At::Shown, LABEL);
    create_text(&mut state, At::Shown, LABEL, "action-essai");
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(text(&state, At::Shown, LABEL), former);
    assert_eq!(last_text(&state).0, "action-essai");
    let created = *items(store(&state)).last().expect("a label");
    assert!(problems(&state).iter().any(|p| p.object == created));
}

/// Scenario "Annuler".
#[test]
fn dialog_cancelled() {
    let (_dir, mut state) = action();
    let before = revision(&state);
    open(&mut state, At::Shown, LABEL);
    type_only(&mut state, "Clé", "action-essai");
    run(&mut state, Intent::Creator(CreatorIntent::Cancel));
    assert!(state.creator().is_none());
    assert_eq!(revision(&state), before);
    assert!(!form(&state, FORM).modified());
    // Another opening begins another object.
    open(&mut state, At::Shown, LABEL);
    assert_eq!(fields(&state)[0].1, "");
}

/// While the dialog is open, the rest of the window receives nothing, and no other dialog opens;
/// nor does this one over a choice dialog.
#[test]
fn one_dialog_at_a_time() {
    let (_dir, mut state) = editor();
    select(&mut state, ACTION);
    let action = shown(&state);
    let chooser = chooser_button(&state, At::Shown, "Référence").expect("an active button");
    let (_, _, creator) = button(&state, At::Shown, LABEL).expect("a button");

    run(&mut state, creator.clone());
    let opening = state.creator().expect("a dialog").opening();
    run(&mut state, chooser.clone());
    assert!(state.chooser().is_none());
    run(&mut state, creator.clone());
    assert_eq!(state.creator().expect("a dialog").opening(), opening);
    form_intent(&mut state, FormIntent::Apply);
    let node = tree_row(&state, APPLICATION);
    let click = TreeIntent::ClickRow {
        row: node,
        toggle: false,
        range: false,
    };
    let view = tree(&state).id().to_owned();
    run(
        &mut state,
        Intent::Tree {
            view,
            intent: click,
        },
    );
    assert_eq!(shown(&state), action);
    assert!(state.window_shortcuts(false).is_empty());
    assert!(state.creator().is_some());
    run(&mut state, Intent::Creator(CreatorIntent::Cancel));
    assert!(!state.window_shortcuts(false).is_empty());

    run(&mut state, chooser);
    assert!(state.chooser().is_some());
    run(&mut state, creator);
    assert!(state.creator().is_none());
    assert!(state.window_shortcuts(false).is_empty());
    apply_intent(&mut state, ChooserIntent::Cancel);
}

// --- The application of design ---

/// Every property that designates a text has the button, and the message of a constraint.
#[test]
fn every_text_can_be_created() {
    let (_dir, state) = editor();
    let context = &state.app.as_ref().expect("app").context;
    let (app, model) = (context.app(), context.document().model());
    let text = model.class_id("TextLabel").expect("TextLabel");
    let mut missing = Vec::new();
    let mut count = 0;
    for class in model.classes().iter().filter(|c| !c.is_abstract()) {
        let links = (class.references().iter())
            .filter(|r| !r.is_containment() && r.target() == text)
            .map(|r| (Feature::Reference(r.id()), r.name()));
        let message = (class.attributes().iter())
            .filter(|a| class.name() == "Constraint" && a.name() == "message")
            .map(|a| (Feature::Attribute(a.id()), a.name()));
        for (feature, name) in links.chain(message) {
            count += 1;
            let set = ortelia_config::SetId::DEFAULT;
            let described = app.feature_of(model, set, class.id(), feature);
            if described.is_none_or(|f| f.creator.is_none()) {
                missing.push(format!("{}.{name}", class.name()));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    assert!(count > 15, "{count}");
}

/// Scenario "Créateur dans l'arbre".
#[test]
fn creator_in_the_tree() {
    let (_dir, mut state) = editor();
    create_in(&mut state, APPLICATION, "nouveau-createur");
    let id = attribute(&state, "id");
    type_and_leave(&mut state, id, "nouvelle-personne");
    apply(&mut state);
    let shown = labels(&state);
    let place = |label: &str| shown.iter().position(|l| l == label).expect(label);
    let creator = place("Créateur : nouvelle-personne");
    assert!(creator < place("Fenêtre"));
    let tree = tree(&state);
    assert!(tree.icon(creator).is_some());
    drop(shown);
    // The title of its dialog can be created too, and its list is chosen in a dialog.
    assert!(enabled(&state, At::Shown, LABEL));
    let list = field(&state, At::Shown, "Liste", |form, cell| match cell {
        FormCell::Widget(widget) => form.chooser(widget).is_some_and(|b| b.enabled),
        _ => false,
    });
    assert!(list);
}

/// An action created with its text, and the message of a constraint, are saved, and the
/// application opens again with them.
#[test]
fn created_saved_and_opened_again() {
    // A constraint is only saved with its condition: that of the file has one.
    let (dir, mut state) = directory_with(|dir| {
        model_edited(
            dir,
            "\"name\": \"Personne\",",
            r#""name": "Personne", "constraints": [ { "name": "essai", "message": "a-changer",
                "condition": { "_type_": "IsSet", "path": "nom" } } ],"#,
        );
    });
    let editor = design(&mut state);
    select(editor, "Actions");
    add(editor, "items", 0, "Quit");
    let row = row_with(editor, "Identifiant", "");
    type_label(editor, row, "Identifiant", "partir");
    create_text(editor, At::Shown, LABEL, "action-partir");
    apply(editor);
    unfold(editor, "Classe : Personne");
    select(editor, "Contrainte : essai");
    create_text(editor, At::Shown, MESSAGE, "contrainte-essai");
    form_intent(editor, FormIntent::Apply);
    assert_eq!(target_message(editor), "contrainte-essai");
    follow(&mut state);
    let editor = design(&mut state);
    run(editor, Intent::Save);

    let mut state = AppState::open(&dir.path().join("annuaire/app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.dispatch(Intent::ToggleDesign);
    let editor = design(&mut state);
    editor.prepare();
    select(editor, "Action : partir");
    assert_eq!(text(editor, At::Shown, LABEL), "Texte : action-partir");
    assert!(
        items(store(editor))
            .iter()
            .any(|&obj| store(editor).identifier_of(obj) == Some("contrainte-essai"))
    );
}

fn target_message(state: &AppState) -> String {
    let message = attribute(state, "message");
    match store(state).get(shown(state), message) {
        Value::Str(text) => text.to_owned(),
        other => panic!("{other:?}"),
    }
}

// --- Another application ---

/// The button is disabled once the form edits the list of the creator itself: an object added to
/// the document would give up what was typed in it.
#[test]
fn list_edited_by_the_form() {
    let dir = directory_edited(|app| {
        let widget = widget_of(app, "proprietes")
            .as_object_mut()
            .expect("widget");
        widget.remove("class");
        app["creators"] = json!([ { "id": "personne", "label": "action-ajouter-personne",
            "class": "Personne", "target": "/annuaire/personnes" } ]);
        presentation_of(app, "Annuaire")["form"] = json!({ "elements": [ { "_type_": "Field",
            "path": "personnes", "widget": { "_type_": "ContentTable" } } ] });
        presentation_of(app, "Personne")["features"] =
            json!([ { "path": "nom", "creator": "personne" } ]);
    });
    let identifier = r#""name": "nom", "identifier": true,"#;
    model_edited(dir.path(), r#""name": "nom","#, identifier);
    let mut state = open_dir(&dir);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    crate::tree::tests::select_row(&mut state, 1);

    let at = At::Row("personnes", "Personne", 0);
    assert!(enabled(&state, at, "Nom"));
    let typed = field(&state, at, "Prénom", |form, cell| match cell {
        FormCell::Widget(widget) => form.type_intent(widget, "Anne".to_owned()),
        other => panic!("{other:?}"),
    });
    run(&mut state, typed);
    assert!(!enabled(&state, at, "Nom"));
    form_intent(&mut state, FormIntent::Apply);
    assert!(enabled(&state, at, "Nom"));
}
