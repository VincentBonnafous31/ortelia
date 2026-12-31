//! Tests of the export of a table (specification `table-export`): what the file holds, when the
//! action applies, the file asked, the failures.

use std::fs;
use std::path::Path;

use ortelia_model::value::Value;
use serde_json::{Value as Json, json};
use tempfile::TempDir;

use crate::sources::tests::answer;
use crate::table::gathered_tests;
use crate::test_support::{
    click, directory_edited, entry, open_dir, person, presentation_of, send_to_table, set_person,
    table_view, widget_of,
};
use crate::{AppState, FileMode, Intent, MenuNode, TableIntent};

const TABLE: &str = "personnes";

/// Adds to `app` the export `action`, of identifier `exporter`, in the toolbar of `view`.
fn add_export(app: &mut Json, view: &str, action: &Json) {
    let mut action = action.clone();
    action["id"] = json!("exporter");
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(action);
    let toolbar = widget_of(app, view)["toolbar"].as_array_mut();
    let item = json!({ "_type_": "Item", "action": "exporter" });
    toolbar.expect("a toolbar").push(item);
}

/// The directory with the export `action`, changed by `edit`.
fn directory_with(action: Json, edit: impl FnOnce(&mut Json)) -> (TempDir, AppState) {
    let dir = directory_edited(|app| {
        add_export(app, TABLE, &action);
        edit(app);
    });
    let state = open_dir(&dir);
    assert!(state.app.is_some(), "{:?}", state.open_errors());
    (dir, state)
}

fn directory(action: Json) -> (TempDir, AppState) {
    directory_with(action, |_| ())
}

fn csv() -> Json {
    json!({ "_type_": "ExportCsv" })
}

/// Asks the export of `view`.
fn ask(state: &mut AppState, view: &str) {
    state.dispatch(Intent::action(view, "exporter"));
    state.prepare();
}

/// Exports `view` into the file `name` of `dir`, and reads it.
fn exported(state: &mut AppState, dir: &TempDir, view: &str, name: &str) -> String {
    ask(state, view);
    let file = dir.path().join(name);
    answer(state, Some(&file));
    assert!(state.dialog().is_none(), "{:?}", state.dialog());
    fs::read_to_string(file).expect("the export")
}

/// The lines of the CSV of the persons, without the mark at its beginning.
fn csv_lines(state: &mut AppState, dir: &TempDir) -> Vec<String> {
    let text = exported(state, dir, TABLE, "export.csv");
    let text = text.strip_prefix('\u{feff}').expect("the mark");
    text.split_terminator("\r\n").map(str::to_owned).collect()
}

/// The line of the person `name` in `lines`.
fn line<'a>(lines: &'a [String], name: &str) -> &'a str {
    let found = lines.iter().find(|line| line.starts_with(name));
    found.unwrap_or_else(|| panic!("no {name}: {lines:?}"))
}

fn in_english(state: &mut AppState) {
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
}

/// Scenarios "Séparateur de la langue" and "Valeurs en français".
#[test]
fn csv_in_the_language() {
    let (dir, mut state) = directory(csv());
    let lines = csv_lines(&mut state, &dir);
    assert_eq!(lines.len(), 11);
    assert_eq!(
        lines[0],
        "Nom;Prénom;Né le;Enfants;Taille (m);Contact;Situation;Inscription"
    );
    assert_eq!(
        line(&lines, "Martin"),
        "Martin;Lucas;1992-07-24;0;1,82;faux;Célibataire;2024-02-03 14:05:00"
    );
    in_english(&mut state);
    let lines = csv_lines(&mut state, &dir);
    assert_eq!(
        line(&lines, "Petit"),
        "Petit,Hugo,2001-01-30,0,1.75,true,Single,2024-03-11 17:20:00"
    );
}

