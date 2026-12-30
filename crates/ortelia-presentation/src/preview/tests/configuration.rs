//! Tests of the preview of the configuration (specification `configuration-preview`, deltas of
//! `design-mode`, `configuration-editor` and `ui-texts`), on copies of the directory.

use ortelia_model::document::Target;
use ortelia_model::validation::Severity;
use ortelia_service::builtin::DESIGN_APP_SOURCE;
use ortelia_service::json::{read_json, write_json};
use serde_json::{Value as Json, json};

use super::*;
use crate::session::SessionFile;
use crate::test_support::{
    assert_parts, declare_prepared_filters, directory_edited, presentation_of, send_to_table,
    split, table_view,
};
use crate::tests::label_editor::label;
use crate::tests::list_sizes;
use crate::{FilterIntent, FormCell};

const APP: &str = "app.json";

/// Changes the configuration edited in one transaction, as an Appliquer of the window of design
/// does.
pub(super) fn configure(state: &mut AppState, change: impl FnOnce(&mut Json)) {
    edit_source(state, DESIGN_APP_SOURCE, change);
}

/// Changes the only object of the source `id` of the window of design, as it would be written, in
/// one transaction.
pub(super) fn edit_source(state: &mut AppState, id: &str, change: impl FnOnce(&mut Json)) {
    let (target, mut json) = edited_source(state, id);
    change(&mut json);
    let context = &editor(state).app.as_ref().expect("opened").context;
    let shape = context.document().shape_of(target);
    let model = context.model().clone();
    edit_model(state, |document| {
        let text = json.to_string();
        let loaded = read_json(text.as_bytes(), model, shape, Default::default()).expect("read");
        (document.edit())
            .replace(target, loaded.fragment)
            .expect("replaced");
    });
}

/// The only object of the source `id` of the window of design, as it would be written, and its
/// place.
pub(super) fn edited_source(state: &AppState, id: &str) -> (Target, Json) {
    let editor = state.design().expect("design mode").app.as_ref();
    let context = &editor.expect("opened").context;
    let mut sources = context.sources().iter();
    let target = sources.find(|s| s.id == id).expect("source").target;
    let Target::Reference { parent, reference } = target else {
        panic!("a branch")
    };
    let document = context.document();
    let shape = document.shape_of(target);
    let heads = document.store().children(parent, reference);
    let mut text = Vec::new();
    write_json(&mut text, document.store(), shape, heads).expect("written");
    (target, serde_json::from_slice(&text).expect("JSON"))
}

/// The configuration edited, as it would be written.
pub(super) fn configured(state: &AppState) -> Json {
    edited_source(state, DESIGN_APP_SOURCE).1
}

/// The reasons why the preview does not follow; none if it does.
pub(super) fn reasons(state: &mut AppState) -> Vec<String> {
    if state.preview_stale().is_none() {
        return Vec::new();
    }
    state.dispatch(Intent::ShowPreview);
    let lines = state.dialog().expect("reasons").lines.to_vec();
    state.dispatch(Intent::CloseDialog);
    lines
}

/// The columns of the table of `Personne`.
fn columns(json: &mut Json) -> &mut Vec<Json> {
    let columns = &mut json["presentations"]["items"][2]["table"]["columns"];
    columns.as_array_mut().expect("columns")
}

/// Scenario "Configuration appliquée" (`session-state`): the size of a list of a form is not
/// declared, and stays.
#[test]
fn size_of_a_list_kept() {
    let dir = list_sizes::stations();
    let mut state = enter(&dir);
    crate::tree::tests::select_row(&mut state, 1);
    state.prepare();
    list_sizes::resize(&mut state, Some(200.0));
    let forms = |state: &AppState| -> Vec<_> {
        let views = state.session().expect("opened").views;
        views.into_iter().filter_map(|view| view.form).collect()
    };
    let (before, title) = (forms(&state), state.window().title.clone());
    assert_eq!(before.len(), 1);
    configure(&mut state, |json| {
        json["window"]["title"] = json!("Réseau");
    });
    assert_ne!(state.window().title, title);
    assert_eq!(forms(&state), before);
}

/// The configuration in French only.
fn without_english(json: &mut Json) {
    json["labels"]["languages"]
        .as_array_mut()
        .expect("languages")
        .pop();
    for label in json["labels"]["items"].as_array_mut().expect("labels") {
        let texts = label["texts"].as_array_mut().expect("texts");
        texts.retain(|text| text["lang"] == "fr");
    }
}

/// The first column goes one place down.
fn move_first_column(json: &mut Json) {
    columns(json).swap(0, 1);
}

