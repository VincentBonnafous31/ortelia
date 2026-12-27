//! The layout of the window arranged where it is seen, in design mode (specification
//! `layout-editor`, design D374 to D386 and D405 to D408): the entries that a right click in the
//! main window shows, and their gestures.
//!
//! A gesture never changes the layout shown: it is one transaction on the configuration edited,
//! in the document of the application of design, and the main window follows it by the preview,
//! as any other change. The views, the splits and the tab stacks are named by their identifiers,
//! which the configuration shown and the one edited share as long as the preview follows.

use std::borrow::Cow;

use ortelia_config::Direction;
use ortelia_model::document::Edit;
use ortelia_model::metamodel::{AttrId, BuiltinModel, ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Position, Store, StoreError};
use ortelia_model::value::{Value, parse_canonical};

use crate::broker::{self, Event};
use crate::layout::{LayoutNode, SplitNode, ViewContent};
use crate::menu::MenuNode;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::view_config::ViewState;
use crate::{AppState, DialogKind, Intent, OpenedApp, bounded_window_size, configuration};

/// A difference of share below this is a rounding.
const SHARE_TOLERANCE: f32 = 1e-5;

/// How a container of the window lays out its children: a split, or a tab stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildrenLayout {
    SideBySide,
    Stacked,
    Tabs,
}

impl ChildrenLayout {
    /// The direction of the split; `None` for a tab stack.
    fn direction(self) -> Option<Direction> {
        match self {
            ChildrenLayout::SideBySide => Some(Direction::Horizontal),
            ChildrenLayout::Stacked => Some(Direction::Vertical),
            ChildrenLayout::Tabs => None,
        }
    }
}

/// The side of a content where a view is added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Above,
    Below,
}

impl Side {
    fn direction(self) -> Direction {
        match self {
            Side::Right | Side::Left => Direction::Horizontal,
            Side::Above | Side::Below => Direction::Vertical,
        }
    }

    /// `true` if the view added comes before the one it is added to.
    fn is_before(self) -> bool {
        matches!(self, Side::Left | Side::Above)
    }
}

/// A gesture on the layout of the main window, in design mode.
#[derive(Debug, Clone, PartialEq)]
pub enum ArrangeIntent {
    /// Adds an empty view beside the content `beside`, whose place is cut in two.
    AddView { beside: String, side: Side },
    /// Adds an empty view in a tab: after `beside` in the tab stack that holds it, at the end of
    /// `beside` if it is a tab stack, else in a new stack put in its place.
    AddTab { beside: String },
    /// Puts an empty view in a window without content.
    AddFirstView,
    /// Asks, by a dialog, whether to delete the view.
    AskRemoveView { view: String },
    /// The answer of that dialog that deletes the view.
    RemoveView { view: String },
    /// Lays out the children of a split or of a tab stack in another way: one becomes the other
    /// if needed.
    SetLayout {
        container: String,
        layout: ChildrenLayout,
    },
    /// Exchanges a child of a tab stack with the next one, or with the previous one.
    MoveTab { tab: String, forward: bool },
    /// Reverses the order of the children of a split.
    Reverse { split: String },
    /// Gives the same share to each child of a split.
    Equalize { split: String },
    /// Declares the current size of the window.
    KeepSize,
    /// Shows a content, or the window (`None`), in the window of design.
    Configure { content: Option<String> },
}

/// The texts of the entries and of the button, in the current language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArrangeTexts {
    window: String,
    add: String,
    right: String,
    left: String,
    above: String,
    below: String,
    in_tab: String,
    configure: String,
    side_by_side: String,
    stacked: String,
    in_tabs: String,
    tab_left: String,
    tab_right: String,
    reverse: String,
    equalize: String,
    keep_size: String,
    busy: String,
    /// The first words of the identifiers given.
    view_prefix: String,
    split_prefix: String,
    tabs_prefix: String,
}

