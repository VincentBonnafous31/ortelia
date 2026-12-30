//! Tests of the labels of the objects (specification `object-labels`), on `test-data/annuaire`
//! and on a model where `Employe` inherits from `Personne`.

use std::sync::Arc;

use ortelia_config::{AppFile, CheckedApp, SetId};
use ortelia_model::document::Document;
use ortelia_model::metamodel::{ClassId, Model, ModelFile};
use ortelia_model::store::{ObjectId, Position};
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;
use tempfile::TempDir;

use super::{ObjectLabel, ObjectLabels};
use crate::labels::LabelLookup;
use crate::test_support::{
    add_label, describe_children, directory, directory_edited, directory_with, lock_log_tests,
    name_of, presentation_of, remove_labels, set_person, test_file, without_labels,
};

/// The labels of all the classes of an open application, in `lang`; and the keys missing.
fn labels_in(context: &AppContext, lang: &str) -> (ObjectLabels, Vec<String>) {
    let (app, model) = (context.app(), context.document().model());
    let classes: Vec<ClassId> = model.classes().iter().map(|c| c.id()).collect();
    let mut lookup = LabelLookup::new(&app.labels, model, lang);
    let labels = ObjectLabels::new(app, model, SetId::DEFAULT, classes, &mut lookup);
    (labels, lookup.missing().to_vec())
}

/// The person of the directory whose `nom` is `name`.
fn person(context: &AppContext, name: &str) -> ObjectId {
    let store = context.document().store();
    let annuaire = annuaire(context);
    let class = store.model().class(store.class_of(annuaire));
    let personnes = class.reference("personnes").expect("personnes");
    store
        .children(annuaire, personnes)
        .iter()
        .copied()
        .find(|&p| name_of(store, p) == name)
        .unwrap_or_else(|| panic!("no person {name}"))
}

/// The object `Annuaire` of the directory.
fn annuaire(context: &AppContext) -> ObjectId {
    let document = context.document();
    let store = document.store();
    let racine = store.model().class(store.class_of(document.root()));
    let reference = racine.reference("annuaire").expect("annuaire");
    store.children(document.root(), reference)[0]
}

/// The label of the person `name`, in `lang`.
fn person_label(context: &AppContext, name: &str, lang: &str) -> String {
    let (labels, _) = labels_in(context, lang);
    labels.text(context.document().store(), person(context, name))
}

/// The directory, whose presentation of `Personne` declares the label `path`.
fn labelled_by(path: &str) -> (TempDir, AppContext) {
    let dir = directory_edited(|app| {
        let presentations = app["presentations"]["items"]
            .as_array_mut()
            .expect("presentations");
        let person = presentations
            .iter_mut()
            .find(|p| p["class"] == "Personne")
            .expect("Personne");
        person["label"] = serde_json::json!({ "path": path });
    });
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    (dir, context)
}

/// Scenario "Personne désignée par son nom".
#[test]
fn person_named_by_its_name() {
    let _lock = lock_log_tests();
    let context = directory();
    assert_eq!(person_label(&context, "Dupont", "fr"), "Dupont");
}

/// A model where `Employe` inherits from `Personne`.
const INHERITED_MODEL: &str = r#"{ "formatVersion": "0.10", "packages": [ { "name": "p",
    "classes": [
      { "name": "Racine", "references": [
          { "name": "employes", "type": "Employe", "upperBound": -1 } ] },
      { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
      { "name": "Employe", "superClass": "Personne" } ] } ] }"#;

/// A document of the inherited model with one employee, `Leroy`, and an application of it with
/// the given presentations; the label of the employee in French.
fn employee_label(presentations: &str) -> String {
    let model = Arc::new(
        Model::compile(&[ModelFile::parse(INHERITED_MODEL).expect("parse")]).expect("compile"),
    );
    let text = format!(
        r#"{{ "formatVersion": "0.62", "id": "a", "name": "A", "icons": {{}}, "styles": {{}}, "actions": {{}},
             "labels": {{ "languages": [{{ "code": "fr" }}], "items": [
                 {{ "_type_": "ElementLabel", "element": "Personne", "texts": [
                     {{ "lang": "fr", "text": "Personne" }} ] }},
                 {{ "_type_": "ElementLabel", "element": "Employe", "texts": [
                     {{ "lang": "fr", "text": "Employé" }} ] }} ] }},
             "model": {{ "file": "m.model.json", "root": "Racine" }},
             "presentations": {{ "items": {presentations} }},
             "window": {{ "content": {{ "_type_": "View", "id": "v",
                 "widget": {{ "_type_": "Tree", "data": "/" }} }} }} }}"#
    );
    let app: CheckedApp = AppFile::parse(&text)
        .expect("parse")
        .check(&model)
        .expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    let employe = model.class_id("Employe").expect("Employe");
    let mut document = Document::new(Arc::clone(&model), racine).expect("document");
    let root = document.root();
    let employes = model.class(racine).reference("employes").expect("employes");
    let nom = model.class(employe).attribute("nom").expect("nom");
    let leroy = {
        let mut edit = document.edit();
        let leroy = edit
            .create_child(root, employes, Position::End, employe)
            .expect("create");
        edit.set(leroy, nom, Value::Str("Leroy")).expect("set");
        leroy
    };
    let mut lookup = LabelLookup::new(&app.labels, &model, "fr");
    let labels = ObjectLabels::new(&app, &model, SetId::DEFAULT, vec![employe], &mut lookup);
    labels.text(document.store(), leroy)
}

