//! The layout of each window: a tree of splits and tab stacks whose leaves are views, built
//! from its content in `app.json`. The presentation alone knows the shares of the
//! splits and the current tab of each stack: the user interface draws the tree, and reports the
//! separators that the user moved and the tabs that the user chose.
//!
//! A Rust `enum` with data plays the part of a sealed hierarchy in Java (`sealed interface
//! LayoutNode permits SplitNode, TabStackNode, ViewNode`) or of a `std::variant` in C++: a
//! `match` must handle every case, and the compiler points at the cases forgotten when a variant
//! is added.

use ortelia_config::{
    CheckedApp, CheckedContent, CheckedTitle, CheckedView, Direction, Labels, TableDocument,
};
use ortelia_model::document::Document;
use ortelia_model::metamodel::Model;
use ortelia_model::metamodel::builtin::problems_model;
use ortelia_model::store::{ObjectId, Store};

use crate::broker::Event;
use crate::chart::ChartView;
use crate::form::FormView;
use crate::labels::LabelLookup;
use crate::table::TableView;
use crate::tree::TreeView;
use crate::windows::SecondaryWindow;

/// The layout of all the windows, each with its tree, or nothing if it declares no content. The
/// identifiers of the contents are unique across them: the methods read all the trees as those of
/// [`LayoutNode`] read one, that of the main window first. Without tree, there is no view, no
/// split and no tab stack.
#[derive(Debug)]
pub(crate) struct WindowLayout {
    /// The tree of the main window.
    pub(crate) root: Option<LayoutNode>,
    /// The other windows, open or not, in the order of `app.json`.
    pub(crate) windows: Vec<SecondaryWindow>,
}

impl WindowLayout {
    /// The layout of the windows of `app`: see [`LayoutNode::build`].
    pub(crate) fn build(
        app: &CheckedApp,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
        problem_labels: &Labels,
    ) -> WindowLayout {
        let content = app.window.content.as_ref();
        WindowLayout {
            root: content
                .map(|content| LayoutNode::build(app, content, model, lookup, problem_labels)),
            windows: SecondaryWindow::all(app, model, lookup, problem_labels),
        }
    }

    /// The trees of all the windows, open or not.
    fn roots(&self) -> impl Iterator<Item = &LayoutNode> {
        let others = self
            .windows
            .iter()
            .filter_map(|window| window.root.as_ref());
        self.root.iter().chain(others)
    }

    fn roots_mut(&mut self) -> impl Iterator<Item = &mut LayoutNode> {
        let others = (self.windows.iter_mut()).filter_map(|window| window.root.as_mut());
        self.root.iter_mut().chain(others)
    }

    pub(crate) fn views(&self) -> Vec<&ViewNode> {
        self.roots().flat_map(LayoutNode::views).collect()
    }

    /// The forms of the views.
    pub(crate) fn forms(&self) -> impl Iterator<Item = &FormView> {
        self.roots().flat_map(LayoutNode::forms)
    }

    /// The forms of the views, to change them.
    pub(crate) fn forms_mut(&mut self) -> impl Iterator<Item = &mut FormView> {
        (self.views_mut().into_iter()).filter_map(|view| match &mut view.content {
            ViewContent::Form(form) => Some(&mut **form),
            _ => None,
        })
    }

    pub(crate) fn views_mut(&mut self) -> Vec<&mut ViewNode> {
        self.roots_mut().flat_map(LayoutNode::views_mut).collect()
    }

    /// Brings the widgets of the views up to date (see [`ViewNode::prepare`]), at each frame. The
    /// events that they send, each with the view that sends it.
    pub(crate) fn prepare(
        &mut self,
        document: &Document,
        problems: Option<&Document>,
    ) -> Vec<(String, Event)> {
        let mut events = Vec::new();
        if let Some(root) = &mut self.root {
            root.prepare(document, problems, true, &mut events);
        }
        for window in &mut self.windows {
            let is_open = window.is_open();
            if let Some(root) = &mut window.root {
                root.prepare(document, problems, is_open, &mut events);
            }
        }
        events
    }

    pub(crate) fn splits(&self) -> Vec<&SplitNode> {
        self.roots().flat_map(LayoutNode::splits).collect()
    }

    pub(crate) fn tab_stacks(&self) -> Vec<&TabStackNode> {
        self.roots().flat_map(LayoutNode::tab_stacks).collect()
    }