impl ArrangeTexts {
    pub(crate) fn new(catalog: &Catalog, language: TextLanguage) -> ArrangeTexts {
        let text = |message| catalog.text(language, &message);
        ArrangeTexts {
            window: text(Message::ArrangeWindow),
            add: text(Message::ArrangeAdd),
            right: text(Message::ArrangeRight),
            left: text(Message::ArrangeLeft),
            above: text(Message::ArrangeAbove),
            below: text(Message::ArrangeBelow),
            in_tab: text(Message::ArrangeInTab),
            configure: text(Message::ArrangeConfigure),
            side_by_side: text(Message::ArrangeSideBySide),
            stacked: text(Message::ArrangeStacked),
            in_tabs: text(Message::ArrangeInTabs),
            tab_left: text(Message::ArrangeTabLeft),
            tab_right: text(Message::ArrangeTabRight),
            reverse: text(Message::ArrangeReverse),
            equalize: text(Message::ArrangeEqualize),
            keep_size: text(Message::ArrangeKeepSize),
            busy: text(Message::ArrangeBusy),
            view_prefix: text(Message::NewViewPrefix),
            split_prefix: text(Message::NewSplitPrefix),
            tabs_prefix: text(Message::NewTabsPrefix),
        }
    }

    /// Why nothing can be arranged for now.
    pub(crate) fn busy(&self) -> &str {
        &self.busy
    }
}

/// The button of a window without content, in design mode.
#[derive(Debug, Clone, PartialEq)]
pub struct FirstViewButton<'a> {
    pub text: &'a str,
    pub enabled: bool,
    pub intent: Intent,
}

/// Whether the layout can be arranged, in design mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrangement {
    Free,
    /// The main window does not show the configuration edited.
    Stale,
    /// A form of the main window has changes to apply, or a dialog waits for its answer.
    Busy,
}

// --- The window in the document of the application of design ---

/// The object `Window` of the configuration edited, and the features of its contents.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EditedWindow {
    window: ObjectId,
    width: AttrId,
    height: AttrId,
    content: RefId,
    view: ClassId,
    pub(crate) widget: RefId,
    empty: ClassId,
    container: ClassId,
    split: ClassId,
    children: RefId,
    direction: AttrId,
    stack: ClassId,
    pub(crate) id: AttrId,
    weight: AttrId,
    title: RefId,
}

/// What a gesture creates.
#[derive(Default)]
struct Created {
    /// A split or a tab stack.
    container: Option<ObjectId>,
    /// The view added, and its identifier.
    view: Option<(ObjectId, String)>,
}

impl EditedWindow {
    /// `None` without configuration, or if it has no window.
    pub(crate) fn of(store: &Store) -> Option<EditedWindow> {
        let application = configuration::application(store)?;
        let model = store.model();
        let class = |name| model.builtin_class(BuiltinModel::App, name);
        let held = model
            .class(store.class_of(application))
            .reference("window")?;
        let window = *store.children(application, held).first()?;
        let window_class = model.class(store.class_of(window));
        let (view, container) = (class("View")?, class("Container")?);
        let (split, stack) = (class("Split")?, class("TabStack")?);
        Some(EditedWindow {
            window,
            width: window_class.attribute("width")?,
            height: window_class.attribute("height")?,
            content: window_class.reference("content")?,
            view,
            widget: model.class(view).reference("widget")?,
            empty: class("Empty")?,
            container,
            split,
            children: model.class(container).reference("children")?,
            direction: model.class(split).attribute("direction")?,
            stack,
            id: model.class(split).attribute("id")?,
            weight: model.class(split).attribute("weight")?,
            title: model.class(split).reference("title")?,
        })
    }

    /// `true` for a split or a tab stack.
    fn is_container(self, store: &Store, obj: ObjectId) -> bool {
        (store.model()).is_subclass_of(store.class_of(obj), self.container)
    }

    /// The contents of the window, each before its children.
    pub(crate) fn contents(self, store: &Store) -> Vec<ObjectId> {
        let mut found = Vec::new();
        let mut left = store.children(self.window, self.content).to_vec();
        while let Some(obj) = left.pop() {
            found.push(obj);
            if self.is_container(store, obj) {
                left.extend(store.children(obj, self.children).iter().rev());
            }
        }
        found
    }

    pub(crate) fn id_of(self, store: &Store, obj: ObjectId) -> &str {
        match store.get(obj, self.id) {
            Value::Str(id) => id,
            _ => "",
        }
    }

    /// The content `id`.
    pub(crate) fn find(self, store: &Store, id: &str) -> Option<ObjectId> {
        (self.contents(store).into_iter()).find(|&obj| self.id_of(store, obj) == id)
    }

    /// The split `id`.
    fn find_split(self, store: &Store, id: &str) -> Option<ObjectId> {
        (self.find(store, id)).filter(|&obj| store.class_of(obj) == self.split)
    }

    fn weight_of(self, store: &Store, obj: ObjectId) -> Option<f64> {
        match store.get(obj, self.weight) {
            Value::Float(weight) => Some(weight),
            _ => None,
        }
    }