/// Scenario "Libellé de la classe mère".
#[test]
fn label_of_the_super_class() {
    let _lock = lock_log_tests();
    let label = employee_label(r#"[ { "class": "Personne", "label": { "path": "nom" } } ]"#);
    assert_eq!(label, "Leroy");
}

/// Scenario "Présentation de la sous-classe sans libellé": a presentation that does not declare a
/// label does not hide that of the super class.
#[test]
fn presentation_of_the_subclass_without_label() {
    let _lock = lock_log_tests();
    let label = employee_label(
        r#"[ { "class": "Personne", "label": { "path": "nom" } },
             { "class": "Employe", "table": { "columns": [ { "path": "nom" } ] } } ]"#,
    );
    assert_eq!(label, "Leroy");
}

/// Scenarios "Énuméré" and "Énuméré en anglais".
#[test]
fn enum_label() {
    let _lock = lock_log_tests();
    let (_dir, context) = labelled_by("situation");
    assert_eq!(person_label(&context, "Dupont", "fr"), "Marié(e)");
    assert_eq!(person_label(&context, "Dupont", "en"), "Married");
}

/// Scenario "Date".
#[test]
fn date_label() {
    let _lock = lock_log_tests();
    let (_dir, context) = labelled_by("date_naissance");
    assert_eq!(person_label(&context, "Dupont", "fr"), "12/03/1985");
}

/// Scenario "Texte sur plusieurs lignes".
#[test]
fn text_on_several_lines() {
    let _lock = lock_log_tests();
    let (_dir, mut context) = labelled_by("notes");
    let dupont = person(&context, "Dupont");
    let notes = {
        let store = context.document().store();
        let class = store.model().class(store.class_of(dupont));
        class.attribute("notes").expect("notes")
    };
    context
        .document_mut()
        .edit()
        .set(dupont, notes, Value::Str("Première ligne\nseconde ligne"))
        .expect("set");
    assert_eq!(
        person_label(&context, "Dupont", "fr"),
        "Première ligne seconde ligne"
    );
}

/// Scenarios "Racine" and "Racine en anglais".
#[test]
fn label_of_the_root() {
    let _lock = lock_log_tests();
    let context = directory();
    let root = context.document().root();
    let (labels, missing) = labels_in(&context, "fr");
    assert_eq!(labels.text(context.document().store(), root), "Racine");
    assert!(missing.is_empty(), "{missing:?}");
    let (labels, _) = labels_in(&context, "en");
    assert_eq!(labels.text(context.document().store(), root), "Root");
}

/// Scenario "Attribut sans valeur".
#[test]
fn attribute_without_value() {
    let _lock = lock_log_tests();
    let (_dir, mut context) = labelled_by("prenom");
    let dupont = person(&context, "Dupont");
    assert_eq!(person_label(&context, "Dupont", "fr"), "Marie");
    let prenom = {
        let store = context.document().store();
        let class = store.model().class(store.class_of(dupont));
        class.attribute("prenom").expect("prenom")
    };
    context
        .document_mut()
        .edit()
        .set(dupont, prenom, Value::Unset)
        .expect("unset");
    assert_eq!(person_label(&context, "Dupont", "fr"), "Personne");
}

/// Scenario "Libellé de classe manquant".
#[test]
fn missing_class_label() {
    let _lock = lock_log_tests();
    let dir = directory_with(
        &without_labels(&test_file("annuaire/app.json"), "fr", &["Annuaire"]),
        &test_file("annuaire/personnes.json"),
    );
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    let (labels, missing) = labels_in(&context, "fr");
    assert_eq!(
        labels.text(context.document().store(), annuaire(&context)),
        "#Annuaire#"
    );
    assert_eq!(missing, ["Annuaire"]);
}

/// Scenario "Nom modifié".
#[test]
fn name_modified() {
    let _lock = lock_log_tests();
    let mut context = directory();
    let (labels, _) = labels_in(&context, "fr");
    let dupont = person(&context, "Dupont");
    let nom = {
        let store = context.document().store();
        let class = store.model().class(store.class_of(dupont));
        class.attribute("nom").expect("nom")
    };
    context
        .document_mut()
        .edit()
        .set(dupont, nom, Value::Str("Dupond"))
        .expect("set");
    assert_eq!(labels.text(context.document().store(), dupont), "Dupond");
}

