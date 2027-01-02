//! The actions declared in `app.json`, proposed by the entries of the menus: create an object,
//! delete the selected objects; save and quit, the actions of the window (module `menu`).
//!
//! An action is defined once (`CheckedApp::actions`) and cited by the entries of the menus, in the
//! toolbar of a table or in the context menu of a table or a tree. Whether it applies is deduced from its
//! definition and from the selection of the widget, without a condition to write: [`target`]
//! answers at once "does it apply?" and "to what?". The same computation greys out a button,
//! hides an entry of a menu, and runs the action: a button enabled always does what it shows.
//!
//! The execution needs the document, the layout (the view that acts) and the broker: it is a
//! part of [`AppState`], written here. A creation is one transaction; a deletion opens a dialog
//! first, then is one transaction. After either, the widget selects the object created, or the
//! one that takes the place of the objects deleted, and sends its selection on its channel.

use std::collections::HashSet;

use ortelia_config::{
    CheckedAction, CheckedActionKind, CheckedApp, CheckedMenuEntry, ExportFormat, SetId, Shortcut,
    ShortcutKey, Shown, SourceOp,
};
use ortelia_model::metamodel::{ClassId, RefId};
use ortelia_model::store::{ObjectId, Position, Store};
use ortelia_service::app::AppContext;

use crate::kept_lists::KeptLists;
use crate::labels::LabelLookup;
use crate::layout::ViewContent;
use crate::menu::{self, MenuNode};
use crate::model_import;
use crate::object_label::ObjectLabels;
use crate::selection::Selected;
use crate::sources::SourceFlags;
use crate::state::{DialogKind, OpenedApp};
use crate::sync::Companions;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::{AppState, Intent, LinkFate, broker, sources, windows};

/// The references to the deleted objects listed in the dialog of a deletion, at most; a last
/// line gives the number of the others.
const MAX_REFERRER_LINES: usize = 10;

/// An action, with its texts in the current language.
#[derive(Debug, Clone)]
pub(crate) struct Action {
    pub(crate) def: CheckedAction,
    /// The text of its label; empty for an action that no entry cites, never shown.
    pub(crate) label: String,
    /// The text of its shortcut: `Ctrl+N`, `Suppr`.
    pub(crate) shortcut: Option<String>,
    /// Whether an entry cites it (the menu bar, a toolbar, a context menu): otherwise it is never
    /// shown, and its shortcut does nothing.
    pub(crate) cited: bool,
}

impl Action {
    /// The actions of `app`, then those of the default menu bar if `app` declares none, and the
    /// entries of the menu bar. Their labels are looked up in the language of `lookup` for those
    /// that an entry cites (the others are never shown, and their missing labels are not
    /// reported). The texts of Ortelia (shortcuts, labels by default) are given by
    /// [`Action::retext`].
    pub(crate) fn all(
        app: &CheckedApp,
        lookup: &mut LabelLookup<'_>,
    ) -> (Vec<Action>, Vec<CheckedMenuEntry>) {
        let mut defs = app.actions.clone();
        let bar = menu::menu_bar(app, &mut defs);
        let mut actions: Vec<Action> = defs
            .into_iter()
            .map(|def| Action {
                def,
                label: String::new(),
                shortcut: None,
                cited: false,
            })
            .collect();
        Action::relabel(&mut actions, app, &bar, lookup);
        (actions, bar)
    }

    /// The labels of the actions cited by an entry (of `bar`, of a toolbar or of a context menu)
    /// that declare one, in the language of `lookup`, and the titles of the windows that the others
    /// open: at the opening and at a change of language.
    pub(crate) fn relabel(
        actions: &mut [Action],
        app: &CheckedApp,
        bar: &[CheckedMenuEntry],
        lookup: &mut LabelLookup<'_>,
    ) {
        let cited = menu::cited_actions(app, bar);
        for (index, action) in actions.iter_mut().enumerate() {
            action.cited = cited.contains(&index);
            match (&action.def.label, action.def.kind) {
                (Some(key), _) if action.cited => action.label = lookup.key(key),
                (None, CheckedActionKind::OpenWindow { window }) => {
                    action.label = windows::title_of(&app.windows[window], lookup);
                }
                _ => {}
            }
        }
    }

