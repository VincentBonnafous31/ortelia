//! The drawing of a content in a table (widget `ContentTable`): its label with its buttons and
//! its filter on a line, then its headers and a row per object, drawn as the table of the window
//! is (module `crate::table`).
//!
//! Drawing only: the columns, the order of the rows, the row selected and the state of the
//! buttons come from the presentation. The table takes the whole width of the form and, when
//! its rows need more, the height that remains in the visible part of the form: it then scrolls
//! alone, under its headers. With the form of its row selected (widget `ContentWithForm`), its
//! height is that of module `super::split`, and its cells are texts (module `texts`). Otherwise, a
//! cell always holds its widget, without frame at rest: a click in a text starts the typing where
//! the click is.
//! A table whose rows begin with the icon of their object has a column more for them, before the
//! others: of a fixed width, without header.

use egui::{
    Align, Button, Color32, Layout, Rangef, Rect, Role, ScrollArea, Sense, TextStyle, TextWrapMode,
    UiBuilder, WidgetInfo, accesskit,
};
use egui_extras::{Column, TableBody, TableBuilder};
use ortelia_presentation::{
    AddButton, CellStyle, ContentCell, ContentId, FieldKind, FieldValue, FormCell, FormLayout,
    FormRef, Intent, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, RowLine, RowStyles, TableButtons,
    TableColumn,
};

use super::content::row_field_width;
use super::split::{ListRoom, ListRows};
use super::{CellFocus, Drawer, buttons_extra, frame_problems, min_width, mouse_acts, text_width};
use crate::cell_style;
use crate::menu::{self, Place};
use crate::rows::{
    self, Arrows, HEADER_HEIGHT, HEADER_MARGIN, ICON_COLUMN, WIDTH_TOLERANCE, counter_changed,
};
use crate::scope;
use crate::table::ROW_HEIGHT;

mod texts;

/// The width a table asks at least of its form: below it, the form scrolls sideways.
pub(super) const TABLE_MIN: f32 = 240.0;
/// The room around the widget of a cell, for the frame of its problems.
const CELL_MARGIN: f32 = 2.0;
/// The width that a column takes at most by itself; the user may widen it.
const WIDE: f32 = 320.0;
/// The rows measured to give their widths to the columns.
const MEASURED_ROWS: usize = 500;
/// The room of the arrow of the sort in a header.
const INDICATOR_ROOM: f32 = 16.0;
/// Beyond this number of classes, a menu adds the objects instead of a button per class.
const MAX_ADD_BUTTONS: usize = 3;

/// The widths of the columns, kept in the memory of egui: measured once for the object shown.
#[derive(Debug, Clone)]
struct ColumnWidths {
    /// The form, the object shown, the columns and the scale they were measured for.
    measured_for: egui::Id,
    /// The width of the widest value of each column, or the one the user gave it.
    natural: Vec<f32>,
    least: Vec<f32>,
    /// The widths drawn, for this width available.
    fitted: Vec<f32>,
    available: f32,
}

/// The height of the rows, computed again when the texts, the rows shown or the widths of the
/// columns change: only for a text area.
#[derive(Debug, Clone)]
struct RowHeight {
    version: u64,
    widths: Vec<f32>,
    height: f32,
}

/// A table to draw: what the presentation gives of it.
#[derive(Clone, Copy)]
struct Table<'a> {
    id: egui::Id,
    form: FormRef<'a>,
    cell: &'a ContentCell,
    columns: &'a [TableColumn],
    rows: &'a [&'a RowLine],
}

/// The state of the rows of a table while they are drawn.
struct RowsState {
    /// The place of the row selected.
    selected: Option<usize>,
    /// The height of a row and of the space under it.
    pitch: f32,
    /// The row just added, whose first widget takes the focus once drawn.
    awaited: Option<ContentId>,
    /// The cell that the keyboard reached in this frame.
    focused: Option<Rect>,
}

