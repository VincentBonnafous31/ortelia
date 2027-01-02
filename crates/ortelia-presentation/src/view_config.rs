//! The configuration of a view in its place, in design mode (specification `view-configuration`):
//! the band of each view, whose button turns the view over, and the settings shown instead of it.
//!
//! A setting that the user did not touch is `None` in the [`Draft`]: what is shown is then the
//! setting of the configuration, else a proposal. Everything shown is computed again after each
//! intent ([`AppState::refresh_view_configs`]), so it follows what changes elsewhere, and Apply
//! writes only what differs from the configuration ([`Plan`]), in one transaction.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ortelia_config::{
    AppFile, ChartWidget, CheckedApp, Content, FilledBy, FormWidget, Shortcut, TableWidget,
    TreeWidget, ViewData, ViewDef, Widget,
};
use ortelia_model::document::Edit;
use ortelia_model::metamodel::{AttrId, BuiltinModel, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Position, Store, StoreError};
use ortelia_model::value::{Value, parse_canonical};
use ortelia_service::app::AppContext;
use ortelia_service::fs::same_file;

use crate::layout_editor::{Arrangement, EditedWindow};
use crate::menu_entries::remove_entries;
use crate::sources::{same_name, written_path};
use crate::state::OpenedApp;
use crate::texts::{Catalog, Message, TextLanguage, ViewText};
use crate::{AppState, ArrangeIntent, configuration, object_at_path, session};
use actions::{ActionsPlan, BoxChange, ClassObjects};
use chart::ChartPlan;

mod actions;
mod chart;

pub use actions::{ActionBox, ActionKey, ActionLine, ActionPlace};

/// What a view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewKind {
    Table,
    Tree,
    Form,
    Chart,
    Empty,
}

impl ViewKind {
    fn of(widget: &Widget) -> ViewKind {
        match widget {
            Widget::Table(_) => ViewKind::Table,
            Widget::Tree(_) => ViewKind::Tree,
            Widget::Form(_) => ViewKind::Form,
            Widget::Chart(_) => ViewKind::Chart,
            Widget::Empty(_) => ViewKind::Empty,
        }
    }

    /// The class of the widget in the model of `app.json`.
    fn class_name(self) -> &'static str {
        match self {
            ViewKind::Table => "Table",
            ViewKind::Tree => "Tree",
            ViewKind::Form => "Form",
            ViewKind::Chart => "Chart",
            ViewKind::Empty => "Empty",
        }
    }

    fn has_data(self) -> bool {
        self.shows_list() || self == ViewKind::Tree
    }

    /// `true` if its data are a list, from the root or from an object received.
    fn shows_list(self) -> bool {
        matches!(self, ViewKind::Table | ViewKind::Chart)
    }

    /// `true` if the widget sends its selection. A form has none: it sends the objects opened
    /// from its tables, only if it was asked to.
    fn sends(self) -> bool {
        matches!(self, ViewKind::Table | ViewKind::Tree | ViewKind::Chart)
    }
}

/// The file of data that no source fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFile {
    New,
    Existing,
    None,
}

/// With whom a view shares its selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SharedWith {
    Nobody,
    /// The channels declared, which none of the other choices describes.
    Unchanged,
    /// The views that use this channel.
    Channel(String),
    /// A view without channel.
    View(String),
}

/// The data of a table, of a tree or of a chart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataPath {
    /// The class of the object received from which the path starts; `None` for the root.
    pub(crate) from: Option<String>,
    pub(crate) path: String,
}

impl DataPath {
    fn new(from: Option<ClassId>, path: &str, model: &Model) -> DataPath {
        DataPath {
            from: from.map(|class| model.class_name(class).into_owned()),
            path: path.to_owned(),
        }
    }

    fn of(data: &ViewData, model: &Model) -> DataPath {
        DataPath::new(data.from, &data.path, model)
    }
}

/// A path from the root.
impl From<&str> for DataPath {
    fn from(path: &str) -> DataPath {
        DataPath {
            from: None,
            path: path.to_owned(),
        }
    }
}

/// An element above the rows of a tree or of a table, or above a chart: a button, or the filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewButton {
    ExpandAll,
    CollapseAll,
    Filter,
    Follow,
}

impl ViewButton {
    /// Those that a view of the kind `kind` can have.
    fn of(kind: ViewKind) -> &'static [ViewButton] {
        match kind {
            ViewKind::Tree => &[
                ViewButton::ExpandAll,
                ViewButton::CollapseAll,
                ViewButton::Filter,
                ViewButton::Follow,
            ],
            ViewKind::Table | ViewKind::Chart => &[ViewButton::Follow],
            ViewKind::Form | ViewKind::Empty => &[],
        }
    }

    /// Its attribute in the model of `app.json`.
    fn key(self) -> &'static str {
        match self {
            ViewButton::ExpandAll => "expandAll",
            ViewButton::CollapseAll => "collapseAll",
            ViewButton::Filter => "filter",
            ViewButton::Follow => "followSelection",
        }
    }

    fn name(self) -> Message<'static> {
        match self {
            ViewButton::ExpandAll => Message::ExpandAll,
            ViewButton::CollapseAll => Message::CollapseAll,
            ViewButton::Filter => Message::FilterHint,
            ViewButton::Follow => Message::FollowSelection,
        }
    }

    fn is_declared(self, widget: &Widget) -> bool {
        match (widget, self) {
            (Widget::Tree(tree), ViewButton::ExpandAll) => tree.expand_all,
            (Widget::Tree(tree), ViewButton::CollapseAll) => tree.collapse_all,
            (Widget::Tree(tree), ViewButton::Filter) => tree.filter,
            (Widget::Tree(tree), ViewButton::Follow) => tree.follow_selection.is_some(),
            (Widget::Table(table), ViewButton::Follow) => table.follow_selection.is_some(),
            (Widget::Chart(chart), ViewButton::Follow) => chart.follow_selection.is_some(),
            _ => false,
        }
    }
}

/// The box of a button of a tree, of a table or of a chart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewButtonBox {
    pub button: ViewButton,
    pub label: String,
    pub is_checked: bool,
    /// Why it cannot be checked: greyed out.
    pub refused: Option<String>,
    /// The widget declares it.
    is_declared: bool,
}

/// A gesture on the band or on the configuration of a view.
#[derive(Debug, Clone, PartialEq)]
pub enum ViewConfigIntent {
    /// Shows the configuration instead of the view, or the view again.
    Flip,
    Kind(ViewKind),
    Data(DataPath),
    File(DataFile),
    /// The name typed for a new file.
    FileName(String),
    /// Asks for an existing file.
    ChooseFile,
    Selection(SharedWith),
    /// The identifier typed.
    Id(String),
    /// Checks or unchecks the box of a button of a table, of a tree or of a chart.
    Button {
        button: ViewButton,
        is_checked: bool,
    },
    /// Checks or unchecks the box of an action at a place.
    Action {
        action: ActionKey,
        place: ActionPlace,
        is_checked: bool,
    },
    Apply,
    Cancel,
    /// Shows the view in the window of design.
    ConfigureAll,
}

/// The texts that never change, in the current language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ViewConfigTexts {
    pub kind: String,
    pub data: String,
    pub file: String,
    pub selection: String,
    pub id: String,
    pub buttons: String,
    pub actions: String,
    pub toolbar: String,
    pub menu: String,
    pub configure_all: String,
    show: String,
    hide: String,
}

impl ViewConfigTexts {
    pub(crate) fn new(catalog: &Catalog, language: TextLanguage) -> ViewConfigTexts {
        let text = |text| catalog.text(language, &Message::View(text));
        ViewConfigTexts {
            kind: text(ViewText::Kind),
            data: text(ViewText::Data),
            file: text(ViewText::File),
            selection: text(ViewText::Selection),
            id: text(ViewText::Id),
            buttons: text(ViewText::Buttons),
            actions: text(ViewText::Actions),
            toolbar: text(ViewText::Toolbar),
            menu: text(ViewText::Menu),
            configure_all: text(ViewText::All),
            show: text(ViewText::Show),
            hide: text(ViewText::Hide),
        }
    }
}

