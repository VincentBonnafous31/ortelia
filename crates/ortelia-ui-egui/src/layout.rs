//! The layout of the window, drawn by egui_tiles: a `Linear` container per split, a `Tabs`
//! container per tab stack, a pane per view. The structure stays that of `app.json`: no
//! simplification of the tree; only the separators move and the current tabs change, and
//! each goes back to the presentation as an intent.
//!
//! The tree of egui_tiles is to the layout of the presentation what a tree of SWT widgets is to
//! the EMF model it shows: the truth is in the model (the presentation), the widgets report the
//! gestures of the user. It is built once, at the opening, after the session state was restored;
//! from then on, only the user changes the shares, and the presentation follows by the intents.
//! The current tab of a stack is given again by the presentation at each frame.

use std::collections::HashMap;

use crate::drag;
use crate::scope::{self, Scope};
use egui::{Align, CursorIcon, DragAndDrop, Layout, PointerButton, Rect, Sense, UiBuilder};
use egui_tiles::{
    Behavior, Container, EditAction, Linear, LinearDir, SimplificationOptions, TabState, Tabs,
    Tile, TileId, Tiles, Tree, UiResponse,
};
use ortelia_presentation::{
    AppState, Area, Direction, DropTarget, Intent, LayoutNode, MainContent, ViewRef,
};

use crate::actions::{self, ViewActions};
use crate::{chart, form, table, tabs, tree, view_config};
use limits::RowsHeights;

mod limits;

/// The margin of a view, on each side, in points: that of the central panel of egui, which has
/// none around the tiles, so that they reach the edges of the window. The widgets of a view do
/// not touch the separators.
pub(crate) const VIEW_MARGIN: i8 = 8;

/// A difference of share below this is a rounding, not a move of a separator: a point in a
/// window of 4000 points is 0.00025.
const SHARE_TOLERANCE: f32 = 1e-5;

/// A pane of egui_tiles: a view, by its identifier.
#[derive(Debug)]
struct Pane {
    view: String,
}

/// A content of the window held by the pointer, by its identifier, kept by egui until the button
/// is released or Escape pressed. Never dropped by egui_tiles, which would change its own tree.
struct HeldContent(String);

/// The tree of egui_tiles of the layout of an application, and the tiles of its containers.
pub(crate) struct LayoutTiles {
    tree: Tree<Pane>,
    /// The splits, by identifier, with their tile, in the order of the layout.
    containers: Vec<(String, TileId)>,
    /// The split whose separator the user is moving: its shares were given, not yet its release.
    moving: Option<String>,
}

impl LayoutTiles {
    /// The tiles of the main window of `state`, drawn in the scope `scope`; `None` without
    /// application.
    pub(crate) fn of(state: &AppState, scope: Scope) -> Option<LayoutTiles> {
        let id = egui::Id::unique((scope, "ortelia-layout"));
        main_layout(state).map(|layout| LayoutTiles::new(layout, id))
    }

    /// The tiles of `layout`, the content of a window, drawn under the identifier `id`.
    pub(crate) fn new(layout: &LayoutNode, id: egui::Id) -> LayoutTiles {
        let mut layout_tiles = LayoutTiles {
            tree: Tree::empty(id),
            containers: Vec::new(),
            moving: None,
        };
        let root = layout_tiles.insert(layout);
        layout_tiles.tree.root = Some(root);
        layout_tiles
    }

