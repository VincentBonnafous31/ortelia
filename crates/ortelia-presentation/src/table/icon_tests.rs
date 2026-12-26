//! Tests of the icons of the cells (specification `table-view`), on the directory: its columns
//! with an icon, and the values hidden.

use serde_json::{Value as Json, json};
use tempfile::TempDir;

use super::tests::{apply, table};
use super::{CELL_ICON_ROOM, CellView, TableView};
use crate::format::Cell;
use crate::object_icon::ObjectIcon;
use crate::test_support::{
    column_of, directory_edited, directory_edited_with, icon_name, numbered_persons, open_dir,
    presentation_of, row_of, set_person,
};
use crate::{AppState, Corner, Intent, TableIntent};
use ortelia_config::Align;
use ortelia_model::value::Value;
use ortelia_service::app::AppContext;

const TABLE: &str = "personnes";

/// The header of the column of the situation.
const SITUATION: &str = "Situation";

/// The icons declared by the applications of these tests, all of them images of the directory.
const ICONS: [&str; 6] = [
    "annuaire", "personne", "mariage", "autre", "autorise", "interdit",
];

/// The directory whose column of each path of `columns` has the keys given.
fn directory_with_columns(columns: &[(&str, Json)]) -> TempDir {
    directory_edited(|app| set_columns(app, columns))
}

fn set_columns(app: &mut Json, columns: &[(&str, Json)]) {
    app["icons"]["items"] = (ICONS.iter())
        .map(|&id| json!({ "id": id, "file": "icons/personne.svg" }))
        .collect();
    let all = presentation_of(app, "Personne")["table"]["columns"]
        .as_array_mut()
        .expect("columns");
    for (path, keys) in columns {
        let column = all.iter_mut().find(|c| c["path"] == *path).expect("column");
        for (key, value) in keys.as_object().expect("keys") {
            column[key] = value.clone();
        }
    }
}

/// A condition comparing `path` to `value`.
fn equal(path: &str, value: &str) -> Json {
    json!({ "_type_": "Compare", "path": path, "op": "EQ", "value": value })
}

/// The keys of a column whose icon is `mariage` for a person married, then `autre` for
/// another situation.
fn situation_icon() -> Json {
    json!({ "icon": { "_type_": "ConditionalIcon", "rules": [
        { "when": equal("situation", "MARIE"), "icon": "mariage" },
        { "when": { "_type_": "IsSet", "path": "situation" }, "icon": "autre" } ] } })
}

/// The cell of the person `name` in the column of header `header`.
fn cell(state: &AppState, name: &str, header: &str) -> CellView {
    let table = crate::test_support::table(state);
    table.cell(row_of(state, TABLE, name), column_of(state, header))
}

/// The identifiers of the icon and of the decorations of `icon`.
fn ids(state: &AppState, icon: Option<ObjectIcon>) -> (Option<String>, Vec<String>) {
    let Some(icon) = icon else {
        return (None, Vec::new());
    };
    let decorations = (icon.decorations.iter())
        .map(|&(icon, _)| state.icons()[icon.0].id.clone())
        .collect();
    (icon.icon.map(|image| icon_name(state, image)), decorations)
}

/// The identifier of the icon of the cell of `name` in the column `header`.
fn icon(state: &AppState, name: &str, header: &str) -> Option<String> {
    ids(state, cell(state, name, header).icon).0
}

/// Scenario « Icône de l'objet ».
#[test]
fn icon_of_the_object() {
    let dir = directory_with_columns(&[("nom", json!({ "icon": { "_type_": "ObjectIcon" } }))]);
    let state = open_dir(&dir);
    let name = cell(&state, "Dupont", "Nom");
    assert_eq!(name.value, Cell::Text("Dupont".into()));
    assert_eq!(name.hidden, None);
    assert_eq!(ids(&state, name.icon).0.as_deref(), Some("personne"));
    let columns = crate::test_support::table(&state).columns();
    for column in columns.iter().skip(1) {
        assert!(!column.has_icon_room());
        assert_eq!(cell(&state, "Dupont", column.header()).icon, None);
    }
}

/// Scenario « Première règle vraie ».
#[test]
fn first_rule_that_holds() {
    let state = open_dir(&directory_with_columns(&[("situation", situation_icon())]));
    let table = crate::test_support::table(&state);
    let situation = column_of(&state, SITUATION);
    let mut seen = Vec::new();
    for row in 0..table.row_count() {
        let cell = table.cell(row, situation);
        let expected = match &cell.value {
            Cell::Text(text) if text == "Marié(e)" => Some("mariage"),
            Cell::Text(_) => Some("autre"),
            _ => None,
        };
        assert_eq!(ids(&state, cell.icon).0.as_deref(), expected);
        seen.push(expected);
    }
    assert_eq!(seen.iter().filter(|e| **e == Some("mariage")).count(), 3);
    assert_eq!(seen.iter().filter(|e| e.is_none()).count(), 1);
}

