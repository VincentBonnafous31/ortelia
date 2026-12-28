//! The contents shown in a form: in a table, by site, in columns.

use super::*;

/// The form of `Annuaire` with the given elements, checked against the directory model.
fn directory_form(elements: &str) -> Result<CheckedGrid, Vec<ConfigError>> {
    let model = directory_model();
    let app = with_presentations(&format!(
        r#"[ {{ "class": "Annuaire", "form": {{ "elements": [ {elements} ] }} }} ]"#
    ));
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    app.check(&model).map(|checked| {
        checked.presentations()[&annuaire]
            .form
            .clone()
            .expect("form")
    })
}

/// Scenario "Champ d'une référence de contenance".
#[test]
fn field_of_a_containment_reference() {
    let grid = directory_form(r#"{ "_type_": "Field", "path": "personnes" }"#)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let model = directory_model();
    let annuaire = model.class(model.class_id("Annuaire").expect("Annuaire"));
    let [CheckedElement::Content(content)] = grid.elements.as_slice() else {
        panic!("{:?}", grid.elements);
    };
    assert_eq!(Some(content.reference), annuaire.reference("personnes"));
    assert_eq!(content.label, None);
}

/// Scenario "Widget d'un contenu".
#[test]
fn widget_of_a_content_is_refused() {
    let errors = directory_form(
        r#"{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }"#,
    )
    .expect_err("refused");
    assert_eq!(
        errors,
        [ConfigError::ContentWidget {
            class: "Annuaire".into(),
            location: "form.elements[0]".into(),
            path: "personnes".into()
        }]
    );
    let message = errors[0].to_string();
    for part in ["Annuaire", "form.elements[0]", "personnes"] {
        assert!(message.contains(part), "{part}: {message}");
    }
}

/// The table of the content `path`, as a field.
fn table_field(path: &str) -> String {
    format!(
        r#"{{ "_type_": "Field", "path": "{path}", "widget": {{ "_type_": "ContentTable" }} }}"#
    )
}

/// Scenario "Contenu en table".
#[test]
fn content_in_a_table() {
    let grid = directory_form(&table_field("personnes")).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        matches!(grid.elements.as_slice(), [CheckedElement::Content(content)] if content.widget == (CheckedContentWidget::Table { filter: false, object_icon: false, columns: Vec::new(), toolbar: Vec::new(), row_per: None })),
        "{:?}",
        grid.elements
    );
}

/// Scenario "Table des icônes de l'application de design" (its table of icons is checked with the
/// whole file): the icon of the objects, asked for by a boolean.
#[test]
fn icons_of_the_rows_of_a_table() {
    let field = table_field("personnes").replace("\" }", "\", \"objectIcon\": true }");
    let grid = directory_form(&field).unwrap_or_else(|e| panic!("{e:?}"));
    let [CheckedElement::Content(content)] = grid.elements.as_slice() else {
        panic!("{:?}", grid.elements)
    };
    assert!(
        matches!(
            content.widget,
            CheckedContentWidget::Table {
                object_icon: true,
                filter: false,
                ..
            }
        ),
        "{:?}",
        content.widget
    );
}

/// The errors of a form of `class` whose only field is the table of `path`.
fn table_errors(model: &Model, class: &str, path: &str) -> Vec<ConfigError> {
    with_presentations(&format!(
        r#"[ {{ "class": "{class}", "form": {{ "elements": [ {} ] }} }} ]"#,
        table_field(path)
    ))
    .check(model)
    .expect_err("refused")
}

/// Scenario "Table pour un attribut".
#[test]
fn table_of_an_attribute_is_refused() {
    let errors = table_errors(&directory_model(), "Personne", "nom");
    assert_eq!(
        errors,
        [ConfigError::WidgetMismatch {
            class: "Personne".into(),
            location: "form.elements[0]".into(),
            path: "nom".into(),
            widget: "ContentTable",
            attr_type: "String".into(),
        }]
    );
}

