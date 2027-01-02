//! Tests of the preview (specification `model-preview`, deltas of `design-mode`,
//! `unsaved-changes` and `ui-texts`), on copies of the directory.
//!
//! Two applications: the directory of `test-data/`, whose `app.json` cites the attributes, and
//! one whose `app.json` cites only the list of the persons, so that a renaming is followed.

use std::fs;
use std::path::Path;

use ortelia_model::store::Position;
use ortelia_model::value::{OwnedValue, Value, Values};
use tempfile::TempDir;

use super::*;
use crate::test_support::{
    click, directory_copy, folder, form, name_of, open_dir, person, selected_names, shown_labels,
    table, test_file,
};
use crate::{FormIntent, Intent, TableIntent, TreeIntent, ViewRef};

const PERSONS: &str = "personnes.json";
const MODEL: &str = "annuaire.model.json";

/// An application of the persons whose `app.json` names no attribute: a tree, a table and a
/// form, all deduced from the model, and the action Recharger in its menu bar.
fn plain() -> (TempDir, AppState) {
    let view = |id: &str, widget: &str| {
        format!(r#"{{ "_type_": "View", "id": "{id}", "weight": 1, "widget": {{ {widget} }} }}"#)
    };
    let channel = r#""send": "personne", "receive": ["personne"]"#;
    let app = format!(
        r#"{{ "formatVersion": "0.73", "id": "plain", "name": "Plain", "presentations": {{}}, "icons": {{}}, "styles": {{}}, "labels": {{ "languages": [{{ "code": "fr" }}] }},
            "model": {{ "file": "{MODEL}", "root": "Racine" }},
            "sources": [ {{ "_type_": "File", "id": "personnes", "format": "json",
                "file": "{PERSONS}", "target": "/annuaire/personnes" }} ],
            "channels": [ {{ "id": "personne" }} ],
            "actions": {{ "items": [ {{ "_type_": "ReloadSource", "id": "recharger", "source": "personnes" }} ] }},
            "window": {{
                "menu": [ {{ "_type_": "Menu", "label": "menu-fichier", "entries": [
                    {{ "_type_": "Item", "action": "recharger" }} ] }} ],
                "content": {{ "_type_": "Split", "id": "s", "direction": "horizontal",
                    "children": [
                    {},
                    {},
                    {} ] }} }} }}"#,
        view(
            "arbre",
            &format!(r#""_type_": "Tree", "data": "/", "expandLevels": 1, {channel}"#)
        ),
        view(
            "table",
            &format!(r#""_type_": "Table", "data": "/annuaire/personnes", {channel}"#)
        ),
        view("form", r#""_type_": "Form", "receive": ["personne"]"#),
    );
    let dir = folder(&[
        ("app.json", &app),
        (MODEL, &test_file("annuaire/annuaire.model.json")),
        (PERSONS, &test_file("annuaire/personnes.json")),
    ]);
    let state = enter(&dir);
    (dir, state)
}

/// The directory of `test-data/`, in design mode.
fn directory() -> (TempDir, AppState) {
    let dir = directory_copy();
    let state = enter(&dir);
    (dir, state)
}

fn enter(dir: &TempDir) -> AppState {
    let mut state = open_dir(dir);
    assert!(state.dialog().is_none(), "{:?}", state.open_errors());
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "design mode");
    assert_eq!(state.preview_stale(), None);
    state
}

fn editor(state: &mut AppState) -> &mut AppState {
    &mut state.design.as_mut().expect("design mode").state
}

fn in_design(intent: Intent) -> Intent {
    Intent::Design(Box::new(intent))
}

fn read(dir: &TempDir, file: &str) -> String {
    fs::read_to_string(dir.path().join(file)).expect("read")
}

/// The object of the class `class` of the metamodel named `name` in the models edited.
fn element(state: &AppState, class: &str, name: &str) -> ObjectId {
    let editor = state.design().expect("design mode").app.as_ref();
    let document = editor.expect("opened").context.document();
    let store = document.store();
    store
        .descendants(document.root())
        .into_iter()
        .find(|&obj| {
            let def = store.model().class(store.class_of(obj));
            def.name() == class
                && def
                    .attribute("name")
                    .is_some_and(|name_attr| store.get(obj, name_attr) == Value::Str(name))
        })
        .unwrap_or_else(|| panic!("{class} {name}"))
}

/// Changes the models edited in one transaction, as an Appliquer of the window of design does.
fn edit_model(state: &mut AppState, change: impl FnOnce(&mut ortelia_model::document::Document)) {
    editor(state).change_document(change);
    // Any intent of the window of design ends as Appliquer.
    state.dispatch(in_design(Intent::CloseDialog));
}

fn rename(state: &mut AppState, class: &str, name: &str, new_name: &str) {
    let obj = element(state, class, name);
    edit_model(state, |document| {
        let def = document.model().clone();
        let attr = def.class(document.store().class_of(obj)).attribute("name");
        (document.edit())
            .set(obj, attr.expect("name"), Value::Str(new_name))
            .expect("set");
    });
}

fn delete(state: &mut AppState, class: &str, name: &str) {
    let obj = element(state, class, name);
    edit_model(state, |document| {
        document.edit().delete(obj).expect("delete")
    });
}

/// Gives the attribute `name` the type `type_name`, a base type.
fn retype(state: &mut AppState, name: &str, type_name: &str) {
    let obj = element(state, "Attribute", name);
    let target = element(state, "BaseType", type_name);
    edit_model(state, |document| {
        let model = document.model().clone();
        let reference = model
            .class(document.store().class_of(obj))
            .reference("type")
            .expect("type");
        (document.edit())
            .set_link(obj, reference, Some(target))
            .expect("set");
    });
}

/// Adds an attribute of type `String` to `Personne`; without `name`, it is an error.
fn add_attribute(state: &mut AppState, name: Option<&str>) {
    let class = element(state, "Class", "Personne");
    let target = element(state, "BaseType", "String");
    edit_model(state, |document| {
        let model = document.model().clone();
        let holder = model.class(model.class_id("Class").expect("Class"));
        let attribute = model.class_id("Attribute").expect("Attribute");
        let def = model.class(attribute);
        let mut edit = document.edit();
        let obj = edit
            .create_child(
                class,
                holder.reference("attributes").expect("attributes"),
                Position::End,
                attribute,
            )
            .expect("attribute");
        edit.set_link(obj, def.reference("type").expect("type"), Some(target))
            .expect("type");
        if let Some(name) = name {
            edit.set(obj, def.attribute("name").expect("name"), Value::Str(name))
                .expect("name");
        }
    });
}

/// The model the application runs with has the attribute `name` in `Personne`.
fn has_attribute(state: &AppState, name: &str) -> bool {
    let app = state.app.as_ref().expect("opened");
    let model = app.context.model();
    let class = model.class_id("Personne").expect("Personne");
    model.class(class).attribute(name).is_some()
}

/// The value of the attribute `attr` of the person `name`, as a text of the data files.
fn value(state: &AppState, name: &str, attr: &str) -> Option<String> {
    let store = state
        .app
        .as_ref()
        .expect("opened")
        .context
        .document()
        .store();
    let obj = person(state, name);
    let def = store.model().class(store.class_of(obj)).attribute(attr);
    ortelia_model::value::canonical_text(&store.get(obj, def.expect("attribute")))
}

/// Gives `attr` of the person `name` the value `text`, as an Appliquer of the main window.
fn set_value(state: &mut AppState, name: &str, attr: &str, text: &str) {
    let obj = person(state, name);
    state.change_document(|document| {
        let model = document.model().clone();
        let class = document.store().class_of(obj);
        let attr = model.class(class).attribute(attr).expect("attribute");
        (document.edit())
            .set(obj, attr, Value::Str(text))
            .expect("set");
    });
    state.dispatch(Intent::CloseDialog);
}

/// Types a first name for the person shown by the form `view`, without applying it.
fn type_first_name(state: &mut AppState, view: &str, text: &str) {
    let app = state.app.as_ref().expect("opened");
    let model = app.context.model();
    let class = model.class(model.class_id("Personne").expect("Personne"));
    let attr = class.attribute("prenom").expect("prenom");
    let intent = FormIntent::Type {
        attr,
        text: text.to_owned(),
        format: None,
    };
    state.dispatch(Intent::form(view, intent));
    assert!(form(state, view).modified());
}

/// Scenarios "Attribut ajouté" and "Ajout sans effet sur les données".
#[test]
fn attribute_added() {
    let (_dir, mut state) = plain();
    click(&mut state, "table", "Dupont");
    add_attribute(&mut state, Some("surnom"));
    assert!(has_attribute(&state, "surnom"));
    let labels = shown_labels(&form(&state, "form"));
    assert!(labels.iter().any(|l| l.contains("surnom")), "{labels:?}");
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Marie"));
    assert_eq!(value(&state, "Dupont", "surnom"), None);
    assert!(!state.is_modified());
    assert!(!state.window().title.starts_with('*'));
}

/// Scenario "Saisie non appliquée du modèle": the typing changes no document.
#[test]
fn typing_in_the_window_of_design() {
    let (_dir, mut state) = plain();
    let before = Arc::clone(state.app.as_ref().expect("opened").context.model());
    let design = editor(&mut state);
    design.prepare();
    crate::tests::model_editor::select(design, "Classe : Personne");
    let name = crate::tests::model_editor::attr(design, "Class", "name");
    let typed = FormIntent::Type {
        attr: name,
        text: "Individu".to_owned(),
        format: None,
    };
    state.dispatch(in_design(Intent::form("proprietes", typed)));
    assert!(form(state.design().expect("design"), "proprietes").modified());
    let after = state.app.as_ref().expect("opened").context.model();
    assert!(Arc::ptr_eq(&before, after));
}

/// Scenario "Données non enregistrées gardées".
#[test]
fn unsaved_data_kept() {
    let (_dir, mut state) = plain();
    set_value(&mut state, "Dupont", "prenom", "Anne");
    add_attribute(&mut state, Some("surnom"));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
    assert!(state.is_modified());
}

/// Scenario "Saisie en cours dans l'application".
#[test]
fn rebuild_after_the_form() {
    let (_dir, mut state) = plain();
    click(&mut state, "table", "Dupont");
    type_first_name(&mut state, "form", "Anne");
    add_attribute(&mut state, Some("surnom"));
    add_attribute(&mut state, Some("titre"));
    assert!(!has_attribute(&state, "surnom"));
    assert!(form(&state, "form").modified());
    state.dispatch(Intent::form("form", FormIntent::Apply));
    assert!(has_attribute(&state, "surnom") && has_attribute(&state, "titre"));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
    assert!(state.is_modified());
}

/// Scenario "Modèle en erreur puis corrigé".
#[test]
fn model_in_error_then_corrected() {
    let (_dir, mut state) = plain();
    add_attribute(&mut state, None);
    assert_eq!(state.preview_stale(), Some("Aperçu non à jour"));
    let design = state.design().expect("design mode");
    assert_eq!(design.preview_stale(), Some("Aperçu non à jour"));
    state.dispatch(Intent::ShowPreview);
    let dialog = state.dialog().expect("reasons");
    assert_eq!(dialog.title, "Aperçu non à jour");
    assert_eq!(dialog.lines, ["Le modèle a 1 erreur."]);
    state.dispatch(Intent::CloseDialog);

    let app = editor(&mut state).app.as_ref().expect("opened");
    let store = app.context.document().store();
    let nameless = app.validation.problems()[0].object;
    let attr = store.model().class(store.class_of(nameless));
    let attr = attr.attribute("name").expect("name");
    edit_model(&mut state, |document| {
        (document.edit())
            .set(nameless, attr, Value::Str("surnom"))
            .expect("set");
    });
    assert_eq!(state.preview_stale(), None);
    assert!(has_attribute(&state, "surnom"));
}

/// Scenarios "Nom cité par `app.json`" and "Erreurs d'`app.json` montrées".
#[test]
fn name_cited_by_app_json() {
    let (_dir, mut state) = directory();
    delete(&mut state, "Attribute", "prenom");
    assert!(state.preview_stale().is_some());
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Marie"));
    // In the window that asks, and only there.
    state.dispatch(in_design(Intent::ShowPreview));
    assert!(state.dialog().is_none());
    let dialog = state.design().expect("design").dialog().expect("reasons");
    assert!(
        dialog
            .lines
            .iter()
            .any(|line| line.contains("prenom") && line.contains("présentation de `Personne`")),
        "{:?}",
        dialog.lines
    );
    assert!(!state.is_modified());
}

/// Scenarios "Attribut renommé" and "Renommage puis retour".
#[test]
fn attribute_renamed_then_back() {
    let (_dir, mut state) = plain();
    rename(&mut state, "Attribute", "prenom", "pseudo");
    assert_eq!(value(&state, "Dupont", "pseudo").as_deref(), Some("Marie"));
    assert!(state.is_modified());
    assert!(state.window().title.starts_with('*'));
    rename(&mut state, "Attribute", "pseudo", "prenom");
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Marie"));
    assert!(!state.is_modified());
    assert!(!state.window().title.starts_with('*'));
}

/// Scenario "Modèle rechargé".
#[test]
fn model_reloaded() {
    let (_dir, mut state) = plain();
    rename(&mut state, "Attribute", "prenom", "pseudo");
    state.dispatch(in_design(Intent::window_action("recharger-modele")));
    let dialog = state.design().expect("design").dialog();
    assert!(dialog.is_some(), "the models are modified");
    state.dispatch(in_design(Intent::DiscardSourceChanges));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Marie"));
    assert!(!state.is_modified());
    // The objects of the editor are new: they are followed as the former ones.
    rename(&mut state, "Attribute", "prenom", "pseudo");
    assert_eq!(value(&state, "Dupont", "pseudo").as_deref(), Some("Marie"));
}

/// The model reloaded while the main window is busy, and its data changed: the values of the
/// attribute renamed are found by the objects translated.
#[test]
fn model_reloaded_after_a_change_of_the_data() {
    let (_dir, mut state) = plain();
    rename(&mut state, "Attribute", "prenom", "pseudo");
    set_value(&mut state, "Dupont", "pseudo", "Anne");
    state.dispatch(in_design(Intent::window_action("recharger-modele")));
    state.dispatch(in_design(Intent::DiscardSourceChanges));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
}

/// Scenarios "Type changé puis remis" and "Valeurs absentes comptées".
#[test]
fn type_changed_then_back() {
    let (_dir, mut state) = plain();
    let before = value(&state, "Dupont", "taille");
    assert!(before.is_some());
    retype(&mut state, "taille", "Boolean");
    assert_eq!(value(&state, "Dupont", "taille"), None);
    let lost = state.preview_lost().expect("values lost").to_owned();
    assert!(lost.ends_with("valeurs absentes de l'aperçu"), "{lost}");
    retype(&mut state, "taille", "Float");
    assert_eq!(value(&state, "Dupont", "taille"), before);
    assert_eq!(state.preview_lost(), None);
    assert!(!state.is_modified());
}

/// Gives the attribute `name` the upper bound `upper`.
fn set_upper_bound(state: &mut AppState, name: &str, upper: i64) {
    let obj = element(state, "Attribute", name);
    edit_model(state, |document| {
        let model = document.model().clone();
        let def = model.class(document.store().class_of(obj));
        let bound = def.attribute("upperBound").expect("upperBound");
        (document.edit())
            .set(obj, bound, Value::Int(upper))
            .expect("set");
    });
}

/// The values of the attribute `attr` of the person `name`.
fn values(state: &AppState, name: &str, attr: &str) -> Vec<String> {
    let store = crate::chooser::tests::store(state);
    let obj = person(state, name);
    let def = store.model().class(store.class_of(obj)).attribute(attr);
    let values = store.get(obj, def.expect("attribute")).each();
    values
        .filter_map(|value| ortelia_model::value::canonical_text(&value))
        .collect()
}

/// Gives `attr` of `Dupont` the texts `list`, as an Appliquer of the main window.
fn set_values(state: &mut AppState, attr: &str, list: &[&str]) {
    let obj = person(state, "Dupont");
    let list: Vec<OwnedValue> = (list.iter())
        .map(|&text| OwnedValue::Str(text.to_owned()))
        .collect();
    state.change_document(|document| {
        let model = document.model().clone();
        let class = document.store().class_of(obj);
        let attr = model.class(class).attribute(attr).expect("attribute");
        (document.edit())
            .set(obj, attr, Value::List(Values::owned(&list)))
            .expect("set");
    });
    state.dispatch(Intent::CloseDialog);
}

/// The number of values that the preview says it has lost, 0 without message.
fn lost(state: &AppState) -> usize {
    let number = |text: &str| {
        let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().unwrap_or_else(|_| panic!("{text}"))
    };
    state.preview_lost().map_or(0, number)
}

/// Scenario "Attribut devenu une liste".
#[test]
fn attribute_made_a_list() {
    let (_dir, mut state) = plain();
    let column = |state: &AppState| {
        let table = table(state);
        let headers = table.columns();
        let found = headers.iter().position(|c| c.header().contains("prenom"));
        let found = found.expect("a column");
        (0..table.row_count())
            .map(|row| table.cell(row, found).value)
            .collect::<Vec<_>>()
    };
    let before = column(&state);
    set_upper_bound(&mut state, "prenom", -1);
    assert_eq!(values(&state, "Dupont", "prenom"), ["Marie"]);
    assert_eq!(column(&state), before);
    assert_eq!(lost(&state), 0);
    // The file must hold lists from now on.
    assert!(state.is_modified());
    set_upper_bound(&mut state, "prenom", 1);
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Marie"));
    assert!(!state.is_modified());
}

/// Scenario "Liste devenue une valeur".
#[test]
fn list_made_a_single_value() {
    let (_dir, mut state) = plain();
    add_attribute(&mut state, Some("tags"));
    set_upper_bound(&mut state, "tags", -1);
    set_values(&mut state, "tags", &["cote", "vent", "port"]);
    set_upper_bound(&mut state, "tags", 1);
    assert_eq!(value(&state, "Dupont", "tags").as_deref(), Some("cote"));
    assert_eq!(lost(&state), 2);
    set_upper_bound(&mut state, "tags", -1);
    assert_eq!(values(&state, "Dupont", "tags"), ["cote", "vent", "port"]);
    assert_eq!(lost(&state), 0);
}

/// Scenario "Type d'une liste changé".
#[test]
fn type_of_a_list_changed() {
    let (_dir, mut state) = plain();
    add_attribute(&mut state, Some("codes"));
    set_upper_bound(&mut state, "codes", -1);
    set_values(&mut state, "codes", &["12", "douze", "14"]);
    retype(&mut state, "codes", "Int");
    assert_eq!(values(&state, "Dupont", "codes"), ["12", "14"]);
    assert_eq!(lost(&state), 1);
}

/// Scenario "Données modifiées entre les deux".
#[test]
fn data_changed_after_a_change_of_type() {
    let (_dir, mut state) = plain();
    retype(&mut state, "taille", "Boolean");
    set_value(&mut state, "Dupont", "prenom", "Anne");
    assert_eq!(state.preview_lost(), None, "gone");
    retype(&mut state, "taille", "Float");
    assert_eq!(value(&state, "Dupont", "taille"), None);
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
}

/// Scenario "Sélection et tri gardés".
#[test]
fn views_kept() {
    let (_dir, mut state) = plain();
    let birth = {
        let table = table(&state);
        let columns = table.columns();
        (columns
            .iter()
            .position(|c| c.header().contains("date_naissance")))
        .expect("column")
    };
    for _ in 0..2 {
        state.dispatch(Intent::table(
            "table",
            TableIntent::SortBy {
                column: birth,
                add: false,
            },
        ));
    }
    // The tree unfolds its first level; the directory is the second.
    state.dispatch(Intent::tree("arbre", TreeIntent::Toggle { row: 1 }));
    state.prepare();
    click(&mut state, "table", "Dupont");
    let rows = |state: &AppState| -> Vec<String> {
        let store = state
            .app
            .as_ref()
            .expect("opened")
            .context
            .document()
            .store();
        let table = table(state);
        (0..table.row_count())
            .map(|row| name_of(store, table.object(row).expect("row")))
            .collect()
    };
    let tree_rows = |state: &AppState| match state.view("arbre") {
        Some(ViewRef::Tree(tree)) => tree.row_count(),
        _ => panic!("a tree"),
    };
    let (order, unfolded) = (rows(&state), tree_rows(&state));
    assert!(unfolded > 10, "{unfolded}");
    add_attribute(&mut state, Some("surnom"));
    assert!(has_attribute(&state, "surnom"));
    assert_eq!(rows(&state), order);
    assert_eq!(tree_rows(&state), unfolded);
    assert_eq!(selected_names(&state, "table"), ["Dupont"]);
    let shown = form(&state, "form").object().expect("an object shown");
    assert_eq!(shown, person(&state, "Dupont"));
    // From a reference apart from the application.
    add_attribute(&mut state, Some("titre"));
    assert_eq!(selected_names(&state, "table"), ["Dupont"]);
    assert_eq!(
        form(&state, "form").object(),
        Some(person(&state, "Dupont"))
    );
}

/// Scenario "Objet sélectionné absent": the class of the directory cannot go, since `app.json`
/// cites its list; the persons go when their class is abstract, and their list stays.
#[test]
fn selected_object_left_out() {
    let (_dir, mut state) = plain();
    click(&mut state, "table", "Dupont");
    let class = element(&state, "Class", "Personne");
    edit_model(&mut state, |document| {
        let model = document.model().clone();
        let attr = model.class(model.class_id("Class").expect("Class"));
        (document.edit())
            .set(
                class,
                attr.attribute("abstract").expect("abstract"),
                Value::Bool(true),
            )
            .expect("set");
    });
    assert_eq!(state.preview_stale(), None);
    assert!(selected_names(&state, "table").is_empty());
    assert_eq!(form(&state, "form").object(), None);
    assert!(state.preview_lost().is_some());
}

/// Scenario "Modèle et données écrits".
#[test]
fn model_and_data_saved() {
    let (dir, mut state) = plain();
    rename(&mut state, "Attribute", "prenom", "pseudo");
    state.dispatch(in_design(Intent::Save));
    let dialog = state.design().expect("design").dialog().expect("question");
    let buttons: Vec<&str> = dialog.buttons.iter().map(|b| b.text).collect();
    assert_eq!(
        buttons,
        [
            "Enregistrer le modèle et les données",
            "Le modèle seul",
            "Annuler"
        ]
    );
    assert!(!read(&dir, MODEL).contains("pseudo"), "nothing yet");
    state.dispatch(in_design(Intent::SaveModelAndData));
    assert!(read(&dir, MODEL).contains("pseudo"));
    assert!(read(&dir, PERSONS).contains("\"pseudo\": \"Marie\""));
    assert!(!state.is_modified());
    assert!(!state.design().expect("design").is_modified());
    let again = open_dir(&dir);
    assert!(again.dialog().is_none());
    assert_eq!(value(&again, "Dupont", "pseudo").as_deref(), Some("Marie"));
}

/// The text of a literal in the data files, typed in the form: saved with the model, and the data
/// follow it.
#[test]
fn text_of_a_literal() {
    use crate::tests::model_editor::{attr, form_intent, select, type_and_leave, unfold};
    let (dir, mut state) = plain();
    let design = editor(&mut state);
    design.prepare();
    unfold(design, "Énuméré : SituationFamiliale");
    select(design, "MARIE");
    let text = attr(design, "EnumLiteral", "literal");
    type_and_leave(design, text, "en-couple");
    form_intent(design, FormIntent::Apply);
    crate::tests::config_paths::follow(&mut state);
    state.dispatch(in_design(Intent::Save));
    state.dispatch(in_design(Intent::SaveModelAndData));
    assert!(read(&dir, MODEL).contains("\"literal\": \"en-couple\""));
    let persons = read(&dir, PERSONS);
    assert!(
        persons.contains("\"situation\": \"en-couple\""),
        "{persons}"
    );
    let again = open_dir(&dir);
    assert!(again.dialog().is_none());
    // Read again: the same literal.
    let literal = |state: &AppState| {
        let store = crate::chooser::tests::store(state);
        let person = person(state, "Dupont");
        let attr = store
            .model()
            .class(store.class_of(person))
            .attribute("situation");
        match store.get(person, attr.expect("attribute")) {
            Value::Enum(literal) => literal,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(literal(&again), literal(&state));
}

/// Scenario "Modèle seul": the data stay modified, and are written without question after it.
#[test]
fn model_saved_alone() {
    let (dir, mut state) = plain();
    rename(&mut state, "Attribute", "prenom", "pseudo");
    state.dispatch(in_design(Intent::Save));
    state.dispatch(in_design(Intent::SaveModelOnly));
    assert!(read(&dir, MODEL).contains("pseudo"));
    assert!(!read(&dir, PERSONS).contains("pseudo"));
    assert!(state.is_modified());
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none());
    assert!(read(&dir, PERSONS).contains("pseudo"));
    assert!(!state.is_modified());
}

/// Scenario "Attribut ajouté puis enregistré".
#[test]
fn attribute_added_then_saved() {
    let (dir, mut state) = plain();
    let persons = read(&dir, PERSONS);
    add_attribute(&mut state, Some("surnom"));
    state.dispatch(in_design(Intent::Save));
    assert!(state.design().expect("design").dialog().is_none());
    assert!(read(&dir, MODEL).contains("surnom"));
    assert_eq!(read(&dir, PERSONS), persons);
}

/// Scenario "Donnée d'un nouvel attribut".
#[test]
fn value_of_a_new_attribute_saved() {
    let (dir, mut state) = plain();
    let (model, persons) = (read(&dir, MODEL), read(&dir, PERSONS));
    add_attribute(&mut state, Some("surnom"));
    set_value(&mut state, "Dupont", "surnom", "Dudu");
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_some());
    assert_eq!(read(&dir, MODEL), model);
    assert_eq!(read(&dir, PERSONS), persons);
    state.dispatch(Intent::CloseDialog);
    assert_eq!(read(&dir, PERSONS), persons);
    state.dispatch(Intent::Save);
    state.dispatch(Intent::SaveModelAndData);
    assert!(read(&dir, MODEL).contains("surnom"));
    assert!(read(&dir, PERSONS).contains("\"surnom\": \"Dudu\""));
    assert!(!state.is_modified());
}

/// Scenario "Aperçu figé à l'enregistrement".
#[test]
fn data_not_saved_while_stale() {
    let (dir, mut state) = plain();
    let persons = read(&dir, PERSONS);
    add_attribute(&mut state, Some("surnom"));
    set_value(&mut state, "Dupont", "surnom", "Dudu");
    add_attribute(&mut state, None);
    state.dispatch(Intent::Save);
    let dialog = state.dialog().expect("refusal");
    assert_eq!(dialog.buttons.len(), 1);
    assert!(dialog.lines[0].contains("Corrigez"), "{:?}", dialog.lines);
    assert_eq!(read(&dir, PERSONS), persons);
}

/// A rebuild that waits for a form: the data follow neither the file nor the models.
#[test]
fn data_not_saved_while_a_form_waits() {
    let (dir, mut state) = plain();
    let persons = read(&dir, PERSONS);
    rename(&mut state, "Attribute", "notes", "remarques");
    click(&mut state, "table", "Dupont");
    type_first_name(&mut state, "form", "Anne");
    add_attribute(&mut state, Some("surnom"));
    state.dispatch(Intent::Save);
    let dialog = state.dialog().expect("refusal");
    assert!(dialog.lines[0].contains("saisie"), "{:?}", dialog.lines);
    assert_eq!(read(&dir, PERSONS), persons);
    state.dispatch(Intent::CloseDialog);
    assert!(form(&state, "form").modified());
}

/// Scenario "Modèle non modifié".
#[test]
fn data_saved_without_change_of_the_model() {
    let (dir, mut state) = plain();
    set_value(&mut state, "Dupont", "prenom", "Anne");
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none());
    assert!(read(&dir, PERSONS).contains("Anne"));
}