    /// Inserts the tiles of `node` and of its children; gives the tile of `node`.
    fn insert(&mut self, node: &LayoutNode) -> TileId {
        let children: Vec<TileId> = (node.children().iter())
            .map(|child| self.insert(child))
            .collect();
        let tiles = &mut self.tree.tiles;
        let id = node.id().to_owned();
        match node {
            LayoutNode::View(_) => tiles.insert_pane(Pane { view: id }),
            LayoutNode::Split(split) => {
                let dir = match split.direction() {
                    Direction::Horizontal => LinearDir::Horizontal,
                    Direction::Vertical => LinearDir::Vertical,
                };
                let mut linear = Linear::new(dir, children);
                // Only the ratios count. egui_tiles gives 1 to each child by default: the same
                // total, the number of children, keeps its double-click (which averages two
                // neighbours) consistent.
                let count = linear.children.len() as f32;
                for (&child, &part) in linear.children.iter().zip(split.parts()) {
                    linear.shares.set_share(child, part * count);
                }
                let tile = tiles.insert_container(linear);
                self.containers.push((id, tile));
                tile
            }
            LayoutNode::TabStack(_) => {
                let tile = tiles.insert_container(Tabs::new(children));
                self.containers.push((id, tile));
                tile
            }
        }
    }

    /// Draws `layout`, the content that these tiles were built from, in `ui`, the views from
    /// `state`, which says if the user can move them elsewhere. Gives the intents of the views, then
    /// the tabs chosen, the shares of each split whose separator moved, then its release:
    /// egui_tiles signals the moves of a separator, never the end of the gesture.
    pub(crate) fn draw(
        &mut self,
        ui: &mut egui::Ui,
        state: &AppState,
        layout: &LayoutNode,
    ) -> Vec<Intent> {
        let movable = state.moves_contents(layout.id());
        let titles = self.show_tabs(state, layout);
        let window = ui.available_rect_before_wrap();
        let shares = limits::height_shares(&self.tree.tiles, &self.containers);
        let mut behavior = LayoutBehavior {
            state,
            titles,
            containers: &self.containers,
            movable,
            title_rects: Vec::new(),
            rows_heights: RowsHeights::new(),
            intents: Vec::new(),
            resized: false,
            outlined: None,
        };
        self.tree.ui(&mut behavior, ui);
        let LayoutBehavior {
            mut intents,
            resized,
            outlined,
            title_rects,
            rows_heights,
            ..
        } = behavior;
        if movable {
            intents.extend(self.drag_over(ui, state, window, &title_rects));
        }
        if let Some(rect) = outlined.and_then(|id| self.rect_of(&id)) {
            // Over the views, under the menu, which is in a layer above.
            let stroke = egui::Stroke::new(2.0, ui.visuals().selection.bg_fill);
            (ui.painter()).rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
        }
        self.add_chosen_tabs(layout, &mut intents);
        // Only after a move by the user: a change of the parts by the presentation is never
        // sent back to it.
        if resized {
            // A double-click shares the place of two neighbours: it pushes no other view.
            let pushes = !ui.input(|i| i.pointer.button_double_clicked(PointerButton::Primary));
            limits::keep_rows(&mut self.tree.tiles, &shares, &rows_heights, pushes);
            self.add_moves(layout, &mut intents);
        }
        // A double-click on a separator moves it with the button already released: both intents
        // are then of the same frame.
        if self.moving.is_some() && !ui.input(|input| input.pointer.any_down()) {
            let split = self.moving.take();
            intents.extend(split.map(|split| Intent::SplitReleased { split }));
        }
        intents
    }

    /// Makes current the tab that the presentation gives in each stack, and gives the title of
    /// each tab.
    fn show_tabs(&mut self, state: &AppState, layout: &LayoutNode) -> HashMap<TileId, String> {
        let mut titles = HashMap::new();
        for (id, tile) in &self.containers {
            if let Some(Tile::Container(Container::Tabs(tabs))) = self.tree.tiles.get_mut(*tile)
                && let Some(stack) = layout.tab_stack(id)
            {
                tabs.active = tabs.children.get(stack.current()).copied();
                titles.extend(tabs.children.iter().copied().zip(state.tab_titles(id)));
            }
        }
        titles
    }

    /// Adds to `intents` the tabs clicked: egui_tiles made them active.
    fn add_chosen_tabs(&self, layout: &LayoutNode, intents: &mut Vec<Intent>) {
        for (id, tile) in &self.containers {
            if let Some(Tile::Container(Container::Tabs(tabs))) = self.tree.tiles.get(*tile)
                && let Some(stack) = layout.tab_stack(id)
                && let Some(rank) = (tabs.children.iter()).position(|&tab| tabs.is_active(tab))
                && rank != stack.current()
            {
                intents.push(Intent::ShowTab {
                    stack: id.clone(),
                    tab: stack.children()[rank].id().to_owned(),
                });
            }
        }
    }

