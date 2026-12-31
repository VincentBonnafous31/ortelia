//! The chart view, drawn by `egui_plot`: the lines, the bands of the gaps and the axes that the
//! presentation gives, and the measurement under the pointer. The gestures go back to the
//! presentation as intents: those of `egui_plot` are off, for they act on both axes and keep the
//! bounds of the plot out of the presentation.

use egui::{Color32, Pos2, Rect, Role, Stroke, Theme, Tooltip, Vec2, WidgetInfo};
use egui_plot::{GridMark, Line, Plot, PlotPoint, PlotPoints, PlotTransform, Points, Span};
use ortelia_presentation::{ChartIntent, ChartRef, Interval, Reading, Tick};

use crate::form::text_width;
use crate::scope;

/// The color of the line, told from the background in both themes, whatever the color vision.
const LINE_LIGHT: Color32 = Color32::from_rgb(0x25, 0x7d, 0xe0);
const LINE_DARK: Color32 = Color32::from_rgb(0x33, 0x8c, 0xed);

const LINE_WIDTH: f32 = 2.0;
/// The radius of a marker, and of the one under the pointer.
const MARKER_RADIUS: f32 = 3.0;
const POINTED_RADIUS: f32 = 5.0;

/// The least room of the values beside the plot, for the time written under its left edge.
const VALUE_ROOM: f32 = 36.0;
/// The distance from the pointer to the measurement written beside it.
const POINTER_GAP: f32 = 14.0;

/// How strong the text color is in the grid, and in the band of a gap.
const GRID_STRENGTH: f32 = 0.15;
const GAP_STRENGTH: f32 = 0.1;

/// The turn of the wheel, in points, that shows a period `e` times shorter: a notch is about 50
/// points.
const WHEEL_ROOM: f32 = 200.0;

/// Draws the chart of the view `view`. Gives what the user asked.
pub(crate) fn draw_chart_view(
    ui: &mut egui::Ui,
    view: &str,
    chart: ChartRef<'_>,
) -> Vec<ChartIntent> {
    if chart.is_empty() {
        ui.weak(chart.no_value());
        return Vec::new();
    }
    ui.horizontal_wrapped(|ui| {
        ui.strong(chart.title());
        ui.weak(chart.period());
    });
    let room = ui.available_size();
    let Some(drawn) = chart.plot(room.x, room.y) else {
        return Vec::new();
    };
    let color = match ui.theme() {
        Theme::Light => LINE_LIGHT,
        Theme::Dark => LINE_DARK,
    };
    let text_color = ui.visuals().text_color();
    let (time, values) = (drawn.time, drawn.values);
    let times = whole_texts(ui, drawn.time_ticks, time, room.x);
    let plot = Plot::new("chart")
        .id(scope::id(ui.ctx(), ("chart", view)))
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .allow_axis_zoom_drag(false)
        .allow_double_click_reset(false)
        .show_crosshair(false)
        .label_formatter(|_| None)
        .grid_color(text_color.gamma_multiply(GRID_STRENGTH))
        .x_grid_spacer(|_| marks(&times, time))
        .y_grid_spacer(|_| marks(&drawn.value_ticks, values))
        .y_axis_min_width(VALUE_ROOM)
        .x_axis_formatter(|mark, _| text_at(&times, mark))
        .y_axis_formatter(|mark, _| text_at(&drawn.value_ticks, mark));
    let shown = plot.show(ui, |plot| {
        plot.set_plot_bounds_x(time.from..=time.to);
        plot.set_plot_bounds_y(values.from..=values.to);
        for gap in &drawn.gaps {
            let band = Span::new("", gap.from..=gap.to)
                .fill(text_color.gamma_multiply(GAP_STRENGTH))
                .border_width(0.0);
            plot.span(band);
        }
        for line in drawn.lines {
            let line = Line::new("", PlotPoints::new(line))
                .color(color)
                .width(LINE_WIDTH);
            plot.line(line.allow_hover(false));
        }
        if !drawn.markers.is_empty() {
            let markers = Points::new("", PlotPoints::new(drawn.markers))
                .color(color)
                .radius(MARKER_RADIUS);
            plot.points(markers.allow_hover(false));
        }
    });
    let response = shown.response;
    response.widget_info(|| WidgetInfo::labeled(Role::GraphicsDocument, true, chart.name()));
    if let Some(pointer) = response.hover_pos().filter(|_| !response.dragged()) {
        let time = shown.transform.value_from_position(pointer).x;
        if let Some(reading) = chart.reading(time) {
            draw_reading(ui, &response, &shown.transform, &reading, color);
        }
    }
    gestures(ui, &response, &shown.transform)
}

