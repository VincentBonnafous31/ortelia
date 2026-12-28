//! Tests of the model editor, the application of design built into Ortelia (specification
//! `model-editor`): its opening in each language, its tree, its form, its menus, and the model
//! saved. Opened without session state; the tests that save work on a copy of `examples` in a
//! temporary folder.

use std::path::{Path, PathBuf};

use ortelia_model::metamodel::{Model, ModelFile};
use tempfile::TempDir;

use super::*;
use crate::chooser::tests as chooser_tests;
use crate::test_support::{
    cell_labelled, declared, entry_intent, examples, form, layout, outline, shown_labels,
};
use crate::tree::tests::{labels, row, select_row, toggle, tree, tree_intent};

const TREE: &str = "arbre";
pub(crate) const FORM: &str = "proprietes";

/// The model editor (the application of design) opened on the model of the directory, and
/// prepared.
pub(crate) fn open_editor() -> AppState {
    let mut state = AppState::open_design_on(&examples().join("annuaire/annuaire.model.json"));
    state.prepare();
    state
}

pub(crate) fn open_editor_at(app: &Path) -> AppState {
    let mut state = AppState::open(app);
    state.prepare();
    state
}

/// A copy of the editor and of the model it edits, in a temporary folder that keeps the places
/// of `examples`: `model-editor/` and `annuaire/annuaire.model.json`.
pub(crate) fn examples_copy() -> TempDir {
    let dir = tempfile::tempdir().expect("temporary folder");
    ortelia_service::test_apps::copy_model_editor(dir.path());
    dir
}

/// A copy of the test editor (the model editor with the actions of its source: new, open,
/// save as) and of the model it edits, in the places of [`examples_copy`].
pub(crate) fn test_editor_copy() -> TempDir {
    let dir = tempfile::tempdir().expect("temporary folder");
    ortelia_service::test_apps::copy_test_editor(dir.path());
    dir
}

/// The model file edited in a copy of `examples`.
pub(crate) fn model_file(dir: &TempDir) -> PathBuf {
    dir.path().join("annuaire/annuaire.model.json")
}

/// Unfolds the node `label` of the tree.
pub(crate) fn unfold(state: &mut AppState, label: &str) {
    let row = row(state, label);
    assert!(!tree(state).expanded(row), "{label} already unfolded");
    toggle(state, label);
}

/// Clicks on the node `label` of the tree: the form shows its object.
///
/// A presentation, `Présentation : Personne`, has no node: the row of its class is selected in the
/// table of the node of the presentations. The same for an action, `Action : ajouter-personne`.
pub(crate) fn select(state: &mut AppState, label: &str) {
    let node = [
        ("Présentation : ", "Présentations"),
        ("Presentation: ", "Presentations"),
        ("Action : ", "Actions"),
        ("Action: ", "Actions"),
    ];
    let class = (node.iter()).find_map(|(prefix, node)| Some((label.strip_prefix(prefix)?, node)));
    if let Some((class, node)) = class {
        let node = row(state, node);
        select_row(state, node);
        crate::test_support::select_named_row(state, class);
        return;
    }
    let row = row(state, label);
    select_row(state, row);
}

/// The labels of the fields of the form, groups excluded (the deduced forms have none), each
/// followed by its widget.
fn fields(grid: &FormGrid) -> Vec<(&str, &FieldCell)> {
    grid.cells
        .windows(2)
        .filter_map(|pair| match pair {
            [FormCell::Label(label), FormCell::Widget(field)] => Some((label.as_str(), field)),
            _ => None,
        })
        .collect()
}

/// The labels of the fields of the form, those of the attributes and those of the references, in
/// their order.
fn field_labels(state: &AppState) -> Vec<String> {
    let shown = form(state, FORM);
    shown
        .form()
        .expect("a form")
        .cells
        .windows(2)
        .filter_map(|pair| match pair {
            [
                FormCell::Label(label),
                FormCell::Widget(_) | FormCell::Link(_),
            ] => Some(label.clone()),
            _ => None,
        })
        .collect()
}

/// The text of the field of the reference of label `label`: the identifier of its target in
/// the document.
pub(crate) fn link_value(state: &AppState, label: &str) -> String {
    let (form, link) = link_in(state, label);
    form.link_text(link)
}

/// The cell of the reference of label `label`, with the form that reads it: that of the object
/// shown, or of an object that it contains.
pub(crate) fn link_in<'a>(state: &'a AppState, label: &str) -> (FormRef<'a>, &'a LinkCell) {
    match cell_labelled(state, FORM, label) {
        (form, FormCell::Link(link)) => (form, link),
        (_, other) => panic!("{other:?}"),
    }
}

/// The cell of the reference of label `label`.
pub(crate) fn link_cell<'a>(state: &'a AppState, label: &str) -> &'a LinkCell {
    link_in(state, label).1
}

/// The value of the list of the reference of label `label`, closed.
fn list_value(state: &AppState, label: &str) -> LinkEntry {
    let (form, link) = link_in(state, label);
    form.link_choice(link)
}

/// The texts of the entries of the list of the reference of label `label`, open.
pub(crate) fn list_entries(state: &AppState, label: &str) -> Vec<String> {
    let (form, link) = link_in(state, label);
    let entries = form.link_candidates(link).into_iter();
    entries.map(|entry| entry.text).collect()
}

/// Chooses the entry of text `entry` in the list of the reference of label `label`.
pub(crate) fn choose(state: &mut AppState, label: &str, entry: &str) {
    let intent = {
        let (shown, cell) = link_in(state, label);
        let target = shown
            .link_candidates(cell)
            .into_iter()
            .find(|e| e.text == entry)
            .unwrap_or_else(|| panic!("no entry {entry}"))
            .target;
        shown.link_intent(cell, target).expect("intent")
    };
    state.dispatch(intent);
    state.prepare();
}

/// The name of the icon of an entry of a list.
fn icon_name(state: &AppState, entry: &LinkEntry) -> Option<String> {
    let icon = entry.icon.as_ref()?.icon.clone()?;
    Some(state.icons()[declared(icon).0].id.clone())
}

/// The field of label `label` of the form.
pub(crate) fn field<'a>(state: &'a AppState, label: &str) -> &'a FieldCell {
    let shown = form(state, FORM);
    fields(shown.form().expect("a form"))
        .into_iter()
        .find_map(|(l, field)| (l == label).then_some(field))
        .unwrap_or_else(|| panic!("no field {label}"))
}

/// The value shown by the field of label `label`.
pub(crate) fn value(state: &AppState, label: &str) -> FieldValue {
    form(state, FORM).value(field(state, label))
}

fn text(text: &str) -> FieldValue {
    FieldValue::Text(text.to_owned())
}

/// The attribute `name` of the class `class` of the metamodel, inherited ones included.
pub(crate) fn attr(state: &AppState, class: &str, name: &str) -> AttrId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let class = model.class_id(class).expect(class);
    model.class(class).attribute(name).expect(name)
}

/// The reference `name` of the class `class` of the metamodel, inherited ones included.
fn reference(state: &AppState, class: &str, name: &str) -> RefId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let class = model.class_id(class).expect(class);
    model.class(class).reference(name).expect(name)
}

pub(crate) fn form_intent(state: &mut AppState, intent: FormIntent) {
    state.dispatch(Intent::form(FORM, intent));
    state.prepare();
}

/// Types `text` in the field of the attribute `attr`, then leaves the field.
pub(crate) fn type_and_leave(state: &mut AppState, attr: AttrId, text: &str) {
    form_intent(
        state,
        FormIntent::Type {
            attr,
            text: text.to_owned(),
        },
    );
    form_intent(state, FormIntent::Commit { attr });
}

/// The context menu of a right click on the node `label`, as lines (see [`outline`]).
pub(crate) fn menu(state: &AppState, label: &str) -> Vec<String> {
    outline(&state.context_menu(TREE, Some(row(state, label))))
}

// --- Opening ---

/// Scenario "Ouverture en français".
#[test]
fn opening_in_french() {
    let state = open_editor();
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.status_bar(), None);
    assert_eq!(state.validation_count(), None);
    assert_eq!(problems(&state), []);
    assert_eq!(state.language(), Some("fr"));
    assert_eq!(state.window().title, "Éditeur de modèles");
}

/// Scenario "Ouverture en anglais".
#[test]
fn opening_in_english() {
    let mut state = open_editor();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.validation_count(), None);
    assert_eq!(state.window().title, "Model editor");
}

/// Scenario "Source hors du dossier de l'application" (`app-config`).
#[test]
fn source_outside_the_folder_of_the_application() {
    let state = open_editor();
    let context = &state.app.as_ref().expect("app").context;
    let [source, ..] = context.sources() else {
        panic!("sources")
    };
    assert_eq!(source.id, "modele");
    assert_eq!(
        std::fs::canonicalize(source.location.as_deref().expect("file")).expect("file"),
        std::fs::canonicalize(examples().join("annuaire/annuaire.model.json")).expect("file")
    );
    assert!(matches!(source.status, SourceStatus::Loaded { .. }));
}

/// Scenarios "Deux vues", "Table des problèmes en bas" and "Suivi actif à l'ouverture": the
/// split `ecran`, from top to bottom, holds the split `general` (tree, form) and the table of
/// the problems.
#[test]
fn two_views() {
    let state = open_editor();
    let views: Vec<&str> = layout(&state).views().iter().map(|v| v.id()).collect();
    assert_eq!(views, [TREE, FORM, "problemes"]);
    let ecran = crate::test_support::split(&state, "ecran");
    assert_eq!(ecran.direction(), ortelia_config::Direction::Vertical);
    assert!(matches!(state.view("problemes"), Some(ViewRef::Table(t)) if t.row_count() == 0));
    assert_eq!(crate::tree::tests::tree(&state).follow(), Some(true));
    assert!(matches!(state.view(TREE), Some(ViewRef::Tree(_))));
    assert_eq!(form(&state, FORM).object(), None);
}

// --- Tree ---

/// The six base types, as the tree shows them.
const BASE_TYPES: [&str; 6] = [
    "Type de base : String",
    "Type de base : Int",
    "Type de base : Float",
    "Type de base : Boolean",
    "Type de base : Date",
    "Type de base : DateTime",
];