    /// The texts of the shortcuts in `language`, and the labels of the actions of the window
    /// that declare none (« Enregistrer », « Quitter »), with the opening and at each change of
    /// language, as the other texts of Ortelia.
    pub(crate) fn retext(actions: &mut [Action], catalog: &Catalog, language: TextLanguage) {
        for action in actions {
            action.shortcut = action
                .def
                .shortcut
                .map(|shortcut| shortcut_text(shortcut, catalog, language));
            if action.def.label.is_none() {
                // A creation or a deletion always declares its label; an opening has the title of
                // its window.
                if let Some(message) = default_text(action.def.kind) {
                    action.label = catalog.text(language, &message);
                }
            }
        }
    }
}

/// The text that Ortelia gives to an action without label; `None` for a creation, a deletion or the
/// opening of a window.
pub(crate) fn default_text(kind: CheckedActionKind) -> Option<Message<'static>> {
    Some(match kind {
        CheckedActionKind::SaveAll => Message::Save,
        CheckedActionKind::Quit => Message::Quit,
        CheckedActionKind::ToggleDesign => Message::ToggleDesignAction,
        CheckedActionKind::SyncLabels => Message::SyncLabelsAction,
        CheckedActionKind::SyncPresentations => Message::SyncPresentationsAction,
        CheckedActionKind::ImportModel => Message::ImportModelAction,
        CheckedActionKind::Export(format) => Message::ExportAction {
            format: format.name(),
        },
        CheckedActionKind::Source { op, .. } => match op {
            SourceOp::New => Message::NewSourceAction,
            SourceOp::Open => Message::OpenSourceAction,
            SourceOp::Reload => Message::ReloadSourceAction,
            SourceOp::Save => Message::Save,
            SourceOp::SaveAs => Message::SaveSourceAsAction,
        },
        CheckedActionKind::Create { .. }
        | CheckedActionKind::Delete { .. }
        | CheckedActionKind::OpenWindow { .. } => return None,
    })
}

/// The text of a shortcut in `language`: the names of the modifiers and of the named keys of the
/// language, the letters, digits and function keys as they are, separated by `+`.
pub(crate) fn shortcut_text(
    shortcut: Shortcut,
    catalog: &Catalog,
    language: TextLanguage,
) -> String {
    let text = |message: Message<'_>| catalog.text(language, &message);
    let mut parts = Vec::new();
    for (on, message) in [
        (shortcut.ctrl, Message::KeyCtrl),
        (shortcut.shift, Message::KeyShift),
        (shortcut.alt, Message::KeyAlt),
    ] {
        if on {
            parts.push(text(message));
        }
    }
    parts.push(match shortcut.key {
        ShortcutKey::Delete => text(Message::KeyDelete),
        ShortcutKey::Insert => text(Message::KeyInsert),
        key => key.to_string(),
    });
    parts.join("+")
}

/// The keyboard shortcut of an action of a view, for the interface, which reads it while the
/// widget of the view has the focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionShortcut<'a> {
    pub shortcut: Shortcut,
    pub action: &'a str,
}

/// What an action does when it applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ActionTarget {
    /// Create an object of `class` in the reference `reference` of `parent`.
    Create {
        parent: ObjectId,
        reference: RefId,
        class: ClassId,
    },
    /// Delete these objects, alive, the root excluded; in no order.
    Delete { objects: Vec<ObjectId> },
    /// Do `op` on the source of index `source`.
    Source { op: SourceOp, source: usize },
    /// Add to `model` a package that describes a file to choose.
    ImportModel { model: ObjectId },
    /// Write what the table shows to a file to choose.
    Export { format: ExportFormat },
}

/// The widget that proposes an action, as the action sees it, with the lists whose objects it
/// does not delete.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ActionScope<'a> {
    /// A table: the creations go in its list.
    Table {
        list: TableList,
        /// It shows a row, to export.
        has_rows: bool,
        kept_lists: &'a KeptLists,
    },
    /// A tree: the creations go under the object selected, or in the list of the intermediate
    /// node selected.
    Tree { kept_lists: &'a KeptLists },
}

