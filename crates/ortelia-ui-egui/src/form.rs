//! The drawing of a form view: the banner of the object shown, its grid of labels and widgets,
//! in a scroll area, and the buttons Apply and Cancel under it.
//!
//! Drawing only: the cells, their places and the widths of the columns come from the
//! presentation (`FormGrid`, `Grid::widths`); the interface measures the minimum width of each
//! cell, then draws each one in the rectangle of its columns. The values come from the working
//! copy of the presentation, at each frame: a text field edits a copy of the text it is given,
//! and what the user changes goes back as an intent, applied before the next frame.
//!
//! Each cell is drawn in a child `Ui` placed by hand, as an absolutely positioned component in
//! a Swing panel without layout manager (`setBounds`): a child `Ui` takes no space in its
//! parent, so the space of the whole grid is reserved at the end, in one place.

use egui::{
    Align, Align2, Id, IntoAtoms, Layout, Rect, RichText, Role, Sense, Stroke, StrokeKind,
    TextStyle, TextWrapMode, UiBuilder, WidgetText,
};
use ortelia_presentation::{
    Banner, CellProblems, CellStyle, ChooserButton, CreatorButton, CreatorRef, FieldCell,
    FieldKind, FieldValue, FormCell, FormGrid, FormIntent, FormLayout, FormProblemSet,
    FormProblems, FormRef, FormSide, Intent, LinkCell, LinkEntry, LinkTarget, Severity, TabsCell,
    TabsLayout, TreeDetail, UiTexts,
};

use crate::tabs::{self, Title};
use crate::{calendar, cell_style, icon, rows, scope};

mod content;
mod table;
mod tree;

/// The width of the frame of a field that has problems, in points.
const PROBLEM_STROKE: f32 = 1.5;

/// The minimum width of a widget, by kind, in points: a floor when the view narrows, below
/// which the form scrolls sideways. Not measured: a value may be of any length.
const TEXT_MIN: f32 = 80.0;
const NUMBER_MIN: f32 = 60.0;
const COMBO_MIN: f32 = 100.0;
const DATE_MIN: f32 = 120.0;
const DATE_TIME_MIN: f32 = 150.0;
const TEXT_AREA_MIN: f32 = 120.0;

/// The margin around the grid, within its scroll area, which clips what lies outside: room for
/// the frame of a field with problems (`PROBLEM_STROKE`, drawn outside the widget), and some
/// space under the banner.
pub(crate) const GRID_MARGIN: i8 = 4;

/// Draws a form view: the banner at the top, the buttons Apply and Cancel at the bottom, then
/// the form in a scroll area of its own, within a node of role `Form` of the accessibility
/// tree: a screen reader, and the tests, find its widgets there, apart from those of the other
/// views. Gives the intents of the user.
pub(crate) fn draw_form_view(ui: &mut egui::Ui, form: FormRef<'_>, texts: &UiTexts) -> Vec<Intent> {
    // A view without class that shows no object has no form.
    let (Some(grid), Some(layout)) = (form.form(), form.layout()) else {
        table::draw_invitation(ui, &texts.form_select_object);
        return Vec::new();
    };
    // Validated once for the image: the banner and every field read the same set.
    let problems = form.problem_set();
    // The first field takes the focus for an object just created.
    let id = scope::id(ui.ctx(), ("form_focus", form.id()));
    let awaits_focus =
        (form.focus_request()).is_some_and(|request| rows::counter_changed(ui, id, request, true));
    let mut drawer = Drawer {
        form,
        problems: &problems,
        texts,
        intents: Vec::new(),
        page: Page::default(),
        inner: false,
        cell: None,
        style: CellStyle::default(),
        awaits_focus,
    };
    // The banner at the top, then the buttons at the bottom: both out of the scroll area,
    // always in sight, however long the form.
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 4));
    if let Some(banner) = form.banner() {
        egui::Panel::top(("form_banner", form.id()))
            .resizable(false)
            .frame(frame)
            .show(ui, |ui| draw_banner(ui, &banner, problems.banner()));
    }
    egui::Panel::bottom(("form_buttons", form.id()))
        .resizable(false)
        .frame(frame)
        .show(ui, |ui| drawer.draw_buttons(ui));
    let builder = UiBuilder::new().accessibility_role(Role::Form);
    ui.scope_builder(builder, |ui| {
        let height = ui.available_height() - 2.0 * f32::from(GRID_MARGIN);
        egui::ScrollArea::both()
            .id_salt(("form", form.id()))
            .auto_shrink(false)
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(GRID_MARGIN))
                    .show(ui, |ui| {
                        let width = ui.available_width();
                        drawer.page = Page {
                            top: ui.cursor().top(),
                            height,
                        };
                        let filling = Filling::begin(ui, &form);
                        drawer.draw_grid(ui, grid, layout, width);
                        filling.end(ui, &form);
                    });
            });
    });
    drawer.intents
}

