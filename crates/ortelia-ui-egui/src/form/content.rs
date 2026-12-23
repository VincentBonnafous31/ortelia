//! The drawing of a content field: its lines from top to bottom, each shifted by its depth, a
//! row with the list of its classes, its fields and its buttons, the button that adds at the
//! end of a list (design D127); or, for the widget `ContentTable`, a table of a column per field
//! and a row per object (design D238).
//!
//! Drawing only: the lines, the classes proposed, the fields shown and the state of the buttons
//! come from the presentation (`FormRef::content_lines`); the interface gives back the intents
//! that the presentation builds.

use egui::{Layout, TextWrapMode};
use ortelia_presentation::{
    AddLine, ContentCell, ContentLine, FieldValue, FormCell, FormRef, RefId, RowField, RowLine,
    Slot,
};

use super::{
    COMBO_MIN, Drawer, chooser_extra, field_min_width, mark_problems, text_width, widget_min_width,
};

impl Drawer<'_> {
    /// Draws the lines of the content of `cell`, one under the other. The identifiers of the
    /// widgets of a line come from the cell, the index of the line and the index of the field,
    /// never from the object: the copy of the content at its first change keeps the focus and
    /// the cursor.
    pub(super) fn draw_content(&mut self, ui: &mut egui::Ui, cell: &ContentCell) {
        let form = self.form;
        if let Some(columns) = form.content_columns(cell) {
            return self.draw_table(ui, cell, columns);
        }
        let indent = ui.spacing().indent;
        let lines = form.content_lines(cell);
        ui.vertical(|ui| {
            for (index, line) in lines.iter().enumerate() {
                let depth = line.depth();
                ui.push_id(index, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(indent * depth as f32);
                        // The fields that do not fit go to the next line, at the indent of the
                        // row, instead of being cut.
                        ui.horizontal_wrapped(|ui| match line {
                            ContentLine::Row(row) => self.draw_row(ui, cell, row),
                            ContentLine::Empty {
                                parent, reference, ..
                            } => {
                                let slot = Slot::Empty {
                                    parent: *parent,
                                    reference: *reference,
                                };
                                self.draw_class_list(ui, cell, slot, *reference, None);
                            }
                            ContentLine::Add(add) => self.draw_add(ui, cell, add),
                        });
                    });
                });
            }
        });
    }

    /// Draws the content of `cell` in a table: the headers, a row per object, then the button that
    /// adds. The columns have the same width on every row, computed before the drawing; the cells
    /// not shown for an object stay empty.
    fn draw_table(&mut self, ui: &mut egui::Ui, cell: &ContentCell, columns: &[RowField]) {
        let form = self.form;
        let lines = form.content_lines(cell);
        let widths = column_widths(ui, form, cell, columns, &lines);
        let height = ui.spacing().interact_size.y;
        ui.vertical(|ui| {
            // The cells are named by the header of their column, for the accessibility.
            let headers: Vec<egui::Id> = ui
                .horizontal(|ui| {
                    let draw = |(column, &width): (&RowField, &f32)| {
                        table_cell(ui, width, height, |ui| {
                            ui.add(egui::Label::new(column.label.as_str()).extend()).id
                        })
                    };
                    columns.iter().zip(&widths).map(draw).collect()
                })
                .inner;
            for (index, line) in lines.iter().enumerate() {
                // As in rows: the identifiers follow the places, never the objects.
                ui.push_id(index, |ui| match line {
                    ContentLine::Row(row) => {
                        let problems = self.problems.row(cell, row);
                        let mut drawer = Drawer {
                            form: form.row(cell, row),
                            problems: &problems,
                            texts: self.texts,
                            intents: Vec::new(),
                        };
                        let response = ui
                            .horizontal(|ui| {
                                for (index, column) in columns.iter().enumerate() {
                                    let shown = row.fields.contains(&index);
                                    ui.push_id(index, |ui| {
                                        table_cell(ui, widths[index], height, |ui| {
                                            if shown {
                                                let label = [Some(headers[index])];
                                                drawer.draw_cell(ui, &column.cell, None, &label);
                                            }
                                        });
                                    });
                                }
                                self.draw_row_buttons(ui, cell, row);
                            })
                            .response;
                        // The problems of the object itself: a row has no list of the classes
                        // that would carry them.
                        mark_problems(ui, response, problems.class_list());
                        self.intents.append(&mut drawer.intents);
                    }
                    ContentLine::Add(add) => self.draw_add(ui, cell, add),
                    // Only for a single reference, which has no table.
                    ContentLine::Empty { .. } => {}
                });
            }
        });
    }

    /// Draws a row: the list of its classes, its fields, then its buttons.
    fn draw_row(&mut self, ui: &mut egui::Ui, cell: &ContentCell, row: &RowLine) {
        let form = self.form;
        let editable = form.content_editable();
        let row_problems = self.problems.row(cell, row);
        let list =
            self.draw_class_list(ui, cell, Slot::Object(row.object), row.reference, Some(row));
        mark_problems(ui, list, row_problems.class_list());
        if let Some(row_form) = form.row_form(row.class) {
            // The fields of the row, drawn by the drawer of the form of its object: the same
            // widgets as those of the object shown, whose intents name the row.
            let mut drawer = Drawer {
                form: form.row(cell, row),
                problems: &row_problems,
                texts: self.texts,
                intents: Vec::new(),
            };
            for &index in &row.fields {
                let field = &row_form.fields[index];
                // The label and the widget in one box of a known size: the row wraps before it
                // when it does not fit (a box whose size is known only after its drawing would
                // overflow instead). Its identifiers follow the index of the field in the row form.
                let width = row_field_width(ui, drawer.form, &field.cell);
                let spacing = ui.spacing().item_spacing.x;
                let size = egui::vec2(
                    text_width(ui, field.label.as_str()) + spacing + width,
                    ui.spacing().interact_size.y,
                );
                let layout = Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    // The index of the field in the identifiers: two text fields of a row would
                    // share one otherwise.
                    ui.push_id(index, |ui| {
                        let label = ui.label(field.label.as_str()).id;
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, size.y),
                            Layout::top_down(egui::Align::Min),
                            // A widget or the list of a reference: a row has no other field. On
                            // one line: the box is as wide as the value.
                            |ui| {
                                ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
                                drawer.draw_cell(ui, &field.cell, None, &[Some(label)]);
                            },
                        );
                    });
                });
            }
            self.intents.append(&mut drawer.intents);
        }
        // The values among of an enum: one box per literal, named by it (design D7).
        for (literal, checked) in row.literals.iter().flatten() {
            let mut on = *checked;
            let response = ui.add_enabled(editable, egui::Checkbox::new(&mut on, literal.as_str()));
            if response.changed() {
                self.intents
                    .push(form.literal_intent(cell, row, literal, on));
            }
        }
        self.draw_row_buttons(ui, cell, row);
    }

    /// Draws the buttons that move and remove the object of a row.
    fn draw_row_buttons(&mut self, ui: &mut egui::Ui, cell: &ContentCell, row: &RowLine) {
        let form = self.form;
        let texts = self.texts;
        let editable = form.content_editable();
        if let Some((up, down)) = row.moves {
            let up_button = ui
                .add_enabled(editable && up, egui::Button::new("⏶"))
                .accessible_name(&texts.content_move_up)
                .on_hover_text(&texts.content_move_up);
            if up_button.clicked() {
                self.intents.push(form.move_intent(cell, row, true));
            }
            let down_button = ui
                .add_enabled(editable && down, egui::Button::new("⏷"))
                .accessible_name(&texts.content_move_down)
                .on_hover_text(&texts.content_move_down);
            if down_button.clicked() {
                self.intents.push(form.move_intent(cell, row, false));
            }
        }
        if row.removable {
            let remove = ui
                .add_enabled(editable, egui::Button::new("✖"))
                .accessible_name(&texts.content_remove)
                .on_hover_text(&texts.content_remove);
            if remove.clicked() {
                self.intents.push(form.remove_intent(cell, row));
            }
        }
    }

    /// Draws the list of the classes of `slot`, in the reference `reference`: the class of the
    /// object of `row` chosen, or the empty entry for an empty single reference (`row` is
    /// `None`); the empty entry is proposed for a single reference. Named `Classe` for the accessibility, and not by the label of the
    /// field, which would name each first line of a content alike.
    fn draw_class_list(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        slot: Slot,
        reference: RefId,
        row: Option<&RowLine>,
    ) -> egui::Response {
        let form = self.form;
        let texts = self.texts;
        let with_empty = row.is_none_or(|row| row.single);
        let classes = form.content_classes(reference);
        let current = row.map(|row| row.class);
        let selected = current
            .and_then(|class| classes.iter().find(|(c, _)| *c == class))
            .map_or(" ", |(_, text)| text.as_str());
        let width = COMBO_MIN.max(text_width(ui, selected) + combo_extra(ui));
        ui.add_enabled_ui(form.content_editable(), |ui| {
            egui::ComboBox::from_id_salt("class")
                .selected_text(selected)
                .width(width)
                .wrap_mode(TextWrapMode::Extend)
                .show_ui(ui, |ui| {
                    if with_empty {
                        let none = ui
                            .selectable_label(current.is_none(), " ")
                            .accessible_name(&texts.no_value);
                        if none.clicked() && current.is_some() {
                            self.intents.push(form.class_intent(cell, slot, None));
                        }
                    }
                    for (class, text) in classes {
                        let chosen = current == Some(*class);
                        if ui.selectable_label(chosen, text.as_str()).clicked() && !chosen {
                            self.intents
                                .push(form.class_intent(cell, slot, Some(*class)));
                        }
                    }
                })
                .response
        })
        .inner
        .accessible_name(&texts.content_class)
        .on_hover_text(&texts.content_class)
    }

    /// Draws the button that adds to a list: a menu of the classes proposed, or a plain button
    /// when only one class suits. Disabled while the list is full.
    fn draw_add(&mut self, ui: &mut egui::Ui, cell: &ContentCell, add: &AddLine) {
        let form = self.form;
        let texts = self.texts;
        let classes = form.content_classes(add.reference);
        let enabled = form.content_editable() && !add.full;
        ui.add_enabled_ui(enabled, |ui| match classes {
            [(class, _)] => {
                let button = ui
                    .button("+")
                    .accessible_name(&texts.content_add)
                    .on_hover_text(&texts.content_add);
                if button.clicked() {
                    self.intents.push(form.add_intent(cell, add, *class));
                }
            }
            _ => {
                let menu = ui.menu_button("+", |ui| {
                    for (class, text) in classes {
                        if ui.button(text.as_str()).clicked() {
                            self.intents.push(form.add_intent(cell, add, *class));
                            ui.close();
                        }
                    }
                });
                menu.response
                    .accessible_name(&texts.content_add)
                    .on_hover_text(&texts.content_add);
            }
        });
    }
}