/// A model that cannot be written: the data are not either.
#[test]
fn model_impossible_to_write() {
    let (dir, mut state) = plain();
    let persons = read(&dir, PERSONS);
    rename(&mut state, "Attribute", "prenom", "pseudo");
    // A folder in place of the file: no renaming can replace it.
    fs::remove_file(dir.path().join(MODEL)).expect("removal");
    fs::create_dir(dir.path().join(MODEL)).expect("folder");
    fs::write(dir.path().join(MODEL).join("x"), "x").expect("write");
    let questions = state.design_questions();
    state.dispatch(Intent::Save);
    state.dispatch(Intent::SaveModelAndData);
    assert_eq!(read(&dir, PERSONS), persons);
    assert!(state.is_modified());
    let design = state.design().expect("design");
    assert_eq!(design.dialog, Some(DialogKind::SaveFailed));
    assert!(state.design_questions() > questions);
}

/// Scenario "Recharger grisé".
#[test]
fn reading_blocked() {
    let (_dir, mut state) = plain();
    let enabled = |state: &AppState| {
        let menus = state.menu_bar().expect("menu");
        match crate::test_support::entry(&menus, "Recharger") {
            Some(crate::MenuNode::Item { enabled, .. }) => *enabled,
            _ => panic!("no entry"),
        }
    };
    assert!(enabled(&state));
    add_attribute(&mut state, Some("surnom"));
    assert!(!enabled(&state));
    state.dispatch(in_design(Intent::Save));
    assert!(enabled(&state));
}

