//! The file as a whole: its keys, its version, the sources declared.

use super::*;

/// Scenario "Application de l'annuaire", then "Cible de l'annuaire".
#[test]
fn application_of_the_directory() {
    let app = AppFile::parse(&test_file("annuaire/app.json")).expect("parse");
    assert_eq!(app.id, "annuaire");
    let icons: Vec<(&str, &str)> = app
        .icons
        .items
        .iter()
        .map(|i| (i.id.as_str(), i.file.as_str()))
        .collect();
    assert_eq!(
        icons,
        [
            ("annuaire", "icons/annuaire.svg"),
            ("personne", "icons/personne.svg")
        ]
    );
    let model = app.model.as_ref().expect("a model");
    assert_eq!(model.file, "annuaire.model.json");
    assert_eq!(model.root.as_deref(), Some("Racine"));
    assert_eq!(app.sources.len(), 1);
    let source = app.sources[0].as_file().expect("a file source");
    assert_eq!(
        (
            source.id.as_str(),
            source.format,
            source.file.as_deref(),
            source.target.as_str()
        ),
        (
            "personnes",
            SourceFormat::Json,
            Some("personnes.json"),
            "/annuaire/personnes"
        )
    );
    assert!(!source.read_only);

    let model = directory_model();
    let checked = app.check(&model).expect("check");
    let racine = model.class_id("Racine").expect("Racine");
    let annuaire = model.class_id("Annuaire").expect("Annuaire");
    assert_eq!(checked.root, Some(racine));
    let target = &checked.sources[0].target;
    let personnes = model.class(annuaire).reference("personnes").expect("ref");
    assert_eq!(
        target.refs,
        [
            model.class(racine).reference("annuaire").expect("ref"),
            personnes
        ]
    );
    assert_eq!(target.shape, Shape::of(&model, personnes));
    assert!(target.shape.many);
    assert_eq!(target.data_path(&model).to_string(), "/annuaire/personnes");

    let languages: Vec<&str> = app
        .labels
        .languages
        .iter()
        .map(|l| l.code.as_str())
        .collect();
    assert_eq!(languages, ["fr", "en"]);
    // `Racine` and `Annuaire` declare their children in a tree, `Personne` its label, its table
    // and its form.
    let classes: Vec<&str> = app
        .presentations
        .items
        .iter()
        .map(|p| p.class.as_str())
        .collect();
    assert_eq!(classes, ["Racine", "Annuaire", "Personne"]);
    let children = |index: usize| -> Vec<&str> {
        let tree = app.presentations.items[index].tree.as_ref().expect("tree");
        tree.children.iter().map(|c| c.path.as_str()).collect()
    };
    assert_eq!(children(0), ["annuaire"]);
    assert_eq!(children(1), ["personnes"]);
    let person = &app.presentations.items[2];
    assert_eq!(
        person.label.as_ref().and_then(|l| l.path.as_deref()),
        Some("nom")
    );
    assert!(person.tree.is_none());
    assert!(person.table.is_some());
    assert!(person.form.is_some());
    let Some(Content::Split(general)) = &app.window.content else {
        panic!("a split: {:?}", app.window.content)
    };
    assert_eq!(
        (
            general.id.as_str(),
            general.direction,
            general
                .children
                .iter()
                .map(Content::weight)
                .collect::<Vec<_>>()
        ),
        (
            "general",
            Direction::Horizontal,
            vec![Some(20.0), Some(80.0)]
        )
    );
    assert_eq!(
        general.children[0],
        Content::View(ViewDef {
            id: "arbre".into(),
            weight: Some(20.0),
            title: None,
            widget: Widget::Tree(TreeWidget {
                data: "/".into(),
                expand_levels: Some(2),
                send: Some("personne".into()),
                receive: vec!["personne".into()],
                follow_selection: None,
                expand_all: false,
                collapse_all: false,
                filter: false,
                context_menu: items(&["ajouter-personne", "supprimer-personne"]),
                presentations: None
            }),
        })
    );
    let Content::Split(split) = &general.children[1] else {
        panic!("a split: {:?}", general.children[1])
    };
    assert_eq!(
        (split.id.as_str(), split.direction),
        ("principal", Direction::Horizontal)
    );
    assert_eq!(
        split.children,
        [
            Content::View(ViewDef {
                id: "personnes".into(),
                weight: Some(65.0),
                title: None,
                widget: Widget::Table(TableWidget {
                    document: None,
                    from: None,
                    data: "/annuaire/personnes".into(),
                    send: Some("personne".into()),
                    receive: vec!["personne".into()],
                    follow_selection: None,
                    toolbar: items(&["ajouter-personne", "supprimer-personne"]),
                    context_menu: items(&["ajouter-personne", "supprimer-personne"]),
                    presentations: None
                }),
            }),
            Content::View(ViewDef {
                id: "proprietes".into(),
                weight: Some(35.0),
                title: None,
                widget: Widget::Form(FormWidget {
                    class: Some("Personne".into()),
                    send: None,
                    receive: vec!["personne".into()],
                    banner: None,
                    presentations: None
                }),
            })
        ]
    );
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(
        checked.window.views()[2],
        &CheckedView::Form {
            id: "proprietes".into(),
            class: Some(personne),
            banner: true,
            set: SetId::DEFAULT
        }
    );
    // Scenario "Canal de l'annuaire": one channel, between the tree, the table and the form, in
    // the order of the window.
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "personne".into(),
            senders: vec!["arbre".into(), "personnes".into()],
            receivers: vec!["arbre".into(), "personnes".into(), "proprietes".into()]
        }]
    );
    let views = checked.window.table_views();
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, "personnes");
    assert_eq!(views[0].class, personne);
    assert_eq!(views[0].data, target.refs);
    let table = checked.presentations()[&personne]
        .table
        .as_ref()
        .expect("table");
    // All the columns but `notes`, `date_naissance` with its format, and the sort.
    let names: Vec<&str> = table
        .columns
        .iter()
        .map(|c| {
            model
                .attribute(c.shown.own().and_then(Shown::attribute).expect("attribute"))
                .name()
        })
        .collect();
    assert_eq!(
        names,
        [
            "nom",
            "prenom",
            "date_naissance",
            "nombre_enfants",
            "taille",
            "contact_autorise",
            "situation",
            "inscription"
        ]
    );
    assert!(table.columns[2].format.is_some());
    let attr = |name| {
        let attribute = model.class(personne).attribute(name).expect("attribute");
        ColumnShown::Own(Shown::Attribute(attribute))
    };
    assert_eq!(
        table.sort,
        [
            (attr("nom"), SortOrder::Asc),
            (attr("prenom"), SortOrder::Asc)
        ]
    );
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
}

