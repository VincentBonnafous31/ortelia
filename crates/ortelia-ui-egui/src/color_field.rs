//! A colour field: the swatch before its text, the palette that the swatch opens over the window,
//! and, unfolded in it, the square and the bar that give any other colour (specification
//! `color-field`).
//!
//! The presentation gives the colour of the field, the palette and its names. What is kept here is
//! the state of a popup, as for a drop-down list: whether it is open, whether the other colours are
//! unfolded, and where their cursors are. The colour picker of egui is not used: its texts are
//! written in English in the library.

use egui::ecolor::{hsv_from_rgb, rgb_from_hsv};
use egui::emath::GuiRounding as _;
use egui::{
    Button, Color32, CornerRadius, Direction, Id, Painter, Popup, PopupCloseBehavior, Rect,
    RectAlign, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, Visuals, WidgetInfo,
    lerp, pos2, remap_clamp, vec2,
};
use ortelia_presentation::{Color, FieldCell, FormRef, Intent, UiTexts};

use crate::cell_style::color32;
use crate::{calendar, icon};

/// The side of a colour of the palette, and the space around it, where its frame is drawn when it
/// is the one chosen.
const SWATCH: f32 = 20.0;
const SWATCH_MARGIN: f32 = 3.0;
/// The side of the swatch of a cell of a table, and the space after it.
const CELL_SWATCH: f32 = 12.0;
const CELL_GAP: f32 = 5.0;
/// The width that the swatch of a cell adds to its text.
pub(crate) const CELL_ROOM: f32 = CELL_SWATCH + CELL_GAP;

/// The height of the square of the shades, and of the bar of the hues.
const SHADES_HEIGHT: f32 = 130.0;
const HUES_HEIGHT: f32 = 18.0;
/// The radius of the cursor of the square.
const CURSOR: f32 = 5.0;

/// A hue, a saturation and a value, from 0 to 1. Red, the hue 0, comes back at 1.
type Hsv = [f32; 3];

/// The state of a palette open.
#[derive(Debug, Clone, Copy, Default)]
struct Opened {
    /// `true`: the other colours are unfolded.
    others: bool,
    /// The hue, the saturation and the value of the cursors. The hue of a grey is lost in its
    /// colour: it is read here as long as the field has the colour that they gave.
    cursors: Option<Hsv>,
    /// `true`: a cursor moved gave a colour, and is not released yet.
    moving: bool,
}

/// Draws the button of the colour field `field`, of sense `sense`: its swatch, then its palette, if it
/// is open; gives the button, and the intents of the user.
pub(crate) fn draw(
    ui: &mut Ui,
    form: FormRef<'_>,
    field: &FieldCell,
    sense: Sense,
    texts: &UiTexts,
) -> (Response, Vec<Intent>) {
    let size = vec2(calendar::button_width(ui), ui.spacing().interact_size.y);
    let button = ui.add(Button::new("").min_size(size).sense(sense));
    let button = icon::named(button, &texts.color_open);
    let inside = button.rect.shrink2(ui.spacing().button_padding);
    // The button of a field that cannot be edited is greyed, not its colour.
    let mut painter = ui.painter().clone();
    painter.set_opacity(1.0);
    paint_swatch(&painter, ui.visuals(), inside, form.color(field));

    let id = Popup::default_response_id(&button);
    let mut intents = Vec::new();
    let popup = Popup::from_toggle_button_response(&button)
        .align(RectAlign::BOTTOM_START)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let shown = popup.show(|ui| intents = draw_palette(ui, id, form, field, texts));
    if shown.is_none()
        && let Some(opened) = ui.data_mut(|data| data.remove_temp::<Opened>(id))
        && opened.moving
    {
        // Closed by Escape while a cursor was held.
        intents.push(form.commit_intent(field));
    }
    (button, intents)
}

/// Draws the palette open: its colours, then, under them, the others; gives the intents of the user.
fn draw_palette(
    ui: &mut Ui,
    id: Id,
    form: FormRef<'_>,
    field: &FieldCell,
    texts: &UiTexts,
) -> Vec<Intent> {
    let color = form.color(field);
    let mut intents = Vec::new();
    let mut chosen = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for row in texts.palette.rows() {
            ui.horizontal(|ui| {
                for named in row {
                    let selected = color == Some(named.color);
                    if draw_choice(ui, &named.name, named.color, selected) {
                        chosen = Some(Some(named.color));
                    }
                }
            });
        }
    });
    let mut opened: Opened = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.toggle_value(&mut opened.others, &texts.color_other);
        let none = ui.add_enabled(form.has_value(field), Button::new(&texts.color_none));
        if none.clicked() {
            chosen = Some(None);
        }
    });
    if let Some(color) = chosen {
        intents.push(form.color_intent(field, color));
        ui.close();
    } else if opened.others
        && let Some(cursors) = draw_others(ui, color, opened.cursors, texts)
    {
        opened.cursors = Some(cursors);
        // A cursor held still, or moved in the black, changes nothing.
        let given = color_of(cursors);
        if Some(given) != color {
            intents.push(form.color_moved_intent(field, given));
            opened.moving = true;
        }
    }
    if opened.moving && !ui.input(|input| input.pointer.primary_down()) {
        // The colour counts, as a text whose field is left.
        intents.push(form.commit_intent(field));
        opened.moving = false;
    }
    ui.data_mut(|data| data.insert_temp(id, opened));
    intents
}