/// One of the answers of a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice<T> {
    pub value: T,
    pub label: String,
    /// Why it cannot be chosen: greyed out.
    pub refused: Option<String>,
}

impl<T> Choice<T> {
    fn new(value: T, label: String) -> Choice<T> {
        Choice {
            value,
            label,
            refused: None,
        }
    }
}

/// A list of answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choices<T> {
    pub choices: Vec<Choice<T>>,
    /// The answer chosen: one of `choices`, or one that is no longer possible.
    pub selected: T,
    pub selected_label: String,
}

impl<T: PartialEq> Choices<T> {
    /// `gone` names `selected` if it is not one of `choices`.
    fn new(choices: Vec<Choice<T>>, selected: T, gone: &str) -> Choices<T> {
        let label = (choices.iter()).find_map(|c| (c.value == selected).then(|| c.label.clone()));
        Choices {
            choices,
            selected,
            selected_label: label.unwrap_or_else(|| gone.to_owned()),
        }
    }

    fn has(&self, value: &T) -> bool {
        self.choices.iter().any(|choice| choice.value == *value)
    }
}

/// The file of the data, asked or named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileSetting {
    /// A source fills them already.
    Filled(String),
    Asked {
        kind: Choices<DataFile>,
        /// The name of the new file.
        name: String,
        /// The name of the existing file, or that none is chosen.
        chosen: String,
    },
}

/// The settings of a view, as they are shown.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewSettings {
    pub kind: Choices<ViewKind>,
    /// `None` for a view without data, or whose data do not change.
    pub data: Option<Choices<DataPath>>,
    /// The data of a table of the problems.
    pub fixed_data: Option<String>,
    pub file: Option<FileSetting>,
    pub selection: Option<Choices<SharedWith>>,
    pub id: String,
    /// The buttons of a table, of a tree or of a chart; none for another kind.
    pub buttons: Vec<ViewButtonBox>,
    /// The actions that the view may propose.
    pub actions: Vec<ActionLine>,
    /// The boxes of `actions` that differ from the configuration.
    changed_boxes: Vec<BoxChange>,
    /// What applying takes away from the view.
    pub lost: Vec<String>,
    /// Why a setting is refused.
    refused: Option<String>,
    plan: Plan,
}

/// The band of a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewBand<'a> {
    /// The identifier of the view, followed by `*` if it has settings in progress.
    pub title: String,
    /// The view shows its configuration.
    pub is_flipped: bool,
    /// What its button does.
    pub button: &'a str,
}

/// The configuration of a view that shows it.
#[derive(Debug, Clone, Copy)]
pub struct ViewConfigRef<'a> {
    pub settings: &'a ViewSettings,
    /// Why Apply is greyed out; `None` too when nothing changes.
    pub refusal: Option<&'a str>,
    pub can_apply: bool,
    pub can_configure_all: bool,
}

/// The settings that the user changed.
#[derive(Debug, Clone, Default, PartialEq)]
struct Draft {
    kind: Option<ViewKind>,
    data: Option<DataPath>,
    file: Option<DataFile>,
    file_name: Option<String>,
    existing: Option<PathBuf>,
    selection: Option<SharedWith>,
    id: Option<String>,
    buttons: Vec<(ViewButton, bool)>,
    actions: Vec<BoxChange>,
}

impl Draft {
    /// The data changed: their file and their actions are other questions.
    fn forget_data(&mut self) {
        self.data = None;
        self.actions.clear();
        self.file = None;
        self.file_name = None;
        self.existing = None;
    }
}

/// The views turned over, or that have settings in progress, by their object in the document of
/// the configuration edited: a view renamed or moved keeps its settings.
pub(crate) type ViewStates = HashMap<ObjectId, ViewState>;

#[derive(Debug, Default)]
pub(crate) struct ViewState {
    /// The identifier of the view in the main window.
    id: String,
    is_flipped: bool,
    draft: Draft,
    /// `None` until the main window shows the view.
    settings: Option<ViewSettings>,
}

impl ViewState {
    /// `true` if settings are in progress. The box of a button greyed out is kept in case it can be
    /// checked again, but changes nothing meanwhile.
    fn is_changed(&self) -> bool {
        // Every setting, so that a new one is counted too.
        let Draft {
            kind,
            data,
            file,
            file_name,
            existing,
            selection,
            id,
            buttons,
            actions,
        } = &self.draft;
        let is_refused = |button: ViewButton| {
            (self.settings.iter().flat_map(|settings| &settings.buttons))
                .any(|shown| shown.button == button && shown.refused.is_some())
        };
        kind.is_some()
            || data.is_some()
            || file.is_some()
            || file_name.is_some()
            || existing.is_some()
            || selection.is_some()
            || id.is_some()
            || !actions.is_empty()
            || buttons.iter().any(|&(button, _)| !is_refused(button))
    }

    /// That of a view just added.
    pub(crate) fn flipped() -> ViewState {
        ViewState {
            is_flipped: true,
            ..ViewState::default()
        }
    }
}

/// The channels of a widget.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Links {
    send: Option<String>,
    receive: Vec<String>,
}

impl Links {
    fn of(widget: &Widget) -> Links {
        Links {
            send: widget.send().map(str::to_owned),
            receive: widget.receive().to_vec(),
        }
    }

    /// Those of a widget that shares its selection on `channel`: it sends, receives, or both.
    fn shared(channel: &str, sends: bool, receives: bool) -> Links {
        Links {
            send: sends.then(|| channel.to_owned()),
            receive: receives.then(|| channel.to_owned()).into_iter().collect(),
        }
    }

    fn uses(&self, channel: &str) -> bool {
        self.channels().any(|used| used == channel)
    }

    fn channels(&self) -> impl Iterator<Item = &str> {
        (self.send.iter()).chain(&self.receive).map(String::as_str)
    }

    fn is_empty(&self) -> bool {
        self.channels().next().is_none()
    }
}

/// What Apply writes: only what differs from the configuration.
#[derive(Debug, Clone, Default, PartialEq)]
struct Plan {
    /// Another kind: a new widget.
    kind: Option<ViewKind>,
    data: Option<DataPath>,
    /// What a chart draws of these data.
    chart: Option<ChartPlan>,
    id: Option<String>,
    source: Option<NewSource>,
    links: Option<Links>,
    /// The channel to declare, and the view without channel that uses it too, with its channels.
    partner: Option<(String, String, Links)>,
    /// The channels that no view uses any more.
    unused: Vec<String>,
    /// The buttons to add, or to take away.
    buttons: Vec<(ViewButton, bool)>,
    /// The actions to take away from the toolbar and from the menu, which the new data refuse.
    lost_actions: Vec<String>,
    /// The actions to create and to cite.
    actions: ActionsPlan,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NewSource {
    pub(crate) id: String,
    pub(crate) file: String,
    pub(crate) target: String,
}

/// The file of the data of a view, as it is asked.
struct FileAnswer {
    setting: FileSetting,
    source: Option<NewSource>,
    /// Why this file cannot be that of the data.
    refused: Option<String>,
}

// --- What is shown ---

/// The views and the identifiers declared.
#[derive(Default)]
struct Declared<'a> {
    /// Those of the main window.
    views: Vec<&'a ViewDef>,
    /// Those of the other windows, which the design mode does not configure.
    elsewhere: Vec<&'a ViewDef>,
    /// Those of the contents of all the windows.
    ids: Vec<&'a str>,
}