/// The list where a table creates its objects.
#[derive(Debug, Clone, Copy)]
pub(crate) enum TableList {
    /// The only one that it shows, this reference of this object; `None` if the object that would
    /// hold it is missing.
    Only(Option<(ObjectId, RefId)>),
    /// That of the rows selected, if they are of the same one: the table gathers several.
    OfSelection,
}

/// The object whose list `reference` holds all the objects `selected`; `None` without object, or if
/// one is elsewhere. Another list is known from the first object.
fn common_holder(selected: Selected<'_>, reference: RefId, store: &Store) -> Option<ObjectId> {
    // An object deleted by a transaction not prepared yet has none.
    let holder = |obj| {
        let (parent, list) = store.is_alive(obj).then(|| store.container(obj))??;
        (list == reference).then_some(parent)
    };
    let first = holder(selected.iter().next()?)?;
    selected
        .all(|obj| holder(obj) == Some(first))
        .then_some(first)
}

/// What `action` does in the widget `scope` whose selection is `selected`; `None` if it does not
/// apply. A creation needs no walk of a list, only one look at the container of each object selected
/// in a table that gathers several; a deletion one look at their class, an action on a source one walk up per container of the objects selected: the
/// toolbar computes it at each frame. `flags`: what the document does not say of the sources.
pub(crate) fn target(
    action: CheckedActionKind,
    scope: ActionScope<'_>,
    selected: Selected<'_>,
    context: &AppContext,
    flags: SourceFlags<'_>,
) -> Option<ActionTarget> {
    let document = context.document();
    let store = document.store();
    let model = document.model();
    match action {
        CheckedActionKind::Create {
            owner,
            reference,
            class,
        } => {
            let parent = match scope {
                ActionScope::Table { list, .. } => match list {
                    TableList::Only(list) => list.filter(|&(_, list)| list == reference)?.0,
                    TableList::OfSelection => common_holder(selected, reference, store)?,
                },
                ActionScope::Tree { .. } => match selected {
                    // An intermediate node: only the creations in its list.
                    Selected::List {
                        parent,
                        reference: list,
                    } => (list == reference).then_some(parent)?,
                    _ => selected.single()?,
                },
            };
            // Nothing is created in the branch of a source in read-only mode.
            let applies = store.is_alive(parent)
                && model.is_subclass_of(store.class_of(parent), owner)
                && !store.is_full(parent, reference)
                && context.can_create_in(parent, reference);
            applies.then_some(ActionTarget::Create {
                parent,
                reference,
                class,
            })
        }
        CheckedActionKind::Delete { class } => {
            deletion_applies(class, scope, selected, context).then(|| ActionTarget::Delete {
                objects: selected
                    .objects()
                    .into_iter()
                    // An object deleted by a transaction not prepared yet.
                    .filter(|&obj| store.is_alive(obj))
                    .collect(),
            })
        }
        CheckedActionKind::ImportModel => {
            let model = selected.single()?;
            model_import::can_receive(context, model).then_some(ActionTarget::ImportModel { model })
        }
        CheckedActionKind::Export(format) => {
            let has_rows = matches!(scope, ActionScope::Table { has_rows: true, .. });
            has_rows.then_some(ActionTarget::Export { format })
        }
        // The actions of the window act on no widget: see `menu::window_action_applies`.
        CheckedActionKind::SaveAll
        | CheckedActionKind::Quit
        | CheckedActionKind::ToggleDesign
        | CheckedActionKind::SyncLabels
        | CheckedActionKind::SyncPresentations
        | CheckedActionKind::OpenWindow { .. } => None,
        // The source named, or that of the selection.
        CheckedActionKind::Source { op, source } => {
            let source = source.or_else(|| sources::source_of(selected, context))?;
            sources::applies(op, source, context, flags)
                .then_some(ActionTarget::Source { op, source })
        }
    }
}