/// Draws a colour offered, framed if it is the one chosen; `true` if it is clicked.
pub(crate) fn draw_choice(ui: &mut Ui, name: &str, color: Color, selected: bool) -> bool {
    let size = Vec2::splat(SWATCH + 2.0 * SWATCH_MARGIN);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, name));
    let inside = rect.shrink(SWATCH_MARGIN);
    paint_swatch(ui.painter(), ui.visuals(), inside, Some(color));
    let frame = if selected {
        Stroke::new(2.0, ui.visuals().strong_text_color())
    } else if response.hovered() || response.has_focus() {
        ui.style().interact(&response).bg_stroke
    } else {
        Stroke::NONE
    };
    let radius = ui.visuals().widgets.inactive.corner_radius;
    (ui.painter()).rect_stroke(rect, radius, frame, StrokeKind::Inside);
    response.on_hover_text(name).clicked()
}

/// Draws the swatch of the cell of a table, before its text.
pub(crate) fn draw_in_cell(ui: &mut Ui, color: Color) {
    ui.spacing_mut().item_spacing.x = CELL_GAP;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(CELL_SWATCH), Sense::hover());
    paint_swatch(ui.painter(), ui.visuals(), rect, Some(color));
}

/// Paints a swatch, with an edge that shows a colour near that of what is behind it; without
/// colour, it is empty and crossed.
fn paint_swatch(painter: &Painter, visuals: &Visuals, rect: Rect, color: Option<Color>) {
    let rect = rect.round_to_pixels(painter.pixels_per_point());
    let radius = CornerRadius::same(2);
    let edge = Stroke::new(1.0, visuals.weak_text_color());
    match color {
        Some(color) => {
            painter.rect_filled(rect, radius, color32(color));
        }
        None => {
            painter.line_segment([rect.left_bottom(), rect.right_top()], edge);
        }
    }
    painter.rect_stroke(rect, radius, edge, StrokeKind::Inside);
}

/// Draws the square and the bar of the other colours, their cursors at `color`, or at `cursors` if
/// they gave it; gives the place of the cursors once moved.
fn draw_others(
    ui: &mut Ui,
    color: Option<Color>,
    cursors: Option<Hsv>,
    texts: &UiTexts,
) -> Option<Hsv> {
    let kept = cursors.filter(|&cursors| Some(color_of(cursors)) == color);
    // Without colour, a hue gives its pure colour: the white would give white for all of them.
    let start = || color.map_or([0.0, 1.0, 1.0], hsv_of);
    let [mut hue, mut saturation, mut value] = kept.unwrap_or_else(start);
    let width = ui.min_rect().width();
    let sense = Sense::click_and_drag();

    let (rect, shades) = ui.allocate_exact_size(vec2(width, SHADES_HEIGHT), sense);
    shades
        .widget_info(|| WidgetInfo::labeled(Role::ColorWell, ui.is_enabled(), &texts.color_shade));
    let mut moved = false;
    if let Some(at) = shades.interact_pointer_pos() {
        saturation = remap_clamp(at.x, rect.x_range(), 0.0..=1.0);
        value = remap_clamp(at.y, rect.bottom()..=rect.top(), 0.0..=1.0);
        moved = true;
    }
    ui.add_space(ui.spacing().item_spacing.y);
    let (bar, hues) = ui.allocate_exact_size(vec2(width, HUES_HEIGHT), sense);
    hues.widget_info(|| WidgetInfo::slider(ui.is_enabled(), f64::from(hue), &texts.color_hue));
    if let Some(at) = hues.interact_pointer_pos() {
        hue = remap_clamp(at.x, bar.x_range(), 0.0..=1.0);
        moved = true;
    }

    let painter = ui.painter();
    let pure = |hue: f32| color32(color_of([hue, 1.0, 1.0]));
    // From white to the hue, then, over it, down to black.
    let across = [Color32::WHITE, pure(hue)];
    painter.add(Shape::gradient_rect(rect, Direction::LeftToRight, across));
    let down = [Color32::TRANSPARENT, Color32::BLACK];
    painter.add(Shape::gradient_rect(rect, Direction::TopDown, down));
    // Between two of its six main hues, a colour is a mean of both.
    let sixth = |step: u8| f32::from(step) / 6.0;
    for (from, to) in (0..6).map(|step| (sixth(step), sixth(step + 1))) {
        let x = lerp(bar.x_range(), from)..=lerp(bar.x_range(), to);
        let part = Rect::from_x_y_ranges(x, bar.y_range());
        let colors = [pure(from), pure(to)];
        painter.add(Shape::gradient_rect(part, Direction::LeftToRight, colors));
    }

    let at = pos2(
        lerp(rect.x_range(), saturation),
        lerp(rect.bottom()..=rect.top(), value),
    );
    let under = color_of([hue, saturation, value]);
    let contrast = |color: Color| Stroke::new(2.0, color32(color.readable_text()));
    painter.circle(at, CURSOR, color32(under), contrast(under));
    let x = lerp(bar.x_range(), hue);
    painter.vline(x, bar.y_range(), contrast(color_of([hue, 1.0, 1.0])));

    shades.on_hover_text(&texts.color_shade);
    hues.on_hover_text(&texts.color_hue);
    moved.then_some([hue, saturation, value])
}

/// The conversions of egui on the parts as they are written in the code: those of its `Hsva` go
/// through the linear light, and would change the shades.
fn hsv_of(Color(parts): Color) -> Hsv {
    let (hue, saturation, value) = hsv_from_rgb(parts.map(|part| f32::from(part) / 255.0));
    [hue, saturation, value]
}

fn color_of([hue, saturation, value]: Hsv) -> Color {
    // Between 0 and 255, once rounded.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |part: f32| (part * 255.0).round() as u8;
    Color(rgb_from_hsv((hue, saturation, value)).map(byte))
}

#[cfg(test)]
mod tests;