/// Leaves the design mode, the models given up.
fn leave(state: &mut AppState) {
    state.dispatch(Intent::ToggleDesign);
    state.dispatch(in_design(Intent::Quit));
    assert!(state.design().is_none());
}

/// Scenario "Retour au modèle du fichier".
#[test]
fn back_to_the_model_of_the_file() {
    let (dir, mut state) = plain();
    add_attribute(&mut state, Some("surnom"));
    set_value(&mut state, "Dupont", "prenom", "Anne");
    leave(&mut state);
    assert!(!has_attribute(&state, "surnom"));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
    assert!(state.is_modified());
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none());
    assert!(read(&dir, PERSONS).contains("Anne"));
}

/// Scenario "Attribut supprimé puis abandonné".
#[test]
fn attribute_deleted_then_given_up() {
    let (_dir, mut state) = plain();
    delete(&mut state, "Attribute", "prenom");
    assert!(state.preview_lost().is_some());
    assert!(state.is_modified());
    leave(&mut state);
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Marie"));
    assert!(!state.is_modified());
    assert_eq!(state.preview_lost(), None);
    assert!(state.preview.is_none());
}

/// Left while a form of the main window has changes: the application goes back to the file
/// once they are applied, even after a new design mode began.
#[test]
fn left_while_a_form_waits() {
    for again in [false, true] {
        let (_dir, mut state) = plain();
        rename(&mut state, "Attribute", "notes", "remarques");
        click(&mut state, "table", "Dupont");
        type_first_name(&mut state, "form", "Anne");
        leave(&mut state);
        assert!(has_attribute(&state, "remarques"));
        assert!(form(&state, "form").modified());
        if again {
            state.dispatch(Intent::ToggleDesign);
            assert!(state.design().is_some());
        }
        state.dispatch(Intent::form("form", FormIntent::Apply));
        assert!(has_attribute(&state, "notes"));
        assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
        assert!(value(&state, "Dupont", "notes").is_some(), "{again}");
        assert_eq!(state.preview.is_some(), again);
    }
}