    /// While a content is held: tints the place, given by the presentation, where it would go;
    /// its intent once the button is released there.
    fn drag_over(
        &self,
        ui: &egui::Ui,
        state: &AppState,
        window: Rect,
        titles: &[(TileId, Rect)],
    ) -> Option<Intent> {
        let HeldContent(held) = &*DragAndDrop::payload::<HeldContent>(ui.ctx())?;
        let (pointer, released) = drag::held_pointer(ui)?;
        let place = (pointer.filter(|&at| window.contains(at))).and_then(|at| {
            let title = titles.iter().find(|(_, rect)| rect.contains(at));
            let target = if let Some(&(tile, rect)) = title {
                DropTarget::Title {
                    tab: content_of(&self.tree.tiles, &self.containers, tile)?,
                    area: area_of(rect),
                }
            } else {
                let (view, rect) = self.view_at(at)?;
                DropTarget::View {
                    id: view,
                    area: area_of(rect),
                }
            };
            state.drop_content(held, target, (at.x, at.y), area_of(window))
        });
        if released {
            return place.map(|(_, intent)| intent);
        }
        drag::show_cursor(ui, place.is_some());
        // What is held is dimmed: it stays there until the drop.
        if let Some(rect) = self.rect_of(held) {
            let dim = drag::dim_color(ui);
            ui.painter().rect_filled(rect, 0.0, dim);
        }
        if let Some((mark, _)) = place {
            let rect = Rect::from_min_max(
                egui::pos2(mark.left, mark.top),
                egui::pos2(mark.right, mark.bottom),
            );
            let color = ui.visuals().selection.bg_fill;
            (ui.painter()).rect_filled(rect, 0.0, color.gamma_multiply(0.5));
            let stroke = egui::Stroke::new(2.0, color);
            (ui.painter()).rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
        }
        None
    }

    /// The view drawn at the point `at`, and its place.
    fn view_at(&self, at: egui::Pos2) -> Option<(&str, Rect)> {
        let tiles = &self.tree.tiles;
        tiles.iter().find_map(|(&tile, content)| {
            let Tile::Pane(pane) = content else {
                return None;
            };
            // A hidden tab has no place.
            let rect = tiles.rect(tile).filter(|rect| rect.contains(at))?;
            Some((pane.view.as_str(), rect))
        })
    }

    /// The place of the content `id`, as drawn in this frame.
    fn rect_of(&self, id: &str) -> Option<egui::Rect> {
        let tiles = &self.tree.tiles;
        let container =
            (self.containers.iter()).find_map(|(found, tile)| (found == id).then_some(*tile));
        let tile = container.or_else(|| {
            tiles.iter().find_map(|(tile, content)| match content {
                Tile::Pane(pane) if pane.view == id => Some(*tile),
                _ => None,
            })
        })?;
        tiles.rect(tile)
    }

    /// Adds to `intents` the shares of each split whose separator moved.
    fn add_moves(&mut self, layout: &LayoutNode, intents: &mut Vec<Intent>) {
        for (id, tile) in &self.containers {
            if let Some(Tile::Container(Container::Linear(linear))) = self.tree.tiles.get(*tile)
                && let Some(split) = layout.split(id)
            {
                let shares: Vec<f32> = linear.children.iter().map(|&c| linear.shares[c]).collect();
                // egui_tiles signals a resize at each frame while the separator is held, moved
                // or not: only shares that differ from the parts of the presentation are given,
                // as for the widths of the columns, so that nothing is drawn again for nothing.
                let total: f32 = shares.iter().sum();
                let moved = shares
                    .iter()
                    .zip(split.parts())
                    .any(|(share, part)| (share / total - part).abs() > SHARE_TOLERANCE);
                if moved {
                    self.moving = Some(id.clone());
                    intents.push(Intent::SplitResized {
                        split: id.clone(),
                        shares,
                    });
                }
            }
        }
    }
}

