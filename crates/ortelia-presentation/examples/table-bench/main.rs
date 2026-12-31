//! Measure of the table view on a directory application, for the thresholds of the specification
//! (sort and filter under 200 ms, preparation of the filter under a second), of the filter of a
//! column whose values are all different (the values listed, then half of them left out, then one
//! kept again: under 200 ms each), of the unfolding of the
//! directory then of the whole tree (under 200 ms), of the validation of the document (under 200
//! ms), of the writing of its first source (aim: under a second for 100 000 persons), of the
//! rebuild of the document of the problems after the name of each person was emptied (under 200 ms
//! for 100 000 problems), of the icons of a column whose condition compares each person to its
//! neighbours (under 200 ms per revision), of the styles of its rows by the same condition, then of
//! those of a page of rows by a condition on each person alone, of a change of the document while a
//! tab hides the table, sorted and filtered, of the styles by `Unique` of a page of rows of a form
//! that shows the persons in a table, for the first image after a change then for the next one, of
//! the export of the table in each format, and of the rebuild of the application after a change of its model in design mode (under 500 ms).
//!
//! ```text
//! cargo xtask gen-data --model annuaire --count 100000 --out ~/annuaire-100k
//! cargo run --release -p ortelia-presentation --example table-bench -- ~/annuaire-100k
//! ```
//!
//! Each step goes through the presentation as the interface does: an intent, then the
//! `prepare` of the next frame, which is what is timed. Always in release: a debug build is
//! ten times slower.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use ortelia_model::document::Document;
use ortelia_model::metamodel::ClassId;
use ortelia_model::store::ObjectId;
use ortelia_model::validation::validate;
use ortelia_presentation::{
    AppState, FilterIntent, FormCell, FormIntent, Intent, MainContent, TableIntent, TreeIntent,
    ViewButton, ViewConfigIntent, ViewRef,
};
use ortelia_service::app::AppContext;

/// A step of the measure: its name, its time, and the rows shown after it (none before the
/// first `prepare`).
struct Step {
    name: &'static str,
    time: Duration,
    rows: Option<usize>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder] = args.as_slice() else {
        eprintln!("usage: table-bench <folder of an application, or its app.json>");
        return ExitCode::from(2);
    };
    let path = app_file(Path::new(folder));
    match measure(&path) {
        Ok(steps) => {
            print!("{}", report(&steps));
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in errors {
                eprintln!("table-bench: {error}");
            }
            ExitCode::FAILURE
        }
    }
}

/// The `app.json` of a folder, or the file given.
fn app_file(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join("app.json")
    } else {
        path.to_owned()
    }
}

/// Opens the application, then times the steps; the errors of the opening otherwise.
fn measure(path: &Path) -> Result<Vec<Step>, Vec<String>> {
    let mut steps = Vec::new();

    let start = Instant::now();
    let mut state = AppState::open(path);
    let opening = start.elapsed();
    if !state.open_errors().is_empty() {
        return Err(state.open_errors());
    }
    // The table measured, and to which the intents go: the first of the window.
    let view = first_view(&state, |view| matches!(view, ViewRef::Table(_)))
        .ok_or_else(|| vec!["the window has no table".to_owned()])?;
    steps.push(Step {
        name: "opening (reading of the files included)",
        time: opening,
        rows: None,
    });

    // The sort of `app.json` (`nom` then `prenom`), with the folding of their texts.
    steps.push(timed(
        &mut state,
        &view,
        "initial sort (nom, prenom; keys folded)",
        None,
    ));
    // A click on `nom`: sorted on it alone, descending (it was ascending), keys kept.
    let click = Intent::table(
        &view,
        TableIntent::SortBy {
            column: 0,
            add: false,
        },
    );
    steps.push(timed(&mut state, &view, "sort by nom", Some(click)));
    // The first character typed builds the text of each row, then filters.
    let first = Intent::table(&view, TableIntent::SetFilter("d".into()));
    steps.push(timed(
        &mut state,
        &view,
        "preparation of the filter (\"d\")",
        Some(first),
    ));
    let dup = Intent::table(&view, TableIntent::SetFilter("dup".into()));
    steps.push(timed(&mut state, &view, "filter \"dup\"", Some(dup)));
    steps.extend(timed_unfolding(&mut state));
    steps.extend(timed_unfolding_all(&mut state));
    steps.extend(timed_tree_filters(path));
    // The application opened again by the service, which gives its document; that opening is
    // not timed.
    let context = AppContext::open(path).map_err(|error| vec![error.to_string()])?;
    steps.push(timed_validation(&context));
    steps.push(timed_writing(&context)?);
    steps.push(timed_problems(path)?);
    steps.push(timed_icons(path, &view)?);
    steps.extend(timed_styles(path, &view)?);
    steps.push(timed_hidden(path, &view)?);
    steps.extend(timed_exports(path, &view)?);
    steps.extend(timed_form_styles(path)?);
    steps.extend(timed_column_filter(path, &view)?);
    steps.push(timed_prepared_filter(path, &view)?);
    steps.push(timed_preview(path, &view)?);
    steps.push(timed_configuration(path, &view)?);
    Ok(steps)
}

