//! The cells of a form that are shown for an object, placed (specifications `form-view` and
//! `form-tabs`): the conditions of the elements, the groups, the tabs, of which one is current,
//! and the forms of the objects contained.
//!
//! Every tab is placed, and only the current one is drawn: the others tell which problems mark
//! their titles, and which one shows an object received.

use std::collections::HashMap;
use std::sync::Arc;

use ortelia_config::CheckedTab;
use ortelia_model::condition::{CheckedCondition, Evaluator};
use ortelia_model::metamodel::{AttrId, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Edits, Feature};

use super::cells::Builder;
use super::choosing::Place;
use super::content::{ContentCell, ContentPath, GridKey};
use super::{
    CellProblems, FormCell, FormGrid, FormIntent, FormProblemSet, FormRef, FormView, Owner,
};
use crate::Intent;
use crate::grid::{ColumnWidths, Grid, Placement};

/// The tabs of a form: their titles and their grids.
#[derive(Debug)]
pub struct TabsCell {
    /// The full name of the class of the form.
    class: String,
    /// Its rank among the elements `Tabs` of this form, those of its groups and of its tabs
    /// included.
    rank: usize,
    pub tabs: Vec<FormTab>,
}

/// A tab: its title, and its own grid.
#[derive(Debug)]
pub struct FormTab {
    pub title: String,
    pub grid: FormGrid,
}

/// Names the tabs of a form, whose current one the view keeps. By names, not by identifiers: a
/// model read again, in the preview of the design mode, gives other identifiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabsKey {
    /// The references from the object shown to the one whose form has the tabs: a class that
    /// contains itself has its own current tab at each level.
    holder: Vec<String>,
    class: String,
    rank: usize,
}

/// The cells of a grid of a form shown for its object, placed among themselves as if the others
/// did not exist, and the layouts of the grids that they hold: what the interface draws. Indexed
/// like the cells of the [`FormGrid`].
#[derive(Debug, Clone, PartialEq)]
pub struct FormLayout {
    /// The cells shown only, placed in a flow.
    grid: Grid,
    /// For each cell of the form grid, its index in `grid`; `None` if it is hidden.
    shown: Vec<Option<usize>>,
    /// For each cell, what it holds, if it is shown.
    inner: Vec<Inner>,
}

/// What a cell shown holds.
#[derive(Debug, Clone, PartialEq)]
enum Inner {
    /// No grid; or the cell is hidden.
    Nothing,
    Group(FormLayout),
    Tabs(TabsLayout),
    /// The form of the object contained, or of the node or of the row selected.
    Object(GridKey, FormLayout),
}

/// The layouts of the tabs of a cell.
#[derive(Debug, Clone, PartialEq)]
pub struct TabsLayout {
    current: usize,
    tabs: Vec<FormLayout>,
}

impl TabsLayout {
    /// The rank of the current tab.
    pub fn current(&self) -> usize {
        self.current
    }

    /// The layout of the current tab, the only one drawn.
    pub fn current_layout(&self) -> &FormLayout {
        &self.tabs[self.current]
    }
}

impl FormLayout {
    /// The place of the cell `cell`; `None` if it is hidden (or beyond the grid).
    pub fn placement(&self, cell: usize) -> Option<Placement> {
        self.shown
            .get(cell)
            .copied()
            .flatten()
            .map(|index| self.grid.cells()[index])
    }

    /// The layout of the grid of the cell `cell`, a group shown; `None` for another cell.
    pub fn group(&self, cell: usize) -> Option<&FormLayout> {
        match self.inner.get(cell)? {
            Inner::Group(layout) => Some(layout),
            _ => None,
        }
    }

    /// The layouts of the tabs of the cell `cell`, if it is shown; `None` for another cell.
    pub fn tabs(&self, cell: usize) -> Option<&TabsLayout> {
        match self.inner.get(cell)? {
            Inner::Tabs(tabs) => Some(tabs),
            _ => None,
        }
    }

    /// The layout of the form of the object contained that the cell `cell` shows, or of the node
    /// selected of its tree, or of the row selected of its table; `None` for another cell, or without object.
    pub fn object(&self, cell: usize) -> Option<&FormLayout> {
        match self.inner.get(cell)? {
            Inner::Object(_, layout) => Some(layout),
            _ => None,
        }
    }

    /// The widths of the columns (see [`Grid::widths`]), from `cell_min`, the minimum width of
    /// each cell shown, in the order of the cells.
    pub fn widths(&self, cell_min: &[f32], available: f32, spacing: f32) -> ColumnWidths {
        self.grid.widths(cell_min, available, spacing)
    }
}