/// Scenarios "Séparateur déclaré", "Nombres au point" and "Virgule partout".
#[test]
fn separators_declared() {
    let person = |options: Json, english: bool| {
        let mut action = csv();
        for (key, value) in options.as_object().expect("options") {
            action[key] = value.clone();
        }
        let (dir, mut state) = directory(action);
        if english {
            in_english(&mut state);
        }
        line(&csv_lines(&mut state, &dir), "Martin").to_owned()
    };
    let tab = json!({ "separator": "tab" });
    assert!(person(tab.clone(), false).starts_with("Martin\tLucas\t1992-07-24\t0\t1,82\t"));
    assert!(person(tab, true).starts_with("Martin\tLucas\t1992-07-24\t0\t1.82\t"));
    let point = json!({ "decimalSeparator": "point" });
    assert!(person(point, false).starts_with("Martin;Lucas;1992-07-24;0;1.82;"));
    let commas = json!({ "separator": "comma", "decimalSeparator": "comma" });
    assert!(person(commas, false).starts_with("Martin,Lucas,1992-07-24,0,\"1,82\","));
}

/// Scenarios "Table filtrée et triée" and "Colonnes de l'utilisateur"; the document is not
/// changed (scenario "Document inchangé").
#[test]
fn rows_and_columns_shown() {
    let (dir, mut state) = directory_with(csv(), |app| {
        let table = &mut presentation_of(app, "Personne")["table"];
        table["columnChoice"] = json!(true);
    });
    click(&mut state, TABLE, "Martin");
    for intent in [
        TableIntent::SetFilter("mar".into()),
        TableIntent::SortBy {
            column: 1,
            add: false,
        },
        TableIntent::MoveColumn { from: 2, to: 0 },
        TableIntent::ShowColumn {
            choice: 1,
            shown: false,
        },
    ] {
        send_to_table(&mut state, TABLE, intent);
    }
    let table = table_view(&state, TABLE);
    let shown: Vec<String> = (0..table.row_count())
        .map(|row| {
            table
                .cell(row, 1)
                .value
                .text()
                .expect("a first name")
                .to_owned()
        })
        .collect();
    assert_eq!(shown, ["Marie", "Julien", "Chloé"]);
    let lines = csv_lines(&mut state, &dir);
    assert!(lines[0].starts_with("Né le;Prénom;"), "{}", lines[0]);
    let names: Vec<&str> = (lines[1..].iter())
        .map(|line| line.split(';').nth(1).expect("a first name"))
        .collect();
    assert_eq!(names, shown);
    assert!(!state.is_modified());
}

/// Scenario "Table cachée entre-temps": its document changed too.
#[test]
fn table_hidden_before_the_answer() {
    let (dir, mut state) = directory_with(csv(), |app| {
        let place = &mut app["window"]["content"]["children"][1];
        let views = place["children"].take();
        *place = json!({ "_type_": "TabStack", "id": "fiches", "children": views });
    });
    let petit = person(&state, "Petit");
    send_to_table(&mut state, TABLE, TableIntent::SetFilter("martin".into()));
    ask(&mut state, TABLE);
    state.dispatch(Intent::ShowTab {
        stack: "fiches".into(),
        tab: "proprietes".into(),
    });
    state.prepare();
    let context = &mut state.app.as_mut().expect("opened").context;
    set_person(context, petit, "nom", Value::Str("Martinez"));
    let file = dir.path().join("export.csv");
    answer(&mut state, Some(&file));
    let text = fs::read_to_string(file).expect("the export");
    let names: Vec<&str> = (text.lines().skip(1))
        .map(|line| line.split(';').next().expect("a name"))
        .collect();
    assert_eq!(names, ["Martin", "Martinez"]);
}

/// Scenario "Personne en JSON"; a text keeps its lines, and an absent value has no key.
#[test]
fn persons_in_json() {
    let (dir, mut state) = directory_with(json!({ "_type_": "ExportJson" }), |app| {
        presentation_of(app, "Personne")["table"] = json!({ "columns": [
            { "path": "nom" }, { "path": "taille" }, { "path": "situation" }, { "path": "notes" } ] });
    });
    let text = exported(&mut state, &dir, TABLE, "export.json");
    let persons: Json = serde_json::from_str(&text).expect("JSON");
    let persons = persons.as_array().expect("a list");
    assert_eq!(persons.len(), 10);
    let martin = persons.iter().find(|person| person["nom"] == "Martin");
    assert_eq!(
        martin,
        Some(&json!({ "nom": "Martin", "taille": 1.82, "situation": "CELIBATAIRE" }))
    );
}