/// Scenarios "Deux premiers niveaux", "Espace de travail et types de base" and "Types de base
/// dans l'arbre" (the icons: "Genres distingués").
#[test]
fn first_levels() {
    let state = open_editor();
    let mut expected = vec![
        "Espace de travail",
        "Modèle",
        "Package : annuaire",
        "Classe : Racine",
        "Classe : Annuaire",
        "Classe : Personne",
        "Énuméré : SituationFamiliale",
        "Type de donnée : TexteLong",
        "Types de base",
    ];
    expected.extend(BASE_TYPES);
    // The node of the imported models, empty: the model of the directory imports nothing.
    expected.push("Modèles importés");
    assert_eq!(labels(&state), expected);
    let tree = tree(&state);
    for row in 3..8 {
        assert!(!tree.expanded(row), "{}", tree.label(row));
        assert_eq!(tree.depth(row), 3);
    }
    // The base types, below their node; then the node of the imported models.
    let last = tree.row_count() - 1;
    for row in 9..last {
        assert_eq!(tree.depth(row), 2);
    }
    assert_eq!(tree.depth(last), 1);
    assert!(!tree.expandable(last));
}

/// Scenario "Attributs et références".
#[test]
fn attributes_and_references() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    unfold(&mut state, "Classe : Annuaire");
    let shown = labels(&state);
    let personne = row(&state, "Classe : Personne");
    assert_eq!(shown[personne + 1], "Attribut nom : String");
    let annuaire = row(&state, "Classe : Annuaire");
    assert_eq!(shown[annuaire + 1], "Référence personnes : Personne");
    assert_eq!(shown[annuaire + 2], "Classe : Personne");
}

/// Scenarios "Libellés en anglais", and "Gabarit traduit" (`object-labels`).
#[test]
fn labels_in_english() {
    let mut state = open_editor();
    assert_eq!(labels(&state)[2], "Package : annuaire");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let shown = labels(&state);
    assert_eq!(shown[..3], ["Workspace", "Model", "Package: annuaire"]);
    assert!(shown.iter().any(|l| l == "Class: Personne"));
    assert!(shown.iter().any(|l| l == "Base type: String"));
    assert!(shown.iter().any(|l| l == "Base types"));
}

// --- Form ---

/// Scenario "Classe sélectionnée".
#[test]
fn class_selected() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    assert_eq!(
        field_labels(&state),
        ["Nom", "Abstraite", "Noms qualifiés", "Super-classe"]
    );
    assert_eq!(value(&state, "Nom"), text("Personne"));
    // A reference field is a list, active and empty.
    let cell = link_cell(&state, "Super-classe");
    assert!(cell.list() && form(&state, FORM).link_editable(cell));
    assert_eq!(list_value(&state, "Super-classe").target, LinkTarget::Empty);
}

/// Scenarios "Classe du métamodèle" and "Widget d'une référence" (`form-view`), and "Champ non
/// modifiable" (`object-references`): the metamodel edited in place of the directory model.
#[test]
fn class_of_the_metamodel() {
    let dir = examples_copy();
    std::fs::copy(
        ortelia_service::test_apps::metamodel_file(),
        model_file(&dir),
    )
    .expect("copy");
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    select(&mut state, "Classe : Attribute");
    assert_eq!(
        field_labels(&state),
        ["Nom", "Abstraite", "Noms qualifiés", "Super-classe"]
    );
    assert_eq!(link_value(&state, "Super-classe"), "Feature");
    unfold(&mut state, "Classe : Attribute");
    select(&mut state, "Attribut defaultValue : String");
    assert_eq!(link_value(&state, "Type"), "String");
    let form = form(&state, FORM);
    let grid = form.form().expect("a form");
    let model = state.app.as_ref().expect("app").context.document().model();
    let attribute = model.class(model.class_id("Attribute").expect("Attribute"));
    let reference = attribute.reference("type").expect("type");
    // The field of `type` has the widget `ComboBox`: a list of the targets of the reference.
    assert!(grid.cells.iter().any(
        |cell| matches!(cell, FormCell::Link(link) if link.reference() == reference && link.list())
    ));
}

/// The types an attribute can have, in the order of the document: those of the model, then the
/// base types.
const TYPES: [&str; 8] = [
    "Énuméré : SituationFamiliale",
    "Type de donnée : TexteLong",
    "Type de base : String",
    "Type de base : Int",
    "Type de base : Float",
    "Type de base : Boolean",
    "Type de base : Date",
    "Type de base : DateTime",
];

/// Scenarios "Type d'un attribut" (`object-references` and `form-view`), "Cible dans une autre
/// source" and "Candidats du type d'un attribut".
#[test]
fn type_of_an_attribute() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    assert_eq!(link_value(&state, "Type"), "Float");
    let value = list_value(&state, "Type");
    assert_eq!(value.text, "Type de base : Float");
    assert_eq!(icon_name(&state, &value).as_deref(), Some("type-de-base"));
    assert_eq!(list_entries(&state, "Type"), TYPES);
}

/// Scenarios "Type choisi puis appliqué" and "Choix annulé".
#[test]
fn type_chosen() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    choose(&mut state, "Type", "Type de base : Int");
    assert_eq!(list_value(&state, "Type").text, "Type de base : Int");
    assert_eq!(link_value(&state, "Type"), "Float");
    assert!(form(&state, FORM).modified());
    form_intent(&mut state, FormIntent::Cancel);
    assert_eq!(list_value(&state, "Type").text, "Type de base : Float");
    assert!(!form(&state, FORM).modified());

    let revision = state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision();
    choose(&mut state, "Type", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let context = &state.app.as_ref().expect("app").context;
    assert_eq!(context.document().revision(), revision + 1);
    assert_eq!(link_value(&state, "Type"), "Int");
    assert!(labels(&state).iter().any(|l| l == "Attribut taille : Int"));
}

/// Scenarios "Candidats d'une super-classe" and "Super-classe choisie puis vidée".
#[test]
fn super_class_chosen_then_emptied() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    assert_eq!(
        list_entries(&state, "Super-classe"),
        [
            "",
            "Classe : Racine",
            "Classe : Annuaire",
            "Classe : Personne"
        ]
    );
    choose(&mut state, "Super-classe", "Classe : Annuaire");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(link_value(&state, "Super-classe"), "Annuaire");
    choose(&mut state, "Super-classe", "");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(link_value(&state, "Super-classe"), "");
}

/// Scenario "Type de base d'un type de donnée": the base types only, no enum, no data type.
#[test]
fn base_type_of_a_data_type() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    assert_eq!(
        list_value(&state, "Type de base").text,
        "Type de base : String"
    );
    assert_eq!(list_entries(&state, "Type de base"), TYPES[2..]);
}

/// Scenario "Type de base d'un type de donnée écrit à la main": an enum named as the base type
/// is not a base type, and the reference stays unresolved.
#[test]
fn base_type_written_by_hand() {
    let dir = examples_copy();
    let path = model_file(&dir);
    let text = std::fs::read_to_string(&path).expect("read");
    let edited = text.replace(
        r#"{ "name": "TexteLong", "baseType": "String" }"#,
        r#"{ "name": "TexteLong", "baseType": "SituationFamiliale" }"#,
    );
    assert_ne!(edited, text, "TexteLong not found");
    std::fs::write(&path, edited).expect("write");
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    let model = state.app.as_ref().expect("app").context.document().model();
    let base_type = model
        .class(model.class_id("DataType").expect("DataType"))
        .reference("baseType")
        .expect("baseType");
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Unresolved {
            target: "BaseType".into(),
            identifier: "SituationFamiliale".into()
        }
    );
    assert_eq!(
        problem.feature,
        Some(ortelia_model::validation::Feature::Reference(base_type))
    );
}

/// Scenarios "Types de base de l'éditeur" (`read-only-sources`) and "Type de base sélectionné",
/// "Intention ignorée".
#[test]
fn base_types_in_read_only_mode() {
    let mut state = open_editor();
    let context = &state.app.as_ref().expect("app").context;
    let read_only: Vec<(&str, bool)> = context
        .sources()
        .iter()
        .map(|s| (s.id.as_str(), s.read_only))
        .collect();
    assert_eq!(
        read_only,
        [
            ("modele", false),
            ("types-de-base", true),
            ("application", false)
        ]
    );
    assert!(matches!(
        context.sources()[1].status,
        SourceStatus::Loaded { .. }
    ));
    let store = context.document().store();
    let base_types = store.descendants(context.document().root());
    let count = base_types
        .iter()
        .filter(|&&o| store.model().class(store.class_of(o)).name() == "BaseType")
        .count();
    assert_eq!(count, 6);
    select(&mut state, "Type de base : String");
    assert_eq!(field_labels(&state), ["Nom"]);
    assert_eq!(value(&state, "Nom"), text("String"));
    let shown = form(&state, FORM);
    assert!(shown.editable() && !shown.field_editable(field(&state, "Nom")));
    let name = attr(&state, "Type", "name");
    form_intent(
        &mut state,
        FormIntent::Type {
            attr: name,
            text: "Texte".into(),
        },
    );
    assert_eq!(value(&state, "Nom"), text("String"));
    assert!(!form(&state, FORM).modified());
}

/// Scenario "Référence sélectionnée": the fields of `Feature`, then those of `Reference`.
#[test]
fn reference_selected() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    assert_eq!(
        field_labels(&state),
        [
            "Nom",
            "Borne inférieure",
            "Borne supérieure",
            "Contenance",
            "Ordonnée",
            "Type"
        ]
    );
    assert_eq!(value(&state, "Nom"), text("personnes"));
    // Without the key in the file: indeterminate.
    assert_eq!(value(&state, "Ordonnée"), FieldValue::Check(None));
    assert_eq!(value(&state, "Borne supérieure"), text("*"));
    assert_eq!(link_value(&state, "Type"), "Personne");
    assert_eq!(list_value(&state, "Type").text, "Classe : Personne");
    assert!(form(&state, FORM).link_editable(link_cell(&state, "Type")));
}

/// Scenario "Racine sélectionnée".
#[test]
fn root_selected() {
    let mut state = open_editor();
    select(&mut state, "Modèle");
    let shown = form(&state, FORM);
    assert!(shown.editable());
    assert_eq!(value(&state, "Version du format"), text("0.9"));
    assert!(!shown.field_editable(field(&state, "Version du format")));
}

// --- Menus ---

/// Scenarios "Menu d'une classe" (`model-editor`) and "Classe dans l'éditeur" (`menus`): the
/// creations, a separator, then the deletion.
#[test]
fn menu_of_a_class() {
    let state = open_editor();
    assert_eq!(
        menu(&state, "Classe : Personne"),
        [
            "Nouvel attribut",
            "Nouvelle référence",
            "Nouvelle contrainte",
            "---",
            "Supprimer"
        ]
    );
    assert_eq!(
        menu(&state, "Package : annuaire"),
        [
            "Nouveau package",
            "Nouvelle classe",
            "Nouvel énuméré",
            "Nouveau type de donnée",
            "---",
            "Supprimer"
        ]
    );
}