/// The placing of the cells of a form for an object, in the working copy of the form that reads
/// it.
pub(super) struct Placer<'a> {
    form: FormRef<'a>,
    // One evaluator per store: the neighbours of a `Unique` are counted once.
    document: Evaluator<'a>,
    drafts: HashMap<RefId, Evaluator<'a>>,
}

impl<'a> Placer<'a> {
    pub(super) fn new(form: FormRef<'a>) -> Placer<'a> {
        Placer {
            form,
            document: Evaluator::new(form.store),
            drafts: HashMap::new(),
        }
    }

    /// The layout of `grid` for the object at `place`, in the content of `holder` (`None`: the
    /// object shown): a cell is shown if it has no condition, or if it holds. The cells of a
    /// hidden group are not looked at. Without object, a cell with a condition is hidden.
    pub(super) fn place(
        &mut self,
        grid: &FormGrid,
        place: Option<Place>,
        holder: Option<&ContentPath>,
    ) -> FormLayout {
        let mut specs = Vec::new();
        let mut shown = Vec::with_capacity(grid.cells.len());
        let mut inner = Vec::with_capacity(grid.cells.len());
        // The last condition evaluated and its result: the widget of a field shares the
        // condition of its label.
        let mut last: Option<(&Arc<CheckedCondition>, bool)> = None;
        for (index, cell) in grid.cells.iter().enumerate() {
            let visible = match &grid.conditions[index] {
                None => true,
                Some(condition) => match last {
                    Some((previous, result)) if Arc::ptr_eq(previous, condition) => result,
                    _ => {
                        let result = place.is_some_and(|place| self.holds(condition, place));
                        last = Some((condition, result));
                        result
                    }
                },
            };
            shown.push(visible.then(|| {
                specs.push(grid.specs[index]);
                specs.len() - 1
            }));
            inner.push(if visible {
                self.inner(cell, place, holder)
            } else {
                Inner::Nothing
            });
        }
        FormLayout {
            grid: Grid::new(grid.grow.clone(), &specs),
            shown,
            inner,
        }
    }

    /// What the cell `cell` of the form of the object at `place` holds.
    fn inner(
        &mut self,
        cell: &FormCell,
        place: Option<Place>,
        holder: Option<&ContentPath>,
    ) -> Inner {
        match cell {
            FormCell::Group { grid, .. } => Inner::Group(self.place(grid, place, holder)),
            FormCell::Tabs(cell) => Inner::Tabs(TabsLayout {
                current: self.form.current_tab(cell, holder),
                tabs: (cell.tabs.iter())
                    .map(|tab| self.place(&tab.grid, place, holder))
                    .collect(),
            }),
            FormCell::Content(content) => {
                let form = self.form;
                let path = ContentPath::under(holder, content.reference());
                let Some((object, path)) = form.object_in(content, &path, place) else {
                    return Inner::Nothing;
                };
                let (store, obj) = form.at(object);
                let Some(kind) = content.grid_for() else {
                    return Inner::Nothing;
                };
                let key = (store.class_of(obj), kind);
                let Some(grid) = form.view.object_grid(key.0, key.1) else {
                    return Inner::Nothing;
                };
                Inner::Object(key, self.place(grid, Some(object), Some(&path)))
            }
            _ => Inner::Nothing,
        }
    }

    fn holds(&mut self, condition: &CheckedCondition, place: Place) -> bool {
        let (store, obj) = self.form.at(place);
        let edits = if self.form.is_shown(place) {
            self.form.view.working_copy()
        } else {
            Edits::default()
        };
        let document = self.form.store;
        let evaluator = match place {
            Place::Document(_) => &mut self.document,
            Place::Draft(field, _) => {
                (self.drafts.entry(field)).or_insert_with(|| Evaluator::in_draft(store, document))
            }
        };
        evaluator.holds(condition, obj, &edits)
    }
}

/// Where a cell of a form is.
#[derive(Debug, Clone, Default)]
pub(super) struct Around {
    /// The object whose form has it; `None` without object.
    pub(super) place: Option<Place>,
    /// The content of this object; `None` for the object shown.
    pub(super) holder: Option<ContentPath>,
    /// The tabs that hold it, from the outside in, with the rank of the one that does.
    pub(super) tabs: Vec<(TabsKey, usize)>,
    /// `true` if one of these tabs is not the current one: it is not drawn.
    pub(super) hidden: bool,
}

/// A cell of a form, out of the groups, the tabs and the forms that hold it: a label, a field, a
/// content, a separator or a text.
pub(super) struct ShownCell<'g> {
    pub(super) cell: &'g FormCell,
    pub(super) around: Around,
}

