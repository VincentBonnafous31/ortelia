//! Tests of the styles of `app.json` (specification `styles`): the declared styles, their
//! colours, and the section `style` of a presentation and of a column of its table.

mod common;

use common::{check_with, compile, directory_model, single_error, test_file};
use ortelia_config::{
    AppFile, CheckedCondition, CheckedStyle, Color, CompareOp, ConfigError, ConfigWarning, SetId,
};
use serde_json::{Value, json};

/// The `app.json` of the directory with the styles `items`, and the section `style` in the
/// presentation of `Personne`, the third one.
fn directory(items: &Value, style: &Value) -> Value {
    let mut app: Value = serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON");
    app["styles"]["items"] = items.clone();
    let presentation = &mut app["presentations"]["items"][2];
    assert_eq!(presentation["class"], "Personne");
    presentation["style"] = style.clone();
    app
}

/// The section whose single rule gives the style `style` to those who refuse the contacts.
fn refused(path: &str, style: &str) -> Value {
    json!({ "rules": [
        { "when": { "_type_": "Compare", "path": path, "op": "EQ", "value": "false" },
          "style": style }
    ] })
}

/// The single error of the check of `app`, and its place.
fn error_at(app: &Value) -> (ConfigError, String) {
    let found = (AppFile::parse(&app.to_string()).expect("parse"))
        .check_located(&directory_model())
        .expect_err("errors");
    let [error] = &found[..] else {
        panic!("{found:?}");
    };
    (error.what.clone(), error.at.to_string())
}

/// Scenarios "Style selon une condition", "Style sans clé" and "Couleur valide".
#[test]
fn style_of_a_class() {
    let model = directory_model();
    let mut section = refused("contact_autorise", "discret");
    section["default"] = json!("normal");
    let items = json!([
        { "name": "normal" },
        { "name": "discret", "color": "#808080", "backgroundColor": "#FFE0e0",
          "italic": true, "strikethrough": true }
    ]);
    let checked = check_with(&directory(&items, &section), &model).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let personne = model.class_id("Personne").unwrap();
    let section = (checked.style_of(&model, SetId::DEFAULT, personne)).expect("a style");
    assert_eq!(section.default_style, Some(CheckedStyle::default()));
    let [(condition, style)] = &section.rules[..] else {
        panic!("{section:?}");
    };
    let discreet = CheckedStyle {
        color: Some(Color([128, 128, 128])),
        background: Some(Color([255, 224, 224])),
        italic: true,
        strikethrough: true,
        ..CheckedStyle::default()
    };
    assert_eq!(*style, discreet);
    let CheckedCondition::Compare { op, .. } = condition else {
        panic!("{condition:?}");
    };
    assert_eq!(*op, CompareOp::Eq);
}

/// Scenario "Application sans style", and "Styles non déclarés".
#[test]
fn no_style() {
    let mut app = directory(&json!([]), &Value::Null);
    app["styles"] = json!({});
    let checked = check_with(&app, &directory_model()).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);

    app.as_object_mut().expect("object").remove("styles");
    let error = AppFile::parse(&app.to_string()).expect_err("refused");
    assert!(error.to_string().contains("styles"), "{error}");
}

/// Scenarios "Nom en double" and "Nom vide": a name declared three times is reported once.
#[test]
fn names_of_the_styles() {
    let style = json!({ "default": "alerte" });
    let alert = json!({ "name": "alerte" });
    let (error, at) = error_at(&directory(&json!([alert, alert, alert]), &style));
    assert_eq!(
        error,
        ConfigError::DuplicateStyle {
            style: "alerte".into()
        }
    );
    assert_eq!(at, "styles.items[1].name");

    let (error, at) = error_at(&directory(&json!([alert, { "name": "" }]), &style));
    assert_eq!(error, ConfigError::EmptyStyleName);
    assert_eq!(at, "styles.items[1].name");
}