/// The names of the two first columns of the table, and their widths.
fn first_columns(state: &AppState) -> Vec<(String, f32)> {
    let Some(ViewRef::Table(table)) = state.view("personnes") else {
        panic!("no table")
    };
    let columns = table.columns().into_iter().take(2);
    columns
        .map(|c| (c.header().to_owned(), c.width()))
        .collect()
}

/// The labels of the rows selected in the tree.
pub(super) fn selected_in_the_tree(state: &AppState) -> Vec<String> {
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("no tree")
    };
    let rows = (0..tree.row_count()).filter(|&row| tree.is_selected(row));
    rows.map(|row| tree.label(row)).collect()
}

fn names(columns: &[(String, f32)]) -> Vec<&str> {
    columns.iter().map(|(name, _)| name.as_str()).collect()
}

fn resize(state: &mut AppState, column: usize, width: f32) {
    state.dispatch(Intent::table(
        "personnes",
        TableIntent::ResizeColumn { column, width },
    ));
}

pub(super) fn revision(state: &AppState) -> u64 {
    let app = state.app.as_ref().expect("opened");
    app.context.document().revision()
}

/// The first name of `Dupont` becomes `Anne` in the data.
fn modify(state: &mut AppState) {
    set_value(state, "Dupont", "prenom", "Anne");
    assert!(state.is_modified());
}

// --- Followed ---

/// Scenarios "Colonne déplacée" and "Sélection gardée".
#[test]
fn column_moved() {
    let (_dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    let (before, dupont) = (revision(&state), person(&state, "Dupont"));
    configure(&mut state, move_first_column);
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(names(&first_columns(&state)), ["Prénom", "Nom"]);
    // The table shows the first names first.
    assert_eq!(selected_names(&state, "personnes"), ["Marie"]);
    assert_eq!(selected_in_the_tree(&state), ["Dupont"]);
    assert_eq!(form(&state, "proprietes").object(), Some(dupont));
    // The document stays the same.
    assert_eq!(revision(&state), before);
    assert!(!state.is_modified());
}

/// Scenario "Gabarit d'un libellé".
#[test]
fn template_of_a_label() {
    let (_dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    configure(&mut state, |json| {
        let text = |lang: &str| json!({ "lang": lang, "text": "{prenom} {nom}" });
        let label = json!({ "_type_": "TextLabel", "key": "personne-gabarit",
            "texts": [text("fr"), text("en")] });
        json["labels"]["items"]
            .as_array_mut()
            .expect("labels")
            .push(label);
        json["presentations"]["items"][2]["label"] = json!({ "text": "personne-gabarit" });
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    let banner = form(&state, "proprietes").banner().expect("banner").label;
    assert_eq!(banner.as_deref(), Some("Marie Dupont"));
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("no tree")
    };
    assert!((0..tree.row_count()).any(|row| tree.label(row) == "Marie Dupont"));
}

/// Scenario "Vue supprimée".
#[test]
fn view_removed() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        // A split has two children at least: the table takes its place.
        let split = &mut json["window"]["content"]["children"][1];
        *split = split["children"][0].take();
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    assert!(state.view("proprietes").is_none());
    assert!(state.view("personnes").is_some() && state.view("arbre").is_some());
}

/// Scenario "Icône changée": the same icon has the bytes of the other file.
#[test]
fn file_of_an_icon_changed() {
    let (_dir, mut state) = directory();
    let bytes = |state: &AppState, id: &str| {
        let icon = state.icons().iter().find(|icon| icon.id == id);
        icon.expect("icon").bytes.clone()
    };
    let (other, generation) = (bytes(&state, "annuaire"), state.icons_generation());
    configure(&mut state, |json| {
        let icons = json["icons"]["items"].as_array_mut().expect("icons");
        let icon = icons.iter_mut().find(|icon| icon["id"] == "personne");
        icon.expect("personne")["file"] = json!("icons/annuaire.svg");
    });
    assert_eq!(bytes(&state, "personne"), other);
    assert_ne!(state.icons_generation(), generation);
    let generation = state.icons_generation();
    configure(&mut state, move_first_column);
    assert_eq!(state.icons_generation(), generation);
}

/// Scenario "Classe citée renommée".
#[test]
fn cited_class_renamed() {
    let (_dir, mut state) = directory();
    rename(&mut state, "Class", "Personne", "Individu");
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(table(&state).row_count(), 10);
    let model = state.app.as_ref().expect("opened").context.model();
    assert!(model.class_id("Individu").is_some());
}

/// Scenario "Langue supprimée": both windows change.
#[test]
fn language_removed() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::SetLanguage("en".into()));
    configure(&mut state, without_english);
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(state.language(), Some("fr"));
    assert_eq!(names(&first_columns(&state)), ["Nom", "Prénom"]);
    assert_eq!(state.texts().button_quit, "Quitter");
    assert_eq!(state.design().expect("design").language(), Some("fr"));
}