impl ShownCell<'_> {
    /// `true` if it is the widget of the attribute `attr` of `owner`, and if it is drawn.
    pub(super) fn is_drawn_field(&self, owner: Owner, attr: AttrId) -> bool {
        let shows = matches!(self.cell, FormCell::Widget(field) if field.attr == attr);
        let owned = match (owner, &self.around.holder) {
            (Owner::Shown, None) => true,
            (Owner::Row { field, object }, Some(path)) => {
                path.root() == field && (self.around.place).map(Place::content_id) == Some(object)
            }
            _ => false,
        };
        shows && owned && !self.around.hidden
    }

    /// The content it shows, with its path; `None` for another cell.
    pub(super) fn content(&self) -> Option<(ContentPath, &ContentCell)> {
        match self.cell {
            FormCell::Content(cell) => Some((
                ContentPath::under(self.around.holder.as_ref(), cell.reference()),
                cell,
            )),
            _ => None,
        }
    }
}

impl TabsCell {
    /// The key of the state of these tabs, in the form of the object of the content `holder`, or
    /// of the object shown.
    fn key(&self, store: &Store, holder: Option<&ContentPath>) -> TabsKey {
        let name = |&reference: &RefId| store.model().reference(reference).name().to_owned();
        TabsKey {
            holder: holder.map_or_else(Vec::new, |path| {
                path.references().iter().map(name).collect()
            }),
            class: self.class.clone(),
            rank: self.rank,
        }
    }
}

impl FormView {
    /// Makes current the tab of rank `tab` of the tabs `key`: `false` if it was.
    pub(super) fn show_tab(&mut self, key: TabsKey, tab: usize) -> bool {
        // Placed again by the next refresh, with the lines of the tab.
        match self.tabs.iter_mut().find(|(other, _)| *other == key) {
            Some((_, current)) if *current == tab => return false,
            Some((_, current)) => *current = tab,
            // The first one is current without any choice.
            None if tab == 0 => return false,
            None => self.tabs.push((key, tab)),
        }
        self.layout_key = None;
        true
    }

    /// Makes current the tabs that lead to the content that shows `obj`, an object of the
    /// document in the object shown: `false` if they were, or if no content shows it.
    pub(super) fn show_tabs_of(&mut self, store: &Store, obj: ObjectId) -> bool {
        let path = (self.object).and_then(|shown| ContentPath::of(store, shown, obj));
        path.is_some_and(|path| self.show_tabs_to(store, &path))
    }

    /// Makes current the tabs that lead to the content of `path`, or to the nearest one shown that
    /// holds it: `false` if they were.
    pub(super) fn show_tabs_to(&mut self, store: &Store, path: &ContentPath) -> bool {
        let form = self.read(store);
        let (Some(grid), Some(layout)) = (form.form, form.layout) else {
            return false;
        };
        // The nearest to the object; then one drawn already; then the first.
        let found = (form.cells_shown(grid, layout).into_iter())
            .filter_map(|cell| {
                let (content, _) = cell.content()?;
                let length = content.references().len();
                (path.references().starts_with(content.references())).then_some((
                    length,
                    !cell.around.hidden,
                    cell.around.tabs,
                ))
            })
            .rev() // `max_by_key` keeps the last of those that are equal.
            .max_by_key(|&(length, drawn, _)| (length, drawn));
        let mut changed = false;
        for (key, tab) in found.map_or_else(Vec::new, |(_, _, tabs)| tabs) {
            changed |= self.show_tab(key, tab);
        }
        changed
    }
}

impl<'a> FormRef<'a> {
    /// The rank of the current tab of `cell`, in the form of the object of the content `holder`,
    /// or of the object shown: the first one until another is chosen.
    fn current_tab(&self, cell: &TabsCell, holder: Option<&ContentPath>) -> usize {
        if self.view.tabs.is_empty() {
            return 0;
        }
        let key = cell.key(self.store, holder);
        let chosen = self.view.tabs.iter().find(|(other, _)| *other == key);
        // There may be fewer tabs since, in the preview of the design mode.
        (chosen.map(|&(_, tab)| tab))
            .filter(|&tab| tab < cell.tabs.len())
            .unwrap_or(0)
    }

    /// `true` if `place` is that of the object shown.
    pub(super) fn is_shown(&self, place: Place) -> bool {
        matches!(place, Place::Document(obj) if self.object == Some(obj))
    }