/// The content of the main window of `state`; `None` without application.
pub(crate) fn main_layout(state: &AppState) -> Option<&LayoutNode> {
    match state.content() {
        MainContent::Layout(layout) => Some(layout),
        MainContent::Nothing => None,
    }
}

/// The identifier of the content drawn in the tile `tile`.
fn content_of<'a>(
    tiles: &'a Tiles<Pane>,
    containers: &'a [(String, TileId)],
    tile: TileId,
) -> Option<&'a str> {
    match tiles.get(tile)? {
        Tile::Pane(pane) => Some(&pane.view),
        Tile::Container(_) => {
            (containers.iter()).find_map(|(id, found)| (*found == tile).then_some(id.as_str()))
        }
    }
}

fn area_of(rect: Rect) -> Area {
    Area {
        left: rect.left(),
        top: rect.top(),
        right: rect.right(),
        bottom: rect.bottom(),
    }
}

/// Holds the content `id` from the start of a drag of `grip`, its band or its title.
fn hold_from(grip: &egui::Response, id: &str) {
    if grip.drag_started_by(PointerButton::Primary) {
        DragAndDrop::set_payload(&grip.ctx, HeldContent(id.to_owned()));
    }
}

/// How egui_tiles draws our tiles, for one frame: it borrows the state, to draw the views, and
/// gathers their intents.
struct LayoutBehavior<'a> {
    state: &'a AppState,
    /// The title of each tab.
    titles: HashMap<TileId, String>,
    /// The splits and the tab stacks, with their tile.
    containers: &'a [(String, TileId)],
    /// The contents can be dragged elsewhere, in design mode.
    movable: bool,
    /// The place of the title of each tab, its part in sight.
    title_rects: Vec<(TileId, Rect)>,
    /// The smallest height of each view that shows rows.
    rows_heights: RowsHeights,
    intents: Vec<Intent>,
    /// Set when a separator moved, by a drag or a double-click.
    resized: bool,
    /// The content whose entries are shown, in design mode.
    outlined: Option<String>,
}

impl LayoutBehavior<'_> {
    /// After the widgets of the view: its menu in design mode, then the intents of the actions
    /// chosen, after those of the widget: a right click selects a row before the action of its
    /// menu runs.
    fn end_view(&mut self, mut actions: ViewActions<'_>, container: &egui::Response) {
        if let Some(outlined) = actions.view_menu(container) {
            self.outlined = Some(outlined.to_owned());
        }
        self.intents.extend(actions.chosen);
    }
}