    fn set_weight(
        self,
        edit: &mut Edit<'_>,
        obj: ObjectId,
        weight: Option<f64>,
    ) -> Result<(), StoreError> {
        edit.set(obj, self.weight, weight.map_or(Value::Unset, Value::Float))
    }

    /// Gives `to` the weight and the title of `from`, whose place it takes: they are those of the
    /// place, not of what it holds. A place without title leaves its own to `to`.
    fn take_place(
        self,
        edit: &mut Edit<'_>,
        from: ObjectId,
        to: ObjectId,
    ) -> Result<(), StoreError> {
        let weight = self.weight_of(edit.store(), from);
        self.set_weight(edit, to, weight)?;
        edit.move_link(from, to, self.title)
    }

    /// An identifier that no content has: `prefix`, then the first free number.
    fn new_id(self, store: &Store, prefix: &str) -> String {
        let contents = self.contents(store);
        (1..)
            .map(|number| format!("{prefix}-{number}"))
            .find(|id| contents.iter().all(|&obj| self.id_of(store, obj) != id))
            .expect("a free number")
    }

    fn direction_value(self, model: &Model, direction: Direction) -> Value<'static> {
        let name = match direction {
            Direction::Horizontal => "horizontal",
            Direction::Vertical => "vertical",
        };
        let attr_type = model.attribute(self.direction).attr_type();
        parse_canonical(model, attr_type, name).unwrap_or(Value::Unset)
    }

    /// Creates an empty view named `id` at the place given.
    fn create_view(
        self,
        edit: &mut Edit<'_>,
        (parent, reference, position): (ObjectId, RefId, Position),
        id: &str,
    ) -> Result<ObjectId, StoreError> {
        let view = edit.create_child(parent, reference, position, self.view)?;
        edit.set(view, self.id, Value::Str(id))?;
        edit.create_child(view, self.widget, Position::End, self.empty)?;
        Ok(view)
    }

    /// Puts a new split in the place of `obj`, which holds it and an empty view.
    fn add_view(
        self,
        edit: &mut Edit<'_>,
        obj: ObjectId,
        side: Side,
        texts: &ArrangeTexts,
    ) -> Result<Created, StoreError> {
        let view_id = self.new_id(edit.store(), &texts.view_prefix);
        let split_id = self.new_id(edit.store(), &texts.split_prefix);
        let direction = self.direction_value(edit.store().model(), side.direction());
        let Some(split) = edit.enclose(obj, self.split, self.children) else {
            return Ok(Created::default());
        };
        edit.set(split, self.id, Value::Str(&split_id))?;
        edit.set(split, self.direction, direction)?;
        self.take_place(edit, obj, split)?;
        let position = if side.is_before() {
            Position::At(0)
        } else {
            Position::End
        };
        let view = self.create_view(edit, (split, self.children, position), &view_id)?;
        for child in [obj, view] {
            self.set_weight(edit, child, Some(50.0))?;
        }
        Ok(Created {
            container: Some(split),
            view: Some((view, view_id)),
        })
    }

    /// Adds an empty view in a tab: see [`ArrangeIntent::AddTab`].
    fn add_tab(
        self,
        edit: &mut Edit<'_>,
        obj: ObjectId,
        texts: &ArrangeTexts,
    ) -> Result<Created, StoreError> {
        let store = edit.store();
        let view_id = self.new_id(store, &texts.view_prefix);
        let mut container = None;
        let (stack, position) = if store.class_of(obj) == self.stack {
            (obj, Position::End)
        } else if let Some((stack, rank)) = self.tab_place(store, obj) {
            (stack, Position::At(rank + 1))
        } else {
            let stack_id = self.new_id(store, &texts.tabs_prefix);
            let weight = self.weight_of(store, obj);
            let Some(stack) = edit.enclose(obj, self.stack, self.children) else {
                return Ok(Created::default());
            };
            edit.set(stack, self.id, Value::Str(&stack_id))?;
            // The title stays on its content, which is now a tab.
            self.set_weight(edit, stack, weight)?;
            self.set_weight(edit, obj, None)?;
            container = Some(stack);
            (stack, Position::End)
        };
        let view = self.create_view(edit, (stack, self.children, position), &view_id)?;
        Ok(Created {
            container,
            view: Some((view, view_id)),
        })
    }

    /// The tab stack that holds `obj`, and the rank of its tab.
    fn tab_place(self, store: &Store, obj: ObjectId) -> Option<(ObjectId, usize)> {
        let (parent, _, rank) = store.rank_of(obj)?;
        (store.class_of(parent) == self.stack).then_some((parent, rank))
    }

    /// Puts in the place of `container`, a split or a tab stack, one of class `class` with the
    /// same identifier and the same children, which stay the same objects.
    fn convert(
        self,
        edit: &mut Edit<'_>,
        container: ObjectId,
        class: ClassId,
    ) -> Result<Option<ObjectId>, StoreError> {
        let store = edit.store();
        let id = self.id_of(store, container).to_owned();
        let children = store.children(container, self.children).to_vec();
        let Some(new) = edit.enclose(container, class, self.children) else {
            return Ok(None);
        };
        for (index, child) in children.into_iter().enumerate() {
            edit.move_to(child, new, self.children, index);
        }
        self.take_place(edit, container, new)?;
        edit.delete(container)?;
        edit.set(new, self.id, Value::Str(&id))?;
        Ok(Some(new))
    }

    /// Deletes `view`; a split or a tab stack left with one child gives it its place.
    fn remove(self, edit: &mut Edit<'_>, view: ObjectId) -> Result<(), StoreError> {
        let store = edit.store();
        let holder = store.container(view).map(|(parent, _)| parent);
        let Some(parent) = holder.filter(|&parent| self.is_container(store, parent)) else {
            return edit.delete(view);
        };
        // Two at least: the check of the configuration refuses a container of one child.
        let children = store.children(parent, self.children);
        let others: Vec<ObjectId> = children.iter().copied().filter(|&c| c != view).collect();
        if let [other] = others[..] {
            self.take_place(edit, parent, other)?;
            edit.replace_by_child(other);
            return Ok(());
        }
        // Without weight, a child has the mean of the others, which would change.
        let weights: Vec<f64> = (children.iter())
            .filter_map(|&child| self.weight_of(store, child))
            .collect();
        if !weights.is_empty() {
            let mean = ortelia_config::default_weight(&weights);
            for other in others {
                if self.weight_of(edit.store(), other).is_none() {
                    self.set_weight(edit, other, Some(mean))?;
                }
            }
        }
        edit.delete(view)
    }

    /// Applies `intent`, one that changes the document, in the transaction `edit`. Gives what it
    /// creates.
    fn apply(
        self,
        edit: &mut Edit<'_>,
        intent: &ArrangeIntent,
        texts: &ArrangeTexts,
        size: (u32, u32),
    ) -> Result<Created, StoreError> {
        match intent {
            ArrangeIntent::AddView { beside, side } => {
                if let Some(obj) = self.find(edit.store(), beside) {
                    return self.add_view(edit, obj, *side, texts);
                }
            }
            ArrangeIntent::AddTab { beside } => {
                if let Some(obj) = self.find(edit.store(), beside) {
                    return self.add_tab(edit, obj, texts);
                }
            }
            ArrangeIntent::AddFirstView => {
                if edit.store().children(self.window, self.content).is_empty() {
                    let id = self.new_id(edit.store(), &texts.view_prefix);
                    let place = (self.window, self.content, Position::End);
                    let view = self.create_view(edit, place, &id)?;
                    return Ok(Created {
                        container: None,
                        view: Some((view, id)),
                    });
                }
            }
            ArrangeIntent::RemoveView { view } => {
                let found = self.find(edit.store(), view);
                if let Some(obj) = found.filter(|&obj| edit.store().class_of(obj) == self.view) {
                    self.remove(edit, obj)?;
                }
            }
            ArrangeIntent::SetLayout { container, layout } => {
                let found = self.find(edit.store(), container);
                let found = found.filter(|&obj| self.is_container(edit.store(), obj));
                let direction = layout.direction();
                let class = direction.map_or(self.stack, |_| self.split);
                let mut created = Created::default();
                let laid_out = match found {
                    Some(obj) if edit.store().class_of(obj) != class => {
                        created.container = self.convert(edit, obj, class)?;
                        created.container
                    }
                    found => found,
                };
                if let (Some(split), Some(direction)) = (laid_out, direction) {
                    let value = self.direction_value(edit.store().model(), direction);
                    edit.set(split, self.direction, value)?;
                }
                return Ok(created);
            }
            ArrangeIntent::MoveTab { tab, forward } => {
                let store = edit.store();
                let found = self.find(store, tab);
                if let Some((obj, (stack, rank))) =
                    found.and_then(|obj| Some((obj, self.tab_place(store, obj)?)))
                    && let Some(to) = if *forward {
                        Some(rank + 1)
                    } else {
                        rank.checked_sub(1)
                    }
                {
                    // Nothing past the end.
                    edit.move_to(obj, stack, self.children, to);
                }
            }
            ArrangeIntent::Reverse { split } => {
                if let Some(obj) = self.find_split(edit.store(), split) {
                    for child in edit.store().children(obj, self.children).to_vec() {
                        edit.move_to(child, obj, self.children, 0);
                    }
                }
            }
            ArrangeIntent::Equalize { split } => {
                if let Some(obj) = self.find_split(edit.store(), split) {
                    for child in edit.store().children(obj, self.children).to_vec() {
                        self.set_weight(edit, child, None)?;
                    }
                }
            }
            ArrangeIntent::KeepSize => {
                edit.set(self.window, self.width, Value::Int(size.0.into()))?;
                edit.set(self.window, self.height, Value::Int(size.1.into()))?;
            }
            // Change nothing in the document.
            ArrangeIntent::AskRemoveView { .. } | ArrangeIntent::Configure { .. } => {}
        }
        Ok(Created::default())
    }
}

