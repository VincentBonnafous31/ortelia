//! The forms: their grid, their elements and the widgets of their fields.

use super::*;

const FIELD_NOM: &str = r#"{ "_type_": "Field", "path": "nom" }"#;

/// Scenario "Présentation avec formulaire seul".
#[test]
fn presentation_with_a_form_only() {
    let model = directory_model();
    let checked = with_presentations(&person_form("", FIELD_NOM))
        .check(&model)
        .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let presentation = &checked.presentations()[&personne];
    assert_eq!(presentation.table, None);
    assert!(presentation.form.is_some());
}

/// Scenario "Formulaire de l'annuaire".
#[test]
fn form_of_the_directory() {
    let app = AppFile::parse(&test_file("annuaire/app.json")).expect("parse");
    let person = app
        .presentations
        .items
        .iter()
        .find(|p| p.class == "Personne");
    let form = person.and_then(|p| p.form.as_ref()).expect("form");
    let kinds: Vec<&str> = form
        .elements
        .iter()
        .map(|element| match element {
            Element::Field(_) => "Field",
            Element::Group(_) => "Group",
            Element::Separator(_) => "Separator",
            Element::Text(_) => "Text",
            Element::Tabs(_) => "Tabs",
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "Group",
            "Field",
            "Field",
            "Field",
            "Field",
            "Field",
            "Separator",
            "Field"
        ]
    );
    let Element::Group(group) = &form.elements[0] else {
        panic!("a group")
    };
    assert_eq!(group.label.as_deref(), Some("personne-identite"));
    assert_eq!(group.elements.len(), 3);
    let Element::Field(notes) = &form.elements[7] else {
        panic!("a field")
    };
    assert_eq!(notes.path, "notes");

    let model = directory_model();
    let checked = app.check(&model).expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let grid = checked.presentations()[&personne]
        .form
        .as_ref()
        .expect("form");
    let CheckedElement::Field(notes) = &grid.elements[7] else {
        panic!("a field")
    };
    assert_eq!(notes.widget, CheckedWidget::TextArea { rows: 5 });
    assert_eq!(notes.label_cell.span, 2);
    assert_eq!(
        notes.cell,
        CheckedCell {
            span: 2,
            new_row: true
        }
    );
}

/// Scenario "Élément inconnu", and an unknown widget of a field.
#[test]
fn unknown_element() {
    let message = form_parse_error(r#"{ "_type_": "Button" }"#);
    assert!(message.contains("Button"), "{message}");
    let message = form_parse_error(
        r#"{ "_type_": "Field", "path": "nom", "widget": { "_type_": "Slider" } }"#,
    );
    assert!(message.contains("Slider"), "{message}");
    // A key of too many in an element, a cell and a widget.
    for element in [
        r#"{ "_type_": "Separator", "titre": "x" }"#,
        r#"{ "_type_": "Separator", "cell": { "rowSpan": 2 } }"#,
        r#"{ "_type_": "Field", "path": "nom", "widget": { "_type_": "TextField", "rows": 2 } }"#,
    ] {
        let message = form_parse_error(element);
        assert!(message.contains("unknown field"), "{element}: {message}");
    }
}

/// Scenarios "Champ sans attribut" and "Champ minimal".
#[test]
fn keys_of_a_field() {
    let message = form_parse_error(r#"{ "_type_": "Field" }"#);
    assert!(message.contains("`path`"), "{message}");
    let app = with_presentations(&person_form("", FIELD_NOM));
    let form = app.presentations.items[0].form.as_ref().expect("form");
    let Element::Field(field) = &form.elements[0] else {
        panic!("a field")
    };
    assert_eq!(
        field,
        &FieldDef {
            path: "nom".into(),
            widget: None,
            label: None,
            label_cell: None,
            cell: None,
            visible: None
        }
    );
}

/// Scenarios "Groupe imbriqué" and "Texte sans clé"; a group without elements, a separator.
#[test]
fn keys_of_a_group_a_separator_and_a_text() {
    let nested = format!(
        r#"{{ "_type_": "Group", "elements": [ {FIELD_NOM},
             {{ "_type_": "Group", "label": "Personne.adresse", "elements": [ {FIELD_NOM} ] }} ] }}"#
    );
    let grid = checked_form("", &nested);
    let CheckedElement::Group { label, grid, .. } = &grid.elements[0] else {
        panic!("a group")
    };
    assert_eq!(label, &None);
    assert!(matches!(grid.elements[0], CheckedElement::Field(_)));
    let CheckedElement::Group { label, grid, .. } = &grid.elements[1] else {
        panic!("a group in the group")
    };
    assert_eq!(label.as_deref(), Some("Personne.adresse"));
    assert_eq!(grid.elements.len(), 1);

    let message = form_parse_error(r#"{ "_type_": "Text" }"#);
    assert!(message.contains("`label`"), "{message}");
    let grid = checked_form(
        "",
        r#"{ "_type_": "Group" }, { "_type_": "Separator" },
           { "_type_": "Text", "label": "personne-aide" }"#,
    );
    let CheckedElement::Group { grid: inner, .. } = &grid.elements[0] else {
        panic!("a group")
    };
    assert!(inner.elements.is_empty());
    assert_eq!(
        grid.elements[2],
        CheckedElement::Text {
            label: "personne-aide".into(),
            cell: CheckedCell::ONE,
            visible: None
        }
    );
}