/// Scenarios "Menu de la racine", "Menu du modèle" and "Modèle de l'éditeur" (`actions`), "Pas
/// de menu sur un type de base", "Suppression d'un type de base" and "Suppression de l'objet qui
/// tient la branche" (`read-only-sources`).
#[test]
fn menus_of_the_workspace() {
    let mut state = open_editor();
    assert!(menu(&state, "Espace de travail").is_empty());
    assert_eq!(menu(&state, "Modèle"), ["Nouvel import", "Nouveau package"]);
    assert!(menu(&state, "Types de base").is_empty());
    assert!(menu(&state, "Type de base : String").is_empty());
    // The same for the selection, which the shortcuts use.
    for label in ["Modèle", "Types de base", "Type de base : String"] {
        select(&mut state, label);
        state.dispatch(Intent::Action {
            view: TREE.into(),
            action: "supprimer".into(),
        });
        state.prepare();
        assert!(state.dialog().is_none(), "{label}");
    }
}

// --- Imports ---

/// Scenario "Import créé et enregistré": the import is shown before the packages, with its
/// icon, and written in the model file.
#[test]
fn import_created_and_saved() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    create_in(&mut state, "Modèle", "nouvel-import");
    let model = attr(&state, "Import", "model");
    type_and_leave(&mut state, model, "ortelia:metamodel");
    form_intent(&mut state, FormIntent::Apply);
    let shown = labels(&state);
    let position = |label: &str| {
        (shown.iter())
            .position(|shown| shown == label)
            .unwrap_or_else(|| panic!("{label} in {shown:?}"))
    };
    assert!(position("Import : ortelia:metamodel") < position("Package : annuaire"));
    assert_eq!(
        icon_of(&state, "Import : ortelia:metamodel"),
        (Some("import".to_owned()), Vec::new())
    );
    // The built-in model imported: no problem of compilation.
    assert_eq!(problems(&state), []);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(
        file["imports"],
        serde_json::json!([ { "model": "ortelia:metamodel" } ])
    );
}

/// Scenario "Modèle de l'éditeur analysé avec le métamodèle importé" (`model-analysis`): the
/// editor edits its own model, `editor.model.json`, which imports the built-in metamodel.
#[test]
fn editor_model_analysed_with_the_metamodel_imported() {
    let dir = examples_copy();
    let app_file = dir.path().join("model-editor/app.json");
    let app = std::fs::read_to_string(&app_file).expect("read");
    let app = app.replace("../annuaire/annuaire.model.json", "editor.model.json");
    std::fs::write(&app_file, app).expect("write");
    let state = open_editor_at(&app_file);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    // No error of compilation. The types `Model` and `BaseType` are not objects of the
    // document: the validation reports them unresolved, which is not the analysis.
    let compile: Vec<_> = (problems(&state).into_iter())
        .filter(|problem| {
            matches!(
                problem.kind,
                ortelia_model::validation::ProblemKind::Compile(_)
            )
        })
        .collect();
    assert_eq!(compile, []);
    let model = state.analysis_model().expect("partial model");
    let workspace = model.class(model.class_id("Workspace").expect("Workspace"));
    let reference = model.reference(workspace.reference("model").expect("model"));
    assert_eq!(Some(reference.target()), model.metamodel_class("Model"));
}

// --- Saving (on a copy of `examples`) ---

/// The attributes of the class `class` in the model file `file`, as JSON.
fn attributes_in(file: &Path, class: &str) -> Vec<serde_json::Value> {
    features_in(file, class, "attributes")
}

/// The references of the class `class` in the model file `file`, as JSON.
fn references_in(file: &Path, class: &str) -> Vec<serde_json::Value> {
    features_in(file, class, "references")
}

/// The list `key` (`attributes`, `references`) of the class `class` in the model file `file`.
fn features_in(file: &Path, class: &str, key: &str) -> Vec<serde_json::Value> {
    let text = std::fs::read_to_string(file).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    model["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == class)
        .unwrap_or_else(|| panic!("no class {class}"))[key]
        .as_array()
        .expect(key)
        .clone()
}

/// Scenario "Attribut rendu multiple".
#[test]
fn attribute_made_multiple() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut prenom : String");
    let upper_bound = attr(&state, "Attribute", "upperBound");
    type_and_leave(&mut state, upper_bound, "*");
    assert_eq!(value(&state, "Borne supérieure"), text("*"));
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let prenom = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "prenom")
        .expect("prenom");
    assert_eq!(prenom["upperBound"], -1);
}

/// Scenario "Attribut renommé": the file saved compiles as a model.
#[test]
fn attribute_renamed() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut notes : TexteLong");
    let name = attr(&state, "Attribute", "name");
    type_and_leave(&mut state, name, "remarques");
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let model = Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    let personne = model.class(model.class_id("Personne").expect("Personne"));
    assert!(personne.attribute("remarques").is_some());
    assert!(personne.attribute("notes").is_none());
}

/// The icon of the row `label` of the tree: the identifiers of its icon and of its decorations.
fn icon_of(state: &AppState, label: &str) -> (Option<String>, Vec<String>) {
    let icon = tree(state).icon(row(state, label)).expect("icon");
    let name = |id: crate::IconId| state.icons()[id.0].id.clone();
    (
        icon.icon.map(declared).map(name),
        icon.decorations
            .into_iter()
            .map(|(id, _)| name(id))
            .collect(),
    )
}

/// Scenario "Icône à jour" (`tree-view`): the decoration follows the upper bound applied.
#[test]
fn icon_up_to_date() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let label = "Attribut prenom : String";
    assert_eq!(
        icon_of(&state, label),
        (Some("attribut".to_owned()), vec![])
    );
    select(&mut state, label);
    let upper_bound = attr(&state, "Attribute", "upperBound");
    type_and_leave(&mut state, upper_bound, "*");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        icon_of(&state, label),
        (Some("attribut".to_owned()), vec!["multiple".to_owned()])
    );
}

/// The icon of the row `label`, without decoration.
fn plain(state: &AppState, label: &str) -> String {
    let (icon, decorations) = icon_of(state, label);
    assert!(decorations.is_empty(), "{label}: {decorations:?}");
    icon.unwrap_or_else(|| panic!("{label}: no icon"))
}

/// Scenario "Genres distingués".
#[test]
fn kinds_told_apart() {
    let state = open_editor();
    let icons: Vec<String> = [
        "Espace de travail",
        "Modèle",
        "Package : annuaire",
        "Classe : Personne",
        "Énuméré : SituationFamiliale",
        "Type de donnée : TexteLong",
        "Types de base",
        "Type de base : String",
    ]
    .iter()
    .map(|label| plain(&state, label))
    .collect();
    assert_eq!(
        icons,
        [
            "espace",
            "modele",
            "package",
            "classe",
            "enumere",
            "type-de-donnee",
            "types-de-base",
            "type-de-base"
        ]
    );
    for label in BASE_TYPES {
        assert_eq!(plain(&state, label), "type-de-base");
    }
}

/// Scenario "Référence multiple et attributs simples".
#[test]
fn multiple_reference_and_single_attributes() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    unfold(&mut state, "Classe : Personne");
    assert_eq!(
        icon_of(&state, "Référence personnes : Personne"),
        (Some("reference".to_owned()), vec!["multiple".to_owned()])
    );
    assert_eq!(
        icon_of(&state, "Attribut nom : String"),
        (Some("attribut".to_owned()), vec!["un".to_owned()])
    );
    assert_eq!(plain(&state, "Attribut prenom : String"), "attribut");
}

/// Scenario "Cardinalités": one decoration at most, for the bounds applied; none for `0..1`.
#[test]
fn cardinalities() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let label = "Attribut prenom : String";
    select(&mut state, label);
    let lower_bound = attr(&state, "Attribute", "lowerBound");
    let upper_bound = attr(&state, "Attribute", "upperBound");
    for (attr, text, decoration) in [
        (lower_bound, "1", Some("un")),
        (upper_bound, "*", Some("un-ou-plus")),
        (lower_bound, "0", Some("multiple")),
        (upper_bound, "3", Some("intervalle")),
        (upper_bound, "1", None),
    ] {
        type_and_leave(&mut state, attr, text);
        form_intent(&mut state, FormIntent::Apply);
        let decorations: Vec<String> = decoration.map(str::to_owned).into_iter().collect();
        assert_eq!(
            icon_of(&state, label),
            (Some("attribut".to_owned()), decorations),
            "{text}"
        );
    }
}

/// Scenario "Classe rendue abstraite", on a copy of `examples`: the document changes, never the
/// file.
#[test]
fn class_made_abstract() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    select(&mut state, "Classe : Personne");
    let attr = attr(&state, "Class", "abstract");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr,
            value: OwnedValue::Bool(true),
        },
    );
    assert_eq!(plain(&state, "Classe : Personne"), "classe");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(plain(&state, "Classe : Personne"), "classe-abstraite");
}

/// Scenario "Littéral".
#[test]
fn literal() {
    let mut state = open_editor();
    unfold(&mut state, "Énuméré : SituationFamiliale");
    assert_eq!(plain(&state, "CELIBATAIRE"), "litteral");
}

/// Scenario "Changement de langue" of « Bandeau du formulaire » (`form-view`), and scenario
/// « Référence sélectionnée » of « Bandeau de l'éditeur » (`model-editor`).
#[test]
fn banner_of_the_editor() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    let label = |state: &AppState| form(state, FORM).banner().and_then(|b| b.label);
    assert_eq!(label(&state).as_deref(), Some("Classe : Personne"));
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    state.prepare();
    assert_eq!(label(&state).as_deref(), Some("Class: Personne"));

    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let banner = form(&state, FORM).banner().expect("banner");
    let icon = banner.icon.expect("icon");
    let name = |id: crate::IconId| state.icons()[id.0].id.clone();
    assert_eq!(
        icon.icon.map(declared).map(name).as_deref(),
        Some("reference")
    );
    let decorations: Vec<String> = icon
        .decorations
        .into_iter()
        .map(|(id, _)| name(id))
        .collect();
    assert_eq!(decorations, ["multiple"]);
    assert_eq!(
        banner.label.as_deref(),
        Some("Référence personnes : Personne")
    );
}

// --- References (on a copy of `examples`) ---

/// The reference `name` of the class `class` in the model file `file`, as JSON.
fn reference_in(file: &Path, class: &str, name: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(file).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    model["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == class)
        .unwrap_or_else(|| panic!("no class {class}"))["references"]
        .as_array()
        .expect("references")
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("no reference {name}"))
        .clone()
}