    pub(crate) fn view(&self, id: &str) -> Option<&ViewNode> {
        self.roots().find_map(|root| root.view(id))
    }

    pub(crate) fn tab_stack(&self, id: &str) -> Option<&TabStackNode> {
        self.roots().find_map(|root| root.tab_stack(id))
    }

    pub(crate) fn find(&self, id: &str) -> Option<&LayoutNode> {
        self.roots().find_map(|root| root.find(id))
    }

    fn find_mut(&mut self, id: &str) -> Option<&mut LayoutNode> {
        self.roots_mut().find_map(|root| root.find_mut(id))
    }

    pub(crate) fn view_mut(&mut self, id: &str) -> Option<&mut ViewNode> {
        match self.find_mut(id)? {
            LayoutNode::View(view) => Some(view),
            _ => None,
        }
    }

    pub(crate) fn split_mut(&mut self, id: &str) -> Option<&mut SplitNode> {
        match self.find_mut(id)? {
            LayoutNode::Split(split) => Some(split),
            _ => None,
        }
    }

    pub(crate) fn tab_stack_mut(&mut self, id: &str) -> Option<&mut TabStackNode> {
        match self.find_mut(id)? {
            LayoutNode::TabStack(stack) => Some(stack),
            _ => None,
        }
    }

    /// Shows the tabs that hold the content `id`, at any depth.
    pub(crate) fn reveal(&mut self, id: &str) {
        self.for_each_container_mut(&mut |container| {
            if let LayoutNode::TabStack(stack) = container
                && let Some(rank) = stack.children.iter().position(|c| c.find(id).is_some())
            {
                stack.current = rank;
            }
        });
    }

    /// After the delivery of an event sent by the view `source`, of which the views `showing` show
    /// an object: each tab stack that follows the selection shows the first tab with one of them.
    /// The current tab stays if it has one, or if it holds `source`: a click never hides what is
    /// clicked.
    pub(crate) fn show_selected(&mut self, showing: &[&str], source: &str, store: &Store) {
        let shows = |tab: &LayoutNode| showing.iter().any(|id| tab.find(id).is_some());
        self.for_each_container_mut(&mut |container| {
            if let LayoutNode::TabStack(stack) = container
                && stack.follow_selection
                && stack.children[stack.current].find(source).is_none()
                && !shows(&stack.children[stack.current])
                && let Some(rank) = stack.children.iter().position(shows)
            {
                stack.choose_rank(rank, store);
            }
        });
    }

    /// Gives `event` to the view `id`, if there is one: `true` if it shows one of the objects. A
    /// view that a tab or a closed window hides scrolls to the current row, if the event gives it
    /// one, when it is shown again.
    pub(crate) fn receive(&mut self, id: &str, event: &Event, store: &Store) -> bool {
        let open = self.windows.iter().filter(|window| window.is_open());
        let others = open.filter_map(|window| window.root.as_ref());
        let is_shown = self.root.iter().chain(others).any(|root| root.shows(id));
        let Some(view) = self.view_mut(id) else {
            return false;
        };
        let shows = view.receive(event, store);
        if !is_shown {
            view.reveal_current();
        }
        shows
    }

    /// Gives each tab stack that `old` did not have, a stack renamed, the current tab of the one
    /// that it replaces: the one that is not here any more, whose current tab it has.
    pub(crate) fn follow_renamed_stacks(&mut self, old: &WindowLayout) {
        let ids: Vec<String> = (self.tab_stacks().iter())
            .map(|stack| stack.id.clone())
            .collect();
        let gone: Vec<&TabStackNode> = (old.tab_stacks().into_iter())
            .filter(|stack| !ids.contains(&stack.id))
            .collect();
        for id in &ids {
            if !old.tab_stacks().iter().any(|stack| stack.id == *id)
                && let Some(stack) = self.tab_stack_mut(id)
            {
                (gone.iter()).any(|gone| stack.show(gone.children[gone.current].id()));
            }
        }
    }

    /// All the content of the window `window`, `None` for the main one.
    pub(crate) fn root_of(&self, window: Option<&str>) -> Option<&LayoutNode> {
        match window {
            None => self.root.as_ref(),
            Some(id) => self.window(id)?.root.as_ref(),
        }
    }

