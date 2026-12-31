//! Tests of the units in the window of design (specifications `model-editor` and
//! `configuration-editor`): the unit chosen for an attribute and for a data type, the node of the
//! units of the application, and the entry of the menus, in a copy of the directory.

use std::fs;
use std::path::Path;

use serde_json::{Value as Json, json};

use crate::chooser::tests::{children_of, row_at, rows, selected, toggle};
use crate::form::FormCell;
use crate::test_support::{cells_of, click_box, form, headers, outline, show_tab, table};
use crate::tests::config_paths::{
    At, add, applied, apply, button, choose_entry, choose_row, design, directory, directory_with,
    fill, link, no_problem, open, row, text, type_at,
};
use crate::tests::content::run;
use crate::tests::design_config::{
    APPLICATION, FORM_TAB, PERSON, TABLE, add_element, elements, select_element, show_presentation,
};
use crate::tests::label_editor::{both_windows, saved};
use crate::tests::model_editor::{FORM, choose, create_in, rename, select, unfold};
use crate::{AppState, Intent, UnitAfter};

const UNIT: &str = "Unité";
const SIZE: &str = "Attribut taille : Float";

/// The form of the attribute `taille`, of the unit `m`, in the window of design.
fn show_size(state: &mut AppState) -> &mut AppState {
    let editor = design(state);
    unfold(editor, "Classe : Personne");
    select(editor, SIZE);
    editor
}

/// The header of the column of the size in the main window.
fn size_header(state: &AppState) -> String {
    let headers = headers(table(state));
    let found = headers.into_iter().find(|text| text.starts_with("Taille"));
    found.expect("the column of the size").to_owned()
}

/// Selects the first quantity of the node of the units: its form follows.
fn select_quantity(editor: &mut AppState) {
    let (cell, line) = row(editor, ("quantities", "Quantity", 0));
    let click = form(editor, FORM).select_intent(&cell, &line);
    run(editor, click);
}

/// Scenario "Unité d'un attribut", the current one shown at first.
#[test]
fn unit_of_an_attribute() {
    let (_dir, mut state) = directory();
    assert_eq!(size_header(&state), "Taille (m)");
    let editor = show_size(&mut state);
    open(editor, At::Shown, UNIT);
    assert_eq!(rows(editor)[1..3], ["  angle", "  distance"]);
    assert_eq!(
        selected(editor),
        Some(vec!["distance".to_owned(), "m".to_owned()])
    );
    let distance = row_at(editor, &["distance"]);
    assert!(!editor.chooser().expect("a dialog").selectable(distance));
    let units = children_of(editor, distance);
    assert_eq!(units, ["mm", "cm", "m", "km", "NM"]);
    choose_row(editor, &["distance", "cm"]);
    assert_eq!(text(editor, At::Shown, UNIT), "cm");
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille (cm)");
}

/// Scenarios "Unité lue sur le capteur" and "Attribut renommé": the unit of a person is an attribute
/// of the directory.
#[test]
fn unit_read_on_a_container() {
    const OF: &str = "Classe du conteneur";
    const PATH: &str = "Attribut de l'unité";
    let change_model = |path: &Path, change: &dyn Fn(&mut Json)| {
        let file = path.join("annuaire.model.json");
        let text = fs::read_to_string(&file).expect("read");
        let mut model: Json = serde_json::from_str(&text).expect("JSON");
        let classes = &mut model["packages"][0]["classes"];
        for class in classes.as_array_mut().expect("the classes") {
            change(class);
        }
        fs::write(file, model.to_string()).expect("write");
    };
    let (dir, mut state) = directory_with(|path| {
        change_model(path, &|class| {
            if class["name"] == "Annuaire" {
                class["attributes"] = json!([ { "name": "unite", "type": "String" } ]);
            }
        });
    });
    let editor = show_size(&mut state);
    type_at(editor, At::Shown, UNIT, "");
    click_box(editor, FORM, "Unité lue sur un conteneur");
    assert!(button(editor, At::Shown, OF).is_some());
    assert!(button(editor, At::Shown, PATH).is_none(), "no class yet");
    link(editor, At::Shown, OF, "Classe : Annuaire");
    open(editor, At::Shown, PATH);
    assert_eq!(rows(editor), ["Annuaire", "  unite", "  personnes"]);
    choose_row(editor, &["unite"]);
    assert_eq!(text(editor, At::Shown, PATH), "unite");
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille");

    let editor = design(&mut state);
    unfold(editor, "Classe : Annuaire");
    rename(editor, "Attribut unite : String", "Feature", "unite_mesure");
    no_problem(editor);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let mut found = Json::Null;
    let text = fs::read_to_string(dir.path().join("annuaire/annuaire.model.json")).expect("read");
    let model: Json = serde_json::from_str(&text).expect("JSON");
    for class in model["packages"][0]["classes"]
        .as_array()
        .expect("the classes")
    {
        let attributes = class["attributes"].as_array().into_iter().flatten();
        if let Some(size) = attributes.into_iter().find(|a| a["name"] == "taille") {
            found = size["unitFrom"].clone();
        }
    }
    assert_eq!(found, json!({ "of": "Annuaire", "path": "unite_mesure" }));
}