/// Scenario "Libellé d'un élément supprimé" (`model-preview`): a warning, not an error.
#[test]
fn label_of_an_element_removed() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| {
        let elements = json["presentations"]["items"][2]["form"]["elements"].as_array_mut();
        elements.expect("elements").pop();
    });
    delete(&mut state, "Attribute", "notes");
    assert_eq!(reasons(&mut state), [""; 0]);
    assert!(!has_attribute(&state, "notes"));
}

// --- Data kept ---

/// Scenarios "Largeur changée" and "Données enregistrées avant la configuration".
#[test]
fn data_kept_then_saved_alone() {
    let (dir, mut state) = directory();
    modify(&mut state);
    let (before, app) = (revision(&state), read(&dir, APP));
    configure(&mut state, |json| columns(json)[0]["width"] = json!(150));
    assert_eq!(first_columns(&state)[0].1, 150.0);
    assert_eq!(revision(&state), before);
    let modified = &state.app.as_ref().expect("opened").modified;
    assert_eq!(modified, &[true]);
    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none());
    assert!(read(&dir, PERSONS).contains("Anne"));
    assert_eq!(read(&dir, APP), app);
}

// --- Settings of the user ---

/// Scenario "Largeur déclarée changée".
#[test]
fn declared_width_changed() {
    let (_dir, mut state) = directory();
    resize(&mut state, 0, 200.0);
    resize(&mut state, 1, 180.0);
    configure(&mut state, |json| columns(json)[0]["width"] = json!(150));
    let shown: Vec<f32> = first_columns(&state).iter().map(|c| c.1).collect();
    assert_eq!(shown, [150.0, 180.0]);
}

/// Scenario "Libellé changé"; the shares and the filter of the user stay too.
#[test]
fn settings_kept_by_another_change() {
    let (_dir, mut state) = directory();
    for intent in [
        TableIntent::SortBy {
            column: 2,
            add: false,
        },
        TableIntent::MoveColumn { from: 1, to: 0 },
        TableIntent::SetFilter("du".into()),
    ] {
        state.dispatch(Intent::table("personnes", intent));
    }
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.5, 0.5],
    });
    let before = state.session().expect("session");
    configure(&mut state, |json| {
        json["labels"]["items"][0]["texts"][0]["text"] = json!("Autre texte");
    });
    assert_eq!(state.session(), Some(before));
    assert_parts(split(&state, "principal").parts(), &[0.5, 0.5]);
}

/// Scenario "Parts d'un split", in the presentation: the share declared wins.
#[test]
fn declared_shares_changed() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::SplitResized {
        split: "principal".into(),
        shares: vec![0.5, 0.5],
    });
    configure(&mut state, |json| {
        json["window"]["content"]["children"][1]["children"][0]["weight"] = json!(130);
    });
    let shares = [130.0 / 165.0, 35.0 / 165.0];
    assert_parts(split(&state, "principal").parts(), &shares);
}

/// Scenario "Taille de la fenêtre".
#[test]
fn declared_size_changed() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::WindowResized {
        width: 900.0,
        height: 650.0,
    });
    assert_eq!(state.window_resize(), None);
    configure(&mut state, |json| json["window"]["width"] = json!(1200));
    let resize = state.window_resize().expect("asked");
    assert_eq!((resize.width, resize.height), (1200.0, 650.0));
    assert_eq!(state.reported_window_size(), (1200.0, 650.0));
    // Asked once.
    configure(&mut state, move_first_column);
    assert_eq!(state.window_resize(), Some(resize));
}

/// The directory opened with its session state, closed once, in design mode.
fn with_session() -> (TempDir, AppState) {
    let dir = directory_copy();
    let app = dir.path().join(APP);
    AppState::open_with_session(&app, &[]).save_session();
    let mut state = AppState::open_with_session(&app, &[]);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    (dir, state)
}

fn new_order_and_width(json: &mut Json) {
    move_first_column(json);
    columns(json)[1]["width"] = json!(222);
}

