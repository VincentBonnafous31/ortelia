//! Tests of the drawing of the styles (specification `styles`, requirement « Dessin d'un style »),
//! by the shapes painted: in a table of a view, and in the table of a form.

use egui::text::TextFormat;
use egui::{Color32, FontFamily, Rect, Role, Shape, Stroke};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, HarnessBuilder};
use ortelia_presentation::AppState;
use serde_json::{Value as Json, json};

use super::bold_family;
use crate::form::tests::content::click_node;
use crate::tests::table_icon::{app_with_table, equal};
use crate::tests::{
    Recorder, WINDOW, cell, directory_with, dispatcher_of, presentation_of, show, test_file,
};

const WIDOWED: &str = "Veuf, veuve";

const PALE: Color32 = Color32::from_rgb(0xff, 0xe0, 0xe0);
const DARK: Color32 = Color32::from_rgb(0x8b, 0, 0);
const GREY: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
const RED: Color32 = Color32::from_rgb(0xd6, 0x45, 0x45);

/// The `app.json` of the directory whose persons have styles: the rows of those who refuse the
/// contacts, of the divorced ones and of the married ones; the cells of the names and of the
/// sizes, and the situation of the married ones. Its window is their table.
pub(crate) fn styled_app() -> Json {
    let style = |condition: Json, style: &str| json!({ "when": condition, "style": style });
    let mut app = app_with_table(json!({
        "objectIcon": true,
        "sort": [ { "path": "nom" } ],
        "columns": [
            { "path": "nom", "style": { "default": "gras" } },
            { "path": "prenom" },
            { "path": "taille", "style": { "default": "chasse" } },
            { "path": "situation",
              "style": { "rules": [ style(equal("situation", "MARIE"), "rouge") ] } },
            { "path": "contact_autorise" } ] }));
    app["styles"]["items"] = json!([
        { "name": "refus", "color": "#808080", "italic": true, "strikethrough": true },
        { "name": "fonce", "backgroundColor": "#8b0000" },
        { "name": "clair", "backgroundColor": "#ffe0e0" },
        { "name": "gras", "bold": true },
        { "name": "chasse", "monospace": true },
        { "name": "rouge", "color": "#d64545", "underline": true } ]);
    presentation_of(&mut app, "Personne")["style"] = json!({ "rules": [
        style(equal("contact_autorise", "false"), "refus"),
        style(equal("situation", "DIVORCE"), "fonce"),
        style(equal("situation", "MARIE"), "clair") ] });
    app
}

/// The persons of the directory.
fn persons() -> String {
    test_file("annuaire/personnes.json")
}

fn opened(app: &Json, persons: &str) -> AppState {
    let mut state = directory_with(&app.to_string(), persons);
    assert!(state.open_errors().is_empty(), "{:?}", state.open_errors());
    state.prepare();
    state
}

/// The persons in the table of the window, Durand, a married one, selected if `selected`.
pub(crate) fn styled_table(selected: bool) -> AppState {
    let state = opened(&styled_app(), &persons());
    match selected {
        true => show(state, "Durand"),
        false => state,
    }
}

/// The persons in a table of the form of the directory.
pub(crate) fn styled_form() -> AppState {
    form_of(styled_app(), &persons())
}

/// The persons `persons` in a table of the form of the directory of `app`.
pub(crate) fn form_of(mut app: Json, persons: &str) -> AppState {
    presentation_of(&mut app, "Annuaire")["form"] = json!({ "elements": [
        { "_type_": "Field", "path": "personnes", "widget": { "_type_": "ContentTable" } } ] });
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    labels.push(
        json!({ "_type_": "ElementLabel", "element": "Annuaire.personnes",
        "texts": [ { "lang": "fr", "text": "Personnes" }, { "lang": "en", "text": "Persons" } ] }),
    );
    app["channels"] = json!([ { "id": "objet" } ]);
    app["window"]["content"] = json!({ "_type_": "Split", "id": "general",
        "direction": "horizontal", "children": [
            { "_type_": "View", "id": "arbre", "weight": 15,
              "widget": { "_type_": "Tree", "data": "/", "send": "objet" } },
            { "_type_": "View", "id": "proprietes", "weight": 85,
              "widget": { "_type_": "Form", "receive": ["objet"] } } ] });
    let mut state = opened(&app, persons);
    // The directory, under the root.
    click_node(&mut state, 1);
    state
}