/// Scenario « Condition sur une autre propriété », the table showing this property or not.
#[test]
fn condition_on_another_property() {
    let decorated = json!({ "icon": { "_type_": "ConditionalIcon", "decorations": [
        { "when": equal("contact_autorise", "false"), "icon": "interdit",
          "corner": "topRight" } ] } });
    for shown in [true, false] {
        let dir = directory_edited(|app| {
            set_columns(app, &[("nom", decorated.clone())]);
            if !shown {
                let table = &mut presentation_of(app, "Personne")["table"];
                let columns = table["columns"].as_array_mut().expect("columns");
                columns.retain(|c| c["path"] != "contact_autorise");
            }
        });
        let state = open_dir(&dir);
        let table = crate::test_support::table(&state);
        let decorated: Vec<String> = (0..table.row_count())
            .filter_map(|row| {
                let cell = table.cell(row, 0);
                let icon = cell.icon?;
                assert_eq!(icon.icon, None);
                assert_eq!(icon.decorations[0].1, Corner::TopRight);
                cell.value.text().map(str::to_owned)
            })
            .collect();
        assert_eq!(decorated, ["Garcia", "Martin", "Richard"]);
    }
}

/// Scenario « Valeur modifiée ».
#[test]
fn icon_follows_the_value() {
    let dir = directory_with_columns(&[("situation", situation_icon())]);
    let mut state = open_dir(&dir);
    let person = (0..10)
        .find_map(|row| {
            let table = crate::test_support::table(&state);
            let name = table.cell(row, 0).value.text()?.to_owned();
            let single = cell(&state, &name, SITUATION).value == Cell::Text("Célibataire".into());
            single.then(|| (name, table.object(row).expect("row")))
        })
        .expect("a single person");
    assert_eq!(icon(&state, &person.0, SITUATION).as_deref(), Some("autre"));

    let context = &mut state.app.as_mut().expect("app").context;
    let model = context.document().model();
    let situation = model.find_enum("SituationFamiliale").expect("the enum");
    let married = model.enum_type(situation).literal("MARIE");
    let married = married.expect("MARIE");
    set_person(context, person.1, "situation", Value::Enum(married));
    state.prepare();
    assert_eq!(
        icon(&state, &person.0, SITUATION).as_deref(),
        Some("mariage")
    );
}

/// Scenario « Classe sans icône ».
#[test]
fn class_without_icon() {
    let dir = directory_edited(|app| {
        set_columns(
            app,
            &[("nom", json!({ "icon": { "_type_": "ObjectIcon" } }))],
        );
        let person = presentation_of(app, "Personne")
            .as_object_mut()
            .expect("object");
        person.remove("icon").expect("an icon");
    });
    let state = open_dir(&dir);
    let name = cell(&state, "Dupont", "Nom");
    assert_eq!((name.icon, name.value), (None, Cell::Text("Dupont".into())));
}

/// The keys of the column `contact_autorise` whose check box is replaced by an icon.
fn contact_icon() -> Json {
    json!({ "hideValue": true, "icon": { "_type_": "ConditionalIcon", "default": "interdit",
        "rules": [ { "when": equal("contact_autorise", "true"), "icon": "autorise" } ] } })
}

/// Scenario « Case à cocher remplacée », in both languages; an absent value has no text.
#[test]
fn check_box_replaced() {
    let dir = directory_with_columns(&[("contact_autorise", contact_icon())]);
    let mut state = open_dir(&dir);
    let headers = |state: &AppState| {
        let columns = crate::test_support::table(state).columns();
        let hidden = columns.iter().find(|c| c.hides_value()).expect("hidden");
        assert_eq!(hidden.align(), Align::Center);
        assert!(!hidden.has_icon_room());
        hidden.header().to_owned()
    };
    let header = headers(&state);
    for (name, expected, text) in [
        ("Dupont", "autorise", Some("vrai")),
        ("Martin", "interdit", Some("faux")),
        ("Moreau", "interdit", None),
    ] {
        let cell = cell(&state, name, &header);
        assert_eq!(cell.value, Cell::Empty);
        assert_eq!(cell.hidden.as_deref(), text, "{name}");
        assert_eq!(ids(&state, cell.icon).0.as_deref(), Some(expected));
    }
    state.dispatch(Intent::SetLanguage("en".into()));
    state.prepare();
    let header = headers(&state);
    assert_eq!(
        cell(&state, "Dupont", &header).hidden.as_deref(),
        Some("true")
    );
}