/// Whether `action` applies, as [`target`] says, but without copying the selection: the toolbar
/// asks it at each frame, maybe for 100 000 objects selected.
pub(crate) fn applies(
    action: CheckedActionKind,
    scope: ActionScope<'_>,
    selected: Selected<'_>,
    context: &AppContext,
    flags: SourceFlags<'_>,
) -> bool {
    match action {
        CheckedActionKind::Delete { class } => deletion_applies(class, scope, selected, context),
        CheckedActionKind::Create { .. }
        | CheckedActionKind::ImportModel
        | CheckedActionKind::Export(_)
        | CheckedActionKind::Source { .. } => {
            target(action, scope, selected, context, flags).is_some()
        }
        // They act on no widget: see `menu::window_action_applies`, which their entries use.
        CheckedActionKind::SaveAll
        | CheckedActionKind::Quit
        | CheckedActionKind::ToggleDesign
        | CheckedActionKind::SyncLabels
        | CheckedActionKind::SyncPresentations
        | CheckedActionKind::OpenWindow { .. } => false,
    }
}

/// A deletion applies to a selection with at least one object alive, and whose objects alive are
/// all of `class`, if given, and not the root, nor in the branch of a source in read-only mode,
/// nor holding such a branch, nor the object of a source whose branch is a single reference, nor of
/// a list whose objects are not deleted one by one.
/// The objects dead were deleted by a transaction not prepared yet.
fn deletion_applies(
    class: Option<ClassId>,
    scope: ActionScope<'_>,
    selected: Selected<'_>,
    context: &AppContext,
) -> bool {
    let document = context.document();
    let store = document.store();
    let model = document.model();
    let root = store.root();
    let (ActionScope::Table { kept_lists, .. } | ActionScope::Tree { kept_lists }) = scope;
    selected.any(|obj| store.is_alive(obj))
        && selected.all(|obj| {
            !store.is_alive(obj)
                || (Some(obj) != root
                    && class.is_none_or(|class| model.is_subclass_of(store.class_of(obj), class))
                    && context.can_delete(obj)
                    && !kept_lists.holds(store, obj))
        })
}

/// `true` if one of `objects` holds at least one object: it is deleted with its content.
fn has_content(store: &Store, objects: &[ObjectId]) -> bool {
    objects.iter().any(|&obj| {
        store
            .model()
            .class(store.class_of(obj))
            .references()
            .iter()
            .any(|r| r.is_containment() && !store.children(obj, r.id()).is_empty())
    })
}

/// The deletion that waits for the answer of its dialog: the view that asked it, the objects as
/// they were then, the references that designate them, to list in the dialog and to empty for
/// Supprimer et vider les références, and the deleted objects that they designate. Nothing
/// changes the document while the dialog is shown: no action runs over a dialog.
#[derive(Debug, Clone)]
pub(crate) struct PendingDeletion {
    view: String,
    objects: Vec<ObjectId>,
    /// Their labels and their default presentations, deleted with them and not listed.
    companions: Companions,
    referrers: Vec<Referrer>,
    targets: HashSet<ObjectId>,
}

impl PendingDeletion {
    /// The deletion of `objects`, asked by `view`, with the references that designate them or
    /// their descendants, held by objects that the deletion does not remove (see
    /// [`Store::referrers`]); none for a model without non-containment references, where
    /// nothing is walked.
    fn new(context: &AppContext, view: &str, objects: Vec<ObjectId>) -> PendingDeletion {
        let store = context.document().store();
        let mut found = store.referrers(&objects);
        let companions = Companions::of(context, &found.found);
        if !companions.is_empty() {
            // What they hold leaves with them, and they may be designated too.
            let leaving: Vec<ObjectId> = (objects.iter().copied())
                .chain(companions.objects())
                .collect();
            found = store.referrers(&leaving);
        }
        let referrers = (found.found.into_iter())
            .map(|(obj, reference)| Referrer {
                obj,
                reference,
                read_only: context.is_read_only(obj),
            })
            .collect();
        PendingDeletion {
            view: view.to_owned(),
            objects,
            companions,
            referrers,
            targets: found.targets,
        }
    }

    /// `true` if at least one of these references can be emptied, being outside the read-only
    /// sources: the dialog then lets the user choose what becomes of them. Otherwise both
    /// answers would do the same, and the dialog has the single button Supprimer.
    pub(crate) fn clearable(&self) -> bool {
        self.referrers.iter().any(|r| !r.read_only)
    }
}