/// The persons in the table of the window, three of their texts being colours, aligned in the three
/// ways, but for one, which is none, on rows of several backgrounds.
pub(crate) fn table_of_colors() -> AppState {
    let mut app = styled_app();
    let person = presentation_of(&mut app, "Personne");
    let texts = ["nom", "prenom", "notes"];
    let fields = texts.map(
        |path| json!({ "_type_": "Field", "path": path, "widget": { "_type_": "ColorField" } }),
    );
    person["form"] = json!({ "elements": fields });
    person["table"]["columns"] = json!([ { "path": "nom", "width": 120 },
        { "path": "prenom", "align": "center", "width": 120 },
        { "path": "notes", "align": "right", "width": 120 }, { "path": "situation" } ]);
    let mut persons: Json = serde_json::from_str(&persons()).expect("JSON");
    let list = persons.as_array_mut().expect("the persons");
    let codes = [
        "#2f9a57", "#1e1e1e", "vert", "#ffffff", "#8b0000", "#ffe0e0",
    ];
    for (person, code) in list.iter_mut().zip(codes) {
        for path in texts {
            person[path] = json!(code);
        }
    }
    opened(&app, &persons.to_string())
}

/// The persons in the table of the window, on large rows, Durand selected, with a comment in three
/// columns aligned in the three ways: a short one, one of two lines, and a longer one.
pub(crate) fn table_of_long_texts() -> AppState {
    let mut app = styled_app();
    let table = &mut presentation_of(&mut app, "Personne")["table"];
    table["rowHeight"] = json!("large");
    table["columns"] = json!([ { "path": "nom" },
        { "path": "notes", "width": 200 },
        { "path": "prenom", "align": "center", "width": 150 },
        { "path": "taille", "style": { "default": "chasse" } },
        { "path": "contact_autorise" } ]);
    let mut persons: Json = serde_json::from_str(&persons()).expect("JSON");
    let comments = [
        "Joignable",
        "Joignable le matin, avant dix heures",
        "Joignable le matin, avant dix heures, sauf le mercredi et pendant les vacances scolaires",
    ];
    let list = persons.as_array_mut().expect("the persons");
    for (person, comment) in list.iter_mut().zip(comments.iter().cycle()) {
        person["notes"] = json!(comment);
        person["prenom"] = json!(comment);
    }
    show(opened(&app, &persons.to_string()), "Durand")
}

pub(crate) fn drawn(state: AppState) -> Harness<'static, Recorder> {
    let mut harness = dispatcher_of(HarnessBuilder::default().with_size(WINDOW), state);
    harness.run();
    harness
}

/// The shapes painted, each with the part of the window where it is seen.
pub(crate) fn shapes(harness: &Harness<'_, Recorder>) -> Vec<(Rect, Shape)> {
    let mut found = Vec::new();
    let mut waiting: Vec<(Rect, Shape)> = (harness.output().shapes.iter())
        .map(|clipped| (clipped.clip_rect, clipped.shape.clone()))
        .collect();
    while let Some((clip, shape)) = waiting.pop() {
        match shape {
            Shape::Vec(shapes) => waiting.extend(shapes.into_iter().map(|shape| (clip, shape))),
            shape => found.push((clip, shape)),
        }
    }
    found
}

/// The rectangles painted in `color` at the height `y`, from left to right.
pub(crate) fn painted(harness: &Harness<'_, Recorder>, color: Color32, y: f32) -> Vec<Rect> {
    let mut found: Vec<Rect> = (shapes(harness).into_iter())
        .filter_map(|(clip, shape)| match shape {
            Shape::Rect(rect) if rect.fill == color => Some(rect.rect.intersect(clip)),
            _ => None,
        })
        .filter(|rect| rect.y_range().contains(y))
        .collect();
    found.sort_by(|a, b| a.left().total_cmp(&b.left()));
    found
}

/// The formats of the texts `text` painted, with their colour, that of their place if they have none.
fn formats(harness: &Harness<'_, Recorder>, text: &str) -> Vec<TextFormat> {
    (shapes(harness).into_iter())
        .filter_map(|(_, shape)| match shape {
            Shape::Text(shape) if shape.galley.text() == text => {
                let mut format = shape.galley.job.sections[0].format.clone();
                if format.color == Color32::PLACEHOLDER {
                    format.color = shape.fallback_color;
                }
                Some(format)
            }
            _ => None,
        })
        .collect()
}

/// The format of the only text `text` painted.
fn format(harness: &Harness<'_, Recorder>, text: &str) -> TextFormat {
    let formats = formats(harness, text);
    let [format] = formats.as_slice() else {
        panic!("{text}: {formats:?}")
    };
    format.clone()
}

/// The centre of the row of the person `name`.
pub(crate) fn middle(harness: &Harness<'_, Recorder>, name: &str) -> f32 {
    let mut fields = harness.query_all_by_role(Role::TextInput);
    let field = fields.find(|node| node.value().as_deref() == Some(name));
    let rect = field.map_or_else(|| cell(harness, name).rect(), |field| field.rect());
    rect.center().y
}