impl Drawer<'_> {
    /// Draws the content of `cell` in a table, with the form of its row selected if it has one,
    /// placed by `layout`.
    pub(super) fn draw_table(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        layout: Option<&FormLayout>,
    ) {
        self.draw_table_bar(ui, cell);
        self.draw_with_detail(ui, cell, layout, |drawer, ui, room| {
            drawer.draw_table_rows(ui, cell, room)
        });
    }

    /// Draws the rows of the table of `cell` in `room`; gives the limits of its height, the headers
    /// included.
    fn draw_table_rows(&mut self, ui: &mut egui::Ui, cell: &ContentCell, room: ListRoom) -> Rangef {
        let form = self.form;
        let columns = form.content_columns(cell).unwrap_or_default();
        let id = scope::id(
            ui.ctx(),
            ("content_table", form.id(), form.content_path(cell)),
        );
        let rows = form.table_rows(cell);
        let table = Table {
            id,
            form,
            cell,
            columns,
            rows: &rows,
        };

        let spacing = ui.spacing().item_spacing;
        let mut row_styles = form.row_styles(cell);
        let (widths, refitted) = table.column_widths(ui, &mut row_styles);
        let row_height = table.row_height(ui, &widths, &mut row_styles);
        let pitch = row_height + spacing.y;
        let has_header = cell.has_header();
        let head = rows::header_room(ui, has_header);
        let count = rows.len();
        let list = ListRows {
            head,
            row_height,
            count,
        };
        let (height, limits) = self.list_height(ui, cell, room, &list);
        let drawn = widths.iter().map(|width| width + spacing.x).sum::<f32>();
        let width = (table.icon_room(ui) + drawn).min(ui.available_width());
        let size = egui::vec2(width, height);
        let (response, mut child) = rows_area(ui, id, size, Role::Table, cell);
        let area = response.rect;
        // The cells of texts are not widgets: the table has the focus for them, and the arrows.
        let mut texts = form.row_texts(cell);
        let is_text = texts.is_some();
        let focus_id = rows::focus_id(id);
        if is_text {
            let arrows = rows::read_arrows(&child, focus_id, Arrows::Vertical);
            if arrows.up || arrows.down {
                self.intents.extend(form.arrow_intent(cell, !arrows.up));
            }
        }

        // The row to show: once, in the table, then the table in the form.
        let revealed = (form.revealed_row(cell))
            .filter(|reveal| counter_changed(ui, id, reveal.count, true))
            .and_then(|reveal| Some((reveal.row?, reveal.added)));
        // A row just added takes the focus once drawn: the table may have to scroll before.
        let awaited_id = id.with("awaited_row");
        let awaited: Option<ContentId> = match revealed {
            Some((row, true)) => Some(rows[row].key),
            // Given up if the row went away before.
            _ => (ui.data(|d| d.get_temp(awaited_id)).flatten())
                .filter(|&key| rows.iter().any(|row| row.key == key)),
        };

        let mut state = RowsState {
            selected: form.selected_row(cell),
            pitch,
            awaited,
            focused: None,
        };
        // Those of the clicks on the headers: the drawing of the rows borrows `self`.
        let mut header_intents = Vec::new();
        let mut clicked = false;
        ScrollArea::horizontal()
            .auto_shrink(false)
            .show(&mut child, |ui| {
                let mut builder = TableBuilder::new(ui)
                    .striped(true)
                    .resizable(cell.is_resizable())
                    // The clicks, without the focus of the keyboard: Tab goes from widget to
                    // widget, not to the cells.
                    .sense(Sense::CLICK)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .auto_shrink([false, true])
                    .min_scrolled_height(0.0)
                    .max_scroll_height(size.y - head);
                if let Some((row, _)) = revealed {
                    builder = builder.scroll_to_row(row, None);
                }
                let icons = cell.has_row_icons();
                if icons {
                    builder = builder.column(rows::icon_column());
                }
                for &width in &widths {
                    let column = Column::initial(width)
                        .range(MIN_COLUMN_WIDTH as f32..=MAX_COLUMN_WIDTH as f32)
                        .clip(true);
                    builder = builder.column(column);
                }
                if refitted {
                    builder.reset();
                }
                let draw_body = |mut body: TableBody<'_>| {
                    let resized = body.widths()[usize::from(icons)..].to_vec();
                    let ui = body.ui_mut();
                    if !has_header {
                        table.name_columns(ui, area.min);
                    }
                    keep_resized(ui.ctx(), id, &widths, &resized);
                    let (painter, visuals) = (ui.painter().clone(), ui.visuals().clone());
                    let mut row_icons = form.row_icons(cell);
                    body.rows(row_height, rows.len(), |mut row| {
                        let line = rows[row.index()];
                        // Before the cells: the highlighting applies to those added after it.
                        row.set_selected(state.selected == Some(row.index()));
                        let mut chosen = false;
                        let row_style = row_styles.row(line);
                        if icons {
                            row.col(|ui| {
                                cell_style::paint_background(ui, &painter, &row_style.style());
                                chosen |= !is_text && pressed_in(ui);
                                let object_icon = row_icons.as_mut().and_then(|i| i.icon(line));
                                if let Some(object_icon) = object_icon {
                                    let drawn = rows::draw_row_icon(ui, &object_icon);
                                    // Several classes: the icon tells which one.
                                    if let Some(class) = form.row_class(cell, line.class) {
                                        drawn.on_hover_text(class);
                                    }
                                }
                            });
                        }
                        for (place, column) in columns.iter().enumerate() {
                            let style = row_styles.cell(line, column, row_style);
                            let text = (texts.as_mut())
                                .map(|texts| self.text_cell(table, texts, line, column));
                            let (_, response) = row.col(|ui| {
                                cell_style::begin(ui, &painter, &style);
                                match &text {
                                    Some(text) => text.draw(ui, column, &style),
                                    None => {
                                        let state = &mut state;
                                        chosen |= self
                                            .draw_table_cell(ui, table, state, line, place, style);
                                    }
                                }
                            });
                            if let Some(text) = text {
                                text.show_notes(&painter, &visuals, response);
                            }
                        }
                        if state.awaited == Some(line.key) {
                            state.awaited = None;
                        }
                        // Without cell, the row has no response: egui_extras would panic.
                        let has_cells = icons || !columns.is_empty();
                        if is_text && has_cells && row.response().clicked() {
                            chosen = true;
                            clicked = true;
                        }
                        if chosen && state.selected != Some(row.index()) {
                            self.intents.push(form.select_intent(cell, line));
                        }
                        // The problems of the object itself, and those that no cell shows.
                        let problems = self.problems.table_row(cell, line);
                        if problems.is_some() && has_cells {
                            frame_problems(&painter, &visuals, row.response(), problems);
                        }
                    });
                };
                if has_header {
                    let headers = builder.header(HEADER_HEIGHT, |mut header| {
                        if icons {
                            header.col(|_| {});
                        }
                        for index in 0..columns.len() {
                            header.col(|ui| header_intents.extend(table.draw_header(ui, index)));
                        }
                    });
                    headers.body(draw_body);
                } else {
                    builder.body(draw_body);
                }
            });
        self.intents.extend(header_intents);
        ui.data_mut(|d| d.insert_temp(awaited_id, state.awaited));
        if is_text {
            rows::register_focus(&mut child, focus_id, clicked);
        }

        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        if has_header {
            let below = area.top() + HEADER_HEIGHT + 0.5 * spacing.y;
            ui.painter().hline(area.x_range(), below, line);
        }
        ui.painter()
            .rect_stroke(area, 2.0, line, egui::StrokeKind::Outside);
        if let Some(focused) = state.focused {
            self.show(ui, focused.intersect(area));
        } else if revealed.is_some() {
            self.show(ui, area);
        }
        limits
    }

    /// Draws the line above a table: its label, its buttons, the entries of its toolbar, then its
    /// filter and the counter of its rows if it has them.
    fn draw_table_bar(&mut self, ui: &mut egui::Ui, cell: &ContentCell) {
        let form = self.form;
        ui.horizontal_wrapped(|ui| {
            if let Some(label) = cell.label() {
                ui.add(egui::Label::new(label).extend());
            }
            if let Some(buttons) = form.table_buttons(cell) {
                self.draw_table_buttons(ui, buttons);
            }
            menu::draw_entries(
                ui,
                &form.table_toolbar(cell),
                Place::Toolbar,
                &mut self.intents,
            );
            let (filter, counter) = (form.content_filter(cell), form.content_counter(cell));
            let bar = rows::draw_filter_bar(ui, filter, counter, None, self.texts);
            if let Some(text) = bar.filter {
                self.intents.push(form.filter_intent(cell, text));
            }
        });
    }

    fn draw_table_buttons(&mut self, ui: &mut egui::Ui, buttons: TableButtons<'_>) {
        let texts = self.texts;
        self.draw_add_buttons(ui, buttons.add, MAX_ADD_BUTTONS);
        self.draw_table_button(ui, &texts.button_delete, buttons.remove);
        if let Some([up, down]) = buttons.moves {
            self.draw_table_button(ui, &texts.content_move_up, up);
            self.draw_table_button(ui, &texts.content_move_down, down);
        }
    }

    /// Draws the buttons that add an object: one per class up to `most` of them, else a menu.
    pub(super) fn draw_add_buttons(
        &mut self,
        ui: &mut egui::Ui,
        buttons: Vec<AddButton<'_>>,
        most: usize,
    ) {
        let texts = self.texts;
        let add = |class: Option<&str>| format!("+ {}", class.unwrap_or(&texts.content_add));
        if buttons.len() > most {
            let enabled = buttons.iter().any(|button| button.intent.is_some());
            ui.add_enabled_ui(enabled, |ui| {
                ui.menu_button(add(None), |ui| {
                    for button in buttons {
                        if ui.button(button.class.unwrap_or_default()).clicked() {
                            self.intents.extend(button.intent);
                            ui.close();
                        }
                    }
                });
            });
        } else {
            for button in buttons {
                self.draw_table_button(ui, &add(button.class), button.intent);
            }
        }
    }

    /// Draws a button, disabled without intent.
    pub(super) fn draw_table_button(
        &mut self,
        ui: &mut egui::Ui,
        text: &str,
        intent: Option<Intent>,
    ) -> egui::Response {
        let response = ui.add_enabled(intent.is_some(), Button::new(text));
        if response.clicked() {
            self.intents.extend(intent);
        }
        response
    }

    /// Draws the cell of `row` in the column at `place`, with `style`. Gives `true` if the user chose its row:
    /// by a press in the cell, or by giving the focus to its widget.
    fn draw_table_cell(
        &mut self,
        ui: &mut egui::Ui,
        table: Table<'_>,
        state: &mut RowsState,
        row: &RowLine,
        place: usize,
        style: CellStyle,
    ) -> bool {
        let rect = ui.max_rect();
        let pressed = pressed_in(ui);
        let mouse = mouse_acts(ui.ctx());
        let column = &table.columns[place];
        // Empty if the class of the row has not this field, or if it is hidden.
        let Some(shown) = self.form.table_cell(table.cell, row, column) else {
            return pressed;
        };
        if ui.is_sizing_pass() {
            let width = row_field_width(ui, shown.form, shown.cell) + 2.0 * CELL_MARGIN;
            ui.allocate_space(egui::vec2(width, 0.0));
            return false;
        }
        // Its identifiers follow its object ([`RowLine::key`]) and its column, not its place:
        // egui keeps the cursor and what Ctrl+Z gives back under them, and a filter or a sort
        // puts another object at the same place.
        let builder = UiBuilder::new()
            .scope_id(table.id.with((row.key, place, column.key())))
            .max_rect(rect.shrink(CELL_MARGIN))
            .layout(Layout::top_down(Align::Min));
        let mut child = ui.new_child(builder);
        // A list or a button has no background at rest.
        child.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;

        let problems = self.problems.table_cell(table.cell, &shown);
        let mut drawer = self.of_object(shown.form, &problems);
        drawer.style = style;
        drawer.cell = Some(CellFocus {
            wanted: state.awaited == Some(row.key),
            gained: false,
        });
        // Named by the header of its column, for the accessibility.
        let label = [Some(table.header_id(place))];
        match shown.cell {
            // The name of the row, not a field.
            FormCell::Link(link) if shown.fixed => {
                drawer.draw_link_name(&mut child, link);
            }
            cell => {
                drawer.draw_cell(&mut child, cell, &label);
            }
        }
        let focus = drawer.cell.unwrap_or_default();
        self.intents.append(&mut drawer.intents);
        if state.awaited == Some(row.key) && !focus.wanted {
            state.awaited = None;
        }
        // Reached by the keyboard: shown with its neighbours, so that the next ones are drawn,
        // where Tab can go.
        if focus.gained && !mouse {
            ui.scroll_to_rect(rect.expand2(egui::vec2(0.0, state.pitch)), None);
            state.focused = Some(rect);
        }
        pressed || focus.gained
    }
}

