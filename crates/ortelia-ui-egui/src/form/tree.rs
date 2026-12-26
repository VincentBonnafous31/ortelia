//! The drawing of a content in a tree (widget `ContentTree`, design D358): its label with its
//! buttons on a line, its nodes, then the form of the node selected.
//!
//! Drawing only: the nodes, the one selected, the state of the buttons and the effect of an arrow
//! come from the presentation. The nodes are those of a tree of the window (module `crate::tree`),
//! in a zone that scrolls alone: at most half of the visible part of the form, so that the
//! settings of the node selected are seen under it, or more if the rest leaves room free.

use egui::{Role, ScrollArea};
use egui_extras::TableBuilder;
use ortelia_presentation::{
    ContentCell, ContentTree, FormLayout, Slot, TreeArrow, TreeButtons, TreeDetail,
};

use super::table::{MIN_ROWS_WITH_DETAIL, draw_invitation, rows_area};
use super::{Drawer, Filling, group_frame, mark_problems};
use crate::rows::{self, Arrows, counter_changed};
use crate::scope;
use crate::tree::{ROW_HEIGHT, draw_node_rows};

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

        let id = scope::id(
            ui.ctx(),
            ("content_tree", form.id(), form.content_path(cell)),
        );
        let tree = form.content_tree(cell);
        let spacing = ui.spacing().item_spacing.y;
        let pitch = ROW_HEIGHT + spacing;
        // The room of a row in an empty tree: it does not pass for a line.
        let wanted = tree.len().max(1) as f32 * pitch;
        let room = self.room_for_rows(ui, 0.5, MIN_ROWS_WITH_DETAIL * pitch);
        let (height, shrinks) = Filling::height(ui, &form, self.page.height, wanted, room);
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

        match form.tree_detail(cell) {
            Some(TreeDetail::Invite(text)) => draw_invitation(ui, &text),
            Some(TreeDetail::Object { object, key, form }) => {
                let (Some(grid), Some(layout)) = (form.form(), layout) else {
                    return;
                };
                let problems = self.problems.content_object(cell, Slot::Object(object));
                let mut drawer = self.of_object(*form, &problems);
                // The widgets of a node never pass for those of another one.
                ui.push_id(key, |ui| {
                    group_frame(ui).show(ui, |ui| {
                        let width = ui.available_width();
                        drawer.draw_grid(ui, grid, layout, width);
                    });
                });
                self.intents.append(&mut drawer.intents);
            }
            None => {}
        }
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
        // Given to the tree once its rows are drawn: a node drawn borrows it.
        let (mut clicked, mut toggled) = (Vec::new(), Vec::new());
        let texts = self.texts;
        ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
            let builder = TableBuilder::new(ui)
                .auto_shrink([false, true])
                .min_scrolled_height(0.0)
                .max_scroll_height(height);
            let count = tree.len();
            let kept = shrinks.then(|| tree.selected_row()).flatten();
            let scroll_to = revealed.or(kept);
            let node = |row| tree.node(row);
            draw_node_rows(builder, count, scroll_to, texts, node, |click| {
                if click.response.clicked() {
                    clicked.push(click.row);
                }
                if click.toggled || click.response.double_clicked() {
                    toggled.push(click.row);
                }
            });
        });
        let selected = clicked.iter().filter_map(|&row| tree.select_intent(row));
        self.intents.extend(selected);
        let folded = toggled.iter().filter_map(|&row| tree.toggle_intent(row));
        self.intents.extend(folded);
        rows::register_focus(ui, focus_id, !clicked.is_empty());
        self.intents.extend(key_intent);
        revealed.is_some()
    }
}
