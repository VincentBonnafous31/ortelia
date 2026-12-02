//! Tests of the application of the model editor, `examples/model-editor` (specification
//! `model-editor`): its opening in each language, its tree, its form, its menus, and the model
//! saved. Opened without session state; the tests that save work on a copy of `examples` in a
//! temporary folder.

use std::path::{Path, PathBuf};

use ortelia_model::metamodel::{Model, ModelFile};
use tempfile::TempDir;

use super::*;
use crate::test_support::{examples, form, layout};
use crate::tree::tests::{labels, row, toggle, tree, tree_intent};

const TREE: &str = "arbre";
const FORM: &str = "proprietes";

/// The editor of `examples/model-editor`, opened and prepared.
fn open_editor() -> AppState {
    open_editor_at(&examples().join("model-editor/app.json"))
}

fn open_editor_at(app: &Path) -> AppState {
    let mut state = AppState::open(app);
    state.prepare();
    state
}

/// A copy of the editor and of the model it edits, in a temporary folder that keeps the places
/// of `examples`: `model-editor/` and `annuaire/annuaire.model.json`.
fn examples_copy() -> TempDir {
    let dir = tempfile::tempdir().expect("temporary folder");
    for (folder, file) in [
        ("model-editor", "app.json"),
        ("model-editor", "metamodel.model.json"),
        ("annuaire", "annuaire.model.json"),
    ] {
        std::fs::create_dir_all(dir.path().join(folder)).expect("folder");
        std::fs::copy(
            examples().join(folder).join(file),
            dir.path().join(folder).join(file),
        )
        .expect("copy");
    }
    dir
}

/// The model file edited in a copy of `examples`.
fn model_file(dir: &TempDir) -> PathBuf {
    dir.path().join("annuaire/annuaire.model.json")
}

/// Unfolds the node `label` of the tree.
fn unfold(state: &mut AppState, label: &str) {
    let row = row(state, label);
    assert!(!tree(state).expanded(row), "{label} already unfolded");
    toggle(state, label);
}

/// Clicks on the node `label` of the tree: the form shows its object.
fn select(state: &mut AppState, label: &str) {
    let row = row(state, label);
    tree_intent(
        state,
        TreeIntent::ClickRow {
            row,
            toggle: false,
            range: false,
        },
    );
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

fn field_labels(state: &AppState) -> Vec<String> {
    let shown = form(state, FORM);
    fields(shown.form().expect("a form"))
        .into_iter()
        .map(|(label, _)| label.to_owned())
        .collect()
}

/// The field of label `label` of the form.
fn field<'a>(state: &'a AppState, label: &str) -> &'a FieldCell {
    let shown = form(state, FORM);
    fields(shown.form().expect("a form"))
        .into_iter()
        .find_map(|(l, field)| (l == label).then_some(field))
        .unwrap_or_else(|| panic!("no field {label}"))
}

/// The value shown by the field of label `label`.
fn value(state: &AppState, label: &str) -> FieldValue {
    form(state, FORM).value(field(state, label))
}

fn text(text: &str) -> FieldValue {
    FieldValue::Text(text.to_owned())
}

/// The attribute `name` of the class `class` of the metamodel, inherited ones included.
fn attr(state: &AppState, class: &str, name: &str) -> AttrId {
    let model = state.app.as_ref().expect("app").context.document().model();
    let class = model.class_id(class).expect(class);
    model.class(class).attribute(name).expect(name)
}

fn form_intent(state: &mut AppState, intent: FormIntent) {
    state.dispatch(Intent::form(FORM, intent));
    state.prepare();
}

/// Types `text` in the field of the attribute `attr`, then leaves the field.
fn type_and_leave(state: &mut AppState, attr: AttrId, text: &str) {
    form_intent(
        state,
        FormIntent::Type {
            attr,
            text: text.to_owned(),
        },
    );
    form_intent(state, FormIntent::Commit { attr });
}

/// The labels of the context menu of a right click on the node `label`.
fn menu(state: &AppState, label: &str) -> Vec<String> {
    state
        .context_menu(TREE, Some(row(state, label)))
        .into_iter()
        .map(|item| item.label.to_owned())
        .collect()
}

// --- Opening ---

/// Scenario "Ouverture en français".
#[test]
fn opening_in_french() {
    let state = open_editor();
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    assert!(state.warnings.is_empty(), "{:?}", state.warnings);
    assert_eq!(state.status_bar(), None);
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
    assert_eq!(state.window().title, "Model editor");
}