    /// The window that holds the content `id`, `None` for the main one, with all its content.
    pub(crate) fn window_with(&self, id: &str) -> Option<(Option<&str>, &LayoutNode)> {
        let main = self.root.iter().map(|root| (None, root));
        let others = (self.windows.iter())
            .filter_map(|window| Some((Some(window.id.as_str()), window.root.as_ref()?)));
        main.chain(others).find(|(_, root)| root.find(id).is_some())
    }

    pub(crate) fn split(&self, id: &str) -> Option<&SplitNode> {
        self.roots().find_map(|root| root.split(id))
    }

    /// The split or the tab stack that holds the content `id`, and its rank there.
    pub(crate) fn holder(&self, id: &str) -> Option<(&LayoutNode, usize)> {
        self.roots().find_map(|root| root.holder(id))
    }

    /// Calls `f` on each split and each tab stack, depth first, each before its children.
    pub(crate) fn for_each_container_mut(&mut self, f: &mut impl FnMut(&mut LayoutNode)) {
        for root in self.roots_mut() {
            root.for_each_container_mut(f);
        }
    }

    /// Computes the texts of every view, and the titles of the tabs and of the windows beside the
    /// main one, in the language of `lookup`, in the order of `app.json`, as `build` does: the
    /// state of the views, the shares of the splits and the current tabs stay.
    pub(crate) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        store: &Store,
        lookup: &mut LabelLookup<'_>,
        problem_labels: &Labels,
    ) {
        self.for_each_container_mut(&mut |container| {
            if let LayoutNode::TabStack(stack) = container {
                stack.titles = tab_titles(&stack.declared, lookup);
            }
        });
        self.relabel_windows(app, lookup);
        for view in self.views_mut() {
            match &mut view.content {
                ViewContent::Table(table) => match table.document() {
                    TableDocument::App => table.relabel(app, model, lookup),
                    TableDocument::Problems => {
                        let model = problems_model();
                        let mut lookup = LabelLookup::new(problem_labels, model, lookup.lang());
                        table.relabel(app, model, &mut lookup);
                    }
                },
                ViewContent::Form(form) => form.relabel(app, model, store, lookup),
                ViewContent::Tree(tree) => tree.relabel(app, model, lookup),
                ViewContent::Chart(chart) => chart.relabel(app, model, lookup),
                ViewContent::Empty => {}
            }
        }
    }
}

/// A node of the layout tree.
#[derive(Debug)]
pub enum LayoutNode {
    Split(SplitNode),
    TabStack(TabStackNode),
    View(ViewNode),
}

/// A split: its children side by side or one above the other, each with its share of the space.
#[derive(Debug)]
pub struct SplitNode {
    id: String,
    direction: Direction,
    children: Vec<LayoutNode>,
    /// One per child, adding up to 1.
    parts: Vec<f32>,
}

/// A tab stack: its children at the same place, the current one shown under the titles of all.
/// The views of the other tabs stay alive: they follow the document and receive the events.
#[derive(Debug)]
pub struct TabStackNode {
    id: String,
    /// `true` if a selection received shows the tab of its object.
    follow_selection: bool,
    children: Vec<LayoutNode>,
    /// One per child, as declared, then in the current language.
    declared: Vec<CheckedTitle>,
    titles: Vec<String>,
    /// The rank of the current tab.
    current: usize,
}

/// A view: a widget, named by the identifier of the view.
#[derive(Debug)]
pub struct ViewNode {
    id: String,
    pub(crate) content: ViewContent,
    /// The number of events received, for the tests.
    #[cfg(test)]
    pub(crate) received: usize,
}

/// What a view holds.
#[derive(Debug)]
pub(crate) enum ViewContent {
    /// A `Box`, like a `std::unique_ptr` in C++: the table, some 300 bytes, is stored apart,
    /// so that every node of the tree does not take its size (an enum is as large as its
    /// largest variant).
    Table(Box<TableView>),
    /// Boxed too: a form holds its grids.
    Form(Box<FormView>),
    /// Boxed, like the table.
    Tree(Box<TreeView>),
    /// Boxed, like the table.
    Chart(Box<ChartView>),
    Empty,
}

/// The model of the document `document`: `app`, that of the application, or the model built into
/// Ortelia for the problems.
pub(crate) fn table_model(document: TableDocument, app: &Model) -> &Model {
    match document {
        TableDocument::App => app,
        TableDocument::Problems => problems_model(),
    }
}