/// Scenarios "Grille par défaut", "Grille vide" and "Poids négatif"; the default spans.
#[test]
fn grid_of_a_form() {
    let grid = checked_form(
        "",
        r#"{ "_type_": "Group" }, { "_type_": "Separator" }, { "_type_": "Field", "path": "nom" }"#,
    );
    assert_eq!(grid.grow, [0.0, 1.0]);
    let full_row = CheckedCell {
        span: 2,
        new_row: false,
    };
    let CheckedElement::Group {
        grid: inner, cell, ..
    } = &grid.elements[0]
    else {
        panic!("a group")
    };
    assert_eq!((inner.grow.as_slice(), *cell), (&[0.0, 1.0][..], full_row));
    assert_eq!(
        grid.elements[1],
        CheckedElement::Separator {
            cell: full_row,
            visible: None
        }
    );
    let CheckedElement::Field(field) = &grid.elements[2] else {
        panic!("a field")
    };
    assert_eq!(
        (field.label_cell, field.cell),
        (CheckedCell::ONE, CheckedCell::ONE)
    );
    // A separator takes the whole row of a grid of four columns.
    let grid = checked_form(
        r#""columns": [ {}, { "grow": 1 }, {}, { "grow": 2.5 } ],"#,
        r#"{ "_type_": "Separator" }"#,
    );
    assert_eq!(grid.grow, [0.0, 1.0, 0.0, 2.5]);
    assert_eq!(
        grid.elements[0],
        CheckedElement::Separator {
            cell: CheckedCell {
                span: 4,
                new_row: false
            },
            visible: None
        }
    );

    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "columns": [ {}, { "grow": -1 } ] }"#,
    );
    assert_eq!(
        errors,
        [ConfigError::GrowValue {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            index: 1
        }]
    );
    assert!(errors[0].to_string().contains("`grow`"), "{}", errors[0]);
    // Finite, but beyond the range of the weights the grid computes with.
    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "columns": [ {}, { "grow": 1e39 } ] }"#,
    );
    assert!(
        matches!(&errors[..], [ConfigError::GrowValue { index: 1, .. }]),
        "{errors:?}"
    );
}

/// Scenarios "Étendue trop grande" and "Étendue nulle"; the span of a cell within a group.
#[test]
fn span_of_a_cell() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "nom", "cell": { "span": 3 } }"#,
    );
    assert_eq!(
        errors,
        [ConfigError::SpanOutOfGrid {
            class: "Personne".into(),
            location: "form.elements[0].cell".into(),
            span: 3,
            columns: 2
        }]
    );
    let message = errors[0].to_string();
    assert!(message.contains('3') && message.contains('2'), "{message}");
    let errors = form_errors("", r#"{ "_type_": "Separator", "cell": { "span": 0 } }"#);
    assert!(
        matches!(&errors[..], [ConfigError::SpanOutOfGrid { span: 0, .. }]),
        "{errors:?}"
    );
    assert!(errors[0].to_string().contains("`span`"), "{}", errors[0]);
    // The span of an element is checked against the grid that holds it: three columns in the
    // group, two in the form.
    let grid = checked_form(
        "",
        r#"{ "_type_": "Group", "columns": [ {}, {}, {} ], "elements": [
             { "_type_": "Separator", "cell": { "span": 3 } } ] }"#,
    );
    assert_eq!(grid.elements.len(), 1);
}

