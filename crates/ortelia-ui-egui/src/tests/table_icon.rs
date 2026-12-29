//! Tests of the icons in the cells of a table (specification `table-view`, requirement « Dessin
//! d'une icône dans une cellule »), on the directory whose window is its table alone.

use egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use ortelia_presentation::{AppState, TableIntent};
use serde_json::{Value as Json, json};

use crate::tests::{Recorder, WINDOW, folder_with, recorder_of, settle, table_intents, test_file};

/// The icons of the application of these tests, beside those of the directory.
const ICONS: [(&str, &str); 3] = [
    (
        "mariage",
        r##"<circle cx="5.5" cy="8" r="3.5"/><circle cx="10.5" cy="8" r="3.5"/>"##,
    ),
    ("autorise", r##"<path d="M2.5 8.5l3.5 3.5 7.5-8"/>"##),
    ("interdit", r##"<path d="M4 4l8 8M12 4l-8 8"/>"##),
];

fn color(icon: &str) -> &str {
    match icon {
        "mariage" => "#d9a441",
        "autorise" => "#3fae5a",
        _ => "#d9534f",
    }
}

/// A condition comparing `path` to `value`.
pub(crate) fn equal(path: &str, value: &str) -> Json {
    json!({ "_type_": "Compare", "path": path, "op": "EQ", "value": value })
}

/// The `app.json` of the directory whose window is its table, where the persons have the table
/// `table`.
pub(crate) fn app_with_table(table: Json) -> Json {
    let mut app: Json = serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    let presentations = app["presentations"]["items"].as_array_mut();
    let person = (presentations.expect("presentations").iter_mut())
        .find(|p| p["class"] == "Personne")
        .expect("Personne");
    person["table"] = table;
    app["channels"] = json!([]);
    app["window"]["content"] = json!({ "_type_": "View", "id": "personnes",
        "widget": { "_type_": "Table", "data": "/annuaire/personnes" } });
    app
}

/// The directory whose window is its table, with the icon of the person beside the name, a
/// default icon beside the number of children, an icon beside the situation of a married person,
/// and an icon instead of the check box; `hide_situation`: the situation is hidden too.
pub(crate) fn table_with_icons(hide_situation: bool) -> AppState {
    let columns = json!([
        { "path": "nom", "icon": { "_type_": "ObjectIcon" } },
        { "path": "nombre_enfants",
          "icon": { "_type_": "ConditionalIcon", "default": "annuaire" } },
        { "path": "situation", "hideValue": hide_situation,
          "icon": { "_type_": "ConditionalIcon",
            "rules": [ { "when": equal("situation", "MARIE"), "icon": "mariage" } ] } },
        { "path": "contact_autorise", "hideValue": true,
          "icon": { "_type_": "ConditionalIcon", "default": "interdit",
            "rules": [ { "when": equal("contact_autorise", "true"), "icon": "autorise" } ] } } ]);
    let mut app = app_with_table(json!({ "sort": [{ "path": "nom" }], "columns": columns }));
    let icons = app["icons"]["items"].as_array_mut().expect("icons");
    for (id, _) in ICONS {
        icons.push(json!({ "id": id, "file": format!("icons/{id}.svg") }));
    }
    let app = serde_json::to_string_pretty(&app).expect("JSON");
    let dir = folder_with(&app, &test_file("annuaire/personnes.json"));
    for (id, shape) in ICONS {
        let color = color(id);
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="{color}" stroke-width="2">{shape}</svg>"#
        );
        std::fs::write(dir.path().join(format!("icons/{id}.svg")), svg).expect("write");
    }
    // Everything is read at the opening: the folder can go.
    AppState::open(&dir.path().join("app.json"))
}

fn drawn(state: AppState) -> Harness<'static, Recorder> {
    let builder = Harness::builder().with_size(WINDOW);
    let mut harness = recorder_of(builder, state);
    harness.run();
    settle(&mut harness);
    harness.run();
    harness
}

/// The rectangles of the cells of the column of header `header`, one per row: those of its images
/// (`Role::Image`, with their name) or of its texts (`Role::Label`, with their text).
fn in_column(
    harness: &Harness<'_, Recorder>,
    header: &str,
    role: Role,
) -> Vec<(String, egui::Rect)> {
    let header = harness.get_by_role_and_label(Role::ColumnHeader, header);
    let header = header.rect();
    let mut nodes: Vec<(String, egui::Rect)> = (harness.query_all_by_role(role))
        .filter(|node| {
            let center = node.rect().center();
            header.x_range().contains(center.x) && center.y > header.bottom()
        })
        .map(|node| {
            let name = match role {
                Role::Image => node.accesskit_node().label(),
                _ => node.accesskit_node().value(),
            };
            (name.unwrap_or_default(), node.rect())
        })
        .collect();
    nodes.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    nodes
}

/// `true` if the values are the same, to the pixel.
fn same(values: impl Iterator<Item = f32>) -> bool {
    let values: Vec<f32> = values.collect();
    !values.is_empty() && values.iter().all(|v| (v - values[0]).abs() <= 1.0)
}

/// Scenario « Textes alignés »: the room of the icon is kept on a row without one.
#[test]
fn texts_aligned() {
    let harness = drawn(table_with_icons(false));
    let texts = in_column(&harness, "Situation", Role::Label);
    let images = in_column(&harness, "Situation", Role::Image);
    assert_eq!((texts.len(), images.len()), (9, 3));
    assert!(same(texts.iter().map(|(_, rect)| rect.left())));
    for (name, image) in images {
        assert_eq!(name, "", "the value shown names the row");
        let same_row = |rect: &egui::Rect| rect.y_range().contains(image.center().y);
        let (text, rect) = (texts.iter())
            .find(|(_, rect)| same_row(rect))
            .expect("text");
        assert_eq!(text, "Marié(e)");
        assert!(image.right() <= rect.left());
    }
}