/// A model saved that `app.json` does not fit: the application keeps its last valid state, a
/// warning says it, and a new design mode finds the preview not up to date.
#[test]
fn saved_model_not_followed() {
    let (_dir, mut state) = directory();
    rename(&mut state, "Attribute", "prenom", "prenoms");
    state.dispatch(in_design(Intent::Save));
    // The configuration edited cites `prenom`: the window of design says it first.
    state.dispatch(in_design(Intent::SaveAnyway));
    assert!(state.design().expect("design").dialog().is_none());
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_none());
    assert!(has_attribute(&state, "prenom"));
    assert_eq!(state.preview_stale(), None);
    state.dispatch(Intent::ShowWarnings);
    let lines = state.dialog().expect("warnings").lines.to_vec();
    assert!(lines.iter().any(|l| l.contains("ne suit pas")), "{lines:?}");
    state.dispatch(Intent::CloseDialog);

    state.dispatch(Intent::ToggleDesign);
    assert!(state.preview_stale().is_some());
    rename(&mut state, "Attribute", "prenoms", "prenom");
    assert_eq!(state.preview_stale(), None);
    state.dispatch(in_design(Intent::Save));
    state.dispatch(Intent::ToggleDesign);
    assert!(state.status_bar().is_none());
}

/// Scenario "Renommage abandonné" (`unsaved-changes`).
#[test]
fn closing_with_a_renaming_given_up() {
    let (dir, mut state) = plain();
    let (model, persons) = (read(&dir, MODEL), read(&dir, PERSONS));
    rename(&mut state, "Attribute", "prenom", "pseudo");
    state.dispatch(Intent::RequestClose);
    state.dispatch(in_design(Intent::Quit));
    assert!(state.quit_requested());
    assert!(state.dialog().is_none());
    assert_eq!(read(&dir, MODEL), model);
    assert_eq!(read(&dir, PERSONS), persons);
}