/// The banner of a form: the icon of the object shown and its decorations, then its label in
/// strong text, in a node of role `Banner` of the accessibility tree, where the tests find them
/// (the tree and the table show the same names). Empty without object, but of the same height,
/// so that the form of a declared class does not move at the first selection (a view without
/// class draws nothing, banner included, until it shows an object). A label too long for the
/// view is cut with an ellipsis: nothing scrolls there. The icon carries the mark of the most
/// severe problem of the document on the object; the numbers of problems of the object, if any,
/// follow the label in the colour of the most severe, with their list in its tooltip: the
/// height of the banner does not change.
fn draw_banner(ui: &mut egui::Ui, banner: &Banner, problems: Option<FormProblems>) {
    let builder = UiBuilder::new()
        .accessibility_role(Role::Banner)
        .layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(builder, |ui| {
        ui.set_min_height(icon::ICON_SIZE);
        if let Some(object_icon) = &banner.icon {
            icon::draw(ui, object_icon, banner.marked);
        }
        let summary = problems.as_ref().map(|problems| {
            RichText::new(&problems.summary).color(severity_color(ui.visuals(), problems.severity))
        });
        if let Some(label) = &banner.label {
            // The number of problems keeps its room: the label is cut before it.
            let reserved = summary.as_ref().map_or(0.0, |summary| {
                text_width(ui, summary.clone()) + ui.spacing().item_spacing.x
            });
            ui.scope(|ui| {
                ui.set_max_width((ui.available_width() - reserved).max(0.0));
                ui.add(
                    egui::Label::new(RichText::new(label).strong())
                        .truncate()
                        .selectable(false),
                );
            });
        }
        if let (Some(summary), Some(problems)) = (summary, problems) {
            ui.add(egui::Label::new(summary).selectable(false))
                .on_hover_text(problems.lines.join("\n"));
        }
    });
}

/// Draws the fields of the creation dialog one under another, their labels in a column of their
/// own, with the widgets of a form. `focus`: the first one takes the focus.
pub(crate) fn draw_creation_fields(
    ui: &mut egui::Ui,
    creator: CreatorRef<'_>,
    texts: &UiTexts,
    mut focus: bool,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    let fields = creator.fields();
    let problems = creator.problems();
    let labels = (fields.iter())
        .map(|field| text_width(ui, field.label))
        .fold(0.0, f32::max);
    for (index, field) in fields.iter().enumerate() {
        let problems = field.problems(&problems);
        let mut drawer = Drawer {
            form: field.cell.form,
            problems: &problems,
            texts,
            intents: Vec::new(),
            page: Page::default(),
            inner: false,
            cell: None,
            style: CellStyle::default(),
            awaits_focus: focus,
        };
        // The widget keeps its identifier when a field comes or goes before it: that of a
        // language follows its object.
        let key = (
            field.column.key(),
            field.column.key().is_none().then_some(index),
        );
        ui.push_id(key, |ui| {
            ui.horizontal_top(|ui| {
                let size = egui::vec2(labels, ui.spacing().interact_size.y);
                let layout = Layout::left_to_right(Align::Center);
                let label = ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_min_width(labels);
                    ui.add(egui::Label::new(field.label).extend())
                });
                let label = [Some(label.inner.id)];
                ui.vertical(|ui| drawer.draw_cell(ui, field.cell.cell, &label));
            });
        });
        focus = drawer.awaits_focus;
        intents.append(&mut drawer.intents);
    }
    intents
}

/// The colour of `severity` in the theme: that of the errors, of the warnings, or of the links
/// for a notice.
fn severity_color(visuals: &egui::Visuals, severity: Severity) -> egui::Color32 {
    match severity {
        Severity::Error => visuals.error_fg_color,
        Severity::Warning => visuals.warn_fg_color,
        Severity::Info => visuals.hyperlink_color,
    }
}

/// Frames the widget of `response` in the colour of the most severe of its problems, if it has
/// any, with their list in its tooltip, which is also its description for the accessibility.
/// The colours follow the theme.
fn mark_problems(
    ui: &egui::Ui,
    response: egui::Response,
    problems: Option<CellProblems>,
) -> egui::Response {
    frame_problems(ui.painter(), ui.visuals(), response, problems)
}

/// [`mark_problems`] with a painter: for the row of a table, which has no `Ui` of its own.
fn frame_problems(
    painter: &egui::Painter,
    visuals: &egui::Visuals,
    response: egui::Response,
    problems: Option<CellProblems>,
) -> egui::Response {
    let Some(problems) = problems else {
        return response;
    };
    let text = problems.lines.join("\n");
    outlined(painter, visuals, response, problems.severity, &text)
}

/// Frames the field `response` in the colour of `severity`, with `text` as its tooltip.
pub(crate) fn outlined(
    painter: &egui::Painter,
    visuals: &egui::Visuals,
    response: egui::Response,
    severity: Severity,
    text: &str,
) -> egui::Response {
    painter.rect_stroke(
        response.rect,
        visuals.widgets.inactive.corner_radius,
        Stroke::new(PROBLEM_STROKE, severity_color(visuals, severity)),
        StrokeKind::Outside,
    );
    // A disabled widget (no object, a read-only source) shows its own tooltip.
    response.on_hover_text(text).on_disabled_hover_text(text)
}