/// Dispatches `intent`, then times the `prepare` that follows; counts the rows of the table
/// view `view`.
fn timed(state: &mut AppState, view: &str, name: &'static str, intent: Option<Intent>) -> Step {
    if let Some(intent) = intent {
        state.dispatch(intent);
    }
    let start = Instant::now();
    state.prepare();
    let time = start.elapsed();
    Step {
        name,
        time,
        rows: Some(rows(state, view)),
    }
}

/// Times the unfolding of the second row of the first tree view of the window (in the directory,
/// the directory itself), folded first: the intent, which computes the rows again, and the
/// `prepare` that follows. `None` without tree view, or if the row cannot be unfolded.
fn timed_unfolding(state: &mut AppState) -> Option<Step> {
    let view = first_view(state, |view| matches!(view, ViewRef::Tree(_)))?;
    let toggle = || Intent::tree(&view, TreeIntent::Toggle { row: 1 });
    let unfolded = |state: &AppState| matches!(state.view(&view), Some(ViewRef::Tree(tree)) if tree.expanded(1));
    if !unfolded(state) {
        return None;
    }
    state.dispatch(toggle());
    state.prepare();
    let start = Instant::now();
    state.dispatch(toggle());
    state.prepare();
    let time = start.elapsed();
    let rows = match state.view(&view) {
        Some(ViewRef::Tree(tree)) => tree.row_count(),
        _ => 0,
    };
    Some(Step {
        name: "unfolding of the directory in the tree",
        time,
        rows: Some(rows),
    })
}

/// Times the button that unfolds the whole first tree view of the window, from its state at the
/// opening. `None` without tree view.
fn timed_unfolding_all(state: &mut AppState) -> Option<Step> {
    let view = first_view(state, |view| matches!(view, ViewRef::Tree(_)))?;
    state.dispatch(Intent::tree(&view, TreeIntent::CollapseAll));
    state.prepare();
    let start = Instant::now();
    state.dispatch(Intent::tree(&view, TreeIntent::ExpandAll));
    state.prepare();
    let time = start.elapsed();
    let Some(ViewRef::Tree(tree)) = state.view(&view) else {
        return None;
    };
    Some(Step {
        name: "unfolding of the whole tree",
        time,
        rows: Some(tree.row_count()),
    })
}

/// Times two filters in a row on the first tree view of the window, which gets its filter in design
/// mode, as a user would give it: the first prepares the labels. Empty without tree view.
fn timed_tree_filters(path: &Path) -> Vec<Step> {
    let mut state = in_design_mode(path);
    let Some(view) = first_view(&state, |view| matches!(view, ViewRef::Tree(_))) else {
        return Vec::new();
    };
    let check = ViewConfigIntent::Button {
        button: ViewButton::Filter,
        is_checked: true,
    };
    for intent in [ViewConfigIntent::Flip, check, ViewConfigIntent::Apply] {
        state.dispatch(Intent::view_config(&view, intent));
        state.prepare();
    }
    let filters = [
        ("first filter of the tree", "d"),
        ("next filter of the tree", "du"),
    ];
    let mut timed_filter = |(name, text): (&'static str, &str)| {
        let start = Instant::now();
        state.dispatch(Intent::tree(&view, TreeIntent::SetFilter(text.into())));
        state.prepare();
        let time = start.elapsed();
        match state.view(&view) {
            Some(ViewRef::Tree(tree)) if tree.filter() == Some(text) => Some(Step {
                name,
                time,
                rows: Some(tree.row_count()),
            }),
            _ => None,
        }
    };
    filters.into_iter().filter_map(&mut timed_filter).collect()
}