/// Scenarios « Tri d'une valeur masquée » and « Filtre d'une valeur masquée ».
#[test]
fn sort_and_filter_of_a_hidden_value() {
    let mut hidden = situation_icon();
    hidden["hideValue"] = json!(true);
    let names = |state: &AppState| -> Vec<String> {
        let table = crate::test_support::table(state);
        (0..table.row_count())
            .filter_map(|row| table.cell(row, 0).value.text().map(str::to_owned))
            .collect()
    };
    let sorted_and_filtered = |keys: Json| {
        let mut state = open_dir(&directory_with_columns(&[("situation", keys)]));
        let column = column_of(&state, SITUATION);
        state.dispatch(Intent::table(
            TABLE,
            TableIntent::SortBy { column, add: false },
        ));
        state.prepare();
        let sorted = names(&state);
        state.dispatch(Intent::table(TABLE, TableIntent::SetFilter("pacsé".into())));
        state.prepare();
        (sorted, names(&state))
    };
    let shown = sorted_and_filtered(situation_icon());
    assert_eq!(sorted_and_filtered(hidden), shown);
    assert_eq!((shown.0.len(), shown.1.len()), (10, 1));
}

/// Scenario « Largeur par défaut avec une icône »: the room of the icon, but for a width declared
/// and for a value hidden.
#[test]
fn default_width_with_an_icon() {
    let width = |keys: Json| {
        let dir = directory_edited(|app| {
            set_columns(app, &[("situation", keys)]);
        });
        let state = open_dir(&dir);
        crate::test_support::table(&state).columns()[column_of(&state, SITUATION)].width()
    };
    let with = |key: &str, value: Json| {
        let mut keys = situation_icon();
        keys[key] = value;
        keys
    };
    let plain = width(json!({ "width": null }));
    assert_eq!(width(with("width", Json::Null)), plain + CELL_ICON_ROOM);
    assert_eq!(width(with("width", json!(120))), 120.0);
    let mut hidden = with("width", Json::Null);
    hidden["hideValue"] = json!(true);
    assert_eq!(width(hidden), plain);
}

/// The directory of `count` persons, whose column `nom` has the icon `icon`.
fn numbered(icon: Json, persons: &str) -> (TempDir, AppContext) {
    let dir = directory_edited_with(
        |app| set_columns(app, &[("nom", json!({ "icon": icon }))]),
        persons,
    );
    let context = AppContext::open(&dir.path().join("app.json")).expect("open");
    (dir, context)
}

/// Scenario « Défilement d'une grande table »: the preparation of the table evaluates nothing.
#[test]
fn conditions_of_the_visible_rows_only() {
    let icon = json!({ "_type_": "ConditionalIcon", "rules": [
        { "when": equal("nombre_enfants", "0"), "icon": "mariage" },
        { "when": equal("nombre_enfants", "1"), "icon": "autre" } ] });
    let (_dir, context) = numbered(icon, &numbered_persons(50_000));
    let table = table(&context);
    let read = table.read(context.document());
    let with_icon = |rows: std::ops::RangeInclusive<usize>| {
        rows.filter(|&row| read.cell(row, 0).icon.is_some()).count()
    };
    assert!((15..=25).contains(&with_icon(120..=160)));
    assert_eq!(table.formatted_cells.get(), 41);
    assert_eq!(table.icon_computations, 0);
}

/// Scenario « Nom en double »: the neighbours are counted once per revision.
#[test]
fn duplicates_counted_once() {
    let icon = json!({ "_type_": "ConditionalIcon", "rules": [
        { "when": { "_type_": "Not", "condition": { "_type_": "Unique", "path": "nom" } },
          "icon": "autre" } ] });
    let persons = numbered_persons(50_000).replace("\"Nom 7\"", "\"Nom 42\"");
    let (_dir, mut context) = numbered(icon, &persons);
    let mut table = table(&context);
    let duplicates = |table: &TableView, context: &AppContext| -> Vec<String> {
        let read = table.read(context.document());
        (0..read.row_count())
            .filter_map(|row| {
                let cell = read.cell(row, 0);
                cell.icon?;
                cell.value.text().map(str::to_owned)
            })
            .collect()
    };
    assert_eq!(duplicates(&table, &context), ["Nom 42", "Nom 42"]);
    for text in ["", "nom 4", ""] {
        apply(&mut table, &context, TableIntent::SetFilter(text.into()));
    }
    assert_eq!(duplicates(&table, &context), ["Nom 42", "Nom 42"]);
    assert_eq!(table.icon_computations, 1);

    // Another name, another revision.
    let obj = table.base[7];
    set_person(&mut context, obj, "nom", Value::Str("Nom 7"));
    table.prepare(context.document());
    assert!(duplicates(&table, &context).is_empty());
    assert_eq!(table.icon_computations, 2);
}

/// The table of the problems shows its columns without icon.
#[test]
fn table_of_the_problems() {
    let state = crate::problems::tests::editor_with_an_invalid_name();
    let Some(crate::ViewRef::Table(table)) = state.view("problemes") else {
        panic!("no table of the problems")
    };
    assert!(table.row_count() > 0);
    for column in 0..table.columns().len() {
        assert!(!table.columns()[column].has_icon_room());
        assert_eq!(table.cell(0, column).icon, None);
    }
}
