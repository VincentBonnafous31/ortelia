//! The drawing of a table view: its band (buttons, prepared filters, filter, counter), the headers
//! (sort, drag and drop, filter of the column), the cells. A table that declares nothing for its
//! band has none. The cells are drawn here for the tables of texts of the forms too
//! (`crate::form`).
//!
//! Drawing only: the texts, the order and the widths come from the presentation, and every
//! interaction becomes an intent of the table, returned to the caller, which addresses it to
//! the view of the table.

use crate::actions::ViewActions;
use crate::cell_style;
use crate::color_field;
use crate::column_filter::{self, FUNNEL_ROOM};
use crate::form;
use crate::icon::{self, ICON_SIZE};
use crate::rows::{self, Arrows, HEADER_HEIGHT, HEADER_MARGIN, RowsDrawn, WIDTH_TOLERANCE};
use crate::scope;
use std::sync::Arc;

use egui::text::TextWrapping;
use egui::{
    ComboBox, FontSelection, Galley, Id, Label, Layout, Response, Role, Sense, UiBuilder, Vec2,
    WidgetInfo, WidgetText, vec2,
};
use egui_extras::{Column, TableBody, TableBuilder};
use ortelia_presentation::{
    Align, CELL_ICON_ROOM, Cell, CellLayout, CellStyle, CellView, FilterIntent, MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH, TableIntent, TableRef, UiTexts,
};

/// The width of the list of the prepared filters.
const PREPARED_WIDTH: f32 = 160.0;

/// The payload of the drag of a header: its table, by its egui identifier, and the position of
/// its column. The payload is shared by the whole window: a header dropped on a header of
/// another table moves nothing.
#[derive(Debug, Clone, Copy)]
struct ColumnDrag {
    table: Id,
    column: usize,
}

/// The identifier of the zone of focus of the table of the view `view`: its shortcuts are read
/// while it has the focus.
pub(crate) fn focus_id(ctx: &egui::Context, view: &str) -> Id {
    rows::focus_id(scope::id(ctx, ("table", view)))
}

/// Draws a table view: its band, then the table. The actions chosen are gathered in `actions`.
pub(crate) fn draw_table_view(
    ui: &mut egui::Ui,
    table: TableRef<'_>,
    texts: &UiTexts,
    actions: &mut ViewActions<'_>,
) -> RowsDrawn<TableIntent> {
    let mut intents = draw_band(ui, table, texts, actions);
    let rows_top = ui.cursor().top() + rows::header_room(ui, table.has_header());
    let least_bottom = rows::least_bottom(ui, rows_top, rows::row_height(table.row_height()));
    // Columns wider than the window scroll sideways; the table scrolls its rows itself.
    // The whole view, not shrunk to the rows: the scroll bar stays at the bottom of the view.
    egui::ScrollArea::horizontal()
        .auto_shrink(false)
        .show(ui, |ui| {
            intents.extend(draw_table(ui, table, texts, actions))
        });
    RowsDrawn {
        intents,
        least_bottom,
    }
}

/// The buttons of the toolbar, the list of the prepared filters, the field of the filter, its clear
/// button, and on the right the counter of the rows and the button "Follow selection". Nothing for
/// a table that has none of them.
fn draw_band(
    ui: &mut egui::Ui,
    table: TableRef<'_>,
    texts: &UiTexts,
    actions: &mut ViewActions<'_>,
) -> Vec<TableIntent> {
    let mut intents = Vec::new();
    let (filter, counter, follow) = (table.filter(), table.counter(), table.follow());
    let has_toolbar = !actions.toolbar.is_empty();
    let has_prepared = !table.prepared_filters().is_empty();
    let has_bar = filter.is_some() || counter.is_some() || follow.is_some();
    if !has_toolbar && !has_prepared && !has_bar {
        return intents;
    }
    // Wrapped: in a narrow view, a button of the toolbar that does not fit goes to the next line
    // rather than being cut, and so do the filter and the counter after too wide a toolbar.
    ui.horizontal_wrapped(|ui| {
        actions.draw_toolbar(ui);
        if has_toolbar && (has_prepared || filter.is_some()) {
            ui.separator();
        }
        if has_prepared {
            intents.extend(draw_prepared_filters(ui, table, texts));
        }
        let bar = rows::draw_filter_bar(ui, filter, counter, follow, texts);
        intents.extend(bar.filter.map(TableIntent::SetFilter));
        intents.extend(bar.follow_clicked.then_some(TableIntent::ToggleFollow));
    });
    ui.add_space(4.0);
    intents
}