/// Times the validation of the whole document, as the presentation does at each revision; the
/// rows are the problems found.
fn timed_validation(context: &AppContext) -> Step {
    let start = Instant::now();
    let problems = validate(context.document().store());
    Step {
        name: "validation of the document",
        time: start.elapsed(),
        rows: Some(problems.len()),
    }
}

/// Times the writing of the first source of the application into a temporary folder, never
/// into its own file, through a temporary file renamed afterwards, as Enregistrer does.
fn timed_writing(context: &AppContext) -> Result<Step, Vec<String>> {
    if context.sources().is_empty() {
        return Err(vec!["the application has no source".to_owned()]);
    }
    let dir = tempfile::tempdir().map_err(|error| vec![error.to_string()])?;
    let start = Instant::now();
    let written = context
        .write_source(0, &dir.path().join("data.json"))
        .map_err(|error| vec![error.to_string()])?;
    Ok(Step {
        name: "writing of the first source (temporary folder)",
        time: start.elapsed(),
        rows: Some(written),
    })
}

/// Opens the application of `path` from a temporary `app.json`, changed by `edit`, whose files are
/// cited by their absolute paths.
fn opened_with(
    path: &Path,
    edit: impl FnOnce(&mut serde_json::Value),
) -> Result<AppState, Vec<String>> {
    let error = |e: &dyn std::fmt::Display| vec![e.to_string()];
    let folder = path.parent().unwrap_or(Path::new("."));
    let text = std::fs::read_to_string(path).map_err(|e| error(&e))?;
    let mut app: serde_json::Value = serde_json::from_str(&text).map_err(|e| error(&e))?;
    let absolute = |value: &mut serde_json::Value| {
        if let Some(file) = value.as_str() {
            *value = serde_json::Value::from(folder.join(file).to_string_lossy().into_owned());
        }
    };
    absolute(&mut app["model"]["file"]);
    for list in ["/sources", "/icons/items"] {
        let entries = app.pointer_mut(list).and_then(|list| list.as_array_mut());
        for entry in entries.into_iter().flatten() {
            absolute(&mut entry["file"]);
        }
    }
    edit(&mut app);
    let dir = tempfile::tempdir().map_err(|e| error(&e))?;
    let file = dir.path().join("app.json");
    std::fs::write(&file, app.to_string()).map_err(|e| error(&e))?;
    let mut state = AppState::open(&file);
    if !state.open_errors().is_empty() {
        return Err(state.open_errors());
    }
    state.prepare();
    Ok(state)
}

/// The persons of the document, with their class.
fn persons(document: &Document) -> Option<(ClassId, Vec<ObjectId>)> {
    let store = document.store();
    let person = store.model().class_id("Personne")?;
    let persons = (store.descendants(document.root()).into_iter())
        .filter(|&obj| store.class_of(obj) == person)
        .collect();
    Some((person, persons))
}

/// Times a revision of a table whose column `nom` has an icon for the names that appear twice:
/// the names of all the persons are compared. The first name changes, then the `prepare` that
/// follows is timed: the validation of the document, the sort and the icons of all the rows.
fn timed_icons(path: &Path, view: &str) -> Result<Step, Vec<String>> {
    let mut state = opened_with(path, |app| {
        for table in tables_of_persons(app) {
            table["columns"][0]["icon"] = serde_json::json!({
                "_type_": "ConditionalIcon",
                "rules": [ { "icon": "personne", "when": { "_type_": "Not",
                    "condition": { "_type_": "Unique", "path": "nom" } } } ]
            });
        }
    })?;
    rename_first(&mut state);
    let name = "icons by a condition `Unique` (validation and sort included)";
    Ok(timed(&mut state, view, name, None))
}

/// Changes the name of the first person of the document: a new revision.
fn rename_first(state: &mut AppState) {
    state.change_document(|document| {
        let Some((person, persons)) = persons(document) else {
            return;
        };
        let name = document.store().model().class(person).attribute("nom");
        if let (Some(name), Some(&first)) = (name, persons.first()) {
            let name_given = ortelia_model::value::Value::Str("Zz");
            (document.edit().set(first, name, name_given)).expect("a text");
        }
    });
}

/// The rows that a window shows at once, about.
const PAGE: usize = 50;

