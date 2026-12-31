//! Tests of the editor of the styles (specifications `configuration-editor` and
//! `presentation-editor`): their node, their table, and those that the rows of a class and the
//! cells of a column cite, in the window of design of a copy of the directory.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::configuration::tests::reopened;
use crate::form::FormCell;
use crate::test_support::{click_box, column_of, equal, form, presentation_of, table};
use crate::tests::column_icon::select_column;
use crate::tests::config_paths::{
    At, add, applied, apply, choose_entry, choose_row, content, design, fill, holder, link,
    new_application, no_problem, open,
};
use crate::tests::design_config::{
    LABEL_ICON_TREE, PERSON, TABLE, editor, show_element, show_presentation,
};
use crate::tests::label_editor::{
    both_windows, cell, column_texts, headers, row_with, saved, type_label,
};
use crate::tests::model_editor::{FORM, problems, select};
use crate::tree::tests::{labels, row, tree};
use crate::{AppState, CellStyle, Color, Intent};

const STYLES: &str = "Styles";
const NAME: &str = "Nom";
const TEXT: &str = "Texte";
const GREY: Color = Color([0x80, 0x80, 0x80]);

/// The directory in design mode, whose persons who refuse the contacts have the style `discret`.
fn with_a_style() -> (TempDir, AppState) {
    both_windows(|app| {
        app["styles"]["items"] = json!([ { "name": "discret", "color": "#808080" } ]);
        presentation_of(app, "Personne")["style"] = json!({ "rules": [
            { "when": equal("contact_autorise", "false"), "style": "discret" } ] });
    })
}

/// The styles of the cells of the column of header `header` in the main window.
fn cells(state: &AppState, header: &str) -> Vec<CellStyle> {
    let shown = table(state);
    let column = column_of(state, header);
    (0..shown.row_count())
        .map(|row| shown.cell_style(row, column, shown.row_style(row)))
        .collect()
}

/// The number of the cells of the column `header` whose text is of the colour `color`.
fn count(state: &AppState, header: &str, color: Color) -> usize {
    let cells = cells(state, header).into_iter();
    cells.filter(|cell| cell.color == Some(color)).count()
}

/// Scenarios "Enfants de l'application" and "Arbre en anglais".
#[test]
fn one_node_for_the_styles() {
    let (_dir, state) = editor();
    let shown = labels(&state);
    let place = shown
        .iter()
        .position(|label| label == STYLES)
        .expect("node");
    assert_eq!(shown[place - 1], "Icônes");
    assert!(shown[place + 1].contains("personnes"), "{shown:?}");
    assert!(!tree(&state).expandable(row(&state, STYLES)));
}

/// Scenario "Application neuve".
#[test]
fn node_of_a_new_application() {
    let (_dir, mut state) = new_application();
    let editor = design(&mut state);
    select(editor, STYLES);
    assert_eq!(
        headers(editor),
        [
            NAME,
            TEXT,
            "Fond",
            "Gras",
            "Italique",
            "Souligné",
            "Barré",
            "Chasse fixe"
        ]
    );
    assert_eq!(column_texts(editor, NAME), [""; 0]);
    no_problem(editor);
}

/// Scenario "Style renommé".
#[test]
fn style_renamed() {
    let (dir, mut state) = with_a_style();
    let editor = design(&mut state);
    select(editor, STYLES);
    let line = row_with(editor, NAME, "discret");
    type_label(editor, line, NAME, "efface");
    applied(&mut state);
    assert_eq!(count(&state, "Nom", GREY), 3);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let mut app = saved(&dir);
    assert_eq!(app["styles"]["items"][0]["name"], "efface");
    let section = &presentation_of(&mut app, "Personne")["style"];
    assert_eq!(section["rules"][0]["style"], "efface");
}

/// Scenarios "Couleur changée" and "Couleur fausse".
#[test]
fn color_changed() {
    let (_dir, mut state) = with_a_style();
    assert_eq!(count(&state, "Nom", GREY), 3);
    let editor = design(&mut state);
    select(editor, STYLES);
    let line = row_with(editor, NAME, "discret");
    type_label(editor, line, TEXT, "#0000ff");
    applied(&mut state);
    assert_eq!(count(&state, "Nom", Color([0, 0, 0xff])), 3);

    let editor = design(&mut state);
    let line = row_with(editor, NAME, "discret");
    type_label(editor, line, TEXT, "rouge");
    apply(editor);
    assert_eq!(problems(editor).len(), 1);
    let line = row_with(editor, NAME, "discret");
    let table = content(editor, "items");
    let found = cell(editor, &line, TEXT, |_, shown| {
        let shown = shown.expect("a cell");
        let set = form(editor, FORM).problem_set().table_cell(&table, shown);
        let FormCell::Widget(field) = shown.cell else {
            panic!("a field")
        };
        set.field(field)
            .map_or(Vec::new(), |problems| problems.lines)
    });
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("rouge"), "{found:?}");
}

