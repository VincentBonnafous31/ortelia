//! The drawing of a list (a content in a table or in a tree) with the form of its row (widget
//! `ContentWithForm`), under it or on its right, and the separator between them, which the user
//! drags.
//!
//! The size of the list, its height or its width, never depends on the form nor on the rows: the
//! presentation keeps the one that the user gave, and this module bounds it, for the bounds depend
//! on the fonts and on the view. Where the list ends the form of the view, it shares with the form
//! of its row the height that the rest leaves, and each one scrolls alone, as the two sides of a
//! `SashForm` in SWT. Anywhere else, the form of the row is as high as it needs, and scrolls with
//! what holds it.

use egui::{CursorIcon, Rangef, Rect, Role, ScrollArea, Sense, Vec2, WidgetInfo, pos2, vec2};
use ortelia_presentation::{ContentCell, FormLayout, FormSide, Slot, TreeDetail};

use super::buttons::{ListButtons, column_room};
use super::table::draw_invitation;
use super::{Drawer, Page, child_at, group_frame};
use crate::{drag, rows, scope};

/// The room between the list and the form of its row, where the pointer takes the separator.
pub(super) const GAP: f32 = 8.0;
/// The length of the mark drawn in the middle of the separator.
const GRIP: f32 = 32.0;
/// The least height, or width, of the form of the row, and the least width of the list.
const LEAST_SIDE: f32 = 80.0;
/// The part of the visible height that the list starts with, and its least number of rows then.
const START_SHARE: f32 = 0.4;
const START_ROWS: f32 = 3.0;
/// The smallest height of a list without form that scrolls, in rows: in a very low view, the form
/// scrolls.
const ALONE_ROWS: f32 = 10.0;

/// The rows of a list: what bounds its height.
pub(super) struct ListRows {
    /// The room of the headers.
    pub(super) head: f32,
    /// The height of a row, without the space under it.
    pub(super) row_height: f32,
    pub(super) count: usize,
}

/// The room of a list.
#[derive(Clone, Copy)]
pub(super) struct ListRoom {
    share: ListShare,
    /// The height of the buttons at its left: it is at least as high.
    least: f32,
}

/// What a list shares its room with.
#[derive(Clone, Copy)]
enum ListShare {
    /// No form.
    Alone,
    /// The form of its row, under it. `most`: the greatest height of the list.
    Over { most: f32 },
    /// The form of its row, on its right. `height`: the height of the list, unless it is that of
    /// its rows.
    Beside { height: Option<f32> },
}