/// Selects `label`, gives its name `name`, applies.
pub(crate) fn rename(state: &mut AppState, label: &str, class: &str, name: &str) {
    select(state, label);
    let attr = attr(state, class, "name");
    type_and_leave(state, attr, name);
    form_intent(state, FormIntent::Apply);
}

/// The time of the last change of the file `file`.
fn modified_at(file: &Path) -> std::time::SystemTime {
    std::fs::metadata(file)
        .and_then(|m| m.modified())
        .expect("metadata")
}

/// Scenarios "Classe `Personne` renommée", "Classe renommée" (`object-references`), "Libellé
/// suivi après un renommage", and "Jamais écrite" (`read-only-sources`).
#[test]
fn class_renamed() {
    let dir = examples_copy();
    let base_types = dir.path().join("model-editor/base-types.json");
    let before = modified_at(&base_types);
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(&mut state, "Classe : Personne", "Class", "Individu");
    unfold(&mut state, "Classe : Annuaire");
    assert!(
        labels(&state)
            .iter()
            .any(|l| l == "Référence personnes : Individu")
    );
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let personnes = reference_in(&model_file(&dir), "Annuaire", "personnes");
    assert_eq!(personnes["type"], "Individu");
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    assert_eq!(modified_at(&base_types), before);
}

/// Scenario "Énuméré renommé".
#[test]
fn enum_renamed() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(
        &mut state,
        "Énuméré : SituationFamiliale",
        "Type",
        "Situation",
    );
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let situation = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "situation")
        .expect("situation");
    assert_eq!(situation["type"], "Situation");
}

/// Scenarios "Classe désignée supprimée", "Enregistrée telle quelle" and "Référence non résolue
/// montrée" (`object-references`).
#[test]
fn designated_class_deleted() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    assert!(!labels(&state).iter().any(|l| l == "Classe : Personne"));
    unfold(&mut state, "Classe : Annuaire");
    assert!(
        labels(&state)
            .iter()
            .any(|l| l == "Référence personnes : Personne")
    );
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let personnes = reference_in(&model_file(&dir), "Annuaire", "personnes");
    assert_eq!(personnes["type"], "Personne");
}

/// Scenarios "Référence non résolue" (`form-view`) and "Référence non résolue remplacée": after
/// the deletion of `Personne`, the list of the type of `personnes` shows its identifier first.
#[test]
fn unresolved_reference_replaced() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let value = list_value(&state, "Type");
    assert_eq!(
        (value.text.as_str(), value.icon),
        ("Personne (introuvable)", None)
    );
    assert_eq!(
        list_entries(&state, "Type"),
        [
            "Personne (introuvable)",
            "Classe : Racine",
            "Classe : Annuaire"
        ]
    );
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(list_value(&state, "Type").text, "Personne (not found)");
    state.dispatch(Intent::SetLanguage("fr".into()));
    state.prepare();
    choose(&mut state, "Type", "Classe : Annuaire");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(link_value(&state, "Type"), "Annuaire");
}

/// Scenarios "Type d'un attribut enregistré" and "Source modifiée par le changement d'un lien":
/// only the model file is written, with the new type, and it compiles.
#[test]
fn attribute_type_saved() {
    let dir = examples_copy();
    let base_types = dir.path().join("model-editor/base-types.json");
    let before = modified_at(&base_types);
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    choose(&mut state, "Type", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let context = &state.app.as_ref().expect("app").context;
    assert_eq!(context.modified_sources(), [0]);
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let taille = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "taille")
        .expect("taille");
    assert_eq!(taille["type"], "Int");
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    assert_eq!(modified_at(&base_types), before);
}

/// Scenario "Ouverture sans modification".
#[test]
fn opening_without_modification() {
    let state = open_editor();
    assert!(!state.is_modified());
    assert!(!state.window().title.starts_with('*'));
}

// --- Deletion of a designated object ---

/// The revision of the document of `state`.
fn editor_revision(state: &AppState) -> u64 {
    state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .revision()
}

/// Selects `label` in the tree and asks to delete it: the dialog opens.
pub(crate) fn ask_deletion(state: &mut AppState, label: &str) {
    select(state, label);
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "supprimer".into(),
    });
    state.prepare();
}

/// The lines and the texts of the buttons of the dialog shown.
fn dialog_texts(state: &AppState) -> (Vec<String>, Vec<String>) {
    let dialog = state.dialog().expect("dialog");
    (
        dialog.lines.to_vec(),
        dialog.buttons.iter().map(|b| b.text.to_owned()).collect(),
    )
}

/// Scenarios "Classe utilisée" (`actions`), "Classe utilisée en français" (both of `ui-texts`)
/// and "Annuler".
#[test]
fn designated_class_dialog() {
    let mut state = open_editor();
    let before = editor_revision(&state);
    ask_deletion(&mut state, "Classe : Personne");
    assert_eq!(state.dialog().expect("dialog").title, "Supprimer");
    let (lines, buttons) = dialog_texts(&state);
    assert_eq!(
        lines,
        [
            "Supprimer « Classe : Personne » et tout son contenu ?",
            "Références qui désignent les objets supprimés :",
            "« Référence personnes : Personne » (Type)",
        ]
    );
    assert_eq!(
        buttons,
        [
            "Supprimer et vider les références",
            "Supprimer et garder les identifiants",
            "Annuler",
        ]
    );
    let intents: Vec<Intent> = state
        .dialog()
        .expect("dialog")
        .buttons
        .iter()
        .map(|b| b.intent.clone())
        .collect();
    assert_eq!(
        intents,
        [
            Intent::ConfirmDelete(LinkFate::Clear),
            Intent::ConfirmDelete(LinkFate::Keep),
            Intent::CloseDialog,
        ]
    );
    state.dispatch(Intent::CloseDialog);
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert!(labels(&state).iter().any(|l| l == "Classe : Personne"));
    unfold(&mut state, "Classe : Annuaire");
    assert!(
        labels(&state)
            .iter()
            .any(|l| l == "Référence personnes : Personne")
    );
    assert_eq!(editor_revision(&state), before);
}

/// Scenarios "Classe utilisée en anglais" and "Énuméré utilisé en anglais" (`ui-texts`).
#[test]
fn designated_enum_dialog_in_english() {
    let mut state = open_editor();
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    ask_deletion(&mut state, "Enum: SituationFamiliale");
    assert_eq!(state.dialog().expect("dialog").title, "Delete");
    let (lines, buttons) = dialog_texts(&state);
    assert_eq!(
        lines,
        [
            "Delete \"Enum: SituationFamiliale\" and all its content?",
            "References to the deleted objects:",
            "\"Attribute situation: SituationFamiliale\" (Type)",
        ]
    );
    assert_eq!(
        buttons,
        [
            "Delete and clear references",
            "Delete and keep identifiers",
            "Cancel"
        ]
    );
}

/// Scenarios "Références portées par des objets supprimés" and "Plusieurs objets supprimés".
#[test]
fn referrers_deleted_with_their_targets() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Package : annuaire");
    let (lines, buttons) = dialog_texts(&state);
    assert_eq!(
        lines,
        ["Supprimer « Package : annuaire » et tout son contenu ?"]
    );
    assert_eq!(buttons, ["Supprimer", "Annuler"]);
    state.dispatch(Intent::CloseDialog);
    state.prepare();

    select(&mut state, "Classe : Annuaire");
    let personne = row(&state, "Classe : Personne");
    tree_intent(
        &mut state,
        TreeIntent::ClickRow {
            row: personne,
            toggle: true,
            range: false,
        },
    );
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "supprimer".into(),
    });
    state.prepare();
    let (lines, _) = dialog_texts(&state);
    assert_eq!(
        lines,
        [
            "Supprimer les 2 objets sélectionnés et tout leur contenu ?",
            "Références qui désignent les objets supprimés :",
            "« Référence annuaire : Annuaire » (Type)",
        ]
    );
}

/// Scenarios "Une seule transaction", "Référence simple vidée", "Classe désignée supprimée en
/// vidant les références" (`object-references`) and "Classe `Personne` supprimée en vidant les
/// références" (`model-editor`).
#[test]
fn designated_class_deleted_clearing() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    let before = editor_revision(&state);
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Clear));
    state.prepare();
    assert_eq!(state.dialog(), None);
    assert_eq!(editor_revision(&state), before + 1);
    assert!(!labels(&state).iter().any(|l| l == "Classe : Personne"));
    unfold(&mut state, "Classe : Annuaire");
    let reference = labels(&state)
        .into_iter()
        .find(|l| l.starts_with("Référence personnes"))
        .expect("reference personnes");
    assert!(!reference.contains("Personne"), "{reference}");
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let classes = model["packages"][0]["classes"].as_array().expect("classes");
    assert!(!classes.iter().any(|c| c["name"] == "Personne"));
    let personnes = reference_in(&model_file(&dir), "Annuaire", "personnes");
    assert!(personnes.get("type").is_none(), "{personnes}");
}

/// Scenario "Énuméré supprimé en gardant les identifiants" (`model-editor`).
#[test]
fn designated_enum_deleted_keeping() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    ask_deletion(&mut state, "Énuméré : SituationFamiliale");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    state.dispatch(Intent::Save);
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    assert!(model["packages"][0].get("enums").is_none_or(|enums| {
        enums
            .as_array()
            .expect("enums")
            .iter()
            .all(|e| e["name"] != "SituationFamiliale")
    }));
    let situation = attributes_in(&model_file(&dir), "Personne")
        .into_iter()
        .find(|a| a["name"] == "situation")
        .expect("situation");
    assert_eq!(situation["type"], "SituationFamiliale");
}

// --- Validation ---

/// The problems of the document, as the presentation keeps them.
pub(crate) fn problems(state: &AppState) -> Vec<ortelia_model::validation::Problem> {
    state
        .app
        .as_ref()
        .expect("app")
        .validation
        .problems()
        .to_vec()
}

/// The labels of the rows of the tree that carry the mark of an error.
pub(crate) fn marked(state: &AppState) -> Vec<String> {
    marked_with(state, Severity::Error)
}

/// The labels of the rows of the tree that carry the mark of `severity`.
fn marked_with(state: &AppState, severity: Severity) -> Vec<String> {
    let tree = tree(state);
    (0..tree.row_count())
        .filter(|&row| tree.marked(row) == Some(severity))
        .map(|row| tree.label(row))
        .collect()
}