/// Scenario "Modèle abandonné et données enregistrées" (`unsaved-changes`), after an Annuler to
/// the question of the data, which changes nothing.
#[test]
fn closing_with_the_model_given_up_and_the_data_saved() {
    let (dir, mut state) = plain();
    let model = read(&dir, MODEL);
    rename(&mut state, "Attribute", "prenom", "pseudo");
    set_value(&mut state, "Dupont", "pseudo", "Anne");
    for answer in [Intent::CloseDialog, Intent::SaveAndClose] {
        state.dispatch(Intent::RequestClose);
        state.dispatch(in_design(Intent::Quit));
        assert_eq!(state.dialog, Some(DialogKind::UnsavedChanges));
        assert!(has_attribute(&state, "pseudo"));
        state.dispatch(answer);
        if !state.quit_requested() {
            assert!(has_attribute(&state, "pseudo"));
            assert!(state.design().expect("design").is_modified());
        }
    }
    assert!(state.quit_requested());
    assert_eq!(read(&dir, MODEL), model);
    let written = read(&dir, PERSONS);
    assert!(written.contains("\"prenom\": \"Anne\""));
    assert!(!written.contains("pseudo"));
}

/// The data that cannot be written at the closing: both windows stay, and the application
/// follows the models again.
#[test]
fn closing_with_a_failed_writing() {
    let (dir, mut state) = plain();
    rename(&mut state, "Attribute", "prenom", "pseudo");
    set_value(&mut state, "Dupont", "pseudo", "Anne");
    let file = dir.path().join(PERSONS);
    fs::remove_file(&file).expect("removal");
    fs::create_dir(&file).expect("folder");
    fs::write(file.join("x"), "x").expect("write");
    state.dispatch(Intent::RequestClose);
    state.dispatch(in_design(Intent::Quit));
    state.dispatch(Intent::SaveAndClose);
    assert!(!state.quit_requested());
    assert_eq!(state.dialog, Some(DialogKind::SaveFailed));
    state.dispatch(Intent::CloseDialog);
    assert_eq!(value(&state, "Dupont", "pseudo").as_deref(), Some("Anne"));
    assert!(state.is_modified());
}