impl LayoutNode {
    /// The layout of `content`, a content of the window of `app`, with its tables and forms.
    /// The labels are looked up here, and again by [`WindowLayout::relabel`] at a change of
    /// language: those of `app.json` by `lookup`, and those of a table of the document of the
    /// problems in `problem_labels` (see [`crate::problems::labels`]).
    pub(crate) fn build(
        app: &CheckedApp,
        content: &CheckedContent,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
        problem_labels: &Labels,
    ) -> LayoutNode {
        match content {
            CheckedContent::View(CheckedView::Table(view)) => {
                let table = match view.document {
                    TableDocument::App => TableView::new(app, view, model, lookup),
                    TableDocument::Problems => {
                        let model = problems_model();
                        let mut lookup = LabelLookup::new(problem_labels, model, lookup.lang());
                        TableView::new(app, view, model, &mut lookup)
                    }
                };
                LayoutNode::View(ViewNode::new(&view.id, ViewContent::Table(Box::new(table))))
            }
            CheckedContent::View(CheckedView::Form {
                id,
                class,
                banner,
                set,
            }) => {
                let form = FormView::new(app, id, *class, *banner, *set, model, lookup);
                LayoutNode::View(ViewNode::new(id, ViewContent::Form(Box::new(form))))
            }
            CheckedContent::View(CheckedView::Empty { id }) => {
                LayoutNode::View(ViewNode::new(id, ViewContent::Empty))
            }
            CheckedContent::View(CheckedView::Tree(view)) => LayoutNode::View(ViewNode::new(
                &view.id,
                ViewContent::Tree(Box::new(TreeView::new(app, view, model, lookup))),
            )),
            CheckedContent::View(CheckedView::Chart(view)) => LayoutNode::View(ViewNode::new(
                &view.id,
                ViewContent::Chart(Box::new(ChartView::new(app, view, model, lookup))),
            )),
            CheckedContent::Split(split) => LayoutNode::Split(SplitNode {
                id: split.id.clone(),
                direction: split.direction,
                children: split
                    .children
                    .iter()
                    .map(|child| LayoutNode::build(app, child, model, lookup, problem_labels))
                    .collect(),
                // The weights were checked: one per child, each finite and strictly positive.
                parts: normalize_parts(&split.weights, split.children.len())
                    .expect("weights checked by ortelia-config"),
            }),
            CheckedContent::TabStack(stack) => LayoutNode::TabStack(TabStackNode {
                id: stack.id.clone(),
                follow_selection: stack.follow_selection,
                children: (stack.children.iter())
                    .map(|child| LayoutNode::build(app, child, model, lookup, problem_labels))
                    .collect(),
                titles: tab_titles(&stack.titles, lookup),
                declared: stack.titles.clone(),
                current: 0,
            }),
        }
    }

    /// The identifier of the view, of the split or of the tab stack.
    pub fn id(&self) -> &str {
        match self {
            LayoutNode::Split(split) => &split.id,
            LayoutNode::TabStack(stack) => &stack.id,
            LayoutNode::View(view) => &view.id,
        }
    }

    /// The nodes that it holds, in the order of `app.json`: none for a view.
    pub fn children(&self) -> &[LayoutNode] {
        match self {
            LayoutNode::Split(split) => &split.children,
            LayoutNode::TabStack(stack) => &stack.children,
            LayoutNode::View(_) => &[],
        }
    }

    fn children_mut(&mut self) -> &mut [LayoutNode] {
        match self {
            LayoutNode::Split(split) => &mut split.children,
            LayoutNode::TabStack(stack) => &mut stack.children,
            LayoutNode::View(_) => &mut [],
        }
    }

    /// The views of the tree, depth first, in the order of `app.json`.
    pub fn views(&self) -> Vec<&ViewNode> {
        (self.nodes().into_iter())
            .filter_map(|node| match node {
                LayoutNode::View(view) => Some(view),
                _ => None,
            })
            .collect()
    }

    /// The forms of its views.
    fn forms(&self) -> impl Iterator<Item = &FormView> {
        (self.views().into_iter()).filter_map(|view| match &view.content {
            ViewContent::Form(form) => Some(&**form),
            _ => None,
        })
    }

