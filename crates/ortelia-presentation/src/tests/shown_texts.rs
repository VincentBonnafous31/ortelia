//! The texts shown by the two applications of the repository, in each of their languages,
//! compared with a record kept beside the tests (`shown_texts/<name>.txt`): a change of the
//! format of `app.json` must not change them. A change wanted: run the test with
//! `UPDATE_SHOWN_TEXTS=1`, and read the difference before keeping it.

use std::fmt::Write as _;
use std::path::Path;

use ortelia_service::app::{AppContext, DesignFile, SourceLocation};
use ortelia_service::test_apps::{copy_design, copy_directory};

use crate::form::{FormGrid, FormLayout, FormRef};
use crate::test_support::{folder, layout, outline, test_data};
use crate::*;

/// A model whose constraints and conditions show the labels of the conditions, with the mistakes
/// that the constraints of the metamodel report.
const MODEL: &str = r#"{
  "formatVersion": "0.13",
  "packages": [ { "name": "p",
    "dataTypes": [ { "name": "Code", "baseType": "Int", "maxLength": 3 } ],
    "enums": [ { "name": "Etat", "literals": [ { "name": "OUVERT" }, { "name": "CLOS" } ] } ],
    "classes": [ { "name": "Article",
      "attributes": [
        { "name": "code", "type": "String", "identifier": true },
        { "name": "etat", "type": "Etat", "lowerBound": 2, "upperBound": 1 } ],
      "references": [ { "name": "suivants", "type": "Article", "upperBound": -1 } ],
      "constraints": [
        { "name": "une", "condition": { "_type_": "And", "conditions": [
          { "_type_": "Compare", "path": "code", "op": "STARTS_WITH", "value": "A" },
          { "_type_": "In", "path": "etat", "values": [ { "value": "CLOS" } ] },
          { "_type_": "Not", "condition": { "_type_": "IsSet", "path": "code" } },
          { "_type_": "Or", "conditions": [
            { "_type_": "InstanceOf", "class": "Article" },
            { "_type_": "Unique", "path": "code", "among": [ { "reference": "suivants" } ] } ] },
          { "_type_": "CompareAttributes", "path": "code", "op": "NE", "other": "code" } ] } } ] } ] } ]
}"#;

fn write_form(form: &FormRef<'_>, grid: &FormGrid, layout: &FormLayout, out: &mut String) {
    for (index, cell) in grid.cells.iter().enumerate() {
        if layout.placement(index).is_none() {
            continue;
        }
        match cell {
            FormCell::Label(_) | FormCell::UnitLabel(..) => {
                let text = form.label_text(cell).expect("a label");
                writeln!(out, "      label {text}")
            }
            FormCell::Text(text) => writeln!(out, "      text {text}"),
            FormCell::Separator => writeln!(out, "      separator"),
            FormCell::Widget(field) => {
                let field = form.shown_field(field);
                writeln!(out, "      {:?} {:?}", form.value(field), field.choices())
            }
            FormCell::Link(link) => writeln!(out, "      link {}", form.link_text(link)),
            FormCell::Group { title, grid } => {
                writeln!(out, "      group {title:?}").expect("write");
                write_form(form, grid, layout.group(index).expect("group"), out);
                Ok(())
            }
            FormCell::Tabs(tabs) => {
                let layouts = layout.tabs(index).expect("tabs");
                for (rank, tab) in tabs.tabs.iter().enumerate() {
                    writeln!(out, "      tab {}", tab.title).expect("write");
                    if rank == layouts.current() {
                        write_form(form, &tab.grid, layouts.current_layout(), out);
                    }
                }
                Ok(())
            }
            FormCell::Content(content) => {
                if let Some(label) = content.label() {
                    writeln!(out, "      label {label}").expect("write");
                }
                let names = form.content_classes(content.reference());
                let names: Vec<&str> = names.iter().map(|(_, name)| name.as_str()).collect();
                writeln!(out, "      content {names:?}").expect("write");
                let columns = form.content_columns(content);
                for line in form.content_lines(content).iter() {
                    let ContentLine::Row(row) = line else {
                        continue;
                    };
                    let mut write_field = |inner: FormRef<'_>, label: &str, cell: &FormCell| {
                        match cell {
                            FormCell::Widget(field) => {
                                let field = inner.shown_field(field);
                                let value = inner.value(field);
                                writeln!(out, "        {label}: {value:?} {:?}", field.choices())
                            }
                            FormCell::Link(link) => {
                                writeln!(out, "        {label}: {}", inner.link_text(link))
                            }
                            _ => Ok(()),
                        }
                        .expect("write");
                    };
                    for column in columns.unwrap_or(&[]) {
                        if let Some(shown) = form.table_cell(content, row, column) {
                            write_field(shown.form, &column.label, shown.cell);
                        }
                    }
                    if columns.is_none() {
                        let fields = &form.row_form(row.class).expect("row form").fields;
                        for &index in &row.fields {
                            let field = &fields[index];
                            write_field(form.row(content, row), &field.label, &field.cell);
                        }
                    }
                    writeln!(out, "        literals {:?}", row.literals).expect("write");
                }
                Ok(())
            }
        }
        .expect("write");
    }
}

