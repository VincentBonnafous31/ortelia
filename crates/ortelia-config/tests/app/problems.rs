//! The document of a table, and the selection followed in a tree.

use super::*;

/// The table `problemes` of the document of the problems, with the given extra keys.
fn problems_table(keys: &str) -> String {
    format!(
        r#"{{ "_type_": "View", "id": "problemes", "widget": {{ "_type_": "Table",
             "document": "ortelia:problems", "data": "/problems"{keys} }} }}"#
    )
}

/// Scenario "Table des problèmes": the class shown is `Problem` of the model of the problems.
#[test]
fn table_of_the_problems() {
    let checked = with_content(&split(&[TABLE_CONTENT, &problems_table("")]))
        .check(&directory_model())
        .expect("check");
    let table = checked.window.table_views()[1];
    let problems = ortelia_model::metamodel::builtin::problems_model();
    assert_eq!(table.id, "problemes");
    assert_eq!(table.document, TableDocument::Problems);
    assert_eq!(problems.class(table.class).name(), "Problem");
    // The table of the persons shows the document of the application.
    assert_eq!(checked.window.table_views()[0].document, TableDocument::App);
}

/// Scenario "Classe de même nom dans l'application" (problems-view): a class `Problem` of the
/// application does not hide that of the document of the problems.
#[test]
fn class_problem_of_the_application() {
    let model = compile(
        r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
            { "name": "Racine", "references": [
                { "name": "annuaire", "type": "Problem" } ] },
            { "name": "Problem", "references": [
                { "name": "personnes", "type": "Problem", "upperBound": -1 } ] } ] } ] }"#,
    );
    let checked = with_content(&split(&[TABLE_CONTENT, &problems_table("")]))
        .check(&model)
        .expect("check");
    let views = checked.window.table_views();
    assert_eq!(views[0].class, model.class_id("Problem").expect("Problem"));
    let problems = ortelia_model::metamodel::builtin::problems_model();
    assert_eq!(
        views[1].class,
        problems.class_id("Problem").expect("Problem")
    );
    assert_eq!(problems.class(views[1].class).attributes().len(), 5);
}

