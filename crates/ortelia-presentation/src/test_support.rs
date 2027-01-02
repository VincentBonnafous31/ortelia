//! Helpers of the tests of the presentation: the applications of `test-data/`, applications
//! written in temporary folders, and the lock of the tests that reach a log call site.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use ortelia_config::ConfigError;
use ortelia_model::store::Store;
use ortelia_model::value::Value;
use ortelia_service::app::{AppContext, OpenError};
use tempfile::TempDir;

use crate::{
    AppState, Cell, ContentCell, FormCell, FormGrid, FormLayout, FormProblemSet, FormRef, IconId,
    IconImage, Intent, LayoutNode, MainContent, MenuNode, ObjectId, RowLine, Slot, SplitNode,
    TableIntent, TableRef, TreeDetail, ViewRef,
};

/// The tests that capture the log run one at a time: each installs its own subscriber. The
/// other tests, which may reach the same call sites, are not locked: see [`AskEachTime`].
static LOG_TESTS: Mutex<()> = Mutex::new(());

pub fn lock_log_tests() -> MutexGuard<'static, ()> {
    // A test that panicked while holding the lock "poisons" it; the lock is still usable.
    LOG_TESTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The global subscriber of the tests: it keeps no event, and answers "sometimes" for every call
/// site.
///
/// `tracing` caches, per call site, the interest of the subscribers registered when the call site
/// is first reached. Without a global subscriber, a call site first reached by a test without
/// subscriber, while another test captures the log, may cache "never", and the captured log
/// misses its events. "Sometimes" is never cached as "never": each event asks the subscriber of
/// its thread, the one of `capture_log` or this one.
struct AskEachTime;

impl tracing::Subscriber for AskEachTime {
    fn register_callsite(
        &self,
        _metadata: &'static tracing::Metadata<'static>,
    ) -> tracing::subscriber::Interest {
        tracing::subscriber::Interest::sometimes()
    }

    fn max_level_hint(&self) -> Option<tracing::level_filters::LevelFilter> {
        Some(tracing::level_filters::LevelFilter::TRACE)
    }

    fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
        false
    }

    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        // Never called: `enabled` refuses every span.
        tracing::span::Id::from_u64(1)
    }

    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

    fn event(&self, _event: &tracing::Event<'_>) {}

    fn enter(&self, _span: &tracing::span::Id) {}

    fn exit(&self, _span: &tracing::span::Id) {}
}

/// Installs [`AskEachTime`] once for the test binary, before any capture.
fn install_global_subscriber() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // Fails only if a global subscriber is already set, which then decides.
        let _ = tracing::subscriber::set_global_default(AskEachTime);
    });
}

pub fn test_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-data")
}

pub fn test_file(path: &str) -> String {
    let path = test_data().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The state of the application of `test-data/annuaire`, without session state, prepared.
pub fn open_directory() -> AppState {
    let mut state = AppState::open(&test_data().join("annuaire/app.json"));
    state.prepare();
    state
}

/// The layout of the window of an open application.
pub fn layout(state: &AppState) -> &LayoutNode {
    let MainContent::Layout(layout) = state.content() else {
        panic!("no application")
    };
    layout
}

/// The headers of `table`.
pub fn headers(table: TableRef<'_>) -> Vec<&str> {
    let columns = table.columns().into_iter();
    columns.map(crate::Column::header).collect()
}

/// The file of the session state of the application in `dir`.
pub fn state_file(dir: &TempDir) -> PathBuf {
    dir.path().join("app.session.json")
}

/// The JSON of the state file of `dir`.
pub fn saved_json(dir: &TempDir) -> serde_json::Value {
    let text = std::fs::read_to_string(state_file(dir)).expect("state file");
    serde_json::from_str(&text).expect("JSON")
}

/// The first table of the window of an open application.
pub fn table(state: &AppState) -> TableRef<'_> {
    layout(state)
        .views()
        .into_iter()
        .find_map(|view| match state.view(view.id()) {
            Some(ViewRef::Table(table)) => Some(table),
            _ => None,
        })
        .expect("a table view")
}

/// The split `id` of the window of an open application.
pub fn split<'a>(state: &'a AppState, id: &str) -> &'a SplitNode {
    layout(state)
        .split(id)
        .unwrap_or_else(|| panic!("no split {id}"))
}

