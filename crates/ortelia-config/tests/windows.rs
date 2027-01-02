//! Tests of the secondary windows of `app.json` (specification `app-config`): their reading, their
//! check, the action that opens them, and the warning of a window that nothing opens.

mod common;

use ortelia_config::{
    AppFile, CheckedActionKind, CheckedApp, CheckedView, ConfigError, ConfigWarning,
};
use serde_json::{Value, json};

use common::{check_with, compile, single_error};

const MODEL: &str = r#"{ "formatVersion": "0.14", "packages": [ { "name": "p", "classes": [
    { "name": "Racine", "references": [ { "name": "personnes", "type": "Personne", "upperBound": -1 } ] },
    { "name": "Personne", "attributes": [ { "name": "nom", "type": "String", "identifier": true } ] }
  ] } ] }"#;

fn view(id: &str, widget: Value) -> Value {
    json!({ "_type_": "View", "id": id, "widget": widget })
}

fn table(id: &str) -> Value {
    view(id, json!({ "_type_": "Table", "data": "/personnes" }))
}

/// A table of the persons in the main window, a menu that cites the action `ouvrir-fiches`, and
/// the window `fiches`, open at the start, whose content is the form of a person.
fn app() -> Value {
    json!({ "formatVersion": "0.73", "id": "a", "name": "A", "icons": {}, "styles": {},
        "presentations": {},
        "labels": { "languages": [ { "code": "fr" } ], "items": [
            { "_type_": "TextLabel", "key": "fiches-titre", "texts": [ { "lang": "fr", "text": "Fiches" } ] },
            { "_type_": "TextLabel", "key": "menu", "texts": [ { "lang": "fr", "text": "Affichage" } ] } ] },
        "model": { "file": "m.model.json", "root": "Racine" },
        "actions": { "items": [
            { "_type_": "OpenWindow", "id": "ouvrir-fiches", "window": "fiches" } ] },
        "window": { "content": table("personnes"), "menu": [ { "_type_": "Menu", "label": "menu",
            "entries": [ item("ouvrir-fiches") ] } ] },
        "windows": [ { "id": "fiches", "title": "fiches-titre", "width": 600, "height": 500,
            "openAtStart": true, "content": view("proprietes", json!({ "_type_": "Form" })) } ] })
}

fn item(action: &str) -> Value {
    json!({ "_type_": "Item", "action": action })
}

fn parse(app: &Value) -> Result<AppFile, ConfigError> {
    AppFile::parse(&app.to_string())
}

