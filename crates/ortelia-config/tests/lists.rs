//! Tests of the lists of `app.json` (specification `app-config`, requirement « Listes
//! facultatives de la configuration »): an empty list and an absent one have the same meaning,
//! and a required list is never empty.

use std::collections::BTreeSet;

mod common;

use common::{check_with, directory_model, test_file};
use ortelia_config::{AppFile, CheckedApp, ConfigError};
use serde_json::{Value, json};

/// The `app.json` of the directory, as a JSON value to alter.
fn directory() -> Value {
    serde_json::from_str(&test_file("annuaire/app.json")).expect("JSON")
}

fn check(app: &Value) -> Result<CheckedApp, Vec<ConfigError>> {
    check_with(app, &directory_model())
}

/// The presentation of `class` in the directory.
fn presentation<'a>(app: &'a mut Value, class: &str) -> &'a mut Value {
    (app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations"))
    .iter_mut()
    .find(|p| p["class"] == class)
    .unwrap_or_else(|| panic!("no presentation of {class}"))
}

/// Scenario "Arbre sans clé `children`".
#[test]
fn tree_without_children() {
    let checked = |tree: Value| {
        let mut app = directory();
        presentation(&mut app, "Annuaire")["tree"] = tree;
        // Its context menu creates a person, which this tree no longer shows.
        let tree = &mut app["window"]["content"]["children"][0]["widget"];
        tree.as_object_mut().expect("object").remove("contextMenu");
        let checked = check(&app).expect("check");
        let class = directory_model().class_id("Annuaire").expect("Annuaire");
        checked.presentations()[&class].tree.clone()
    };
    let without = checked(json!({}));
    assert!(without.as_ref().expect("a section").is_empty());
    assert_eq!(without, checked(json!({ "children": [] })));
}

/// Scenario "Formulaire sans élément".
#[test]
fn form_without_elements() {
    let checked = |form: Value| {
        let mut app = directory();
        presentation(&mut app, "Personne")["form"] = form;
        let checked = check(&app).expect("check");
        let class = directory_model().class_id("Personne").expect("Personne");
        checked.presentations()[&class].form.clone()
    };
    let without = checked(json!({}));
    assert!(without.as_ref().expect("a section").elements.is_empty());
    assert_eq!(without, checked(json!({ "elements": [] })));
}

/// Scenario "Grille vide": the default grid, for a form and for a group.
#[test]
fn empty_grid_is_the_default_one() {
    let checked = |columns: Option<Value>| {
        let field = json!({ "_type_": "Field", "path": "nom" });
        let mut group = json!({ "_type_": "Group", "elements": [field] });
        let mut form = json!({});
        if let Some(columns) = columns {
            group["columns"] = columns.clone();
            form["columns"] = columns;
        }
        form["elements"] = json!([group]);
        let mut app = directory();
        presentation(&mut app, "Personne")["form"] = form;
        let checked = check(&app).expect("check");
        let class = directory_model().class_id("Personne").expect("Personne");
        checked.presentations()[&class].form.clone().expect("form")
    };
    let without = checked(None);
    assert_eq!(without.grow, [0.0, 1.0]);
    assert_eq!(checked(Some(json!([]))), without);
}

/// Scenario "Libellé sans texte", for the two kinds of labels.
#[test]
fn label_without_texts() {
    let mut app = directory();
    for (name, label) in [("key", "annuaire-titre"), ("element", "Personne.nom")] {
        let labels = app["labels"]["items"]
            .as_array_mut()
            .expect("labels")
            .iter_mut();
        let found = labels.filter(|l| l[name] == label);
        for label in found {
            label.as_object_mut().expect("object").remove("texts");
        }
    }
    let checked = check(&app).expect("check");
    for language in ["fr", "en"] {
        assert_eq!(checked.labels.text(language, "annuaire-titre"), None);
    }
    let parsed = AppFile::parse(&app.to_string()).expect("parse");
    let empty = parsed.labels.items.iter().filter(|l| l.texts().is_empty());
    assert_eq!(empty.count(), 2);
}