    /// The views of the tree, to change them. A mutable reference to each leaf: they do not
    /// overlap, so they can be held together, which the borrow checker accepts.
    pub(crate) fn views_mut(&mut self) -> Vec<&mut ViewNode> {
        let mut views = Vec::new();
        self.collect_views_mut(&mut views);
        views
    }

    /// Is not drawn any more, under another tab or in a closed window: its forms would never tell
    /// that a field is left.
    pub(crate) fn hide(&mut self, store: &Store) {
        for view in self.views_mut() {
            if let ViewContent::Form(form) = &mut view.content {
                form.leave_field(store);
            }
        }
    }

    fn collect_views_mut<'a>(&'a mut self, views: &mut Vec<&'a mut ViewNode>) {
        match self {
            LayoutNode::View(view) => views.push(view),
            container => {
                for child in container.children_mut() {
                    child.collect_views_mut(views);
                }
            }
        }
    }

    /// Brings its views up to date, and adds their events to `events` (see
    /// [`WindowLayout::prepare`]); `is_shown`: no tab hides this node.
    fn prepare(
        &mut self,
        document: &Document,
        problems: Option<&Document>,
        is_shown: bool,
        events: &mut Vec<(String, Event)>,
    ) {
        if let LayoutNode::View(view) = self {
            let event = view.prepare(document, problems, is_shown);
            events.extend(event.map(|event| (view.id.clone(), event)));
            return;
        }
        for rank in 0..self.children().len() {
            let is_shown = is_shown && self.shows_child(rank);
            self.children_mut()[rank].prepare(document, problems, is_shown, events);
        }
    }

    /// `false` for a tab that is not the current one.
    fn shows_child(&self, rank: usize) -> bool {
        match self {
            LayoutNode::TabStack(stack) => stack.current == rank,
            LayoutNode::Split(_) | LayoutNode::View(_) => true,
        }
    }

    /// The nodes of the tree, depth first, each before its children.
    fn nodes(&self) -> Vec<&LayoutNode> {
        let mut nodes = Vec::new();
        self.collect_nodes(&mut nodes);
        nodes
    }

    fn collect_nodes<'a>(&'a self, nodes: &mut Vec<&'a LayoutNode>) {
        nodes.push(self);
        for child in self.children() {
            child.collect_nodes(nodes);
        }
    }

    /// The splits of the tree, depth first, each before its children.
    pub fn splits(&self) -> Vec<&SplitNode> {
        (self.nodes().into_iter())
            .filter_map(|node| match node {
                LayoutNode::Split(split) => Some(split),
                _ => None,
            })
            .collect()
    }

    /// The tab stacks of the tree, depth first, each before its children.
    pub fn tab_stacks(&self) -> Vec<&TabStackNode> {
        (self.nodes().into_iter())
            .filter_map(|node| match node {
                LayoutNode::TabStack(stack) => Some(stack),
                _ => None,
            })
            .collect()
    }

    /// The node `id`, if the tree has one. Looked up by the interface for each view at each
    /// frame: a walk of the tree, without allocation.
    pub(crate) fn find(&self, id: &str) -> Option<&LayoutNode> {
        if self.id() == id {
            return Some(self);
        }
        self.children().iter().find_map(|child| child.find(id))
    }

    /// `true` if the content `id` is on the screen: no tab hides it.
    fn shows(&self, id: &str) -> bool {
        let mut children = self.children().iter().enumerate();
        self.id() == id || children.any(|(rank, child)| self.shows_child(rank) && child.shows(id))
    }

    /// The split or the tab stack that holds the content `id`, and the rank of `id` there.
    pub(crate) fn holder(&self, id: &str) -> Option<(&LayoutNode, usize)> {
        let children = self.children();
        (children.iter().position(|child| child.id() == id))
            .map(|rank| (self, rank))
            .or_else(|| children.iter().find_map(|child| child.holder(id)))
    }

    /// The view `id`, if the tree has one.
    pub fn view(&self, id: &str) -> Option<&ViewNode> {
        match self.find(id)? {
            LayoutNode::View(view) => Some(view),
            _ => None,
        }
    }

    /// The split `id`, if the tree has one.
    pub fn split(&self, id: &str) -> Option<&SplitNode> {
        match self.find(id)? {
            LayoutNode::Split(split) => Some(split),
            _ => None,
        }
    }

    /// The tab stack `id`, if the tree has one.
    pub fn tab_stack(&self, id: &str) -> Option<&TabStackNode> {
        match self.find(id)? {
            LayoutNode::TabStack(stack) => Some(stack),
            _ => None,
        }
    }

    fn find_mut(&mut self, id: &str) -> Option<&mut LayoutNode> {
        if self.id() == id {
            return Some(self);
        }
        (self.children_mut().iter_mut()).find_map(|child| child.find_mut(id))
    }

    /// Calls `f` on each split and each tab stack of the tree, depth first, each before its
    /// children. A list of mutable references, as for the views, is not possible: a container
    /// contains its children, so their references would overlap.
    fn for_each_container_mut(&mut self, f: &mut impl FnMut(&mut LayoutNode)) {
        if let LayoutNode::View(_) = self {
            return;
        }
        f(self);
        for child in self.children_mut() {
            child.for_each_container_mut(f);
        }
    }
}