/// Scenario "Réouverture avec l'état de session".
#[test]
fn reopened_with_the_session_state() {
    let (dir, mut state) = with_session();
    configure(&mut state, new_order_and_width);
    state.dispatch(in_design(Intent::Save));
    state.dispatch(Intent::RequestClose);
    assert!(state.quit_requested());
    state.save_session();
    let state = AppState::open_with_session(&dir.path().join(APP), &[]);
    let shown = first_columns(&state);
    assert_eq!(names(&shown), ["Prénom", "Nom"]);
    assert_eq!(shown[1].1, 222.0);
}

/// Closing with the configuration given up: the session state does not keep its values.
#[test]
fn session_state_without_the_configuration_given_up() {
    let (dir, mut state) = with_session();
    resize(&mut state, 1, 180.0);
    configure(&mut state, new_order_and_width);
    state.dispatch(Intent::RequestClose);
    state.dispatch(in_design(Intent::Quit));
    assert!(state.quit_requested());
    state.save_session();
    let state = AppState::open_with_session(&dir.path().join(APP), &[]);
    let shown = first_columns(&state);
    assert_eq!(names(&shown), ["Nom", "Prénom"]);
    assert_eq!((shown[0].1, shown[1].1), (140.0, 180.0));
}

/// The table of the persons, among whose columns `notes` is hidden, with `options`.
fn hide_notes(json: &mut Json, options: &[(&str, bool)]) {
    let table = &mut presentation_of(json, "Personne")["table"];
    let columns = table["columns"].as_array_mut().expect("columns");
    columns.push(json!({ "path": "notes", "hidden": true }));
    for &(option, value) in options {
        table[option] = json!(value);
    }
}

/// The headers of the table of the persons.
fn headers(state: &AppState) -> Vec<&str> {
    crate::test_support::headers(table_view(state, "personnes"))
}

/// Scenarios "Colonnes choisies gardées" and "Colonne masquée en mode design".
#[test]
fn choice_of_columns_kept() {
    let dir = directory_edited(|app| hide_notes(app, &[("columnChoice", true)]));
    let mut state = enter(&dir);
    let show = |state: &mut AppState, choice, shown| {
        let intent = TableIntent::ShowColumn { choice, shown };
        send_to_table(state, "personnes", intent);
    };
    show(&mut state, 8, true);
    show(&mut state, 1, false);
    configure(&mut state, |json| columns(json)[0]["width"] = json!(222));
    let shown = headers(&state);
    assert_eq!((shown[0], shown[1]), ("Nom", "Né le"));
    assert_eq!((shown.len(), shown.last()), (8, Some(&"Notes")));

    configure(&mut state, |json| columns(json)[4]["hidden"] = json!(true));
    let shown = headers(&state);
    assert_eq!((shown.len(), shown.last()), (7, Some(&"Notes")));
    assert!(!shown.iter().any(|header| header.starts_with("Taille")));
}

/// Scenario "Réglages gardés en mode design" (`session-state`).
#[test]
fn settings_kept_while_open() {
    let dir = directory_edited(|app| hide_notes(app, &[("keepSettings", false)]));
    let mut state = enter(&dir);
    let filter = TableIntent::SetFilter("dup".to_owned());
    send_to_table(&mut state, "personnes", filter);
    configure(&mut state, |json| columns(json)[0]["width"] = json!(222));
    let table = table_view(&state, "personnes");
    assert_eq!((table.filter(), table.row_count()), (Some("dup"), 1));
}

/// Scenario "Colonne filtrée gardée".
#[test]
fn filter_of_a_column_kept() {
    let dir = directory_edited(|app| hide_notes(app, &[("columnFilter", true)]));
    let mut state = enter(&dir);
    let column = crate::test_support::column_of(&state, "Situation");
    let keep = FilterIntent::Keep {
        value: 1,
        kept: true,
    };
    for intent in [
        FilterIntent::Toggle { column },
        FilterIntent::KeepAll { kept: false },
        keep,
    ] {
        send_to_table(&mut state, "personnes", TableIntent::Filter(intent));
    }
    let opening = |state: &AppState| {
        let table = table_view(state, "personnes");
        table.open_filter().expect("open").opening()
    };
    let before = opening(&state);
    configure(&mut state, |json| columns(json)[0]["width"] = json!(222));
    let table = table_view(&state, "personnes");
    assert_eq!((table.row_count(), table.is_filtered(column)), (3, true));
    // Opened again for the first time in the new table: not taken for the former opening.
    let toggle = TableIntent::Filter(FilterIntent::Toggle { column });
    send_to_table(&mut state, "personnes", toggle);
    assert_ne!(opening(&state), before);
}