/// The application of `test-data/annuaire`.
pub fn directory() -> AppContext {
    AppContext::open(&test_data().join("annuaire/app.json")).expect("open the directory")
}

/// An error of `app.json` with `count` errors, two sources of the identifier `s1`, `s2`…: in
/// French, the line `i` is ``app.json : deux sources ont l'identifiant `si` ``.
pub fn app_errors(count: usize) -> OpenError {
    OpenError::App {
        file: PathBuf::from("app.json"),
        errors: (1..=count)
            .map(|i| ConfigError::DuplicateSource {
                id: format!("s{i}"),
            })
            .collect(),
    }
}

/// The position of the column of header `header` in the first table of the window.
pub fn column_of(state: &AppState, header: &str) -> usize {
    (table(state).columns().iter())
        .position(|c| c.header() == header)
        .unwrap_or_else(|| panic!("no column {header}"))
}

/// The identifier of the icon declared whose image is `image`.
pub fn icon_name(state: &AppState, image: IconImage) -> String {
    state.icons()[declared(image).0].id.clone()
}

/// Sets the attribute `name` of the person `person` to `value`, in one transaction.
pub fn set_person(context: &mut AppContext, person: ObjectId, name: &str, value: Value<'_>) {
    let attr = {
        let store = context.document().store();
        let class = store.model().class(store.class_of(person));
        class.attribute(name).expect("attribute")
    };
    let mut edit = context.document_mut().edit();
    edit.set(person, attr, value).expect("set");
}

/// The icon declared whose image is `image`.
pub fn declared(image: IconImage) -> IconId {
    match image {
        IconImage::Declared(id) => id,
        IconImage::File(image) => panic!("the image of a file: {image:?}"),
    }
}

pub use ortelia_service::test_apps::svg;

/// A folder with the given files, `(name, content)`.
pub fn folder(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().expect("temporary folder");
    for (name, content) in files {
        std::fs::write(dir.path().join(name), content).expect("write");
    }
    dir
}

/// The directory application in a temporary folder, with another `app.json` and another
/// `personnes.json`.
pub fn directory_with(app: &str, persons: &str) -> TempDir {
    let dir = folder(&[
        ("app.json", app),
        (
            "annuaire.model.json",
            &test_file("annuaire/annuaire.model.json"),
        ),
        ("personnes.json", persons),
    ]);
    copy_icons(dir.path());
    dir
}

/// The directory application in a temporary folder, whose window has another content, given
/// as JSON: other splits and views of the persons.
pub fn directory_with_content(content: &str) -> TempDir {
    let content: serde_json::Value = serde_json::from_str(content).expect("content");
    directory_edited(|app| app["window"]["content"] = content)
}

/// The directory application in a temporary folder, with its `app.json` changed by `edit`.
pub fn directory_edited(edit: impl FnOnce(&mut serde_json::Value)) -> TempDir {
    directory_edited_with(edit, &test_file("annuaire/personnes.json"))
}

/// The directory application in a temporary folder, with its `app.json` changed by `edit`, and
/// the persons `persons`.
pub fn directory_edited_with(edit: impl FnOnce(&mut serde_json::Value), persons: &str) -> TempDir {
    let mut app: serde_json::Value =
        serde_json::from_str(&test_file("annuaire/app.json")).expect("app.json");
    edit(&mut app);
    directory_with(&serde_json::to_string_pretty(&app).expect("JSON"), persons)
}

/// The directory, its `app.json` changed by [`add_cards`], then by `edit`.
pub fn directory_with_cards(edit: impl FnOnce(&mut serde_json::Value)) -> TempDir {
    directory_edited(|app| {
        add_cards(app);
        edit(app);
    })
}

/// Closes at the start the first window beside the main one.
pub fn closed_at_start(app: &mut serde_json::Value) {
    app["windows"][0]["openAtStart"] = serde_json::Value::Bool(false);
}

/// The identifiers of the windows open beside the main one.
pub fn open_windows(state: &AppState) -> Vec<&str> {
    state.windows().iter().map(|window| window.id).collect()
}