impl Behavior<Pane> for LayoutBehavior<'_> {
    fn pane_ui(&mut self, ui: &mut egui::Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        let state = self.state;
        let view = &pane.view;
        let top = ui.max_rect().top();
        // The bottom of the last row to keep, and the margin of the view.
        let keep_to = |heights: &mut RowsHeights, bottom: f32| {
            heights.insert(tile_id, bottom + f32::from(VIEW_MARGIN) - top);
        };
        // The whole place of the view, margin included, under its widgets.
        let container = actions::container(ui, scope::id(ui.ctx(), ("view", view)));
        egui::Frame::new().inner_margin(VIEW_MARGIN).show(ui, |ui| {
            let texts = state.texts();
            let mut actions = ViewActions::of(state, view);
            if let Some(band) = state.view_band(view) {
                let sense = if self.movable {
                    drag::GRAB
                } else {
                    Sense::hover()
                };
                let grip = view_config::draw_band(ui, view, &band, sense, &mut self.intents);
                hold_from(&grip, view);
                if self.movable {
                    grip.on_hover_cursor(CursorIcon::Grab);
                }
            }
            if let Some(config) = state.view_config(view) {
                view_config::draw_config(ui, view, config, texts, &mut self.intents);
                self.end_view(actions, &container);
                return;
            }
            match state.view(view) {
                // The intents of the table and of the tree, addressed to their view.
                Some(ViewRef::Table(table)) => {
                    let drawn = table::draw_table_view(ui, table, texts, &mut actions);
                    keep_to(&mut self.rows_heights, drawn.least_bottom);
                    let addressed = drawn.intents.into_iter().map(|i| Intent::table(view, i));
                    self.intents.extend(addressed);
                }
                Some(ViewRef::Tree(tree)) => {
                    let drawn = tree::draw_tree_view(ui, tree, texts, &mut actions);
                    keep_to(&mut self.rows_heights, drawn.least_bottom);
                    let addressed = drawn.intents.into_iter().map(|i| Intent::tree(view, i));
                    self.intents.extend(addressed);
                }
                // The intents of the form are addressed to its view already.
                Some(ViewRef::Form(form)) => {
                    self.intents.extend(form::draw_form_view(ui, form, texts));
                }
                Some(ViewRef::Chart(chart)) => {
                    let drawn = chart::draw_chart_view(ui, view, chart, texts);
                    let addressed = drawn.into_iter().map(|i| Intent::chart(view, i));
                    self.intents.extend(addressed);
                }
                Some(ViewRef::Empty) | None => {}
            }
            self.end_view(actions, &container);
        });
        // Never `DragStarted`: egui_tiles moves nothing.
        UiResponse::None
    }

    /// After the titles of a tab stack: the line under them, across the stack.
    fn tab_bar_trailing_ui(
        &mut self,
        tiles: &Tiles<Pane>,
        ui: &mut egui::Ui,
        tile_id: TileId,
        tabs: &Tabs,
    ) {
        let Some(stack) = tiles.rect(tile_id) else {
            return;
        };
        let bottom = stack.top() + self.tab_bar_height(ui.style());
        let current = (self.title_rects.iter())
            .find(|(tab, seen)| tabs.is_active(*tab) && seen.is_positive())
            .map(|(_, seen)| seen.x_range());
        // The titles scroll, not the line.
        let painter = ui.painter().with_clip_rect(stack);
        tabs::draw_line(&painter, stack.x_range(), bottom, current);
    }

    /// The title of a tab, as those of a form.
    fn tab_ui(
        &mut self,
        tiles: &mut Tiles<Pane>,
        ui: &mut egui::Ui,
        id: egui::Id,
        tile_id: TileId,
        tab: &TabState,
    ) -> egui::Response {
        let title = self.titles.get(&tile_id).map_or("", String::as_str);
        // On the line at the bottom of the bar.
        let on_line = UiBuilder::new()
            .id_salt(id)
            .layout(Layout::left_to_right(Align::Max));
        let response = (ui.scope_builder(on_line, |ui| {
            ui.add_space(tabs::TITLE_GAP);
            tabs::draw_title(ui, title, None, tab.active)
        }))
        .inner;
        let seen = response.rect.intersect(ui.clip_rect());
        self.title_rects.push((tile_id, seen));
        if !self.movable {
            return response;
        }
        let response = response.interact(Sense::DRAG);
        if let Some(content) = content_of(tiles, self.containers, tile_id) {
            hold_from(&response, content);
        }
        response
    }

    /// Required by the trait; not shown, `tab_ui` drawing the titles.
    fn tab_title_for_pane(&mut self, pane: &Pane) -> egui::WidgetText {
        pane.view.clone().into()
    }

    /// No tile is dragged by egui_tiles: the structure is that of `app.json`.
    fn is_tile_draggable(&self, _tiles: &Tiles<Pane>, _tile_id: TileId) -> bool {
        false
    }

    /// No simplification: by default, egui_tiles would join two nested splits of the same
    /// direction, or remove a split left with one child, and the tiles would no longer match
    /// the splits of the presentation.
    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions::OFF
    }

    fn on_edit(&mut self, action: EditAction) {
        if action == EditAction::TileResized {
            self.resized = true;
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