/// Checks the styles of the rows of the table drawn, which is that of a view or of a form.
fn check_rows(harness: &Harness<'_, Recorder>) {
    // The rows, in another order in a form: at the same distance, whatever their styles.
    let mut rows = [
        "Bernard", "Dupont", "Durand", "Garcia", "Lefebvre", "Martin", "Moreau", "Petit",
        "Richard", "Robert",
    ]
    .map(|name| middle(harness, name));
    rows.sort_by(f32::total_cmp);
    let pitch = rows[1] - rows[0];
    let even = |pair: &[f32]| (pair[1] - pair[0] - pitch).abs() < 0.6;
    assert!(rows.windows(2).all(even), "{rows:?}");

    // The background: the place of the icon and the five cells, without gap.
    for (name, color) in [("Bernard", DARK), ("Dupont", PALE), ("Durand", PALE)] {
        let band = painted(harness, color, middle(harness, name));
        assert_eq!(band.len(), 6, "{band:?}");
        for pair in band.windows(2) {
            assert!((pair[0].right() - pair[1].left()).abs() < 0.01, "{band:?}");
        }
        // The edge of the rows cuts half of the space above the first one.
        assert!((band[0].height() - pitch).abs() < 2.0, "{band:?}");
    }
    for name in ["Garcia", "Lefebvre"] {
        let row = middle(harness, name);
        assert_eq!(painted(harness, DARK, row), []);
        assert_eq!(painted(harness, PALE, row), []);
    }

    // The texts: white on the dark background, black on the pale one, the names bold.
    let bernard = format(harness, "Bernard");
    assert_eq!(bernard.font_id.family, bold_family());
    assert_eq!(bernard.color, Color32::WHITE);
    assert_eq!(format(harness, "Dupont").color, Color32::BLACK);
    let refused = format(harness, "Garcia");
    assert_eq!(refused.font_id.family, bold_family());
    assert_eq!(refused.color, GREY);
    assert!(refused.italics);
    assert_eq!(refused.strikethrough, Stroke::new(1.0, GREY));
    assert_eq!(refused.underline, Stroke::NONE);
    let size = format(harness, "1,77");
    assert_eq!(size.font_id.family, FontFamily::Monospace);
    assert!(size.italics);
    let plain = format(harness, "Lefebvre");
    assert_eq!(plain.font_id.family, bold_family());
    assert_eq!((plain.italics, plain.strikethrough), (false, Stroke::NONE));
}

/// Scenarios "Cellules d'une ligne colorée" and "Texte gras".
#[test]
fn rows_of_a_view() {
    check_rows(&drawn(styled_table(false)));
}

/// The same cells, in the widgets of a form.
#[test]
fn rows_of_a_form() {
    check_rows(&drawn(styled_form()));
}

/// Scenario "Alerte sélectionnée": the background of the selection, the text still bold.
#[test]
fn row_selected() {
    let harness = drawn(styled_table(true));
    let row = middle(&harness, "Durand");
    assert_eq!(painted(&harness, PALE, row), []);
    let selection = harness.ctx.global_style().visuals.selection;
    assert_eq!(painted(&harness, selection.bg_fill, row).len(), 6);
    let name = format(&harness, "Durand");
    assert_eq!(name.color, selection.stroke.color);
    assert_eq!(name.font_id.family, bold_family());
}

/// The text of a list has the style of its cell; the entries that it proposes have none.
#[test]
fn list_of_a_form() {
    let mut harness = drawn(styled_form());
    let refused = format(&harness, WIDOWED);
    assert!(refused.italics);
    assert_eq!(refused.color, GREY);
    let row = middle(&harness, "Dupont");
    let mut lists = harness.query_all_by_role(Role::ComboBox);
    let list = lists.find(|list| list.rect().y_range().contains(row));
    let list = list.expect("a list");
    let place = list.rect();
    let married = (shapes(&harness).into_iter()).find_map(|(_, shape)| match shape {
        Shape::Text(shape) if place.contains(shape.visual_bounding_rect().center()) => {
            Some(shape.galley.job.sections[0].format.clone())
        }
        _ => None,
    });
    let married = married.expect("the situation");
    assert_eq!(married.color, RED);
    assert_eq!(married.underline, Stroke::new(1.0, RED));

    list.click();
    drop(lists);
    harness.run();
    let widowed = formats(&harness, WIDOWED);
    let in_italics = |italics: bool| {
        let found = widowed.iter().filter(|format| format.italics == italics);
        found.count()
    };
    assert_eq!((in_italics(true), in_italics(false)), (1, 1));
}