/// What the drawing of a form needs, and the intents it gathers.
struct Drawer<'a> {
    form: FormRef<'a>,
    problems: &'a FormProblemSet<'a>,
    texts: &'a UiTexts,
    intents: Vec<Intent>,
    page: Page,
    /// `true` for the form of an object of a content, inside the form of the object shown.
    inner: bool,
    /// The focus of the widget drawn, in a cell of a table.
    cell: Option<CellFocus>,
    /// The look of the texts of this cell, whose colour and font its `ui` already has.
    style: CellStyle,
    /// `true` until a field takes the focus: in a dialog that opens, or for an object just created.
    awaits_focus: bool,
}

/// The visible part of a form, for a table that scrolls alone in what remains of it: the top of
/// the grid, which follows the scrolling of the form, and its height.
#[derive(Debug, Clone, Copy, Default)]
struct Page {
    top: f32,
    height: f32,
}

/// The rows of a form (a content in a tree or in a table, with a form under it) that fill the room
/// that the rest of the form leaves free. The rest is drawn after them, so its height is that of the previous frame, kept in the memory of egui.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Filling {
    /// The height of the form without these rows, in the previous frame; `None` without them.
    rest: Option<f32>,
    /// Their height in this frame: only the first content drawn, for two of them would take the
    /// same room twice. A table of the object shown lets a content of the form under it be this
    /// one.
    rows: Option<f32>,
    /// `true` if a content other than a table of the object shown asked for the room in this frame,
    /// and in the previous one.
    under: bool,
    under_before: bool,
    /// Their height in the previous frame, and the visible height of the form then.
    before: Option<(f32, f32)>,
    /// The visible height of the form.
    page: f32,
}

impl Filling {
    fn id(ui: &egui::Ui, form: &FormRef<'_>) -> Id {
        scope::id(ui.ctx(), ("form_filling", form.id()))
    }

    /// Before the grid: no rows are drawn yet.
    fn begin(ui: &egui::Ui, form: &FormRef<'_>) -> Filling {
        let id = Filling::id(ui, form);
        ui.data_mut(|d| {
            let filling: &mut Filling = d.get_temp_mut_or_default(id);
            filling.before = filling.rows.take().map(|rows| (rows, filling.page));
            filling.under_before = std::mem::take(&mut filling.under);
            *filling
        })
    }

    /// The height of rows that need `wanted`, in a form of visible height `page`: at most
    /// `room`, or more if the rest of the form leaves it free; `true` if they
    /// shrink. Not while a button of the mouse is down: the widget pressed stays under it.
    /// `above`: the rows of a table of the object shown, above the form of one of them.
    fn height(
        ui: &egui::Ui,
        form: &FormRef<'_>,
        page: f32,
        (wanted, room): (f32, f32),
        above: bool,
    ) -> (f32, bool) {
        let id = Filling::id(ui, form);
        let pressed = ui.input(|i| i.pointer.any_down());
        ui.data_mut(|d| {
            let filling: &mut Filling = d.get_temp_mut_or_default(id);
            filling.under |= !above;
            if filling.rows.is_some() || (above && filling.under_before) {
                return (wanted.min(room), false);
            }
            let free = filling.rest.map_or(0.0, |rest| (page - rest).floor());
            let held = (filling.before)
                .filter(|&(_, before)| pressed && before == page)
                .map_or(0.0, |(rows, _)| rows);
            let height = wanted.min(room.max(free).max(held));
            filling.page = page;
            filling.rows = Some(height);
            (
                height,
                filling.before.is_some_and(|(before, _)| height < before),
            )
        })
    }

    /// After the grid: measures the rest, and draws once more if it changed.
    fn end(self, ui: &egui::Ui, form: &FormRef<'_>) {
        let id = Filling::id(ui, form);
        let total = ui.min_rect().height();
        let rest = ui.data_mut(|d| {
            let filling: &mut Filling = d.get_temp_mut_or_default(id);
            filling.rest = filling.rows.map(|rows| total - rows);
            filling.rest
        });
        let changed = match (self.rest, rest) {
            (Some(before), Some(now)) => (before - now).abs() >= 1.0,
            (before, now) => before.is_some() != now.is_some(),
        };
        if changed {
            ui.ctx().request_repaint();
        }
    }
}

/// The focus of the widget of a cell of a table.
#[derive(Debug, Clone, Copy, Default)]
struct CellFocus {
    /// `true` if the widget must take it; back to `false` once it has it.
    wanted: bool,
    /// `true` if the widget has just taken it.
    gained: bool,
}