impl<'a> Declared<'a> {
    fn of(file: &'a AppFile) -> Declared<'a> {
        let mut declared = Declared::default();
        for window in &file.windows {
            window
                .content
                .iter()
                .for_each(|content| declared.add(content));
        }
        declared.elsewhere = std::mem::take(&mut declared.views);
        if let Some(content) = &file.window.content {
            declared.add(content);
        }
        declared
    }

    fn add(&mut self, content: &'a Content) {
        self.ids.push(content.id());
        if let Content::View(view) = content {
            self.views.push(view);
        }
        content.children().iter().for_each(|child| self.add(child));
    }
}

/// The views declared around `view`: those of its container, then those of the container around it…
fn around<'a>(content: &'a Content, view: &str) -> Option<Vec<Vec<&'a str>>> {
    if let Content::View(found) = content {
        return (found.id == view).then(Vec::new);
    }
    let mut levels = (content.children().iter()).find_map(|child| around(child, view))?;
    let mut declared = Declared::default();
    declared.add(content);
    levels.push(declared.views.iter().map(|v| v.id.as_str()).collect());
    Some(levels)
}

fn is_problems(widget: &Widget) -> bool {
    matches!(widget, Widget::Table(table) if table.document.is_some())
}

/// The data that the widget declares.
fn data_of(widget: &Widget, model: &Model) -> Option<DataPath> {
    // The name that the list of the data gives to the class.
    let of_list = |from: &Option<String>, data: &str| {
        let from = (from.as_deref()).and_then(|name| model.class_id(name));
        Some(DataPath::new(from, data, model))
    };
    match widget {
        Widget::Table(table) if table.document.is_none() => of_list(&table.from, &table.data),
        Widget::Chart(chart) => of_list(&chart.from, &chart.data),
        Widget::Tree(tree) => Some(DataPath::from(tree.data.as_str())),
        _ => None,
    }
}

/// `stem`, else `stem-2`, `stem-3`…: the first that is not taken.
pub(crate) fn free_name(stem: &str, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(stem) {
        return stem.to_owned();
    }
    (2..)
        .map(|number| format!("{stem}-{number}"))
        .find(|name| !is_taken(name))
        .expect("a free number")
}

/// The name of a new file: `.json` added if it is missing. An error if it is not a plain name.
fn json_name(typed: &str) -> Result<String, ViewText<'static>> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(ViewText::FileNameEmpty);
    }
    // Refused by Windows, or a path: refused everywhere, since an application is copied from a
    // system to another.
    if typed.contains(|c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c)) {
        return Err(ViewText::FileNameInvalid);
    }
    if typed.to_lowercase().ends_with(".json") {
        Ok(typed.to_owned())
    } else {
        Ok(format!("{typed}.json"))
    }
}

/// `true` if the application of `context` reads or writes the file `path`, which may not exist
/// yet; `app_file` is the `app.json` whose session state is kept beside it.
pub(crate) fn is_cited(context: &AppContext, app_file: &Path, path: &Path) -> bool {
    let sources = (context.sources().iter())
        .flat_map(|source| [source.location.clone(), source.default_file.clone()])
        .flatten();
    let cited: Vec<PathBuf> = [app_file.to_owned(), session::file_for(app_file)]
        .into_iter()
        .chain(context.model_file())
        .chain(sources)
        .collect();
    // Resolving the paths is slow: only for a file that exists, which may have two names.
    cited.iter().any(|cited| same_name(cited, path))
        || (path.symlink_metadata().is_ok() && cited.iter().any(|cited| same_file(cited, path)))
}

/// What the settings of a view are computed from.
struct Scope<'a> {
    app: &'a OpenedApp,
    checked: &'a CheckedApp,
    file: &'a AppFile,
    declared: Declared<'a>,
    /// The view, as declared.
    view: &'a ViewDef,
    draft: &'a Draft,
    catalog: &'a Catalog,
    language: TextLanguage,
}