/// Moves the form of a person of `app`, the `app.json` of the directory, to the window `fiches`:
/// open at the start, of 600 × 500 points, of title `Fiches` or `Cards`. The action
/// `ouvrir-fiches`, without label, opens it from the menu « Affichage », beside `enregistrer`.
pub fn add_cards(app: &mut serde_json::Value) {
    use serde_json::json;
    for (name, french, english) in [
        ("fiches-titre", "Fiches", "Cards"),
        ("menu-affichage", "Affichage", "View"),
    ] {
        add_label(app, "fr", name, french);
        add_label(app, "en", name, english);
    }
    let content = &mut app["window"]["content"];
    let views = content["children"][1]["children"].take();
    content["children"][1] = views[0].clone();
    let mut form = views[1].clone();
    form.as_object_mut().expect("a view").remove("weight");
    let item = |action: &str| json!({ "_type_": "Item", "action": action });
    app["window"]["menu"] = json!([ { "_type_": "Menu", "label": "menu-affichage",
        "entries": [ item("enregistrer"), item("ouvrir-fiches") ] } ]);
    let actions = app["actions"]["items"].as_array_mut().expect("actions");
    actions.push(json!({ "_type_": "SaveAll", "id": "enregistrer", "shortcut": "Ctrl+S" }));
    actions.push(json!({ "_type_": "OpenWindow", "id": "ouvrir-fiches", "window": "fiches" }));
    app["windows"] = json!([ { "id": "fiches", "title": "fiches-titre", "width": 600,
        "height": 500, "openAtStart": true, "content": form } ]);
}

/// The text of an `app.json` without the entries `keys` of the labels of `lang`.
pub fn without_labels(app: &str, lang: &str, keys: &[&str]) -> String {
    let mut app: serde_json::Value = serde_json::from_str(app).expect("app.json");
    remove_labels(&mut app, lang, keys);
    serde_json::to_string_pretty(&app).expect("JSON")
}

/// What a label of an `app.json` names: its element or its key.
fn label_name(label: &serde_json::Value) -> &str {
    let name = label.get("element").or_else(|| label.get("key"));
    name.and_then(serde_json::Value::as_str).expect("a name")
}

/// Removes from `app`, an `app.json`, the texts in the language `lang` of the labels that name
/// one of `names` (an element or a key), each found once.
pub fn remove_labels(app: &mut serde_json::Value, lang: &str, names: &[&str]) {
    let mut count = 0;
    for label in app["labels"]["items"].as_array_mut().expect("labels") {
        if names.contains(&label_name(label)) {
            let texts = label["texts"].as_array_mut().expect("texts");
            let before = texts.len();
            texts.retain(|text| text["lang"] != lang);
            count += before - texts.len();
        }
    }
    assert_eq!(count, names.len(), "each name once in {lang}");
}

/// Adds to `app`, an `app.json`, the text `text` in the language `lang` to the label that names
/// `name`, created if there is none: that of an element for a qualified name (`Personne.nom`), a
/// text for another one.
pub fn add_label(app: &mut serde_json::Value, lang: &str, name: &str, text: &str) {
    let labels = app["labels"]["items"].as_array_mut().expect("labels");
    let text = serde_json::json!({ "lang": lang, "text": text });
    match labels.iter_mut().find(|label| label_name(label) == name) {
        Some(label) => label["texts"].as_array_mut().expect("texts").push(text),
        None if name.contains('.') => labels.push(serde_json::json!(
            { "_type_": "ElementLabel", "element": name, "texts": [text] })),
        None => labels.push(serde_json::json!(
            { "_type_": "TextLabel", "key": name, "texts": [text] })),
    }
}

/// The presentation of `class` in `app`, an `app.json`.
pub fn presentation_of<'a>(
    app: &'a mut serde_json::Value,
    class: &str,
) -> &'a mut serde_json::Value {
    app["presentations"]["items"]
        .as_array_mut()
        .expect("presentations")
        .iter_mut()
        .find(|p| p["class"] == class)
        .unwrap_or_else(|| panic!("no presentation of {class}"))
}

/// A condition comparing `path` to `value`.
pub fn equal(path: &str, value: &str) -> serde_json::Value {
    serde_json::json!({ "_type_": "Compare", "path": path, "op": "EQ", "value": value })
}