/// The list of the prepared filters, on the one chosen: "All rows" first, then each of them. A
/// label too long for the list is cut, and shown whole under the pointer.
fn draw_prepared_filters(
    ui: &mut egui::Ui,
    table: TableRef<'_>,
    texts: &UiTexts,
) -> Option<TableIntent> {
    let filters = table.prepared_filters();
    let chosen = table.chosen_filter();
    let label = chosen.map_or(texts.all_rows.as_str(), |place| filters[place].text());
    let mut choice = chosen;
    let width = rows::band_room(ui, PREPARED_WIDTH).min(PREPARED_WIDTH);
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    // In a `Ui` of its own: the list cuts its label at the room it has, its width being the least.
    let list = ui.allocate_ui(size, |ui| {
        ComboBox::from_id_salt("prepared_filters")
            .width(width)
            .truncate()
            .selected_text(label)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut choice, None, &texts.all_rows);
                for (place, filter) in filters.iter().enumerate() {
                    ui.selectable_value(&mut choice, Some(place), filter.text());
                }
            })
    });
    (list.inner.response)
        .on_hover_text(label)
        .accessible_name(&texts.prepared_filter);
    (choice != chosen).then_some(TableIntent::ChooseFilter(choice))
}

/// Draws the table: only the visible rows are asked of the presentation.
fn draw_table(
    ui: &mut egui::Ui,
    table: TableRef<'_>,
    texts: &UiTexts,
    actions: &mut ViewActions<'_>,
) -> Vec<TableIntent> {
    // The resizes of a frame use the positions of the columns before a move of the same frame:
    // they are dispatched first, the intents of the headers (sort, move) after them.
    let mut intents = Vec::new();
    let mut header_intents = Vec::new();
    let columns = table.columns();
    let id = scope::id(ui.ctx(), ("table", table.id()));

    // egui keeps the widths by position: after a move of columns, its widths are forgotten and
    // it starts again from the widths of the presentation, which followed their columns.
    let layout_key = id.with("layout");
    let layout_changed = ui
        .data(|d| d.get_temp::<(u64, u64)>(layout_key))
        .is_some_and(|seen| seen != table.layout());
    ui.data_mut(|d| d.insert_temp(layout_key, table.layout()));

    // The current row moved by an arrow: scrolled to, once, like the layout above.
    let scroll_to = rows::scroll_target(ui, id, table.cursor_moves(), || table.cursor_row());

    // The keyboard: the table has the focus after a click on one of its rows, and keeps the
    // arrows up and down.
    let focus_id = rows::focus_id(id);
    let mut row_intents = Vec::new();
    let arrows = rows::read_arrows(ui, focus_id, Arrows::Vertical);
    if arrows.down {
        row_intents.push(TableIntent::SelectNext);
    }
    if arrows.up {
        row_intents.push(TableIntent::SelectPrevious);
    }
    // Read before the table borrows `ui`: Ctrl (Cmd on a Mac) and Shift of a click on a row.
    let modifiers = ui.input(|i| i.modifiers);
    let mut clicked = false;
    // The headers together: a right click on any of them opens the menu of the columns.
    let mut headers = Vec::new();
    let open_filter = table.open_filter();
    let mut open_funnel = None;

    let mut builder = TableBuilder::new(ui)
        .id_salt(id)
        .striped(table.is_striped())
        .resizable(table.is_resizable())
        // The cells sense the clicks: the response of a row is the union of its cells.
        .sense(Sense::click())
        // The height of the view, however low: by default, the rows would go below it.
        .min_scrolled_height(0.0)
        .cell_layout(Layout::left_to_right(egui::Align::Center));
    if let Some(row) = scroll_to {
        // `None`: just enough to show the row.
        builder = builder.scroll_to_row(row, None);
    }
    let icons = table.has_row_icons();
    if icons {
        builder = builder.column(rows::icon_column());
    }
    for column in &columns {
        builder = builder.column(
            Column::initial(column.width())
                // The bounds of the presentation: egui never clamps a width it does not know.
                .range(MIN_COLUMN_WIDTH as f32..=MAX_COLUMN_WIDTH as f32)
                .clip(true),
        );
    }
    if layout_changed {
        builder.reset();
    }

    let draw_body = |mut body: TableBody<'_>| {
        // The widths after a resize by the user, compared to those of the presentation.
        let widths = &body.widths()[usize::from(icons)..];
        for (column, (&width, def)) in widths.iter().zip(&columns).enumerate() {
            if (width - def.width()).abs() > WIDTH_TOLERANCE {
                intents.push(TableIntent::ResizeColumn { column, width });
            }
        }
        let painter = body.ui_mut().painter().clone();
        let row_height = rows::row_height(table.row_height());
        body.rows(row_height, table.row_count(), |mut row| {
            let index = row.index();
            // Before the cells: the highlighting applies to the cells added after it.
            row.set_selected(table.is_selected(index));
            let row_style = table.row_style(index);
            if icons {
                row.col(|ui| {
                    cell_style::paint_background(ui, &painter, &row_style.style());
                    if let Some(object_icon) = table.row_icon(index) {
                        rows::draw_row_icon(ui, &object_icon);
                    }
                });
            }
            for (column, def) in columns.iter().enumerate() {
                let cell = table.cell(index, column);
                let style = table.cell_style(index, column, row_style);
                let (_, response) = row.col(|ui| {
                    cell_style::begin(ui, &painter, &style);
                    draw_cell(ui, &cell, (def.header(), def.cell_layout()), &style);
                });
                if response.contains_pointer()
                    && let Some(text) = table.cell_hint(index, column)
                {
                    response.on_hover_text(text);
                }
            }
            let response = row.response();
            if response.clicked() {
                clicked = true;
                row_intents.push(TableIntent::ClickRow {
                    row: index,
                    toggle: modifiers.command,
                    range: modifiers.shift,
                });
            }
            // The menu is computed for the selection that this right click gives.
            if actions.context_menu(&response, Some(index)) {
                clicked = true;
                row_intents.push(TableIntent::ContextClick { row: index });
            }
        });
    };
    if table.has_header() {
        let with_header = builder.header(HEADER_HEIGHT, |mut header| {
            if icons {
                header.col(|_| {});
            }
            for (place, column) in columns.iter().enumerate() {
                header.col(|ui| {
                    let (response, drawn) = draw_header(ui, table, id, place, column);
                    header_intents.extend(drawn);
                    // Before its funnel: the menu of the columns is that of the first header.
                    headers.push(response.clone());
                    if table.has_column_filters() {
                        let (label, filtered) = (column.header(), table.is_filtered(place));
                        let funnel =
                            column_filter::draw_funnel(ui, &response, label, filtered, texts);
                        if funnel.clicked() {
                            let toggle = FilterIntent::Toggle { column: place };
                            header_intents.push(TableIntent::Filter(toggle));
                        }
                        headers.push(funnel.clone());
                        if open_filter.is_some_and(|filter| filter.column() == place) {
                            open_funnel = Some(funnel);
                        }
                    }
                });
            }
        });
        with_header.body(draw_body);
    } else {
        builder.body(draw_body);
    }
    if let (Some(filter), Some(funnel)) = (open_filter, &open_funnel) {
        // Before the intents of the headers: a click on another funnel closes this filter, then
        // opens the other.
        let changes = column_filter::draw_open_filter(ui, funnel, filter, texts);
        row_intents.extend(changes.into_iter().map(TableIntent::Filter));
    }
    if let Some(headers) = headers.into_iter().reduce(|all, header| all.union(header)) {
        actions.column_menu(&headers);
    }
    clicked |= actions.context_menu_below_rows(ui);
    rows::register_focus(ui, focus_id, clicked);
    // The clicks and the arrows after the resizes, as the intents of the headers.
    intents.extend(row_intents);
    intents.extend(header_intents);
    intents
}