/// Every text of the window of `state`, its trees unfolded, its forms for each object of them.
fn shown_texts(state: &mut AppState, out: &mut String) {
    state.prepare();
    assert_eq!(state.status_bar(), None, "no warning of the configuration");
    writeln!(out, "title {}", state.window().title).expect("write");
    let menus = outline(&state.menu_bar().expect("menu bar"));
    writeln!(out, "menu {menus:?}").expect("write");
    let views: Vec<String> = (layout(state).views().iter())
        .map(|view| view.id().to_owned())
        .collect();
    let mut trees = Vec::new();
    for id in &views {
        writeln!(out, "view {id}").expect("write");
        writeln!(out, "  toolbar {:?}", outline(&state.toolbar(id))).expect("write");
        match state.view(id) {
            Some(ViewRef::Table(table)) => {
                for column in table.columns() {
                    writeln!(out, "  column {}", column.header()).expect("write");
                }
                for row in 0..table.row_count() {
                    let cells: Vec<_> = (0..table.columns().len())
                        .map(|column| table.cell(row, column).value)
                        .collect();
                    writeln!(out, "  {cells:?}").expect("write");
                }
            }
            Some(ViewRef::Tree(_)) => trees.push(id.clone()),
            _ => {}
        }
    }
    for id in &trees {
        let mut row = 0;
        loop {
            let Some(ViewRef::Tree(tree)) = state.view(id) else {
                panic!("a tree")
            };
            if row == tree.row_count() {
                break;
            }
            if tree.expandable(row) && !tree.expanded(row) {
                state.dispatch(Intent::tree(id, TreeIntent::Toggle { row }));
                state.prepare();
            }
            let click = TreeIntent::ClickRow {
                row,
                toggle: false,
                range: false,
            };
            state.dispatch(Intent::tree(id, click));
            state.prepare();
            let Some(ViewRef::Tree(tree)) = state.view(id) else {
                panic!("a tree")
            };
            writeln!(out, "  row {} {}", tree.depth(row), tree.label(row)).expect("write");
            let menu = outline(&state.context_menu(id, Some(row)));
            writeln!(out, "    menu {menu:?}").expect("write");
            for view in &views {
                if let Some(ViewRef::Form(form)) = state.view(view)
                    && let (Some(grid), Some(layout)) = (form.form(), form.layout())
                {
                    let banner = form.banner().expect("banner").label;
                    writeln!(out, "    banner {banner:?}").expect("write");
                    write_form(&form, grid, layout, out);
                }
            }
            row += 1;
        }
    }
}