/// Gives to the table of the persons, in the `app.json` `app`, the prepared filters `joignables`
/// (six persons) then `maries` (three), with their texts; `active`: the name of the one chosen at
/// the opening, if any.
pub fn declare_prepared_filters(app: &mut serde_json::Value, active: &str) {
    let filter = |name: &str, path: &str, value: &str| {
        serde_json::json!({ "name": name, "label": name, "active": name == active,
            "when": equal(path, value) })
    };
    presentation_of(app, "Personne")["table"]["preparedFilters"] = serde_json::json!([
        filter("joignables", "contact_autorise", "true"),
        filter("maries", "situation", "MARIE"),
    ]);
    for (lang, name, text) in [
        ("fr", "joignables", "Joignables"),
        ("en", "joignables", "Can be called"),
        ("fr", "maries", "Mariés"),
        ("en", "maries", "Married"),
    ] {
        add_label(app, lang, name, text);
    }
}

/// Describes `nombre_enfants` of `Personne` with the value 0 shown by the key `enfants-aucun`,
/// of text `None` in English and, if `french`, `Aucun` in French.
pub fn describe_children(app: &mut serde_json::Value, french: bool) {
    presentation_of(app, "Personne")["features"] = serde_json::json!([ { "path": "nombre_enfants",
        "values": [ { "value": "0", "label": "enfants-aucun" } ] } ]);
    if french {
        add_label(app, "fr", "enfants-aucun", "Aucun");
    }
    add_label(app, "en", "enfants-aucun", "None");
}

/// The labels of the cells shown of `form`, in their order: the label of a field, the title of
/// a group in brackets, then the labels of its cells; the titles of tabs between bars, that of
/// the current one marked by a star, then the labels of this one; the box of a content shown in
/// its form, then the labels of this form; that of a content shown in a tree between angle
/// brackets, then the labels of the form of the node selected.
pub fn shown_labels(form: &FormRef<'_>) -> Vec<String> {
    fn collect(form: &FormRef<'_>, grid: &FormGrid, layout: &FormLayout, labels: &mut Vec<String>) {
        for (index, cell) in grid.cells.iter().enumerate() {
            if layout.placement(index).is_none() {
                continue;
            }
            match cell {
                FormCell::Label(_) | FormCell::UnitLabel(..) => {
                    labels.extend(form.label_text(cell).map(Cow::into_owned));
                }
                FormCell::Group { title, grid } => {
                    labels.push(format!("[{}]", title.as_deref().unwrap_or("")));
                    collect(
                        form,
                        grid,
                        layout.group(index).expect("group layout"),
                        labels,
                    );
                }
                FormCell::Tabs(tabs) => {
                    let layouts = layout.tabs(index).expect("tabs layout");
                    let titles: Vec<String> = (tabs.tabs.iter().enumerate())
                        .map(|(rank, tab)| {
                            let star = if rank == layouts.current() { "*" } else { "" };
                            format!("{}{star}", tab.title)
                        })
                        .collect();
                    labels.push(format!("|{}|", titles.join("|")));
                    let current = &tabs.tabs[layouts.current()];
                    collect(form, &current.grid, layouts.current_layout(), labels);
                }
                FormCell::Content(content) if content.is_form() => {
                    let object = form.content_form(content).object;
                    let checked = if object.is_some() { "x" } else { " " };
                    labels.push(format!("[{checked}] {}", content.label().unwrap_or("")));
                    if let (Some(object), Some(layout)) = (object, layout.object(index)) {
                        let grid = object.form().expect("the form of the class");
                        collect(&object, grid, layout, labels);
                    }
                }
                FormCell::Content(content) if content.is_tree() || content.has_row_form() => {
                    labels.push(format!("<{}>", content.label().unwrap_or("")));
                    if let (Some(TreeDetail::Object { form: node, .. }), Some(layout)) =
                        (form.selected_form(content), layout.object(index))
                    {
                        collect(&node, node.form().expect("a form"), layout, labels);
                    }
                }
                _ => {}
            }
        }
    }
    let mut labels = Vec::new();
    collect(
        form,
        form.form().expect("a form"),
        form.layout().expect("a layout"),
        &mut labels,
    );
    labels
}