/// Whole percentages of `parts`, shares that add up to 1: at least 1 each, 100 in all, each the
/// nearest possible. `None` for more than a hundred shares.
fn percentages(parts: &[f32]) -> Option<Vec<u32>> {
    if parts.is_empty() || parts.len() > 100 {
        return None;
    }
    let exact: Vec<f64> = parts.iter().map(|&p| f64::from(p) * 100.0).collect();
    let mut rounded: Vec<u32> = exact.iter().map(|e| (e.floor() as u32).max(1)).collect();
    loop {
        let total: u32 = rounded.iter().sum();
        // What each is short of: the greatest gets one more, or the smallest gives one.
        let short = |i: usize| exact[i] - f64::from(rounded[i]);
        let indexes = 0..rounded.len();
        // The first of equal ones: `max_by` would take the last.
        if total < 100 {
            let i = indexes
                .rev()
                .max_by(|&a, &b| short(a).total_cmp(&short(b)))?;
            rounded[i] += 1;
        } else if total > 100 {
            let i = (indexes.filter(|&i| rounded[i] > 1))
                .min_by(|&a, &b| short(a).total_cmp(&short(b)))?;
            rounded[i] -= 1;
        } else {
            return Some(rounded);
        }
    }
}

// --- What the main window shows ---

/// The contents from the view `view` up to `node`, the nearest first.
fn path_to<'a>(node: &'a LayoutNode, view: &str) -> Option<Vec<&'a LayoutNode>> {
    if let LayoutNode::View(found) = node {
        return (found.id() == view).then(|| vec![node]);
    }
    let mut path = (node.children().iter()).find_map(|child| path_to(child, view))?;
    path.push(node);
    Some(path)
}