/// Compares the texts of `open`, in French then in English, with the record `name`.
fn check(name: &str, open: impl Fn() -> AppState) {
    let mut found = String::new();
    for lang in ["fr", "en"] {
        let mut state = open();
        state.dispatch(Intent::SetLanguage(lang.to_owned()));
        writeln!(found, "== {lang}").expect("write");
        shown_texts(&mut state, &mut found);
    }
    assert!(!found.contains('#'), "a label is missing:\n{found}");
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("src/tests/shown_texts/{name}.txt"));
    if std::env::var_os("UPDATE_SHOWN_TEXTS").is_some() {
        std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        std::fs::write(&path, &found).expect("write");
    }
    // A checkout under Windows may have changed the ends of the lines.
    let expected = std::fs::read_to_string(&path).expect("record");
    let expected = expected.replace("\r\n", "\n");
    for (line, (found, expected)) in found.lines().zip(expected.lines()).enumerate() {
        assert_eq!(found, expected, "{name}.txt, line {}", line + 1);
    }
    assert_eq!(found.len(), expected.len(), "{name}.txt");
}

#[test]
fn texts_of_the_directory() {
    check("annuaire", || {
        AppState::open(&test_data().join("annuaire/app.json"))
    });
}

/// The configuration edited with `MODEL`: an object of most kinds.
const CONFIGURATION: &str = r#"{ "formatVersion": "0.70", "id": "essai", "name": "Essai", "presentations": {}, "icons": {}, "styles": {},
    "labels": { "languages": [ { "code": "fr" } ], "items": [
        { "_type_": "TextLabel", "key": "titre", "texts": [ { "lang": "fr", "text": "Essai" } ] } ] },
    "model": { "file": "essai.model.json" },
    "channels": [ { "id": "objet" } ],
    "actions": { "items": [ { "_type_": "SaveAll", "id": "enregistrer", "shortcut": "Ctrl+S" } ] },
    "window": { "title": "titre", "content": { "_type_": "View", "id": "vide",
        "widget": { "_type_": "Empty" } } } }"#;

#[test]
fn texts_of_the_design_application() {
    let dir = folder(&[
        ("essai.model.json", MODEL),
        ("essai.app.json", CONFIGURATION),
    ]);
    check("design", || {
        AppState::open_design_in(
            DesignFile::Existing(dir.path().join("essai.model.json")),
            Some(DesignFile::Existing(dir.path().join("essai.app.json"))),
            None,
            &[],
            crate::texts::TextLanguage::of(""),
        )
    });
}

/// Rewrites the `app.json` `app`, beside its model `model`, as the window of design writes it.
fn rewrite(app: &Path, model: &str) {
    let context = AppContext::open_design(&app.with_file_name(model), Some(app))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut sources = context.sources().iter();
    let index = sources.position(|source| source.id == "application");
    let index = index.expect("the configuration edited");
    context.write_source(index, app).expect("write");
}

/// Scenario "Application réécrite ouverte" (`configuration-model`): the directory opened from
/// its `app.json` read as data then written shows the same texts, in each language.
#[test]
fn texts_of_the_directory_rewritten() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let app = copy_directory(dir.path());
    rewrite(&app, "annuaire.model.json");
    check("annuaire", || AppState::open(&app));
}

/// The same for the application of design, opened from the disk on the model of its record.
#[test]
fn texts_of_the_design_application_rewritten() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let app = copy_design(dir.path());
    rewrite(&app, "editor.model.json");
    let model = dir.path().join("essai.model.json");
    std::fs::write(&model, MODEL).expect("write");
    let configuration = dir.path().join("essai.app.json");
    std::fs::write(&configuration, CONFIGURATION).expect("write");
    check("design", || {
        let location = |source: &str, file: &Path| SourceLocation {
            source: source.to_owned(),
            file: file.to_owned(),
        };
        let locations = [
            location("modele", &model),
            location("application", &configuration),
        ];
        let context = AppContext::open_with(&app, &locations).unwrap_or_else(|e| panic!("{e}"));
        let initial = language::initial(&context.app().languages, None, &[]);
        AppState::opened(context, initial).into_design()
    });
}