/// Errors of several sections are all reported.
#[test]
fn errors_of_several_sections() {
    let text = with_languages("[]").replace(
        r#""presentations": {}, "labels""#,
        r#""presentations": { "items": [ { "class": "Persone" } ] }, "labels""#,
    );
    let errors = check_errors(&AppFile::parse(&text).expect("parse"), &directory_model());
    assert_eq!(
        errors,
        [
            ConfigError::NoLanguage,
            ConfigError::UnknownPresentationClass {
                class: "Persone".into()
            }
        ]
    );
}

/// Scenario "Clé inconnue".
#[test]
fn unknown_key() {
    let text = VALID.replace(r#""sources""#, r#""sourcse""#);
    let message = parse_error(&text);
    assert!(message.contains("sourcse"), "{message}");
    assert!(message.starts_with("line 8, column "), "{message}");
    let JsonErrorKind::UnknownKey { key, expected } = json_error(&text).kind else {
        panic!("{message}")
    };
    assert_eq!(key, "sourcse");
    assert!(expected.contains(&"sources".to_owned()), "{expected:?}");
}

/// Scenario "Liste de fichiers de modèle refusée": `model.files` of format 0.23 is an unknown key.
#[test]
fn list_of_model_files_refused() {
    let text = VALID.replace(r#""file": "m.model.json""#, r#""files": ["m.model.json"]"#);
    assert_ne!(text, VALID);
    let JsonErrorKind::UnknownKey { key, .. } = json_error(&text).kind else {
        panic!("{}", parse_error(&text))
    };
    assert_eq!(key, "files");
}

/// Scenario "Clé obligatoire absente".
#[test]
fn missing_key() {
    let text = VALID.replace(r#", "target": "/""#, "");
    let message = parse_error(&text);
    assert!(message.contains("`target`"), "{message}");
    assert!(message.starts_with("line "), "{message}");
    assert_eq!(
        json_error(&text).kind,
        JsonErrorKind::MissingKey {
            key: "target".into()
        }
    );
}

/// Scenario "Format de source inconnu".
#[test]
fn unknown_source_format() {
    let text = VALID.replace(r#""format": "json""#, r#""format": "xml""#);
    let message = parse_error(&text);
    assert!(message.contains("xml"), "{message}");
    assert_eq!(
        json_error(&text).kind,
        JsonErrorKind::UnknownValue {
            value: "xml".into(),
            expected: vec!["json".into()]
        }
    );
}

/// Malformed JSON, and a value of the wrong type.
#[test]
fn malformed_file() {
    let error = AppFile::parse(r#"{ "formatVersion": "0.66", "id": "#).expect_err("truncated");
    assert!(
        matches!(error, ConfigError::Syntax(JsonError { line: 1, .. })),
        "{error}"
    );
    let message = parse_error(&VALID.replace(r#""id": "a""#, r#""id": 3"#));
    assert!(message.starts_with("line 3, column "), "{message}");
}

/// Requirement "Source en lecture seule déclarée": `false` by default, read and checked.
#[test]
fn read_only_source() {
    let app = AppFile::parse(VALID).expect("parse");
    assert!(!app.sources[0].as_file().expect("a file source").read_only);
    let read_only = VALID.replace(r#""target": "/" }"#, r#""target": "/", "readOnly": true }"#);
    let app = AppFile::parse(&read_only).expect("parse");
    assert!(app.sources[0].as_file().expect("a file source").read_only);
    let checked = app.check(&directory_model()).expect("check");
    assert!(checked.sources[0].read_only);
}

/// Scenario "Source sans fichier" (`app-config`): `file` is optional, and so is `label`.
#[test]
fn source_without_file() {
    let text = VALID.replace(r#""file": "s.json", "#, "");
    let app = AppFile::parse(&text).expect("parse");
    assert_eq!(app.sources[0].as_file().expect("a file source").file, None);
    assert_eq!(app.sources[0].as_file().expect("a file source").label, None);
    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(checked.sources[0].file, None);
    assert_eq!(checked.sources[0].label, None);
}

/// Requirement "Genre d'une source": scenarios "Source sans genre" and "Genre inconnu".
#[test]
fn kind_of_a_source() {
    let message = parse_error(&VALID.replace(r#""_type_": "File", "id": "s""#, r#""id": "s""#));
    assert!(message.contains("_type_"), "{message}");
    let message = parse_error(&VALID.replace(
        r#""_type_": "File", "id": "s""#,
        r#""_type_": "Rest", "id": "s""#,
    ));
    assert!(message.contains("Rest"), "{message}");
    let message =
        parse_error(&VALID.replace(r#""target": "/" }"#, r#""target": "/", "url": "x" }"#));
    assert!(message.contains("url"), "{message}");
}

/// Scenario "Valeur qui n'est pas un booléen".
#[test]
fn read_only_must_be_a_boolean() {
    let text = VALID.replace(
        r#""target": "/" }"#,
        r#""target": "/", "readOnly": "oui" }"#,
    );
    // serde_json names the expected type and the position, not the key: the end of the source,
    // read whole before its `_type_` chooses the variant.
    let message = AppFile::parse(&text).expect_err("readOnly").to_string();
    assert!(message.contains("expected a boolean"), "{message}");
    assert!(message.starts_with("line 10, column "), "{message}");
}

/// Scenario "Icônes non déclarées": the object is there even without icon.
#[test]
fn icons_not_declared() {
    let message = parse_error(&VALID.replace("\"icons\": {}, ", ""));
    assert!(message.contains("icons"), "{message}");
}

/// Scenario "Clé absente ou liste".
#[test]
fn actions_absent_or_in_a_list() {
    let message = parse_error(&VALID.replace("  \"actions\": {},\n", ""));
    assert!(message.contains("actions"), "{message}");
    let list = r#""actions": [ { "_type_": "Quit", "id": "quitter" } ]"#;
    let message = parse_error(&VALID.replace(r#""actions": {}"#, list));
    assert!(message.contains("expected a sequence"), "{message}");
}

/// Scenario "Ancienne version".
#[test]
fn old_version() {
    let error = AppFile::parse(&VALID.replace("\"0.66\"", "\"0.65\"")).expect_err("0.65");
    assert_eq!(
        error,
        ConfigError::Version {
            found: "0.65".into()
        }
    );
    let message = error.to_string();
    assert!(
        message.contains("`0.65`") && message.contains("`0.66`"),
        "{message}"
    );
}

/// A real `app.json` of format 0.9, which names its schema, is refused for its version, not
/// for its key `$schema`.
#[test]
fn file_of_format_0_9_is_refused_for_its_version() {
    let old = VALID.replace("\"0.66\"", "\"0.9\"").replacen(
        '{',
        r#"{ "$schema": "../../schemas/app.schema.json","#,
        1,
    );
    assert_eq!(
        AppFile::parse(&old),
        Err(ConfigError::Version {
            found: "0.9".into()
        })
    );
}

/// Scenario "Clé `$schema` refusée".
#[test]
fn schema_key_is_refused() {
    let with_schema = VALID.replacen('{', r#"{ "$schema": "../../schemas/app.schema.json","#, 1);
    let message = parse_error(&with_schema);
    assert!(message.contains("`$schema`"), "{message}");
}