/// The cells that `form` shows, in their order, each with the form that reads it: a group and tabs
/// are followed by the cells they hold, those of the current tab only, and a content shown in the
/// form of its object, or in a tree, by those of this form or of that of the node selected.
pub(crate) fn cells_of(form: FormRef<'_>) -> Vec<(FormRef<'_>, &FormCell)> {
    fn collect<'a>(
        form: FormRef<'a>,
        grid: &'a FormGrid,
        layout: &'a FormLayout,
        found: &mut Vec<(FormRef<'a>, &'a FormCell)>,
    ) {
        for (index, cell) in grid.cells.iter().enumerate() {
            if layout.placement(index).is_none() {
                continue;
            }
            found.push((form, cell));
            match cell {
                FormCell::Group { grid, .. } => {
                    collect(form, grid, layout.group(index).expect("layout"), found);
                }
                FormCell::Tabs(tabs) => {
                    let layouts = layout.tabs(index).expect("layouts");
                    let current = &tabs.tabs[layouts.current()].grid;
                    collect(form, current, layouts.current_layout(), found);
                }
                FormCell::Content(content) if content.is_form() => {
                    let object = form.content_form(content).object;
                    if let (Some(object), Some(layout)) = (object, layout.object(index)) {
                        collect(object, object.form().expect("a form"), layout, found);
                    }
                }
                FormCell::Content(content) if content.is_tree() || content.has_row_form() => {
                    if let (Some(TreeDetail::Object { form: node, .. }), Some(layout)) =
                        (form.selected_form(content), layout.object(index))
                    {
                        collect(*node, node.form().expect("a form"), layout, found);
                    }
                }
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    let (grid, layout) = (
        form.form().expect("a form"),
        form.layout().expect("a layout"),
    );
    collect(form, grid, layout, &mut found);
    found
}

/// The problems of the cells of the form `form`; if it holds only a table with a row per object,
/// those of the form of its row selected.
pub(crate) fn problems_shown(form: FormRef<'_>) -> FormProblemSet<'_> {
    let set = form.problem_set();
    let table = (cells_of(form).into_iter()).find_map(|(_, cell)| match cell {
        FormCell::Content(content) if content.has_row_form() => Some(content),
        _ => None,
    });
    match table.and_then(|table| Some((table, form.row_detail(table)?))) {
        Some((table, TreeDetail::Object { object, .. })) => {
            set.content_object(table, Slot::Object(object))
        }
        _ => set,
    }
}

/// The first table that the form of the view `id` shows, with the form that shows it.
pub(crate) fn content_table<'a>(state: &'a AppState, id: &str) -> (FormRef<'a>, &'a ContentCell) {
    (cells_of(form(state, id)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.is_table() => Some((form, content)),
            _ => None,
        })
        .expect("the table")
}

/// Selects the row named `name` in the table that the window of design shows, the first one with the
/// form of its row if there is one: a class in that of the presentations, an action in its own.
pub(crate) fn select_named_row(state: &mut AppState, name: &str) {
    let with_form =
        (cells_of(form(state, "proprietes")).into_iter()).find_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.has_row_form() => Some((form, content)),
            _ => None,
        });
    let (shown, cell) = with_form.unwrap_or_else(|| content_table(state, "proprietes"));
    let rows = shown.table_rows(cell);
    let names: Vec<String> = rows.iter().map(|row| row_name(shown, cell, row)).collect();
    let row = (names.iter().position(|found| found == name))
        .unwrap_or_else(|| panic!("no row {name}: {names:?}"));
    let intent = shown.select_intent(cell, rows[row]);
    state.dispatch(intent);
    state.prepare();
}

/// What names the row `row` of the table `cell`: the target, or the text, of its first column.
pub(crate) fn row_name(form: FormRef<'_>, cell: &ContentCell, row: &RowLine) -> String {
    let columns = form.content_columns(cell).expect("a table");
    let shown = form.table_cell(cell, row, &columns[0]).expect("a cell");
    match shown.cell {
        FormCell::Link(link) => {
            let text = shown.form.link_choice(link).text;
            // The label of a class says its kind, in both languages, and its super class.
            let name = text.rsplit(": ").next().unwrap_or_default();
            let name = name.split(" <- ").next().unwrap_or_default();
            name.to_owned()
        }
        FormCell::Widget(widget) => match shown.form.value(widget) {
            crate::form::FieldValue::Text(text) => text.to_string(),
            _ => panic!("not a text"),
        },
        _ => panic!("a field"),
    }
}

