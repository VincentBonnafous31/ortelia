//! The drawing of a content in a tree (widget `ContentTree`): its label with its buttons on a
//! line, its nodes, then the form of the node selected if it has one (widget `ContentWithForm`),
//! under it or on its right, as for a table.
//!
//! Drawing only: the nodes, the one selected, the state of the buttons and the effect of an arrow
//! come from the presentation. The nodes are those of a tree of the window (module `crate::tree`),
//! in a zone that scrolls alone: with a form under it, at most half of the visible part of the
//! form, so that the settings of the node selected are seen, or more if the rest leaves room free.
//!
//! A node is moved with the mouse: this module measures where the pointer is among the rows, and
//! the presentation tells the place, its mark and its intent.

use egui::scroll_area::ScrollAreaOutput;
use egui::{
    Align, DragAndDrop, Layout, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, UiBuilder,
};
use egui_extras::TableBuilder;
use ortelia_presentation::{
    ContentCell, ContentId, ContentTree, DropMark, FormLayout, FormSide, MenuBarButton, Slot,
    TreeArrow, TreeButtons, TreeDetail, TreePointer,
};

use super::table::{MIN_ROWS, MIN_ROWS_OVER_FORM, draw_invitation, rows_area};
use super::{Drawer, Filling, group_frame, mark_problems};
use crate::drag;
use crate::rows::{self, Arrows, counter_changed};
use crate::scope;
use crate::tree::{INDENT, ROW_HEIGHT, draw_node_rows};

/// The speed of the rows with a node held at the very edge of the tree, in points per second.
const EDGE_SPEED: f32 = 12.0 * ROW_HEIGHT;

/// A node held by the pointer, kept by egui until the button is released or Escape pressed.
struct Held {
    /// The tree, of one view of one application: a node is dropped in its own only.
    tree: egui::Id,
    /// The key of the node.
    node: ContentId,
}