/// Scenarios "Filtre préparé gardé" and "Filtre rendu actif".
#[test]
fn choice_of_a_prepared_filter_kept() {
    let dir = directory_edited(|app| declare_prepared_filters(app, ""));
    let mut state = enter(&dir);
    let choose = TableIntent::ChooseFilter(Some(1));
    send_to_table(&mut state, "personnes", choose);
    // The text of the filter chosen, and the number of rows.
    let shown = |state: &AppState| {
        let table = table_view(state, "personnes");
        let filter = &table.prepared_filters()[table.chosen_filter().expect("a filter")];
        (filter.text().to_owned(), table.row_count())
    };
    configure(&mut state, |json| {
        columns(json)[0]["width"] = json!(222);
        label(json, "maries")["texts"][0]["text"] = json!("Mariées et mariés");
    });
    assert_eq!(shown(&state), ("Mariées et mariés".to_owned(), 3));

    configure(&mut state, |json| {
        let table = &mut presentation_of(json, "Personne")["table"];
        table["preparedFilters"][0]["active"] = json!(true);
    });
    assert_eq!(shown(&state), ("Joignables".to_owned(), 6));
}

/// The merge of the columns: one added, one removed, another moved.
#[test]
fn merge_of_the_columns() {
    let file = |columns: &[(&str, f32)], sort: &str| -> SessionFile {
        let columns: Vec<Json> = (columns.iter())
            .map(|(path, width)| json!({ "path": path, "width": width }))
            .collect();
        serde_json::from_value(
            json!({ "formatVersion": "1", "views": [ { "id": "v", "table": {
            "columns": columns, "sort": [ { "path": sort, "order": "asc" } ], "filter": "" } } ] }),
        )
        .expect("session")
    };
    let before = file(&[("a", 10.0), ("b", 20.0), ("c", 30.0)], "a");
    let user = file(&[("c", 31.0), ("a", 11.0), ("b", 20.0)], "b");
    let same = crate::session::merge(user.clone(), &before, &before);
    assert_eq!(same.views, user.views);
    let after = file(&[("b", 25.0), ("a", 10.0), ("d", 40.0)], "a");
    let merged = crate::session::merge(user, &before, &after);
    assert_eq!(
        merged.views,
        file(&[("b", 25.0), ("a", 11.0), ("d", 40.0)], "b").views
    );
}

// --- Views ---

/// Scenario "Onglet gardé": a field added to the first tab, the second one being shown.
#[test]
fn tab_kept() {
    let dir = directory_copy();
    let app = dir.path().join(APP);
    let mut json: Json = serde_json::from_str(&read(&dir, APP)).expect("JSON");
    let field = |path: &str| json!({ "_type_": "Field", "path": path });
    let tab = |path: &str| json!({ "label": "menu-fichier", "elements": [field(path)] });
    json["presentations"]["items"][2]["form"]["elements"] =
        json!([ { "_type_": "Tabs", "tabs": [tab("nom"), tab("notes")] } ]);
    fs::write(&app, json.to_string()).expect("write");
    let mut state = enter(&dir);
    click(&mut state, "personnes", "Dupont");
    let tabs = |json: &mut Json| {
        std::mem::take(&mut json["presentations"]["items"][2]["form"]["elements"])
    };
    let show_second = {
        let shown = form(&state, "proprietes");
        let FormCell::Tabs(cell) = &shown.form().expect("a form").cells[0] else {
            panic!("tabs")
        };
        shown.tab_intent(cell, 1)
    };
    state.dispatch(show_second);
    state.prepare();
    let before = shown_labels(&form(&state, "proprietes"));
    assert_eq!(before[1..], ["Notes"]);
    configure(&mut state, |json| {
        let mut elements = tabs(json);
        let first = &mut elements[0]["tabs"][0]["elements"];
        first
            .as_array_mut()
            .expect("elements")
            .push(field("prenom"));
        json["presentations"]["items"][2]["form"]["elements"] = elements;
    });
    state.prepare();
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(shown_labels(&form(&state, "proprietes")), before);
    // The second tab removed: the first one, with its new field.
    configure(&mut state, |json| {
        let mut elements = tabs(json);
        elements[0]["tabs"].as_array_mut().expect("tabs").pop();
        json["presentations"]["items"][2]["form"]["elements"] = elements;
    });
    state.prepare();
    assert_eq!(
        shown_labels(&form(&state, "proprietes"))[1..],
        ["Nom", "Prénom"]
    );
}