fn check(app: &Value) -> CheckedApp {
    check_with(app, &compile(MODEL)).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The errors of the check, each with its place.
fn errors(app: &Value) -> Vec<(String, ConfigError)> {
    let errors = parse(app).expect("parse").check_located(&compile(MODEL));
    (errors.expect_err("errors").into_iter())
        .map(|error| (error.at.to_string(), error.what))
        .collect()
}

fn warnings(app: &Value) -> Vec<(String, ConfigWarning)> {
    (check(app).warnings.iter())
        .map(|warning| (warning.at.to_string(), warning.what.clone()))
        .collect()
}

/// Scenarios "Fenêtre déclarée", "Sans titre ni taille" of the format, "Action dans la barre de
/// menus" and "Action citée par un menu".
#[test]
fn a_declared_window() {
    let checked = check(&app());
    assert!(checked.warnings.is_empty(), "{:?}", checked.warnings);
    let [window] = &checked.windows[..] else {
        panic!("one window: {:?}", checked.windows)
    };
    assert_eq!(
        (window.id.as_str(), window.title.as_deref()),
        ("fiches", Some("fiches-titre"))
    );
    assert_eq!((window.width, window.height), (Some(600), Some(500)));
    assert!(window.open_at_start);
    assert!(matches!(window.views()[..], [CheckedView::Form { .. }]));
    let views: Vec<&str> = checked.views().into_iter().map(CheckedView::id).collect();
    assert_eq!(views, ["personnes", "proprietes"]);

    let [action] = &checked.actions[..] else {
        panic!("one action")
    };
    assert_eq!(action.kind, CheckedActionKind::OpenWindow { window: 0 });
    assert_eq!(action.label, None);
    assert!(!action.kind.needs_widget());
}

/// Only the identifier is required.
#[test]
fn the_defaults_of_a_window() {
    let mut app = app();
    app["windows"] = json!([ { "id": "fiches" } ]);
    app["labels"]["items"]
        .as_array_mut()
        .expect("items")
        .remove(0);
    let window = &check(&app).windows[0];
    assert_eq!((window.width, window.height), (None, None));
    assert_eq!((&window.title, &window.content), (&None, &None));
    assert!(!window.open_at_start);
}

/// Scenario "Sans fenêtre secondaire".
#[test]
fn without_windows() {
    let mut app = app();
    let object = app.as_object_mut().expect("object");
    object.remove("windows");
    object["actions"] = json!({});
    object["window"] = json!({ "content": table("personnes") });
    assert!(check(&app).windows.is_empty());
}

/// Scenario "Identifiant en double": reported once, for three windows too.
#[test]
fn two_windows_of_the_same_identifier() {
    let mut app = app();
    for _ in 0..2 {
        let windows = app["windows"].as_array_mut().expect("windows");
        windows.push(json!({ "id": "fiches" }));
    }
    let error = ConfigError::DuplicateWindow {
        id: "fiches".into(),
    };
    assert!(error.to_string().contains("`fiches`"), "{error}");
    assert_eq!(errors(&app), [("windows[1].id".to_owned(), error)]);
}

/// Scenario "Taille hors limites".
#[test]
fn a_size_out_of_range() {
    let mut app = app();
    app["windows"][0]["width"] = json!(50);
    let [(place, error)] = &errors(&app)[..] else {
        panic!("one error")
    };
    assert_eq!(place, "windows[0].width");
    let message = error.to_string();
    for cited in ["`fiches`", "`width`", "50"] {
        assert!(message.contains(cited), "{cited}: {message}");
    }
}

/// Scenario "Barre de menus".
#[test]
fn a_menu_bar_is_refused() {
    let mut app = app();
    app["windows"][0]["menu"] = json!([]);
    let message = parse(&app).expect_err("refused").to_string();
    assert!(message.contains("`menu`"), "{message}");
}

/// Scenario "Erreur dans une vue": the same error as in the main window.
#[test]
fn an_error_in_a_view() {
    let wrong = view("t", json!({ "_type_": "Table", "data": "/gens" }));
    let mut app = app();
    app["windows"][0]["content"] = wrong.clone();
    let secondary = errors(&app);
    app["windows"][0]["content"] = Value::Null;
    app["window"]["content"] = wrong;
    let main = errors(&app);
    assert_eq!(secondary[0].0, "windows[0].content.widget.data");
    assert_eq!(main[0].0, "window.content.widget.data");
    assert_eq!(secondary[0].1, main[0].1);
}

/// An error in the main window does not hide those of the others.
#[test]
fn the_errors_of_every_window() {
    let mut app = app();
    app["window"]["content"]["widget"]["data"] = json!("/gens");
    app["windows"][0]["content"] = view("t", json!({ "_type_": "Table", "data": "/gens" }));
    let places: Vec<String> = errors(&app).into_iter().map(|(place, _)| place).collect();
    assert_eq!(
        places,
        [
            "window.content.widget.data",
            "windows[0].content.widget.data"
        ]
    );
}

/// Scenario "Deux fenêtres": one set of identifiers for all the windows.
#[test]
fn the_same_view_in_two_windows() {
    let mut app = app();
    app["windows"][0]["content"] = table("personnes");
    let id = "personnes".to_owned();
    let error = ConfigError::DuplicateContentId { id };
    assert_eq!(errors(&app), [("windows[0].content.id".to_owned(), error)]);
}

/// Scenario "Fenêtre inconnue".
#[test]
fn an_unknown_window() {
    let mut app = app();
    app["actions"]["items"][0]["window"] = json!("fiche");
    let [(place, error)] = &errors(&app)[..] else {
        panic!("one error")
    };
    assert_eq!(place, "actions.items[0].window");
    let message = error.to_string();
    for cited in ["`ouvrir-fiches`", "`fiche`"] {
        assert!(message.contains(cited), "{cited}: {message}");
    }
}

/// Scenario "Fenêtre absente".
#[test]
fn an_action_without_window() {
    let mut app = app();
    let action = app["actions"]["items"][0].as_object_mut().expect("action");
    action.remove("window");
    let message = parse(&app).expect_err("refused").to_string();
    assert!(message.contains("`window`"), "{message}");
}

/// Scenario "Raccourci d'une ouverture".
#[test]
fn the_shortcut_of_an_opening_is_its_own() {
    let mut app = app();
    app["actions"]["items"] = json!([
        { "_type_": "OpenWindow", "id": "ouvrir-fiches", "window": "fiches", "shortcut": "Ctrl+N" },
        { "_type_": "Create", "id": "ajouter-personne", "label": "menu", "owner": "Racine",
          "reference": "personnes", "shortcut": "Ctrl+N" } ]);
    let cited = ["`Ctrl+N`", "`ouvrir-fiches`", "`ajouter-personne`"];
    single_error(check_with(&app, &compile(MODEL)), &cited);
}

/// The warning of `fiches`, which nothing opens.
fn never_opened() -> Vec<(String, ConfigWarning)> {
    let window = "fiches".to_owned();
    let warning = ConfigWarning::WindowNeverOpened { window };
    assert!(warning.to_string().contains("`fiches`"), "{warning}");
    vec![("windows[0].id".to_owned(), warning)]
}

/// Scenario "Action absente", for a window open at the start.
#[test]
fn a_window_without_action() {
    let mut app = app();
    app["actions"] = json!({});
    app["window"]["menu"][0]["entries"] = json!([ { "_type_": "Languages" } ]);
    assert_eq!(warnings(&app), never_opened());
}

/// Scenario "Action citée nulle part".
#[test]
fn an_action_that_no_entry_cites() {
    let mut app = app();
    app["window"]["menu"][0]["entries"] = json!([ { "_type_": "Languages" } ]);
    assert_eq!(warnings(&app), never_opened());
}

/// Scenario "Action citée par la fenêtre elle-même".
#[test]
fn an_action_cited_by_the_window_itself() {
    let mut app = app();
    app["window"]["menu"][0]["entries"] = json!([ { "_type_": "Languages" } ]);
    let mut other = table("autre");
    other["widget"]["toolbar"] = json!([item("ouvrir-fiches")]);
    app["windows"][0]["content"] = other.clone();
    assert_eq!(warnings(&app), never_opened());
    // The same toolbar in the main window, then in another one.
    app["windows"][0]["content"] = Value::Null;
    app["window"]["content"] = other.clone();
    assert_eq!(warnings(&app), []);
    app["window"]["content"] = Value::Null;
    app["actions"]["items"]
        .as_array_mut()
        .expect("actions")
        .push(json!({ "_type_": "OpenWindow", "id": "ouvrir-autre", "window": "autre" }));
    app["window"]["menu"][0]["entries"] = json!([item("ouvrir-autre")]);
    let windows = app["windows"].as_array_mut().expect("windows");
    windows.push(json!({ "id": "autre", "content": other }));
    assert_eq!(warnings(&app), []);
}

/// The toolbar of a content in a form opens the window if the form is shown outside it.
#[test]
fn an_action_cited_by_a_form() {
    let mut app = app();
    app["window"]["menu"][0]["entries"] = json!([ { "_type_": "Languages" } ]);
    app["presentations"] = json!({ "items": [ { "class": "Racine", "form": { "elements": [
        { "_type_": "Field", "path": "personnes",
          "widget": { "_type_": "ContentTable", "toolbar": [item("ouvrir-fiches")] } } ] } } ] });
    assert_eq!(warnings(&app), never_opened());
    app["window"]["content"] = view("fiche", json!({ "_type_": "Form" }));
    assert_eq!(warnings(&app), []);
}