/// Reserves `size` for the rows of `cell`, which scroll alone, in a node of role `role` named by the
/// label of the content.
pub(super) fn rows_area(
    ui: &mut egui::Ui,
    id: egui::Id,
    size: egui::Vec2,
    role: Role,
    cell: &ContentCell,
) -> (egui::Response, egui::Ui) {
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let builder = UiBuilder::new()
        .scope_id(id)
        .max_rect(area)
        .layout(Layout::top_down(Align::Min))
        .accessibility_role(role);
    let mut child = ui.new_child(builder);
    child.shrink_clip_rect(area);
    // Its node has neither name nor place by itself.
    ui.ctx().accesskit_node_builder(child.unique_id(), |node| {
        node.set_bounds(accesskit::Rect {
            x0: area.min.x.into(),
            y0: area.min.y.into(),
            x1: area.max.x.into(),
            y1: area.max.y.into(),
        });
        node.set_label(cell.label().unwrap_or_default());
    });
    (response, child)
}

/// Draws the text that invites to select a row, where its detail goes.
pub(super) fn draw_invitation(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).weak()).wrap());
}

/// `true` if the user presses the button of the mouse in the cell of `ui`: the row is chosen.
fn pressed_in(ui: &egui::Ui) -> bool {
    ui.input(|i| i.pointer.primary_pressed()) && ui.rect_contains_pointer(ui.max_rect())
}