impl Scope<'_> {
    fn text(&self, text: ViewText<'_>) -> String {
        self.catalog.text(self.language, &Message::View(text))
    }

    fn base_kind(&self) -> ViewKind {
        ViewKind::of(&self.view.widget)
    }

    /// `true` if the view, as a widget of kind `kind`, sends on the channel it shares: a form keeps
    /// the channel that it declares, and gets none otherwise.
    fn sends(&self, kind: ViewKind) -> bool {
        kind.sends() || (kind == self.base_kind() && self.view.widget.send().is_some())
    }

    /// The other views of the main window.
    fn others(&self) -> impl Iterator<Item = &ViewDef> {
        (self.declared.views.iter().copied()).filter(|view| view.id != self.view.id)
    }

    /// The other views that use the channel `channel`, in any window.
    fn users<'s>(&'s self, channel: &'s str) -> impl Iterator<Item = &'s ViewDef> {
        let elsewhere = self.declared.elsewhere.iter().copied();
        (self.others().chain(elsewhere)).filter(|view| Links::of(&view.widget).uses(channel))
    }

    fn settings(&self) -> ViewSettings {
        let model = self.app.context.model();
        let mut all = (self.checked.root)
            .map(|root| ViewData::all(model, root))
            .unwrap_or_default();
        let received = ViewData::of_received(model, &all);
        all.extend(ViewData::gathered(model, &all));
        all.extend(received);
        let mut refused = None;
        let mut refuse = |text: String| {
            refused.get_or_insert(text);
        };

        let kind = self.kinds(&all);
        let chosen = kind.choices.iter().find(|c| c.value == kind.selected);
        if let Some(reason) = chosen.and_then(|choice| choice.refused.clone()) {
            refuse(reason);
        }
        let base_kind = self.base_kind();
        let new_kind = (kind.selected != base_kind).then_some(kind.selected);
        let keeps_problems = new_kind.is_none() && is_problems(&self.view.widget);

        let has_data = kind.selected.has_data() && !keeps_problems;
        let data = has_data.then(|| self.data(&all, kind.selected));
        let base_data = data_of(&self.view.widget, model).filter(|_| new_kind.is_none());
        let new_data = (data.as_ref())
            .map(|data| data.selected.clone())
            .filter(|data| Some(data) != base_data.as_ref());
        if data.as_ref().is_some_and(|data| !data.has(&data.selected)) {
            refuse(self.text(ViewText::DataGone));
        }
        let shown = (data.as_ref()).and_then(|data| {
            // The path first: the name of the class is made for each comparison.
            let is_selected = |d: &&ViewData| {
                d.path == data.selected.path && DataPath::of(d, model) == data.selected
            };
            all.iter().find(is_selected)
        });

        let mut source = None;
        let file = shown.and_then(|data| {
            let answer = self.file(data, kind.selected, new_data.is_some())?;
            source = answer.source;
            if let Some(reason) = answer.refused {
                refuse(reason);
            }
            Some(answer.setting)
        });

        let base_links = Links::of(&self.view.widget);
        let selection = (kind.selected != ViewKind::Empty).then(|| self.selection(kind.selected));
        let mut partner = None;
        let links = match selection.as_ref().map(|selection| &selection.selected) {
            None | Some(SharedWith::Nobody) => Links::default(),
            Some(SharedWith::Unchanged) => Links {
                send: (base_links.send.clone()).filter(|_| self.sends(kind.selected)),
                receive: base_links.receive.clone(),
            },
            Some(SharedWith::Channel(channel)) => {
                Links::shared(channel, self.sends(kind.selected), !keeps_problems)
            }
            Some(SharedWith::View(view)) => {
                let is_taken = |id: &str| self.file.channels.iter().any(|c| c.id == id);
                let channel = free_name("selection", is_taken);
                let other = self.others().find(|other| other.id == *view);
                let other_sends = other.is_some_and(|v| ViewKind::of(&v.widget).sends());
                let links = Links::shared(&channel, self.sends(kind.selected), !keeps_problems);
                let others = Links::shared(&channel, other_sends, true);
                partner = Some((channel, view.clone(), others));
                links
            }
        };
        if selection.as_ref().is_some_and(|s| !s.has(&s.selected)) {
            refuse(self.text(ViewText::SelectionGone));
        }
        let is_received = (data.as_ref()).is_some_and(|data| data.selected.from.is_some());
        if is_received && links.receive.is_empty() {
            refuse(self.text(ViewText::DataNotReceived));
        }
        let is_unused =
            |channel: &str| !links.uses(channel) && self.users(channel).next().is_none();
        let mut unused: Vec<String> = Vec::new();
        for channel in base_links.channels().filter(|c| is_unused(c)) {
            if !unused.iter().any(|known| known == channel) {
                unused.push(channel.to_owned());
            }
        }
        // A new widget declares nothing.
        let is_declared =
            |button: ViewButton| new_kind.is_none() && button.is_declared(&self.view.widget);
        let forgets_follow = is_declared(ViewButton::Follow) && links.receive.is_empty();
        let buttons = if keeps_problems {
            Vec::new()
        } else {
            self.buttons(kind.selected, is_declared, !links.receive.is_empty())
        };
        let changed_buttons = (buttons.iter())
            .filter(|shown| shown.is_checked != shown.is_declared)
            .map(|shown| (shown.button, shown.is_checked))
            .collect();

        let id = self.id(
            kind.selected,
            data.as_ref().map(|data| data.selected.path.as_str()),
        );
        let written_id = id.trim();
        if written_id.is_empty() {
            refuse(self.text(ViewText::IdEmpty));
        } else if self.is_id_taken(written_id) {
            refuse(self.text(ViewText::IdTaken { id: written_id }));
        }

        let lost_actions = match (shown, &new_data, new_kind) {
            (Some(data), Some(_), None) if data.is_list => self.actions_lost(data),
            _ => Vec::new(),
        };
        let changes = new_kind.is_some() || new_data.is_some();
        let mut lost = self.lost(new_kind.is_some(), changes, forgets_follow, &lost_actions);
        // The source added begins its branch again.
        if source.is_some() && shown.is_some_and(|data| self.holds_objects(data)) {
            lost.push(self.text(ViewText::LostObjects));
        }
        let answer = if keeps_problems {
            actions::ActionsAnswer::default()
        } else {
            self.actions(kind.selected, new_kind.is_some(), shown, &lost_actions)
        };
        if let Some(reason) = answer.refused {
            refuse(reason);
        }
        let plan = Plan {
            kind: new_kind,
            chart: shown
                .filter(|_| changes && kind.selected == ViewKind::Chart)
                .and_then(|data| ChartPlan::new(model, data)),
            data: new_data,
            id: (written_id != self.view.id).then(|| written_id.to_owned()),
            source,
            links: (new_kind.is_some() || links != base_links).then_some(links),
            partner,
            unused,
            buttons: changed_buttons,
            lost_actions: (lost_actions.iter())
                .map(|&index| self.checked.actions[index].id.clone())
                .collect(),
            actions: answer.plan,
        };
        ViewSettings {
            kind,
            data,
            fixed_data: keeps_problems
                .then(|| (self.catalog).text(self.language, &Message::ValidationTitle)),
            file,
            selection,
            id,
            buttons,
            actions: answer.lines,
            changed_boxes: answer.changes,
            lost,
            refused,
            plan,
        }
    }

    fn kinds(&self, all: &[ViewData]) -> Choices<ViewKind> {
        let base = self.base_kind();
        let is_from_root = |data: &ViewData| data.is_list && data.from.is_none();
        let refusal = |kind: ViewKind| {
            if kind == base || !kind.has_data() {
                None
            } else if self.checked.root.is_none() {
                Some(self.text(ViewText::NoRoot))
            } else if kind == ViewKind::Table && !all.iter().any(is_from_root) {
                Some(self.text(ViewText::NoList))
            } else if kind == ViewKind::Chart && self.offered(kind, all).is_empty() {
                Some(self.text(ViewText::NoChart))
            } else {
                None
            }
        };
        let choices: Vec<Choice<ViewKind>> = [
            (ViewKind::Table, ViewText::Table),
            (ViewKind::Tree, ViewText::Tree),
            (ViewKind::Form, ViewText::Form),
            (ViewKind::Chart, ViewText::Chart),
            (ViewKind::Empty, ViewText::Empty),
        ]
        .into_iter()
        .map(|(kind, text)| Choice {
            refused: refusal(kind),
            ..Choice::new(kind, self.text(text))
        })
        .collect();
        let proposed = if base == ViewKind::Empty && choices[0].refused.is_none() {
            ViewKind::Table
        } else {
            base
        };
        Choices::new(choices, self.draft.kind.unwrap_or(proposed), "")
    }

    /// The data that a view of the kind `kind` can show, among `all`: those of the root first, or
    /// the likeliest first for a chart.
    fn offered(&self, kind: ViewKind, all: &[ViewData]) -> Vec<ViewData> {
        if kind == ViewKind::Chart {
            return ViewData::of_charts(self.app.context.model(), all);
        }
        (all.iter().filter(|data| data.is_list == kind.shows_list()))
            .cloned()
            .collect()
    }

    fn data(&self, all: &[ViewData], kind: ViewKind) -> Choices<DataPath> {
        let model = self.app.context.model();
        let offered = self.offered(kind, all);
        let mut choices: Vec<Choice<DataPath>> = (offered.iter())
            .map(|data| {
                let value = DataPath::of(data, model);
                let label = format!("{} ({})", data.path, model.class_name(data.class));
                let label = self.data_label(&value, label);
                Choice::new(value, label)
            })
            .collect();
        let base = data_of(&self.view.widget, model).filter(|_| self.base_kind() == kind);
        let proposed = match base {
            Some(data) => {
                // Beyond the paths listed.
                if !choices.iter().any(|choice| choice.value == data) {
                    let label = self.data_label(&data, data.path.clone());
                    choices.push(Choice::new(data.clone(), label));
                }
                data
            }
            None => {
                let shown: Vec<DataPath> = (self.others())
                    .filter(|view| ViewKind::of(&view.widget) == kind)
                    .filter_map(|view| data_of(&view.widget, model))
                    .collect();
                // The first list that no view shows; those gathered, or of an object received,
                // only without list from the root, but for a chart.
                let first = (offered.iter())
                    .filter(|data| {
                        kind == ViewKind::Chart || (data.from.is_none() && !data.is_gathered(model))
                    })
                    .map(|data| DataPath::of(data, model))
                    .find(|data| !shown.contains(data));
                first
                    .or_else(|| choices.first().map(|choice| choice.value.clone()))
                    .unwrap_or_else(|| DataPath::from(""))
            }
        };
        let selected = self.draft.data.clone().unwrap_or(proposed);
        let gone = self.data_label(&selected, selected.path.clone());
        Choices::new(choices, selected, &gone)
    }

    /// The label of `data`, whose path is shown as `path`.
    fn data_label(&self, data: &DataPath, path: String) -> String {
        match &data.from {
            Some(class) => {
                let data = &path;
                self.text(ViewText::DataOfSelected { class, data })
            }
            None => path,
        }
    }

    /// The last segment of the path of `data`, or the class of the root.
    fn name_of(&self, data: &ViewData) -> String {
        let model = self.app.context.model();
        match data.refs.last() {
            Some(&reference) => model.reference(reference).name().to_owned(),
            None => model.class(data.class).name().to_owned(),
        }
    }

    /// The file of `data`, and the source to add, or why it cannot be. `None` if there is
    /// nothing to ask nor to say.
    fn file(&self, data: &ViewData, kind: ViewKind, is_new: bool) -> Option<FileAnswer> {
        match (self.checked).filled_by(self.app.context.model(), data) {
            FilledBy::Source(source) => {
                let text = self.text(ViewText::Source { source });
                return Some(FileAnswer {
                    setting: FileSetting::Filled(text),
                    source: None,
                    refused: None,
                });
            }
            FilledBy::Nothing => return None,
            FilledBy::Addable => {}
        }
        let folder = self.app.context.folder();
        let existing =
            (self.draft.existing.as_ref()).map(|path| (path, written_path(path, folder)));
        let stem = self.name_of(data);
        let proposed = if is_new && kind == ViewKind::Table {
            DataFile::New
        } else {
            DataFile::None
        };
        let choices = [
            (DataFile::New, ViewText::NewFile),
            (DataFile::Existing, ViewText::ExistingFile),
            (DataFile::None, ViewText::NoFile),
        ]
        .map(|(value, text)| Choice::new(value, self.text(text)));
        let selected = self.draft.file.unwrap_or(proposed);
        let name = self.draft.file_name.clone().unwrap_or_else(|| {
            let is_taken = |stem: &str| self.file_refusal(&format!("{stem}.json")).is_some();
            format!("{}.json", free_name(&stem, is_taken))
        });
        let file = match selected {
            DataFile::None => Ok(None),
            DataFile::New => match json_name(&name) {
                Err(reason) => Err(self.text(reason)),
                Ok(name) => match self.file_refusal(&name) {
                    Some(reason) => Err(reason),
                    None => Ok(Some(name)),
                },
            },
            DataFile::Existing => match &existing {
                None => Err(self.text(ViewText::FileMissing)),
                Some((path, file)) if self.is_cited(path) => {
                    Err(self.text(ViewText::FileCited { file }))
                }
                Some((_, file)) => Ok(Some(file.clone())),
            },
        };
        let is_id_taken = |id: &str| self.file.sources.iter().any(|source| source.id() == id);
        let (file, refused) = match file {
            Ok(file) => (file, None),
            Err(reason) => (None, Some(reason)),
        };
        let source = file.map(|file| NewSource {
            id: free_name(&stem, is_id_taken),
            file,
            target: data.path.clone(),
        });
        let chosen = existing.map(|(_, file)| file);
        let chosen = chosen.unwrap_or_else(|| self.text(ViewText::NoFileChosen));
        let setting = FileSetting::Asked {
            kind: Choices::new(choices.into(), selected, ""),
            name,
            chosen,
        };
        Some(FileAnswer {
            setting,
            source,
            refused,
        })
    }

    /// Why the file `name` of the folder of the application cannot be a new one.
    fn file_refusal(&self, name: &str) -> Option<String> {
        let path = self.app.context.folder().join(name);
        if self.is_cited(&path) {
            Some(self.text(ViewText::FileCited { file: name }))
        } else if path.symlink_metadata().is_ok() {
            Some(self.text(ViewText::FileExists { file: name }))
        } else {
            None
        }
    }

    fn is_cited(&self, path: &Path) -> bool {
        let context = &self.app.context;
        is_cited(context, context.app_file(), path)
    }

    /// With whom a view of the kind `kind` can share its selection.
    fn selection(&self, kind: ViewKind) -> Choices<SharedWith> {
        let shared = |views: &[&str]| {
            let views = &views.join(", ");
            self.text(ViewText::Shared { views })
        };
        let mut choices = vec![Choice::new(SharedWith::Nobody, self.text(ViewText::Apart))];
        // The views of each choice, in the same order.
        let mut members: Vec<Vec<&str>> = vec![Vec::new()];
        for channel in &self.file.channels {
            let users: Vec<&str> = (self.users(&channel.id))
                .map(|view| view.id.as_str())
                .collect();
            if !users.is_empty() {
                let value = SharedWith::Channel(channel.id.clone());
                choices.push(Choice::new(value, shared(&users)));
                members.push(users);
            }
        }
        for view in self.others() {
            let other = ViewKind::of(&view.widget);
            let can_share = other != ViewKind::Empty
                && !is_problems(&view.widget)
                && (kind.sends() || other.sends());
            if can_share && Links::of(&view.widget).is_empty() {
                let value = SharedWith::View(view.id.clone());
                choices.push(Choice::new(value, shared(&[&view.id])));
                members.push(vec![&view.id]);
            }
        }

        let base = Links::of(&self.view.widget);
        let base_kind = self.base_kind();
        let proposed = if base_kind == ViewKind::Empty {
            let levels = (self.file.window.content.as_ref())
                .and_then(|content| around(content, &self.view.id))
                .unwrap_or_default();
            (levels.iter())
                .find_map(|level| {
                    let near = |views: &Vec<&str>| views.iter().any(|view| level.contains(view));
                    members.iter().position(near)
                })
                .map_or(SharedWith::Nobody, |index| choices[index].value.clone())
        } else if base.is_empty() {
            SharedWith::Nobody
        } else {
            // A group, joined in both ways.
            let problems = is_problems(&self.view.widget);
            let group = choices.iter().find(|choice| {
                matches!(&choice.value, SharedWith::Channel(channel)
                    if base == Links::shared(channel, self.sends(base_kind), !problems))
            });
            match group {
                Some(choice) => choice.value.clone(),
                None => {
                    let text = self.text(ViewText::Unchanged);
                    choices.push(Choice::new(SharedWith::Unchanged, text));
                    SharedWith::Unchanged
                }
            }
        };
        let selected = self.draft.selection.clone().unwrap_or(proposed);
        let gone = match &selected {
            SharedWith::View(view) => shared(&[view]),
            _ => self.text(ViewText::SelectionGone),
        };
        Choices::new(choices, selected, &gone)
    }

    /// The boxes of the buttons of a view of the kind `kind`, which receives a selection if
    /// `receives`.
    fn buttons(
        &self,
        kind: ViewKind,
        is_declared: impl Fn(ViewButton) -> bool,
        receives: bool,
    ) -> Vec<ViewButtonBox> {
        (ViewButton::of(kind).iter())
            .map(|&button| {
                let refused = (button == ViewButton::Follow && !receives)
                    .then(|| self.text(ViewText::FollowRefused));
                let changed = self.draft.buttons.iter().find(|(b, _)| *b == button);
                let is_chosen = changed.map_or_else(|| is_declared(button), |&(_, chosen)| chosen);
                ViewButtonBox {
                    button,
                    label: self.catalog.text(self.language, &button.name()),
                    is_checked: is_chosen && refused.is_none(),
                    refused,
                    is_declared: is_declared(button),
                }
            })
            .collect()
    }

    fn is_id_taken(&self, id: &str) -> bool {
        let mut ids = self.declared.ids.iter();
        id != self.view.id && ids.any(|taken| *taken == id)
    }

    /// The identifier typed, else that of the view; for an empty view whose name was given by
    /// Ortelia, one that says what it will show.
    fn id(&self, kind: ViewKind, data: Option<&str>) -> String {
        if let Some(id) = &self.draft.id {
            return id.clone();
        }
        let base = &self.view.id;
        let is_given = [TextLanguage::French, TextLanguage::English]
            .into_iter()
            .any(|language| {
                let prefix = self.catalog.text(language, &Message::NewViewPrefix);
                (base.strip_prefix(&prefix))
                    .and_then(|rest| rest.strip_prefix('-'))
                    .is_some_and(|number| number.parse::<u32>().is_ok())
            });
        if self.base_kind() != ViewKind::Empty || !is_given {
            return base.clone();
        }
        let stem = match kind {
            ViewKind::Table | ViewKind::Chart => {
                let last = data.and_then(|path| path.rsplit('/').next());
                last.unwrap_or_default().to_owned()
            }
            ViewKind::Tree => self.text(ViewText::TreePrefix),
            ViewKind::Form => self.text(ViewText::FormPrefix),
            ViewKind::Empty => String::new(),
        };
        if stem.is_empty() {
            return base.clone();
        }
        free_name(&stem, |id| self.is_id_taken(id))
    }

    /// `true` if something was entered in `data`: an empty object may only be on the way of a
    /// source.
    fn holds_objects(&self, data: &ViewData) -> bool {
        fn is_filled(store: &Store, obj: ObjectId) -> bool {
            let class = store.model().class(store.class_of(obj));
            (class.attributes().iter()).any(|attr| store.get(obj, attr.id()) != Value::Unset)
                || (class.references().iter())
                    .filter(|r| r.is_containment())
                    .any(|r| holds(store, obj, r.id()))
        }
        fn holds(store: &Store, obj: ObjectId, reference: RefId) -> bool {
            let children = store.children(obj, reference);
            let is_list = store.model().reference(reference).is_many();
            children.iter().any(|&c| is_list || is_filled(store, c))
        }
        let document = self.app.context.document();
        let store = document.store();
        match data.refs.split_last() {
            Some((&last, way)) => {
                object_at_path(store, way).is_some_and(|holder| holds(store, holder, last))
            }
            None => is_filled(store, document.root()),
        }
    }

    /// The actions, by their indexes, that the table cannot propose any more with `data`.
    fn actions_lost(&self, data: &ViewData) -> Vec<usize> {
        let mut tables = self.checked.window.table_views().into_iter();
        let table = tables.find(|table| table.id == self.view.id);
        table.map_or_else(Vec::new, |table| {
            (self.checked).actions_lost(self.app.context.model(), table, data)
        })
    }

    /// What applying takes away from the view; `changes`: it has another kind or other data.
    fn lost(
        &self,
        is_new_kind: bool,
        changes: bool,
        forgets_follow: bool,
        actions: &[usize],
    ) -> Vec<String> {
        let mut items: Vec<ViewText<'_>> = Vec::new();
        let mut add = |is_lost: bool, item: ViewText<'static>| {
            if is_lost {
                items.push(item);
            }
        };
        if is_new_kind {
            // Every key, so that a new one is announced too: the data are chosen again, and the
            // channels are those of the selection.
            match &self.view.widget {
                Widget::Empty(_) => {}
                Widget::Table(TableWidget {
                    document,
                    from: _,
                    data: _,
                    send: _,
                    receive: _,
                    follow_selection,
                    toolbar,
                    context_menu,
                    presentations,
                }) => {
                    add(document.is_some(), ViewText::LostProblems);
                    add(!toolbar.is_empty(), ViewText::LostToolbar);
                    add(!context_menu.is_empty(), ViewText::LostMenu);
                    add(presentations.is_some(), ViewText::LostPresentations);
                    add(follow_selection.is_some(), ViewText::LostFollow);
                }
                Widget::Tree(TreeWidget {
                    data: _,
                    expand_levels,
                    send: _,
                    receive: _,
                    follow_selection,
                    expand_all,
                    collapse_all,
                    filter,
                    context_menu,
                    presentations,
                }) => {
                    add(!context_menu.is_empty(), ViewText::LostMenu);
                    add(presentations.is_some(), ViewText::LostPresentations);
                    add(expand_levels.is_some(), ViewText::LostLevels);
                    add(follow_selection.is_some(), ViewText::LostFollow);
                    add(
                        *expand_all || *collapse_all || *filter,
                        ViewText::LostButtons,
                    );
                }
                Widget::Form(FormWidget {
                    class,
                    send: _,
                    receive: _,
                    banner,
                    presentations,
                }) => {
                    add(presentations.is_some(), ViewText::LostPresentations);
                    add(class.is_some(), ViewText::LostClass);
                    add(*banner == Some(false), ViewText::LostBanner);
                }
                // Its series and its thresholds: below, for they are also those of its data.
                Widget::Chart(ChartWidget {
                    from: _,
                    data: _,
                    series: _,
                    gaps: _,
                    thresholds: _,
                    send: _,
                    receive: _,
                    follow_selection,
                }) => add(follow_selection.is_some(), ViewText::LostFollow),
            }
        }
        if changes && let Widget::Chart(chart) = &self.view.widget {
            add(
                !(chart.series.is_empty() && chart.gaps.is_empty()),
                ViewText::LostSeries,
            );
            add(!chart.thresholds.is_empty(), ViewText::LostThresholds);
        }
        add(forgets_follow, ViewText::LostFollow);
        let mut lost = Vec::new();
        if !items.is_empty() {
            let items: Vec<String> = items.into_iter().map(|item| self.text(item)).collect();
            let items = &items.join(", ");
            lost.push(self.text(ViewText::Lost { items }));
        }
        if !actions.is_empty() {
            let labels: Vec<&str> = (actions.iter())
                .map(|&index| self.app.actions[index].label.as_str())
                .collect();
            let actions = &labels.join(", ");
            lost.push(self.text(ViewText::LostActions { actions }));
        }
        lost
    }
}