/// Scenarios "Pluriel des valeurs absentes" and "Aperçu figé en anglais" (`ui-texts`).
#[test]
fn texts() {
    let (_dir, mut state) = directory();
    rename(&mut state, "Attribute", "prenom", "prenoms");
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    assert_eq!(state.preview_stale(), Some("Preview not up to date"));
    state.dispatch(Intent::ShowPreview);
    assert!(state.dialog().expect("reasons").lines[0].contains("prenom"));
    let catalog = crate::texts::Catalog::new();
    let text = |count| {
        catalog.text(
            crate::TextLanguage::of("fr"),
            &Message::PreviewLost { count },
        )
    };
    assert_eq!(text(1), "1 valeur absente de l'aperçu");
    assert_eq!(text(9), "9 valeurs absentes de l'aperçu");
}

/// The language of the user, the size of the window and the session state stay after a rebuild.
#[test]
fn rest_of_the_state_kept() {
    let dir = directory_copy();
    let app = dir.path().join("app.json");
    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    state.dispatch(Intent::SetLanguage("en".to_owned()));
    state.dispatch(Intent::WindowResized {
        width: 900.0,
        height: 600.0,
    });
    let before = state.session().expect("session");
    state.dispatch(Intent::ToggleDesign);
    add_attribute(&mut state, Some("surnom"));
    assert!(has_attribute(&state, "surnom"));
    assert_eq!(state.language(), Some("en"));
    assert_eq!(state.session().expect("session"), before);
    state.save_session();
    assert!(Path::new(&dir.path().join("app.session.json")).exists());
}