/// Draws a cell of a table by `draw`, in a box of `width` by `height` even if it needs less.
fn table_cell<R>(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    draw: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let size = egui::vec2(width, height);
    ui.allocate_ui_with_layout(size, Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_size(size);
        ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
        draw(ui)
    })
    .inner
}

/// The width of each column of a table: that of its header, or of its widest cell.
fn column_widths(
    ui: &egui::Ui,
    form: FormRef<'_>,
    cell: &ContentCell,
    columns: &[RowField],
    lines: &[ContentLine],
) -> Vec<f32> {
    let mut widths: Vec<f32> = (columns.iter())
        .map(|column| text_width(ui, column.label.as_str()).max(COMBO_MIN))
        .collect();
    for line in lines {
        let ContentLine::Row(row) = line else {
            continue;
        };
        let row_form = form.row(cell, row);
        for &index in &row.fields {
            let width = row_field_width(ui, row_form, &columns[index].cell);
            widths[index] = widths[index].max(width);
        }
    }
    widths
}

/// The width of the content of `cell` shown in a table, the buttons of its rows included; `None`
/// for a content shown in rows.
pub(super) fn table_width(ui: &egui::Ui, form: FormRef<'_>, cell: &ContentCell) -> Option<f32> {
    let columns = form.content_columns(cell)?;
    let widths = column_widths(ui, form, cell, columns, &form.content_lines(cell));
    let spacing = ui.spacing();
    let buttons = ["⏶", "⏷", "✖"]
        .map(|text| text_width(ui, text) + 2.0 * spacing.button_padding.x + spacing.item_spacing.x);
    let cells: f32 = widths.iter().map(|w| w + spacing.item_spacing.x).sum();
    Some(cells + buttons.iter().sum::<f32>())
}