impl SplitNode {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// In the order of `app.json`.
    pub fn children(&self) -> &[LayoutNode] {
        &self.children
    }

    /// The share of each child, in the same order, adding up to 1.
    pub fn parts(&self) -> &[f32] {
        &self.parts
    }

    /// Replaces the shares by `values` (from the interface or the session state), made to add
    /// up to 1. `false`, and nothing changed, if they are not one per child, each finite and
    /// strictly positive.
    pub(crate) fn set_parts(&mut self, values: &[f32]) -> bool {
        let values: Vec<f64> = values.iter().copied().map(f64::from).collect();
        match normalize_parts(&values, self.children.len()) {
            Some(parts) => {
                self.parts = parts;
                true
            }
            None => false,
        }
    }
}

impl TabStackNode {
    pub fn id(&self) -> &str {
        &self.id
    }

    /// One per tab, in the order of `app.json`.
    pub fn children(&self) -> &[LayoutNode] {
        &self.children
    }

    /// The rank of the current tab.
    pub fn current(&self) -> usize {
        self.current
    }

    /// The titles of the tabs, in order; that of a tab with a form that has changes to apply
    /// follows a `* `.
    pub(crate) fn titles(&self, store: &Store) -> Vec<String> {
        (self.titles.iter().zip(&self.children))
            .map(|(title, child)| {
                if child.forms().any(|form| form.read(store).modified()) {
                    format!("* {title}")
                } else {
                    title.clone()
                }
            })
            .collect()
    }

    fn rank_of(&self, id: &str) -> Option<usize> {
        self.children.iter().position(|child| child.id() == id)
    }

    /// Makes current the tab of the child `id`; `false`, and nothing changed, if there is none.
    pub(crate) fn show(&mut self, id: &str) -> bool {
        let rank = self.rank_of(id);
        self.current = rank.unwrap_or(self.current);
        rank.is_some()
    }

    /// Shows the tab of the child `id`, chosen by the user, if there is one.
    pub(crate) fn choose(&mut self, id: &str, store: &Store) {
        if let Some(rank) = self.rank_of(id) {
            self.choose_rank(rank, store);
        }
    }

    /// Shows the tab of rank `rank`, and hides the current one.
    fn choose_rank(&mut self, rank: usize, store: &Store) {
        let before = std::mem::replace(&mut self.current, rank);
        if rank != before {
            self.children[before].hide(store);
        }
    }

    /// Makes current the tab of rank `rank`, or the last one.
    pub(crate) fn show_rank(&mut self, rank: usize) {
        self.current = rank.min(self.children.len() - 1);
    }
}

/// The titles of tabs in the language of `lookup`.
fn tab_titles(declared: &[CheckedTitle], lookup: &mut LabelLookup<'_>) -> Vec<String> {
    (declared.iter())
        .map(|title| match title {
            CheckedTitle::Label(key) => lookup.key(key),
            CheckedTitle::View(id) => id.clone(),
        })
        .collect()
}