/// Scenario "Couleur prise dans la palette", for the configuration.
#[test]
fn background_of_the_palette() {
    let (dir, mut state) = with_a_style();
    let light_red = (state.texts().palette.rows()[0].iter())
        .find(|named| named.name == "rouge clair")
        .expect("in the palette")
        .color;
    let editor = design(&mut state);
    select(editor, STYLES);
    let line = row_with(editor, NAME, "discret");
    let intent = cell(editor, &line, "Fond", |_, shown| {
        let shown = shown.expect("a cell");
        let FormCell::Widget(field) = shown.cell else {
            panic!("a field")
        };
        shown.form.color_intent(field, Some(light_red))
    });
    crate::tests::content::run(editor, intent);
    assert_eq!(column_texts(editor, "Fond"), [light_red.to_string()]);
    applied(&mut state);
    let of_the_rows = cells(&state, "Nom").into_iter();
    let backgrounds = of_the_rows.filter(|cell| cell.background == Some(light_red));
    assert_eq!(backgrounds.count(), 3);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    assert_eq!(
        saved(&dir)["styles"]["items"][0]["backgroundColor"],
        light_red.to_string()
    );
}

/// Scenario "Widget choisi" (`Champ de couleur proposé` and `Champ d'unité dans l'application de
/// design`).
#[test]
fn widgets_of_a_text() {
    widget_of_a_text("ColorField", ["Couleur", "Color"]);
    widget_of_a_text("UnitField", ["Unité", "Unit"]);
}

/// Gives to the name of the persons the widget `widget`, proposed as `labels` in both languages.
fn widget_of_a_text(widget: &str, labels: [&str; 2]) {
    let (dir, mut state) = both_windows(|_| {});
    let editor = design(&mut state);
    show_element(editor, PERSON, "Champ : nom");
    fill(editor, "widget", 0, widget);
    let proposed = |editor: &AppState, label: &str| {
        let widget = content(editor, "widget").reference();
        let classes = holder(editor, "widget").content_classes(widget).to_vec();
        classes.iter().any(|(_, proposed)| proposed == label)
    };
    assert!(proposed(editor, labels[0]));
    editor.dispatch(Intent::SetLanguage("en".into()));
    editor.prepare();
    assert!(proposed(editor, labels[1]));
    applied(&mut state);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let app = saved(&dir).to_string();
    let expected = json!({ "widget": { "_type_": widget } }).to_string();
    assert!(app.contains(expected.trim_matches(['{', '}'])), "{app}");
}

/// Removes the icon of the persons: the only rules of the form are then those of the style.
fn without_icon(app: &mut Json) {
    let person = presentation_of(app, "Personne").as_object_mut();
    person.expect("an object").remove("icon");
    let icons = app["icons"]["items"].as_array_mut().expect("the icons");
    icons.retain(|icon| icon["id"] != "personne");
}

/// Scenarios "Style des lignes sans JSON" and "Style d'une colonne sans JSON".
#[test]
fn styles_made_without_json() {
    let (dir, mut state) = both_windows(without_icon);
    let editor = design(&mut state);
    select(editor, STYLES);
    add(editor, "items", 0, "Style");
    let line = row_with(editor, NAME, "");
    type_label(editor, line.clone(), TEXT, "#808080");
    type_label(editor, line, NAME, "discret");
    apply(editor);

    show_presentation(editor, PERSON, LABEL_ICON_TREE);
    click_box(editor, FORM, "Style");
    add(editor, "rules", 0, "StyleRule");
    link(
        editor,
        At::Row("rules", "StyleRule", 0),
        "Style",
        "Style : discret",
    );
    fill(editor, "when", 0, "Compare");
    let condition = At::Row("when", "Compare", 0);
    open(editor, condition, "Chemin");
    choose_row(editor, &["contact_autorise"]);
    choose_entry(editor, condition, "Valeur", "faux");
    applied(&mut state);
    let refused = |state: &AppState| (count(state, "Nom", GREY), count(state, "Prénom", GREY));
    assert_eq!(refused(&state), (3, 3));

    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    select_column(editor, "nom");
    click_box(editor, FORM, "Style");
    link(editor, At::Shown, "Style par défaut", "Style : discret");
    applied(&mut state);
    assert_eq!(refused(&state), (10, 3));

    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let mut app = saved(&dir);
    let person = presentation_of(&mut app, "Personne");
    assert_eq!(
        person["style"],
        json!({ "rules": [ { "when": equal("contact_autorise", "false"), "style": "discret" } ] })
    );
    assert_eq!(
        person["table"]["columns"][0]["style"],
        json!({ "default": "discret" })
    );
    assert_eq!(refused(&reopened(&dir)), (10, 3));
}