// --- What Apply writes ---

/// The class `name` of the model of `app.json`.
pub(crate) fn class_named(store: &Store, name: &str) -> ClassId {
    (store.model().builtin_class(BuiltinModel::App, name)).expect("a class of ortelia:app")
}

/// The feature `name` of the class of `obj`, one of the model of `app.json`.
pub(crate) fn attribute(store: &Store, obj: ObjectId, name: &str) -> AttrId {
    let class = store.model().class(store.class_of(obj));
    class.attribute(name).expect("an attribute of ortelia:app")
}

pub(crate) fn reference(store: &Store, obj: ObjectId, name: &str) -> RefId {
    let class = store.model().class(store.class_of(obj));
    class.reference(name).expect("a reference of ortelia:app")
}

pub(crate) fn has_id(store: &Store, obj: ObjectId, id: &str) -> bool {
    store.get(obj, attribute(store, obj, "id")) == Value::Str(id)
}

/// The object of identifier `id` in the list `list` of `holder`.
fn child_with_id(store: &Store, holder: ObjectId, list: RefId, id: &str) -> Option<ObjectId> {
    let mut children = store.children(holder, list).iter().copied();
    children.find(|&child| has_id(store, child, id))
}

pub(crate) fn set_text(
    edit: &mut Edit<'_>,
    obj: ObjectId,
    name: &str,
    text: &str,
) -> Result<(), StoreError> {
    let attr = attribute(edit.store(), obj, name);
    edit.set(obj, attr, Value::Str(text))
}