/// The first cell of the view `id` that follows the label `label`, with the form that reads it; else
/// that of the column `label` in the row selected of a table that shows the form of this row.
pub(crate) fn cell_labelled<'a>(
    state: &'a AppState,
    id: &str,
    label: &str,
) -> (FormRef<'a>, &'a FormCell) {
    let cells = cells_of(form(state, id));
    let place =
        (cells.iter()).position(|(form, cell)| form.label_text(cell).as_deref() == Some(label));
    if let Some(place) = place {
        return cells[place + 1];
    }
    let in_row = cells.iter().find_map(|&(form, cell)| {
        let FormCell::Content(table) = cell else {
            return None;
        };
        let columns = (form.content_columns(table)).filter(|_| table.has_row_form())?;
        let column = columns.iter().find(|column| column.label == label)?;
        let row = form.table_rows(table)[form.selected_row(table)?];
        let shown = form.table_cell(table, row, column)?;
        Some((shown.form, shown.cell))
    });
    in_row.unwrap_or_else(|| panic!("no field {label}"))
}

/// Shows the tab of title `title` in the form of the view `id`.
pub(crate) fn show_tab(state: &mut AppState, id: &str, title: &str) {
    let intent = (cells_of(form(state, id)).into_iter())
        .find_map(|(form, cell)| {
            let FormCell::Tabs(tabs) = cell else {
                return None;
            };
            let rank = tabs.tabs.iter().position(|tab| tab.title == title)?;
            Some(form.tab_intent(tabs, rank))
        })
        .unwrap_or_else(|| panic!("no tab {title}"));
    state.dispatch(intent);
    state.prepare();
}

/// Clicks on the box of label `label` of the form of the view `id`: the content it names is
/// created, or removed.
pub(crate) fn click_box(state: &mut AppState, id: &str, label: &str) {
    let intent = (cells_of(form(state, id)).into_iter())
        .find_map(|(form, cell)| match cell {
            FormCell::Content(content) if content.is_form() && content.label() == Some(label) => {
                form.content_form(content).toggle
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no box {label}"));
    state.dispatch(intent);
    state.prepare();
}

/// The form of the view `id` of an open application.
pub fn form<'a>(state: &'a AppState, id: &str) -> FormRef<'a> {
    match state.view(id) {
        Some(ViewRef::Form(form)) => form,
        _ => panic!("no form view {id}"),
    }
}

/// The person of the table of an open application whose `nom` (first column) is `name`.
pub fn person(state: &AppState, name: &str) -> ObjectId {
    // In the first table: the views of the tests are not always named `personnes`.
    let table = table(state);
    (0..table.row_count())
        .find(|&row| table.cell(row, 0).value == Cell::Text(name.to_owned()))
        .and_then(|row| table.object(row))
        .unwrap_or_else(|| panic!("no person {name}"))
}

/// The name (`nom`) of a person.
pub fn name_of(store: &Store, obj: ObjectId) -> String {
    let class = store.model().class(store.class_of(obj));
    match store.get(obj, class.attribute("nom").expect("nom")) {
        Value::Str(text) => text.to_owned(),
        other => panic!("{other:?}"),
    }
}

/// The object `Annuaire` of an open application, which holds the persons.
pub fn annuaire(state: &AppState) -> ObjectId {
    let dupont = person(state, "Dupont");
    let store = state.app.as_ref().expect("app").context.document().store();
    store.container(dupont).expect("container").0
}

/// The table of the view `id`.
pub fn table_view<'a>(state: &'a AppState, id: &str) -> TableRef<'a> {
    match state.view(id) {
        Some(ViewRef::Table(table)) => table,
        _ => panic!("no table view {id}"),
    }
}

/// Applies an intent of the table `id`, and prepares the next frame.
pub fn send_to_table(state: &mut AppState, id: &str, intent: TableIntent) {
    state.dispatch(Intent::table(id, intent));
    state.prepare();
}

/// The row shown of the person `name` (first column) in the table `view`.
pub fn row_of(state: &AppState, view: &str, name: &str) -> usize {
    let table = table_view(state, view);
    (0..table.row_count())
        .find(|&row| table.cell(row, 0).value == Cell::Text(name.to_owned()))
        .unwrap_or_else(|| panic!("no person {name} in {view}"))
}