/// Times a revision of a table whose rows have a style when their name appears twice, as
/// [`timed_icons`]; then the styles of the cells of a page of rows, which an image asks, by a
/// condition on each person alone.
fn timed_styles(path: &Path, view: &str) -> Result<[Step; 2], Vec<String>> {
    let styled = |when: serde_json::Value| {
        opened_with(path, |app| {
            app["styles"]["items"] = serde_json::json!([ { "name": "essai", "bold": true } ]);
            for person in presentations_of(app, "Personne") {
                let rules = serde_json::json!({ "rules": [ { "when": when, "style": "essai" } ] });
                person["style"] = rules.clone();
                person["table"]["columns"][0]["style"] = rules;
            }
        })
    };
    let mut state = styled(serde_json::json!({ "_type_": "Not",
        "condition": { "_type_": "Unique", "path": "nom" } }))?;
    rename_first(&mut state);
    let name = "styles by a condition `Unique` (validation and sort included)";
    let revision = timed(&mut state, view, name, None);

    let state = styled(serde_json::json!(
        { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" }))?;
    let Some(ViewRef::Table(table)) = state.view(view) else {
        return Err(vec!["the window has no table".to_owned()]);
    };
    let start = Instant::now();
    let mut bold = 0;
    for row in 0..PAGE.min(table.row_count()) {
        let row_style = table.row_style(row);
        for column in 0..table.columns().len() {
            bold += usize::from(table.cell_style(row, column, row_style).bold);
        }
    }
    let time = start.elapsed();
    // Otherwise, conditions that are not read would be measured.
    if bold == 0 {
        return Err(vec!["no cell of the page has a style".to_owned()]);
    }
    let page = Step {
        name: "styles of the cells of 50 rows, for an image",
        time,
        rows: Some(table.row_count()),
    };
    Ok([revision, page])
}

/// Times a revision while a tab hides the table `view`, sorted and filtered: its rows are not
/// computed.
fn timed_hidden(path: &Path, view: &str) -> Result<Step, Vec<String>> {
    let mut state = opened_with(path, |app| {
        let content = app["window"]["content"].take();
        app["window"]["content"] = serde_json::json!({ "_type_": "TabStack", "id": "essai",
            "children": [ { "_type_": "Split", "id": "essai-1", "direction": "vertical",
                "children": [ content, empty_view("essai-2") ] }, empty_view("essai-3") ] });
    })?;
    state.dispatch(Intent::table(view, TableIntent::SetFilter("d".into())));
    state.prepare();
    let (stack, tab) = ("essai".into(), "essai-3".into());
    state.dispatch(Intent::ShowTab { stack, tab });
    state.prepare();
    rename_first(&mut state);
    let name = "change while a tab hides the table (validation and tree included)";
    let step = timed(&mut state, view, name, None);
    // Otherwise, a table shown would be measured.
    match step.rows {
        Some(0) => Ok(Step { rows: None, ..step }),
        _ => Err(vec!["the table hidden has rows".to_owned()]),
    }
}

/// Times the export of the table `view` in each format, into a temporary folder.
fn timed_exports(path: &Path, view: &str) -> Result<Vec<Step>, Vec<String>> {
    let formats = [
        ("ExportCsv", "export of the table in CSV"),
        ("ExportJson", "export of the table in JSON"),
        ("ExportXml", "export of the table in XML"),
    ];
    let mut state = opened_with(path, |app| {
        let entries = formats.map(|(kind, _)| {
            let actions = app["actions"]["items"].as_array_mut();
            let action = serde_json::json!({ "_type_": kind, "id": kind });
            actions.expect("the actions of the directory").push(action);
            serde_json::json!({ "_type_": "Item", "action": kind })
        });
        let toolbar = serde_json::json!({ "_type_": "Split", "id": "essai", "direction": "vertical",
            "children": [ { "_type_": "View", "id": view, "widget": { "_type_": "Table",
                "data": "/annuaire/personnes", "toolbar": entries } }, empty_view("essai-1") ] });
        set_content(app, toolbar);
    })?;
    let dir = tempfile::tempdir().map_err(|error| vec![error.to_string()])?;
    let mut steps = Vec::new();
    for (kind, name) in formats {
        state.dispatch(Intent::action(view, kind));
        let Some(id) = state.file_request().map(|request| request.id) else {
            return Err(vec![format!("{kind}: no file asked")]);
        };
        let path = Some(dir.path().join(kind));
        steps.push(timed_export(
            &mut state,
            view,
            name,
            Intent::FileChosen { id, path },
        ));
    }
    match state.dialog() {
        Some(dialog) => Err(dialog.lines.to_vec()),
        None => Ok(steps),
    }
}

/// Times `intent` itself, which writes the file.
fn timed_export(state: &mut AppState, view: &str, name: &'static str, intent: Intent) -> Step {
    let start = Instant::now();
    state.dispatch(intent);
    let time = start.elapsed();
    let rows = Some(rows(state, view));
    Step { name, time, rows }
}

/// Gives `content` to the window, without its menu, whose actions may name views it no longer has.
fn set_content(app: &mut serde_json::Value, content: serde_json::Value) {
    app["window"]["content"] = content;
    if let Some(window) = app["window"].as_object_mut() {
        window.remove("menu");
    }
}

/// A click on the row `row` of the tree `arbre`.
fn click_row(row: usize) -> Intent {
    let click = TreeIntent::ClickRow {
        row,
        toggle: false,
        range: false,
    };
    Intent::tree("arbre", click)
}

fn empty_view(id: &str) -> serde_json::Value {
    serde_json::json!({ "_type_": "View", "id": id, "widget": { "_type_": "Empty" } })
}

/// Times the styles of a page of rows of the form of the directory, which shows its persons in a
/// table, by a condition `Unique`: for the first image after a change, then for the next one.
fn timed_form_styles(path: &Path) -> Result<[Step; 2], Vec<String>> {
    let unique = serde_json::json!({ "_type_": "Unique", "path": "nom" });
    let mut state = opened_with(path, |app| {
        app["styles"]["items"] = serde_json::json!([ { "name": "essai", "bold": true } ]);
        // Every row has the style, whatever the condition gives.
        let style = serde_json::json!({ "default": "essai",
            "rules": [ { "when": unique, "style": "essai" } ] });
        presentations_of(app, "Personne").for_each(|person| person["style"] = style.clone());
        for directory in presentations_of(app, "Annuaire") {
            directory["form"] = serde_json::json!({ "elements": [ { "_type_": "Field",
                "path": "personnes", "widget": { "_type_": "ContentTable" } } ] });
        }
        app["channels"] = serde_json::json!([ { "id": "essai" } ]);
        let content = serde_json::json!({ "_type_": "Split", "id": "essai-1",
            "direction": "horizontal", "children": [
                { "_type_": "View", "id": "arbre", "widget": {
                    "_type_": "Tree", "data": "/", "expandLevels": 1, "send": "essai" } },
                { "_type_": "View", "id": "fiche", "widget": {
                    "_type_": "Form", "class": "Annuaire", "receive": ["essai"] } } ] });
        set_content(app, content);
    })?;
    // The directory, just under the root.
    state.dispatch(click_row(1));
    state.prepare();
    rename_first(&mut state);
    state.prepare();
    let first = timed_page(&state, "styles `Unique` of 50 rows of a form, first image")?;
    let next = timed_page(&state, "styles `Unique` of 50 rows of a form, next image")?;
    Ok([first, next])
}

/// Times the styles of a page of rows of the table of the form `fiche`.
fn timed_page(state: &AppState, name: &'static str) -> Result<Step, Vec<String>> {
    let missing = || vec!["the form of the directory has no table".to_owned()];
    let Some(ViewRef::Form(form)) = state.view("fiche") else {
        return Err(missing());
    };
    let cells = form.form().map_or(&[][..], |grid| &grid.cells);
    let table = (cells.iter()).find_map(|cell| match cell {
        FormCell::Content(cell) => Some(cell),
        _ => None,
    });
    let table = table.ok_or_else(missing)?;
    let rows = form.table_rows(table);
    let start = Instant::now();
    let mut styles = form.row_styles(table);
    let page = rows.iter().take(PAGE);
    let bold = page.filter(|row| styles.row(row).style().bold).count();
    let time = start.elapsed();
    // Otherwise, conditions that are not read would be measured.
    if bold != PAGE.min(rows.len()) || bold == 0 {
        return Err(vec!["a row of the page has no style".to_owned()]);
    }
    Ok(Step {
        name,
        time,
        rows: Some(rows.len()),
    })
}

/// Times the rebuild of the document of the problems: the application opened again with a table
/// of the problems alone in its window, the attribute `nom` of each person emptied by one transaction, then
/// the `prepare` that follows, timed: the validation of the document, the rebuild of the
/// document of the problems and the preparation of its table. The rows are those of the table.
fn timed_problems(path: &Path) -> Result<Step, Vec<String>> {
    let mut state = opened_with(path, |app| {
        let content = serde_json::json!({
            "_type_": "View",
            "id": "problemes",
            "widget": { "_type_": "Table", "document": "ortelia:problems", "data": "/problems" }
        });
        set_content(app, content);
    })?;
    // One transaction: the name of each person removed.
    state.change_document(|document| {
        let Some((person, persons)) = persons(document) else {
            return;
        };
        let Some(name) = document.store().model().class(person).attribute("nom") else {
            return;
        };
        let mut edit = document.edit();
        for obj in persons {
            edit.set(obj, name, ortelia_model::value::Value::Unset)
                .expect("an optional value removed");
        }
    });
    let start = Instant::now();
    state.prepare();
    Ok(Step {
        name: "rebuild of the problems (validation and table included)",
        time: start.elapsed(),
        rows: Some(rows(&state, "problemes")),
    })
}

/// The application opened again in design mode.
fn in_design_mode(path: &Path) -> AppState {
    let mut state = AppState::open(path);
    state.prepare();
    state.dispatch(Intent::ToggleDesign);
    state.prepare();
    state
}

/// The presentations of `class`.
fn presentations_of<'a>(
    app: &'a mut serde_json::Value,
    class: &'static str,
) -> impl Iterator<Item = &'a mut serde_json::Value> {
    let presentations = app["presentations"]["items"].as_array_mut();
    (presentations.into_iter().flatten()).filter(move |presentation| presentation["class"] == class)
}

/// Their table sections.
fn tables_of_persons(
    app: &mut serde_json::Value,
) -> impl Iterator<Item = &mut serde_json::Value> + '_ {
    presentations_of(app, "Personne").map(|presentation| &mut presentation["table"])
}