/// The rows of the dialog are named in the language of the interface, with the symbols.
#[test]
fn texts_of_the_dialog() {
    let (_dir, mut state) = directory();
    let editor = show_size(&mut state);
    open(editor, At::Shown, UNIT);
    let texts = |state: &AppState| {
        let dialog = state.chooser().expect("a dialog");
        let nodes = (0..dialog.row_count()).filter_map(|row| dialog.node(row));
        nodes
            .map(|node| node.label.text().to_owned())
            .collect::<Vec<_>>()
    };
    let french = texts(editor);
    for text in ["Température", "Durée", "km (km)"] {
        assert!(french.iter().any(|label| label == text), "{french:?}");
    }
    editor.dispatch(Intent::SetLanguage("en".into()));
    editor.prepare();
    let english = texts(editor);
    assert!(english.contains(&"Duration".to_owned()), "{english:?}");
}

/// Scenario "Unité saisie": a unit that Ortelia does not know.
#[test]
fn unit_typed() {
    let (_dir, mut state) = directory();
    let editor = show_size(&mut state);
    type_at(editor, At::Shown, UNIT, "coudée");
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille (coudée)");
    let editor = design(&mut state);
    open(editor, At::Shown, UNIT);
    assert_eq!(selected(editor), None);
}

/// Scenario "Unité d'un type de donnée".
#[test]
fn unit_of_a_data_type() {
    let (dir, mut state) = directory();
    let editor = design(&mut state);
    create_in(editor, "Package : annuaire", "nouveau-type-de-donnee");
    type_at(editor, At::Shown, "Nom", "Temperature");
    choose(editor, "Type de base", "Type de base : Float");
    open(editor, At::Shown, UNIT);
    toggle(editor, &["temperature"]);
    choose_row(editor, &["temperature", "degC"]);
    applied(&mut state);
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    let file = dir.path().join("annuaire/annuaire.model.json");
    let model = std::fs::read_to_string(file).expect("read");
    let model: serde_json::Value = serde_json::from_str(&model).expect("JSON");
    assert_eq!(
        model["packages"][0]["dataTypes"][1],
        json!({ "name": "Temperature", "baseType": "Float", "unit": "degC" })
    );
}

/// Scenario "Grandeur de l'application".
#[test]
fn quantity_of_the_application() {
    let (dir, mut state) = directory();
    let editor = design(&mut state);
    create_in(editor, APPLICATION, "nouvelles-unites");
    add(editor, "quantities", 0, "Quantity");
    select_quantity(editor);
    type_at(editor, At::Shown, "Nom", "debit");
    add(editor, "units", 0, "Unit");
    type_at(editor, At::Row("units", "Unit", 0), "Nom", "m3/s");
    applied(&mut state);

    let editor = show_size(&mut state);
    open(editor, At::Shown, UNIT);
    toggle(editor, &["debit"]);
    choose_row(editor, &["debit", "m3/s"]);
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille (m3/s)");
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    assert_eq!(
        saved(&dir)["units"],
        json!({ "quantities": [ { "name": "debit", "units": [
            { "name": "m3/s", "factor": 1.0, "offset": 0.0 } ] } ] })
    );
}