/// Scenario "Objet que la vue ne montre plus".
#[test]
fn object_no_longer_in_the_tree() {
    let (_dir, mut state) = directory();
    click(&mut state, "personnes", "Dupont");
    assert_eq!(selected_in_the_tree(&state), ["Dupont"]);
    configure(&mut state, |json| {
        // A `tree` without children: a leaf. Without `tree`, they would be deduced.
        json["presentations"]["items"][1]["tree"] = json!({});
        // The tree may only cite an action that creates a child it shows.
        let tree = json["window"]["content"]["children"][0]["widget"].as_object_mut();
        tree.expect("tree").remove("contextMenu");
    });
    assert_eq!(reasons(&mut state), [""; 0]);
    assert!(selected_in_the_tree(&state).is_empty());
    let Some(ViewRef::Tree(tree)) = state.view("arbre") else {
        panic!("no tree")
    };
    assert_eq!(tree.row_count(), 2);
}

// --- Sources ---

fn write_others(dir: &TempDir) {
    let others = r#"[ { "nom": "Un", "prenom": "A" }, { "nom": "Deux", "prenom": "B" } ]"#;
    fs::write(dir.path().join("autres.json"), others).expect("write");
}

fn read_others(json: &mut Json) {
    json["sources"][0]["file"] = json!("autres.json");
}

/// Scenario "Fichier d'une source changé".
#[test]
fn file_of_a_source_changed() {
    let (dir, mut state) = directory();
    write_others(&dir);
    configure(&mut state, read_others);
    assert_eq!(table(&state).row_count(), 2);
    assert!(!state.is_modified());
}

/// Scenario "Source retirée puis remise".
#[test]
fn source_removed_then_put_back() {
    let (_dir, mut state) = directory();
    let mut removed = Json::Null;
    configure(&mut state, |json| removed = json["sources"].take());
    // The key alone would not be read.
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(table(&state).row_count(), 0);
    configure(&mut state, |json| json["sources"] = removed);
    assert_eq!(table(&state).row_count(), 10);
    assert!(!state.is_modified());
}

/// Scenario "Identifiant d'une source changé".
#[test]
fn source_renamed() {
    let (_dir, mut state) = directory();
    modify(&mut state);
    configure(&mut state, |json| json["sources"][0]["id"] = json!("gens"));
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
    let app = state.app.as_ref().expect("opened");
    assert_eq!(app.context.sources()[0].id, "gens");
    assert_eq!(app.modified, [true]);
}

/// Scenarios "Source modifiée", "Source enregistrée ensuite" and "Source à enregistrer en
/// anglais" (`ui-texts`).
#[test]
fn modified_source_to_save_first() {
    let (dir, mut state) = directory();
    write_others(&dir);
    modify(&mut state);
    configure(&mut state, read_others);
    assert!(state.preview_stale().is_some());
    assert_eq!(value(&state, "Dupont", "prenom").as_deref(), Some("Anne"));
    state.dispatch(Intent::SetLanguage("en".into()));
    state.dispatch(Intent::ShowPreview);
    let lines = state.dialog().expect("reasons").lines.to_vec();
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("personnes") && lines[0].contains("Save the data"),
        "{lines:?}"
    );
    state.dispatch(Intent::CloseDialog);

    state.dispatch(Intent::Save);
    assert!(state.dialog().is_none());
    assert!(read(&dir, PERSONS).contains("Anne"));
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(table(&state).row_count(), 2);
}

/// A model change, applied but not saved, does not prevent from saving that source: the model
/// first, by the dialog.
#[test]
fn modified_source_saved_with_the_model() {
    let (dir, mut state) = directory();
    write_others(&dir);
    add_attribute(&mut state, Some("surnom"));
    modify(&mut state);
    configure(&mut state, read_others);
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog, Some(DialogKind::SaveModelWithData));
    state.dispatch(Intent::SaveModelAndData);
    assert!(read(&dir, MODEL).contains("surnom"));
    assert!(read(&dir, PERSONS).contains("Anne"));
    assert_eq!(table(&state).row_count(), 2);
}

/// A value left out by a change of the model comes back, even if the configuration changes in between.
#[test]
fn value_left_out_kept_by_another_change() {
    let (_dir, mut state) = directory();
    let size = value(&state, "Dupont", "taille");
    retype(&mut state, "taille", "Boolean");
    assert!(state.preview_lost().is_some());
    configure(&mut state, |json| columns(json)[0]["width"] = json!(150));
    assert!(state.preview_lost().is_some());
    retype(&mut state, "taille", "Float");
    assert_eq!(value(&state, "Dupont", "taille"), size);
    assert!(state.preview_lost().is_none());
}

// --- Files ---