/// Applies the intent of a click on the row of the person `name` in the table `view`, with
/// Ctrl (`toggle`) or Shift (`range`).
pub fn click_with(state: &mut AppState, view: &str, name: &str, toggle: bool, range: bool) {
    let row = row_of(state, view, name);
    state.dispatch(Intent::table(
        view,
        TableIntent::ClickRow { row, toggle, range },
    ));
}

/// Applies the intent of a click on the row of the person `name` in the table `view`.
pub fn click(state: &mut AppState, view: &str, name: &str) {
    click_with(state, view, name, false, false);
}

/// The names (first column) of the persons selected in the table `view`, in the order shown.
pub fn selected_names(state: &AppState, view: &str) -> Vec<String> {
    let table = table_view(state, view);
    (0..table.row_count())
        .filter(|&row| table.is_selected(row))
        .map(|row| match table.cell(row, 0).value {
            Cell::Text(name) => name,
            other => panic!("{other:?}"),
        })
        .collect()
}

/// A view of the persons in a table, as JSON.
pub fn table_json(id: &str) -> String {
    format!(
        r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Table",
             "data": "/annuaire/personnes" }} }}"#
    )
}

/// An empty view, as JSON.
pub fn empty_json(id: &str) -> String {
    format!(r#"{{ "_type_": "View", "id": "{id}", "widget": {{ "_type_": "Empty" }} }}"#)
}

/// The view or the split `content`, as JSON, with the weight `weight`.
pub fn weighted_json(weight: f64, content: &str) -> String {
    content.replacen(r#""id":"#, &format!(r#""weight": {weight}, "id":"#), 1)
}

/// A split, as JSON.
pub fn split_json(id: &str, direction: &str, children: &[String]) -> String {
    format!(
        r#"{{ "_type_": "Split", "id": "{id}", "direction": "{direction}",
             "children": [ {} ] }}"#,
        children.join(", ")
    )
}

/// The shares `parts` are `expected`, to a millionth.
pub fn assert_parts(parts: &[f32], expected: &[f32]) {
    assert_eq!(parts.len(), expected.len(), "{parts:?}");
    for (part, expected) in parts.iter().zip(expected) {
        assert!((part - expected).abs() < 1e-6, "{parts:?} != {expected:?}");
    }
}

/// The state of an application of `dir`, without session state, prepared.
pub fn open_dir(dir: &TempDir) -> AppState {
    let mut state = AppState::open(&dir.path().join("app.json"));
    state.prepare();
    state
}

/// The application file `path`, opened with the session saved beside it.
pub fn open_with_session(path: &Path) -> AppState {
    let mut state = AppState::open_with_session(path, &[]);
    state.prepare();
    state
}

/// `count` persons, numbered, as the text of a `personnes.json`.
pub fn numbered_persons(count: usize) -> String {
    let persons: Vec<String> = (0..count)
        .map(|i| {
            format!(
                r#"{{ "nom": "Nom {i}", "prenom": "Prénom {i}", "date_naissance": "1985-03-12",
                     "nombre_enfants": {}, "taille": 1.7, "contact_autorise": true,
                     "situation": "MARIE", "inscription": "2024-01-15T09:30:00Z" }}"#,
                i % 4
            )
        })
        .collect();
    format!("[{}]", persons.join(",\n"))
}

/// In-memory log output shared between the subscriber and the test.
#[derive(Clone, Default)]
pub struct SharedBuffer(std::sync::Arc<Mutex<Vec<u8>>>);

impl SharedBuffer {
    /// What was written, as text.
    pub fn text(&self) -> String {
        let bytes = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        String::from_utf8(bytes).expect("UTF-8")
    }
}

impl std::io::Write for SharedBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs `f` with a subscriber that captures the log at every level, `trace` included, and
/// returns its result and the log. The caller holds [`lock_log_tests`].
pub fn capture_log<R>(f: impl FnOnce() -> R) -> (R, String) {
    install_global_subscriber();
    let buffer = SharedBuffer::default();
    let writer = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .finish();
    let result = tracing::subscriber::with_default(subscriber, || {
        // `tracing` caches the interest of each call site, and recomputes it when a subscriber is
        // created. A call site that a parallel test, without subscriber, was registering at that
        // moment may keep "no interest": recomputed again here, with this subscriber in place.
        tracing::callsite::rebuild_interest_cache();
        f()
    });
    (result, buffer.text())
}