/// Scenario "Style inutilisé".
#[test]
fn unused_style() {
    let items = json!([{ "name": "discret" }, { "name": "alerte" }]);
    let app = directory(&items, &json!({ "default": "discret" }));
    let checked = check_with(&app, &directory_model()).expect("check");
    let [warning] = &checked.warnings[..] else {
        panic!("{:?}", checked.warnings);
    };
    let style = "alerte".to_owned();
    assert_eq!(warning.what, ConfigWarning::UnusedStyle { style });
    assert_eq!(warning.at.to_string(), "styles.items[1].name");
}

/// Scenario "Couleurs refusées": each colour is checked.
#[test]
fn wrong_colors() {
    for code in ["red", "#fff", "ff0000", "#ff00zz"] {
        for key in ["color", "backgroundColor"] {
            let items = json!([{ "name": "alerte", key: code }]);
            let (error, at) = error_at(&directory(&items, &json!({ "default": "alerte" })));
            assert_eq!(
                error,
                ConfigError::InvalidColor {
                    style: "alerte".into(),
                    code: code.into()
                }
            );
            assert_eq!(at, format!("styles.items[0].{key}"));
        }
    }
}

/// Scenarios "Style inconnu", "Condition fausse de forme" and "Section vide".
#[test]
fn errors_of_a_section() {
    let items = json!([{ "name": "discret" }]);
    let (error, at) = error_at(&directory(&items, &refused("contact_autorise", "discrete")));
    assert_eq!(
        error,
        ConfigError::UnknownStyle {
            class: "Personne".into(),
            location: "style.rules[0].style".into(),
            style: "discrete".into()
        }
    );
    assert_eq!(at, "presentations.items[2].style.rules[0].style");

    let (error, at) = error_at(&directory(&items, &refused("contact", "discret")));
    assert!(error.to_string().contains("`contact`"), "{error}");
    assert_eq!(at, "presentations.items[2].style.rules[0].when.path");

    let (error, at) = error_at(&directory(&items, &json!({})));
    assert_eq!(
        error,
        ConfigError::EmptyStyleSection {
            class: "Personne".into(),
            location: "style".into()
        }
    );
    assert_eq!(at, "presentations.items[2].style");
}

/// Scenarios "Style de toute une colonne" and "Style de colonne vide".
#[test]
fn style_of_a_column() {
    let model = directory_model();
    let mut app = directory(
        &json!([{ "name": "code", "monospace": true }]),
        &Value::Null,
    );
    let column = |app: &mut Value, style: Value| {
        app["presentations"]["items"][2]["table"]["columns"][0]["style"] = style;
    };
    column(&mut app, json!({ "default": "code" }));
    let checked = check_with(&app, &model).expect("check");
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let personne = model.class_id("Personne").unwrap();
    let table = (checked.table_of(&model, SetId::DEFAULT, personne)).expect("a table");
    let style = table.columns[0].style.as_ref().expect("a style");
    assert!(style.default_style.is_some_and(|style| style.monospace));
    assert!(table.columns[1..].iter().all(|c| c.style.is_none()));

    column(&mut app, json!({}));
    let (error, at) = error_at(&app);
    single_error(
        Err(vec![error]),
        &["`Personne`", "`table.columns[0].style`"],
    );
    assert_eq!(at, "presentations.items[2].table.columns[0].style");
}

/// Scenario "Style hérité" (`class-presentations`): `Employe` declares only a table.
#[test]
fn style_inherited() {
    let mut model: Value =
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("JSON");
    let classes = model["packages"][0]["classes"].as_array_mut();
    let employe = json!({ "name": "Employe", "superClass": "Personne" });
    classes.expect("classes").push(employe);
    let model = compile(&model.to_string());
    let items = json!([{ "name": "discret" }]);
    let mut app = directory(&items, &json!({ "default": "discret" }));
    let presentations = app["presentations"]["items"].as_array_mut();
    let table = json!({ "class": "Employe", "table": { "columns": [ { "path": "nom" } ] } });
    presentations.expect("presentations").push(table);
    let checked = check_with(&app, &model).expect("check");
    let style = |class: &str| {
        let class = model.class_id(class).unwrap();
        checked.style_of(&model, SetId::DEFAULT, class)
    };
    assert!(style("Employe").is_some());
    assert_eq!(style("Employe"), style("Personne"));
    assert_eq!(style("Annuaire"), None);
}
