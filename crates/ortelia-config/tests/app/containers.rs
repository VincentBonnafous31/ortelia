//! The splits, the stacks of tabs and the empty views.

use super::*;

/// Another empty view.
const OTHER_CONTENT: &str = r#"{ "_type_": "View", "id": "autre",
    "widget": { "_type_": "Empty" } }"#;

/// The view or split `content`, with the weight `weight`.
fn weighted(weight: &str, content: &str) -> String {
    content.replacen(r#""id":"#, &format!(r#""weight": {weight}, "id":"#), 1)
}

/// Scenario "Split de deux vues".
#[test]
fn split_of_two_views() {
    let app = with_content(&split(&[
        &weighted("65", TABLE_CONTENT),
        &weighted("35", EMPTY_CONTENT),
    ]));
    let Some(Content::Split(SplitDef {
        id,
        direction,
        children,
        ..
    })) = &app.window.content
    else {
        panic!("a split")
    };
    assert_eq!(
        (id.as_str(), *direction),
        ("principal", Direction::Horizontal)
    );
    let ids: Vec<&str> = children.iter().map(Content::id).collect();
    assert_eq!(ids, ["personnes", "proprietes"]);

    let checked = app.check(&directory_model()).expect("check");
    let Some(CheckedContent::Split(checked_split)) = &checked.window.content else {
        panic!("a checked split")
    };
    assert_eq!(checked_split.weights, [65.0, 35.0]);
    let views: Vec<&str> = checked.window.views().iter().map(|v| v.id()).collect();
    assert_eq!(views, ["personnes", "proprietes"]);
    assert_eq!(
        checked.window.views()[1],
        &CheckedView::Empty {
            id: "proprietes".into()
        }
    );
}

/// Scenario "Table sans données".
#[test]
fn table_without_data() {
    let without_data = TABLE_CONTENT.replace(r#", "data": "/annuaire/personnes""#, "");
    let message = content_parse_error(&without_data);
    assert!(message.contains("`data`"), "{message}");
}

/// Scenarios "Vue vide avec des données", "Vue formulaire avec des données" and "Données sur
/// la vue".
#[test]
fn data_beside_a_table() {
    let data = r#""data": "/annuaire/personnes""#;
    for content in [
        in_widget(EMPTY_CONTENT, data),
        in_widget(FORM_CONTENT, data),
    ] {
        let message = content_parse_error(&split(&[TABLE_CONTENT, &content]));
        assert!(message.contains("`data`"), "{message}");
    }
    // As in the format 0.6: the data on the view, beside a table without data.
    let without_data = TABLE_CONTENT.replace(r#", "data": "/annuaire/personnes""#, "");
    let message = content_parse_error(&on_view(&without_data, data));
    assert!(message.contains("`data`"), "{message}");
}

/// Scenarios "Formulaire qui envoie", "Widget vide qui reçoit" and "Canal déclaré sur la vue".
#[test]
fn channels_according_to_the_widget() {
    let send = r#""send": "personne""#;
    let message = content_parse_error(&split(&[TABLE_CONTENT, &in_widget(FORM_CONTENT, send)]));
    assert!(message.contains("`send`"), "{message}");
    let receive = r#""receive": ["personne"]"#;
    let message = content_parse_error(&split(&[TABLE_CONTENT, &in_widget(EMPTY_CONTENT, receive)]));
    assert!(message.contains("`receive`"), "{message}");
    let message = content_parse_error(&on_view(TABLE_CONTENT, send));
    assert!(message.contains("`send`"), "{message}");
}

/// A key refused in a widget is reported at a line of the object of this widget: serde reads
/// the whole widget before `_type_` (design.md, Risks).
#[test]
fn refused_key_reported_in_its_widget() {
    let content = r#"{ "_type_": "View", "id": "proprietes",
        "widget": {
            "_type_": "Form",
            "send": "personne",
            "class": "Personne"
        } }"#;
    let text = with_window(&format!(
        r#"{{ "content": {} }}"#,
        split(&[TABLE_CONTENT, content])
    ));
    let line_of = |needle: &str| {
        let at = text.find(needle).expect(needle);
        text[..at].matches('\n').count() + 1
    };
    let first = line_of(r#""widget": {"#);
    let last = line_of(r#""class": "Personne""#) + 1;
    let JsonError { line, message, .. } = json_error(&text);
    assert!(message.contains("`send`"), "{message}");
    assert!(
        (first..=last).contains(&line),
        "line {line}, widget {first} to {last}"
    );
}

/// Scenario "Split d'un seul enfant", and a split without children.
#[test]
fn split_with_one_child() {
    let errors = content_errors(&split(&[TABLE_CONTENT]));
    assert_eq!(
        errors,
        [ConfigError::SplitChildren {
            split: "principal".into(),
            count: 1
        }]
    );
    let message = errors[0].to_string();
    assert!(
        message.contains("`principal`") && message.contains("`children`"),
        "{message}"
    );
    assert_eq!(
        content_errors(&split(&[])),
        [ConfigError::SplitChildren {
            split: "principal".into(),
            count: 0
        }]
    );
}

/// A tab stack, as JSON.
fn stack(children: &[&str]) -> String {
    let children = children.join(", ");
    format!(r#"{{ "_type_": "TabStack", "id": "fiches", "children": [ {children} ] }}"#)
}

/// Scenarios "Pile de deux vues" and "Pile dans un split".
#[test]
fn tab_stack() {
    let inner = split(&[TABLE_CONTENT, EMPTY_CONTENT]);
    let other = EMPTY_CONTENT.replacen("proprietes", "autre", 1);
    let checked = with_content(&stack(&[&inner, &other]))
        .check(&directory_model())
        .expect("check");
    let views: Vec<&str> = checked.window.views().iter().map(|v| v.id()).collect();
    assert_eq!(views, ["personnes", "proprietes", "autre"]);
    let Some(CheckedContent::TabStack(fiches)) = &checked.window.content else {
        panic!("a tab stack")
    };
    assert_eq!(fiches.id, "fiches");
    // The split has the title of its first view.
    let titles = ["personnes", "autre"].map(|id| ortelia_config::CheckedTitle::View(id.into()));
    assert_eq!(fiches.titles, titles);
}

/// Scenario "Pile qui suit la sélection".
#[test]
fn tab_stack_following_the_selection() {
    let without = stack(&[TABLE_CONTENT, EMPTY_CONTENT]);
    let with = without.replacen(r#""children""#, r#""followSelection": true, "children""#, 1);
    for (content, expected) in [(without, false), (with, true)] {
        let checked = (with_content(&content).check(&directory_model())).expect("check");
        let Some(CheckedContent::TabStack(fiches)) = &checked.window.content else {
            panic!("a tab stack")
        };
        assert_eq!(fiches.follow_selection, expected);
    }
}

/// Scenario "Un seul onglet", and the errors of the children of a stack.
#[test]
fn tab_stack_with_one_child() {
    let errors = content_errors(&stack(&[TABLE_CONTENT]));
    let expected = ConfigError::TabStackChildren {
        stack: "fiches".into(),
        count: 1,
    };
    assert_eq!(errors, [expected]);
    let message = errors[0].to_string();
    assert!(
        message.contains("`fiches`") && message.contains('1'),
        "{message}"
    );
    assert_eq!(
        content_errors(&stack(&[TABLE_CONTENT, TABLE_CONTENT])),
        [ConfigError::DuplicateContentId {
            id: "personnes".into()
        }]
    );
}

/// Scenario "Clé d'un split".
#[test]
fn tab_stack_with_a_direction() {
    let stack = stack(&[TABLE_CONTENT, EMPTY_CONTENT]).replacen(
        r#""children""#,
        r#""direction": "horizontal", "children""#,
        1,
    );
    let message = parse_error(&with_window(&format!(r#"{{ "content": {stack} }}"#)));
    assert!(message.contains("direction"), "{message}");
}

/// Scenario "Titre déclaré": a text cited by a title is used, in a tab or not.
#[test]
fn title_of_a_tab() {
    let mut json: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    let unused = |json: &serde_json::Value| {
        let app = AppFile::parse(&json.to_string()).expect("parse");
        let app = app.check(&directory_model()).expect("check");
        warnings(&app).len()
    };
    json["labels"]["items"]
        .as_array_mut()
        .expect("labels")
        .push(
            serde_json::json!({ "_type_": "TextLabel", "key": "onglet-personnes", "texts": [
            { "lang": "fr", "text": "Personnes" }, { "lang": "en", "text": "People" } ] }),
        );
    assert_eq!(unused(&json), 1);
    json["window"]["content"]["children"][0]["title"] = "onglet-personnes".into();
    assert_eq!(unused(&json), 0);
}

/// Scenario "Direction inconnue", and a missing direction.
#[test]
fn unknown_direction() {
    let diagonal = split(&[TABLE_CONTENT, EMPTY_CONTENT]).replace("horizontal", "diagonal");
    let message = parse_error(&with_window(&format!(r#"{{ "content": {diagonal} }}"#)));
    assert!(message.contains("diagonal"), "{message}");
    let missing =
        split(&[TABLE_CONTENT, EMPTY_CONTENT]).replace(r#""direction": "horizontal","#, "");
    let message = parse_error(&with_window(&format!(r#"{{ "content": {missing} }}"#)));
    assert!(message.contains("`direction`"), "{message}");
}

/// Scenario "Poids nul": the weight of a view, of a split, and a negative weight.
#[test]
fn zero_weight() {
    let inner = split(&[EMPTY_CONTENT, TABLE_CONTENT]).replace("principal", "droite");
    for (wrong, id) in [
        (weighted("0", TABLE_CONTENT), "personnes"),
        (weighted("-1", TABLE_CONTENT), "personnes"),
        (weighted("0", &inner), "droite"),
    ] {
        let errors = content_errors(&split(&[&weighted("2", OTHER_CONTENT), &wrong]));
        assert_eq!(errors, [ConfigError::Weight { id: id.into() }]);
        let message = errors[0].to_string();
        assert!(
            message.contains(&format!("`{id}`")) && message.contains("`weight`"),
            "{message}"
        );
    }
}

/// The weights of the children of a split, checked.
fn checked_weights(children: &[&str]) -> Vec<f64> {
    let checked = with_content(&split(children))
        .check(&directory_model())
        .expect("check");
    let Some(CheckedContent::Split(split)) = checked.window.content else {
        panic!("a split")
    };
    split.weights
}

/// Scenarios "Poids absents" (equal weights) and "Poids d'un seul enfant" (a child without
/// weight gets the mean of the others), and weights whose sum is beyond an `f64`.
#[test]
fn missing_weights() {
    let two = [TABLE_CONTENT, EMPTY_CONTENT];
    assert_eq!(checked_weights(&two), [1.0, 1.0]);
    assert_eq!(
        checked_weights(&[&weighted("60", TABLE_CONTENT), EMPTY_CONTENT]),
        [60.0, 60.0]
    );
    let three = |a: &str, b: &str| {
        checked_weights(&[
            &weighted(a, TABLE_CONTENT),
            EMPTY_CONTENT,
            &weighted(b, OTHER_CONTENT),
        ])
    };
    assert_eq!(three("50", "20"), [50.0, 35.0, 20.0]);
    assert_eq!(three("1e308", "1e308")[1], 1e308);
}

/// A weight of the content of the window has no effect, and the old list is refused.
#[test]
fn weight_out_of_a_split() {
    let app = with_content(&weighted("3", TABLE_CONTENT));
    app.check(&directory_model()).expect("check");
    let old = split(&[TABLE_CONTENT, EMPTY_CONTENT])
        .replace(r#""children""#, r#""weights": [1, 1], "children""#);
    let message = parse_error(&with_window(&format!(r#"{{ "content": {old} }}"#)));
    assert!(message.contains("`weights`"), "{message}");
}

/// Scenario "Deux vues de même identifiant", at two depths.
#[test]
fn two_views_with_the_same_identifier() {
    let errors = content_errors(&split(&[TABLE_CONTENT, TABLE_CONTENT]));
    assert_eq!(
        errors,
        [ConfigError::DuplicateContentId {
            id: "personnes".into()
        }]
    );
    assert!(
        errors[0].to_string().contains("`personnes`"),
        "{}",
        errors[0]
    );
    let inner = split(&[EMPTY_CONTENT, TABLE_CONTENT]).replace("principal", "droite");
    assert_eq!(
        content_errors(&split(&[TABLE_CONTENT, &inner])),
        [ConfigError::DuplicateContentId {
            id: "personnes".into()
        }]
    );
}

/// Scenario "Une vue et un split de même identifiant".
#[test]
fn view_and_split_with_the_same_identifier() {
    let view = TABLE_CONTENT.replace(r#""id": "personnes""#, r#""id": "principal""#);
    let errors = content_errors(&split(&[&view, EMPTY_CONTENT]));
    assert_eq!(
        errors,
        [ConfigError::DuplicateContentId {
            id: "principal".into()
        }]
    );
    assert!(
        errors[0].to_string().contains("`principal`"),
        "{}",
        errors[0]
    );
}

/// Scenario "Vue table dans un split imbriqué", with the errors of the whole tree gathered.
#[test]
fn table_view_in_a_nested_split() {
    let wrong = |id: &str, data: &str| {
        TABLE_CONTENT
            .replace(r#""id": "personnes""#, &format!(r#""id": "{id}""#))
            .replace("/annuaire/personnes", data)
    };
    let inner = split(&[&wrong("b", "/annuaire/persones"), EMPTY_CONTENT])
        .replace("principal", "droite")
        .replace("horizontal", "vertical");
    let errors = content_errors(&split(&[&weighted("0", &wrong("a", "/annuaire")), &inner]));
    assert_eq!(
        errors,
        [
            ConfigError::Weight { id: "a".into() },
            ConfigError::DataNotList {
                view: "a".into(),
                segment: "annuaire".into()
            },
            ConfigError::UnknownDataSegment {
                view: "b".into(),
                segment: "persones".into(),
                class: "Annuaire".into()
            }
        ]
    );
    let message = errors[2].to_string();
    assert!(
        message.contains("`b`") && message.contains("`persones`"),
        "{message}"
    );
}