/// The shares of the children of a split, by their identifiers.
struct Shares {
    split: String,
    children: Vec<(String, f32)>,
}

impl Shares {
    fn of(split: &SplitNode) -> Shares {
        let ids = split.children().iter().map(|child| child.id().to_owned());
        Shares {
            split: split.id().to_owned(),
            children: ids.zip(split.parts().iter().copied()).collect(),
        }
    }
}

fn item(label: &str, enabled: bool, intent: Intent) -> MenuNode<'_> {
    MenuNode::Item {
        label,
        shortcut: None,
        enabled,
        intent,
        checked: None,
    }
}

fn gesture(label: &str, intent: ArrangeIntent) -> MenuNode<'_> {
    item(label, true, Intent::Arrange(intent))
}

/// A submenu; `outline`: the content to outline while it is open.
fn submenu<'a>(
    label: Cow<'a, str>,
    entries: Vec<MenuNode<'a>>,
    outline: Option<&'a str>,
) -> MenuNode<'a> {
    MenuNode::Menu {
        label,
        enabled: true,
        entries,
        outline,
    }
}

impl AppState {
    /// `true` while the layout of the window is arranged in it: the whole of each view then
    /// has the context menu of [`AppState::context_menu`], which is never empty.
    pub fn arranges(&self) -> bool {
        self.design.is_some()
    }

    pub(crate) fn arrangement(&self) -> Option<Arrangement> {
        let design = self.design()?;
        Some(if self.stale.is_some() {
            Arrangement::Stale
        } else if self.preview_waits() || self.design_waits() || design.dialog_shown() {
            Arrangement::Busy
        } else {
            Arrangement::Free
        })
    }