/// The model written while the rebuild waits for a form: closing asks for the data, whose file
/// does not follow the model written, and Enregistrer writes them in its form.
#[test]
fn closing_after_the_model_saved_while_a_form_waits() {
    let (dir, mut state) = plain();
    click(&mut state, "table", "Dupont");
    type_first_name(&mut state, "form", "Anne");
    rename(&mut state, "Attribute", "notes", "remarques");
    state.dispatch(in_design(Intent::Save));
    assert!(read(&dir, MODEL).contains("remarques"));
    assert!(!state.is_modified(), "not converted yet");
    assert!(state.close_needs_question());
    state.dispatch(Intent::RequestClose);
    assert_eq!(state.dialog, Some(DialogKind::UnsavedChanges));
    state.dispatch(Intent::SaveAndClose);
    assert!(state.quit_requested());
    assert!(read(&dir, PERSONS).contains("\"remarques\""));
    assert!(open_dir(&dir).dialog().is_none());
}

/// The file of the model changed outside Ortelia since the opening: the application follows it
/// when the design mode begins.
#[test]
fn model_changed_outside_before_the_design_mode() {
    let (dir, _) = plain();
    let mut state = open_dir(&dir);
    let model = read(&dir, MODEL).replace("\"notes\"", "\"remarques\"");
    fs::write(dir.path().join(MODEL), model).expect("write");
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    assert!(has_attribute(&state, "remarques"));
    assert_eq!(state.preview_stale(), None);
}