impl Drawer<'_> {
    /// The drawer of the form of an object of a content, whose intents go to this one.
    fn of_object<'b>(&self, form: FormRef<'b>, problems: &'b FormProblemSet<'b>) -> Drawer<'b>
    where
        Self: 'b,
    {
        Drawer {
            form,
            problems,
            texts: self.texts,
            intents: Vec::new(),
            page: self.page,
            inner: true,
            cell: None,
            style: CellStyle::default(),
            awaits_focus: false,
        }
    }

    /// Links the widget of `response` to its label and, in a cell of a table, follows its focus.
    fn end_widget(&mut self, response: egui::Response, label: Option<Id>) {
        self.follow_focus(&response);
        if let Some(label) = label {
            response.labelled_by(label);
        }
    }

    /// Gives the focus to the widget of `response`, that of a field, if the first one must take it;
    /// then see [`Drawer::follow_cell_focus`].
    fn follow_focus(&mut self, response: &egui::Response) {
        if self.awaits_focus && response.sense.is_focusable() && response.enabled() {
            response.request_focus();
            self.awaits_focus = false;
        }
        self.follow_cell_focus(response);
    }

    /// In a cell of a table, gives the focus to the widget of `response` if the cell must take
    /// it, and tells the cell that it has it: for each widget where Tab stops, the radio buttons
    /// of a group and the `…` button of a field that cannot be typed in included.
    fn follow_cell_focus(&mut self, response: &egui::Response) {
        let Some(cell) = &mut self.cell else {
            return;
        };
        // A list or a box clicked takes the focus too: Tab leaves from it.
        if response.sense.is_focusable()
            && ((cell.wanted && response.enabled()) || response.clicked())
        {
            response.request_focus();
            cell.wanted = false;
        }
        cell.gained |= response.gained_focus();
    }

    /// Draws a text field over `text`, `width` wide: on one line, or as an area of `rows` lines at
    /// least; its text on the side `align`. In a cell of a table, it has the look of the cell, and no
    /// frame as long as it has not the focus.
    fn draw_text_edit(
        &self,
        ui: &mut egui::Ui,
        text: &mut String,
        width: f32,
        rows: Option<usize>,
        align: Align2,
    ) -> egui::Response {
        let id = ui.make_persistent_id("text");
        let mut layouter = cell_style::layouter(self.style, align.x(), rows.is_some());
        let mut edit = match rows {
            Some(rows) => egui::TextEdit::multiline(text).desired_rows(rows),
            None => egui::TextEdit::singleline(text),
        }
        .id(id)
        .align(align)
        .desired_width(width);
        if self.cell.is_some() && !ui.memory(|memory| memory.has_focus(id)) {
            edit = edit.frame(egui::Frame::new().inner_margin(ui.spacing().button_padding));
        }
        if let Some(layouter) = &mut layouter {
            edit = edit.layouter(layouter);
        }
        ui.add(edit)
    }

    /// The sense of the button beside a widget: in a cell of a table where one can type, Tab
    /// passes it, and goes to the next cell.
    fn side_button_sense(&self, editable: bool) -> Sense {
        if self.cell.is_some() && editable {
            Sense::CLICK
        } else {
            Sense::click()
        }
    }

    /// The buttons Apply and Cancel, on the right, active while the copy is modified.
    fn draw_buttons(&mut self, ui: &mut egui::Ui) {
        let modified = self.form.modified();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Right to left: Cancel is drawn first, so that Apply comes before it.
            let cancel = ui.add_enabled(modified, egui::Button::new(&self.texts.button_cancel));
            let apply = ui.add_enabled(modified, egui::Button::new(&self.texts.button_apply));
            if apply.clicked() {
                self.intents.push(self.form.intent(FormIntent::Apply));
            }
            if cancel.clicked() {
                self.intents.push(self.form.intent(FormIntent::Cancel));
            }
        });
    }

    /// Draws the cells of `grid` that `layout` places, from the cursor of `ui`, on the width
    /// `available`, and reserves its space. A hidden cell is neither measured nor drawn.
    fn draw_grid(
        &mut self,
        ui: &mut egui::Ui,
        grid: &FormGrid,
        layout: &FormLayout,
        available: f32,
    ) {
        let spacing = ui.spacing().item_spacing;
        let mins = min_widths(ui, self.form, grid, layout);
        let widths = layout.widths(&mins, available, spacing.x);
        let origin = ui.cursor().min;
        // The identifier of the label of each cell drawn, for the widget of its field.
        let mut labels: Vec<Option<Id>> = vec![None; grid.cells.len()];
        let mut top = origin.y;
        let mut bottom = origin.y;
        let mut row = 0;
        for (index, cell) in grid.cells.iter().enumerate() {
            let Some(place) = layout.placement(index) else {
                continue;
            };
            // The cells come row by row: a new row starts under the highest cell of the
            // previous.
            if place.row != row {
                row = place.row;
                top = bottom + spacing.y;
            }
            let (left, width) = widths.span(place.col, place.span);
            let rect = Rect::from_min_max(
                egui::pos2(origin.x + left, top),
                egui::pos2(origin.x + left + width, f32::INFINITY),
            );
            // The `id_salt` of the cell keeps the identifiers of its widgets from one frame to
            // the next: egui keeps the cursor of a text field under its identifier.
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .id_salt(index)
                    .layout(Layout::top_down(Align::Min)),
            );
            match cell {
                // What holds a grid of its own.
                FormCell::Group { title, grid } => {
                    if let Some(layout) = layout.group(index) {
                        self.draw_group(&mut child, title.as_deref(), grid, layout);
                    }
                }
                FormCell::Tabs(tabs) => {
                    if let Some(layouts) = layout.tabs(index) {
                        self.draw_tabs(&mut child, tabs, layouts);
                    }
                }
                FormCell::Content(cell) if cell.is_form() => {
                    self.draw_content_form(&mut child, cell, layout.object(index));
                }
                FormCell::Content(cell) if cell.is_tree() => {
                    self.draw_tree(&mut child, cell, layout.object(index));
                }
                FormCell::Content(cell) if cell.is_table() => {
                    self.draw_table(&mut child, cell, layout.object(index));
                }
                cell => labels[index] = self.draw_cell(&mut child, cell, &labels),
            }
            bottom = bottom.max(child.min_rect().bottom());
        }
        let size = egui::vec2(widths.total, bottom - origin.y);
        ui.allocate_rect(Rect::from_min_size(origin, size), Sense::hover());
    }

    /// Draws a group: its title, if any, then its grid, in a frame.
    fn draw_group(
        &mut self,
        ui: &mut egui::Ui,
        title: Option<&str>,
        grid: &FormGrid,
        layout: &FormLayout,
    ) {
        group_frame(ui).show(ui, |ui| {
            if let Some(title) = title {
                ui.strong(title);
            }
            let width = ui.available_width();
            self.draw_grid(ui, grid, layout, width);
        });
    }

    /// Draws tabs: their titles, with the marks of their problems, a line, then the grid of the
    /// current one.
    fn draw_tabs(&mut self, ui: &mut egui::Ui, cell: &TabsCell, layouts: &TabsLayout) {
        let (form, problems) = (self.form, self.problems);
        let titles = (cell.tabs.iter().enumerate()).map(|(rank, tab)| Title {
            text: &tab.title,
            problems: (form.tab_problems(problems, cell, layouts, rank))
                .map(|problems| (problems.severity, problems.lines.join("\n"))),
        });
        let current = layouts.current();
        if let Some(rank) = tabs::draw_titles(ui, titles, current) {
            self.intents.push(form.tab_intent(cell, rank));
        }
        ui.separator();
        let width = ui.available_width();
        // The rank in the identifiers: the fields of two tabs would share theirs otherwise, and
        // what Ctrl+Z gives back with them.
        ui.push_id(current, |ui| {
            self.draw_grid(
                ui,
                &cell.tabs[current].grid,
                layouts.current_layout(),
                width,
            );
        });
    }

    /// Draws a cell in its own `ui`, but one that holds a grid; gives the identifier of a label,
    /// for its widget. `labels`: those of the cells already drawn.
    fn draw_cell(
        &mut self,
        ui: &mut egui::Ui,
        cell: &FormCell,
        labels: &[Option<Id>],
    ) -> Option<Id> {
        match cell {
            // In a box of the height of a widget, centred: aligned with the widgets of one line
            // of its row, at the top in front of a text area or a group.
            FormCell::Label(text) => {
                let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
                let layout = Layout::left_to_right(Align::Center);
                let label = ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.add(egui::Label::new(text.as_str()).extend())
                });
                return Some(label.inner.id);
            }
            FormCell::Widget(field) => {
                let label = labels[field.label_cell()];
                // Without object, nothing to edit: the widgets are disabled; so is the widget of
                // an attribute that its description makes read-only.
                let editable = self.form.field_editable(field);
                let buttons = (self.form.chooser(field), self.form.creator(field));
                let response = self.with_buttons(ui, buttons, editable, |drawer, ui| {
                    ui.add_enabled_ui(editable, |ui| drawer.draw_field(ui, field))
                        .inner
                });
                let response = mark_problems(ui, response, self.problems.field(field));
                self.end_widget(response, label);
            }
            FormCell::Link(cell) if cell.list() => {
                // Disabled without object, or for an object of a source in read-only mode.
                let editable = self.form.link_editable(cell);
                let buttons = (self.form.link_chooser(cell), self.form.link_creator(cell));
                let response = self.with_buttons(ui, buttons, editable, |drawer, ui| {
                    ui.add_enabled_ui(editable, |ui| drawer.draw_link_list(ui, cell))
                        .inner
                });
                let response = mark_problems(ui, response, self.problems.link(cell));
                self.end_widget(response, labels[cell.label_cell()]);
            }
            FormCell::Link(cell) => {
                // Never edited: a text field always disabled, with the identifiers of the targets.
                let mut text = self.form.link_text(cell);
                let buttons = (self.form.link_chooser(cell), self.form.link_creator(cell));
                let response = self.with_buttons(ui, buttons, false, |drawer, ui| {
                    ui.add_enabled_ui(false, |ui| {
                        let width = ui.available_width();
                        drawer.draw_text_edit(ui, &mut text, width, None, Align2::LEFT_CENTER)
                    })
                    .inner
                });
                let response = mark_problems(ui, response, self.problems.link(cell));
                self.end_widget(response, labels[cell.label_cell()]);
            }
            // The box of a content, in a cell of a table.
            FormCell::Content(cell) if self.cell.is_some() => {
                let response = self.draw_check(ui, cell);
                self.end_widget(response, labels.first().copied().flatten());
            }
            FormCell::Content(cell) => self.draw_content(ui, cell),
            // Drawn by `draw_grid`, which knows their layouts.
            FormCell::Group { .. } | FormCell::Tabs(_) => {}
            FormCell::Separator => {
                ui.separator();
            }
            FormCell::Text(text) => {
                ui.label(text.as_str());
            }
        }
        None
    }

    /// Draws the widget of a field by `draw` and, on its right, on the same line, the button `…`
    /// of its chooser, then the button `+` of its creator, if it has them: the widget takes the
    /// width the buttons leave. Gives the
    /// response of the widget, which its frame of problems and its label follow. `editable`:
    /// `true` if the user can change the value in the widget itself.
    fn with_buttons(
        &mut self,
        ui: &mut egui::Ui,
        (chooser, creator): (Option<ChooserButton>, Option<CreatorButton<'_>>),
        editable: bool,
        draw: impl FnOnce(&mut Self, &mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let count = usize::from(chooser.is_some()) + usize::from(creator.is_some());
        if count == 0 {
            return draw(self, ui);
        }
        let width = ui.available_width();
        let height = ui.spacing().interact_size.y;
        let layout = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(egui::vec2(width, height), layout, |ui| {
            let widget = egui::vec2(width - count as f32 * side_button_room(ui), height);
            let response = ui
                .allocate_ui_with_layout(widget, Layout::top_down(Align::Min), |ui| draw(self, ui))
                .inner;
            if let Some(button) = chooser {
                let name = &self.texts.chooser_open;
                let sense = self.side_button_sense(editable);
                if self.draw_side_button(ui, ("…", name), button.enabled, sense) {
                    self.intents.push(self.form.chooser_intent(&button));
                }
            }
            if let Some(button) = creator {
                // In a cell, Tab stops on the widget, or on the button of its chooser.
                let sense = self.side_button_sense(editable || chooser.is_some());
                if self.draw_side_button(ui, ("+", button.name), button.enabled, sense) {
                    self.intents.push(self.form.creator_intent(&button));
                }
            }
            response
        })
        .inner
    }

    /// Draws a button on the right of a widget: its text, and its name for the accessibility and
    /// in a tooltip. Gives `true` if it was clicked.
    fn draw_side_button(
        &mut self,
        ui: &mut egui::Ui,
        (text, name): (&str, &str),
        enabled: bool,
        sense: Sense,
    ) -> bool {
        let size = egui::vec2(calendar::button_width(ui), ui.spacing().interact_size.y);
        let button = egui::Button::new(text).min_size(size).sense(sense);
        let response = ui
            .add_enabled(enabled, button)
            .accessible_name(name)
            .on_hover_text(name);
        // The first field takes the focus, not one of its buttons.
        self.follow_cell_focus(&response);
        response.clicked()
    }

    /// Draws the icon and the label of the target of `cell`, not to be changed.
    fn draw_link_name(&mut self, ui: &mut egui::Ui, cell: &LinkCell) {
        let entry = self.form.link_choice(cell);
        let layout = Layout::left_to_right(Align::Center);
        let response = ui.with_layout(layout, |ui| {
            ui.add_space(ui.spacing().button_padding.x);
            if let Some(image) = entry.icon.as_ref().and_then(|i| icon::image(ui.ctx(), i)) {
                ui.add(image);
            }
            ui.add(
                egui::Label::new(cell_style::text(&self.style, entry.text))
                    .selectable(false)
                    .truncate(),
            )
        });
        mark_problems(ui, response.inner, self.problems.link(cell));
    }

    /// Draws the list of the targets of a reference: closed, the target of the copy; open, the
    /// entries the presentation computes, only while it is open (the closure of `show_ui` is
    /// called only then). Each entry has the icon and the label of its object.
    fn draw_link_list(&mut self, ui: &mut egui::Ui, cell: &LinkCell) -> egui::Response {
        let form = self.form;
        let width = ui.available_width();
        cell_style::color_arrow(ui, &self.style);
        egui::ComboBox::from_id_salt("link")
            .selected_text(entry_atoms(ui.ctx(), form.link_choice(cell), &self.style))
            .width(width)
            .show_ui(ui, |ui| {
                let plain = CellStyle::default();
                for entry in form.link_candidates(cell) {
                    let (selected, target) = (entry.selected, entry.target);
                    let mut response =
                        ui.selectable_label(selected, entry_atoms(ui.ctx(), entry, &plain));
                    // The empty entry has no text: named for the accessibility.
                    if target == LinkTarget::Empty {
                        response = response.accessible_name(&self.texts.no_value);
                    }
                    if response.clicked()
                        && !selected
                        && let Some(intent) = form.link_intent(cell, target)
                    {
                        self.intents.push(intent);
                    }
                }
            })
            .response
    }

    /// Draws the widget of a field, with its value in the copy; gives its response, to link it
    /// to its label.
    fn draw_field(&mut self, ui: &mut egui::Ui, field: &FieldCell) -> egui::Response {
        let form = self.form;
        // The field as it is shown: the value of a comparison is typed by its path.
        let field = form.shown_field(field);
        let width = ui.available_width();
        match (field.kind(), form.value(field)) {
            (FieldKind::CheckBox, FieldValue::Check(checked)) => {
                let mut shown = checked.unwrap_or(false);
                let response = ui
                    .add(egui::Checkbox::without_text(&mut shown).indeterminate(checked.is_none()));
                // The next value comes from the presentation: an indeterminate box becomes
                // true.
                if response.clicked() {
                    self.intents.push(form.toggle_intent(field));
                }
                response
            }
            (FieldKind::ComboBox, FieldValue::Choice { selected, text }) => {
                cell_style::color_arrow(ui, &self.style);
                let inner = egui::ComboBox::from_id_salt("combo")
                    .selected_text(cell_style::text(&self.style, text))
                    .width(width)
                    .show_ui(ui, |ui| {
                        // The empty entry, which removes the value, then the literals.
                        // Without text: named for the accessibility.
                        let none = ui
                            .selectable_label(selected.is_none(), " ")
                            .accessible_name(&self.texts.no_value);
                        if none.clicked() {
                            self.intents.push(form.choose_intent(field, None));
                        }
                        for (index, literal) in field.choices().iter().enumerate() {
                            let chosen = selected == Some(index);
                            if ui.selectable_label(chosen, literal.as_str()).clicked() && !chosen {
                                self.intents.push(form.choose_intent(field, Some(index)));
                            }
                        }
                    });
                inner.response
            }
            (FieldKind::RadioGroup, FieldValue::Choice { selected, .. }) => {
                // A group of the accessibility tree, which takes the label of the field.
                let builder = UiBuilder::new()
                    .layout(Layout::left_to_right(Align::Center).with_main_wrap(true))
                    .accessibility_role(Role::RadioGroup);
                ui.scope_builder(builder, |ui| {
                    for (index, literal) in field.choices().iter().enumerate() {
                        let chosen = selected == Some(index);
                        let text = cell_style::text(&self.style, literal.as_str());
                        let radio = ui.radio(chosen, text);
                        self.follow_focus(&radio);
                        if radio.clicked() && !chosen {
                            self.intents.push(form.choose_intent(field, Some(index)));
                        }
                    }
                })
                .response
            }
            (FieldKind::TextArea { rows }, FieldValue::Text(text)) => {
                let mut text = text;
                let rows = Some(rows as usize);
                let response = self.draw_text_edit(ui, &mut text, width, rows, Align2::LEFT_TOP);
                if response.changed() {
                    self.intents.push(form.type_intent(field, text));
                }
                response
            }
            (FieldKind::DateField, FieldValue::Text(text)) => {
                // The text, then the button of the calendar on its right.
                let room = side_button_room(ui);
                let layout = Layout::left_to_right(Align::Center);
                let size = egui::vec2(width, ui.spacing().interact_size.y);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    let response = self.draw_text_field(ui, field, text, width - room);
                    let sense = self.side_button_sense(true);
                    self.intents
                        .extend(calendar::draw(ui, form, field, sense, self.texts));
                    response
                })
                .inner
            }
            (_, FieldValue::Text(text)) => self.draw_text_field(ui, field, text, width),
            // The presentation gives each kind its value: no other pair.
            (_, _) => ui.label(""),
        }
    }

    /// Draws a text field on one line, `width` wide, over a copy of `text`: a change gives the
    /// new text, and the loss of the focus or Enter the reading of the text.
    fn draw_text_field(
        &mut self,
        ui: &mut egui::Ui,
        field: &FieldCell,
        text: String,
        width: f32,
    ) -> egui::Response {
        let mut text = text;
        // The alignment of the presentation: numbers on the right, as in the table.
        let align = match field.align() {
            ortelia_presentation::Align::Left => Align2::LEFT_CENTER,
            ortelia_presentation::Align::Center => Align2::CENTER_CENTER,
            ortelia_presentation::Align::Right => Align2::RIGHT_CENTER,
        };
        let response = self.draw_text_edit(ui, &mut text, width, None, align);
        if response.changed() {
            self.intents.push(self.form.type_intent(field, text));
        }
        if response.lost_focus() {
            self.intents.push(self.form.commit_intent(field));
        }
        response
    }
}

