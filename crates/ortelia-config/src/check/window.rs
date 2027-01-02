//! The check of the windows: their splits, their stacks of tabs, their views and the data they
//! show.

use std::collections::HashSet;

use ortelia_model::metamodel::builtin::problems_model;
use ortelia_model::metamodel::{BuiltinModel, ClassId, Model, RefId};

use super::actions::{ActionScope, MenuPlace, check_entries, check_widget_actions};
use super::chart::check_chart;
use super::checked::{
    CheckedAction, CheckedActionKind, CheckedChannel, CheckedContent, CheckedMenuEntry,
    CheckedSecondaryWindow, CheckedSplit, CheckedTabStack, CheckedTableView, CheckedTitle,
    CheckedTreeView, CheckedView, CheckedWindow, TableDocument, views_of,
};
use super::paths::{Crossing, PathError, find_class, follow, holder_of};
use super::presentations::FormToolbars;
use super::sources::check_widget_channels;
use super::tree_shows;
use crate::app::{
    AppFile, Content, DEFAULT_EXPAND_LEVELS, MAX_EXPAND_LEVELS, MAX_WINDOW_SIZE, MIN_WINDOW_SIZE,
    SecondaryWindowDef, SplitDef, TabStackDef, TableWidget, ViewDef, Widget, WindowDef,
};
use crate::error::{ConfigError, ConfigWarning};
use crate::location::{Errors, Warnings};
use crate::sets::{CheckedSet, SetId};
use crate::style::StyleTable;
use crate::units::UnitCatalog;

/// What the views of the windows cite.
pub(super) struct WindowScope<'a> {
    /// The declared channels, whose senders and receivers are added view by view.
    pub(super) channels: &'a mut [CheckedChannel],
    pub(super) actions: &'a ActionScope<'a>,
    /// The styles, whose citations are noted.
    pub(super) styles: &'a mut StyleTable,
    pub(super) units: &'a UnitCatalog,
}

/// Checks the windows of `app`, the main one then the others: one set of identifiers for the
/// contents of all of them. `None` if an error was found in the content of one.
pub(super) fn check_windows(
    app: &AppFile,
    model: &Model,
    root: Option<ClassId>,
    scope: WindowScope<'_>,
    errors: &mut Errors<'_>,
) -> Option<(CheckedWindow, Vec<CheckedSecondaryWindow>)> {
    let seen = &mut Seen {
        ids: Vec::new(),
        scope,
    };
    let main = check_window(&app.window, model, root, seen, &mut errors.at("window"));
    // Each window is checked even after an error, so that all the errors are reported.
    let others: Vec<Option<CheckedSecondaryWindow>> = (app.windows.iter().enumerate())
        .map(|(index, window)| {
            let errors = &mut errors.at(&format!("windows[{index}]"));
            let earlier = app.windows[..index].iter().filter(|w| w.id == window.id);
            // Reported once, at the second declaration.
            if earlier.count() == 1 {
                let id = window.id.clone();
                errors.push("id", ConfigError::DuplicateWindow { id });
            }
            check_secondary_window(window, model, root, seen, errors)
        })
        .collect();
    Some((main?, others.into_iter().collect::<Option<_>>()?))
}