/// Scenario "Référence simple", and a list that no concrete class suits.
#[test]
fn contents_that_have_no_table() {
    let refused = |class: &str, path: &str, reason| {
        [ConfigError::ContentTarget {
            class: class.into(),
            location: "form.elements[0]".into(),
            path: path.into(),
            widget: "ContentTable",
            reason,
        }]
    };
    assert_eq!(
        table_errors(&directory_model(), "Racine", "annuaire"),
        refused("Racine", "annuaire", ContentRefusal::NotAList)
    );
    let model = compile(
        r#"{ "formatVersion": "0.10", "packages": [ { "name": "p", "classes": [
             { "name": "Racine", "references": [ { "name": "formes", "type": "Forme", "upperBound": -1 },
                                                 { "name": "annuaire", "type": "Annuaire" } ] },
             { "name": "Annuaire", "references": [ { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
             { "name": "Personne", "attributes": [ { "name": "nom", "type": "String" } ] },
             { "name": "Forme", "abstract": true } ] } ] }"#,
    );
    assert_eq!(
        table_errors(&model, "Racine", "formes"),
        refused("Racine", "formes", ContentRefusal::NoClass)
    );
}

/// The directory, with a second concrete class of persons, `Employe`, who holds `badges`, each
/// one for a site of the directory.
fn directory_with_badges() -> Arc<Model> {
    let mut file: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("JSON");
    let classes = file["packages"][0]["classes"]
        .as_array_mut()
        .expect("classes");
    let directory = (classes.iter_mut())
        .find(|c| c["name"] == "Annuaire")
        .expect("Annuaire");
    let sites = serde_json::json!({ "name": "sites", "type": "Site", "upperBound": -1 });
    directory["references"]
        .as_array_mut()
        .expect("references")
        .push(sites);
    classes.extend([
        serde_json::json!({ "name": "Employe", "superClass": "Personne", "references": [
            { "name": "badges", "type": "Badge", "upperBound": -1 } ] }),
        serde_json::json!({ "name": "Badge",
            "attributes": [ { "name": "numero", "type": "Int" } ],
            "references": [ { "name": "site", "type": "Site", "containment": false },
                            { "name": "autres", "type": "Site", "containment": false,
                              "upperBound": -1 } ] }),
        serde_json::json!({ "name": "Site",
            "attributes": [ { "name": "nom", "type": "String", "identifier": true } ] }),
    ]);
    compile(&file.to_string())
}

/// The form of `Employe` with the field `badges` of widget `widget` (none: `null`).
fn employee_form(widget: &str) -> String {
    format!(
        r#"{{ "class": "Employe", "form": {{ "elements": [
             {{ "_type_": "Field", "path": "nom" }},
             {{ "_type_": "Group", "elements": [
                {{ "_type_": "Field", "path": "badges" {widget} }} ] }} ] }} }}"#
    )
}

const BADGES_BY_SITE: &str =
    r#", "widget": { "_type_": "ContentColumns", "by": "site", "value": "numero" }"#;

/// Scenarios "Plusieurs classes", "Contenu en lignes dans une table" and "Contenu en colonnes
/// dans une table".
#[test]
fn rows_of_several_classes() {
    let model = directory_with_badges();
    let table = format!(
        r#"{{ "class": "Annuaire", "form": {{ "elements": [ {} ] }} }}"#,
        table_field("personnes")
    );
    // The form of `Employe` deduced from the model, then declared with its content in rows: shown
    // under the table, for the row selected.
    let rows = employee_form("");
    for presentations in [format!("[ {table} ]"), format!("[ {table}, {rows} ]")] {
        with_presentations(&presentations)
            .check(&model)
            .unwrap_or_else(|e| panic!("{e:?}"));
    }
    // In columns, declared after the table, then before it.
    let columns = employee_form(BADGES_BY_SITE);
    for presentations in [
        format!("[ {table}, {columns} ]"),
        format!("[ {columns}, {table} ]"),
    ] {
        with_presentations(&presentations)
            .check(&model)
            .unwrap_or_else(|e| panic!("{e:?}"));
    }
    // Two classes without content, one of them without a presentation.
    let hidden = r#"{ "class": "Employe", "form": { "elements": [
        { "_type_": "Field", "path": "nom" } ] } }"#;
    with_presentations(&format!("[ {table}, {hidden} ]"))
        .check(&model)
        .unwrap_or_else(|e| panic!("{e:?}"));
}