/// The width of `text` on one line, in the body font.
pub(crate) fn text_width(ui: &egui::Ui, text: impl Into<WidgetText>) -> f32 {
    text.into()
        .into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Body,
        )
        .size()
        .x
}

/// The content of an entry of the list of a reference: its icon, if any, then its text; a space
/// for the empty entry, which has no text. `style`: that of the cell of a table, for the entry shown
/// by its list closed.
fn entry_atoms(ctx: &egui::Context, entry: LinkEntry, style: &CellStyle) -> egui::Atoms<'static> {
    let text = match entry.text.is_empty() {
        true => " ".to_owned(),
        false => entry.text,
    };
    let text = cell_style::text(style, text);
    match entry.icon.as_ref().and_then(|icon| icon::image(ctx, icon)) {
        Some(image) => (image, text).into_atoms(),
        None => text.into_atoms(),
    }
}

/// The minimum width of each cell shown of `grid`, a grid of `form`, in the order of the cells.
fn min_widths(ui: &egui::Ui, form: FormRef<'_>, grid: &FormGrid, layout: &FormLayout) -> Vec<f32> {
    // Without width available, a grid keeps its minimums: its total is its minimum.
    let inner = |form: FormRef<'_>, grid: &FormGrid, layout: &FormLayout| {
        let mins = min_widths(ui, form, grid, layout);
        layout.widths(&mins, 0.0, ui.spacing().item_spacing.x).total
    };
    let strong = |text: &str| text_width(ui, RichText::new(text).strong());
    let frame = group_frame(ui).total_margin().sum().x;
    grid.cells
        .iter()
        .enumerate()
        .filter(|(index, _)| layout.placement(*index).is_some())
        .map(|(index, cell)| match cell {
            FormCell::Group { title, grid } => {
                let inner = (layout.group(index)).map_or(0.0, |layout| inner(form, grid, layout));
                inner.max(title.as_deref().map_or(0.0, strong)) + frame
            }
            // The titles go to the next line, but none is cut.
            FormCell::Tabs(cell) => (cell.tabs.iter())
                .map(|tab| tabs::title_width(ui, &tab.title))
                .chain(layout.tabs(index).map(|layouts| {
                    let current = &cell.tabs[layouts.current()];
                    inner(form, &current.grid, layouts.current_layout())
                }))
                .fold(0.0, f32::max),
            FormCell::Content(cell) if cell.is_form() => {
                let object = form.content_form(cell).object;
                let inner = object
                    .zip(layout.object(index))
                    .map_or(0.0, |(object, layout)| {
                        (object.form()).map_or(0.0, |grid| inner(object, grid, layout))
                    });
                inner.max(content::head_min_width(ui, cell)) + frame
            }
            FormCell::Content(cell) if cell.is_tree() || cell.has_row_form() => {
                let detail = form.selected_form(cell);
                let inner = match (detail, layout.object(index)) {
                    (Some(TreeDetail::Object { form, .. }), Some(layout)) => {
                        (form.form()).map_or(0.0, |grid| inner(*form, grid, layout)) + frame
                    }
                    _ => 0.0,
                };
                match cell.form_side() {
                    // Each one takes half of the width.
                    Some(FormSide::Right) => {
                        2.0 * inner.max(table::TABLE_MIN) + ui.spacing().item_spacing.x
                    }
                    _ => inner.max(table::TABLE_MIN),
                }
            }
            cell => min_width(ui, cell),
        })
        .collect()
}

