//! The drawing of a content field: its lines from top to bottom, each shifted by its depth, a
//! row with the list of its classes, its fields and its buttons, the button that adds at the
//! end of a list (design D127); or, for the widget `ContentTable`, a table (module `table`); or,
//! for the widget `ContentForm`, the form of its object, in a frame whose title is the box that
//! creates and removes it.
//!
//! Drawing only: the lines, the classes proposed, the fields shown and the state of the buttons
//! come from the presentation (`FormRef::content_lines`); the interface gives back the intents
//! that the presentation builds.

use egui::{Layout, RichText, TextWrapMode};
use ortelia_presentation::{
    AddLine, ClassId, ContentCell, ContentLine, FieldValue, FormCell, FormLayout, FormRef, RefId,
    RowLine, Slot,
};

use super::{
    COMBO_MIN, Drawer, buttons_extra, field_min_width, group_frame, mark_problems, text_width,
    widget_min_width,
};

impl Drawer<'_> {
    /// Draws the content of `cell`, in lines or in a table.
    pub(super) fn draw_content(&mut self, ui: &mut egui::Ui, cell: &ContentCell) {
        let form = self.form;
        if let Some(columns) = form.content_columns(cell) {
            return self.draw_table(ui, cell, columns);
        }
        self.draw_lines(ui, cell, &form.content_lines(cell));
    }

    /// Draws the content of `cell` in the form of its object, whose layout is `layout` (`None`
    /// without object): in a frame, the box named by the label of the field, or this label and the
    /// list of the classes when there are several; then the grid of the class of the object.
    pub(super) fn draw_content_form(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        layout: Option<&FormLayout>,
    ) {
        let form = self.form;
        let content = form.content_form(cell);
        group_frame(ui).show(ui, |ui| {
            // The frame of an empty content is as wide as the others.
            ui.set_min_width(ui.available_width());
            let label = RichText::new(cell.label().unwrap_or_default()).strong();
            let head = match &content.toggle {
                Some(intent) => {
                    let mut on = content.object.is_some();
                    let check = egui::Checkbox::new(&mut on, label);
                    let response = ui.add_enabled(form.content_editable(), check);
                    if response.clicked() {
                        self.intents.push(intent.clone());
                    }
                    response
                }
                None => {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        let slot = (content.slot, cell.reference());
                        self.draw_class_list(ui, cell, slot, content.class, true)
                    })
                    .inner
                }
            };
            mark_problems(ui, head, self.problems.content(cell, &content));
            if let (Some(object), Some(layout)) = (content.object, layout)
                && let Some(grid) = object.form()
            {
                let problems = self.problems.content_object(cell, content.slot);
                let mut drawer = self.of_object(object, &problems);
                let width = ui.available_width();
                // Two classes have neither the same fields nor the same texts typed.
                ui.push_id(content.class, |ui| {
                    drawer.draw_grid(ui, grid, layout, width)
                });
                self.intents.append(&mut drawer.intents);
            }
        });
    }

    /// Draws the box of `cell`, a content of the object of this form, in a cell of a table: without
    /// text, the header of its column names it.
    pub(super) fn draw_check(&mut self, ui: &mut egui::Ui, cell: &ContentCell) -> egui::Response {
        let content = self.form.content_form(cell);
        let mut on = content.object.is_some();
        let editable = content.toggle.is_some() && self.form.content_editable();
        let response = ui.add_enabled(editable, egui::Checkbox::without_text(&mut on));
        if response.clicked() {
            self.intents.extend(content.toggle.clone());
        }
        mark_problems(ui, response, self.problems.content(cell, &content))
    }

    /// Draws `lines`, lines of the content of `cell`, one under the other, each shifted by its
    /// depth. The identifiers of the widgets of a line come from the cell, its object
    /// ([`RowLine::key`], which the copy of the content at its first change does not change; the
    /// index of a line without object) and the index of the field: egui keeps the cursor and what
    /// Ctrl+Z gives back under them.
    pub(super) fn draw_lines(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        lines: &[ContentLine],
    ) {
        let indent = ui.spacing().indent;
        ui.vertical(|ui| {
            for (index, line) in lines.iter().enumerate() {
                let salt = match line {
                    ContentLine::Row(row) => (Some(row.key), 0),
                    _ => (None, index),
                };
                ui.push_id(salt, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(indent * line.depth() as f32);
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
                                self.draw_class_list(ui, cell, (slot, *reference), None, true);
                            }
                            ContentLine::Add(add) => self.draw_add(ui, cell, add),
                        });
                    });
                });
            }
        });
    }

    /// Draws a row: the list of its classes, its fields, then its buttons.
    fn draw_row(&mut self, ui: &mut egui::Ui, cell: &ContentCell, row: &RowLine) {
        let form = self.form;
        let editable = form.content_editable();
        let row_problems = self.problems.row(cell, row);
        let slot = (Slot::Object(row.object), row.reference);
        let list = self.draw_class_list(ui, cell, slot, Some(row.class), row.single);
        mark_problems(ui, list, row_problems.class_list());
        if let Some(row_form) = form.row_form(row.class) {
            // The fields of the row, drawn by the drawer of the form of its object: the same
            // widgets as those of the object shown, whose intents name the row.
            let mut drawer = self.of_object(form.row(cell, row), &row_problems);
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
                                drawer.draw_cell(ui, &field.cell, &[Some(label)]);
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

    /// Draws the list of the classes of a slot, in its reference: `current`, that of its object,
    /// chosen, or the empty entry for an empty single reference (`None`). `with_empty`: the empty
    /// entry is proposed, for a single reference. Named `Classe` for the accessibility, and not by
    /// the label of the field, which would name each first line of a content alike.
    fn draw_class_list(
        &mut self,
        ui: &mut egui::Ui,
        cell: &ContentCell,
        (slot, reference): (Slot, RefId),
        current: Option<ClassId>,
        with_empty: bool,
    ) -> egui::Response {
        let form = self.form;
        let texts = self.texts;
        let classes = form.content_classes(reference);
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

    /// Draws the button that adds to a list, with the label of the list if it has one: a menu of
    /// the classes proposed, or a plain button when only one class suits. Disabled while the list
    /// is full.
    fn draw_add(&mut self, ui: &mut egui::Ui, cell: &ContentCell, add: &AddLine) {
        let form = self.form;
        let texts = self.texts;
        let classes = form.content_classes(add.reference);
        let enabled = form.content_editable() && !add.full;
        let named = add.label.as_ref().map(|label| format!("+ {label}"));
        let text = named.as_deref().unwrap_or("+");
        // The text of a button that has a label is its name.
        let describe = |button: egui::Response| match named {
            Some(_) => button,
            None => (button.accessible_name(&texts.content_add)).on_hover_text(&texts.content_add),
        };
        ui.add_enabled_ui(enabled, |ui| match classes {
            [(class, _)] => {
                if describe(ui.button(text)).clicked() {
                    self.intents.push(form.add_intent(cell, add, *class));
                }
            }
            _ => {
                let menu = ui.menu_button(text, |ui| {
                    for (class, text) in classes {
                        if ui.button(text.as_str()).clicked() {
                            self.intents.push(form.add_intent(cell, add, *class));
                            ui.close();
                        }
                    }
                });
                describe(menu.response);
            }
        });
    }
}

/// The width of the widget of a field of a row: its minimum, or more, as wide as its value, then
/// the buttons on its right, if it has some. A row is drawn on as many lines as it needs: its
/// fields do not share a column, and a field cut to a fixed width would hide a path or wrap the
/// label of a target over several lines.
pub(super) fn row_field_width(ui: &egui::Ui, form: FormRef<'_>, cell: &FormCell) -> f32 {
    let spacing = ui.spacing();
    // A field as it is shown: the value of a comparison is typed by its path.
    let minimum = match cell {
        FormCell::Widget(field) => field_min_width(ui, form.shown_field(field)),
        // A box in a cell of a table.
        FormCell::Content(_) => return widget_min_width(ui, cell),
        cell => widget_min_width(ui, cell),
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
    minimum.max(value) + buttons_extra(ui, cell)
}

/// The width a closed list adds to its text: its margins and its triangle.
fn combo_extra(ui: &egui::Ui) -> f32 {
    let spacing = ui.spacing();
    2.0 * spacing.button_padding.x
        + spacing.icon_spacing
        + spacing.icon_width
        + spacing.item_spacing.x
}

/// The minimum width of the title of the frame of `cell`, a content shown in the form of its
/// object: that of its box, or of its label and the list of the classes.
pub(super) fn head_min_width(ui: &egui::Ui, cell: &ContentCell) -> f32 {
    let label = RichText::new(cell.label().unwrap_or_default()).strong();
    text_width(ui, label) + ui.spacing().item_spacing.x + COMBO_MIN
}