/// Scenario "Liste obligatoire vide": every list that the schema requires, emptied in a valid
/// configuration, is refused by one error that locates it. The schema gives the lists, so that
/// a new one cannot be forgotten here.
#[test]
fn required_lists_are_not_empty() {
    let condition = |condition: Value| {
        move |app: &mut Value| {
            presentation(app, "Personne")["icon"] =
                json!({ "rules": [ { "when": condition, "icon": "personne" } ] });
        }
    };
    type Change = Box<dyn Fn(&mut Value)>;
    // The list, in the definition (or the kind) of the schema that holds it; what empties it;
    // what the error cites.
    let cases: Vec<(&str, Change, &str)> = vec![
        (
            "LabelsDef.languages",
            Box::new(|app| app["labels"]["languages"] = json!([])),
            "languages",
        ),
        (
            "Menu.entries",
            Box::new(|app| {
                app["window"]["menu"] =
                    json!([ { "_type_": "Menu", "label": "annuaire-titre", "entries": [] } ]);
            }),
            "annuaire-titre",
        ),
        (
            "TabStack.children",
            Box::new(|app| {
                app["window"]["content"] =
                    json!({ "_type_": "TabStack", "id": "pile", "children": [] });
            }),
            "pile",
        ),
        (
            "Split.children",
            Box::new(|app| app["window"]["content"]["children"][1]["children"] = json!([])),
            "principal",
        ),
        (
            "Tabs.tabs",
            Box::new(|app| {
                presentation(app, "Personne")["form"] =
                    json!({ "elements": [ { "_type_": "Tabs", "tabs": [] } ] });
            }),
            "form.elements[0]",
        ),
        (
            "TreeChooser.selectable",
            Box::new(|app| {
                app["choosers"] = json!([
                    { "_type_": "TreeChooser", "id": "choix", "source": "/", "selectable": [], "result": "Objects" } ]);
            }),
            "choix",
        ),
        (
            "Chart.series",
            Box::new(|app| {
                app["window"]["content"] = json!({ "_type_": "View", "id": "courbe", "widget": {
                    "_type_": "Chart", "data": "/annuaire/personnes", "series": [] } });
            }),
            "courbe",
        ),
        (
            "QuantityDef.units",
            Box::new(|app| {
                app["units"] = json!({ "quantities": [ { "name": "vitesse", "units": [] } ] });
            }),
            "vitesse",
        ),
        (
            "And.conditions",
            Box::new(condition(json!({ "_type_": "And", "conditions": [] }))),
            "icon.rules[0].when",
        ),
        (
            "Or.conditions",
            Box::new(condition(json!({ "_type_": "Or", "conditions": [] }))),
            "icon.rules[0].when",
        ),
        (
            "In.values",
            Box::new(condition(
                json!({ "_type_": "In", "path": "nom", "values": [] }),
            )),
            "icon.rules[0].when",
        ),
    ];
    for (list, change, cited) in &cases {
        let mut app = directory();
        change(&mut app);
        let errors = check(&app).expect_err(list);
        assert!(
            errors.iter().any(|e| e.to_string().contains(cited)),
            "{list}: {errors:?}"
        );
    }

    let schema: Value =
        serde_json::from_str(&test_file("../schemas/app.schema.json")).expect("JSON");
    let mut required = BTreeSet::new();
    let mut objects = vec![("app".to_owned(), &schema)];
    for (name, definition) in schema["definitions"].as_object().expect("definitions") {
        objects.push((name.clone(), definition));
        for kind in definition["oneOf"].as_array().into_iter().flatten() {
            if let Some(name) = kind["properties"]["_type_"]["const"].as_str() {
                objects.push((name.to_owned(), kind));
            }
        }
    }
    for (name, object) in objects {
        for key in object["required"].as_array().into_iter().flatten() {
            let key = key.as_str().expect("a key");
            if object["properties"][key]["type"] == "array" {
                required.insert(format!("{name}.{key}"));
            }
        }
    }
    let tested: BTreeSet<String> = cases
        .iter()
        .map(|(list, _, _)| (*list).to_owned())
        .collect();
    assert_eq!(tested, required);
}