/// Entered again while the last conversion waits, on a file with errors: the new editor gives
/// the identifiers of the former one to other attributes, and no value moves to a neighbour.
#[test]
fn entered_again_on_a_file_with_errors() {
    let (dir, mut state) = plain();
    let notes = value(&state, "Dupont", "notes");
    let size = value(&state, "Dupont", "taille");
    click(&mut state, "table", "Dupont");
    add_attribute(&mut state, Some("surnom"));
    type_first_name(&mut state, "form", "Anne");
    leave(&mut state);
    assert!(state.preview.is_some(), "the last conversion waits");
    // An attribute more before the others, and one without type: an error.
    let model = read(&dir, MODEL).replacen(
        r#"{ "name": "prenom", "type": "String" }"#,
        r#"{ "name": "avant", "type": "String" }, { "name": "prenom", "type": "String" },
           { "name": "sans_type" }"#,
        1,
    );
    assert!(model.contains("sans_type"));
    fs::write(dir.path().join(MODEL), model).expect("write");
    state.dispatch(Intent::ToggleDesign);
    assert!(state.design().is_some(), "{:?}", state.dialog());
    state.dispatch(Intent::form("form", FormIntent::Apply));
    assert!(state.preview_stale().is_some());
    delete(&mut state, "Attribute", "sans_type");
    assert_eq!(state.preview_stale(), None);
    assert!(has_attribute(&state, "avant"));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
    assert_eq!(value(&state, "Dupont", "taille"), size);
    assert_eq!(value(&state, "Dupont", "notes"), notes);
    // The elements are known again: a renaming keeps the values.
    rename(&mut state, "Attribute", "notes", "remarques");
    assert_eq!(value(&state, "Dupont", "remarques"), notes);
}

/// Scenario "Configuration éditée en erreur": the preview waits, models included.
#[test]
fn configuration_in_error() {
    let (_dir, mut state) = directory();
    let design = editor(&mut state);
    design.prepare();
    crate::tests::model_editor::create_in(
        design,
        "Application : Annuaire des personnes",
        "nouveau-jeu",
    );
    assert_eq!(design.validation_count(), Some("✖ 1 erreur"));
    add_attribute(&mut state, Some("surnom"));
    assert!(!has_attribute(&state, "surnom"));
    assert!(state.preview_stale().is_some());
    state.dispatch(Intent::ShowPreview);
    assert_eq!(state.dialog().expect("reasons").lines.len(), 1);
    state.dispatch(Intent::CloseDialog);
    configuration::configure(&mut state, |json| {
        json["presentationSets"][0]["name"] = "compact".into();
    });
    assert_eq!(configuration::reasons(&mut state), [""; 0]);
    assert!(has_attribute(&state, "surnom"));
}

mod arrange;
mod chart_view;
mod configuration;
mod milestone;
mod model_import;
mod start;
mod tab_stacks;
mod view_actions;
mod view_config;
mod view_moves;
mod windows;

/// The configuration that cannot be written does not hold the data back: the model they follow
/// is written.
#[test]
fn data_saved_without_the_configuration() {
    let (dir, mut state) = directory();
    rename(&mut state, "Attribute", "taille", "hauteur");
    let design = editor(&mut state);
    let index = (design
        .app
        .as_ref()
        .expect("opened")
        .context
        .sources()
        .iter())
    .position(|source| source.id == "application")
    .expect("application");
    design.app.as_mut().expect("opened").modified[index] = true;
    // A folder in the place of the file: it cannot be replaced.
    fs::remove_file(dir.path().join("app.json")).expect("remove");
    fs::create_dir(dir.path().join("app.json")).expect("folder");
    assert!(state.save_model());
    let design = state.design().expect("design");
    assert_eq!(design.dialog, Some(DialogKind::SaveFailed));
    assert!(read(&dir, MODEL).contains("hauteur"));
}
