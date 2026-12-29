//! The drawing of a tree view: a table of one column, whose cell holds the indent of the depth,
//! the triangle of a node that has children, the icon of its object, and the label.
//!
//! Drawing only: the rows, their depth and their labels come from the presentation, and every
//! interaction becomes an intent of the tree, returned to the caller, which addresses it to the
//! view of the tree. A table of one column rather than a widget of tree: the tree with columns
//! will add columns to the same table.

use crate::scope;
use egui::scroll_area::ScrollAreaOutput;
use egui::text::LayoutJob;
use egui::{FontSelection, Id, Layout, RichText, Role, Sense, UiBuilder, WidgetText};
use egui_extras::{Column, TableBuilder};
use ortelia_presentation::{NodeView, ObjectLabel, TreeIntent, TreeRef, UiTexts};

use crate::actions::ViewActions;
use crate::icon;
use crate::rows::{self, Arrows, RowsDrawn};

/// The height of a row, in points: that of a row of a table.
pub(crate) const ROW_HEIGHT: f32 = 20.0;
/// The indent of one level of depth, in points.
pub(crate) const INDENT: f32 = 16.0;
/// The width of the triangle, kept empty for a leaf, so that the labels of one depth line up.
const TRIANGLE_WIDTH: f32 = 18.0;
/// The triangles of a node unfolded and of a node folded: in the fonts of egui.
const UNFOLDED: &str = "⏷";
const FOLDED: &str = "⏵";

/// The identifier of the zone of focus of the tree of the view `view`: its shortcuts are read
/// while it has the focus.
pub(crate) fn focus_id(ctx: &egui::Context, view: &str) -> Id {
    rows::focus_id(scope::id(ctx, ("tree", view)))
}

/// Draws a tree view. Its rows are in a node of role `Tree` for the accessibility, where the
/// tests look for them: the table of the persons shows the same names.
pub(crate) fn draw_tree_view(
    ui: &mut egui::Ui,
    tree: TreeRef<'_>,
    texts: &UiTexts,
    actions: &mut ViewActions<'_>,
) -> RowsDrawn<TreeIntent> {
    let band = draw_band(ui, tree, texts);
    let least_bottom = rows::least_bottom(ui, ui.cursor().top(), ROW_HEIGHT);
    // Not the typing of a filter, which keeps the focus.
    let band_clicked = (band.iter()).any(|i| !matches!(i, TreeIntent::SetFilter(_)));
    let builder = UiBuilder::new().accessibility_role(Role::Tree);
    let mut intents = ui
        .scope_builder(builder, |ui| {
            // Labels wider than the view scroll sideways, as the columns of a table; the tree
            // scrolls its rows itself. The whole view, not shrunk to the rows: the scroll bar stays
            // at the bottom of the view.
            egui::ScrollArea::horizontal()
                .auto_shrink(false)
                .show(ui, |ui| draw_tree(ui, tree, texts, actions, band_clicked))
                .inner
        })
        .inner;
    // After those of the rows, which are the rows drawn before the filter or a fold.
    intents.extend(band);
    RowsDrawn {
        intents,
        least_bottom,
    }
}

/// Draws the buttons and the filter that the tree declares, above its rows and outside the node
/// `Tree`: those that unfold and fold, then the filter on the left, "Follow selection" on the right.
/// Nothing if it declares none.
fn draw_band(ui: &mut egui::Ui, tree: TreeRef<'_>, texts: &UiTexts) -> Vec<TreeIntent> {
    let mut intents = Vec::new();
    let folding = [
        tree.has_expand_all().then_some((
            icon::EXPAND_ALL_URI,
            &texts.expand_all,
            TreeIntent::ExpandAll,
        )),
        tree.has_collapse_all().then_some((
            icon::COLLAPSE_ALL_URI,
            &texts.collapse_all,
            TreeIntent::CollapseAll,
        )),
    ];
    let has_button = tree.follow().is_some() || folding.iter().any(Option::is_some);
    if !has_button && tree.filter().is_none() {
        return intents;
    }
    // A panel of the view, as the banner of a form: the rows below get exactly the height left,
    // and scroll to a row within it.
    egui::Panel::top(("tree_band", tree.id()))
        .resizable(false)
        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 2)))
        .show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(active) = tree.follow()
                    && rows::draw_follow_button(ui, active, texts)
                {
                    intents.push(TreeIntent::ToggleFollow);
                }
                ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
                    for (uri, name, intent) in folding.into_iter().flatten() {
                        // Without frame until hovered, as the button on the right.
                        let button =
                            egui::Button::new(icon::builtin(uri)).frame_when_inactive(false);
                        let response = ui.add(button).on_hover_text(name).accessible_name(name);
                        if response.clicked() {
                            intents.push(intent);
                        }
                    }
                    if let Some(filter) = tree.filter() {
                        let changed = rows::draw_band_filter(ui, filter, texts);
                        intents.extend(changed.map(TreeIntent::SetFilter));
                    }
                });
            });
        });
    intents
}