/// A header of the table `table`, of egui identifier `id`: the label and the sort indicator of
/// `column`, at `place` among those shown; a click sorts, a drag moves the column.
fn draw_header(
    ui: &mut egui::Ui,
    table: TableRef<'_>,
    id: Id,
    place: usize,
    column: &ortelia_presentation::Column,
) -> (Response, Vec<TableIntent>) {
    let mut intents = Vec::new();
    let indicator = table.sort_indicator(place);
    // The whole cell; the resize handle, added later by the table at its right edge, wins
    // over it there.
    let rect = ui.available_rect_before_wrap();
    let sense = match table.is_movable() {
        true => Sense::click_and_drag(),
        // Nothing is dragged: no column moves.
        false => Sense::click(),
    };
    let response = ui.allocate_rect(rect, sense);
    let right = match table.has_column_filters() {
        true => FUNNEL_ROOM,
        false => HEADER_MARGIN,
    };
    let label = column.header();
    rows::draw_header(
        ui,
        &response,
        HEADER_MARGIN,
        right,
        label,
        indicator.as_deref(),
    );

    if table.is_sortable() && response.clicked() {
        intents.push(TableIntent::SortBy {
            column: place,
            add: ui.input(|i| i.modifiers.shift),
        });
    }
    response.dnd_set_drag_payload(ColumnDrag {
        table: id,
        column: place,
    });
    // The column dragged takes the place of the one it is dropped on, in the same table.
    let moved = |dragged: &ColumnDrag| dragged.table == id && dragged.column != place;
    if let Some(dragged) = response.dnd_hover_payload::<ColumnDrag>()
        && moved(&dragged)
    {
        let x = if dragged.column > place {
            rect.left()
        } else {
            rect.right()
        };
        let stroke = ui.visuals().selection.stroke;
        ui.painter()
            .vline(x, rect.y_range(), egui::Stroke::new(2.0, stroke.color));
    }
    if let Some(dragged) = response.dnd_release_payload::<ColumnDrag>()
        && moved(&dragged)
    {
        intents.push(TableIntent::MoveColumn {
            from: dragged.column,
            to: place,
        });
    }
    (response, intents)
}