/// Scenarios "Attribut inconnu" and "Attribut montré deux fois"; an inherited attribute.
#[test]
fn fields_checked_against_the_model() {
    let errors = form_errors("", r#"{ "_type_": "Field", "path": "prenon" }"#);
    assert_eq!(
        errors,
        [ConfigError::UnknownField {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            path: "prenon".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne") && message.contains("prenon"),
        "{message}"
    );
    let grid = checked_form(
        "",
        &format!(r#"{FIELD_NOM}, {{ "_type_": "Group", "elements": [ {FIELD_NOM} ] }}"#),
    );
    assert_eq!(grid.elements.len(), 2);

    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(
        r#"[ { "class": "Employe", "form": { "elements": [
               { "_type_": "Field", "path": "nom" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let employe = model.class_id("Employe").expect("Employe");
    let form = checked.presentations()[&employe]
        .form
        .as_ref()
        .expect("form");
    let CheckedElement::Field(field) = &form.elements[0] else {
        panic!("a field")
    };
    assert_eq!(
        field.shown.attribute().expect("attribute").owner(),
        model.class_id("Personne").expect("Personne")
    );
}

/// A field of `path` with the given widget.
fn field_with(path: &str, widget: &str) -> String {
    format!(r#"{{ "_type_": "Field", "path": "{path}", "widget": {widget} }}"#)
}

/// The widget of the only field of a form of `Personne`, checked.
fn checked_widget(path: &str, widget: &str) -> CheckedWidget {
    match &checked_form("", &field_with(path, widget)).elements[0] {
        CheckedElement::Field(field) => field.widget.clone(),
        other => panic!("a field: {other:?}"),
    }
}

/// Scenarios "Zone de texte", "Nombre de lignes hors limites", "Motif de date invalide" and
/// "Heure dans un champ de date"; the defaults.
#[test]
fn widgets_of_a_field() {
    assert_eq!(
        checked_widget("notes", r#"{ "_type_": "TextArea", "rows": 6 }"#),
        CheckedWidget::TextArea { rows: 6 }
    );
    assert_eq!(
        checked_widget("notes", r#"{ "_type_": "TextArea" }"#),
        CheckedWidget::TextArea { rows: 4 }
    );
    checked_widget("notes", r#"{ "_type_": "TextArea", "rows": 50 }"#);
    for rows in [0, 51] {
        let widget = format!(r#"{{ "_type_": "TextArea", "rows": {rows} }}"#);
        let errors = form_errors("", &field_with("notes", &widget));
        assert_eq!(
            errors,
            [ConfigError::TextAreaRows {
                class: "Personne".into(),
                location: "form.elements[0]".into(),
                rows
            }]
        );
        let message = errors[0].to_string();
        assert!(
            message.contains("`rows`") && message.contains(&rows.to_string()),
            "{message}"
        );
    }

    let errors = form_errors(
        "",
        &field_with(
            "date_naissance",
            r#"{ "_type_": "DateField", "format": "dd/QQ/yyyy" }"#,
        ),
    );
    assert!(
        matches!(&errors[..], [ConfigError::FieldPattern { path, pattern, error, .. }]
            if path == "date_naissance" && pattern == "dd/QQ/yyyy"
                && matches!(**error, PatternError::UnknownField(_))),
        "{errors:?}"
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("date_naissance") && message.contains("dd/QQ/yyyy"),
        "{message}"
    );
    let errors = form_errors(
        "",
        &field_with(
            "date_naissance",
            r#"{ "_type_": "DateField", "format": "dd/MM/yyyy HH:mm" }"#,
        ),
    );
    assert!(
        matches!(
            &errors[..],
            [ConfigError::FieldPattern { error, .. }] if matches!(**error, PatternError::TimeInDate(_))
        ),
        "{errors:?}"
    );
    assert!(errors[0].to_string().contains("date_naissance"));
    // A time in the pattern of a date-time field, and the default patterns.
    assert!(matches!(
        checked_widget(
            "inscription",
            r#"{ "_type_": "DateTimeField", "format": "dd/MM/yyyy HH:mm" }"#
        ),
        CheckedWidget::DateTime(Some(_))
    ));
    assert_eq!(
        checked_widget("date_naissance", r#"{ "_type_": "DateField" }"#),
        CheckedWidget::Date(None)
    );
}

/// Scenarios "Case pour un texte" and "Boutons radio pour un énuméré"; each widget with a type
/// it suits, and the default widgets.
#[test]
fn widget_suits_its_attribute() {
    let errors = form_errors("", &field_with("nom", r#"{ "_type_": "CheckBox" }"#));
    assert_eq!(
        errors,
        [ConfigError::WidgetMismatch {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            path: "nom".into(),
            widget: "CheckBox",
            attr_type: "String".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["nom", "CheckBox", "String"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    assert_eq!(
        checked_widget("situation", r#"{ "_type_": "RadioGroup" }"#),
        CheckedWidget::RadioGroup
    );
    for (path, widget) in [
        ("nom", "TextField"),
        ("notes", "TextArea"),
        ("nombre_enfants", "NumberField"),
        ("taille", "NumberField"),
        ("contact_autorise", "CheckBox"),
        ("situation", "ComboBox"),
        ("date_naissance", "DateField"),
        ("inscription", "DateTimeField"),
        ("nom", "ColorField"),
        ("nom", "UnitField"),
    ] {
        checked_widget(path, &format!(r#"{{ "_type_": "{widget}" }}"#));
    }
    // Scenarios "Champ de couleur" and "Couleur pour un entier".
    assert_eq!(
        checked_widget("nom", r#"{ "_type_": "ColorField" }"#),
        CheckedWidget::Color
    );
    // Scenario "Champ d'unité".
    assert_eq!(
        checked_widget("nom", r#"{ "_type_": "UnitField" }"#),
        CheckedWidget::Unit
    );
    let errors = form_errors(
        "",
        &field_with("nombre_enfants", r#"{ "_type_": "ColorField" }"#),
    );
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0].to_string();
    for part in ["nombre_enfants", "ColorField", "Int"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    // A situation in a number field: the name of the enum.
    assert!(matches!(
        &form_errors("", &field_with("situation", r#"{ "_type_": "NumberField" }"#))[..],
        [ConfigError::WidgetMismatch { attr_type, .. }] if attr_type == "SituationFamiliale"
    ));
    // Without widget, the default of the type.
    let grid = checked_form(
        "",
        r#"{ "_type_": "Field", "path": "taille" }, { "_type_": "Field", "path": "situation" }"#,
    );
    let widgets: Vec<&CheckedWidget> = grid
        .elements
        .iter()
        .map(|element| match element {
            CheckedElement::Field(field) => &field.widget,
            other => panic!("a field: {other:?}"),
        })
        .collect();
    assert_eq!(
        widgets,
        [
            &CheckedWidget::NumberField {
                look: NumberLook::default(),
                place: UnitPlace::Label
            },
            &CheckedWidget::ComboBox
        ]
    );
}

/// Scenarios "Erreur dans un groupe" and "Deux erreurs".
#[test]
fn errors_of_a_form_are_located() {
    let errors = form_errors(
        "",
        r#"{ "_type_": "Group", "elements": [
             { "_type_": "Field", "path": "nom" }, { "_type_": "Field", "path": "nom" },
             { "_type_": "Field", "path": "prenon" } ] }"#,
    );
    assert_eq!(
        errors,
        [ConfigError::UnknownField {
            class: "Personne".into(),
            location: "form.elements[0].elements[2]".into(),
            path: "prenon".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["Personne", "form.elements[0].elements[2]", "prenon"] {
        assert!(message.contains(part), "{part}: {message}");
    }
    let errors = form_errors(
        "",
        r#"{ "_type_": "Field", "path": "x" }, { "_type_": "Separator", "cell": { "span": 5 } }"#,
    );
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(matches!(errors[0], ConfigError::UnknownField { .. }));
    assert!(matches!(
        errors[1],
        ConfigError::SpanOutOfGrid {
            span: 5,
            columns: 2,
            ..
        }
    ));
}