/// The object that holds the actions of `application`, and its list.
pub(crate) fn action_list(store: &Store, application: ObjectId) -> Option<(ObjectId, RefId)> {
    let actions = reference(store, application, "actions");
    let holder = *store.children(application, actions).first()?;
    Some((holder, reference(store, holder, "items")))
}

/// Creates an action of the class `class` at the end of the list `actions` (see
/// [`action_list`]).
pub(crate) fn create_action(
    edit: &mut Edit<'_>,
    (holder, list): (ObjectId, RefId),
    class: &str,
    id: &str,
    shortcut: Option<Shortcut>,
) -> Result<ObjectId, StoreError> {
    let class = class_named(edit.store(), class);
    let action = edit.create_child(holder, list, Position::End, class)?;
    set_text(edit, action, "id", id)?;
    if let Some(shortcut) = shortcut {
        set_text(edit, action, "shortcut", &shortcut.to_string())?;
    }
    Ok(action)
}

/// Creates, at the end of the list `list` of `holder`, the entry that cites `action`.
pub(crate) fn create_item(
    edit: &mut Edit<'_>,
    (holder, list): (ObjectId, RefId),
    action: Option<ObjectId>,
) -> Result<(), StoreError> {
    let class = class_named(edit.store(), "Item");
    let item = edit.create_child(holder, list, Position::End, class)?;
    let cites = reference(edit.store(), item, "action");
    edit.set_link(item, cites, action)
}

/// The channel `id` declared by `application`.
fn channel(store: &Store, application: ObjectId, id: &str) -> Option<ObjectId> {
    let channels = reference(store, application, "channels");
    child_with_id(store, application, channels, id)
}

/// Gives the widget `widget` the channels of `links`, declared.
fn link(
    edit: &mut Edit<'_>,
    application: ObjectId,
    widget: ObjectId,
    links: &Links,
) -> Result<(), StoreError> {
    let class = edit.store().model().class(edit.store().class_of(widget));
    // An empty view has no channel.
    let (send, receive) = (class.reference("send"), class.reference("receive"));
    if let Some(send) = send {
        let to = (links.send.as_ref()).and_then(|id| channel(edit.store(), application, id));
        edit.set_link(widget, send, to)?;
    }
    if let Some(receive) = receive {
        for index in (0..edit.store().links(widget, receive).len()).rev() {
            edit.remove_link(widget, receive, index)?;
        }
        for id in &links.receive {
            if let Some(from) = channel(edit.store(), application, id) {
                edit.add_link(widget, receive, from)?;
            }
        }
    }
    Ok(())
}

