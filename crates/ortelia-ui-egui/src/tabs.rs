//! The titles of tabs, those of a form, of the image dialog and of the window: one after another,
//! on as many lines as the width asks. The presentation tells which one is current, and which
//! marks and which intents they have; what the current one holds is drawn by the caller.
//!
//! Each title has an outline, on a line as wide as what the tabs hold. This line stops under the
//! current title, whose outline so opens on what it holds, as in Eclipse.

use egui::epaint::RectShape;
use egui::{
    Atoms, Color32, CornerRadius, Frame, Image, IntoAtoms, Painter, Rangef, Rect, RichText, Role,
    Sense, StrokeKind, Vec2, WidgetAtom, WidgetInfo, vec2,
};
use ortelia_presentation::Severity;

use crate::icon;

/// The side of the mark of the problems of a tab, in points.
const MARK_SIZE: f32 = 12.0;
/// The room between two titles, in points.
pub(crate) const TITLE_GAP: f32 = 4.0;
/// The room between the line under the titles and what the current one holds, in points.
const LINE_ROOM: f32 = 3.0;
/// The outline of a title, whose bottom is open.
const CORNERS: CornerRadius = CornerRadius {
    nw: 6,
    ne: 6,
    sw: 0,
    se: 0,
};

/// The title of a tab.
pub(crate) struct Title<'a> {
    pub(crate) text: &'a str,
    /// The most severe problem of the tab, and the messages of its problems, for the tooltip.
    pub(crate) problems: Option<(Severity, String)>,
}

/// Draws the titles of tabs, the one of rank `current` being that of the current tab; gives the
/// rank of another one that is clicked, or activated by the keyboard.
pub(crate) fn draw_titles<'a>(
    ui: &mut egui::Ui,
    titles: impl IntoIterator<Item = Title<'a>>,
    current: usize,
) -> Option<usize> {
    let mut clicked = None;
    let mut places: Vec<(Rect, bool)> = Vec::new();
    let across = ui.available_rect_before_wrap().x_range();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = TITLE_GAP;
        for (rank, title) in titles.into_iter().enumerate() {
            let selected = rank == current;
            let mark = title.problems.as_ref().map(|(severity, _)| *severity);
            let response = draw_title(ui, title.text, mark, selected);
            places.push((response.rect, selected));
            if response.clicked() && !selected {
                clicked = Some(rank);
            }
            if let Some((_, messages)) = title.problems {
                response.on_hover_text(messages);
            }
        }
    });
    // All the titles have the same height.
    for line in places.chunk_by(|(a, _), (b, _)| (a.bottom() - b.bottom()).abs() < 1.0) {
        let current = line.iter().find(|(_, selected)| *selected);
        let current = current.map(|(place, _)| place.x_range());
        draw_line(ui.painter(), across, line[0].0.bottom(), current);
    }
    ui.add_space(LINE_ROOM);
    clicked
}

/// Draws the line under titles, whose bottom is at `bottom`, across `across`: it stops at the
/// current one, whose sides are `current`, if it is among them and in sight.
pub(crate) fn draw_line(painter: &Painter, across: Rangef, bottom: f32, current: Option<Rangef>) {
    let stroke = painter.ctx().global_style().visuals.selection.stroke;
    let y = bottom - stroke.width / 2.0;
    let Some(current) = current else {
        painter.hline(across, y, stroke);
        return;
    };
    for side in [
        Rangef::new(across.min, current.min),
        Rangef::new(current.max, across.max),
    ] {
        if side.span() > 0.0 {
            painter.hline(side, y, stroke);
        }
    }
}

/// Draws the title `text` of one tab, with its mark and its outline; the line under it is drawn
/// by [`draw_line`].
pub(crate) fn draw_title(
    ui: &mut egui::Ui,
    text: &str,
    mark: Option<Severity>,
    selected: bool,
) -> egui::Response {
    let shown = match selected {
        true => RichText::new(text).strong(),
        false => RichText::new(text).color(ui.visuals().text_color()),
    };
    // As large as a button, whose outline would be closed: ours is drawn before the text, once the
    // state of the title is known.
    let spacing = ui.spacing();
    let title = WidgetAtom::new(atoms(shown, mark))
        .sense(Sense::click())
        .frame(Frame::new().inner_margin(spacing.button_padding))
        .min_size(vec2(0.0, spacing.interact_size.y))
        .allocate(ui);
    let response = title.response.clone();
    let info = || WidgetInfo::selected(Role::Tab, ui.is_enabled(), selected, text);
    response.widget_info(info);
    if !ui.is_rect_visible(response.rect) {
        return response;
    }

    let visuals = ui.visuals();
    let state = ui.style().interact(&response);
    let (focused, hovered) = (response.has_focus(), response.hovered());
    let fill = if focused || hovered {
        state.weak_bg_fill
    } else if selected {
        // That of what it holds.
        visuals.panel_fill
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if focused {
        // Thicker, for the color of the current one is close to it.
        state.fg_stroke
    } else if selected {
        visuals.selection.stroke
    } else if hovered {
        state.bg_stroke
    } else {
        visuals.widgets.noninteractive.bg_stroke
    };
    let place = response.rect;
    // Its lower side is below what is drawn.
    let lowered = place.with_max_y(place.bottom() + 2.0 * stroke.width);
    let outline = RectShape::new(lowered, CORNERS, fill, stroke, StrokeKind::Inside);
    ui.painter()
        .with_clip_rect(place.intersect(ui.clip_rect()))
        .add(outline);
    title.paint(ui);
    response
}

/// The width that the title `text` asks, with its mark.
pub(crate) fn title_width(ui: &egui::Ui, text: &str) -> f32 {
    let spacing = ui.spacing();
    crate::form::text_width(ui, text)
        + MARK_SIZE
        + spacing.icon_spacing
        + 2.0 * spacing.button_padding.x
}

fn atoms<'a>(text: RichText, mark: Option<Severity>) -> Atoms<'a> {
    match mark {
        Some(severity) => {
            let mark = Image::new(icon::mark_uri(severity));
            (text, mark.fit_to_exact_size(Vec2::splat(MARK_SIZE))).into_atoms()
        }
        None => text.into_atoms(),
    }
}

#[cfg(test)]
pub(crate) mod tests;