/// The messages of the problems of the field of label `label` of the form.
pub(crate) fn field_problem_lines(state: &AppState, label: &str) -> Vec<String> {
    form(state, FORM)
        .field_problems(field(state, label))
        .map(|p| p.lines)
        .unwrap_or_default()
}

/// Scenarios "Nom de classe invalide" (`validation`), "Classe au nom invalide", "Descendant
/// caché par un nœud replié" and "Erreur corrigée" (`tree-view`).
#[test]
fn class_with_an_invalid_name() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Pattern {
            pattern: "^[A-Za-z_][A-Za-z0-9_]*$".into()
        }
    );
    assert_eq!(
        problem.feature,
        Some(ortelia_model::validation::Feature::Attribute(attr(
            &state, "Class", "name"
        )))
    );
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : 2Personne"
        ]
    );
    toggle(&mut state, "Package : annuaire");
    assert_eq!(
        marked(&state),
        ["Espace de travail", "* Modèle", "Package : annuaire"]
    );
    toggle(&mut state, "Package : annuaire");
    rename(&mut state, "Classe : 2Personne", "Class", "Personne");
    assert_eq!(marked(&state), Vec::<String>::new());
    assert_eq!(problems(&state), []);
}

/// Scenario "Nom corrigé sans appliquer" (`validation`).
#[test]
fn name_corrected_without_applying() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    let name = attr(&state, "Class", "name");
    type_and_leave(&mut state, name, "Personne");
    assert_eq!(field_problem_lines(&state, "Nom"), Vec::<String>::new());
    assert_eq!(problems(&state).len(), 1);
}

/// Scenario "Nom invalide appliqué et enregistré" (`validation`): never blocking.
#[test]
fn invalid_name_applied_and_saved() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    assert_eq!(state.dialog(), None);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog(), None);
    assert!(!state.is_modified());
    let text = std::fs::read_to_string(model_file(&dir)).expect("read");
    assert!(text.contains("\"2Personne\""), "{text}");
}

/// Scenario "Nom invalide" (`model-editor`): an attribute renamed `pré nom`.
#[test]
fn attribute_with_an_invalid_name() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    rename(&mut state, "Attribut prenom : String", "Feature", "pré nom");
    assert_eq!(problems(&state).len(), 1);
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    let banner = form(&state, FORM).problems().expect("problems");
    assert_eq!(banner.count, 1);
    assert_eq!(
        form(&state, FORM).banner().expect("banner").marked,
        Some(Severity::Error)
    );
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne",
            "Attribut pré nom : String"
        ]
    );
}

/// Scenarios "Référence obligatoire vide" (`validation`) and "Référence obligatoire vidée par
/// une suppression" (`model-editor`).
#[test]
fn required_reference_emptied_by_a_deletion() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Clear));
    state.prepare();
    assert!(state.validation_count().is_some());
    unfold(&mut state, "Classe : Annuaire");
    let reference = labels(&state)
        .into_iter()
        .find(|l| l.starts_with("Référence personnes"))
        .expect("reference personnes");
    select(&mut state, &reference);
    let problems = form(&state, FORM)
        .link_problems(link_cell(&state, "Type"))
        .expect("problems");
    assert_eq!(problems.lines, ["valeur obligatoire absente"]);
}

/// Scenario "Identifiants gardés à la suppression" (`validation`), and the field of the
/// reference not resolved.
#[test]
fn identifiers_kept_at_the_deletion() {
    let mut state = open_editor();
    ask_deletion(&mut state, "Classe : Personne");
    state.dispatch(Intent::ConfirmDelete(LinkFate::Keep));
    state.prepare();
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Unresolved {
            target: "Class".into(),
            identifier: "Personne".into()
        }
    );
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    let cell = link_cell(&state, "Type");
    let lines = form(&state, FORM)
        .link_problems(cell)
        .expect("problems")
        .lines;
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("Personne"), "{lines:?}");
    // Another target chosen in the copy: the problem of the document no longer counts.
    choose(&mut state, "Type", "Classe : Annuaire");
    assert_eq!(
        form(&state, FORM).link_problems(link_cell(&state, "Type")),
        None
    );
}

/// Scenario "Classe créée sans nom" (`model-editor`).
#[test]
fn class_created_without_a_name() {
    let mut state = open_editor();
    select(&mut state, "Package : annuaire");
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "nouvelle-classe".into(),
    });
    state.prepare();
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    assert_eq!(
        problem.kind,
        ortelia_model::validation::ProblemKind::Required { lower_bound: 1 }
    );
    assert_eq!(
        problem.feature,
        Some(ortelia_model::validation::Feature::Attribute(attr(
            &state, "Class", "name"
        )))
    );
}

/// A duplicate identifier is reported on the field while the copy keeps the name, and no longer
/// once the copy changes it, until Apply tells.
#[test]
fn duplicate_name_changed_in_the_copy() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Annuaire", "Class", "Personne");
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
    let name = attr(&state, "Class", "name");
    type_and_leave(&mut state, name, "Annuaire");
    assert_eq!(field_problem_lines(&state, "Nom"), Vec::<String>::new());
    // Each of the two classes: the duplicate identifier.
    assert_eq!(problems(&state).len(), 2);
}

// --- Constraints ---

/// The problems of constraints of the document: the object, the name, the severity.
pub(crate) fn constraint_problems(state: &AppState) -> Vec<(ObjectId, String, Severity)> {
    problems(state)
        .into_iter()
        .filter_map(|p| match p.kind {
            ortelia_model::validation::ProblemKind::Constraint { name, .. } => {
                Some((p.object, name, p.severity))
            }
            _ => None,
        })
        .collect()
}

/// The object shown by the form.
pub(crate) fn shown(state: &AppState) -> ObjectId {
    form(state, FORM).object().expect("object shown")
}

/// Checks the box `identifier` of the attribute `prenom` of `Personne`, and applies.
fn prenom_made_identifier(state: &mut AppState) {
    unfold(state, "Classe : Personne");
    select(state, "Attribut prenom : String");
    let attr = attr(state, "Attribute", "identifier");
    form_intent(
        state,
        FormIntent::Set {
            attr,
            value: OwnedValue::Bool(true),
        },
    );
    form_intent(state, FormIntent::Apply);
}

/// Scenario "Classe super-classe d'elle-même" (`model-editor`).
#[test]
fn class_super_class_of_itself() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    choose(&mut state, "Super-classe", "Classe : Personne");
    // Chosen, not applied: the working copy tells it, the document does not.
    let cell = link_cell(&state, "Super-classe");
    let lines = form(&state, FORM)
        .link_problems(cell)
        .expect("problems")
        .lines;
    assert_eq!(lines, ["Une classe ne peut pas hériter d'elle-même."]);
    assert_eq!(constraint_problems(&state), []);
    form_intent(&mut state, FormIntent::Apply);
    let class = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(class, "cycleHeritage".to_owned(), Severity::Error)]
    );
    let problems = form(&state, FORM)
        .link_problems(link_cell(&state, "Super-classe"))
        .expect("problems");
    assert_eq!(problems.severity, Severity::Error);
    assert_eq!(
        problems.lines,
        ["Une classe ne peut pas hériter d'elle-même."]
    );
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.summary, "✖ 1 erreur");
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne"
        ]
    );
}

/// Scenarios "Borne inférieure supérieure à la borne supérieure" (`model-editor`), "Borne
/// inférieure trop grande" and "Borne saisie sans appliquer" (`model-constraints`), "Bornes
/// inversées" and "Problème sur deux propriétés" (`form-view`), and "Message traduit".
#[test]
fn lower_bound_above_the_upper_bound() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    let label = "Référence personnes : Personne";
    select(&mut state, label);
    let (lower, upper) = (
        attr(&state, "Reference", "lowerBound"),
        attr(&state, "Reference", "upperBound"),
    );
    type_and_leave(&mut state, lower, "3");
    type_and_leave(&mut state, upper, "2");
    for field in ["Borne inférieure", "Borne supérieure"] {
        assert_eq!(
            field_problem_lines(&state, field),
            ["La borne inférieure dépasse la borne supérieure."],
            "{field}"
        );
    }
    assert_eq!(
        form(&state, FORM).problems().expect("banner").lines,
        ["Borne inférieure, Borne supérieure : La borne inférieure dépasse la borne supérieure."]
    );
    assert_eq!(constraint_problems(&state), []);
    form_intent(&mut state, FormIntent::Apply);
    let reference = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(reference, "bornes".to_owned(), Severity::Error)]
    );
    let [problem] = &problems(&state)[..] else {
        panic!("{:?}", problems(&state))
    };
    // One problem, on both bounds.
    assert_eq!(
        problem.features(),
        [
            ortelia_model::validation::Feature::Attribute(lower),
            ortelia_model::validation::Feature::Attribute(upper)
        ]
    );
    assert_eq!(
        form(&state, FORM).problems().expect("banner").summary,
        "✖ 1 erreur"
    );
    assert!(marked(&state).contains(&label.to_owned()));
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(
        field_problem_lines(&state, "Lower bound"),
        ["The lower bound exceeds the upper bound."]
    );
}

/// Scenario "Ligne d'un problème sur deux propriétés" (`ui-texts`): the labels of both
/// properties of the constraint in the line of the dialog.
#[test]
fn dialog_line_of_a_problem_on_two_properties() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    select(&mut state, "Attribut taille : Float");
    let (lower, upper) = (
        attr(&state, "Attribute", "lowerBound"),
        attr(&state, "Attribute", "upperBound"),
    );
    type_and_leave(&mut state, lower, "3");
    type_and_leave(&mut state, upper, "2");
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::ShowValidation);
    let lines = state.dialog().expect("dialog").lines.to_vec();
    assert_eq!(
        lines,
        [
            "✖ Attribut taille : Float — Borne inférieure, Borne supérieure : La borne inférieure dépasse la borne supérieure."
        ]
    );
}

/// Scenario "Deux classes de même nom": one problem per class, the duplicate identifier, and
/// no constraint that says it again.
#[test]
fn two_classes_of_the_same_name() {
    let mut state = open_editor();
    rename(&mut state, "Classe : Annuaire", "Class", "Personne");
    let found = problems(&state);
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|p| p.kind == ortelia_model::validation::ProblemKind::DuplicateIdentifier)
    );
    assert_ne!(found[0].object, found[1].object);
    assert_eq!(field_problem_lines(&state, "Nom").len(), 1);
}