/// A cell of the column of header `header`, placed by `layout`: its icon, if its column declares
/// one, then its value, a text or a check box that cannot be changed, named by the header for the
/// accessibility tree. `style`: the look of its text, whose colour and font `ui` already has.
pub(crate) fn draw_cell(
    ui: &mut egui::Ui,
    cell: &CellView,
    (header, layout): (&str, CellLayout),
    style: &CellStyle,
) {
    if layout.icon_room {
        // The room of the icon is the same on every row: the values stay aligned.
        ui.spacing_mut().item_spacing.x = CELL_ICON_ROOM - ICON_SIZE;
        if !draw_cell_icon(ui, cell) {
            ui.allocate_response(Vec2::splat(ICON_SIZE), Sense::hover());
        }
    }
    let content = |ui: &mut egui::Ui| match layout.hides_value {
        true => {
            draw_cell_icon(ui, cell);
        }
        false => draw_cell_value(ui, &cell.value, (header, layout.align), style),
    };
    let layout = match layout.align {
        // The layout of the cells of the table: no child `Ui` needed.
        Align::Left => return content(ui),
        // The main alignment of a left-to-right layout is only applied when it is justified: the
        // widget then takes the whole cell, and its content is centred in it.
        Align::Center => Layout::centered_and_justified(egui::Direction::LeftToRight),
        Align::Right => Layout::right_to_left(egui::Align::Center),
    };
    ui.with_layout(layout, content);
}