/// Scenario "Retour à la configuration du fichier" (`design-mode`).
#[test]
fn back_to_the_configuration_of_the_file() {
    let (dir, mut state) = directory();
    let app = read(&dir, APP);
    configure(&mut state, |json| columns(json)[0]["width"] = json!(220));
    assert_eq!(first_columns(&state)[0].1, 220.0);
    leave(&mut state);
    assert_eq!(first_columns(&state)[0].1, 140.0);
    assert_eq!(read(&dir, APP), app);
    assert!(state.status_bar().is_none());
}

/// The configuration saved, then changed again and given up: the one saved is followed.
#[test]
fn back_to_the_configuration_saved() {
    let (_dir, mut state) = directory();
    configure(&mut state, |json| columns(json)[0]["width"] = json!(220));
    state.dispatch(in_design(Intent::Save));
    configure(&mut state, |json| columns(json)[0]["width"] = json!(300));
    leave(&mut state);
    assert_eq!(first_columns(&state)[0].1, 220.0);
}

// --- Icons (`configuration-editor`) ---

/// The errors of the configuration edited, by their messages.
fn errors(state: &AppState) -> usize {
    let editor = state
        .design()
        .expect("design")
        .app
        .as_ref()
        .expect("opened");
    let problems = editor.validation.problems().iter();
    problems.filter(|p| p.severity == Severity::Error).count()
}

/// Scenarios "Fichier d'icône absent", "Fichier qui n'est pas un SVG" and "Fichier ajouté
/// ensuite".
#[test]
fn file_of_an_icon_wrong_then_right() {
    let (dir, mut state) = directory();
    let add = |json: &mut Json, file: &str| {
        let icon = json!({ "id": "essai", "file": file });
        json["icons"]["items"]
            .as_array_mut()
            .expect("icons")
            .push(icon);
    };
    configure(&mut state, |json| add(json, "icons/essai.svg"));
    assert_eq!(errors(&state), 1);
    assert!(state.preview_stale().is_some());
    let editor = state
        .design()
        .expect("design")
        .app
        .as_ref()
        .expect("opened");
    let mut problems = editor.validation.problems().iter();
    let problem = problems
        .find(|p| p.severity == Severity::Error)
        .expect("error");
    let store = editor.context.document().store();
    let class = store.model().class(store.class_of(problem.object));
    assert_eq!(
        (class.name(), problem.feature),
        ("Icon", class.feature("file"))
    );
    state.dispatch(in_design(Intent::Save));
    let dialog = state.design().expect("design").dialog;
    assert_eq!(dialog, Some(DialogKind::InvalidConfiguration));
    state.dispatch(in_design(Intent::CloseDialog));

    fs::copy(
        dir.path().join("icons/personne.svg"),
        dir.path().join("icons/essai.svg"),
    )
    .expect("copy");
    configure(&mut state, move_first_column);
    assert_eq!(errors(&state), 0);
    assert_eq!(reasons(&mut state), [""; 0]);

    configure(&mut state, add_wrong);
    assert_eq!(errors(&state), 1);
}

fn add_wrong(json: &mut Json) {
    let icon = json!({ "id": "faux", "file": PERSONS });
    json["icons"]["items"]
        .as_array_mut()
        .expect("icons")
        .push(icon);
}

// --- Sources held back, closing and exit ---

/// With a source to save and the model changed and written, the data are saved all the same,
/// in the form of that model; then the preview follows. The former configuration fits the first
/// change of the model, not the second, a class that it cites.
#[test]
fn modified_source_saved_after_the_model() {
    saved_after_the_model("surnom", |state| add_attribute(state, Some("surnom")));
    saved_after_the_model("Individu", |state| {
        rename(state, "Class", "Personne", "Individu");
    });
}

fn saved_after_the_model(written: &str, change: impl FnOnce(&mut AppState)) {
    let (dir, mut state) = directory();
    write_others(&dir);
    modify(&mut state);
    configure(&mut state, read_others);
    change(&mut state);
    assert!(reasons(&mut state)[0].contains("personnes"));
    state.dispatch(in_design(Intent::Save));
    if state.design().expect("design").dialog == Some(DialogKind::SaveDataWithModel) {
        state.dispatch(in_design(Intent::SaveModelOnly));
    }
    assert!(read(&dir, MODEL).contains(written));
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog, None);
    assert!(read(&dir, PERSONS).contains("Anne"));
    assert_eq!(reasons(&mut state), [""; 0]);
    assert_eq!(table(&state).row_count(), 2);
}