impl Plan {
    fn changes_something(&self) -> bool {
        *self != Plan::default()
    }

    /// The names of the classes of the model that the plan designates.
    fn classes(&self) -> impl Iterator<Item = &String> {
        let from = self.data.iter().filter_map(|data| data.from.as_ref());
        let drawn = self.chart.iter().flat_map(ChartPlan::classes);
        from.chain(drawn).chain(self.actions.classes())
    }

    /// Writes the plan for the view `view`.
    fn write(
        &self,
        window: EditedWindow,
        edit: &mut Edit<'_>,
        view: ObjectId,
        classes: &ClassObjects,
    ) -> Result<(), StoreError> {
        let Some(application) = configuration::application(edit.store()) else {
            return Ok(());
        };
        let widget_of = |store: &Store, view| store.children(view, window.widget).first().copied();
        let mut widget = widget_of(edit.store(), view);
        if let Some(kind) = self.kind {
            if let Some(old) = widget {
                edit.delete(old)?;
            }
            let class = class_named(edit.store(), kind.class_name());
            widget = Some(edit.create_child(view, window.widget, Position::End, class)?);
        }
        let Some(widget) = widget else {
            return Ok(());
        };
        if let Some(data) = &self.data {
            set_text(edit, widget, "data", &data.path)?;
            // Only a table and a chart have it.
            let class = edit.store().model().class(edit.store().class_of(widget));
            if let Some(from) = class.reference("from") {
                let start = data
                    .from
                    .as_ref()
                    .and_then(|name| classes.get(name).copied());
                edit.set_link(widget, from, start)?;
            }
        }
        if let Some(chart) = &self.chart {
            chart.write(edit, widget, classes)?;
        }
        if !self.lost_actions.is_empty() {
            for list in ["toolbar", "contextMenu"] {
                let list = reference(edit.store(), widget, list);
                remove_entries(edit, widget, list, &|store, action| {
                    self.lost_actions.iter().any(|id| has_id(store, action, id))
                })?;
            }
        }
        self.actions.write(edit, application, widget, classes)?;
        for &(button, is_added) in &self.buttons {
            let key = attribute(edit.store(), widget, button.key());
            let value = if is_added {
                Value::Bool(true)
            } else {
                Value::Unset
            };
            edit.set(widget, key, value)?;
        }
        if let Some(source) = &self.source {
            source.write(edit, application)?;
        }
        if let Some((id, partner, shared)) = &self.partner {
            let channels = reference(edit.store(), application, "channels");
            let class = edit.store().model().reference(channels).target();
            let created = edit.create_child(application, channels, Position::End, class)?;
            set_text(edit, created, "id", id)?;
            let store = edit.store();
            let partner = (window.find(store, partner)).and_then(|view| widget_of(store, view));
            if let Some(partner) = partner {
                link(edit, application, partner, shared)?;
            }
        }
        if let Some(links) = &self.links {
            link(edit, application, widget, links)?;
        }
        for id in &self.unused {
            if let Some(unused) = channel(edit.store(), application, id) {
                edit.delete(unused)?;
            }
        }
        if let Some(id) = &self.id {
            edit.set(view, window.id, Value::Str(id))?;
        }
        Ok(())
    }
}

impl NewSource {
    /// Adds the source to the configuration `application`.
    pub(crate) fn write(
        &self,
        edit: &mut Edit<'_>,
        application: ObjectId,
    ) -> Result<(), StoreError> {
        let store = edit.store();
        let sources = reference(store, application, "sources");
        let class = class_named(store, "File");
        let source = edit.create_child(application, sources, Position::End, class)?;
        set_text(edit, source, "id", &self.id)?;
        set_text(edit, source, "file", &self.file)?;
        set_text(edit, source, "target", &self.target)?;
        let format = attribute(edit.store(), source, "format");
        let model = edit.store().model();
        let json = parse_canonical(model, model.attribute(format).attr_type(), "json");
        edit.set(source, format, json.unwrap_or(Value::Unset))
    }
}

// --- The state of the application ---

impl AppState {
    fn view_state(&self, view: &str) -> Option<&ViewState> {
        let states = &self.design.as_ref()?.views;
        states.values().find(|state| state.id == view)
    }