/// The icon of a cell, named by the value that the cell hides, if it hides one. Gives `false`
/// without icon.
fn draw_cell_icon(ui: &mut egui::Ui, cell: &CellView) -> bool {
    let Some(object_icon) = &cell.icon else {
        return false;
    };
    let response = icon::draw(ui, object_icon, None);
    if let Some(text) = &cell.hidden {
        response.accessible_name(text);
    }
    true
}

/// The value of a cell of the column of header `header`, aligned as `align` by the layout of `ui`.
fn draw_cell_value(
    ui: &mut egui::Ui,
    value: &Cell,
    (header, align): (&str, Align),
    style: &CellStyle,
) {
    let draw_text = |ui: &mut egui::Ui, text: &str, align: Align| {
        // Not selectable: a selectable label senses the clicks and drags, to select its
        // text, and would take the click from the row.
        let text = cell_style::text(style, text);
        let label = match lines_of(ui) {
            1 => Label::new(text).truncate(),
            lines => Label::new(wrapped(ui, text, align, lines)),
        };
        ui.add(label.selectable(false));
    };
    match value {
        Cell::Empty => {}
        Cell::Text(text) => draw_text(ui, text, align),
        Cell::Color { color, text } => {
            // The swatch, then the text, together where the column places one widget.
            let mut rect = ui.available_rect_before_wrap();
            if align != Align::Left {
                let width = value_width(ui, value, style).min(rect.width());
                let size = vec2(width, rect.height());
                rect = form::align2(align).align_size_within_rect(size, rect);
            }
            let layout = Layout::left_to_right(egui::Align::Center);
            ui.scope_builder(UiBuilder::new().max_rect(rect).layout(layout), |ui| {
                color_field::draw_in_cell(ui, *color);
                draw_text(ui, text, Align::Left);
            });
        }
        &Cell::Check(mut checked) => {
            // A box reserves the height of a button: in a lower row, it would not be in the middle.
            let height = ui.available_height();
            let least = &mut ui.spacing_mut().interact_size.y;
            *least = least.min(height);
            let response = ui.add_enabled(false, egui::Checkbox::without_text(&mut checked));
            response.widget_info(|| WidgetInfo::selected(Role::CheckBox, false, checked, header));
        }
    }
}

/// The number of whole lines of text that the height of the cell `ui` holds, in its font; at least
/// one.
fn lines_of(ui: &egui::Ui) -> usize {
    let font = FontSelection::Default.resolve(ui.style());
    let line = ui.fonts_mut(|fonts| fonts.row_height(&font));
    // Positive and small: neither truncation nor loss of sign.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let lines = (ui.available_height() / line).floor() as usize;
    lines.max(1)
}

/// `text` laid out in the width of the cell `ui`, on `lines` lines at most: a longer one ends by
/// `…`. Its lines are aligned as `align`. Laid out here, not by `Label`: in a centred column, whose
/// layout is justified, it would stretch the first lines.
fn wrapped(ui: &egui::Ui, text: WidgetText, align: Align, lines: usize) -> Arc<Galley> {
    let job = text.into_layout_job(ui.style(), FontSelection::Default, ui.text_valign());
    let mut job = Arc::unwrap_or_clone(job);
    job.wrap = TextWrapping {
        max_width: ui.available_width(),
        max_rows: lines,
        ..TextWrapping::default()
    };
    job.halign = form::align2(align).x();
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// The width that the value `value` needs in a cell, once drawn in the style `style`.
pub(crate) fn value_width(ui: &mut egui::Ui, value: &Cell, style: &CellStyle) -> f32 {
    match value {
        Cell::Empty => 0.0,
        Cell::Text(text) => {
            cell_style::measured(ui, style, |ui| form::text_width(ui, text.as_str()))
        }
        Cell::Color { text, .. } => {
            // Rounded up: a text cut by less than a point would end by `…`.
            let text = cell_style::measured(ui, style, |ui| form::text_width(ui, text.as_str()));
            color_field::CELL_ROOM + text.ceil()
        }
        Cell::Check(_) => ui.spacing().icon_width,
    }
}

#[cfg(test)]
mod tests;