/// The minimum width of a cell shown that holds no grid, the buttons on its right included.
fn min_width(ui: &egui::Ui, cell: &FormCell) -> f32 {
    widget_min_width(ui, cell) + buttons_extra(ui, cell)
}

/// The room a button takes on the right of a widget (that of a chooser, of a creator, or of
/// the calendar of a date): its width and a space.
fn side_button_room(ui: &egui::Ui) -> f32 {
    calendar::button_width(ui) + ui.spacing().item_spacing.x
}

/// The room of the buttons of the chooser and of the creator of `cell`, if it has them.
fn buttons_extra(ui: &egui::Ui, cell: &FormCell) -> f32 {
    let (chooser, creator) = match cell {
        FormCell::Widget(field) => (field.has_chooser(), field.has_creator()),
        FormCell::Link(link) => (link.has_chooser(), link.has_creator()),
        _ => (false, false),
    };
    f32::from(u8::from(chooser) + u8::from(creator)) * side_button_room(ui)
}

/// The minimum width of the widget of a field.
pub(super) fn field_min_width(ui: &egui::Ui, field: &FieldCell) -> f32 {
    match field.kind() {
        FieldKind::TextField => TEXT_MIN,
        FieldKind::TextArea { .. } => TEXT_AREA_MIN,
        FieldKind::NumberField => NUMBER_MIN,
        FieldKind::CheckBox => ui.spacing().interact_size.x,
        FieldKind::ComboBox => COMBO_MIN,
        FieldKind::DateField => DATE_MIN,
        FieldKind::DateTimeField => DATE_TIME_MIN,
        // Each button: its circle, a space, its label; a space between two buttons.
        FieldKind::RadioGroup => {
            let spacing = ui.spacing();
            let button = spacing.icon_width + spacing.icon_spacing;
            let gaps = spacing.item_spacing.x * field.choices().len().saturating_sub(1) as f32;
            field
                .choices()
                .iter()
                .map(|choice| button + text_width(ui, choice.as_str()))
                .sum::<f32>()
                + gaps
        }
    }
}

/// The minimum width of a cell shown that holds no grid, without the buttons on its right.
fn widget_min_width(ui: &egui::Ui, cell: &FormCell) -> f32 {
    match cell {
        FormCell::Label(text) | FormCell::Text(text) => text_width(ui, text.as_str()),
        FormCell::Link(cell) if cell.list() => COMBO_MIN,
        FormCell::Link(_) => TEXT_MIN,
        FormCell::Widget(field) => field_min_width(ui, field),
        // The cells that hold a grid are measured by `min_widths`.
        FormCell::Group { .. } | FormCell::Tabs(_) | FormCell::Separator => 0.0,
        // The rows wrap in the width they have, and the columns of a table share theirs.
        FormCell::Content(cell) if cell.is_form() => ui.spacing().icon_width,
        FormCell::Content(cell) if cell.is_table() => table::TABLE_MIN,
        FormCell::Content(_) => COMBO_MIN,
    }
}

/// The frame of a group.
fn group_frame(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::group(ui.style())
}

#[cfg(test)]
pub(crate) mod tests;