impl ViewNode {
    fn new(id: &str, content: ViewContent) -> ViewNode {
        ViewNode {
            id: id.to_owned(),
            content,
            #[cfg(test)]
            received: 0,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// Brings the widget of the view up to date with its document, at each frame: `document`, or
    /// `problems` for a table of the document of the problems. A table or a chart that is not on the
    /// screen (`is_shown`) computes its rows or its points once it is. Returns the event the widget
    /// sends, if this changed its selection: only a table, a tree or a chart has one, and never a
    /// table of the problems, whose selection changes only by a rebuild then.
    pub(crate) fn prepare(
        &mut self,
        document: &Document,
        problems: Option<&Document>,
        is_shown: bool,
    ) -> Option<Event> {
        match &mut self.content {
            ViewContent::Table(table) => {
                let is_app = table.document() == TableDocument::App;
                let document = if is_app { document } else { problems? };
                let event = match is_shown {
                    true => table.prepare(document),
                    false => table.follow(document),
                };
                // Thrown away for the problems: a rebuild sends nothing.
                event.filter(|_| is_app)
            }
            ViewContent::Tree(tree) => tree.prepare(document),
            ViewContent::Chart(chart) => chart.prepare(document, is_shown),
            ViewContent::Form(_) | ViewContent::Empty => None,
        }
    }

    /// Gives an event received from the broker to the widget of the view, as it is: the view
    /// is only the holder of its widget. `true` if the widget shows one of the objects, even hidden
    /// by a filter or under a folded node; no event: a widget that receives one sends none in return.
    pub(crate) fn receive(&mut self, event: &Event, store: &Store) -> bool {
        #[cfg(test)]
        {
            self.received += 1;
        }
        match &mut self.content {
            ViewContent::Table(table) => table.receive(event, store),
            ViewContent::Form(form) => form.receive(event, store),
            ViewContent::Tree(tree) => tree.receive(event, store),
            ViewContent::Chart(chart) => chart.receive(event, store),
            ViewContent::Empty => false,
        }
    }

    /// The event of the current selection of the widget, if it has one. A form has none: it sends
    /// the object of a row that is opened ([`crate::broker::open`]).
    pub(crate) fn selection_event(&self, store: &Store) -> Option<Event> {
        match &self.content {
            ViewContent::Table(table) => Some(table.selection_event(store)),
            ViewContent::Tree(tree) => Some(tree.selection_event(store)),
            ViewContent::Chart(chart) => Some(chart.selection_event(store)),
            ViewContent::Form(_) | ViewContent::Empty => None,
        }
    }

    /// `true` if the widget shows the list of an object received, and none gave one.
    pub(crate) fn waits_for_start(&self) -> bool {
        match &self.content {
            ViewContent::Table(table) => table.waits_for_start(),
            ViewContent::Chart(chart) => chart.waits_for_start(),
            ViewContent::Form(_) | ViewContent::Tree(_) | ViewContent::Empty => false,
        }
    }

    /// The object received whose list the widget shows, if it shows one.
    pub(crate) fn list_of(&self) -> Option<ObjectId> {
        match &self.content {
            ViewContent::Table(table) => table.list_of(),
            ViewContent::Chart(chart) => chart.list_of(),
            ViewContent::Form(_) | ViewContent::Tree(_) | ViewContent::Empty => None,
        }
    }

    /// The interface shows the current row of the widget, if it has rows: it scrolls to it, or the
    /// period of a chart moves to it.
    fn reveal_current(&mut self) {
        match &mut self.content {
            ViewContent::Table(table) => table.reveal_current(),
            ViewContent::Tree(tree) => tree.reveal_current(),
            ViewContent::Chart(chart) => chart.reveal_current(),
            ViewContent::Form(_) | ViewContent::Empty => {}
        }
    }
}

/// `values` made into shares: each divided by their sum, so that they add up to 1. `None` if
/// there are not `expected` values, or if one is not a finite number strictly positive.
///
/// The one place where shares are computed: for the weights of `app.json`, for the shares
/// reported by the user interface, and for those of the session state. Computed in `f64`, and
/// first divided by the largest value, so that the sum cannot overflow, however large the
/// values. A share too small for an `f32` (a weight `1e-300` next to `1`) is kept at the
/// smallest positive `f32`, so that every share stays strictly positive.
pub(crate) fn normalize_parts(values: &[f64], expected: usize) -> Option<Vec<f32>> {
    if values.len() != expected || values.iter().any(|v| !(v.is_finite() && *v > 0.0)) {
        return None;
    }
    let largest = values.iter().copied().fold(0.0, f64::max);
    let sum: f64 = values.iter().map(|v| v / largest).sum();
    Some(
        values
            .iter()
            .map(|v| ((v / largest / sum) as f32).max(f32::MIN_POSITIVE))
            .collect(),
    )
}

#[cfg(test)]
mod tests;