/// The graduations `ticks` of the time, for a plot about `width` wide that shows `shown`: without the
/// text of those too near the right edge, which would cut it.
fn whole_texts(ui: &egui::Ui, mut ticks: Vec<Tick>, shown: Interval, width: f32) -> Vec<Tick> {
    for tick in &mut ticks {
        let after = (shown.to - tick.at) / shown.length() * f64::from(width);
        if f64::from(text_width(ui, &tick.text) / 2.0) > after {
            tick.text.clear();
        }
    }
    ticks
}

/// The graduations `ticks` of an axis that shows `shown`, for `egui_plot`: as strong as one another,
/// for it fades those that are near.
fn marks(ticks: &[Tick], shown: Interval) -> Vec<GridMark> {
    (ticks.iter())
        .map(|tick| GridMark {
            value: tick.at,
            step_size: 10.0 * shown.length(),
        })
        .collect()
}

/// The text of the graduation `mark`, one of `ticks`.
fn text_at(ticks: &[Tick], mark: GridMark) -> String {
    let tick = ticks.iter().find(|tick| tick.at == mark.value);
    tick.map(|tick| tick.text.clone()).unwrap_or_default()
}

/// Marks the measurement that `reading` tells, and writes it beside the pointer.
fn draw_reading(
    ui: &egui::Ui,
    response: &egui::Response,
    transform: &PlotTransform,
    reading: &Reading,
    color: Color32,
) {
    if let Some(at) = reading.at {
        let place = transform.position_from_point(&PlotPoint::from(at));
        draw_pointed(ui, *transform.frame(), place, color);
    }
    // At once, and while the pointer moves: a usual tooltip waits for it to stop.
    let tooltip = Tooltip::for_widget(response).at_pointer().gap(POINTER_GAP);
    tooltip.show(|ui| {
        ui.strong(&reading.value);
        ui.label(&reading.time);
    });
}

/// The measurement under the pointer: a vertical line through the plot, and a marker told from the
/// line that it is on.
fn draw_pointed(ui: &egui::Ui, frame: Rect, place: Pos2, color: Color32) {
    let painter = ui.painter().with_clip_rect(frame);
    let line = Stroke::new(1.0, ui.visuals().weak_text_color());
    painter.vline(place.x, frame.y_range(), line);
    let ring = Stroke::new(LINE_WIDTH, ui.visuals().extreme_bg_color);
    painter.circle(place, POINTED_RADIUS, color, ring);
}

/// What the gestures of this frame ask: the wheel, a drag, a double click.
fn gestures(
    ui: &egui::Ui,
    response: &egui::Response,
    transform: &PlotTransform,
) -> Vec<ChartIntent> {
    let mut intents = Vec::new();
    if let Some(pointer) = response.hover_pos() {
        // A pinch, or the wheel with Ctrl, is a zoom already.
        let (Vec2 { y: turn, .. }, pinch) =
            ui.input(|input| (input.smooth_scroll_delta, input.zoom_delta()));
        let factor = f64::from(pinch) * f64::from(turn / WHEEL_ROOM).exp();
        if factor != 1.0 {
            let around = transform.value_from_position(pointer).x;
            intents.push(ChartIntent::Zoom { around, factor });
        }
    }
    let drag = response.drag_delta().x;
    if response.dragged_by(egui::PointerButton::Primary) && drag != 0.0 {
        // The instant held follows the pointer.
        let by = -f64::from(drag) * transform.dvalue_dpos()[0];
        intents.push(ChartIntent::Move { by });
    }
    if response.double_clicked() {
        intents.push(ChartIntent::ShowAll);
    }
    intents
}

#[cfg(test)]
pub(crate) mod tests;