/// The width of the widget of a field of a row: its minimum, or more, as wide as its value, then
/// the button of its chooser, if it has one. A row is drawn on as many lines as it needs: its
/// fields do not share a column, and a field cut to a fixed width would hide a path or wrap the
/// label of a target over several lines.
fn row_field_width(ui: &egui::Ui, form: FormRef<'_>, cell: &FormCell) -> f32 {
    let spacing = ui.spacing();
    // A field as it is shown: the value of a comparison is typed by its path.
    let minimum = match cell {
        FormCell::Widget(field) => field_min_width(ui, form.shown_field(field)),
        cell => widget_min_width(ui, form, cell, None),
    }
    .max(COMBO_MIN);
    let value = match cell {
        FormCell::Widget(field) => match form.value(field) {
            // The margins of a text field, and room for the cursor at the end.
            FieldValue::Text(text) => {
                text_width(ui, text.as_str()) + 4.0 * spacing.button_padding.x
            }
            FieldValue::Choice { text, .. } => text_width(ui, text.as_str()) + combo_extra(ui),
            FieldValue::Check(_) => 0.0,
        },
        FormCell::Link(link) if link.list() => {
            let entry = form.link_choice(link);
            let icon = if entry.icon.is_some() {
                16.0 + spacing.icon_spacing
            } else {
                0.0
            };
            icon + text_width(ui, entry.text.as_str()) + combo_extra(ui)
        }
        FormCell::Link(link) => {
            text_width(ui, form.link_text(link).as_str()) + 4.0 * spacing.button_padding.x
        }
        _ => 0.0,
    };
    minimum.max(value) + chooser_extra(ui, cell)
}

/// The width a closed list adds to its text: its margins and its triangle.
fn combo_extra(ui: &egui::Ui) -> f32 {
    let spacing = ui.spacing();
    2.0 * spacing.button_padding.x
        + spacing.icon_spacing
        + spacing.icon_width
        + spacing.item_spacing.x
}