    /// The size of the main window, as `window` declares one.
    fn size_to_keep(&self) -> (u32, u32) {
        let (width, height) = self.reported_window_size();
        let whole = |size: f32| bounded_window_size(size).round() as u32;
        (whole(width), whole(height))
    }

    /// The entries of the layout in the context menu of the view `view`, or of the window
    /// without content: a submenu per level. Empty out of the design mode.
    pub(crate) fn arrange_nodes(&self, view: Option<&str>) -> Vec<MenuNode<'_>> {
        let (Some(arrangement), Some(app)) = (self.arrangement(), &self.app) else {
            return Vec::new();
        };
        let texts = &self.texts.arrange;
        match arrangement {
            Arrangement::Free => {}
            Arrangement::Stale => {
                return vec![item(&self.texts.preview_stale, true, Intent::ShowPreview)];
            }
            Arrangement::Busy => return vec![item(&texts.busy, false, Intent::ShowPreview)],
        }
        let path = (view.zip(app.layout.root.as_ref()))
            .and_then(|(view, root)| path_to(root, view))
            .unwrap_or_default();
        let mut nodes: Vec<MenuNode<'_>> = (path.into_iter())
            .map(|node| self.level_nodes(node))
            .collect();
        let window = &app.context.app().window;
        let kept = window.width.zip(window.height) == Some(self.size_to_keep());
        let entries = vec![
            item(
                &texts.keep_size,
                !kept,
                Intent::Arrange(ArrangeIntent::KeepSize),
            ),
            gesture(&texts.configure, ArrangeIntent::Configure { content: None }),
        ];
        nodes.push(submenu(Cow::Borrowed(&texts.window), entries, None));
        nodes
    }

    /// The submenu of a content.
    fn level_nodes<'a>(&'a self, node: &'a LayoutNode) -> MenuNode<'a> {
        let texts = &self.texts.arrange;
        let id = node.id();
        let add = |label, side| {
            let beside = id.to_owned();
            gesture(label, ArrangeIntent::AddView { beside, side })
        };
        let sides = vec![
            add(&texts.right, Side::Right),
            add(&texts.left, Side::Left),
            add(&texts.above, Side::Above),
            add(&texts.below, Side::Below),
            gesture(
                &texts.in_tab,
                ArrangeIntent::AddTab {
                    beside: id.to_owned(),
                },
            ),
        ];
        let mut entries = vec![submenu(Cow::Borrowed(&texts.add), sides, None)];
        let current = match node {
            LayoutNode::View(_) => None,
            LayoutNode::Split(split) => Some(match split.direction() {
                Direction::Horizontal => ChildrenLayout::SideBySide,
                Direction::Vertical => ChildrenLayout::Stacked,
            }),
            LayoutNode::TabStack(_) => Some(ChildrenLayout::Tabs),
        };
        if current.is_some() {
            let layouts = [
                (&texts.side_by_side, ChildrenLayout::SideBySide),
                (&texts.stacked, ChildrenLayout::Stacked),
                (&texts.in_tabs, ChildrenLayout::Tabs),
            ];
            let others = (layouts.into_iter()).filter(|&(_, layout)| Some(layout) != current);
            entries.extend(others.map(|(label, layout)| {
                let container = id.to_owned();
                gesture(label, ArrangeIntent::SetLayout { container, layout })
            }));
        }
        match node {
            LayoutNode::View(_) => {}
            LayoutNode::Split(_) => {
                let split = || id.to_owned();
                entries.extend([
                    gesture(&texts.reverse, ArrangeIntent::Reverse { split: split() }),
                    gesture(&texts.equalize, ArrangeIntent::Equalize { split: split() }),
                ]);
            }
            LayoutNode::TabStack(stack) => {
                let (current, count) = (stack.current(), stack.children().len());
                let shift = |label, forward, enabled| {
                    let tab = stack.children()[current].id().to_owned();
                    let intent = ArrangeIntent::MoveTab { tab, forward };
                    item(label, enabled, Intent::Arrange(intent))
                };
                entries.extend([
                    shift(&texts.tab_left, false, current > 0),
                    shift(&texts.tab_right, true, current + 1 < count),
                ]);
            }
        }
        let content = Some(id.to_owned());
        entries.push(gesture(
            &texts.configure,
            ArrangeIntent::Configure { content },
        ));
        let message = match node {
            LayoutNode::View(_) => {
                let view = id.to_owned();
                entries.push(MenuNode::Separator);
                entries.push(gesture(
                    &self.texts.button_delete,
                    ArrangeIntent::AskRemoveView { view },
                ));
                Message::ArrangeView { id }
            }
            LayoutNode::Split(_) => Message::ArrangeSplit { id },
            LayoutNode::TabStack(_) => Message::ArrangeTabs { id },
        };
        let label = self.catalog.text(self.text_language, &message);
        submenu(Cow::Owned(label), entries, Some(id))
    }

    /// The entries of the context menu of a window without content; empty out of the design
    /// mode.
    pub fn window_menu(&self) -> Vec<MenuNode<'_>> {
        self.arrange_nodes(None)
    }

    /// The button in the middle of a window without content; `None` out of the design mode.
    pub fn first_view_button(&self) -> Option<FirstViewButton<'_>> {
        let arrangement = self.arrangement()?;
        if self.app.as_ref()?.layout.root.is_some() {
            return None;
        }
        Some(FirstViewButton {
            text: &self.texts.arrange.add,
            enabled: arrangement == Arrangement::Free,
            intent: Intent::Arrange(ArrangeIntent::AddFirstView),
        })
    }

    /// The lines of the dialog that asks whether to delete a view.
    pub(crate) fn removal_text(&self) -> Vec<String> {
        let view = self.pending_removal.as_deref().unwrap_or_default();
        vec![(self.catalog).text(self.text_language, &Message::RemoveViewText { view })]
    }

    // --- The gestures ---

    /// Applies a gesture of the main window, if the layout can be arranged.
    pub(crate) fn arrange(&mut self, intent: ArrangeIntent) {
        if let ArrangeIntent::RemoveView { .. } = intent {
            if self.dialog != Some(DialogKind::RemoveView) {
                return;
            }
            self.dispatch_one(Intent::CloseDialog);
            // What changed in the window of design meanwhile waited for the dialog.
            self.refresh_preview();
        }
        if self.arrangement() != Some(Arrangement::Free) {
            return;
        }
        match intent {
            ArrangeIntent::AskRemoveView { view } => {
                self.pending_removal = Some(view);
                self.dialog = Some(DialogKind::RemoveView);
                self.dialog_lines = self.dialog_text();
            }
            ArrangeIntent::Configure { content } => self.show_in_design(content.as_deref()),
            intent => self.change_window(&intent),
        }
    }

    /// Changes the configuration edited, then makes the main window follow it.
    fn change_window(&mut self, intent: &ArrangeIntent) {
        let shares = self.shares_after(intent);
        let size = self.size_to_keep();
        let texts = self.texts.arrange.clone();
        let created = self.with_design(|design| {
            let change = |window: EditedWindow, edit: &mut Edit<'_>| {
                window.apply(edit, intent, &texts, size)
            };
            let created = design.edit_window(change)?;
            if let Some(container) = created.container {
                design.unfold_in_trees(container);
            }
            Some(created)
        });
        let added = created.flatten().and_then(|created| created.view);
        // A view added shows at once its configuration.
        if let (Some((view, _)), Some(session)) = (&added, &mut self.design) {
            session.views.insert(*view, ViewState::flipped());
        }
        tracing::info!(gesture = ?intent, "layout arranged");
        self.refresh_preview();
        if let (Some((_, view)), Some(app)) = (&added, &mut self.app) {
            app.layout.reveal(view);
        }
        if let Some(shares) = shares {
            self.show_shares(&shares);
        }
    }

    /// The shares that a split must show after `intent`, when those of the configuration may
    /// not say it: the user may have set others.
    fn shares_after(&self, intent: &ArrangeIntent) -> Option<Shares> {
        let root = self.app.as_ref()?.layout.root.as_ref()?;
        match intent {
            ArrangeIntent::Reverse { split } => {
                let mut shares = Shares::of(root.split(split)?);
                shares.children.reverse();
                Some(shares)
            }
            ArrangeIntent::Equalize { split } => {
                let mut shares = Shares::of(root.split(split)?);
                shares.children.iter_mut().for_each(|child| child.1 = 1.0);
                Some(shares)
            }
            ArrangeIntent::RemoveView { view } => {
                let path = path_to(root, view)?;
                let LayoutNode::Split(split) = path.get(1)? else {
                    return None;
                };
                let mut shares = Shares::of(split);
                shares.children.retain(|(id, _)| id != view);
                Some(shares)
            }
            _ => None,
        }
    }

    /// Shows `shares`, if the split has the same children; the interface draws it anew.
    fn show_shares(&mut self, shares: &Shares) {
        let split = (self.app.as_mut()).and_then(|app| app.layout.split_mut(&shares.split));
        let Some(split) = split else {
            return;
        };
        let ids = shares.children.iter().map(|(id, _)| id.as_str());
        if !split.children().iter().map(LayoutNode::id).eq(ids) {
            return;
        }
        let before = split.parts().to_vec();
        let values: Vec<f32> = shares.children.iter().map(|&(_, share)| share).collect();
        split.set_parts(&values);
        let moved = |(a, b): (&f32, &f32)| (a - b).abs() > SHARE_TOLERANCE;
        if before.iter().zip(split.parts()).any(moved) {
            self.generation += 1;
        }
    }

    /// The user released a separator of the split `id`: in design mode, its shares are written
    /// in the configuration edited, as whole percentages, unless its split has other children.
    pub(crate) fn split_released(&mut self, id: &str) {
        let root = (self.app.as_ref()).and_then(|app| app.layout.root.as_ref());
        let Some(split) = root.and_then(|root| root.split(id)) else {
            return;
        };
        let Some(weights) = percentages(split.parts()) else {
            return;
        };
        let mut shares = Shares::of(split);
        for (child, weight) in shares.children.iter_mut().zip(weights) {
            child.1 = weight as f32;
        }
        let write = |window: EditedWindow, edit: &mut Edit<'_>| {
            let store = edit.store();
            let Some(split) = window.find_split(store, id) else {
                return Ok(false);
            };
            let children = store.children(split, window.children).to_vec();
            let ids = shares.children.iter().map(|(id, _)| id.as_str());
            if !(children.iter().map(|&c| window.id_of(store, c))).eq(ids) {
                return Ok(false);
            }
            for (&child, &(_, share)) in children.iter().zip(&shares.children) {
                window.set_weight(edit, child, Some(share.into()))?;
            }
            Ok(true)
        };
        let written = self.with_design(|design| design.edit_window(write));
        if written.flatten() == Some(true) {
            self.refresh_preview();
            self.show_shares(&shares);
        }
    }

    /// In the application of design: changes the window of the configuration edited in one
    /// transaction. Gives what `change` gives.
    pub(crate) fn edit_window<R>(
        &mut self,
        change: impl FnOnce(EditedWindow, &mut Edit<'_>) -> Result<R, StoreError>,
    ) -> Option<R> {
        let context = &mut self.app.as_mut()?.context;
        let window = EditedWindow::of(context.document().store())?;
        change(window, &mut context.document_mut().edit())
            .inspect_err(|error| tracing::warn!(%error, "the layout was not wholly arranged"))
            .ok()
    }

    /// Unfolds the node of `obj`, just created, in the trees of the application of design.
    fn unfold_in_trees(&mut self, obj: ObjectId) {
        let Some(app) = &mut self.app else {
            return;
        };
        for view in app.layout.views_mut() {
            if let ViewContent::Tree(tree) = &mut view.content {
                tree.unfold(obj);
            }
        }
    }

    /// Selects a content or the window (`None`) in the window of design, as a click on its
    /// node would, and brings that window to the front.
    fn show_in_design(&mut self, content: Option<&str>) {
        if let Some(session) = &mut self.design {
            session.bring_to_front();
        }
        self.with_design(|design| {
            let OpenedApp {
                context,
                layout,
                broker,
                ..
            } = design.app.as_mut()?;
            let store = context.document().store();
            let window = EditedWindow::of(store)?;
            let obj = match content {
                Some(id) => window.find(store, id)?,
                None => window.window,
            };
            let event = Event::select(vec![obj]);
            broker::deliver_to_all(layout, broker, store, &event);
            Some(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::percentages;

    #[test]
    fn whole_percentages() {
        assert_eq!(percentages(&[0.5472, 0.4528]), Some(vec![55, 45]));
        assert_eq!(percentages(&[1.0 / 3.0; 3]), Some(vec![34, 33, 33]));
        assert_eq!(percentages(&[0.999, 0.001]), Some(vec![99, 1]));
        assert_eq!(percentages(&[0.99, 0.005, 0.005]), Some(vec![98, 1, 1]));
        assert_eq!(percentages(&[0.01; 100]), Some(vec![1; 100]));
        assert_eq!(percentages(&[0.005; 200]), None);
    }
}