/// Scenarios "Identifiant facultatif" (`model-editor`), "Avertissement" (`tree-view`),
/// "Avertissements seuls" (`ui-texts`) and "Avertissement d'une contrainte" (`form-view`).
#[test]
fn optional_identifier() {
    let mut state = open_editor();
    prenom_made_identifier(&mut state);
    let attribute = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(
            attribute,
            "identifiantObligatoire".to_owned(),
            Severity::Warning
        )]
    );
    assert_eq!(state.validation_count(), Some("⚠ 1 avertissement"));
    let field = form(&state, FORM)
        .field_problems(field(&state, "Borne inférieure"))
        .expect("problems");
    assert_eq!(field.severity, Severity::Warning);
    assert_eq!(
        field.lines,
        ["Un attribut identifiant devrait être obligatoire (borne inférieure 1)."]
    );
    // The same problem on the other property its condition reads.
    assert_eq!(
        field_problem_lines(&state, "Identifiant"),
        ["Un attribut identifiant devrait être obligatoire (borne inférieure 1)."]
    );
    assert_eq!(
        marked_with(&state, Severity::Warning),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : Personne",
            "Attribut prenom : String"
        ]
    );
    assert_eq!(marked(&state), Vec::<String>::new());
    assert_eq!(
        form(&state, FORM).banner().expect("banner").marked,
        Some(Severity::Warning)
    );
}

/// Scenario "La plus grave l'emporte" (`tree-view`).
#[test]
fn most_severe_wins() {
    let mut state = open_editor();
    prenom_made_identifier(&mut state);
    rename(&mut state, "Classe : Personne", "Class", "2Personne");
    assert_eq!(
        marked_with(&state, Severity::Warning),
        ["Attribut prenom : String"]
    );
    assert_eq!(
        marked(&state),
        [
            "Espace de travail",
            "* Modèle",
            "Package : annuaire",
            "Classe : 2Personne"
        ]
    );
    assert_eq!(
        state.validation_count(),
        Some("✖ 1 erreur · ⚠ 1 avertissement")
    );
}

/// Scenario "Erreur et avertissement" (`form-view`).
#[test]
fn error_and_warning_in_the_banner() {
    let mut state = open_editor();
    prenom_made_identifier(&mut state);
    rename(&mut state, "Attribut prenom : String", "Feature", "2prenom");
    let banner = form(&state, FORM).problems().expect("banner");
    assert_eq!(banner.count, 2);
    assert_eq!(banner.summary, "✖ 1 erreur · ⚠ 1 avertissement");
    assert_eq!(
        form(&state, FORM).banner().expect("banner").marked,
        Some(Severity::Error)
    );
}

/// The editor on a copy of `examples` whose source `modele` reads the metamodel itself.
pub(crate) fn metamodel_in_the_editor() -> (TempDir, AppState) {
    let dir = examples_copy();
    let app = dir.path().join("model-editor/app.json");
    let text = std::fs::read_to_string(&app).expect("read");
    let text = text.replace(
        "\"../annuaire/annuaire.model.json\"",
        "\"metamodel.model.json\"",
    );
    std::fs::write(&app, text).expect("write");
    let mut state = open_editor_at(&app);
    if state.status_bar().is_some() {
        state.dispatch(Intent::ShowWarnings);
        state.prepare();
        panic!("{:?}", state.dialog());
    }
    (dir, state)
}

/// Scenario "Contrainte du métamodèle" (`model-editor`): a constraint has no child in the tree.
#[test]
fn constraints_of_the_metamodel_in_the_tree() {
    let (_dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Class");
    let constraint = row(&state, "Contrainte : cycleHeritage");
    assert!(!tree(&state).expandable(constraint));
    let shown = labels(&state);
    for label in ["Non", "Cycle : superClass"] {
        assert!(!shown.iter().any(|l| l == label), "{label}: {shown:?}");
    }
}

/// Scenario "Formulaire d'une contrainte" (`model-editor`).
#[test]
fn form_of_a_constraint() {
    let (_dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Feature");
    select(&mut state, "Contrainte : bornes");
    assert_eq!(field_labels(&state), ["Nom", "Sévérité", "Message"]);
    assert_eq!(value(&state, "Nom"), text("bornes"));
    assert_eq!(
        value(&state, "Sévérité"),
        FieldValue::Choice {
            selected: None,
            text: String::new()
        }
    );
    assert_eq!(value(&state, "Message"), text("contrainte-bornes"));
    let shown = form(&state, FORM);
    let grid = shown.form().expect("a form");
    let content = grid
        .cells
        .windows(2)
        .find_map(|pair| match pair {
            [FormCell::Label(label), FormCell::Content(content)] if label == "Condition" => {
                Some(content)
            }
            _ => None,
        })
        .expect("the field Condition, last");
    assert!(matches!(grid.cells.last(), Some(FormCell::Content(_))));
    let Some(crate::form::ContentLine::Row(first)) = shown.content_lines(content).first().cloned()
    else {
        panic!("a first row");
    };
    let or = state
        .app
        .as_ref()
        .expect("app")
        .context
        .document()
        .model()
        .class_id("Or");
    assert_eq!(Some(first.class), or);
}

/// The labels of the conditions of the constraints `bornes` and `cycleHeritage`, prepared in
/// `lang` as the tree and the dialogs prepare them, in the order of the document.
fn condition_labels(state: &AppState, lang: &str) -> Vec<String> {
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let model = store.model();
    let condition = model.class_id("Condition").expect("Condition");
    let classes: Vec<_> = model
        .classes()
        .iter()
        .filter(|c| !c.is_abstract() && model.is_subclass_of(c.id(), condition))
        .map(|c| c.id())
        .collect();
    let checked = app.context.app();
    let mut lookup = crate::labels::LabelLookup::new(&checked.labels, model, lang);
    let labels = crate::object_label::ObjectLabels::new(
        checked,
        model,
        ortelia_config::SetId::DEFAULT,
        classes,
        &mut lookup,
    );
    let constraint = model.class_id("Constraint").expect("Constraint");
    let name = model.class(constraint).attribute("name").expect("name");
    let root = store.root().expect("root");
    store
        .descendants(root)
        .into_iter()
        .filter(|&obj| store.class_of(obj) == constraint)
        .filter(|&obj| {
            matches!(store.get(obj, name), ortelia_model::value::Value::Str(n)
                if n == "bornes" || n == "cycleHeritage")
        })
        .flat_map(|obj| store.descendants(obj).into_iter().skip(1))
        .map(|obj| labels.text(store, obj))
        .collect()
}

/// Scenarios "Libellés d'une comparaison" and "Libellés en anglais" (`model-editor`).
#[test]
fn labels_of_the_conditions() {
    let (_dir, state) = metamodel_in_the_editor();
    let shown = condition_labels(&state, "fr");
    for label in [
        "Ou",
        "Comparer : upperBound = -1",
        "Comparer : lowerBound ≤ upperBound",
        "Non",
        "Cycle : superClass",
    ] {
        assert!(shown.iter().any(|l| l == label), "{label}: {shown:?}");
    }
    let shown = condition_labels(&state, "en");
    for label in ["Not", "Cycle: superClass", "Or", "Compare: upperBound = -1"] {
        assert!(shown.iter().any(|l| l == label), "{label}: {shown:?}");
    }
}

/// Scenario "Sévérité modifiée" (`model-editor`).
#[test]
fn severity_changed() {
    let (_dir, mut state) = metamodel_in_the_editor();
    unfold(&mut state, "Classe : Class");
    select(&mut state, "Contrainte : cycleHeritage");
    let severity = attr(&state, "Constraint", "severity");
    form_intent(
        &mut state,
        FormIntent::Set {
            attr: severity,
            value: OwnedValue::Enum(1),
        },
    );
    form_intent(&mut state, FormIntent::Apply);
    let constraint = shown(&state);
    let store = state.app.as_ref().expect("app").context.document().store();
    let model = store.model();
    let warning = model
        .enum_id("Severity")
        .map(|id| model.enum_type(id).literals()[1].clone());
    assert_eq!(warning.as_deref(), Some("WARNING"));
    assert_eq!(
        store.get(constraint, severity),
        ortelia_model::value::Value::Enum(1)
    );
}

// --- Menu bar ---

/// Scenarios "Barre de l'éditeur de modèles", "Séparateur du menu Fichier de l'éditeur"
/// (`menus`), "Langues placées par l'éditeur" (`ui-language`) and "Entrées actives à
/// l'ouverture" (`model-editor`).
#[test]
fn menu_bar_of_the_editor() {
    let state = open_editor();
    let bar = state.menu_bar().expect("menu");
    assert_eq!(
        outline(&bar),
        [
            "Fichier",
            "  Recharger le modèle",
            "  Recharger la configuration [off]",
            "  ---",
            "  Enregistrer (Ctrl+S) [off]",
            "  ---",
            "  Quitter",
            "Affichage",
            "  Mode design (Ctrl+Maj+D) [x]",
            "  Langue",
            "    Français *",
            "    English",
        ]
    );
    assert_eq!(entry_intent(&bar, "Enregistrer"), Intent::Save);
    assert_eq!(entry_intent(&bar, "Mode design"), Intent::ToggleDesign);
    assert_eq!(
        entry_intent(&bar, "English"),
        Intent::SetLanguage("en".to_owned())
    );
}

/// Scenarios "Barre en anglais" (`model-editor`) and "Libellé d'un menu" (`labels`).
#[test]
fn menu_bar_in_english() {
    let mut state = open_editor();
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[..10],
        [
            "File",
            "  Reload the model",
            "  Reload the configuration [off]",
            "  ---",
            "  Save (Ctrl+S) [off]",
            "  ---",
            "  Quit",
            "View",
            "  Design mode (Ctrl+Shift+D) [x]",
            "  Language"
        ]
    );
}

/// The `app.json` of a copy of `examples`, changed by `edit`.
pub(crate) fn edit_editor(dir: &TempDir, edit: impl FnOnce(&mut serde_json::Value)) -> PathBuf {
    let path = dir.path().join("model-editor/app.json");
    let mut app: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("JSON");
    edit(&mut app);
    std::fs::write(&path, serde_json::to_string_pretty(&app).expect("JSON")).expect("write");
    path
}

/// Scenario "Libellé d'un menu manquant" (`labels`).
#[test]
fn missing_label_of_a_menu() {
    let dir = examples_copy();
    let path = edit_editor(&dir, |app| {
        crate::test_support::remove_labels(app, "fr", &["menu-fichier"]);
    });
    let state = open_editor_at(&path);
    let missing = &state.app.as_ref().expect("app").missing_labels;
    assert_eq!(missing, &["menu-fichier"]);
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[0],
        "#menu-fichier#"
    );
}