/// Times the filter of the names, whose columns the application now lets filter, each person having
/// a name of its own: the filter opened, which lists them all, then those that a search finds, about
/// half of them, left out.
fn timed_column_filter(path: &Path, view: &str) -> Result<[Step; 3], Vec<String>> {
    let mut state = opened_with(path, |app| {
        tables_of_persons(app).for_each(|table| table["columnFilter"] = true.into());
    })?;
    state.change_document(|document| {
        let Some((person, persons)) = persons(document) else {
            return;
        };
        let Some(name) = document.store().model().class(person).attribute("nom") else {
            return;
        };
        let mut edit = document.edit();
        for (number, obj) in persons.into_iter().enumerate() {
            let text = format!("Nom {number}");
            edit.set(obj, name, ortelia_model::value::Value::Str(&text))
                .expect("a name changed");
        }
    });
    state.prepare();
    let intent = |intent| Intent::table(view, TableIntent::Filter(intent));
    let opened = timed(
        &mut state,
        view,
        "filter of a column opened (nom, all different)",
        Some(intent(FilterIntent::Toggle { column: 0 })),
    );
    state.dispatch(intent(FilterIntent::Search("1".to_owned())));
    state.prepare();
    let left_out = timed(
        &mut state,
        view,
        "the values found by a search left out",
        Some(intent(FilterIntent::KeepAll { kept: false })),
    );
    let last = timed(
        &mut state,
        view,
        "one of them kept again",
        Some(intent(FilterIntent::Keep {
            value: 0,
            kept: true,
        })),
    );
    Ok([opened, left_out, last])
}