/// Scenario "Source hors du dossier de l'application" (`app-config`).
#[test]
fn source_outside_the_folder_of_the_application() {
    let state = open_editor();
    let context = &state.app.as_ref().expect("app").context;
    let [source] = context.sources() else {
        panic!("one source")
    };
    assert_eq!(source.id, "modele");
    assert_eq!(
        std::fs::canonicalize(&source.file).expect("file"),
        std::fs::canonicalize(examples().join("annuaire/annuaire.model.json")).expect("file")
    );
    assert!(matches!(source.status, SourceStatus::Loaded { .. }));
}

/// Scenario "Deux vues".
#[test]
fn two_views() {
    let state = open_editor();
    let views: Vec<&str> = layout(&state).views().iter().map(|v| v.id()).collect();
    assert_eq!(views, [TREE, FORM]);
    assert!(matches!(state.view(TREE), Some(ViewRef::Tree(_))));
    assert_eq!(form(&state, FORM).object(), None);
}

// --- Tree ---

/// Scenario "Deux premiers niveaux".
#[test]
fn first_two_levels() {
    let state = open_editor();
    assert_eq!(
        labels(&state),
        [
            "Modèle",
            "Package : annuaire",
            "Classe : Racine",
            "Classe : Annuaire",
            "Classe : Personne",
            "Énuméré : SituationFamiliale",
            "Type de donnée : TexteLong",
        ]
    );
    let tree = tree(&state);
    for row in 2..tree.row_count() {
        assert!(!tree.expanded(row), "{}", tree.label(row));
        assert_eq!(tree.depth(row), 2);
    }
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
    assert_eq!(labels(&state)[1], "Package : annuaire");
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    assert_eq!(labels(&state)[1], "Package: annuaire");
    assert!(labels(&state).iter().any(|l| l == "Class: Personne"));
    assert_eq!(labels(&state)[0], "Model");
}

// --- Form ---

/// Scenario "Classe sélectionnée".
#[test]
fn class_selected() {
    let mut state = open_editor();
    select(&mut state, "Classe : Personne");
    assert_eq!(field_labels(&state), ["Nom", "Super-classe", "Abstraite"]);
    assert_eq!(value(&state, "Nom"), text("Personne"));
}

/// Scenario "Référence sélectionnée": the fields of `Feature`, then those of `Reference`.
#[test]
fn reference_selected() {
    let mut state = open_editor();
    unfold(&mut state, "Classe : Annuaire");
    select(&mut state, "Référence personnes : Personne");
    assert_eq!(
        field_labels(&state),
        ["Nom", "Borne inférieure", "Borne supérieure", "Type"]
    );
    assert_eq!(value(&state, "Nom"), text("personnes"));
    assert_eq!(value(&state, "Borne supérieure"), text("*"));
    assert_eq!(value(&state, "Type"), text("Personne"));
}

/// Scenario "Racine sélectionnée".
#[test]
fn root_selected() {
    let mut state = open_editor();
    select(&mut state, "Modèle");
    let shown = form(&state, FORM);
    assert!(shown.editable());
    assert_eq!(value(&state, "Version du format"), text("0.2"));
    assert!(!shown.field_editable(field(&state, "Version du format")));
}

// --- Menus ---

/// Scenario "Menu d'une classe".
#[test]
fn menu_of_a_class() {
    let state = open_editor();
    assert_eq!(
        menu(&state, "Classe : Personne"),
        [
            "Nouvel attribut",
            "Nouvelle référence",
            "Nouvelle contrainte",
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
            "Supprimer"
        ]
    );
}

/// Scenario "Menu de la racine".
#[test]
fn menu_of_the_root() {
    let state = open_editor();
    assert_eq!(menu(&state, "Modèle"), ["Nouveau package"]);
}

// --- Saving (on a copy of `examples`) ---

/// The attributes of the class `class` in the model file `file`, as JSON.
fn attributes_in(file: &Path, class: &str) -> Vec<serde_json::Value> {
    let text = std::fs::read_to_string(file).expect("read");
    let model: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    model["packages"][0]["classes"]
        .as_array()
        .expect("classes")
        .iter()
        .find(|c| c["name"] == class)
        .unwrap_or_else(|| panic!("no class {class}"))["attributes"]
        .as_array()
        .expect("attributes")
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