/// Scenario "Document inconnu".
#[test]
fn unknown_document() {
    let content = problems_table("").replace("ortelia:problems", "ortelia:sources");
    let errors = content_errors(&content);
    assert_eq!(
        errors,
        [ConfigError::UnknownDocument {
            view: "problemes".into(),
            document: "ortelia:sources".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("problemes") && message.contains("ortelia:sources"),
        "{message}"
    );
}

/// Scenario "Chemin hors du document des problèmes".
#[test]
fn data_outside_the_document_of_the_problems() {
    let content = problems_table("").replace("\"/problems\"", "\"/annuaire/personnes\"");
    let errors = content_errors(&content);
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0].to_string();
    assert!(
        message.contains("problemes") && message.contains("annuaire"),
        "{message}"
    );
}

/// Scenario "Arbre d'un autre document", and the other widgets and the view.
#[test]
fn document_only_on_a_table() {
    let document = r#""document": "ortelia:problems""#;
    for content in [
        in_widget(&tree_content(r#", "data": "/""#), document),
        in_widget(FORM_CONTENT, document),
        in_widget(EMPTY_CONTENT, document),
        on_view(TABLE_CONTENT, document),
    ] {
        let message = content_parse_error(&content);
        assert!(message.contains("`document`"), "{message}");
    }
}

/// Scenarios "Table des problèmes qui reçoit" and "Bandeau d'une table des problèmes", and the
/// other keys.
#[test]
fn keys_refused_on_a_table_of_the_problems() {
    let check = |keys: &str, key: &str| {
        let app = with_channels(&["selection"], &problems_table(keys));
        let errors = check_errors(&app, &directory_model());
        let expected = ConfigError::ProblemsTableKey {
            view: "problemes".into(),
            key: key.into(),
        };
        assert!(errors.contains(&expected), "{key}: {errors:?}");
        let message = expected.to_string();
        assert!(
            message.contains("problemes") && message.contains(key),
            "{message}"
        );
    };
    check(r#", "receive": ["selection"]"#, "receive");
    let item = r#"[ { "_type_": "Item", "action": "a" } ]"#;
    check(&format!(r#", "toolbar": {item}"#), "toolbar");
    check(&format!(r#", "contextMenu": {item}"#), "contextMenu");
    check(r#", "presentations": "choix""#, "presentations");
    check(r#", "from": "Personne""#, "from");
    check(r#", "followSelection": true"#, "followSelection");
}

/// Scenario "Table des problèmes qui envoie".
#[test]
fn table_of_the_problems_that_sends() {
    let checked = with_channels(
        &["selection"],
        &split(&[
            &problems_table(r#", "send": "selection""#),
            &channel_form("proprietes", &["selection"]),
        ]),
    )
    .check(&directory_model())
    .expect("check");
    assert_eq!(
        checked.channels,
        [CheckedChannel {
            id: "selection".into(),
            senders: vec!["problemes".into()],
            receivers: vec!["proprietes".into()],
        }]
    );
}

/// Scenario "Arbre qui suit la sélection".
#[test]
fn tree_that_follows_the_selection() {
    let tree = tree_content(r#", "data": "/", "receive": ["selection"], "followSelection": true"#);
    let app = with_channels(
        &["selection"],
        &split(&[&tree, &channel_table("personnes", Some("selection"), &[])]),
    );
    let Some(Content::Split(split)) = &app.window.content else {
        panic!("a split")
    };
    let Content::View(view) = &split.children[0] else {
        panic!("a view")
    };
    let Widget::Tree(widget) = &view.widget else {
        panic!("a tree")
    };
    assert_eq!(widget.follow_selection, Some(true));
    let checked = app.check(&directory_model()).expect("check");
    assert_eq!(checked_tree(&checked).follow_selection, Some(true));
}

/// Scenario "Suivi sans canal reçu".
#[test]
fn follow_without_a_channel_received() {
    let errors = content_errors(&tree_content(r#", "data": "/", "followSelection": true"#));
    assert_eq!(
        errors,
        [ConfigError::KeyWithoutReceive {
            view: "arbre".into(),
            key: "followSelection".into()
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("arbre") && message.contains("followSelection"),
        "{message}"
    );
}

/// Scenarios "Table qui suit la sélection" and "Table qui suit sans canal reçu".
#[test]
fn table_that_follows_the_selection() {
    let follows = |receive: &[&str]| {
        let table = channel_table("personnes", None, receive);
        in_widget(&table, r#""followSelection": true"#)
    };
    let checked = with_channels(&["selection"], &follows(&["selection"]))
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked.window.table_views()[0].follow_selection, Some(true));
    let errors = check_errors(&with_channels(&[], &follows(&[])), &directory_model());
    assert_eq!(
        errors,
        [ConfigError::KeyWithoutReceive {
            view: "personnes".into(),
            key: "followSelection".into()
        }]
    );
}

/// A model where the measures are those of a sensor, an abstract class.
const SENSORS: &str = r#"{ "formatVersion": "0.11", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [
        { "name": "stations", "type": "Station", "upperBound": -1 } ] },
    { "name": "Station", "references": [
        { "name": "capteurs", "type": "Capteur", "upperBound": -1 } ] },
    { "name": "Capteur", "abstract": true, "references": [
        { "name": "mesures", "type": "Mesure", "upperBound": -1 } ] },
    { "name": "Thermometre", "superClass": "Capteur" },
    { "name": "Mesure" } ] } ] }"#;

/// Scenarios of "Données d'une table depuis l'objet reçu".
#[test]
fn table_of_the_object_received() {
    let model = compile(SENSORS);
    let app = |from: &str, data: &str, receive: &[&str]| {
        let table = channel_table("mesures", None, receive).replace("/annuaire/personnes", data);
        with_channels(&["c"], &in_widget(&table, &format!(r#""from": "{from}""#)))
    };
    let checked = app("Capteur", "/mesures", &["c"])
        .check(&model)
        .expect("check");
    let table = checked.window.table_views()[0];
    assert_eq!(table.class, model.class_id("Mesure").expect("Mesure"));
    assert_eq!(table.from, model.class_id("Capteur"));

    let error = |app: &AppFile, cited: &[&str]| {
        let errors = check_errors(app, &model);
        assert_eq!(errors.len(), 1, "{errors:?}");
        let message = errors[0].to_string();
        assert!(cited.iter().all(|c| message.contains(c)), "{message}");
    };
    error(
        &app("Capteur", "/stations", &["c"]),
        &["mesures", "stations", "Capteur"],
    );
    error(
        &app("Capteurs", "/mesures", &["c"]),
        &["mesures", "Capteurs"],
    );
    error(&app("Capteur", "/mesures", &[]), &["mesures", "from"]);
}

/// Scenario "Suivi sur un formulaire", and on an empty view and the view.
#[test]
fn follow_only_on_rows() {
    let follow = r#""followSelection": true"#;
    for content in [
        in_widget(FORM_CONTENT, follow),
        in_widget(EMPTY_CONTENT, follow),
        on_view(&tree_content(r#", "data": "/""#), follow),
    ] {
        let message = content_parse_error(&content);
        assert!(message.contains("`followSelection`"), "{message}");
    }
}

/// Scenario "Deux boutons déclarés" of the folding buttons; none without the keys.
#[test]
fn folding_buttons() {
    let buttons = |keys: &str| {
        let content = tree_content(&format!(r#", "data": "/"{keys}"#));
        let checked = with_channels(&[], &content)
            .check(&directory_model())
            .expect("check");
        let tree = checked_tree(&checked);
        (tree.expand_all, tree.collapse_all)
    };
    assert_eq!(
        buttons(r#", "expandAll": true, "collapseAll": true"#),
        (true, true)
    );
    assert_eq!(buttons(""), (false, false));
}

/// Scenario "Filtre déclaré" of a tree.
#[test]
fn filter_of_a_tree() {
    for (keys, declared) in [(r#", "filter": true"#, true), ("", false)] {
        let content = tree_content(&format!(r#", "data": "/"{keys}"#));
        let checked = with_channels(&[], &content)
            .check(&directory_model())
            .expect("check");
        assert_eq!(checked_tree(&checked).filter, declared);
    }
}

/// Scenario "Dépliage sur une table".
#[test]
fn folding_buttons_only_on_a_tree() {
    for content in [TABLE_CONTENT, FORM_CONTENT, EMPTY_CONTENT] {
        let message = content_parse_error(&in_widget(content, r#""expandAll": true"#));
        assert!(message.contains("`expandAll`"), "{message}");
    }
}

/// Scenario "Arbre sans la clé".
#[test]
fn tree_of_the_directory_without_follow() {
    let checked = AppFile::parse(&test_file("annuaire/app.json"))
        .expect("parse")
        .check(&directory_model())
        .expect("check");
    assert_eq!(checked_tree(&checked).follow_selection, None);
}