impl Drawer<'_> {
    /// Draws the content of `cell` in a tree; `layout` is that of the form of the node selected.
    pub(super) fn draw_tree(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        layout: Option<&FormLayout>,
    ) {
        let form = self.form;
        ui.horizontal_wrapped(|ui| {
            if let Some(label) = cell.label() {
                ui.add(egui::Label::new(label).extend());
            }
            if let Some(buttons) = form.tree_buttons(cell) {
                self.draw_tree_buttons(ui, buttons);
            }
        });
        self.draw_with_detail(ui, cell, layout, |drawer, ui, over| {
            drawer.draw_tree_rows(ui, cell, over);
        });
    }

    /// Draws the nodes of the tree of `cell`, which leave room for a form under them if `over`.
    fn draw_tree_rows(&mut self, ui: &mut egui::Ui, cell: &ContentCell, over: bool) {
        let form = self.form;
        let id = scope::id(
            ui.ctx(),
            ("content_tree", form.id(), form.content_path(cell)),
        );
        let tree = form.content_tree(cell);
        let spacing = ui.spacing().item_spacing.y;
        let pitch = ROW_HEIGHT + spacing;
        // The room of a row in an empty tree: it does not pass for a line.
        let wanted = tree.len().max(1) as f32 * pitch;
        let (height, shrinks) = if over {
            let room = self.room_for_rows(ui, 0.5, MIN_ROWS_OVER_FORM * pitch);
            Filling::height(ui, &form, self.page.height, (wanted, room), false)
        } else {
            let room = self.room_for_rows(ui, 1.0, MIN_ROWS * pitch);
            (wanted.min(room), false)
        };
        let size = egui::vec2(ui.available_width(), height);
        let (response, mut child) = rows_area(ui, id, size, Role::Tree, cell);
        let area = response.rect;
        if self.draw_nodes(&mut child, id, tree, shrinks) {
            ui.scroll_to_rect(area, None);
        }
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.painter()
            .rect_stroke(area, 2.0, line, egui::StrokeKind::Outside);
        mark_problems(ui, response, self.problems.tree(cell));
    }

    /// Draws the rows of a table or of a tree of `cell` by `rows`, then `detail`, the form of the
    /// one selected placed by `layout`: under them (`rows` then receives `true`), or on their right,
    /// each taking half of the width.
    pub(super) fn draw_with_detail(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        layout: Option<&FormLayout>,
        rows: impl FnOnce(&mut Self, &mut egui::Ui, bool),
    ) {
        let detail = self.form.selected_form(cell);
        if cell.form_side() != Some(FormSide::Right) {
            rows(self, ui, cell.form_side().is_some());
            if let Some(detail) = detail {
                self.draw_object_detail(ui, cell, detail, layout);
            }
            return;
        }
        let space = ui.spacing().item_spacing.x;
        let size = egui::vec2(
            ((ui.available_width() - space) / 2.0).floor(),
            ui.available_height(),
        );
        let left = Rect::from_min_size(ui.cursor().min, size);
        let right = left.translate(egui::vec2(size.x + space, 0.0));
        let half = |area: Rect| {
            UiBuilder::new()
                .max_rect(area)
                .layout(Layout::top_down(Align::Min))
        };
        let mut child = ui.new_child(half(left));
        rows(self, &mut child, false);
        let mut drawn = child.min_rect();
        if let Some(detail) = detail {
            let mut child = ui.new_child(half(right));
            self.draw_object_detail(&mut child, cell, detail, layout);
            drawn = drawn.union(child.min_rect());
        }
        ui.allocate_rect(drawn, Sense::hover());
    }

    /// Draws the form of the object selected in a tree or in a table, placed by `layout`, or the text
    /// that invites to select one.
    fn draw_object_detail(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        detail: TreeDetail<'_>,
        layout: Option<&FormLayout>,
    ) {
        let (object, key, title, form) = match detail {
            TreeDetail::Invite(text) => return draw_invitation(ui, &text),
            TreeDetail::Object {
                object,
                key,
                title,
                form,
            } => (object, key, title, form),
        };
        let form = *form;
        let (Some(grid), Some(layout)) = (form.form(), layout) else {
            return;
        };
        let problems = self.problems.content_object(cell, Slot::Object(object));
        let mut drawer = self.of_object(form, &problems);
        if cell.has_row_form() && cell.form_side() == Some(FormSide::Below) {
            // The table above has its own half: the contents of this form share another page, that
            // the form scrolls to.
            drawer.page.top = ui.cursor().top();
        }
        // The widgets of a node never pass for those of another one.
        ui.push_id(key, |ui| {
            group_frame(ui).show(ui, |ui| {
                if let Some(title) = title {
                    ui.strong(title);
                }
                let width = ui.available_width();
                if grid.cells.is_empty()
                    && let Some(text) = form.no_setting_text()
                {
                    // Without it, the frame would pass for a form not drawn.
                    ui.set_min_width(width);
                    ui.weak(text);
                    return;
                }
                drawer.draw_grid(ui, grid, layout, width);
            });
        });
        self.intents.append(&mut drawer.intents);
    }

    fn draw_tree_buttons(&mut self, ui: &mut egui::Ui, buttons: TreeButtons<'_>) {
        let texts = self.texts;
        if buttons.add.is_empty() {
            self.draw_table_button(ui, &format!("+ {}", texts.content_add), None);
        } else {
            self.draw_add_buttons(ui, buttons.add, 1);
        }
        self.draw_table_button(ui, &texts.button_delete, buttons.remove);
        let [up, down] = buttons.moves;
        self.draw_table_button(ui, &texts.content_move_up, up);
        self.draw_table_button(ui, &texts.content_move_down, down);
        let [enter, leave] = buttons.nest;
        self.draw_table_button(ui, &texts.content_enter, enter);
        self.draw_table_button(ui, &texts.content_leave, leave);
        if let Some((text, intent)) = buttons.fill {
            self.draw_table_button(ui, text, intent);
        }
        if let Some(MenuBarButton { intent }) = buttons.menu_bar {
            let tip = &texts.menu_bar_default_tip;
            self.draw_table_button(ui, &texts.menu_bar_default, intent)
                .on_hover_text(tip)
                .on_disabled_hover_text(tip);
        }
    }

    /// Draws the nodes of `tree` in `ui`; `true` if it scrolls to one to show. If the tree
    /// `shrinks`, the node selected stays in sight: the settings of a node just clicked may take
    /// its place.
    fn draw_nodes(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        mut tree: ContentTree<'_>,
        shrinks: bool,
    ) -> bool {
        let focus_id = rows::focus_id(id);
        let arrows = rows::read_arrows(ui, focus_id, Arrows::All);
        let key_intent = [
            (arrows.up, TreeArrow::Up),
            (arrows.down, TreeArrow::Down),
            (arrows.left, TreeArrow::Left),
            (arrows.right, TreeArrow::Right),
        ]
        .into_iter()
        .find_map(|(pressed, arrow)| pressed.then_some(arrow))
        .and_then(|arrow| tree.arrow_intent(arrow));

        let revealed = (tree.revealed())
            .filter(|reveal| counter_changed(ui, id, reveal.count, true))
            .and_then(|reveal| reveal.row);
        let height = ui.available_height();
        // The part of the tree in sight: the form may have scrolled a part of it away.
        let seen = ui.clip_rect();
        // On a touch screen, a finger on the rows scrolls them: the buttons move the nodes.
        let sense = if tree.movable() && !ui.input(|i| i.has_touch_screen()) {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };
        let mut rows: Vec<(usize, Rect)> = Vec::new();
        let mut taken = None;
        // Given to the tree once its rows are drawn: a node drawn borrows it.
        let (mut clicked, mut toggled) = (Vec::new(), Vec::new());
        let texts = self.texts;
        let scrolled = ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
            let offset = ui.data_mut(|data| data.remove_temp::<f32>(edge_offset(id)));
            let mut builder = TableBuilder::new(ui)
                .sense(sense)
                .auto_shrink([false, true])
                .min_scrolled_height(0.0)
                .max_scroll_height(height);
            if let Some(offset) = offset {
                builder = builder.vertical_scroll_offset(offset);
            }
            let count = tree.len();
            let kept = shrinks.then(|| tree.selected_row()).flatten();
            let scroll_to = revealed.or(kept);
            let node = |row| tree.node(row);
            draw_node_rows(builder, count, scroll_to, texts, node, |click| {
                rows.push((click.row, click.response.rect));
                if click.response.drag_started_by(egui::PointerButton::Primary) {
                    taken = Some(click.row);
                }
                if click.response.clicked() {
                    clicked.push(click.row);
                }
                if click.toggled || click.response.double_clicked() {
                    toggled.push(click.row);
                }
            })
        });
        let selected = clicked.iter().filter_map(|&row| tree.select_intent(row));
        self.intents.extend(selected);
        let folded = toggled.iter().filter_map(|&row| tree.toggle_intent(row));
        self.intents.extend(folded);
        if let Some(node) = taken.and_then(|row| tree.key(row)) {
            DragAndDrop::set_payload(ui.ctx(), Held { tree: id, node });
        }
        let dropped = held_node(ui, id).and_then(|held| {
            scroll_at_edge(ui, id, seen, &scrolled.inner);
            drag_over(ui, held, &tree, &rows, seen)
        });
        rows::register_focus(ui, focus_id, !clicked.is_empty() || dropped.is_some());
        self.intents.extend(dropped);
        self.intents.extend(key_intent);
        revealed.is_some()
    }
}