/// The unit shown by default is chosen in the same dialog, and the main window follows; a choice
/// of the user is kept until this declaration changes.
#[test]
fn unit_shown_by_default() {
    let (_dir, mut state) = both_windows(|app| {
        app["units"] = json!({ "shown": [ { "unit": "cm" } ] });
    });
    assert_eq!(size_header(&state), "Taille (cm)");
    let unit = |unit: &str| Intent::SetUnit {
        quantity: "distance".into(),
        unit: Some(unit.into()),
    };
    run(&mut state, unit("km"));
    let editor = show_size(&mut state);
    type_at(editor, At::Shown, "Borne inférieure", "1");
    apply(editor);
    crate::tests::config_paths::follow(&mut state);
    assert_eq!(size_header(&state), "Taille (km)");

    let editor = design(&mut state);
    select(editor, "Unités");
    show_tab(editor, FORM, "Unités affichées");
    open(editor, At::Row("shown", "ShownUnit", 0), UNIT);
    choose_row(editor, &["distance", "mm"]);
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille (mm)");
}

/// Scenario "Unité de l'application renommée" (`object-chooser`).
#[test]
fn unit_renamed() {
    let (dir, mut state) = both_windows(|app| {
        app["units"] = json!({ "quantities": [
            { "name": "vitesse", "units": [ { "name": "noeud" } ] } ],
            "shown": [ { "unit": "noeud" } ] });
    });
    let editor = show_size(&mut state);
    type_at(editor, At::Shown, UNIT, "noeud");
    applied(&mut state);
    let editor = design(&mut state);
    select(editor, "Unités");
    select_quantity(editor);
    type_at(editor, At::Row("units", "Unit", 0), "Nom", "nd");
    apply(editor);
    no_problem(editor);
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille (nd)");
    state.dispatch(Intent::Design(Box::new(Intent::Save)));
    assert_eq!(saved(&dir)["units"]["shown"], json!([ { "unit": "nd" } ]));
}

/// Scenario "Entrée des unités".
#[test]
fn entry_of_the_units() {
    let (_dir, mut state) = both_windows(|app| {
        app["window"]["menu"] = json!([ { "_type_": "Menu", "label": "annuaire-titre",
            "entries": [ { "_type_": "Languages" } ] } ]);
    });
    let editor = design(&mut state);
    select(editor, "Fenêtre");
    let menu = elements(editor)[0].clone();
    select_element(editor, &menu);
    add_element(editor, "Choix des unités");
    applied(&mut state);
    let shown = outline(&state.menu_bar().expect("a menu bar"));
    let place = shown.iter().position(|entry| entry == "  Distance");
    let place = place.unwrap_or_else(|| panic!("{shown:?}"));
    assert_eq!(shown[place + 1], "    Celle du modèle *");
}

/// Scenario "Unité d'un champ choisie": in the same dialog as that of an attribute.
#[test]
fn unit_of_a_field() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, FORM_TAB);
    add_element(editor, "Champ");
    type_at(editor, At::Shown, "Chemin", "taille");
    fill(editor, "widget", 0, "NumberField");
    let widget = At::Row("widget", "NumberField", 0);
    open(editor, widget, UNIT);
    toggle(editor, &["distance"]);
    choose_row(editor, &["distance", "km"]);
    choose_entry(editor, widget, "Place de l'unité", "Dans une liste");
    type_at(editor, widget, "Décimales", "4");
    applied(&mut state);
    let (form, cell) = (cells_of(form(&state, "proprietes")).into_iter())
        .filter_map(|(form, cell)| match cell {
            FormCell::Widget(field) => Some((form, field)),
            _ => None,
        })
        .next_back()
        .expect("the field added");
    assert_eq!(form.unit_after(cell), UnitAfter::List("km"));
}

/// Scenario "Colonne arrondie", with a unit.
#[test]
fn numbers_of_a_column() {
    let (_dir, mut state) = directory();
    let editor = design(&mut state);
    show_presentation(editor, PERSON, TABLE);
    let size = (0..)
        .map(|n| At::Row("columns", "Column", n))
        .find(|&at| text(editor, at, "Chemin") == "taille")
        .expect("the column of the size");
    open(editor, size, UNIT);
    toggle(editor, &["distance"]);
    choose_row(editor, &["distance", "cm"]);
    type_at(editor, size, "Décimales", "1");
    applied(&mut state);
    assert_eq!(size_header(&state), "Taille (cm)");
    let shown = table(&state);
    let column = (headers(shown).iter()).position(|header| *header == "Taille (cm)");
    let texts: Vec<String> = (0..shown.row_count())
        .filter_map(|row| {
            shown
                .cell(row, column.expect("shown"))
                .value
                .text()
                .map(str::to_owned)
        })
        .collect();
    assert!(
        !texts.is_empty() && texts.iter().all(|text| text.ends_with(",0")),
        "{texts:?}"
    );
}