impl Table<'_> {
    /// The room that the column of the icons takes, with the space after it; 0 without it.
    fn icon_room(self, ui: &egui::Ui) -> f32 {
        if self.cell.has_row_icons() {
            ICON_COLUMN + ui.spacing().item_spacing.x
        } else {
            0.0
        }
    }

    /// The room on each side of a header: its label is above the texts of its cells.
    fn header_margin(self, ui: &egui::Ui) -> f32 {
        match self.cell.is_text_table() {
            true => HEADER_MARGIN,
            false => CELL_MARGIN + ui.spacing().button_padding.x,
        }
    }

    /// The width that the header of `column` needs.
    fn header_width(self, ui: &egui::Ui, column: &TableColumn) -> f32 {
        match self.cell.has_header() {
            true => {
                let margins = 2.0 * self.header_margin(ui);
                text_width(ui, column.label.as_str()) + margins + INDICATOR_ROOM
            }
            false => 0.0,
        }
    }

    fn header_id(self, column: usize) -> egui::Id {
        self.id.with(("header", column))
    }

    /// Draws the header of the column at `index`: the intent of a click, which sorts if the
    /// content has no order.
    fn draw_header(self, ui: &mut egui::Ui, index: usize) -> Option<Intent> {
        let column = &self.columns[index];
        let label = column.label.as_str();
        let margin = self.header_margin(ui);
        if ui.is_sizing_pass() {
            let width = self.header_width(ui, column);
            ui.allocate_space(egui::vec2(width, HEADER_HEIGHT));
            return None;
        }
        let sort = self.form.sort_intent(self.cell, index);
        let indicator = self.form.sort_indicator(self.cell, column);
        let rect = ui.available_rect_before_wrap();
        let sense = if sort.is_some() {
            Sense::click()
        } else {
            Sense::hover()
        };
        // The cells name it by this identifier.
        let response = ui.interact(rect, self.header_id(index), sense);
        rows::draw_header(ui, &response, margin, margin, label, indicator.as_deref());
        sort.filter(|_| response.clicked())
    }

    /// Gives their names to the columns of a table without headers, for the accessibility: nothing
    /// is drawn, and the cells still name their column by its identifier.
    fn name_columns(self, ui: &egui::Ui, top: egui::Pos2) {
        for (index, column) in self.columns.iter().enumerate() {
            let nowhere = Rect::from_min_size(top, egui::Vec2::ZERO);
            let response = ui.interact(nowhere, self.header_id(index), Sense::hover());
            response.widget_info(|| {
                WidgetInfo::labeled(Role::ColumnHeader, ui.is_enabled(), &column.label)
            });
        }
    }

    /// The widths of the columns, for the width available in `ui`; `true` if they are not those of
    /// the previous frame, which egui keeps.
    fn column_widths(self, ui: &mut egui::Ui, styles: &mut RowStyles<'_>) -> (Vec<f32>, bool) {
        let Table {
            id, form, columns, ..
        } = self;
        let spacing = ui.spacing();
        let gaps = columns.len() as f32 * spacing.item_spacing.x + self.icon_room(ui);
        let available = ui.available_width() - gaps - spacing.scroll.allocated_width();
        let labels: Vec<&str> = columns.iter().map(|column| column.label.as_str()).collect();
        let scale = ui.ctx().pixels_per_point().to_bits();
        // What the presentation declares (widths, styles, header) changes without the object, in
        // the design mode, which builds the form again.
        let measured_for = id.with((form.build(), form.object(), labels, scale));

        let key = id.with("widths");
        let kept = ui
            .data(|d| d.get_temp::<ColumnWidths>(key))
            .filter(|kept| kept.measured_for == measured_for);
        if let Some(kept) = &kept
            && (kept.available - available).abs() < WIDTH_TOLERANCE
        {
            return (kept.fitted.clone(), false);
        }
        let (natural, least) = match kept {
            Some(kept) => (kept.natural, kept.least),
            None if self.cell.is_text_table() => self.measured_texts(ui, styles),
            None => self.measured(ui, styles),
        };
        let fitted = fit(&natural, &least, available);
        let widths = ColumnWidths {
            measured_for,
            natural,
            least,
            fitted: fitted.clone(),
            available,
        };
        ui.data_mut(|d| d.insert_temp(key, widths));
        (fitted, true)
    }

    /// The natural width and the least width of each column, each text in the font of its style.
    fn measured(self, ui: &mut egui::Ui, styles: &mut RowStyles<'_>) -> (Vec<f32>, Vec<f32>) {
        let Table {
            form,
            cell,
            columns,
            rows,
            ..
        } = self;
        let rows: Vec<_> = (rows.iter().take(MEASURED_ROWS))
            .map(|&row| (row, styles.row(row)))
            .collect();
        (columns.iter())
            .map(|column| {
                let mut least = (form.column_widgets(column).into_iter())
                    .map(|widget| min_width(ui, widget))
                    .fold(0.0, f32::max);
                let header = self.header_width(ui, column);
                let mut widest = 0.0_f32;
                for &(row, row_style) in &rows {
                    let Some(shown) = form.table_cell(cell, row, column) else {
                        continue;
                    };
                    let style = styles.cell(row, column, row_style);
                    let (min, width) = cell_style::measured(ui, &style, |ui| {
                        let width = row_field_width(ui, shown.form, shown.cell);
                        (min_width(ui, shown.cell), width)
                    });
                    least = least.max(min);
                    widest = widest.max(width);
                }
                let least = least + 2.0 * CELL_MARGIN;
                let widest = header.max(widest + 2.0 * CELL_MARGIN);
                (column.width.unwrap_or(widest.min(WIDE)).max(least), least)
            })
            .unzip()
    }

    /// The height of the rows, the same for all: that of a line, or of the longest text of a column
    /// of text areas edited in place, wrapped in its width, in the font of its style.
    fn row_height(self, ui: &mut egui::Ui, widths: &[f32], styles: &mut RowStyles<'_>) -> f32 {
        let Table {
            id,
            form,
            cell,
            columns,
            rows,
        } = self;
        if cell.is_text_table() {
            return ROW_HEIGHT;
        }
        let line = ui.spacing().interact_size.y + 2.0 * CELL_MARGIN;
        let areas: Vec<(&TableColumn, f32)> = (columns.iter().zip(widths.iter().copied()))
            .filter(|(column, _)| {
                (form.column_widgets(column).iter()).any(|widget| match widget {
                    FormCell::Widget(field) => matches!(field.kind(), FieldKind::TextArea { .. }),
                    _ => false,
                })
            })
            .collect();
        if areas.is_empty() {
            return line;
        }
        let key = id.with("row_height");
        let version = form.content_version();
        if let Some(kept) = ui.data(|d| d.get_temp::<RowHeight>(key))
            && kept.version == version
            && kept.widths == widths
        {
            return kept.height;
        }
        let text_line = ui.text_style_height(&TextStyle::Body);
        let margins = 2.0 * (ui.spacing().button_padding + egui::Vec2::splat(CELL_MARGIN));
        let mut height = line;
        for row in rows {
            let row_style = styles.row(row);
            for &(column, width) in &areas {
                let Some(shown) = form.table_cell(cell, row, column) else {
                    continue;
                };
                let FormCell::Widget(field) = shown.cell else {
                    continue;
                };
                let (FieldKind::TextArea { rows: least }, FieldValue::Text(text)) =
                    (field.kind(), shown.form.value(field))
                else {
                    continue;
                };
                let room = width - margins.x - buttons_extra(ui, shown.cell);
                let style = styles.cell(row, column, row_style);
                let text = cell_style::measured(ui, &style, |ui| {
                    egui::WidgetText::from(text)
                        .into_galley(ui, Some(TextWrapMode::Wrap), room, TextStyle::Body)
                        .size()
                });
                height = height.max(text.y.max(least as f32 * text_line) + margins.y);
            }
        }
        let kept = RowHeight {
            version,
            widths: widths.to_vec(),
            height,
        };
        ui.data_mut(|d| d.insert_temp(key, kept));
        height
    }
}