/// The key of the node of the tree `id` that the pointer holds.
fn held_node(ui: &egui::Ui, id: egui::Id) -> Option<ContentId> {
    let held = DragAndDrop::payload::<Held>(ui.ctx())?;
    (held.tree == id).then_some(held.node)
}

/// Where the offset that [`scroll_at_edge`] gives to the rows of the tree `id` waits for the next
/// frame.
fn edge_offset(id: egui::Id) -> egui::Id {
    id.with("edge_offset")
}

/// Scrolls the rows, whose state is `rows`, in the next frame, if the node is held near the top
/// or the bottom of `area`: within a row, the nearer, the faster.
fn scroll_at_edge(ui: &egui::Ui, id: egui::Id, area: Rect, rows: &ScrollAreaOutput<()>) {
    let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) else {
        return;
    };
    if !area.expand2(egui::vec2(0.0, ROW_HEIGHT)).contains(pointer) {
        return;
    }
    let near = |distance: f32| (1.0 - distance / ROW_HEIGHT).clamp(0.0, 1.0);
    let direction = near(area.bottom() - pointer.y) - near(pointer.y - area.top());
    let step = direction * EDGE_SPEED * ui.input(|i| i.stable_dt).min(0.1);
    let last = (rows.content_size.y - rows.inner_rect.height()).max(0.0);
    let current = rows.state.clamped_offset().y;
    let offset = (current + step).clamp(0.0, last);
    // Nothing at the end of the rows: the frames would follow one another for nothing.
    if offset != current {
        ui.data_mut(|data| data.insert_temp(edge_offset(id), offset));
        ui.request_repaint();
    }
}