/// Out of the design mode, a source of the configuration given up has changes: the application
/// says to save them, then goes back to the files.
#[test]
fn exit_with_a_modified_source_of_the_configuration_given_up() {
    let (dir, mut state) = directory();
    write_others(&dir);
    configure(&mut state, read_others);
    add_attribute(&mut state, Some("surnom"));
    set_value(&mut state, "Deux", "prenom", "Anne");
    leave(&mut state);
    assert_eq!(table(&state).row_count(), 2);
    let lines = reasons(&mut state);
    assert!(
        lines.len() == 1 && lines[0].contains("personnes"),
        "{lines:?}"
    );
    state.dispatch(Intent::Save);
    assert_eq!(state.dialog, None);
    assert!(read(&dir, "autres.json").contains("Anne"));
    assert_eq!(state.preview_stale(), None);
    assert_eq!(table(&state).row_count(), 10);
    assert!(!has_attribute(&state, "surnom"));
    assert!(state.preview.is_none() && !state.left_behind);
}

/// The same at the closing of the window: the data are written without the model refused.
#[test]
fn closing_with_a_modified_source_of_the_configuration_given_up() {
    let (dir, mut state) = directory();
    write_others(&dir);
    let model = read(&dir, MODEL);
    configure(&mut state, read_others);
    add_attribute(&mut state, Some("surnom"));
    set_value(&mut state, "Deux", "prenom", "Anne");
    state.dispatch(Intent::RequestClose);
    state.dispatch(in_design(Intent::Quit));
    assert_eq!(state.dialog, Some(DialogKind::UnsavedChanges));
    state.dispatch(Intent::SaveAndClose);
    assert!(state.quit_requested());
    assert!(read(&dir, "autres.json").contains("Anne"));
    assert_eq!(read(&dir, MODEL), model);
}

/// The preview held back by the configuration alone: writing the model still asks for the data
/// that follow it.
#[test]
fn model_written_while_the_configuration_is_in_error() {
    let (_dir, mut state) = directory();
    rename(&mut state, "Attribute", "taille", "hauteur");
    if state.preview_stale().is_some() {
        // Cited by a column and a field.
        configure(&mut state, |json| {
            let text = json.to_string().replace("\"taille\"", "\"hauteur\"");
            *json = serde_json::from_str(&text).expect("JSON");
        });
    }
    assert_eq!(reasons(&mut state), [""; 0]);
    configure(&mut state, add_wrong);
    assert!(state.preview_stale().is_some());
    state.dispatch(in_design(Intent::Save));
    let dialog = state.design().expect("design").dialog;
    assert_eq!(dialog, Some(DialogKind::SaveDataWithModel));
}

/// The language chosen comes back with the configuration, and stays in the session state.
#[test]
fn chosen_language_kept() {
    let (_dir, mut state) = directory();
    state.dispatch(Intent::SetLanguage("en".into()));
    let mut before = Json::Null;
    configure(&mut state, |json| {
        before = json.clone();
        without_english(json);
    });
    assert_eq!(state.language(), Some("fr"));
    let session = state.session().expect("session");
    assert_eq!(session.language.as_deref(), Some("en"));
    configure(&mut state, |json| *json = before);
    assert_eq!(state.language(), Some("en"));
}

/// The file that the user opened for a source: kept by the session state and at the exit,
/// whatever the configuration given up says of this source.
#[test]
fn location_of_a_source_kept() {
    for change in [read_others as fn(&mut Json), |json| {
        json["sources"][0]["id"] = json!("gens")
    }] {
        let dir = directory_copy();
        write_others(&dir);
        let opened = dir.path().join("ouvert.json");
        fs::write(&opened, r#"[ { "nom": "Seul", "prenom": "A" } ]"#).expect("write");
        let app = dir.path().join(APP);
        AppState::open_with_session(&app, &[]).save_session();
        let session = dir.path().join("app.session.json");
        let mut json: Json =
            serde_json::from_str(&fs::read_to_string(&session).expect("read")).expect("JSON");
        json["sources"] = json!([{ "id": "personnes", "file": opened }]);
        fs::write(&session, json.to_string()).expect("write");

        let mut state = AppState::open_with_session(&app, &[]);
        state.prepare();
        assert_eq!(table(&state).row_count(), 1);
        state.dispatch(Intent::ToggleDesign);
        configure(&mut state, change);
        assert_eq!(reasons(&mut state), [""; 0]);
        state.save_session();
        let saved: Json =
            serde_json::from_str(&fs::read_to_string(&session).expect("read")).expect("JSON");
        assert_eq!(saved["sources"], json["sources"]);
        leave(&mut state);
        assert_eq!(table(&state).row_count(), 1);
    }
}