/// A non-containment reference that designates an object to delete: the object that holds it,
/// the reference, and whether the object is in a read-only source (the reference is then never
/// emptied).
#[derive(Debug, Clone, Copy)]
struct Referrer {
    obj: ObjectId,
    reference: RefId,
    read_only: bool,
}

/// The actions of a view of `app`, and the selection that they see: for a right click on `row`
/// if `context` is `Some(row)`.
struct ViewActions<'a> {
    scope: ActionScope<'a>,
    selected: Selected<'a>,
    toolbar: &'a [CheckedMenuEntry],
    context_menu: &'a [CheckedMenuEntry],
}

fn view_actions<'a>(
    content: &'a ViewContent,
    context: Option<Option<usize>>,
) -> Option<ViewActions<'a>> {
    match content {
        ViewContent::Table(table) => Some(ViewActions {
            scope: ActionScope::Table {
                list: table.creation_list(),
                has_rows: table.has_rows(),
                kept_lists: table.kept_lists(),
            },
            selected: match context {
                Some(row) => table.selected_after_context_click(row),
                None => table.selected(),
            },
            toolbar: table.toolbar(),
            context_menu: table.context_menu(),
        }),
        ViewContent::Tree(tree) => Some(ViewActions {
            scope: ActionScope::Tree {
                kept_lists: tree.kept_lists(),
            },
            selected: match context {
                Some(row) => tree.selected_after_context_click(row),
                None => tree.selected(),
            },
            toolbar: &[],
            context_menu: tree.context_menu(),
        }),
        ViewContent::Form(_) | ViewContent::Chart(_) | ViewContent::Empty => None,
    }
}

impl ViewActions<'_> {
    /// `true` if the view proposes the action of index `index`.
    fn proposes(&self, index: usize) -> bool {
        [self.toolbar, self.context_menu]
            .iter()
            .any(|list| CheckedMenuEntry::actions(list).contains(&index))
    }
}

impl AppState {
    /// Runs the action of the window `action` ([`Intent::WindowAction`]): an action on the source
    /// it names, or the opening of a window. Nothing over a dialog, or if it does not apply.
    pub(crate) fn run_window_action(&mut self, action: &str) {
        if self.dialog_shown() {
            return;
        }
        let Some(app) = &self.app else {
            return;
        };
        let Some(action) = app.actions.iter().find(|a| a.def.id == action) else {
            return;
        };
        let kind = action.def.kind;
        if !menu::window_action_applies(kind, app) {
            return;
        }
        match kind {
            CheckedActionKind::Source {
                op,
                source: Some(source),
            } => self.run_source_action(op, source),
            CheckedActionKind::OpenWindow { window } => self.open_window(window),
            _ => {}
        }
    }

