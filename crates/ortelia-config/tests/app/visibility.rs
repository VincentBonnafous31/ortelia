//! The visibility of the elements of a form.

use super::*;

/// Scenarios "Groupe visible selon le type de base" (on the directory: a group shown by a
/// comparison through no reference) and "Élément sans condition".
#[test]
fn visible_condition_of_an_element() {
    let form = checked_form(
        "",
        r#"{ "_type_": "Group",
             "visible": { "_type_": "Compare", "path": "nom", "op": "EQ", "value": "Dupont" },
             "elements": [ { "_type_": "Field", "path": "prenom",
                             "visible": { "_type_": "IsSet", "path": "nom" } } ] },
           { "_type_": "Separator" },
           { "_type_": "Text", "label": "aide",
             "visible": { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "nom" } } }"#,
    );
    let CheckedElement::Group { visible, grid, .. } = &form.elements[0] else {
        panic!("group");
    };
    assert!(visible.is_some());
    let CheckedElement::Field(field) = &grid.elements[0] else {
        panic!("field");
    };
    assert!(field.visible.is_some());
    assert!(matches!(
        form.elements[1],
        CheckedElement::Separator { visible: None, .. }
    ));
    assert!(matches!(
        form.elements[2],
        CheckedElement::Text {
            visible: Some(_),
            ..
        }
    ));
}

/// Scenario "Condition mal formée": refused by the reading, which cites the missing key.
#[test]
fn malformed_visible_condition() {
    let message = form_parse_error(
        r#"{ "_type_": "Field", "path": "nom", "visible": { "_type_": "Compare", "path": "nom" } }"#,
    );
    assert!(message.contains("op"), "{message}");
}

/// The location of the only condition error of `errors`.
fn condition_location(errors: &[ConfigError]) -> &str {
    match errors {
        [ConfigError::Condition { class, error }] => {
            assert_eq!(class, "Personne");
            &error.location
        }
        other => panic!("{other:?}"),
    }
}

/// Scenarios "Chemin inconnu" and "Condition dans un groupe".
#[test]
fn visible_condition_checked_against_the_class() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "nom" },
           { "_type_": "Separator", "visible": { "_type_": "IsSet", "path": "prenon" } }"#,
    );
    assert_eq!(condition_location(&errors), "form.elements[1].visible");
    let message = errors[0].to_string();
    for part in ["Personne", "form.elements[1].visible", "prenon"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "elements": [ { "_type_": "Field", "path": "nom" },
             { "_type_": "Field", "path": "nom" },
             { "_type_": "Field", "path": "prenom", "visible":
               { "_type_": "Compare", "path": "nombre_enfants", "op": "EQ", "value": "beaucoup" } } ] }"#,
    );
    assert_eq!(
        condition_location(&errors),
        "form.elements[0].elements[2].visible"
    );
}

/// Scenario "Erreur de condition et erreur d'étendue", and both errors of a field whose
/// condition and attribute are wrong.
#[test]
fn every_error_of_a_visible_condition_is_reported() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "nom", "visible": { "_type_": "IsSet", "path": "x" } },
           { "_type_": "Separator", "cell": { "span": 5 } }"#,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(matches!(errors[0], ConfigError::Condition { .. }));
    assert!(matches!(errors[1], ConfigError::SpanOutOfGrid { .. }));
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "prenon", "visible": { "_type_": "IsSet", "path": "x" } }"#,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
}