/// The widths of columns of natural widths `natural` in the width `available`: narrowed towards
/// `least` if they do not fit, all in the same proportion, widened up to [`WIDE`] if they leave
/// room.
fn fit(natural: &[f32], least: &[f32], available: f32) -> Vec<f32> {
    let total: f32 = natural.iter().sum();
    let limits: Vec<f32> = if total > available {
        natural.iter().zip(least).map(|(n, l)| l.min(*n)).collect()
    } else {
        natural.iter().map(|width| width.max(WIDE)).collect()
    };
    let range = limits.iter().sum::<f32>() - total;
    if range.abs() < WIDTH_TOLERANCE {
        return natural.to_vec();
    }
    let part = ((available - total) / range).clamp(0.0, 1.0);
    (natural.iter().zip(&limits))
        .map(|(width, limit)| width + (limit - width) * part)
        .collect()
}

/// Keeps the widths that the user gave to the columns, which egui applied: they are now the
/// natural ones.
fn keep_resized(ctx: &egui::Context, id: egui::Id, drawn: &[f32], widths: &[f32]) {
    let resized = |(a, b): (&f32, &f32)| (a - b).abs() > WIDTH_TOLERANCE;
    if !drawn.iter().zip(widths).any(resized) {
        return;
    }
    ctx.data_mut(|d| {
        if let Some(mut kept) = d.get_temp::<ColumnWidths>(id.with("widths")) {
            for (natural, change) in kept.natural.iter_mut().zip(drawn.iter().zip(widths)) {
                if resized(change) {
                    *natural = *change.1;
                }
            }
            kept.fitted = widths.to_vec();
            d.insert_temp(id.with("widths"), kept);
        }
    });
}

#[cfg(test)]
mod tests;