/// Scenario "Littéral dans l'éditeur": the deletion alone, without submenu nor separator.
#[test]
fn menu_of_a_literal() {
    let mut state = open_editor();
    unfold(&mut state, "Énuméré : SituationFamiliale");
    assert_eq!(menu(&state, "CELIBATAIRE"), ["Supprimer"]);
}

/// Scenario "Action d'un sous-menu" (`actions`): the shortcut of an action placed in a submenu
/// of the context menu of the tree.
#[test]
fn shortcut_of_an_action_of_a_submenu() {
    let dir = examples_copy();
    let path = edit_editor(&dir, |app| {
        let actions = app["actions"]["items"].as_array_mut().expect("actions");
        let action = actions
            .iter_mut()
            .find(|a| a["id"] == "nouvel-attribut")
            .expect("nouvel-attribut");
        action["shortcut"] = "Ctrl+Shift+A".into();
        let menu =
            &mut app["window"]["content"]["children"][0]["children"][0]["widget"]["contextMenu"];
        *menu = serde_json::json!([{ "_type_": "Menu", "label": "menu-affichage", "entries": menu.take() }]);
    });
    let mut state = open_editor_at(&path);
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    let shortcuts = state.shortcuts(TREE);
    let shortcut = shortcuts
        .iter()
        .find(|s| s.action == "nouvel-attribut")
        .expect("shortcut of nouvel-attribut");
    assert!(shortcut.shortcut.ctrl && shortcut.shortcut.shift);
    let before = attributes_in(&model_file(&dir), "Personne").len();
    select(&mut state, "Classe : Personne");
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: "nouvel-attribut".into(),
    });
    state.prepare();
    state.dispatch(Intent::Save);
    assert_eq!(
        attributes_in(&model_file(&dir), "Personne").len(),
        before + 1
    );
}

// --- Default values (specification `default-values`, delta of `model-editor`) ---

/// Runs the action `action` of the tree on the node `label`; the form shows the object created.
pub(crate) fn create_in(state: &mut AppState, label: &str, action: &str) {
    select(state, label);
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: action.into(),
    });
    state.prepare();
}

/// Scenario "Attribut créé dans l'éditeur".
#[test]
fn attribute_created_with_defaults() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvel-attribut");
    assert_eq!(value(&state, "Borne inférieure"), text("0"));
    assert_eq!(value(&state, "Borne supérieure"), text("1"));
    assert_eq!(value(&state, "Identifiant"), FieldValue::Check(Some(false)));
    assert_eq!(value(&state, "Nom"), text(""));
    assert_eq!(link_value(&state, "Type"), "");
}

/// Scenario "Contrainte créée dans l'éditeur".
#[test]
fn constraint_created_with_defaults() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvelle-contrainte");
    assert_eq!(
        value(&state, "Sévérité"),
        FieldValue::Choice {
            selected: Some(0),
            text: "Erreur".to_owned()
        }
    );
}

/// Scenario "Référence créée ordonnée".
#[test]
fn reference_created_ordered() {
    let mut state = open_editor();
    create_in(&mut state, "Classe : Personne", "nouvelle-reference");
    assert_eq!(value(&state, "Ordonnée"), FieldValue::Check(Some(true)));
}

/// A class created is not abstract.
#[test]
fn class_created_with_defaults() {
    let mut state = open_editor();
    create_in(&mut state, "Package : annuaire", "nouvelle-classe");
    assert_eq!(value(&state, "Abstraite"), FieldValue::Check(Some(false)));
}

/// Scenario "Valeurs écrites dans le fichier du modèle".
#[test]
fn reference_created_saved_with_defaults() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    create_in(&mut state, "Classe : Personne", "nouvelle-reference");
    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let references = references_in(&model_file(&dir), "Personne");
    assert_eq!(
        references.last(),
        Some(&serde_json::json!({
            "lowerBound": 0,
            "upperBound": 1,
            "containment": true,
            "ordered": true
        }))
    );
}

// --- The form of a data type ---

/// The labels of the cells shown of the form of the editor (see [`shown_labels`]).
fn editor_labels(state: &AppState) -> Vec<String> {
    shown_labels(&form(state, FORM))
}

const STRING_FORM: [&str; 6] = [
    "Nom",
    "Type de base",
    "[Chaîne]",
    "Motif",
    "Longueur minimale",
    "Longueur maximale",
];

const NUMBER_FORM: [&str; 5] = ["Nom", "Type de base", "[Nombre]", "Minimum", "Maximum"];

/// Scenarios "Type de donnée de base String", "Type de base changé avant Appliquer" and "Type
/// de base sans facette".
#[test]
fn form_of_a_data_type() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    assert_eq!(editor_labels(&state), STRING_FORM);
    choose(&mut state, "Type de base", "Type de base : Int");
    assert!(form(&state, FORM).modified(), "not applied");
    assert_eq!(editor_labels(&state), NUMBER_FORM);
    choose(&mut state, "Type de base", "Type de base : Float");
    assert_eq!(editor_labels(&state), NUMBER_FORM);
    choose(&mut state, "Type de base", "Type de base : Boolean");
    assert_eq!(editor_labels(&state), ["Nom", "Type de base"]);
}

/// Scenario "Facette sans objet gardée visible": a pattern keeps the group `Chaîne` shown
/// for an `Int`, with its value.
#[test]
fn facet_without_object_stays_shown() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    let pattern = attr(&state, "DataType", "pattern");
    type_and_leave(&mut state, pattern, "^[A-Z]");
    choose(&mut state, "Type de base", "Type de base : Int");
    assert_eq!(
        editor_labels(&state),
        [
            "Nom",
            "Type de base",
            "[Chaîne]",
            "Motif",
            "Longueur minimale",
            "Longueur maximale",
            "[Nombre]",
            "Minimum",
            "Maximum"
        ]
    );
    let shown = form(&state, FORM);
    let field = shown.field(pattern).expect("pattern field");
    assert_eq!(shown.value(field), text("^[A-Z]"));
}

/// Scenario "Titres en anglais".
#[test]
fn titles_of_the_groups_in_english() {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert!(editor_labels(&state).contains(&"[Text]".to_owned()));
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    choose(&mut state, "Type de base", "Type de base : Int");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let labels = editor_labels(&state);
    assert!(labels.contains(&"[Number]".to_owned()), "{labels:?}");
    assert!(!labels.contains(&"[Text]".to_owned()), "{labels:?}");
}

// --- The facets of a data type, checked against its base type ---

/// The editor with `TexteLong` selected.
fn data_type_selected() -> AppState {
    let mut state = open_editor();
    select(&mut state, "Type de donnée : TexteLong");
    state
}

/// Types `text` in the facet `facet` of the data type shown, then leaves the field.
fn type_facet(state: &mut AppState, facet: &str, text: &str) {
    let attr = attr(state, "DataType", facet);
    type_and_leave(state, attr, text);
}

/// The names of the constraint problems of the document, with their severity.
fn facet_problems(state: &AppState) -> Vec<(String, Severity)> {
    constraint_problems(state)
        .into_iter()
        .map(|(_, name, severity)| (name, severity))
        .collect()
}

/// Scenarios "Motif d'un texte" and "Minimum d'un décimal" (`metamodel`): a facet admitted by
/// the base type gives no problem.
#[test]
fn facets_admitted_by_the_base_type() {
    let mut state = data_type_selected();
    type_facet(&mut state, "pattern", "^[A-Z]");
    type_facet(&mut state, "maxLength", "5");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(facet_problems(&state), []);

    let mut state = data_type_selected();
    choose(&mut state, "Type de base", "Type de base : Float");
    type_facet(&mut state, "min", "1.5");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(facet_problems(&state), []);
}

/// Scenarios "Motif d'un entier" (`metamodel` and `model-editor`): a warning on the field
/// `Motif`, in the banner and in the tree.
#[test]
fn pattern_of_an_integer() {
    let mut state = data_type_selected();
    type_facet(&mut state, "pattern", "^[A-Z]");
    choose(&mut state, "Type de base", "Type de base : Int");
    form_intent(&mut state, FormIntent::Apply);
    let data_type = shown(&state);
    assert_eq!(
        constraint_problems(&state),
        [(data_type, "facetteMotif".to_owned(), Severity::Warning)]
    );
    let pattern = attr(&state, "DataType", "pattern");
    let problem = problems(&state)
        .into_iter()
        .find(|p| {
            matches!(
                p.kind,
                ortelia_model::validation::ProblemKind::Constraint { .. }
            )
        })
        .expect("facetteMotif");
    let base_type =
        ortelia_model::validation::Feature::Reference(reference(&state, "DataType", "baseType"));
    assert_eq!(
        problem.features(),
        [
            ortelia_model::validation::Feature::Attribute(pattern),
            base_type
        ]
    );
    let shown_form = form(&state, FORM);
    let field = shown_form.field(pattern).expect("Motif");
    let lines = shown_form.field_problems(field).expect("problems").lines;
    assert_eq!(lines, ["Un motif ne s'applique qu'au type de base String."]);
    let lines = shown_form
        .link_problems(link_cell(&state, "Type de base"))
        .expect("problems")
        .lines;
    assert_eq!(lines, ["Un motif ne s'applique qu'au type de base String."]);
    assert_eq!(
        shown_form.problems().expect("banner").summary,
        "⚠ 1 avertissement"
    );
    assert!(
        marked_with(&state, Severity::Warning).contains(&"Type de donnée : TexteLong".to_owned())
    );
}

/// Scenario "Minimum d'une date" (`metamodel`).
#[test]
fn bounds_of_a_date() {
    let mut state = data_type_selected();
    choose(&mut state, "Type de base", "Type de base : Int");
    type_facet(&mut state, "min", "1");
    type_facet(&mut state, "max", "9");
    choose(&mut state, "Type de base", "Type de base : Date");
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(
        facet_problems(&state),
        [
            ("facetteMin".to_owned(), Severity::Warning),
            ("facetteMax".to_owned(), Severity::Warning)
        ]
    );
}

/// Scenario "Valeur parmi à travers une référence" (`conditions`): `facetteMin` and
/// `facetteMax` test `baseType.name` among `Int` and `Float`, through the reference to the base
/// type; a date is warned by `bounds_of_a_date`.
#[test]
fn bounds_of_numbers() {
    for base_type in ["Type de base : Int", "Type de base : Float"] {
        let mut state = data_type_selected();
        choose(&mut state, "Type de base", base_type);
        type_facet(&mut state, "min", "1");
        type_facet(&mut state, "max", "9");
        form_intent(&mut state, FormIntent::Apply);
        assert_eq!(facet_problems(&state), [], "{base_type}");
    }
}