/// Scenario « Nombre aligné à droite ».
#[test]
fn numbers_aligned_on_the_right() {
    let harness = drawn(table_with_icons(false));
    let numbers = in_column(&harness, "Enfants", Role::Label);
    let images = in_column(&harness, "Enfants", Role::Image);
    assert_eq!(images.len(), 10);
    assert!(same(images.iter().map(|(_, rect)| rect.left())));
    assert!(same(numbers.iter().map(|(_, rect)| rect.right())));
    assert!(images[0].1.right() < numbers[0].1.left());
}

/// Scenario « Valeur masquée nommée »: images named by the value, centred, without text nor check
/// box; the tooltip gives the value, on a row without icon too.
#[test]
fn hidden_value_named() {
    let mut harness = drawn(table_with_icons(true));
    assert_eq!(in_column(&harness, "Situation", Role::Label), []);
    assert_eq!(harness.query_all_by_role(Role::CheckBox).count(), 0);
    let images = in_column(&harness, "Situation", Role::Image);
    let names: Vec<&str> = images.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["Marié(e)"; 3]);
    let header = harness.get_by_role_and_label(Role::ColumnHeader, "Situation");
    let center = header.rect().center().x;
    assert!((images[0].1.center().x - center).abs() <= 2.0);

    let contact = in_column(&harness, "Contact", Role::Image);
    assert_eq!(contact.len(), 10);
    let count = |text: &str| contact.iter().filter(|(name, _)| name == text).count();
    // One person has no value: the icon of the default, without name.
    assert_eq!((count("vrai"), count("faux"), count("")), (6, 3, 1));

    let row = |name: &str| {
        let names = in_column(&harness, "Nom", Role::Label);
        let (_, rect) = names.into_iter().find(|(n, _)| n == name).expect("name");
        rect.center().y
    };
    let pacs = egui::pos2(center, row(&unmarried(&harness)));
    let shown = |harness: &Harness<'_, Recorder>| {
        // The text of the tooltip; the cell has it as its name too.
        let mut texts = harness.query_all_by_role(Role::Label);
        texts.any(|node| node.accesskit_node().value().as_deref() == Some("Célibataire"))
    };
    assert!(!shown(&harness));
    harness.hover_at(pacs);
    harness.run_steps(10);
    assert!(shown(&harness));
}

/// Scenario « Valeur masquée d'une seule classe »: in a column shared by two classes, the icon of
/// the class that hides its value is named by it, and the other class shows its value.
#[test]
fn value_hidden_by_one_class_named() {
    let columns = |situation: Json| json!({ "columns": [ { "path": "nom" }, situation ] });
    let icon = json!({ "_type_": "ConditionalIcon", "default": "annuaire" });
    let hidden = json!({ "path": "situation", "hideValue": true, "icon": icon });
    let mut app = app_with_table(columns(hidden));
    let presentations = app["presentations"]["items"].as_array_mut();
    presentations
        .expect("presentations")
        .push(json!({ "class": "Employe", "table": columns(json!({ "path": "situation" })) }));
    let persons = json!([ { "nom": "Un", "situation": "MARIE" },
        { "_type_": "Employe", "nom": "Deux", "situation": "MARIE" } ]);
    let dir = folder_with(&app.to_string(), &persons.to_string());
    let mut model: Json =
        serde_json::from_str(&test_file("annuaire/annuaire.model.json")).expect("the model");
    let classes = model["packages"][0]["classes"].as_array_mut();
    (classes.expect("classes")).push(json!({ "name": "Employe", "superClass": "Personne" }));
    std::fs::write(dir.path().join("annuaire.model.json"), model.to_string()).expect("write");

    let harness = drawn(AppState::open(&dir.path().join("app.json")));
    let images = in_column(&harness, "Situation", Role::Image);
    let names: Vec<&str> = images.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["Marié(e)"]);
    let texts = in_column(&harness, "Situation", Role::Label);
    let texts: Vec<&str> = texts.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(texts, ["Marié(e)"]);
}

/// The name of a single person.
fn unmarried(harness: &Harness<'_, Recorder>) -> String {
    let persons: Vec<Json> =
        serde_json::from_str(&test_file("annuaire/personnes.json")).expect("persons");
    let single =
        |name: &str| (persons.iter()).any(|p| p["nom"] == name && p["situation"] == "CELIBATAIRE");
    (in_column(harness, "Nom", Role::Label).into_iter())
        .map(|(name, _)| name)
        .find(|name| single(name))
        .expect("a single person")
}

/// Scenario « Clic sur une icône »: the image does not take the click from its row.
#[test]
fn click_on_an_icon() {
    let mut harness = drawn(table_with_icons(true));
    for header in ["Nom", "Situation"] {
        let (_, image) = in_column(&harness, header, Role::Image)[0];
        let rows = in_column(&harness, "Nom", Role::Label);
        let row = (rows.iter()).position(|(_, rect)| rect.y_range().contains(image.center().y));
        harness.state_mut().intents.clear();
        harness.hover_at(image.center());
        harness.run();
        harness.drag_at(image.center());
        harness.run();
        harness.drop_at(image.center());
        harness.run();
        let click = TableIntent::ClickRow {
            row: row.expect("the row of the image"),
            toggle: false,
            range: false,
        };
        assert_eq!(table_intents(&harness), [click], "{header}");
    }
}