/// Scenario "Contenu en lignes sans colonne": without a cell, no row could be selected to show its
/// content. The rows are those of a set: the error is reported there, once.
#[test]
fn table_of_contents_alone() {
    let model = directory_with_badges();
    let table = format!(
        r#"{{ "class": "Annuaire", "form": {{ "elements": [ {} ] }} }}"#,
        table_field("personnes")
    );
    let nothing = r#"{ "class": "Personne", "form": { "elements": [
        { "_type_": "Separator" } ] } }"#;
    let badges = |widget: &str| {
        format!(
            r#"{{ "class": "Employe", "form": {{ "elements": [
                {{ "_type_": "Field", "path": "badges"{widget} }} ] }} }}"#
        )
    };
    let refused = with_presentations(&format!("[ {table}, {nothing}, {} ]", badges("")))
        .check(&model)
        .expect_err("refused");
    let place = |errors: &[ConfigError]| match errors {
        [
            ConfigError::ContentTarget {
                path,
                widget: "ContentTable",
                reason: ContentRefusal::NoColumn { content },
                ..
            },
        ] => (path.clone(), content.clone()),
        errors => panic!("{errors:?}"),
    };
    assert_eq!(
        place(&refused),
        ("personnes".to_owned(), "Employe.badges".to_owned())
    );
    // A content in columns gives cells.
    with_presentations(&format!(
        "[ {table}, {nothing}, {} ]",
        badges(BADGES_BY_SITE)
    ))
    .check(&model)
    .unwrap_or_else(|e| panic!("{e:?}"));
}

/// Specification "Contenu montré en colonnes": the reference and the attribute checked, both
/// errors reported, and a missing key.
#[test]
fn content_in_columns() {
    let model = directory_with_badges();
    let check =
        |widget: &str| with_presentations(&format!("[ {} ]", employee_form(widget))).check(&model);
    let checked = check(BADGES_BY_SITE).unwrap_or_else(|e| panic!("{e:?}"));
    let employee = model.class_id("Employe").expect("Employe");
    let badge = model.class(model.class_id("Badge").expect("Badge"));
    let form = checked.presentations()[&employee]
        .form
        .as_ref()
        .expect("form");
    let [_, CheckedElement::Group { grid, .. }] = form.elements.as_slice() else {
        panic!("{:?}", form.elements);
    };
    assert!(
        matches!(grid.elements.as_slice(), [CheckedElement::Content(content)]
        if content.widget == CheckedContentWidget::Columns {
            class: badge.id(),
            by: badge.reference("site").expect("site"),
            value: badge.attribute("numero").expect("numero"),
        }),
        "{:?}",
        grid.elements
    );
    let errors = |by: &str, value: &str| {
        check(&format!(
            r#", "widget": {{ "_type_": "ContentColumns", "by": "{by}", "value": "{value}" }}"#
        ))
        .expect_err("refused")
    };
    let place = || {
        (
            "Employe".to_owned(),
            "form.elements[1].elements[0]".to_owned(),
            "badges".to_owned(),
        )
    };
    let by = |by: &str| {
        let (class, location, path) = place();
        ConfigError::ContentColumnsBy {
            class,
            location,
            path,
            by: format!("Badge.{by}"),
        }
    };
    let value = |value: &str| {
        let (class, location, path) = place();
        ConfigError::ContentColumnsValue {
            class,
            location,
            path,
            value: format!("Badge.{value}"),
        }
    };
    // An attribute, a list of references, then an unknown name.
    assert_eq!(errors("numero", "numero"), [by("numero")]);
    assert_eq!(errors("autres", "numero"), [by("autres")]);
    assert_eq!(errors("lieu", "site"), [by("lieu"), value("site")]);
    for part in ["badges", "`Badge.lieu`"] {
        assert!(by("lieu").to_string().contains(part), "{part}");
    }
    // Out of a list of one class.
    let several = with_presentations(
        r#"[ { "class": "Annuaire", "form": { "elements": [ { "_type_": "Field", "path": "personnes",
             "widget": { "_type_": "ContentColumns", "by": "x", "value": "nom" } } ] } } ]"#,
    )
    .check(&model)
    .expect_err("refused");
    assert_eq!(
        several,
        [ConfigError::ContentTarget {
            class: "Annuaire".into(),
            location: "form.elements[0]".into(),
            path: "personnes".into(),
            widget: "ContentColumns",
            reason: ContentRefusal::NotOneClass,
        }]
    );
    // A missing key: the file is not read.
    let text = VALID.replace(
        r#""presentations": {}, "labels""#,
        &format!(
            r#""presentations": {{ "items": [ {} ] }}, "labels""#,
            employee_form(r#", "widget": { "_type_": "ContentColumns", "value": "numero" }"#)
        ),
    );
    let error = AppFile::parse(&text).expect_err("no `by`").to_string();
    assert!(error.contains("by"), "{error}");
}