    /// The band of the view `view`; `None` out of the design mode, and for a view of another window
    /// than the main one.
    pub fn view_band(&self, view: &str) -> Option<ViewBand<'_>> {
        self.design.as_ref()?;
        (self.app.as_ref()).filter(|app| app.layout.is_in_main_window(view))?;
        let state = self.view_state(view);
        let mark = match state {
            Some(state) if state.is_changed() => " *",
            _ => "",
        };
        let texts = &self.texts.view_config;
        let is_flipped = self.is_view_flipped(view);
        Some(ViewBand {
            title: format!("{view}{mark}"),
            is_flipped,
            button: if is_flipped { &texts.hide } else { &texts.show },
        })
    }

    /// `true` if the view `view` shows its configuration instead of its widget, whose actions
    /// and shortcuts then do nothing.
    pub(crate) fn is_view_flipped(&self, view: &str) -> bool {
        self.view_state(view)
            .is_some_and(|state| state.is_flipped && state.settings.is_some())
    }

    /// The configuration of the view `view`, if it shows it.
    pub fn view_config(&self, view: &str) -> Option<ViewConfigRef<'_>> {
        let state = self.view_state(view).filter(|state| state.is_flipped)?;
        let settings = state.settings.as_ref()?;
        let arrangement = self.arrangement()?;
        let changes = settings.plan.changes_something();
        let refusal = match arrangement {
            Arrangement::Stale => Some(self.texts.preview_stale.as_str()),
            Arrangement::Busy if settings.refused.is_none() && changes => {
                Some(self.texts.arrange.busy())
            }
            _ => settings.refused.as_deref(),
        };
        let is_free = arrangement == Arrangement::Free;
        Some(ViewConfigRef {
            settings,
            refusal,
            can_apply: is_free && changes && refusal.is_none(),
            can_configure_all: is_free,
        })
    }

    /// The settings of the view `id` of the main window, with those that the user changed.
    fn view_settings(&self, id: &str, draft: &Draft) -> Option<ViewSettings> {
        let app = self.app.as_ref()?;
        let configuration = app.context.configuration();
        let file: &AppFile = &configuration.file;
        let declared = Declared::of(file);
        let view = declared.views.iter().copied().find(|view| view.id == id)?;
        let scope = Scope {
            app,
            checked: app.context.app(),
            file,
            declared,
            view,
            draft,
            catalog: &self.catalog,
            language: self.text_language,
        };
        Some(scope.settings())
    }

    /// Computes again the configurations shown, after each intent: a view that no longer exists
    /// in the configuration edited loses its settings.
    pub(crate) fn refresh_view_configs(&mut self) {
        // While the main window does not follow, it knows the views by their former identifiers.
        let follows = self.stale.is_none() && !self.preview_waits();
        let Some(session) = self.design.as_deref_mut().filter(|s| !s.views.is_empty()) else {
            return;
        };
        let store = (session.state.app.as_ref()).map(|app| app.context.document().store());
        let window = store.and_then(|store| Some((store, EditedWindow::of(store)?)));
        let Some((store, window)) = window else {
            session.views.clear();
            return;
        };
        let contents = window.contents(store);
        session.views.retain(|obj, _| contents.contains(obj));
        if follows {
            for (&obj, state) in &mut session.views {
                window.id_of(store, obj).clone_into(&mut state.id);
            }
        }
        let shown: Vec<(ObjectId, String, Draft)> = (session.views.iter())
            .filter(|(_, state)| state.is_flipped)
            .map(|(&obj, state)| (obj, state.id.clone(), state.draft.clone()))
            .collect();
        for (obj, id, draft) in shown {
            // Kept as they were while the main window does not show the view.
            let settings = self.view_settings(&id, &draft);
            let state = (self.design.as_mut()).and_then(|session| session.views.get_mut(&obj));
            if let (Some(state), Some(settings)) = (state, settings) {
                // A box whose line is gone could not be put back.
                state.draft.actions.clone_from(&settings.changed_boxes);
                // The widget may have got, or lost, a button elsewhere.
                state.draft.buttons.retain(|&(button, is_chosen)| {
                    (settings.buttons.iter())
                        .any(|shown| shown.button == button && shown.is_declared != is_chosen)
                });
                state.settings = Some(settings);
            }
        }
    }

    /// The object of the view `view` of the main window, in the configuration edited.
    fn edited_view(&self, view: &str) -> Option<ObjectId> {
        let session = self.design.as_ref()?;
        let known = session.views.iter().find(|(_, state)| state.id == view);
        if let Some((&obj, _)) = known {
            return Some(obj);
        }
        let store = session.state.app.as_ref()?.context.document().store();
        EditedWindow::of(store)?.find(store, view)
    }

    /// Applies a gesture on the band or the configuration of the view `view`.
    pub(crate) fn configure_view(&mut self, view: &str, intent: ViewConfigIntent) {
        // The dialog of the system does not always hold the window: the file that it asks for
        // answers the settings shown when it opened.
        if self.dialog_shown() {
            return;
        }
        let Some(obj) = self.edited_view(view) else {
            return;
        };
        match intent {
            ViewConfigIntent::Flip => {
                let Some(session) = &mut self.design else {
                    return;
                };
                let state = session.views.entry(obj).or_default();
                view.clone_into(&mut state.id);
                state.is_flipped = !state.is_flipped;
                if !state.is_flipped && !state.is_changed() {
                    session.views.remove(&obj);
                }
            }
            ViewConfigIntent::Cancel => self.forget_view(obj),
            ViewConfigIntent::ConfigureAll => {
                let content = Some(view.to_owned());
                self.arrange(ArrangeIntent::Configure { content });
            }
            ViewConfigIntent::ChooseFile => {
                let existing = self
                    .view_state(view)
                    .and_then(|s| s.draft.existing.as_ref());
                let folder = existing.and_then(|path| path.parent()).map(Path::to_owned);
                self.request_view_file(obj, folder);
            }
            ViewConfigIntent::Apply => self.apply_view(view, obj),
            ViewConfigIntent::Action {
                action,
                place,
                is_checked,
            } => self.check_action(
                obj,
                BoxChange {
                    key: action,
                    place,
                    is_checked,
                },
            ),
            ViewConfigIntent::Button { button, is_checked } => {
                self.check_button(obj, button, is_checked);
            }
            setting => self.change_setting(view, obj, setting),
        }
    }

    /// Changes the box of an action; one put back is forgotten with the settings computed next.
    fn check_action(&mut self, view: ObjectId, change: BoxChange) {
        let state = (self.design.as_mut()).and_then(|session| session.views.get_mut(&view));
        if let Some(state) = state.filter(|state| state.is_flipped) {
            let actions = &mut state.draft.actions;
            actions.retain(|c| c.key != change.key || c.place != change.place);
            actions.push(change);
        }
    }

    /// Changes the box of a button of a view, unless it is greyed out; one put back is forgotten
    /// with the settings computed next.
    fn check_button(&mut self, view: ObjectId, button: ViewButton, is_checked: bool) {
        let state = (self.design.as_mut()).and_then(|session| session.views.get_mut(&view));
        let Some(state) = state.filter(|state| state.is_flipped) else {
            return;
        };
        let mut shown = state.settings.iter().flat_map(|settings| &settings.buttons);
        if shown.any(|shown| shown.button == button && shown.refused.is_none()) {
            let buttons = &mut state.draft.buttons;
            buttons.retain(|&(changed, _)| changed != button);
            buttons.push((button, is_checked));
        }
    }

    fn forget_view(&mut self, view: ObjectId) {
        if let Some(session) = &mut self.design {
            session.views.remove(&view);
        }
    }

    /// Changes one setting of the view; one put back to what is shown without it is no longer
    /// changed.
    fn change_setting(&mut self, view: &str, obj: ObjectId, setting: ViewConfigIntent) {
        let Some(state) = self.view_state(view).filter(|state| state.is_flipped) else {
            return;
        };
        // The answer shown, chosen again: the settings that depend on it stay.
        let is_shown = state.settings.as_ref().is_some_and(|shown| match &setting {
            ViewConfigIntent::Kind(kind) => shown.kind.selected == *kind,
            ViewConfigIntent::Data(data) => {
                (shown.data.as_ref()).is_some_and(|shown| shown.selected == *data)
            }
            _ => false,
        });
        if is_shown {
            return;
        }
        let mut draft = state.draft.clone();
        match &setting {
            ViewConfigIntent::Kind(_) => {
                draft.kind = None;
                draft.forget_data();
            }
            ViewConfigIntent::Data(_) => {
                draft.forget_data();
            }
            ViewConfigIntent::File(_) => draft.file = None,
            ViewConfigIntent::FileName(_) => draft.file_name = None,
            ViewConfigIntent::Selection(_) => draft.selection = None,
            ViewConfigIntent::Id(_) => draft.id = None,
            _ => return,
        }
        let Some(without) = self.view_settings(view, &draft) else {
            return;
        };
        match setting {
            ViewConfigIntent::Kind(kind) => {
                draft.kind = (without.kind.selected != kind).then_some(kind);
                // A selection that the new kind does not propose is chosen again.
                let selection = (self.view_settings(view, &draft)).and_then(|s| s.selection);
                if selection.is_none_or(|s| !s.has(&s.selected)) {
                    draft.selection = None;
                }
            }
            ViewConfigIntent::Data(data) => {
                let shown = without.data.map(|data| data.selected);
                draft.data = (shown.as_ref() != Some(&data)).then_some(data);
            }
            ViewConfigIntent::File(file) => {
                let shown = match without.file {
                    Some(FileSetting::Asked { kind, .. }) => Some(kind.selected),
                    _ => None,
                };
                draft.file = (shown != Some(file)).then_some(file);
            }
            ViewConfigIntent::FileName(name) => {
                let is_proposed = matches!(&without.file,
                    Some(FileSetting::Asked { name: shown, .. }) if *shown == name);
                draft.file_name = (!is_proposed).then_some(name);
            }
            ViewConfigIntent::Selection(with) => {
                let shown = without.selection.map(|selection| selection.selected);
                draft.selection = (shown.as_ref() != Some(&with)).then_some(with);
            }
            ViewConfigIntent::Id(id) => draft.id = (without.id != id).then_some(id),
            _ => {}
        }
        if let Some(state) = (self.design.as_mut()).and_then(|s| s.views.get_mut(&obj)) {
            state.draft = draft;
        }
    }

    /// The file chosen for the view `view`: read only once applied.
    pub(crate) fn view_file_chosen(&mut self, view: ObjectId, path: PathBuf) {
        if let Some(state) = (self.design.as_mut()).and_then(|s| s.views.get_mut(&view)) {
            state.draft.file = Some(DataFile::Existing);
            state.draft.existing = Some(path);
        }
    }

    /// Writes the settings of the view in the configuration edited, makes the main window
    /// follow, and shows the view.
    fn apply_view(&mut self, view: &str, obj: ObjectId) {
        // A file may have appeared since.
        self.refresh_view_configs();
        let Some(config) = self.view_config(view).filter(|config| config.can_apply) else {
            return;
        };
        let plan = config.settings.plan.clone();
        let written = self.with_design(|design| {
            let classes = design.class_objects(&plan)?;
            design.edit_window(|window, edit| plan.write(window, edit, obj, &classes))
        });
        if written.flatten().is_none() {
            return;
        }
        tracing::info!(view, kind = ?plan.kind, "view configured");
        self.forget_view(obj);
        self.refresh_preview();
    }
}