    /// The cells of `grid`, the form of the object that this one reads, that `layout` shows, with
    /// those of all its tabs and of the objects it contains.
    pub(super) fn cells_shown<'g>(
        &self,
        grid: &'g FormGrid,
        layout: &FormLayout,
    ) -> Vec<ShownCell<'g>>
    where
        'a: 'g,
    {
        let around = Around {
            place: self.place(),
            holder: self.holder(),
            ..Around::default()
        };
        let mut found = Vec::new();
        self.add_cells(grid, layout, &around, &mut found);
        found
    }

    pub(super) fn add_cells<'g>(
        &self,
        grid: &'g FormGrid,
        layout: &FormLayout,
        around: &Around,
        found: &mut Vec<ShownCell<'g>>,
    ) where
        'a: 'g,
    {
        for (index, cell) in grid.cells.iter().enumerate() {
            if layout.placement(index).is_none() {
                continue;
            }
            match (cell, &layout.inner[index]) {
                (FormCell::Group { grid, .. }, Inner::Group(layout)) => {
                    self.add_cells(grid, layout, around, found);
                    continue;
                }
                (FormCell::Tabs(tabs), Inner::Tabs(layouts)) => {
                    let key = tabs.key(self.store, around.holder.as_ref());
                    for (rank, (tab, layout)) in tabs.tabs.iter().zip(&layouts.tabs).enumerate() {
                        let mut around = around.clone();
                        around.tabs.push((key.clone(), rank));
                        around.hidden |= rank != layouts.current;
                        self.add_cells(&tab.grid, layout, &around, found);
                    }
                    continue;
                }
                _ => {}
            }
            let shown = ShownCell {
                cell,
                around: around.clone(),
            };
            let object = (shown.content())
                .and_then(|(path, cell)| self.object_in(cell, &path, around.place));
            found.push(shown);
            // Beside the box of the object, the tree or the table, its form.
            if let (Some((place, path)), Inner::Object((class, kind), layout)) =
                (object, &layout.inner[index])
                && let Some(grid) = self.view.object_grid(*class, *kind)
            {
                let around = Around {
                    place: Some(place),
                    holder: Some(path),
                    tabs: around.tabs.clone(),
                    hidden: around.hidden,
                };
                self.add_cells(grid, layout, &around, found);
            }
        }
    }

    /// The intent of the choice of the tab of rank `tab` of `cell`.
    pub fn tab_intent(&self, cell: &TabsCell, tab: usize) -> Intent {
        self.intent(FormIntent::ShowTab {
            key: cell.key(self.store, self.holder().as_ref()),
            tab,
        })
    }

    /// The problems that mark the title of the tab of rank `tab` of `cell`, current or not: those
    /// of its fields shown and of the objects of its contents, among `problems`, those of the
    /// object of this form. `layouts`: those of `cell`. `None` without problem.
    pub fn tab_problems(
        &self,
        problems: &FormProblemSet<'a>,
        cell: &TabsCell,
        layouts: &TabsLayout,
        tab: usize,
    ) -> Option<CellProblems> {
        if problems.is_empty() {
            return None;
        }
        let holder = self.holder();
        let (mut features, mut contents) = (Vec::new(), Vec::new());
        for shown in self.cells_shown(&cell.tabs[tab].grid, &layouts.tabs[tab]) {
            // The fields of an object contained have the problems of its content.
            let own = shown.around.holder == holder;
            match shown.cell {
                FormCell::Widget(field) if own => features.push(Feature::Attribute(field.attr)),
                FormCell::Link(link) if own => {
                    features.push(Feature::Reference(link.reference()));
                }
                FormCell::Content(content) => {
                    if own {
                        features.push(Feature::Reference(content.reference()));
                    }
                    contents.extend(shown.content().map(|(path, _)| path));
                }
                _ => {}
            }
        }
        problems.about(&features, &contents)
    }
}

impl Builder<'_, '_> {
    /// The cell of the tabs `tabs`: their titles, and their grids.
    pub(super) fn tabs(&mut self, tabs: &[CheckedTab]) -> TabsCell {
        // Before those of its own tabs.
        let rank = self.tabs_count;
        self.tabs_count += 1;
        let tabs = (tabs.iter())
            .map(|tab| FormTab {
                title: self.lookup.key(&tab.label),
                grid: self.grid(&tab.grid),
            })
            .collect();
        TabsCell {
            class: self.model.full_name(self.class),
            rank,
            tabs,
        }
    }
}