impl Drawer<'_> {
    /// The height of the list of `cell` drawn at the cursor in `room`, and the limits of the one
    /// that the user may give it.
    pub(super) fn list_height(
        &self,
        ui: &egui::Ui,
        cell: &ContentCell,
        room: ListRoom,
        rows: &ListRows,
    ) -> (f32, Rangef) {
        let pitch = rows.row_height + ui.spacing().item_spacing.y;
        // The room of a row in an empty list: it does not pass for a line.
        let wanted = rows.head + rows.count.max(1) as f32 * pitch;
        let least = rows::least_bottom(ui, rows.head, rows.row_height).max(room.least);
        let page = self.page;
        let height = match room.share {
            ListShare::Alone => {
                let left = page.height - (ui.cursor().top() - page.top);
                let most = left.max(rows.head + ALONE_ROWS * pitch).floor();
                wanted.min(most)
            }
            ListShare::Over { most } => {
                let limits = Rangef::new(least, most.max(least));
                let start = (START_SHARE * page.height).max(rows.head + START_ROWS * pitch);
                let size = self.form.list_size(cell).unwrap_or(start.floor());
                return (limits.clamp(size), limits);
            }
            ListShare::Beside {
                height: Some(height),
            } => height.max(least).max(LEAST_SIDE),
            ListShare::Beside { height: None } => wanted.min(page.height.max(least)),
        };
        let height = height.max(room.least);
        (height, Rangef::point(height))
    }

    /// Draws at the cursor the buttons `buttons` in a column, if any, and at their right the list by
    /// `rows`, which gives the limits of its height, in the room that `share` leaves.
    fn draw_list(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        buttons: Option<ListButtons<'_>>,
        share: ListShare,
        rows: impl FnOnce(&mut Self, &mut egui::Ui, ListRoom) -> Rangef,
    ) -> Rangef {
        let Some(buttons) = buttons else {
            return rows(self, ui, ListRoom { share, least: 0.0 });
        };
        let mut place = ui.available_rect_before_wrap();
        place.max.y = f32::INFINITY;
        let mut column = child_at(ui, "buttons", place);
        self.draw_button_column(&mut column, buttons);
        let column = column.min_rect();
        place.min.x += column_room(self.form, cell);
        let mut child = child_at(ui, "rows", place);
        let least = column.height();
        let limits = rows(self, &mut child, ListRoom { share, least });
        ui.allocate_rect(column.union(child.min_rect()), Sense::hover());
        limits
    }

    /// Draws the list of `cell` by `rows`, which gives the limits of its height, with its buttons
    /// `buttons` at its left, if any; then, if it has one, the form of its row selected, placed by
    /// `layout`, and the separator between them.
    pub(super) fn draw_with_detail(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        layout: Option<&FormLayout>,
        buttons: Option<ListButtons<'_>>,
        rows: impl FnOnce(&mut Self, &mut egui::Ui, ListRoom) -> Rangef,
    ) {
        let form = self.form;
        let Some(side) = cell.form_side() else {
            self.draw_list(ui, cell, buttons, ListShare::Alone, rows);
            return;
        };
        let id = scope::id(
            ui.ctx(),
            ("list_with_form", form.id(), form.content_path(cell)),
        );
        let origin = ui.cursor().min;
        let right = origin.x + ui.available_width();
        // The height that the rest of the view leaves, if the list and the form of its row fill it.
        let whole =
            (form.fills_view(cell)).then(|| (self.page.top + self.page.height - origin.y).floor());
        let below = |left: f32, top: f32, right: f32| {
            Rect::from_min_max(pos2(left, top), pos2(right, f32::INFINITY))
        };

        // The list, the limits of its size, and the place of the form.
        let (list, limits, place) = match side {
            FormSide::Below => {
                let most = whole.map_or(self.page.height, |whole| whole - GAP - LEAST_SIDE);
                let mut child = child_at(ui, "list", below(origin.x, origin.y, right));
                let share = ListShare::Over { most };
                let limits = self.draw_list(&mut child, cell, buttons, share, rows);
                let list = child.min_rect();
                let mut place = below(origin.x, list.bottom() + GAP, right);
                if whole.is_some() {
                    place.max.y = origin.y + limits.max + GAP + LEAST_SIDE;
                }
                (list, limits, place)
            }
            FormSide::Right => {
                let width = right - origin.x;
                let least = LEAST_SIDE + column_room(form, cell);
                let limits = Rangef::new(least, (width - GAP - LEAST_SIDE).max(least));
                let start = ((width - GAP) / 2.0).floor();
                let size = form.list_size(cell).unwrap_or(start);
                let edge = origin.x + limits.clamp(size);
                let mut child = child_at(ui, "list", below(origin.x, origin.y, edge));
                let share = ListShare::Beside { height: whole };
                self.draw_list(&mut child, cell, buttons, share, rows);
                let list = child.min_rect();
                let mut place = below(edge + GAP, origin.y, right);
                if whole.is_some() {
                    place.max.y = list.bottom();
                }
                (list, limits, place)
            }
        };
        let mut drawn = list.union(self.draw_row_form(ui, id, cell, side, layout, place));
        if whole.is_some() {
            drawn.max.y = place.max.y;
        }

        // Where the list starts along its side, and the separator.
        let (start, separator) = match side {
            FormSide::Below => {
                let end = pos2(right, place.top());
                (origin.y, Rect::from_min_max(list.left_bottom(), end))
            }
            FormSide::Right => {
                let top = pos2(place.left() - GAP, origin.y);
                let end = pos2(place.left(), drawn.bottom());
                (origin.x, Rect::from_min_max(top, end))
            }
        };
        self.draw_separator(ui, id, cell, separator, side, (start, limits));
        ui.allocate_rect(drawn.union(separator), Sense::hover());
    }

    /// Draws in `place` the form of the row selected of `cell`, placed by `layout`; gives the room
    /// that it takes. If `place` has a bottom, the form fills it and scrolls alone; else it is as
    /// high as it needs. `id`: that of the list and of this form.
    fn draw_row_form(
        &mut self,
        ui: &mut egui::Ui,
        id: egui::Id,
        cell: &ContentCell,
        side: FormSide,
        layout: Option<&FormLayout>,
        place: Rect,
    ) -> Rect {
        let detail = self.form.selected_form(cell);
        let object = match &detail {
            Some(TreeDetail::Object { key, .. }) => Some(*key),
            _ => None,
        };
        let is_other = ui.data_mut(|data| {
            let seen = data.get_temp_mut_or(id, object);
            std::mem::replace(seen, object) != object
        });
        let mut child = child_at(ui, "row_form", place);
        // `None` without object, or for a tree without nodes: the list keeps its size.
        let Some(detail) = detail else {
            return child.min_rect();
        };
        let fills = place.is_finite();
        if side == FormSide::Below && !fills {
            // It takes the width that it needs: the view scrolls sideways.
            let shown = self.draw_object_detail(&mut child, cell, detail, layout, None);
            self.to_show = shown.or(self.to_show);
            return child.min_rect();
        }

        // Elsewhere, its width would change the size of the list, or its place: it scrolls
        // sideways alone.
        let mut scroll = ScrollArea::new([true, fills]).auto_shrink([false, !fills]);
        if is_other {
            // The form of another object starts from its top.
            scroll = scroll.scroll_offset(Vec2::ZERO);
        }
        let height = fills.then(|| place.height());
        let scrolled = scroll.id_salt("row_form").show(&mut child, |ui| {
            self.draw_object_detail(ui, cell, detail, layout, height)
        });
        if let Some(shown) = scrolled.inner {
            // Where it scrolls to, for the view that holds the list and the form.
            let shown = match fills {
                true => place,
                false => Rect::from_x_y_ranges(place.x_range(), shown.y_range()),
            };
            self.show(ui, shown);
        }
        child.min_rect()
    }

    /// Draws the form of the object selected in a tree or in a table, placed by `layout`, or the
    /// text that invites to select one; gives the place that it asks to bring in sight. `height`:
    /// its visible height, if it scrolls alone.
    fn draw_object_detail(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        detail: TreeDetail<'_>,
        layout: Option<&FormLayout>,
        height: Option<f32>,
    ) -> Option<Rect> {
        let (object, key, title, form) = match detail {
            TreeDetail::Invite(text) => {
                draw_invitation(ui, &text);
                return None;
            }
            TreeDetail::Object {
                object,
                key,
                title,
                form,
            } => (object, key, title, form),
        };
        let form = *form;
        let (Some(grid), Some(layout)) = (form.form(), layout) else {
            return None;
        };
        let problems = self.problems.content_object(cell, Slot::Object(object));
        let mut drawer = self.of_object(form, &problems);
        // Its first field takes the focus for a row just added.
        let id = ("row_form_focus", form.id(), self.form.content_path(cell));
        let id = scope::id(ui.ctx(), id);
        drawer.awaits_focus = (form.focus_request())
            .is_some_and(|request| rows::counter_changed(ui, id, request, true));
        // What is in this form is measured by the room that it really has.
        let top = ui.cursor().top();
        if let Some(height) = height {
            drawer.page = Page { top, height };
        } else if cell.has_row_form() && cell.form_side() == Some(FormSide::Below) {
            // The table above has its own room: the contents of this form share another page, that
            // the form scrolls to.
            drawer.page.top = top;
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
        self.intents.extend(drawer.intents);
        drawer.to_show
    }

    /// Draws in `area` the separator between the list of `cell` and the form of its row, on the
    /// side `side`. Asks for the size that the user gives to the list, which starts at `start` along
    /// this side, within `limits`; after a double click, for the one it starts with.
    ///
    /// The size follows the pointer, not its moves: beyond a limit, the separator waits for it to
    /// come back.
    fn draw_separator(
        &mut self,
        ui: &egui::Ui,
        id: egui::Id,
        cell: &ContentCell,
        area: Rect,
        side: FormSide,
        (start, limits): (f32, Rangef),
    ) {
        // The coordinate of a point along this side: `x` is 0, `y` is 1.
        let (cursor, axis) = match side {
            FormSide::Below => (CursorIcon::ResizeVertical, 1),
            FormSide::Right => (CursorIcon::ResizeHorizontal, 0),
        };
        // Without the focus of the keyboard: Tab goes from the list to the form.
        let response = (ui.interact(area, id, drag::GRAB)).on_hover_and_drag_cursor(cursor);
        let name = cell.label().unwrap_or_default();
        response.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, name));

        let widgets = &ui.visuals().widgets;
        let held = response.dragged() || response.is_pointer_button_down_on();
        let stroke = match (held, response.hovered()) {
            (true, _) => widgets.active.fg_stroke,
            (false, true) => widgets.hovered.fg_stroke,
            (false, false) => widgets.noninteractive.fg_stroke,
        };
        // A mark at rest, for a line would pass for the edge of the list.
        let mark = match held || response.hovered() {
            true => area,
            false => Rect::from_center_size(area.center(), area.size().min(vec2(GRIP, GRIP))),
        };
        let ends = match side {
            FormSide::Below => [mark.left_center(), mark.right_center()],
            FormSide::Right => [mark.center_top(), mark.center_bottom()],
        };
        ui.painter().line_segment(ends, stroke);

        if response.double_clicked() {
            self.intents.extend(self.form.resize_intent(cell, None));
            return;
        }
        let edge = area.min[axis];
        if response.drag_started()
            && let Some(pressed) = ui.input(|i| i.pointer.press_origin())
        {
            // Where the pointer took the separator.
            ui.data_mut(|data| data.insert_temp(id, pressed[axis] - edge));
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let taken: f32 = ui.data(|data| data.get_temp(id)).unwrap_or_default();
            let size = limits.clamp(pointer[axis] - taken - start);
            // Below, the rounding of a place.
            if (size - (edge - start)).abs() >= 0.5 {
                self.intents
                    .extend(self.form.resize_intent(cell, Some(size)));
            }
        }
    }
}