// --- Choice dialogs (`boite-de-choix`) ---

/// Scenarios "Propriétés d'un type de donnée", and "Chemin d'une comparaison" (opening) and
/// "Propriétés héritées" (`object-chooser`): the dialog of the path of `facetteMotif`, titled by
/// the field, has for root `DataType`, unfolded; the properties of `Type` come first, without a
/// row for `Type`; `baseType` has only `name`.
#[test]
fn properties_of_a_data_type() {
    let (_dir, state) = chooser_tests::pattern_dialog();
    let dialog = state.chooser().expect("a dialog");
    assert_eq!(dialog.title(), "Chemin");
    let root = dialog.node(0).expect("the root");
    assert!(root.expanded && root.depth == 0);
    assert_eq!(chooser_tests::rows(&state)[0], "DataType");
    assert_eq!(
        chooser_tests::children_of(&state, 0),
        [
            "name",
            "pattern",
            "min",
            "max",
            "minLength",
            "maxLength",
            "baseType"
        ]
    );
    let base_type = chooser_tests::row_at(&state, &["baseType"]);
    assert_eq!(chooser_tests::children_of(&state, base_type), ["name"]);
}

/// Scenario "Arbre de la fenêtre inchangé": the sets of the dialogs leave the tree of the window
/// as it was: the children of `Personne` are its attributes.
#[test]
fn tree_of_the_window_unchanged() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Personne");
    let personne = row(&state, "Classe : Personne");
    let children: Vec<String> = {
        let tree = tree(&state);
        let depth = tree.depth(personne);
        (personne + 1..tree.row_count())
            .take_while(|&r| tree.depth(r) > depth)
            .map(|r| tree.label(r).to_owned())
            .collect()
    };
    let text =
        std::fs::read_to_string(examples().join("annuaire/annuaire.model.json")).expect("read");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let personne = file["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == "Personne")
        .expect("Personne");
    let attributes = personne["attributes"].as_array().expect("attributes").len();
    assert!(personne.get("superClass").is_none() && personne.get("references").is_none());
    assert_eq!(children.len(), attributes, "{children:?}");
    assert!(
        children.iter().all(|c| c.starts_with("Attribut ")),
        "{children:?}"
    );
}

/// Scenario "Chemin d'un cycle": `superClass` selected, chosen and without child; `name` cannot
/// be chosen.
#[test]
fn path_of_a_cycle() {
    let (_dir, mut state) = chooser_tests::metamodel_editor(|_| {});
    chooser_tests::select_constraint(&mut state, "Class", "cycleHeritage");
    chooser_tests::open_from_row(&mut state, "Cycle", 0, "Chemin");
    assert_eq!(
        chooser_tests::selected(&state),
        Some(vec!["superClass".to_owned()])
    );
    let dialog = state.chooser().expect("a dialog");
    let super_class = chooser_tests::row_at(&state, &["superClass"]);
    assert!(dialog.selectable(super_class));
    assert!(!dialog.node(super_class).expect("a row").expandable);
    assert!(!dialog.selectable(chooser_tests::row_at(&state, &["name"])));
}

/// Scenario "Attribut d'un `Unique`": `name` selected and chosen; `packages` and `classes`
/// cannot be.
#[test]
fn attribute_of_a_unique() {
    let (_dir, mut state) = chooser_tests::metamodel_editor(|_| {});
    chooser_tests::select_constraint(&mut state, "Package", "packageUnique");
    chooser_tests::open_from_row(&mut state, "Unique", 0, "Chemin");
    assert_eq!(
        chooser_tests::selected(&state),
        Some(vec!["name".to_owned()])
    );
    let dialog = state.chooser().expect("a dialog");
    assert!(dialog.selectable(chooser_tests::row_at(&state, &["name"])));
    for name in ["packages", "classes"] {
        assert!(
            !dialog.selectable(chooser_tests::row_at(&state, &[name])),
            "{name}"
        );
    }
}

/// Opens the dialog of the super class of the class shown.
fn open_super_class_dialog(state: &mut AppState) {
    let button = form(state, FORM)
        .link_chooser(chooser_tests::link_cell(state, "Super-classe"))
        .expect("a chooser button");
    state.dispatch(form(state, FORM).chooser_intent(&button));
    state.prepare();
    assert!(state.chooser().is_some());
}

/// Scenarios "Super-classe choisie dans l'arbre" and "Package non choisissable": the package
/// `annuaire` cannot be chosen; the class `Annuaire` chosen, then applied, is the super class of
/// `Personne`.
#[test]
fn super_class_chosen_in_the_tree() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    open_super_class_dialog(&mut state);
    // The dialog starts at the workspace: the model edited, then the models imported.
    chooser_tests::toggle(&mut state, &["[Model]"]);
    chooser_tests::click(&mut state, &["[Model]", "annuaire"]);
    assert!(!state.chooser().expect("a dialog").can_choose());
    chooser_tests::toggle(&mut state, &["[Model]", "annuaire"]);
    chooser_tests::click(&mut state, &["[Model]", "annuaire", "Annuaire"]);
    chooser_tests::apply_intent(&mut state, ChooserIntent::Choose);
    assert!(state.chooser().is_none());
    form_intent(&mut state, FormIntent::Apply);
    assert_eq!(list_value(&state, "Super-classe").text, "Classe : Annuaire");
    let app = state.app.as_ref().expect("app");
    let store = app.context.document().store();
    let model = store.model();
    let class = model.class_id("Class").expect("Class");
    let super_class = model
        .class(class)
        .reference("superClass")
        .expect("superClass");
    let personne = shown(&state);
    let Some(ortelia_model::store::LinkRef::Object(target)) = store.link(personne, super_class)
    else {
        panic!("a super class");
    };
    assert_eq!(store.identifier_of(target), Some("Annuaire"));
}

/// Scenario "Chemin pointé choisi et enregistré": `pattern` chosen in the dialog for the
/// comparison of `facetteMotif`, applied, saved; the file written has this path, and compiles.
#[test]
fn dotted_path_chosen_and_saved() {
    let (dir, mut state) = chooser_tests::pattern_dialog();
    chooser_tests::click(&mut state, &["pattern"]);
    chooser_tests::apply_intent(&mut state, ChooserIntent::Choose);
    form_intent(&mut state, FormIntent::Apply);
    state.dispatch(Intent::Save);
    state.prepare();
    let text = std::fs::read_to_string(dir.path().join("model-editor/metamodel.model.json"))
        .expect("the model written");
    Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let data_type = file["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == "DataType")
        .expect("DataType");
    let constraint = data_type["constraints"]
        .as_array()
        .expect("constraints")
        .iter()
        .find(|c| c["name"] == "facetteMotif")
        .expect("facetteMotif");
    let compare = &constraint["condition"]["conditions"][1];
    assert_eq!(compare["_type_"], "Compare");
    assert_eq!(compare["path"], "pattern");
}

/// Runs the action `action` of the tree on its selection.
fn tree_action(state: &mut AppState, action: &str) {
    state.dispatch(Intent::Action {
        view: TREE.into(),
        action: action.into(),
    });
    state.prepare();
}

/// Gives the name `name` to the object shown by the form, of class `class`, and applies.
fn name_shown(state: &mut AppState, class: &str, name: &str) {
    let attr = attr(state, class, "name");
    type_and_leave(state, attr, name);
    form_intent(state, FormIntent::Apply);
}

/// Scenarios "Deux classes Personne" (`model-editor`) and "Libellé qualifié par un homonyme"
/// (`object-references`).
#[test]
fn two_classes_personne() {
    let dir = examples_copy();
    let mut state = open_editor_at(&dir.path().join("model-editor/app.json"));
    // A package `rh`, a class `Personne` in it, then a reference of this class: each created
    // object is selected, and shown by the form.
    select(&mut state, "Modèle");
    tree_action(&mut state, "nouveau-package-du-modele");
    name_shown(&mut state, "Package", "rh");
    tree_action(&mut state, "nouvelle-classe");
    name_shown(&mut state, "Class", "Personne");
    tree_action(&mut state, "nouvelle-reference");
    let name = attr(&state, "Reference", "name");
    type_and_leave(&mut state, name, "collegue");
    // The two classes have the same label: that of `rh` comes after, in the order of the
    // document.
    let intent = {
        let shown = form(&state, FORM);
        let cell = link_cell(&state, "Type");
        let entries = shown.link_candidates(cell);
        let personnes: Vec<_> = entries
            .iter()
            .filter(|e| e.text == "Classe : Personne")
            .collect();
        assert_eq!(personnes.len(), 2, "{entries:?}");
        shown
            .link_intent(cell, personnes[1].target)
            .expect("intent")
    };
    state.dispatch(intent);
    state.prepare();
    form_intent(&mut state, FormIntent::Apply);

    assert_eq!(problems(&state), []);
    let shown = labels(&state);
    assert!(
        shown
            .iter()
            .any(|l| l == "Référence collegue : rh.Personne"),
        "{shown:?}"
    );
    if !shown
        .iter()
        .any(|l| l == "Référence personnes : annuaire.Personne")
    {
        unfold(&mut state, "Classe : Annuaire");
    }
    let shown = labels(&state);
    assert!(
        shown
            .iter()
            .any(|l| l == "Référence personnes : annuaire.Personne"),
        "{shown:?}"
    );

    state.dispatch(Intent::Save);
    assert!(!state.is_modified());
    let file = model_file(&dir);
    assert_eq!(
        reference_in(&file, "Annuaire", "personnes")["type"],
        "annuaire.Personne"
    );
    let text = std::fs::read_to_string(&file).expect("read");
    let model = Model::compile(&[ModelFile::parse(&text).expect("parse")]).expect("compile");
    let rh = model.find_class("rh.Personne").expect("rh.Personne");
    let collegue = model.class(rh).reference("collegue").expect("collegue");
    assert_eq!(model.reference(collegue).target(), rh);
}

/// Scenario "Ouverture de l'éditeur d'essai" (`model-editor`).
#[test]
fn test_editor_opened() {
    let dir = test_editor_copy();
    let state = open_editor_at(&dir.path().join("model-editor/app.json"));
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.validation_count(), None);
    assert_eq!(
        outline(&state.menu_bar().expect("menu"))[..9],
        [
            "Fichier",
            "  Nouveau modèle (Ctrl+N)",
            "  Ouvrir un modèle… (Ctrl+O)",
            "  Recharger le modèle",
            "  ---",
            "  Enregistrer (Ctrl+S) [off]",
            "  Enregistrer sous… (Ctrl+Maj+S)",
            "  ---",
            "  Quitter",
        ]
    );
}