/// Scenarios "Colonnes d'un conteneur" and "Interventions en XML".
#[test]
fn works_of_the_stations() {
    const WORKS: &str = "travaux";
    let opened = |kind: &str| {
        let action = json!({ "_type_": kind });
        gathered_tests::open(|app| add_export(app, WORKS, &action))
    };
    let (dir, mut state) = opened("ExportJson");
    let text = exported(&mut state, &dir, WORKS, "export.json");
    let works: Json = serde_json::from_str(&text).expect("JSON");
    assert_eq!(
        works[1],
        json!({ "_type_": "Visite", "nom": "m2", "Station": "Mende (730)", "Lieu.nom": "Mende",
                "Station.altitude": 730, "cout": 10 })
    );
    let (dir, mut state) = opened("ExportXml");
    let text = exported(&mut state, &dir, WORKS, "export.xml");
    assert!(
        text.contains(
            "<travaux>\n  <Panne>\n    <nom>m1</nom>\n    <Station>Mende (730)</Station>\n    \
             <Lieu.nom>Mende</Lieu.nom>\n    <Station.altitude>730</Station.altitude>\n    \
             <cout>40</cout>\n  </Panne>\n  <Visite>"
        ),
        "{text}"
    );
}

/// `true` if the entry `label` of the toolbar of the persons can be chosen.
fn is_enabled(state: &AppState, label: &str) -> bool {
    match entry(&state.toolbar(TABLE), label) {
        Some(MenuNode::Item { enabled, .. }) => *enabled,
        other => panic!("{other:?}"),
    }
}

/// Scenario "Aucune ligne montrée", with the text of Ortelia; data that are read only are exported.
#[test]
fn export_applies_to_rows() {
    let (_dir, mut state) = directory_with(csv(), |app| {
        app["sources"][0]["readOnly"] = json!(true);
    });
    assert!(is_enabled(&state, "Exporter en CSV…"));
    send_to_table(&mut state, TABLE, TableIntent::SetFilter("zzz".into()));
    assert!(!is_enabled(&state, "Exporter en CSV…"));
    ask(&mut state, TABLE);
    assert!(state.file_request().is_none());
    send_to_table(&mut state, TABLE, TableIntent::SetFilter(String::new()));
    in_english(&mut state);
    assert!(is_enabled(&state, "Export to CSV…"));
}

/// The file asked: named after the view, from the folder of the last export.
#[test]
fn file_asked() {
    let (dir, mut state) = directory(json!({ "_type_": "ExportXml" }));
    let request = |state: &mut AppState| {
        ask(state, TABLE);
        state.file_request().expect("a request").clone()
    };
    let first = request(&mut state);
    assert_eq!(first.mode, FileMode::Save);
    assert_eq!(first.file_name.as_deref(), Some("personnes.xml"));
    let filter = first.filter.expect("a filter");
    assert_eq!((&*filter.name, &*filter.extension), ("Fichiers XML", "xml"));
    assert_eq!(first.folder, dir.path());
    let folder = dir.path().join("icons");
    answer(&mut state, Some(&folder.join("a.xml")));
    assert_eq!(request(&mut state).folder, folder);
    // Cancelled: nothing more.
    answer(&mut state, None);
    assert!(state.file_request().is_none() && state.dialog().is_none());
}

/// Scenarios "Fichier d'une source" and "Dossier absent".
#[test]
fn failures() {
    let (dir, mut state) = directory(json!({ "_type_": "ExportJson" }));
    let persons = dir.path().join("personnes.json");
    let before = fs::read(&persons).expect("read");
    let failure = |state: &mut AppState, file: &Path| {
        ask(state, TABLE);
        answer(state, Some(file));
        let dialog = state.dialog().expect("a dialog");
        assert_eq!(dialog.title, "Enregistrement impossible");
        let lines = dialog.lines.join("\n");
        assert!(lines.contains(&file.display().to_string()), "{lines}");
        state.dispatch(Intent::CloseDialog);
        state.prepare();
        lines
    };
    let lines = failure(&mut state, &persons);
    assert!(lines.contains("appartient à l'application"), "{lines}");
    assert_eq!(fs::read(&persons).expect("read"), before);
    let absent = dir.path().join("absent").join("a.json");
    failure(&mut state, &absent);
    assert!(!absent.exists());
}