/// Reports a width or a height out of range, by the error that `error` makes.
fn check_size(
    width: Option<u32>,
    height: Option<u32>,
    error: impl Fn(&'static str, u32) -> ConfigError,
    errors: &mut Errors<'_>,
) {
    for (key, value) in [("width", width), ("height", height)] {
        if let Some(value) = value
            && !(MIN_WINDOW_SIZE..=MAX_WINDOW_SIZE).contains(&value)
        {
            errors.push(key, error(key, value));
        }
    }
}

fn check_secondary_window(
    window: &SecondaryWindowDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedSecondaryWindow> {
    let size_error = |key, value| ConfigError::SecondaryWindowSize {
        window: window.id.clone(),
        key,
        value,
    };
    check_size(window.width, window.height, size_error, errors);
    Some(CheckedSecondaryWindow {
        id: window.id.clone(),
        title: window.title.clone(),
        width: window.width,
        height: window.height,
        open_at_start: window.open_at_start,
        content: check_window_content(window.content.as_ref(), model, root, seen, errors)?,
    })
}

/// Warns of each window of `windows` that no entry outside it opens, even open at the start: the
/// user who closes it could not open it again. `forms`: the entries of the contents of the forms,
/// shown where there is a form view.
pub(super) fn closed_window_warnings(
    main: &CheckedWindow,
    windows: &[CheckedSecondaryWindow],
    forms: &[FormToolbars],
    actions: &[CheckedAction],
    warnings: &mut Warnings<'_>,
) {
    for (index, window) in windows.iter().enumerate() {
        let opening = CheckedActionKind::OpenWindow { window: index };
        let opens = |entries: &[CheckedMenuEntry]| {
            (CheckedMenuEntry::actions(entries).iter()).any(|&a| actions[a].kind == opening)
        };
        let views = views_of(main, windows.iter().filter(|other| other.id != window.id));
        let has_form = (views.iter()).any(|view| matches!(view, CheckedView::Form { .. }));
        let is_opened = main.menu.as_deref().is_some_and(opens)
            || views.iter().flat_map(|view| view.menus()).any(opens)
            || has_form
                && forms
                    .iter()
                    .flat_map(|form| &form.tables)
                    .any(|table| opens(table));
        if !is_opened {
            let window = window.id.clone();
            let warnings = &mut warnings.at(&format!("windows[{index}]"));
            warnings.push("id", ConfigWarning::WindowNeverOpened { window });
        }
    }
}

fn check_window(
    window: &WindowDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedWindow> {
    let size_error = |key, value| ConfigError::WindowSize { key, value };
    check_size(window.width, window.height, size_error, errors);
    // An empty list is an absent one: the default menu bar.
    let menu = (!window.menu.is_empty()).then(|| {
        check_entries(
            MenuPlace::MenuBar,
            "menu",
            &window.menu,
            true,
            seen.scope.actions,
            errors,
        )
    });
    Some(CheckedWindow {
        title: window.title.clone(),
        width: window.width,
        height: window.height,
        menu,
        content: check_window_content(window.content.as_ref(), model, root, seen, errors)?,
    })
}

/// Checks what a window shows, the place of `errors` being the window: `Some(None)` for an empty
/// window, `None` if an error was found.
fn check_window_content(
    content: Option<&Content>,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<Option<CheckedContent>> {
    let Some(content) = content else {
        return Some(None);
    };
    check_content(content, model, root, seen, &mut errors.at("content")).map(Some)
}

/// Adds to `views` the views of `content`, at the place `at`, depth first.
pub(super) fn collect_views<'a>(
    at: String,
    content: &'a Content,
    views: &mut Vec<(String, &'a ViewDef)>,
) {
    for (i, child) in content.children().iter().enumerate() {
        collect_views(format!("{at}.children[{i}]"), child, views);
    }
    if let Content::View(view) = content {
        views.push((at, view));
    }
}

/// Adds to `cited` the keys of the titles of `content` and of its children, whether a tab shows
/// them or not.
pub(super) fn tab_titles<'a>(content: &'a Content, cited: &mut HashSet<&'a str>) {
    cited.extend(content.title());
    for child in content.children() {
        tab_titles(child, cited);
    }
}

/// What the check of the windows gathers while it goes through their trees.
struct Seen<'a> {
    /// The identifiers of the contents met so far, in all the windows.
    ids: Vec<String>,
    scope: WindowScope<'a>,
}

/// Checks a content of a window and its children, at any depth: the identifiers are unique
/// among the views, the splits and the tab stacks. Every error is reported; `None` if
/// one was found in this content.
fn check_content(
    content: &Content,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedContent> {
    let id = content.id();
    // Reported once, at the second use.
    if seen.ids.iter().filter(|i| *i == id).count() == 1 {
        errors.push("id", ConfigError::DuplicateContentId { id: id.to_owned() });
    }
    seen.ids.push(id.to_owned());
    // The weight of the content of the window is checked too, though it has no effect.
    let weight_ok = content.weight().is_none_or(|w| w.is_finite() && w > 0.0);
    if !weight_ok {
        errors.push("weight", ConfigError::Weight { id: id.to_owned() });
    }
    match content {
        Content::View(view) => {
            let errors = &mut errors.at("widget");
            let scope = &mut seen.scope;
            check_widget_channels(&view.id, &view.widget, scope.channels, errors);
            let mut checked = check_view(view, model, root, scope, errors);
            check_widget_actions(view, checked.as_mut(), model, scope.actions, errors);
            checked.map(CheckedContent::View)
        }
        Content::Split(split) => {
            check_split(split, model, root, seen, errors).map(CheckedContent::Split)
        }
        Content::TabStack(stack) => {
            check_tab_stack(stack, model, root, seen, errors).map(CheckedContent::TabStack)
        }
    }
}

/// The weight of the children of a split that declare none: the mean of those that the others
/// declare, `declared`; 1 if none does.
pub fn default_weight(declared: &[f64]) -> f64 {
    let count = declared.len() as f64;
    // Each weight divided first: the sum of two huge weights would be infinite.
    match declared.is_empty() {
        true => 1.0,
        false => declared.iter().map(|weight| weight / count).sum(),
    }
}

/// The weight of each of `children`: the one it declares, or else [`default_weight`]. Meaningless if a weight declared is wrong, an error reported
/// with the child.
fn child_weights(children: &[Content]) -> Vec<f64> {
    let declared: Vec<f64> = children.iter().filter_map(Content::weight).collect();
    let mean = default_weight(&declared);
    children
        .iter()
        .map(|c| c.weight().unwrap_or(mean))
        .collect()
}

/// Checks a split: at least two children; then its children. `None` if an error was found in the
/// split or in one of its children.
fn check_split(
    split: &SplitDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedSplit> {
    let count = split.children.len();
    if count < 2 {
        errors.push(
            "children",
            ConfigError::SplitChildren {
                split: split.id.clone(),
                count,
            },
        );
    }
    // The children are checked even if the split itself is wrong, so that all the errors are
    // reported.
    let children = check_children(&split.children, model, root, seen, errors);
    if count < 2 {
        return None;
    }
    Some(CheckedSplit {
        id: split.id.clone(),
        direction: split.direction,
        weights: child_weights(&split.children),
        children: children?,
    })
}

/// Checks the children of a split or of a tab stack: all of them, then `None` if an error was
/// found in one.
fn check_children(
    children: &[Content],
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<Vec<CheckedContent>> {
    let checked: Vec<Option<CheckedContent>> = (children.iter().enumerate())
        .map(|(i, child)| {
            let errors = &mut errors.at(&format!("children[{i}]"));
            check_content(child, model, root, seen, errors)
        })
        .collect();
    // `collect` into an `Option<Vec<_>>` gives `None` if one child is `None`.
    checked.into_iter().collect()
}

/// Checks a tab stack, as [`check_split`] does a split.
fn check_tab_stack(
    stack: &TabStackDef,
    model: &Model,
    root: Option<ClassId>,
    seen: &mut Seen,
    errors: &mut Errors<'_>,
) -> Option<CheckedTabStack> {
    let count = stack.children.len();
    if count < 2 {
        let stack = stack.id.clone();
        errors.push("children", ConfigError::TabStackChildren { stack, count });
    }
    let children = check_children(&stack.children, model, root, seen, errors);
    if count < 2 {
        return None;
    }
    Some(CheckedTabStack {
        id: stack.id.clone(),
        follow_selection: stack.follow_selection,
        titles: stack.children.iter().map(CheckedTitle::of).collect(),
        children: children?,
    })
}

/// Checks a view, the place of `errors` being its widget: the data of a table, and the class of
/// a form, if declared. Which keys each
/// widget has was checked by serde. `None` if an error was found, or if the data of a table
/// cannot be followed for lack of a root (an error already reported).
fn check_view(
    view: &ViewDef,
    model: &Model,
    root: Option<ClassId>,
    scope: &mut WindowScope<'_>,
    errors: &mut Errors<'_>,
) -> Option<CheckedView> {
    let id = view.id.clone();
    // An unknown set is reported, and the view checked further in the default set.
    let sets = scope.actions.set_names;
    let set = sets.resolve(view.widget.presentations(), "presentations", errors, || {
        ConfigError::UnknownWidgetSet {
            view: id.clone(),
            set: view.widget.presentations().unwrap_or_default().to_owned(),
        }
    });
    // An error comes with the key of the widget at fault.
    let checked = match &view.widget {
        Widget::Empty(_) => Ok(CheckedView::Empty { id }),
        Widget::Form(form) => {
            // An abstract class is accepted: the objects shown will have a concrete subclass.
            let class = match &form.class {
                None => None,
                Some(name) => Some(find_widget_class(&id, name, "class", model, errors)?),
            };
            Ok(CheckedView::Form {
                id,
                class,
                banner: form.banner.unwrap_or(true),
                set,
            })
        }
        Widget::Table(table) => match table.document.as_deref() {
            None => return check_app_table(id, table, set, model, root, errors),
            Some(name) if name == BuiltinModel::Problems.name() => {
                return check_problems_table(id, table, errors);
            }
            Some(name) => Err((
                "document",
                ConfigError::UnknownDocument {
                    view: id,
                    document: name.to_owned(),
                },
            )),
        },
        Widget::Chart(chart) => return check_chart(id, chart, model, root, scope, errors),
        Widget::Tree(tree) => {
            let expand_levels = tree.expand_levels.unwrap_or(DEFAULT_EXPAND_LEVELS);
            // Reported before the data, which needs the root.
            let levels_ok = expand_levels <= MAX_EXPAND_LEVELS;
            if !levels_ok {
                errors.push(
                    "expandLevels",
                    ConfigError::ExpandLevels {
                        view: id.clone(),
                        value: expand_levels,
                    },
                );
            }
            // A button that would never do anything would mislead.
            let follow = ("followSelection", tree.follow_selection.is_some());
            let follow_ok = check_receives(&id, &[follow], &tree.receive, errors);
            let (data, class) = check_tree_data(&id, &tree.data, model, root?)
                .map_err(|e| errors.push("data", e))
                .ok()?;
            if !(levels_ok && follow_ok) {
                return None;
            }
            Ok(CheckedView::Tree(CheckedTreeView {
                id,
                data,
                class,
                expand_levels,
                follow_selection: tree.follow_selection,
                expand_all: tree.expand_all,
                collapse_all: tree.collapse_all,
                filter: tree.filter,
                context_menu: Vec::new(),
                set,
            }))
        }
    };
    checked.map_err(|(key, e)| errors.push(key, e)).ok()
}

/// The class `name` that the key `key` of the widget of the view `view` designates.
pub(super) fn find_widget_class(
    view: &str,
    name: &str,
    key: &str,
    model: &Model,
    errors: &mut Errors<'_>,
) -> Option<ClassId> {
    find_class(model, name, key, errors, || {
        ConfigError::UnknownWidgetClass {
            view: view.to_owned(),
            class: name.to_owned(),
        }
    })
}

/// Checks that a widget receives a channel, if it declares one of `keys`, which have no effect
/// without one: each key, with `true` if it is declared. `false` after an error.
pub(super) fn check_receives(
    view: &str,
    keys: &[(&str, bool)],
    receive: &[String],
    errors: &mut Errors<'_>,
) -> bool {
    if !receive.is_empty() {
        return true;
    }
    for &(key, _) in keys.iter().filter(|(_, is_declared)| *is_declared) {
        let (view, name) = (view.to_owned(), key.to_owned());
        errors.push(key, ConfigError::KeyWithoutReceive { view, key: name });
    }
    !keys.iter().any(|(_, is_declared)| *is_declared)
}

/// Checks a table view of the document of the application. `None` if an error was found, or if
/// its data cannot be followed for lack of a root (an error already reported).
fn check_app_table(
    view: String,
    table: &TableWidget,
    set: SetId,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> Option<CheckedView> {
    let keys = [
        ("followSelection", table.follow_selection.is_some()),
        ("from", table.from.is_some()),
    ];
    let receives = check_receives(&view, &keys, &table.receive, errors);
    let (from, start) = check_start(&view, table.from.as_deref(), model, root, errors)?;
    let checked = check_table_data(&view, &table.data, model, start)
        .map_err(|e| errors.push("data", e))
        .ok()?;
    receives.then_some(CheckedView::Table(CheckedTableView {
        from,
        follow_selection: table.follow_selection,
        set,
        ..checked
    }))
}

/// Checks a table view of the document of the problems: no key that would make it receive a
/// selection, propose actions or take columns from a set of presentations, and its data
/// followed in the model of that document. `None` if an error was found.
fn check_problems_table(
    view: String,
    table: &TableWidget,
    errors: &mut Errors<'_>,
) -> Option<CheckedView> {
    let error_count = errors.len();
    let refused = [
        ("from", table.from.is_some()),
        ("receive", !table.receive.is_empty()),
        ("followSelection", table.follow_selection.is_some()),
        ("toolbar", !table.toolbar.is_empty()),
        ("contextMenu", !table.context_menu.is_empty()),
        ("presentations", table.presentations.is_some()),
    ];
    for (key, _) in refused.into_iter().filter(|(_, present)| *present) {
        errors.push(
            key,
            ConfigError::ProblemsTableKey {
                view: view.clone(),
                key: key.to_owned(),
            },
        );
    }
    let model = problems_model();
    let root = model
        .class_id("Problems")
        .expect("the model of the problems has the class `Problems`");
    let checked = check_table_data(&view, &table.data, model, root)
        .map_err(|e| errors.push("data", e))
        .ok()?;
    (errors.len() == error_count).then_some(CheckedView::Table(CheckedTableView {
        document: TableDocument::Problems,
        ..checked
    }))
}

/// Checks the data of a tree view: `/`, or a path of single references, like a target. Gives
/// the references and the class of the start object.
fn check_tree_data(
    view: &str,
    data_path: &str,
    model: &Model,
    root: ClassId,
) -> Result<(Vec<RefId>, ClassId), ConfigError> {
    if data_path == "/" {
        return Ok((Vec::new(), root));
    }
    let data = follow_data(view, data_path, model, root, Crossing::Single)?;
    let last = model.reference(*data.last().expect("at least one segment"));
    if last.is_many() {
        return Err(ConfigError::TreeDataList {
            view: view.to_owned(),
            segment: last.name().to_owned(),
        });
    }
    Ok((data, last.target()))
}

/// Follows the data of a view from the class `start`, with the errors of a view.
fn follow_data(
    view: &str,
    data_path: &str,
    model: &Model,
    start: ClassId,
    crossing: Crossing,
) -> Result<Vec<RefId>, ConfigError> {
    let view = view.to_owned();
    // The objects shown are not created by the view: an abstract type can be traversed, its
    // object having a concrete class.
    follow(model, start, data_path, crossing).map_err(|error| match error {
        PathError::Invalid => ConfigError::InvalidData {
            view,
            data: data_path.to_owned(),
        },
        PathError::UnknownSegment { segment, class } => ConfigError::UnknownDataSegment {
            view,
            segment,
            class,
        },
        PathError::ListTraversed { segment, class } => ConfigError::DataListTraversed {
            view,
            segment,
            class,
        },
        PathError::AbstractTraversed { .. } => unreachable!("abstract types are allowed"),
        PathError::NotContainment { segment, class } => ConfigError::NotContainment {
            class,
            reference: segment,
        },
    })
}

/// The class `from` of the objects received whose list the view shows, if it names one, and the class
/// from which its data start: this one, or the root. `None` if there is no such class, or no root (an
/// error already reported).
pub(super) fn check_start(
    view: &str,
    from: Option<&str>,
    model: &Model,
    root: Option<ClassId>,
    errors: &mut Errors<'_>,
) -> Option<(Option<ClassId>, ClassId)> {
    let from = match from {
        None => None,
        Some(name) => Some(find_widget_class(view, name, "from", model, errors)?),
    };
    Some((from, from.or(root)?))
}

/// Follows the data of a view from the class `start` to a list: the references, and its type.
pub(super) fn check_list_data(
    view: &str,
    data_path: &str,
    model: &Model,
    start: ClassId,
    crossing: Crossing,
) -> Result<(Vec<RefId>, ClassId), ConfigError> {
    let data = follow_data(view, data_path, model, start, crossing)?;
    let last = model.reference(*data.last().expect("at least one segment"));
    if !last.is_many() {
        return Err(ConfigError::DataNotList {
            view: view.to_owned(),
            segment: last.name().to_owned(),
        });
    }
    Ok((data, last.target()))
}

/// Checks the data of a table view, from the class `start`: a path whose last reference is a list,
/// and which may cross others: their objects are gathered.
fn check_table_data(
    view: &str,
    data_path: &str,
    model: &Model,
    start: ClassId,
) -> Result<CheckedTableView, ConfigError> {
    let (data, class) = check_list_data(view, data_path, model, start, Crossing::Lists)?;
    Ok(CheckedTableView {
        id: view.to_owned(),
        document: TableDocument::App,
        class,
        from: None,
        data,
        follow_selection: None,
        toolbar: Vec::new(),
        context_menu: Vec::new(),
        set: SetId::DEFAULT,
    })
}

/// What a widget that proposes actions shows.
#[derive(Clone, Copy)]
pub(crate) enum ShownData {
    /// A table: its list, and the class of the object that holds it, if known.
    List {
        list: RefId,
        holder: Option<ClassId>,
    },
    /// A tree, by its set of presentations.
    Tree(SetId),
}

impl ShownData {
    /// The list at `data` from an object of the class `start`.
    pub(crate) fn list(data: &[RefId], start: Option<ClassId>, model: &Model) -> ShownData {
        ShownData::List {
            list: *data.last().expect("at least one segment"),
            holder: holder_of(data, model, start),
        }
    }
}

/// `true` if a widget can propose an action of kind `kind`: a table one that applies to its list,
/// a tree any one, but an export, or the creation of an object that it hides.
pub(crate) fn widget_accepts(
    sets: &[CheckedSet],
    model: &Model,
    shown: ShownData,
    kind: CheckedActionKind,
) -> bool {
    match (shown, kind) {
        (ShownData::List { list, holder }, kind) => table_accepts(list, holder, kind, model),
        (
            ShownData::Tree(set),
            CheckedActionKind::Create {
                owner, reference, ..
            },
        ) => tree_shows(sets, model, set, owner, reference),
        // It writes the rows of a table.
        (ShownData::Tree(_), CheckedActionKind::Export(_)) => false,
        (ShownData::Tree(_), _) => true,
    }
}

/// `true` if an action of kind `kind` can apply to the list `list` of a table, held by an object of
/// the class `holder`: a creation in its list, held by an object of the owner of the action; a
/// deletion of a class related to the class of the list. An action of the window applies anywhere.
fn table_accepts(
    list: RefId,
    holder: Option<ClassId>,
    kind: CheckedActionKind,
    model: &Model,
) -> bool {
    match kind {
        CheckedActionKind::Create {
            owner, reference, ..
        } => list == reference && holder.is_some_and(|holder| model.is_subclass_of(holder, owner)),
        CheckedActionKind::Delete { class: None }
        | CheckedActionKind::Source { .. }
        | CheckedActionKind::SaveAll
        | CheckedActionKind::Quit
        | CheckedActionKind::ToggleDesign
        | CheckedActionKind::SyncLabels
        | CheckedActionKind::SyncPresentations
        | CheckedActionKind::ImportModel
        | CheckedActionKind::Export(_)
        | CheckedActionKind::OpenWindow { .. } => true,
        CheckedActionKind::Delete { class: Some(class) } => {
            let shown = model.reference(list).target();
            model.are_related(class, shown)
        }
    }
}