// --- Templates ---

/// The directory, whose presentation of `class` has the label template `key`, of text `fr` in
/// French (`None`: no text in French), and the same text in English (`{nom}` without French).
fn templated(class: &str, key: &str, fr: Option<&str>) -> (TempDir, AppContext) {
    let dir = directory_edited(|app| {
        presentation_of(app, class)["label"] = serde_json::json!({ "text": key });
        if let Some(fr) = fr {
            add_label(app, "fr", key, fr);
        }
        add_label(app, "en", key, fr.unwrap_or("{nom}"));
    });
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    (dir, context)
}

/// Scenario "Prénom et nom", and scenario "Clé libre d'un gabarit" of `labels`.
#[test]
fn first_and_last_name() {
    let _lock = lock_log_tests();
    let (_dir, context) = templated("Personne", "libelle-personne", Some("{prenom} {nom}"));
    assert!(
        context.app().warnings.is_empty(),
        "{:?}",
        context.app().warnings
    );
    assert_eq!(person_label(&context, "Dupont", "fr"), "Marie Dupont");
    let (_, missing) = labels_in(&context, "fr");
    assert!(missing.is_empty(), "{missing:?}");
}

/// Scenario "Attribut sans valeur parmi d'autres": no space at the start.
#[test]
fn attribute_without_value_among_others() {
    let _lock = lock_log_tests();
    let (_dir, mut context) = templated("Personne", "libelle-personne", Some("{prenom} {nom}"));
    let dupont = person(&context, "Dupont");
    set_person(&mut context, dupont, "nom", Value::Str("Leroy"));
    set_person(&mut context, dupont, "prenom", Value::Unset);
    let (labels, _) = labels_in(&context, "fr");
    assert_eq!(labels.text(context.document().store(), dupont), "Leroy");
}

/// Scenario "Accolades écrites".
#[test]
fn braces_written() {
    let _lock = lock_log_tests();
    let (_dir, context) = templated("Personne", "libelle-personne", Some("{{{nom}}}"));
    assert_eq!(person_label(&context, "Dupont", "fr"), "{Dupont}");
}

/// Scenario "Libellé manquant": `#key#` for every person, and the key missing.
#[test]
fn template_missing() {
    let _lock = lock_log_tests();
    let (_dir, context) = templated("Personne", "libelle-personne", None);
    let (labels, missing) = labels_in(&context, "fr");
    let store = context.document().store();
    for name in ["Dupont", "Martin"] {
        assert_eq!(
            labels.text(store, person(&context, name)),
            "#libelle-personne#"
        );
    }
    assert_eq!(missing, ["libelle-personne"]);
    // In English, the template has a text.
    assert_eq!(person_label(&context, "Dupont", "en"), "Dupont");
}

/// Scenario "Gabarit sans aucune valeur": the label of the class.
#[test]
fn template_without_any_value() {
    let _lock = lock_log_tests();
    let (_dir, mut context) =
        templated("Personne", "libelle-personne", Some("Personne : {prenom}"));
    assert_eq!(person_label(&context, "Dupont", "fr"), "Personne : Marie");
    let dupont = person(&context, "Dupont");
    set_person(&mut context, dupont, "prenom", Value::Unset);
    assert_eq!(person_label(&context, "Dupont", "fr"), "Personne");
}

/// Scenario "Gabarit sans attribut".
#[test]
fn template_without_attribute() {
    let _lock = lock_log_tests();
    let (_dir, context) = templated("Annuaire", "libelle-annuaire", Some("Tout l'annuaire"));
    let (labels, _) = labels_in(&context, "fr");
    assert_eq!(
        labels.text(context.document().store(), annuaire(&context)),
        "Tout l'annuaire"
    );
}

/// The label of the person `name` in French, with its italics.
fn label_with_italics(context: &AppContext, name: &str) -> ObjectLabel {
    let (labels, _) = labels_in(context, "fr");
    labels.label(context.document().store(), person(context, name))
}

/// Scenarios "Partie montrée" and "Partie sans valeur".
#[test]
fn part_in_italics() {
    let _lock = lock_log_tests();
    let (_dir, mut context) = templated(
        "Personne",
        "libelle-personne",
        Some("{nom} <i><- {prenom}</i>"),
    );
    assert_eq!(
        label_with_italics(&context, "Dupont").parts(),
        [("Dupont ", false), ("<- Marie", true)]
    );
    // Without italics where they are not shown.
    assert_eq!(person_label(&context, "Dupont", "fr"), "Dupont <- Marie");

    let dupont = person(&context, "Dupont");
    set_person(&mut context, dupont, "nom", Value::Str("Leroy"));
    set_person(&mut context, dupont, "prenom", Value::Unset);
    let label = label_with_italics(&context, "Leroy");
    assert_eq!(label.parts(), [("Leroy", false)]);
}