/// Times the choice of a prepared filter, which reads its condition for every person.
fn timed_prepared_filter(path: &Path, view: &str) -> Result<Step, Vec<String>> {
    let when = serde_json::json!(
        { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" });
    let filters = serde_json::json!([ { "name": "maries", "label": "maries", "when": when } ]);
    let mut state = opened_with(path, |app| {
        tables_of_persons(app).for_each(|table| table["preparedFilters"] = filters.clone());
    })?;
    state.prepare();
    let choose = Intent::table(view, TableIntent::ChooseFilter(Some(0)));
    let name = "prepared filter chosen (situation)";
    Ok(timed(&mut state, view, name, Some(choose)))
}

/// The row of the tree of the window of design whose label is `label`.
fn design_row(state: &AppState, label: &str) -> Result<usize, Vec<String>> {
    let row = match state.design().and_then(|design| design.view("arbre")) {
        Some(ViewRef::Tree(tree)) => (0..tree.row_count()).find(|&row| tree.label(row) == label),
        _ => None,
    };
    row.ok_or_else(|| vec![format!("the window of design has no {label}")])
}

/// Times the rebuild of the application after a change of a model: an attribute of `Personne`
/// made optional in the window of design. The analysis of the models, the conversion of the
/// data, the views and the preparation of the table `view` are included.
fn timed_preview(path: &Path, view: &str) -> Result<Step, Vec<String>> {
    let mut state = in_design_mode(path);
    // The package then the class unfolded, then its first attribute, the row just under it.
    let mut row = 0;
    for label in ["Package : annuaire", "Classe : Personne"] {
        row = design_row(&state, label)?;
        let unfold = Intent::tree("arbre", TreeIntent::Toggle { row });
        state.dispatch(Intent::Design(Box::new(unfold)));
        state.prepare();
    }
    let time = timed_apply(&mut state, view, row + 1, "Borne inférieure", "0")?;
    Ok(Step {
        name: "rebuild of the preview (analysis and table included)",
        time,
        rows: Some(rows(&state, view)),
    })
}

/// Times the same after a change of the configuration alone, the height of the window: its
/// check, the views and the preparation of the table `view` are included; the data stay.
fn timed_configuration(path: &Path, view: &str) -> Result<Step, Vec<String>> {
    let mut state = in_design_mode(path);
    let row = design_row(&state, "Fenêtre")?;
    let time = timed_apply(&mut state, view, row, "Hauteur", "650")?;
    Ok(Step {
        name: "preview of the configuration (check and table included)",
        time,
        rows: Some(rows(&state, view)),
    })
}

/// In the window of design, selects the row `row` of the tree, then types `text` in the field
/// `label` of its object. Times Appliquer and the `prepare` that follows, which build the
/// application again. Nothing is written.
fn timed_apply(
    state: &mut AppState,
    view: &str,
    row: usize,
    label: &str,
    text: &str,
) -> Result<Duration, Vec<String>> {
    let in_design = |intent| Intent::Design(Box::new(intent));
    state.dispatch(in_design(click_row(row)));
    state.prepare();
    let intents = match state.design().and_then(|design| design.view("proprietes")) {
        Some(ViewRef::Form(form)) => form.form().and_then(|grid| {
            grid.cells.windows(2).find_map(|pair| match pair {
                [FormCell::Label(shown), FormCell::Widget(field)] if shown == label => Some([
                    form.type_intent(field, text.to_owned()),
                    form.commit_intent(field),
                    form.intent(FormIntent::Apply),
                ]),
                _ => None,
            })
        }),
        _ => None,
    };
    let [typed, committed, applied] =
        intents.ok_or_else(|| vec![format!("the form shown has no field {label}")])?;
    state.dispatch(in_design(typed));
    state.dispatch(in_design(committed));
    let before = state.generation();
    let start = Instant::now();
    state.dispatch(in_design(applied));
    state.prepare();
    let time = start.elapsed();
    // Otherwise, a step that does nothing would be measured.
    if state.generation() == before || rows(state, view) == 0 {
        return Err(vec!["the application was not rebuilt".to_owned()]);
    }
    Ok(time)
}

/// The identifier of the first view of the window whose widget is `wanted`.
fn first_view(state: &AppState, wanted: impl Fn(&ViewRef<'_>) -> bool) -> Option<String> {
    let MainContent::Layout(layout) = state.content() else {
        return None;
    };
    layout
        .views()
        .into_iter()
        .map(|view| view.id())
        .find(|id| state.view(id).is_some_and(|view| wanted(&view)))
        .map(str::to_owned)
}

/// The number of rows shown by the table view `view`.
fn rows(state: &AppState, view: &str) -> usize {
    match state.view(view) {
        Some(ViewRef::Table(table)) => table.row_count(),
        _ => 0,
    }
}

/// The steps as a Markdown table.
fn report(steps: &[Step]) -> String {
    let mut text = String::from("| Step | Time (ms) | Rows |\n|---|---:|---:|\n");
    for step in steps {
        let rows = step.rows.map_or("–".to_owned(), |rows| rows.to_string());
        text += &format!(
            "| {} | {:.1} | {rows} |\n",
            step.name,
            step.time.as_secs_f64() * 1000.0,
        );
    }
    text
}

#[cfg(test)]
mod tests;
