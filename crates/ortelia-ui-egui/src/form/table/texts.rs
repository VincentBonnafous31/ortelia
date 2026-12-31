//! The cells of a table of texts, beside the form of its row where their values are edited: drawn
//! as those of a table of the window (module `crate::table`). They are not widgets: the row takes
//! the clicks, and the table the focus of the keyboard.

use egui::{Painter, Response, Visuals};
use ortelia_presentation::{
    CELL_ICON_ROOM, CellProblems, CellStyle, CellView, FormCell, RowLine, RowStyles, RowTexts,
    TableCell, TableColumn,
};

use super::{MEASURED_ROWS, Table, WIDE};
use crate::form::{Drawer, PROBLEM_STROKE, frame_problems};
use crate::icon::ICON_SIZE;
use crate::table::{draw_cell, value_width};

/// The least width of a column: its texts are cut there when the table is too narrow.
const LEAST: f32 = 40.0;
/// Added to the width of the widest text of a column: a rounding would cut it.
const ROUNDING: f32 = 2.0;

/// A cell to draw; without view if the class of its row has not this field, or if it is hidden.
#[derive(Debug, Default)]
pub(super) struct TextCell {
    view: Option<CellView>,
    problems: Option<CellProblems>,
}

impl TextCell {
    /// Draws it in `ui`, which has the colour and the font of `style`, in the column `column`.
    pub(super) fn draw(&self, ui: &mut egui::Ui, column: &TableColumn, style: &CellStyle) {
        if let (Some(view), Some(layout)) = (&self.view, column.texts) {
            draw_cell(ui, view, (&column.label, layout), style);
        }
    }

    /// The value that its icon replaces.
    pub(super) fn hidden(&self) -> Option<String> {
        self.view.as_ref()?.hidden.clone()
    }

    /// Shows, on its cell of response `response`, the tooltip `hint`, then its problems, which
    /// frame it inside its edges: the background of the next cell would cover the frame.
    pub(super) fn show_notes(
        self,
        (painter, visuals): (&Painter, &Visuals),
        response: Response,
        hint: Option<String>,
    ) {
        let response = match hint {
            Some(text) => response.on_hover_text(text),
            None => response,
        };
        let inside = response.rect.shrink(PROBLEM_STROKE);
        frame_problems(
            painter,
            visuals,
            response.with_new_rect(inside),
            self.problems,
        );
    }
}

impl Drawer<'_> {
    /// The cell of `row` in `column`.
    pub(super) fn text_cell(
        &self,
        table: Table<'_>,
        texts: &mut RowTexts<'_>,
        row: &RowLine,
        column: &TableColumn,
    ) -> TextCell {
        let Some(shown) = self.form.table_cell(table.cell, row, column) else {
            return TextCell::default();
        };
        TextCell {
            view: Some(texts.view(row, column, &shown)),
            problems: self.text_problems(table, &shown),
        }
    }

    /// The problems of the value of the cell `shown`.
    fn text_problems(&self, table: Table<'_>, shown: &TableCell<'_>) -> Option<CellProblems> {
        let problems = self.problems.table_cell(table.cell, shown);
        match shown.cell {
            FormCell::Widget(field) => problems.field(field),
            FormCell::Link(link) => problems.link(link),
            FormCell::Content(content) => {
                problems.content(content, &shown.form.content_form(content))
            }
            _ => None,
        }
    }
}

impl Table<'_> {
    /// The natural width and the least width of each column, each text in the font of its style.
    pub(super) fn measured_texts(
        self,
        ui: &mut egui::Ui,
        styles: &mut RowStyles<'_>,
    ) -> (Vec<f32>, Vec<f32>) {
        let rows: Vec<_> = (self.rows.iter().take(MEASURED_ROWS))
            .map(|&row| (row, styles.row(row)))
            .collect();
        let widths = self.columns.iter().map(|column| {
            if let Some(width) = column.width {
                return width.max(LEAST);
            }
            let layout = column.texts;
            let icon_room = match layout.is_some_and(|layout| layout.icon_room) {
                true => CELL_ICON_ROOM,
                false => 0.0,
            };
            let mut widest = self.header_width(ui, column);
            if layout.is_some_and(|layout| layout.hides_value) {
                return widest.max(ICON_SIZE).clamp(LEAST, WIDE);
            }
            for &(row, row_style) in &rows {
                if widest >= WIDE {
                    break;
                }
                let Some(shown) = self.form.table_cell(self.cell, row, column) else {
                    continue;
                };
                let value = self.form.cell_text(row, column, &shown);
                let style = styles.cell(row, column, row_style);
                widest = widest.max(icon_room + value_width(ui, &value, &style) + ROUNDING);
            }
            widest.clamp(LEAST, WIDE)
        });
        let widths: Vec<f32> = widths.collect();
        let least = vec![LEAST; widths.len()];
        (widths, least)
    }
}