/// Scenario "Partie en tête": the space before the italics is not kept.
#[test]
fn part_in_italics_first() {
    let _lock = lock_log_tests();
    let (_dir, context) = templated(
        "Personne",
        "libelle-personne",
        Some(" <i>{prenom}</i> {nom}"),
    );
    assert_eq!(
        label_with_italics(&context, "Dupont").parts(),
        [("Marie", true), (" Dupont", false)]
    );
}

/// The spaces at the two ends are removed inside the italics too, and a part left empty with them.
#[test]
fn spaces_of_the_italics_removed() {
    let _lock = lock_log_tests();
    let template = "<i> </i><i> {prenom}</i><i> {nom} </i><i> </i> ";
    let (_dir, context) = templated("Personne", "libelle-personne", Some(template));
    assert_eq!(
        label_with_italics(&context, "Dupont").parts(),
        [("Marie", true), (" Dupont", true)]
    );
}

/// Scenarios "Partie sans attribut" and "Aucune valeur": such a part is always shown, but does
/// not name an object without a value.
#[test]
fn part_in_italics_without_attribute() {
    let _lock = lock_log_tests();
    let (_dir, context) = templated(
        "Personne",
        "libelle-personne",
        Some("{nom} <i>(contact)</i>"),
    );
    assert_eq!(
        label_with_italics(&context, "Dupont").parts(),
        [("Dupont ", false), ("(contact)", true)]
    );
    let (_dir, mut context) = templated(
        "Personne",
        "libelle-personne",
        Some("{prenom} <i>(contact)</i>"),
    );
    let dupont = person(&context, "Dupont");
    set_person(&mut context, dupont, "prenom", Value::Unset);
    let label = label_with_italics(&context, "Dupont");
    assert_eq!(label.parts(), [("Personne", false)]);
}

/// Scenario "Attribut d'un gabarit modifié".
#[test]
fn attribute_of_a_template_modified() {
    let _lock = lock_log_tests();
    let (_dir, mut context) = templated("Personne", "libelle-personne", Some("{prenom} {nom}"));
    let (labels, _) = labels_in(&context, "fr");
    let dupont = person(&context, "Dupont");
    set_person(&mut context, dupont, "prenom", Value::Str("Anne"));
    assert_eq!(
        labels.text(context.document().store(), dupont),
        "Anne Dupont"
    );
}

// --- Values described ---

/// The directory whose `nombre_enfants` is described (value 0 shown `Aucun`), and whose
/// presentation of `Personne` has the label `label`.
fn described(label: serde_json::Value) -> (TempDir, AppContext) {
    let dir = directory_edited(|app| {
        describe_children(app, true);
        presentation_of(app, "Personne")["label"] = label;
        add_label(app, "fr", "libelle-personne", "{nom} ({nombre_enfants})");
        add_label(app, "en", "libelle-personne", "{nom}");
    });
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    (dir, context)
}

/// Scenario "Valeur décrite" (`object-labels`).
#[test]
fn value_described() {
    let _lock = lock_log_tests();
    let (_dir, context) = described(serde_json::json!({ "path": "nombre_enfants" }));
    assert_eq!(person_label(&context, "Martin", "fr"), "Aucun");
    assert_eq!(person_label(&context, "Dupont", "fr"), "2");
}

/// Scenario "Libellé d'un objet" (`class-presentations`).
#[test]
fn label_of_an_object_with_a_value_described() {
    let _lock = lock_log_tests();
    let (_dir, context) = described(serde_json::json!({ "text": "libelle-personne" }));
    assert_eq!(person_label(&context, "Martin", "fr"), "Martin (Aucun)");
    assert_eq!(person_label(&context, "Dupont", "fr"), "Dupont (2)");
}

/// A template that cites no attribute never shows the label of its class: a label of the class
/// missing in the language is not reported.
#[test]
fn template_without_attribute_and_class_label_missing() {
    let _lock = lock_log_tests();
    let dir = directory_edited(|app| {
        presentation_of(app, "Annuaire")["label"] =
            serde_json::json!({ "text": "libelle-annuaire" });
        add_label(app, "fr", "libelle-annuaire", "Tout l'annuaire");
        add_label(app, "en", "libelle-annuaire", "Whole directory");
        remove_labels(app, "fr", &["Annuaire"]);
    });
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    let (labels, missing) = labels_in(&context, "fr");
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(
        labels.text(context.document().store(), annuaire(&context)),
        "Tout l'annuaire"
    );
}