/// Draws the rows. After a click on the band (`band_clicked`), they take the focus: the arrows
/// still move in them.
fn draw_tree(
    ui: &mut egui::Ui,
    tree: TreeRef<'_>,
    texts: &UiTexts,
    actions: &mut ViewActions<'_>,
    band_clicked: bool,
) -> Vec<TreeIntent> {
    let id = scope::id(ui.ctx(), ("tree", tree.id()));
    let scroll_to = rows::scroll_target(ui, id, tree.cursor_moves(), || tree.cursor_row());

    // The keyboard: the tree has the focus after a click on one of its rows, and keeps the four
    // arrows.
    let focus_id = rows::focus_id(id);
    let mut intents = Vec::new();
    let arrows = rows::read_arrows(ui, focus_id, Arrows::All);
    // Given after the intents of the rows: an arrow may fold a node, and the rows of the clicks
    // of this frame are those drawn before the fold.
    let key_intents: Vec<TreeIntent> = [
        (arrows.down, TreeIntent::SelectNext),
        (arrows.up, TreeIntent::SelectPrevious),
        (arrows.left, TreeIntent::CollapseOrParent),
        (arrows.right, TreeIntent::ExpandOrFirstChild),
    ]
    .into_iter()
    .filter_map(|(pressed, intent)| pressed.then_some(intent))
    .collect();
    // Read before the table borrows `ui`: Ctrl (Cmd on a Mac) and Shift of a click on a row.
    let modifiers = ui.input(|i| i.modifiers);
    let mut clicked = band_clicked;

    let builder = TableBuilder::new(ui)
        .id_salt(id)
        .sense(Sense::click())
        // The height of the view, however low: by default, the rows would go below it.
        .min_scrolled_height(0.0);
    let node = |row| tree.node(row);
    draw_node_rows(builder, tree.row_count(), scroll_to, texts, node, |click| {
        let NodeClick {
            row,
            toggled,
            response,
        } = click;
        if toggled {
            intents.push(TreeIntent::Toggle { row });
        }
        if response.clicked() {
            clicked = true;
            intents.push(TreeIntent::ClickRow {
                row,
                toggle: modifiers.command,
                range: modifiers.shift,
            });
        }
        if response.double_clicked() {
            intents.push(TreeIntent::Toggle { row });
        }
        // The menu is computed for the selection that this right click gives.
        if actions.context_menu(response, Some(row)) {
            clicked = true;
            intents.push(TreeIntent::ContextClick { row });
        }
    });
    clicked |= actions.context_menu_below_rows(ui);
    rows::register_focus(ui, focus_id, clicked);
    intents.extend(key_intents);
    intents
}

/// What the user does on a row of a tree.
pub(crate) struct NodeClick<'a> {
    pub(crate) row: usize,
    /// The triangle was clicked: this click stays with it, and the row does not see it.
    pub(crate) toggled: bool,
    pub(crate) response: &'a egui::Response,
}

/// Draws the `count` rows of a tree in the only column of `builder`, whose place, height
/// and `sense` (that of the response of a row) the caller sets: the tree of a view, that of a content, or that of the choice dialog. `node` gives
/// the node of a row, asked for the visible rows only; `on_row` receives each row drawn. Returns the state of
/// their scrolling.
pub(crate) fn draw_node_rows(
    builder: TableBuilder<'_>,
    count: usize,
    scroll_to: Option<usize>,
    texts: &UiTexts,
    mut node: impl FnMut(usize) -> Option<NodeView>,
    mut on_row: impl FnMut(NodeClick<'_>),
) -> ScrollAreaOutput<()> {
    let mut builder = builder
        .striped(true)
        .cell_layout(Layout::left_to_right(egui::Align::Center))
        // Not clipped: the column is at least as wide as the widest row drawn in the previous
        // frame (the visible rows), and the horizontal scroll area shows the rest.
        .column(Column::remainder().clip(false));
    if let Some(row) = scroll_to {
        // `None`: just enough to show the row.
        builder = builder.scroll_to_row(row, None);
    }
    builder.body(|body| {
        body.rows(ROW_HEIGHT, count, |mut row| {
            let index = row.index();
            // Without a cell, `row.response()` below would panic.
            let Some(node) = node(index) else {
                return;
            };
            // Before the cell: the highlighting applies to the cells added after it.
            row.set_selected(node.selected);
            let mut toggled = false;
            row.col(|ui| toggled = draw_node(ui, &node, texts));
            on_row(NodeClick {
                row: index,
                toggled,
                response: &row.response(),
            });
        });
    })
}

/// The cell of a row of a tree: the indent, the triangle or its empty place, the icon, the label.
/// `true` if the triangle was clicked.
fn draw_node(ui: &mut egui::Ui, node: &NodeView, texts: &UiTexts) -> bool {
    ui.add_space(node.depth as f32 * INDENT);
    let size = egui::vec2(TRIANGLE_WIDTH, ROW_HEIGHT);
    let mut toggled = false;
    if node.expandable {
        let (glyph, name) = if node.expanded {
            (UNFOLDED, &texts.tree_collapse)
        } else {
            (FOLDED, &texts.tree_expand)
        };
        // Without text: named for the accessibility (and found so by the tests).
        let button = ui
            .add(egui::Button::new(glyph).frame(false).min_size(size))
            .accessible_name(name);
        toggled = button.clicked();
    } else {
        ui.allocate_exact_size(size, Sense::hover());
    }
    // The icon of the object and its decorations, if it has any: no room kept otherwise.
    if let Some(icon) = &node.icon {
        crate::icon::draw(ui, icon, node.marked);
    }
    // Not selectable: a selectable label would take the click from the row. Neither cut nor
    // wrapped: its whole width widens the column.
    ui.add(
        egui::Label::new(label_text(ui, &node.label))
            .extend()
            .selectable(false),
    );
    toggled
}

/// The text of a label, whose parts in italics are slanted by egui: they need no other font.
/// Their colour is that of the row, as for a plain text.
fn label_text(ui: &egui::Ui, label: &ObjectLabel) -> WidgetText {
    if !label.has_italics() {
        return label.text().into();
    }
    let mut job = LayoutJob::default();
    for (part, italic) in label.parts() {
        let mut text = RichText::new(part);
        if italic {
            text = text.italics();
        }
        text.append_to(
            &mut job,
            ui.style(),
            FontSelection::Default,
            ui.text_valign(),
        );
    }
    job.into()
}

#[cfg(test)]
mod tests;
