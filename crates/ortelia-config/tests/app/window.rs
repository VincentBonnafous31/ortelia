//! The languages, the window and its views.

use super::*;

/// Scenario "Liste vide".
#[test]
fn no_language() {
    let errors = check_errors(
        &AppFile::parse(&with_languages("[]")).expect("parse"),
        &directory_model(),
    );
    assert_eq!(errors, [ConfigError::NoLanguage]);
    assert!(errors[0].to_string().contains("languages"), "{}", errors[0]);
}

/// A language as a mere text, the former form: refused, with its line.
#[test]
fn language_as_a_text() {
    let error = json_error(&with_languages(r#"["fr", "en"]"#));
    assert!(error.to_string().contains("line 11"), "{error}");
}

/// Scenario "Langue en double".
#[test]
fn duplicate_language() {
    let errors = check_errors(
        &AppFile::parse(&with_languages(r#"[{ "code": "fr" }, { "code": "fr" }]"#)).expect("parse"),
        &directory_model(),
    );
    assert_eq!(
        errors,
        [ConfigError::DuplicateLanguage { lang: "fr".into() }]
    );
    assert!(errors[0].to_string().contains("`fr`"), "{}", errors[0]);
}

/// The languages and the window are required.
#[test]
fn languages_and_window_are_required() {
    let without_languages = VALID.replace(r#""labels": { "languages": [{ "code": "fr" }] },"#, "");
    assert!(parse_error(&without_languages).contains("`labels`"));
    let end = VALID.find(",\n  \"window\"").expect("window");
    let without_window = format!("{}\n}}", &VALID[..end]);
    let message = parse_error(&without_window);
    assert!(message.contains("`window`"), "{message}");
}

/// Scenario "Fenêtre de l'annuaire".
#[test]
fn window_of_the_directory() {
    let checked = AppFile::parse(&test_file("annuaire/app.json"))
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked.window.title.as_deref(), Some("annuaire-titre"));
    assert_eq!(
        checked.labels.text("fr", "annuaire-titre"),
        Some("Annuaire")
    );
    assert_eq!(
        (checked.window.width, checked.window.height),
        (Some(1000), Some(700))
    );
}

/// Scenario "Titre par défaut".
#[test]
fn default_title() {
    let text = with_window(&format!(r#"{{ "content": {TABLE_CONTENT} }}"#));
    let checked = AppFile::parse(&text)
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked.window.title, None);
    assert_eq!((checked.window.width, checked.window.height), (None, None));
}

/// Scenario "Taille hors limites", for the width and the height; the limits are accepted.
#[test]
fn window_size_out_of_range() {
    let check = |width: u32, height: u32| {
        let text = with_window(&format!(
            r#"{{ "width": {width}, "height": {height}, "content": {TABLE_CONTENT} }}"#
        ));
        AppFile::parse(&text)
            .expect("parse")
            .check(&directory_model())
    };
    let errors = check(50, 700).expect_err("50");
    assert_eq!(
        errors,
        [ConfigError::WindowSize {
            key: "width",
            value: 50
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("width") && message.contains("50"),
        "{message}"
    );
    assert_eq!(
        check(1000, 10_001).expect_err("height"),
        [ConfigError::WindowSize {
            key: "height",
            value: 10_001
        }]
    );
    check(200, 10_000).expect("limits");
}

/// Scenario "Vue table".
#[test]
fn table_view() {
    let app = AppFile::parse(&with_window(&format!(
        r#"{{ "content": {TABLE_CONTENT} }}"#
    )))
    .expect("parse");
    assert_eq!(
        app.window.content,
        Some(Content::View(ViewDef {
            id: "personnes".into(),
            weight: None,
            title: None,
            widget: Widget::Table(TableWidget {
                document: None,
                from: None,
                data: "/annuaire/personnes".into(),
                send: None,
                receive: vec![],
                follow_selection: None,
                toolbar: vec![],
                context_menu: vec![],
                presentations: None
            }),
        }))
    );
}

/// Scenarios "Conteneur inconnu" and "Widget inconnu".
#[test]
fn unknown_container() {
    let message = parse_error(&with_window(r#"{ "content": { "_type_": "Tabs" } }"#));
    assert!(message.contains("Tabs"), "{message}");
    let message = parse_error(&with_window(&format!(
        r#"{{ "content": {} }}"#,
        TABLE_CONTENT.replace(r#""Table""#, r#""Chart""#)
    )));
    assert!(message.contains("Chart"), "{message}");
}

/// Scenario "Vue formulaire".
#[test]
fn form_view() {
    let app = with_content(&split(&[TABLE_CONTENT, FORM_CONTENT]));
    let Some(Content::Split(split)) = &app.window.content else {
        panic!("a split")
    };
    assert_eq!(
        split.children[1],
        Content::View(ViewDef {
            id: "proprietes".into(),
            weight: None,
            title: None,
            widget: Widget::Form(FormWidget {
                class: Some("Personne".into()),
                send: None,
                receive: vec![],
                banner: None,
                presentations: None
            }),
        })
    );
    let model = directory_model();
    let checked = app.check(&model).expect("check");
    assert_eq!(
        checked.window.views()[1],
        &CheckedView::Form {
            id: "proprietes".into(),
            class: Some(model.class_id("Personne").expect("Personne")),
            banner: true,
            set: SetId::DEFAULT
        }
    );
    // A form is not a table view.
    assert_eq!(checked.window.table_views().len(), 1);
}

/// Scenario "Formulaire sans classe".
#[test]
fn form_without_class() {
    let without_class = FORM_CONTENT.replace(r#", "class": "Personne""#, "");
    let checked = with_content(&split(&[TABLE_CONTENT, &without_class]))
        .check(&directory_model())
        .expect("check");
    assert_eq!(
        checked.window.views()[1],
        &CheckedView::Form {
            id: "proprietes".into(),
            class: None,
            banner: true,
            set: SetId::DEFAULT
        }
    );
}

/// Scenario "Classe inconnue" (form view); an abstract class is accepted.
#[test]
fn form_of_an_unknown_class() {
    let errors = content_errors(&split(&[
        TABLE_CONTENT,
        &FORM_CONTENT.replace("Personne", "Persone"),
    ]));
    assert_eq!(
        errors,
        [ConfigError::UnknownWidgetClass {
            view: "proprietes".into(),
            class: "Persone".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`proprietes`") && message.contains("`Persone`"),
        "{message}"
    );
    let abstract_form = r#"{ "_type_": "View", "id": "f",
        "widget": { "_type_": "Form", "class": "Forme" } }"#;
    let text = with_window(&format!(
        r#"{{ "content": {} }}"#,
        split(&[TABLE_CONTENT, abstract_form]).replace("/annuaire/personnes", "/a/items")
    ));
    AppFile::parse(&text)
        .expect("parse")
        .check(&compile(SMALL_MODEL))
        .expect("abstract class");
}

/// Unknown keys are refused in a view and in a table, despite the internal tag (design.md,
/// Risks); the message names the key.
#[test]
fn unknown_keys_in_polymorphic_objects() {
    let in_view = TABLE_CONTENT.replace(r#""id""#, r#""titre": "x", "id""#);
    let message = parse_error(&with_window(&format!(r#"{{ "content": {in_view} }}"#)));
    assert!(message.contains("titre"), "{message}");
    let in_table = TABLE_CONTENT.replace(r#""_type_": "Table""#, r#""_type_": "Table", "x": 1"#);
    let message = parse_error(&with_window(&format!(r#"{{ "content": {in_table} }}"#)));
    assert!(message.contains("`x`"), "{message}");
    // A missing `_type_` is refused too.
    let untyped = TABLE_CONTENT.replace(r#""_type_": "View", "#, "");
    let message = parse_error(&with_window(&format!(r#"{{ "content": {untyped} }}"#)));
    assert!(message.contains("_type_"), "{message}");
}

/// Scenario "Données de l'annuaire" is in `application_of_the_directory`; scenario "Données
/// qui ne sont pas une liste", and the other errors of the data path.
#[test]
fn data_of_a_view() {
    let model = directory_model();
    let errors = check_errors(&app_with("Racine", "/annuaire", &[]), &model);
    assert_eq!(
        errors,
        [ConfigError::DataNotList {
            view: "v".into(),
            segment: "annuaire".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`v`") && message.contains("`annuaire` is not a list"),
        "{message}"
    );
    assert_eq!(
        check_errors(&app_with("Racine", "/annuaire/persones", &[]), &model),
        [ConfigError::UnknownDataSegment {
            view: "v".into(),
            segment: "persones".into(),
            class: "Annuaire".into()
        }]
    );
    for data in ["/", "annuaire", "/annuaire/"] {
        assert_eq!(
            check_errors(&app_with("Racine", data, &[]), &model),
            [ConfigError::InvalidData {
                view: "v".into(),
                data: data.into()
            }],
            "{data}"
        );
    }
    // An abstract single reference can be traversed by a view.
    let checked = app_with("Racine", "/forme/sommets", &[])
        .check(&compile(SMALL_MODEL))
        .expect("abstract traversed");
    assert_eq!(checked.window.table_views()[0].data.len(), 2);
}

/// Scenarios "Liste à travers une autre" and "Référence d'une sous-classe"; a tree starts from one
/// object: its data do not cross a list.
#[test]
fn table_data_across_lists() {
    let network = network_model();
    let checked = app_with("Reseau", "/stations/interventions", &[])
        .check(&network)
        .expect("a list crossed");
    let table = checked.window.table_views()[0];
    assert_eq!(network.class(table.class).name(), "Intervention");
    assert_eq!(table.data.len(), 2);

    let measures = app_with("Reseau", "/stations/equipements/mesures", &[]);
    assert_eq!(
        check_errors(&measures, &network),
        [ConfigError::UnknownDataSegment {
            view: "v".into(),
            segment: "mesures".into(),
            class: "Equipement".into()
        }]
    );

    let tree = with_content(&tree_content(r#", "data": "/annuaire/personnes/x""#));
    assert!(matches!(
        &check_errors(&tree, &directory_model())[..],
        [ConfigError::DataListTraversed { segment, .. }] if segment == "personnes"
    ));
}