/// A copy of the application of `test-data/annuaire` in a temporary folder: the tests that
/// write a session state file never write in `test-data/`.
pub fn directory_copy() -> TempDir {
    directory_with(
        &test_file("annuaire/app.json"),
        &test_file("annuaire/personnes.json"),
    )
}

/// Copies the icons of the directory (`test-data/annuaire/icons/`) into `dir/icons`, beside an
/// `app.json` of the directory written there: an icon missing prevents the opening.
pub fn copy_icons(dir: &Path) {
    ortelia_service::copy_files(&test_data().join("annuaire/icons"), &dir.join("icons"));
}

/// The entries of a menu, as lines: a menu by its label, then its entries indented by two
/// spaces; an action by its label and the text of its shortcut between parentheses; a
/// separator `---`; a language by its name, `*` after the current one. An entry greyed out ends
/// with ` [off]`.
pub fn outline(nodes: &[MenuNode<'_>]) -> Vec<String> {
    let mut lines = Vec::new();
    add_outline(nodes, "", &mut lines);
    lines
}

fn add_outline(nodes: &[MenuNode<'_>], indent: &str, lines: &mut Vec<String>) {
    let off = |enabled: bool| if enabled { "" } else { " [off]" };
    for node in nodes {
        match node {
            MenuNode::Menu {
                label,
                enabled,
                entries,
                ..
            } => {
                lines.push(format!("{indent}{label}{}", off(*enabled)));
                add_outline(entries, &format!("{indent}  "), lines);
            }
            MenuNode::Item {
                label,
                shortcut,
                enabled,
                checked,
                ..
            } => {
                let shortcut = shortcut.map(|s| format!(" ({s})")).unwrap_or_default();
                // A check box: `[x]` checked, `[ ]` not.
                let check = match checked {
                    Some(true) => " [x]",
                    Some(false) => " [ ]",
                    None => "",
                };
                lines.push(format!("{indent}{label}{shortcut}{check}{}", off(*enabled)));
            }
            MenuNode::Separator => lines.push(format!("{indent}---")),
            MenuNode::Choice {
                name,
                selected,
                enabled,
                ..
            } => {
                let current = if *selected { " *" } else { "" };
                lines.push(format!("{indent}{name}{current}{}", off(*enabled)));
            }
        }
    }
}

/// The entry of `nodes`, submenus included, whose label is `label`.
pub fn entry<'a, 'n>(nodes: &'n [MenuNode<'a>], label: &str) -> Option<&'n MenuNode<'a>> {
    nodes.iter().find_map(|node| match node {
        MenuNode::Item { label: l, .. } if *l == label => Some(node),
        MenuNode::Choice { name, .. } if name == label => Some(node),
        MenuNode::Menu {
            label: l, entries, ..
        } => {
            if *l == label {
                Some(node)
            } else {
                entry(entries, label)
            }
        }
        _ => None,
    })
}

/// The intent of the entry `label` of `nodes`, submenus included.
pub fn entry_intent(nodes: &[MenuNode<'_>], label: &str) -> Intent {
    match entry(nodes, label) {
        Some(MenuNode::Item { intent, .. } | MenuNode::Choice { intent, .. }) => intent.clone(),
        other => panic!("no entry {label}: {other:?}"),
    }
}

/// The widget of the view `id` of `app`, an `app.json`, wherever it is in the window.
pub fn widget_of<'a>(app: &'a mut serde_json::Value, id: &str) -> &'a mut serde_json::Value {
    fn find<'a>(node: &'a mut serde_json::Value, id: &str) -> Option<&'a mut serde_json::Value> {
        if node["_type_"] == "View" && node["id"] == id {
            return Some(&mut node["widget"]);
        }
        node.get_mut("children")?
            .as_array_mut()?
            .iter_mut()
            .find_map(|child| find(child, id))
    }
    find(&mut app["window"]["content"], id).expect("view")
}

/// The names of the files of a folder, sorted.
pub(crate) fn file_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read the folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}