/// Shows where the node of key `held`, held over `area`, would go, among its rows drawn `rows`;
/// its intent once the button is released there.
fn drag_over(
    ui: &egui::Ui,
    held: ContentId,
    tree: &ContentTree<'_>,
    rows: &[(usize, Rect)],
    area: Rect,
) -> Option<ortelia_presentation::Intent> {
    let (pointer, released) = drag::held_pointer(ui)?;
    let spacing = ui.spacing().item_spacing.y;
    let place = pointer
        .filter(|&pointer| area.contains(pointer))
        .and_then(|pointer| {
            // The space between two rows belongs to the first one; that under the last, to it.
            let (row, rect) = (rows.iter())
                .find(|(_, rect)| pointer.y < rect.bottom() + spacing)
                .or(rows.last())?;
            let at = TreePointer {
                row: *row,
                height: ((pointer.y - rect.top()) / rect.height()).clamp(0.0, 1.0),
                // `as` gives 0 for a pointer before the first indent.
                depth: ((pointer.x - rect.left()) / INDENT) as u32,
            };
            Some((*rect, tree.drop_place(held, at)?))
        });
    if released {
        return place.map(|(_, (_, intent))| intent);
    }
    drag::show_cursor(ui, place.is_some());
    // The row held is dimmed: it stays there until the drop.
    let dim = drag::dim_color(ui);
    let row = tree.row_of(held);
    if let Some((_, rect)) = rows.iter().find(|(drawn, _)| Some(*drawn) == row) {
        // Its background goes to the middle of the space between two rows.
        let rect = rect.expand2(egui::vec2(0.0, spacing / 2.0));
        ui.painter().rect_filled(rect.intersect(area), 0.0, dim);
    }
    if let Some((rect, (mark, _))) = place {
        draw_mark(ui, mark, rect, area);
    }
    None
}

fn draw_mark(ui: &egui::Ui, mark: DropMark, rect: Rect, area: Rect) {
    let stroke = Stroke::new(2.0, ui.visuals().selection.stroke.color);
    match mark {
        DropMark::Line { below, depth } => {
            let half = ui.spacing().item_spacing.y / 2.0;
            let y = if below {
                rect.bottom() + half
            } else {
                rect.top() - half
            };
            // Whole, even above the first row.
            let y = y.clamp(area.top() + 1.0, area.bottom() - 1.0);
            let left = rect.left() + depth as f32 * INDENT;
            ui.painter().hline(left..=area.right(), y, stroke);
        }
        DropMark::Frame => {
            let rect = rect.intersect(area);
            (ui.painter()).rect_stroke(rect, 2.0, stroke, StrokeKind::Inside);
        }
    }
}