    /// The entries of the toolbar of the table of the view `view`, in their order (see
    /// `menus`): a button greyed out when its action does not apply. Empty for a view without
    /// toolbar.
    pub fn toolbar(&self, view: &str) -> Vec<MenuNode<'_>> {
        self.view_nodes(view, None)
    }

    /// The entries of the context menu of the view `view`, for the selection that a right click
    /// on the row `row` (shown) will give, or the current selection for `None`, a click outside
    /// the rows: the entries whose action applies, in their order, the submenus left empty and
    /// the separators in excess left out. Empty: no menu opens. Changes nothing. In design mode,
    /// those of the layout follow, for any view (see [`AppState::arranges`]).
    pub fn context_menu(&self, view: &str, row: Option<usize>) -> Vec<MenuNode<'_>> {
        let mut nodes = self.view_nodes(view, Some(row));
        let levels = self.arrange_nodes(view);
        if !nodes.is_empty() && !levels.is_empty() {
            nodes.push(MenuNode::Separator);
        }
        nodes.extend(levels);
        nodes
    }

    /// The entries of the menu of the headers of the table `view`: a box per column that the user
    /// shows or hides, in their order, then the entry that resets them. Empty if the user does not
    /// choose them, or for another view.
    pub fn column_menu(&self, view: &str) -> Vec<MenuNode<'_>> {
        let node = self.app.as_ref().and_then(|app| app.layout.view(view));
        match node.map(|node| &node.content) {
            Some(ViewContent::Table(table)) => table.column_nodes(&self.texts.reset_columns),
            _ => Vec::new(),
        }
    }

    /// The application and the actions of the view `view`, if it is a table or a tree.
    fn view_actions(
        &self,
        view: &str,
        context: Option<Option<usize>>,
    ) -> Option<(&OpenedApp, ViewActions<'_>)> {
        if self.is_view_flipped(view) {
            return None;
        }
        let app = self.app.as_ref()?;
        let node = app.layout.view(view)?;
        Some((app, view_actions(&node.content, context)?))
    }

    /// The nodes of the toolbar (`context` `None`) or of the context menu of the view `view`.
    fn view_nodes(&self, view: &str, context: Option<Option<usize>>) -> Vec<MenuNode<'_>> {
        let (Some((app, actions)), Some(builder)) =
            (self.view_actions(view, context), self.node_builder(false))
        else {
            return Vec::new();
        };
        let entries = match context {
            None => actions.toolbar,
            Some(_) => actions.context_menu,
        };
        let applies = |kind: CheckedActionKind| {
            if kind.needs_widget() {
                applies(
                    kind,
                    actions.scope,
                    actions.selected,
                    &app.context,
                    app.source_flags(),
                )
            } else {
                menu::window_action_applies(kind, app)
            }
        };
        // A context menu leaves out what does not apply.
        builder.build(entries, Some(view), context.is_some(), &applies)
    }

    /// The shortcuts of the actions of a widget that the view `view` proposes, in the entries of
    /// its toolbar or its context menu, submenus included, those with more modifiers first: an
    /// interface that ignores the extra modifiers (Ctrl+Shift+N taken for Ctrl+N) reads the most
    /// precise ones first. Those of the actions of the window act everywhere: see
    /// [`AppState::window_shortcuts`]. None while a dialog is shown.
    pub fn shortcuts(&self, view: &str) -> Vec<ActionShortcut<'_>> {
        if self.dialog_shown() {
            return Vec::new();
        }
        let Some((app, actions)) = self.view_actions(view, None) else {
            return Vec::new();
        };
        let mut shortcuts: Vec<ActionShortcut<'_>> = app
            .actions
            .iter()
            .enumerate()
            .filter(|&(index, action)| action.def.kind.needs_widget() && actions.proposes(index))
            .filter_map(|(_, action)| {
                action.def.shortcut.map(|shortcut| ActionShortcut {
                    shortcut,
                    action: &action.def.id,
                })
            })
            .collect();
        // Stable: at equality, the order of `actions`.
        shortcuts.sort_by_key(|s| std::cmp::Reverse(s.shortcut.modifier_count()));
        shortcuts
    }

    /// Runs the action `action` of the view `view` ([`Intent::Action`]): nothing over a dialog,
    /// for an action the view does not propose, or one that does not apply. A creation is done at
    /// once; a deletion opens its dialog.
    pub(crate) fn run_action(&mut self, view: &str, action: &str) {
        if self.dialog_shown() || self.is_view_flipped(view) {
            return;
        }
        let Some(OpenedApp {
            context,
            layout,
            broker,
            actions,
            modified,
            reads_blocked,
            ..
        }) = &mut self.app
        else {
            return;
        };
        let Some(index) = actions.iter().position(|a| a.def.id == action) else {
            return;
        };
        let kind = actions[index].def.kind;
        let target = {
            let Some(node) = layout.view(view) else {
                return;
            };
            let Some(view_actions) = view_actions(&node.content, None) else {
                return;
            };
            if !view_actions.proposes(index) {
                return;
            }
            target(
                kind,
                view_actions.scope,
                view_actions.selected,
                context,
                SourceFlags {
                    modified,
                    reads_blocked: *reads_blocked,
                },
            )
        };
        match target {
            None => {}
            Some(ActionTarget::Create {
                parent,
                reference,
                class,
            }) => {
                let Some(node) = layout.view_mut(view) else {
                    return;
                };
                let store = context.document().store();
                // In a table, just after the last object selected, in the order of the list; in a
                // tree, at the end of the reference.
                let position = match &node.content {
                    ViewContent::Table(table) => {
                        let selected = table.selected();
                        store
                            .children(parent, reference)
                            .iter()
                            .rposition(|&obj| selected.contains(obj))
                            .map_or(Position::End, |last| Position::At(last + 1))
                    }
                    _ => Position::End,
                };
                // The object and its default values in one transaction: the `Edit` is dropped at
                // the end of the block, which records them together.
                let created = {
                    let mut edit = context.document_mut().edit();
                    let created = edit.create_child(parent, reference, position, class);
                    if let Ok(obj) = created {
                        edit.set_defaults(obj);
                    }
                    created
                };
                let obj = match created {
                    Ok(obj) => obj,
                    Err(error) => {
                        // Cannot happen for an action that applies; logged rather than a panic.
                        tracing::error!(action, "action not run: {error}");
                        return;
                    }
                };
                tracing::info!(action, view, "object created");
                let event = match &mut node.content {
                    ViewContent::Table(table) => table.created(obj),
                    ViewContent::Tree(tree) => tree.created(context.document().store(), obj),
                    ViewContent::Form(_) | ViewContent::Chart(_) | ViewContent::Empty => return,
                };
                broker::publish(layout, broker, context.document().store(), view, &event);
                for view in layout.views_mut() {
                    if let ViewContent::Form(form) = &mut view.content {
                        form.focus_created(obj);
                    }
                }
            }
            Some(ActionTarget::Delete { objects }) => {
                self.pending_deletion = Some(PendingDeletion::new(context, view, objects));
                self.dialog = Some(DialogKind::ConfirmDelete);
                self.deletion_lines = self.deletion_text();
            }
            Some(ActionTarget::Source { op, source }) => self.run_source_action(op, source),
            Some(ActionTarget::ImportModel { model }) => self.request_model_file(model),
            Some(ActionTarget::Export { format }) => self.request_export_file(view, format),
        }
    }

    /// An answer that deletes, in the dialog of a deletion ([`Intent::ConfirmDelete`]): the widget
    /// computes the object that will take the place of the objects, the objects are deleted in one
    /// transaction, then the widget selects that object, and sends its selection.
    ///
    /// With [`LinkFate::Clear`], the same transaction first takes away the links to the deleted
    /// objects, except those held by objects of read-only sources; the references left become
    /// unresolved, with the identifiers of their targets, as with [`LinkFate::Keep`].
    pub(crate) fn confirm_deletion(&mut self, fate: LinkFate) {
        if self.dialog != Some(DialogKind::ConfirmDelete) {
            return;
        }
        self.dialog = None;
        let Some(PendingDeletion {
            view,
            objects,
            companions,
            referrers,
            targets,
        }) = self.pending_deletion.take()
        else {
            return;
        };
        let Some(OpenedApp {
            context,
            layout,
            broker,
            ..
        }) = &mut self.app
        else {
            return;
        };
        let Some(node) = layout.view_mut(&view) else {
            return;
        };
        let store = context.document().store();
        // Computed while the objects still exist.
        let deleted: HashSet<ObjectId> = objects.iter().copied().collect();
        let replacement = match &mut node.content {
            ViewContent::Table(table) => table.replacement(&deleted, store),
            ViewContent::Tree(tree) => tree.replacement(&deleted, store),
            ViewContent::Form(_) | ViewContent::Chart(_) | ViewContent::Empty => None,
        };
        let alive: Vec<ObjectId> = objects
            .into_iter()
            .chain(companions.objects())
            .filter(|&obj| store.is_alive(obj))
            .collect();
        // The references of a read-only source are never emptied: the deletion leaves them
        // unresolved, as all of them with Supprimer et garder les identifiants.
        let to_clear: Vec<(ObjectId, RefId)> = match fate {
            LinkFate::Keep => Vec::new(),
            LinkFate::Clear => referrers
                .iter()
                .filter(|r| !r.read_only)
                .map(|r| (r.obj, r.reference))
                .collect(),
        };
        let result = context
            .document_mut()
            .edit()
            .delete_many_clearing(&alive, &to_clear, &targets);
        if let Err(error) = result {
            tracing::error!(view, "deletion not done: {error}");
            return;
        }
        tracing::info!(
            view,
            objects = alive.len(),
            references_cleared = to_clear.len(),
            "objects deleted"
        );
        let event = match &mut node.content {
            ViewContent::Table(table) => table.select_after_deletion(replacement),
            ViewContent::Tree(tree) => tree.select_after_deletion(replacement),
            ViewContent::Form(_) | ViewContent::Chart(_) | ViewContent::Empty => return,
        };
        broker::publish(layout, broker, context.document().store(), &view, &event);
    }

    /// The lines of the dialog of the deletion that waits, in the language of the texts: the
    /// question, with the label of the object or the number of objects, with or without their
    /// content; then, if references designate them, the announce, a line per reference (at most
    /// [`MAX_REFERRER_LINES`]) and the number of the others. Empty without deletion waiting.
    pub(crate) fn deletion_text(&self) -> Vec<String> {
        let (Some(pending), Some(app)) = (self.pending_deletion.as_ref(), self.app.as_ref()) else {
            return Vec::new();
        };
        let store = app.context.document().store();
        let model = app.context.document().model();
        let checked = app.context.app();
        let text = |message: &Message<'_>| self.catalog.text(self.text_language, message);
        // The missing labels of the classes shown were reported at the opening; a missing label
        // of a reference listed here is reported again at each dialog, which is rare.
        let mut lookup = LabelLookup::new(&checked.labels, model, &app.language)
            .with_texts((&self.catalog, self.text_language));
        let shown = pending.referrers.iter().take(MAX_REFERRER_LINES);
        let mut classes: Vec<ClassId> = shown.clone().map(|r| store.class_of(r.obj)).collect();
        if let [obj] = pending.objects[..] {
            classes.push(store.class_of(obj));
        }
        classes.sort();
        classes.dedup();
        let labels = ObjectLabels::new(checked, model, SetId::DEFAULT, classes, &mut lookup);

        let content = has_content(store, &pending.objects);
        let question = match pending.objects[..] {
            [obj] => {
                let label = labels.text(store, obj);
                if content {
                    text(&Message::DeleteOneWithContent { label: &label })
                } else {
                    text(&Message::DeleteOne { label: &label })
                }
            }
            _ if content => text(&Message::DeleteManyWithContent {
                count: pending.objects.len(),
            }),
            _ => text(&Message::DeleteMany {
                count: pending.objects.len(),
            }),
        };
        let mut lines = vec![question];
        let count = pending.companions.labels.len();
        if count > 0 {
            lines.push(text(&Message::DeleteLabels { count }));
        }
        let count = pending.companions.presentations.len();
        if count > 0 {
            lines.push(text(&Message::DeletePresentations { count }));
        }
        if pending.referrers.is_empty() {
            return lines;
        }
        lines.push(text(&Message::DeleteReferrers));
        for referrer in shown {
            let label = labels.text(store, referrer.obj);
            let class = store.class_of(referrer.obj);
            let feature = lookup.shown(class, Shown::Link(referrer.reference));
            let (label, feature) = (label.as_str(), feature.as_str());
            lines.push(if referrer.read_only {
                text(&Message::DeleteReferrerReadOnly { label, feature })
            } else {
                text(&Message::DeleteReferrer { label, feature })
            });
        }
        let others = pending.referrers.len().saturating_sub(MAX_REFERRER_LINES);
        if others > 0 {
            lines.push(text(&Message::MoreLines { count: others }));
        }
        lines
    }
}

impl Intent {
    /// The action of the window `action`: an entry of the menu bar, a shortcut.
    pub fn window_action(action: &str) -> Intent {
        Intent::WindowAction {
            action: action.to_owned(),
        }
    }

    /// The action `action` of the view `view`: a button of the toolbar, an entry of the context
    /// menu, a shortcut.
    pub fn action(view: &str, action: &str) -> Intent {
        Intent::Action {
            view: view.to_owned(),
            action: action.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
