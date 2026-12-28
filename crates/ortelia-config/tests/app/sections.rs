//! The sections of a presentation, inherited one by one (specification `class-presentations`).

use super::*;

/// The application `VALID` with the given presentations, checked against the model where
/// `Employe` inherits from `Personne`; and the classes `Personne` and `Employe`.
fn inherited_sections(presentations: &str) -> (Arc<Model>, CheckedApp, ClassId, ClassId) {
    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(presentations)
        .check(&model)
        .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let employe = model.class_id("Employe").expect("Employe");
    (model, checked, personne, employe)
}

/// A form of one field, for the attribute `path`.
fn one_field_form(path: &str) -> String {
    format!(r#"{{ "elements": [ {{ "_type_": "Field", "path": "{path}" }} ] }}"#)
}

/// Scenario "Sous-classe qui ne déclare qu'une table".
#[test]
fn subclass_that_declares_only_a_table() {
    let (model, checked, personne, employe) = inherited_sections(&format!(
        r#"[ {{ "class": "Personne", "label": {{ "path": "nom" }}, "form": {} }},
             {{ "class": "Employe", "table": {{ "columns": [ {{ "path": "matricule" }} ] }} }} ]"#,
        one_field_form("nom")
    ));
    assert_eq!(
        checked.table_of(&model, SetId::DEFAULT, employe),
        checked.presentations()[&employe].table.as_ref()
    );
    assert!(checked.table_of(&model, SetId::DEFAULT, employe).is_some());
    assert_eq!(
        checked.label_of(&model, SetId::DEFAULT, employe),
        model
            .class(personne)
            .attribute("nom")
            .map(|attr| CheckedLabel::Value(Shown::Attribute(attr)))
            .as_ref()
    );
    assert_eq!(
        checked.form_of(&model, SetId::DEFAULT, employe),
        checked.presentations()[&personne].form.as_ref()
    );
    assert!(checked.form_of(&model, SetId::DEFAULT, employe).is_some());
}

/// Scenario "Section redéclarée".
#[test]
fn section_declared_again() {
    let (model, checked, personne, employe) = inherited_sections(&format!(
        r#"[ {{ "class": "Personne", "form": {} }}, {{ "class": "Employe", "form": {} }} ]"#,
        one_field_form("nom"),
        one_field_form("matricule")
    ));
    let form = checked
        .form_of(&model, SetId::DEFAULT, employe)
        .expect("form");
    assert_eq!(Some(form), checked.presentations()[&employe].form.as_ref());
    assert_ne!(Some(form), checked.presentations()[&personne].form.as_ref());
}

/// Scenario "Classe sans présentation".
#[test]
fn class_without_presentation() {
    let (model, checked, personne, employe) = inherited_sections(
        r#"[ { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] } } ]"#,
    );
    assert!(!checked.presentations().contains_key(&employe));
    let table = checked
        .table_of(&model, SetId::DEFAULT, employe)
        .expect("table");
    assert_eq!(
        Some(table),
        checked.presentations()[&personne].table.as_ref()
    );
}

/// Scenario "Section déclarée par aucune classe".
#[test]
fn section_declared_by_no_class() {
    let (model, checked, _, employe) = inherited_sections(
        r#"[ { "class": "Personne", "table": { "columns": [ { "path": "nom" } ] } },
             { "class": "Employe", "label": { "path": "nom" } } ]"#,
    );
    assert_eq!(checked.form_of(&model, SetId::DEFAULT, employe), None);
}

/// Scenarios "Bandeau retiré" and "Bandeau par défaut" (`app-config`, « Bandeau d'un formulaire
/// déclaré »).
#[test]
fn banner_of_a_form() {
    let model = directory_model();
    let form = |content: &str| {
        let checked = with_content(&split(&[TABLE_CONTENT, content]))
            .check(&model)
            .expect("check");
        match checked.window.views()[1] {
            CheckedView::Form { banner, .. } => *banner,
            other => panic!("{other:?}"),
        }
    };
    assert!(form(FORM_CONTENT));
    let without = FORM_CONTENT.replace(
        r#""class": "Personne""#,
        r#""class": "Personne", "banner": false"#,
    );
    assert_ne!(without, FORM_CONTENT);
    assert!(!form(&without));
}

/// Scenario "Clé citée par une source" (`labels`): the label of a source is a key used.
#[test]
fn key_cited_by_a_source() {
    let mut app = with_text("source-s", &[("fr", "Personnes"), ("en", "Persons")]);
    let ortelia_config::SourceDef::File(file) = &mut app.sources[0] else {
        panic!("a file source")
    };
    file.label = Some("source-s".to_owned());
    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(checked.warnings, []);
    assert_eq!(checked.sources[0].label.as_deref(), Some("source-s"));
}
