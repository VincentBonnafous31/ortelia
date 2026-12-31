//! The presentations and their tables: columns, sort, formats.

use super::*;

/// A presentation of `Personne` with the given columns and sort.
fn person_table(columns: &str, sort: &str) -> String {
    format!(r#"[ {{ "class": "Personne", "table": {{ "columns": {columns}, "sort": {sort} }} }} ]"#)
}

/// Scenario "Classe inconnue".
#[test]
fn presentation_of_an_unknown_class() {
    let errors = presentation_errors(r#"[ { "class": "Persone" } ]"#);
    assert_eq!(
        errors,
        [ConfigError::UnknownPresentationClass {
            class: "Persone".into()
        }]
    );
    assert!(errors[0].to_string().contains("Persone"));
}

/// Scenario "Deux présentations pour une classe".
#[test]
fn two_presentations_of_a_class() {
    let errors = presentation_errors(r#"[ { "class": "Personne" }, { "class": "Personne" } ]"#);
    assert_eq!(
        errors,
        [ConfigError::DuplicatePresentation {
            class: "Personne".into()
        }]
    );
    assert!(errors[0].to_string().contains("Personne"));
}

/// A presentation without table is valid: its columns will be deduced from the model.
#[test]
fn presentation_without_table() {
    let model = directory_model();
    let checked = with_presentations(r#"[ { "class": "Personne" } ]"#)
        .check(&model)
        .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    assert_eq!(checked.presentations()[&personne].table, None);
}

/// Scenario "Attribut inconnu".
#[test]
fn column_of_an_unknown_attribute() {
    let errors = presentation_errors(&person_table(r#"[ { "path": "prenon" } ]"#, "[]"));
    assert_eq!(
        errors,
        [ConfigError::UnknownColumn {
            class: "Personne".into(),
            path: "prenon".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne") && message.contains("prenon"),
        "{message}"
    );
}

/// Scenario "Colonne en double", and a width out of range.
#[test]
fn wrong_columns() {
    let errors = presentation_errors(&person_table(
        r#"[ { "path": "nom" }, { "path": "nom" } ]"#,
        "[]",
    ));
    assert_eq!(
        errors,
        [ConfigError::DuplicateColumn {
            class: "Personne".into(),
            path: "nom".into()
        }]
    );
    assert!(errors[0].to_string().contains("nom"));
    assert_eq!(
        presentation_errors(&person_table(r#"[ { "path": "nom", "width": 10 } ]"#, "[]")),
        [ConfigError::ColumnWidth {
            class: "Personne".into(),
            path: "nom".into(),
            width: 10
        }]
    );
}

/// An inherited attribute can be a column of a subclass.
#[test]
fn column_of_an_inherited_attribute() {
    let model = compile(INHERITED_MODEL);
    let checked = with_presentations(
        r#"[ { "class": "Employe", "table": {
               "columns": [ { "path": "nom" }, { "path": "matricule" } ] } } ]"#,
    )
    .check(&model)
    .expect("check");
    let employe = model.class_id("Employe").expect("Employe");
    let personne = model.class_id("Personne").expect("Personne");
    let columns = &checked.presentations()[&employe]
        .table
        .as_ref()
        .expect("table")
        .columns;
    let attribute = columns[0].shown.own().and_then(Shown::attribute);
    assert_eq!(attribute.expect("attribute").owner(), personne);
}

/// The errors of a section `table` of `Intervention`, in the weather network.
fn intervention_errors(columns: &str, sort: &str) -> Vec<ConfigError> {
    let app = with_presentations(&format!(
        r#"[ {{ "class": "Intervention", "table": {{ "columns": {columns}, "sort": {sort} }} }} ]"#
    ));
    match app.check(&network_model()) {
        Ok(_) => Vec::new(),
        // The application of the test has the data of another model.
        Err(errors) => (errors.into_iter())
            .filter(|error| error.to_string().contains("Intervention"))
            .collect(),
    }
}

/// Scenarios "Colonnes de la station", "Conteneur d'un conteneur" and "Tri sur un conteneur".
#[test]
fn column_of_a_container() {
    let columns = r#"[ { "of": "Station" }, { "of": "Station", "path": "nom" },
        { "of": "Reseau", "path": "nom" }, { "path": "date" } ]"#;
    let sort = r#"[ { "of": "Station" }, { "path": "date" } ]"#;
    assert_eq!(intervention_errors(columns, sort), []);

    let sort = r#"[ { "of": "Station", "path": "nom" } ]"#;
    let without_name = r#"[ { "of": "Station" }, { "path": "date" } ]"#;
    let errors = intervention_errors(without_name, sort);
    let (class, path) = ("Intervention".to_owned(), "Station.nom".to_owned());
    assert_eq!(errors, [ConfigError::UnknownSortColumn { class, path }]);
    // Without columns, the table has those of the class.
    let errors = intervention_errors("[]", r#"[ { "of": "Station" } ]"#);
    let (class, path) = ("Intervention".to_owned(), "Station".to_owned());
    assert_eq!(errors, [ConfigError::UnknownSortColumn { class, path }]);
}

/// Scenarios "Classe qui ne contient pas la ligne", "Propriété inconnue du conteneur" and "Colonne
/// vide"; a class unknown, a column twice and the format of a label.
#[test]
fn wrong_columns_of_a_container() {
    let class = || "Intervention".to_owned();
    let cases = [
        (
            r#"{ "of": "ZoneAlerte", "path": "code" }"#,
            ConfigError::ColumnClassNotContainer {
                class: class(),
                of: "ZoneAlerte".into(),
            },
        ),
        (
            r#"{ "of": "Stations" }"#,
            ConfigError::UnknownColumnClass {
                class: class(),
                of: "Stations".into(),
            },
        ),
        (
            r#"{ "of": "Station", "path": "titre" }"#,
            ConfigError::UnknownContainerColumn {
                class: class(),
                of: "Station".into(),
                path: "titre".into(),
            },
        ),
        ("{}", ConfigError::EmptyColumn { class: class() }),
        (
            r#"{ "of": "Reseau" }, { "of": "Reseau" }"#,
            ConfigError::DuplicateColumn {
                class: class(),
                path: "Reseau".into(),
            },
        ),
        (
            r#"{ "of": "Reseau", "format": "yyyy" }"#,
            ConfigError::FormatNotDate {
                class: class(),
                path: "Reseau".into(),
            },
        ),
    ];
    for (column, error) in cases {
        let columns = format!(r#"[ {column}, {{ "path": "date" }} ]"#);
        assert_eq!(intervention_errors(&columns, "[]"), [error], "{column}");
    }
    let errors = intervention_errors("[]", "[ {} ]");
    assert_eq!(errors, [ConfigError::EmptyColumn { class: class() }]);
}

/// Scenario "Alignement inconnu".
#[test]
fn unknown_alignment() {
    let text = VALID.replace(
        r#""presentations": {}, "labels""#,
        &format!(
            r#""presentations": {{ "items": {} }}, "labels""#,
            person_table(r#"[ { "path": "nom", "align": "middle" } ]"#, "[]")
        ),
    );
    let message = parse_error(&text);
    assert!(message.contains("middle"), "{message}");
}

/// Scenario "Tri sur une colonne absente", and a column twice in the sort.
#[test]
fn sort_on_a_missing_column() {
    let columns = r#"[ { "path": "nom" }, { "path": "prenom" } ]"#;
    let errors = presentation_errors(&person_table(
        columns,
        r#"[ { "path": "date_naissance" } ]"#,
    ));
    assert_eq!(
        errors,
        [ConfigError::UnknownSortColumn {
            class: "Personne".into(),
            path: "date_naissance".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("Personne") && message.contains("date_naissance"),
        "{message}"
    );
    assert_eq!(
        presentation_errors(&person_table(
            columns,
            r#"[ { "path": "nom" }, { "path": "nom", "order": "desc" } ]"#
        )),
        [ConfigError::DuplicateSort {
            class: "Personne".into(),
            path: "nom".into()
        }]
    );
}

/// Scenario "Sens par défaut", and the descending order.
#[test]
fn default_sort_order() {
    let model = directory_model();
    let checked = with_presentations(&person_table(
        r#"[ { "path": "nom" }, { "path": "prenom" } ]"#,
        r#"[ { "path": "nom" }, { "path": "prenom", "order": "desc" } ]"#,
    ))
    .check(&model)
    .expect("check");
    let personne = model.class_id("Personne").expect("Personne");
    let orders: Vec<SortOrder> = checked.presentations()[&personne]
        .table
        .as_ref()
        .expect("table")
        .sort
        .iter()
        .map(|&(_, order)| order)
        .collect();
    assert_eq!(orders, [SortOrder::Asc, SortOrder::Desc]);
}

/// The error of a column of `Personne` with a format.
fn format_errors(path: &str, format: &str) -> Vec<ConfigError> {
    presentation_errors(&person_table(
        &format!(r#"[ {{ "path": "{path}", "format": "{format}" }} ]"#),
        "[]",
    ))
}

/// Scenario "Format sur un entier" (`value-formats`).
#[test]
fn format_on_an_integer() {
    let errors = format_errors("nombre_enfants", "dd");
    assert_eq!(
        errors,
        [ConfigError::FormatNotDate {
            class: "Personne".into(),
            path: "nombre_enfants".into()
        }]
    );
    assert!(errors[0].to_string().contains("nombre_enfants"));
}

/// Scenarios "Lettre inconnue" and "Heure pour une date" (`value-formats`), when checking the
/// application; a time in the format of a date-time is valid.
#[test]
fn invalid_patterns() {
    let errors = format_errors("date_naissance", "dd/MM/yyyy Q");
    assert!(
        matches!(&errors[..], [ConfigError::InvalidPattern { path, pattern, error: PatternError::UnknownField(run), .. }]
            if path == "date_naissance" && pattern == "dd/MM/yyyy Q" && run == "Q"),
        "{errors:?}"
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("date_naissance") && message.contains("dd/MM/yyyy Q"),
        "{message}"
    );
    let errors = format_errors("date_naissance", "dd/MM/yyyy HH:mm");
    assert!(
        matches!(
            &errors[..],
            [ConfigError::InvalidPattern {
                error: PatternError::TimeInDate(_),
                ..
            }]
        ),
        "{errors:?}"
    );
    assert!(errors[0].to_string().contains("date_naissance"));
    assert!(matches!(
        &format_errors("inscription", "'à HH")[..],
        [ConfigError::InvalidPattern {
            error: PatternError::UnclosedQuote,
            ..
        }]
    ));
    with_presentations(&person_table(
        r#"[ { "path": "inscription", "format": "dd/MM/yyyy HH:mm" } ]"#,
        "[]",
    ))
    .check(&directory_model())
    .expect("a time in the format of a date-time");
}

/// The table of `Personne` whose section is `section`, checked against the model of the directory.
fn checked_table(section: &str) -> CheckedTable {
    let model = directory_model();
    let checked = with_presentations(&format!(
        r#"[ {{ "class": "Personne", "table": {section} }} ]"#
    ))
    .check(&model)
    .expect("check");
    let person = model.class_id("Personne").expect("Personne");
    let table = checked.presentations()[&person].table.clone();
    table.expect("a table")
}

/// Scenarios "Options déclarées" and "Section sans colonne".
#[test]
fn options_of_a_table() {
    let table = checked_table(r#"{ "filter": true, "header": false }"#);
    assert_eq!(
        table.options,
        TableOptions {
            filter: true,
            header: false,
            // Without header, none of the gestures made on it.
            sortable: false,
            movable: false,
            ..TableOptions::default()
        }
    );
    assert!(table.columns.is_empty());
    let options = checked_table(r#"{ "columns": [ { "path": "nom" } ] }"#).options;
    assert_eq!(options, TableOptions::default());
    assert!(options.header);
}

/// Scenarios "Gestes par défaut" and "Gestes sans en-tête".
#[test]
fn gestures_of_a_table() {
    let options = |table: &str| {
        let options = checked_table(table).options;
        [
            options.sortable,
            options.resizable,
            options.movable,
            options.column_choice,
            options.column_filter,
            options.keep_settings,
        ]
    };
    assert_eq!(options("{}"), [true, true, true, false, false, true]);
    assert_eq!(
        options(r#"{ "header": false, "columnFilter": true, "columnChoice": true }"#),
        [false, true, false, false, false, true]
    );
    let fixed = r#"{ "sortable": false, "resizable": false, "movable": false,
        "columnFilter": true, "columnChoice": true, "keepSettings": false }"#;
    assert_eq!(options(fixed), [false, false, false, true, true, false]);
}

/// Scenarios "Aspect des lignes déclaré", "Aspect des lignes par défaut" and "Hauteur inconnue".
#[test]
fn rows_of_a_table() {
    let options = |table: &str| {
        let options = checked_table(table).options;
        (options.row_height, options.striped)
    };
    assert_eq!(options("{}"), (RowHeight::Normal, true));
    assert_eq!(
        options(r#"{ "rowHeight": "large", "striped": false }"#),
        (RowHeight::Large, false)
    );
    assert_eq!(
        options(r#"{ "rowHeight": "medium" }"#),
        (RowHeight::Medium, true)
    );
    assert_eq!(
        options(r#"{ "rowHeight": "compact" }"#),
        (RowHeight::Compact, true)
    );
    let unknown = VALID.replace(
        r#""presentations": {}, "labels""#,
        r#""presentations": { "items": [ { "class": "Personne", "table": { "rowHeight": "huge" } }
            ] }, "labels""#,
    );
    let error = AppFile::parse(&unknown).expect_err("huge");
    assert!(error.to_string().contains("huge"), "{error}");
}

/// A section `table` with the given prepared filters.
fn with_filters(filters: &str) -> String {
    format!(r#"[ {{ "class": "Personne", "table": {{ "preparedFilters": {filters} }} }} ]"#)
}

/// Scenario "Filtres déclarés".
#[test]
fn prepared_filters() {
    let filters = r#"[
        { "name": "joignables", "label": "joignables", "when":
            { "_type_": "Compare", "path": "contact_autorise", "op": "EQ", "value": "true" } },
        { "name": "maries", "label": "maries", "active": true, "when":
            { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" } } ]"#;
    let table = checked_table(&format!(r#"{{ "preparedFilters": {filters} }}"#));
    let class = directory_model().class_id("Personne");
    let read: Vec<_> = (table.prepared_filters.iter())
        .map(|filter| (filter.name.as_str(), filter.label.as_str(), filter.active))
        .collect();
    assert_eq!(
        read,
        [
            ("joignables", "joignables", false),
            ("maries", "maries", true)
        ]
    );
    assert!((table.prepared_filters.iter()).all(|filter| Some(filter.class) == class));
}

/// Scenarios "Nom en double", "Nom vide" and "Deux filtres actifs".
#[test]
fn wrong_prepared_filters() {
    let filter = |name: &str, active: bool| {
        format!(
            r#"{{ "name": "{name}", "label": "l", "active": {active},
                "when": {{ "_type_": "IsSet", "path": "nom" }} }}"#
        )
    };
    let errors = |first: String, second: String| {
        presentation_errors(&with_filters(&format!("[ {first}, {second} ]")))
    };
    let (class, name) = ("Personne".to_owned(), "maries".to_owned());
    let found = errors(filter("maries", false), filter("maries", false));
    let expected = ConfigError::DuplicatePreparedFilter {
        class: class.clone(),
        name: name.clone(),
    };
    assert_eq!(found, [expected]);
    let message = found[0].to_string();
    assert!(message.contains("Personne") && message.contains("maries"));

    let found = errors(filter("joignables", true), filter("maries", true));
    let expected = ConfigError::SecondActiveFilter {
        class: class.clone(),
        name,
    };
    assert_eq!(found, [expected]);
    let message = found[0].to_string();
    assert!(message.contains("Personne") && message.contains("maries"));

    let found = errors(filter("", false), filter("maries", false));
    assert_eq!(found, [ConfigError::UnnamedPreparedFilter { class }]);
    assert!(found[0].to_string().contains("Personne"));
}

/// Scenario "Condition fausse".
#[test]
fn condition_of_a_prepared_filter() {
    let filters = r#"[
        { "name": "a", "label": "l", "when": { "_type_": "IsSet", "path": "nom" } },
        { "name": "b", "label": "l", "when": { "_type_": "IsSet", "path": "surnom" } } ]"#;
    let errors = presentation_errors(&with_filters(filters));
    let [ConfigError::Condition { class, error }] = errors.as_slice() else {
        panic!("{errors:?}");
    };
    assert_eq!(class, "Personne");
    assert_eq!(error.location, "table.preparedFilters[1].when");
}

/// Scenario "Colonne masquée au départ".
#[test]
fn hidden_column() {
    let columns = r#"[ { "path": "nom" }, { "path": "taille", "hidden": true } ]"#;
    let table = checked_table(&format!(
        r#"{{ "columns": {columns}, "sort": [ {{ "path": "taille" }} ] }}"#
    ));
    let hidden: Vec<bool> = table.columns.iter().map(|column| column.hidden).collect();
    assert_eq!(hidden, [false, true]);
    assert_eq!(table.sort.len(), 1);
}

/// Scenario "Colonnes toutes masquées".
#[test]
fn only_hidden_columns() {
    let errors = presentation_errors(&person_table(
        r#"[ { "path": "nom", "hidden": true } ]"#,
        "[]",
    ));
    let class = "Personne".to_owned();
    assert_eq!(errors, [ConfigError::NoShownColumn { class }]);
    assert!(errors[0].to_string().contains("Personne"));
}

/// Scenario "Tri sans colonne déclarée".
#[test]
fn sort_without_declared_column() {
    let table = checked_table(r#"{ "sort": [ { "path": "date_naissance" } ] }"#);
    assert_eq!(table.sort.len(), 1);
    let errors = presentation_errors(&person_table("[]", r#"[ { "path": "prenon" } ]"#));
    let [error] = errors.as_slice() else {
        panic!("{errors:?}")
    };
    let message = error.to_string();
    assert!(
        message.contains("Personne") && message.contains("prenon"),
        "{message}"
    );
}
