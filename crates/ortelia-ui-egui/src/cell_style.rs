//! The drawing of the style of a cell of a table, in a view or in a form (specification
//! `styles`): its background, then the colour, the font, the slope and the lines of its text.
//!
//! Drawing only: the presentation gives the style resolved ([`CellStyle`]), that of a selected row
//! without colours. A check box and an icon keep their look.

use std::sync::Arc;

use egui::emath::GuiRounding as _;
use egui::style::WidgetVisuals;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontSelection,
    Galley, Painter, RichText, Stroke, TextBuffer, TextStyle, WidgetText,
};
use ortelia_presentation::{CellStyle, Color};

/// The bold font: egui has none. It is of the family of the font of its texts, Ubuntu Light, and
/// has its heights: a bold text takes no more height than another.
const BOLD: &str = "Ubuntu-Bold";
const BOLD_FONT: &[u8] = include_bytes!("../fonts/Ubuntu-Bold.ttf");

/// The width of the line under a text, or through it.
const LINE: f32 = 1.0;

pub(crate) fn bold_family() -> FontFamily {
    FontFamily::Name(BOLD.into())
}

/// Adds the bold font to those of egui, once per context. To be called before the first text of a
/// frame, which then has it at once.
pub(crate) fn install_font(ctx: &egui::Context) {
    let note = egui::Id::unique("ortelia bold font installed");
    if ctx.data(|data| data.get_temp::<()>(note)).is_some() {
        return;
    }
    let mut fonts = FontDefinitions::default();
    let data = FontData::from_static(BOLD_FONT);
    fonts.font_data.insert(BOLD.to_owned(), Arc::new(data));
    // Then those of the other texts, for the characters that it has not.
    let mut names = vec![BOLD.to_owned()];
    names.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts.families.insert(bold_family(), names);
    ctx.set_fonts(fonts);
    ctx.data_mut(|data| data.insert_temp(note, ()));
}

pub(crate) fn color32(Color([red, green, blue]): Color) -> Color32 {
    Color32::from_rgb(red, green, blue)
}

/// The font of the texts of `style`; `None`: that of the other texts.
fn font(ui: &egui::Ui, style: &CellStyle) -> Option<FontId> {
    if style.monospace {
        Some(TextStyle::Monospace.resolve(ui.style()))
    } else if style.bold {
        let size = TextStyle::Body.resolve(ui.style()).size;
        Some(FontId::new(size, bold_family()))
    } else {
        None
    }
}

/// What `measure` gives with the font that a cell of style `style` has once drawn: a bold text, or
/// one whose characters have all the same width, is wider than another.
pub(crate) fn measured<R>(
    ui: &mut egui::Ui,
    style: &CellStyle,
    measure: impl FnOnce(&egui::Ui) -> R,
) -> R {
    let Some(font) = font(ui, style) else {
        return measure(ui);
    };
    let before = ui.style_mut().override_font_id.replace(font);
    let measured = measure(ui);
    ui.style_mut().override_font_id = before;
    measured
}

/// Prepares the cell `ui`, before its content: paints its background, and gives its widgets the
/// colour and the font of `style`. `painter`: that of the rows, for the one of a cell stops at its
/// edges.
pub(crate) fn begin(ui: &mut egui::Ui, painter: &Painter, style: &CellStyle) {
    paint_background(ui, painter, style);
    if let Some(color) = style.color {
        ui.visuals_mut().override_text_color = Some(color32(color));
    }
    if let Some(font) = font(ui, style) {
        ui.style_mut().override_font_id = Some(font);
    }
    if style.background.is_some() {
        // The text is chosen for this background, not for that of a button under the pointer; the
        // edge of the button still shows it.
        for state in widget_states(ui) {
            state.weak_bg_fill = Color32::TRANSPARENT;
        }
    }
}

/// The looks of a widget, one by state: at rest, under the pointer, pressed, open.
fn widget_states(ui: &mut egui::Ui) -> [&mut WidgetVisuals; 4] {
    let widgets = &mut ui.visuals_mut().widgets;
    [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ]
}

/// Paints the background of `style` behind the cell `ui`, whose content is not drawn yet, up to
/// the neighbouring cells, as egui_extras does for a selected row: a row is a continuous band.
pub(crate) fn paint_background(ui: &egui::Ui, painter: &Painter, style: &CellStyle) {
    if let Some(color) = style.background {
        let gap = 0.5 * ui.spacing().item_spacing;
        let rect = ui.max_rect().expand2(gap).round_ui();
        painter.rect_filled(rect, CornerRadius::ZERO, color32(color));
    }
}

/// Gives the arrow of a list the colour of its text, chosen for the background of its cell.
pub(crate) fn color_arrow(ui: &mut egui::Ui, style: &CellStyle) {
    let (Some(_), Some(color)) = (style.background, style.color) else {
        return;
    };
    for state in widget_states(ui) {
        state.fg_stroke.color = color32(color);
    }
}

/// `true` if the text has a slope or lines, which egui gives to a text, not to a widget.
fn is_formatted(style: &CellStyle) -> bool {
    style.italic || style.underline || style.strikethrough
}

/// `text` with the slope and the lines of `style`; its colour and its font are those that
/// [`begin`] gave.
pub(crate) fn text(style: &CellStyle, text: impl Into<String>) -> WidgetText {
    let text = text.into();
    if !is_formatted(style) {
        return text.into();
    }
    let mut text = RichText::new(text);
    if style.italic {
        text = text.italics();
    }
    if style.underline {
        text = text.underline();
    }
    if style.strikethrough {
        text = text.strikethrough();
    }
    text.into()
}

/// The layout of the text of a field with the slope and the lines of `style`, for
/// `TextEdit::layouter`; `None` without them: that of egui is enough. `wraps`: a field of several
/// lines.
pub(crate) fn layouter(
    style: CellStyle,
    align: Align,
    wraps: bool,
) -> Option<impl FnMut(&egui::Ui, &dyn TextBuffer, f32) -> Arc<Galley>> {
    is_formatted(&style).then_some(move |ui: &egui::Ui, text: &dyn TextBuffer, width: f32| {
        let color = (ui.visuals().override_text_color)
            .unwrap_or_else(|| ui.visuals().widgets.inactive.text_color());
        let line = |drawn: bool| match drawn {
            true => Stroke::new(LINE, color),
            false => Stroke::NONE,
        };
        let format = TextFormat {
            font_id: FontSelection::Default.resolve(ui.style()),
            color,
            italics: style.italic,
            underline: line(style.underline),
            strikethrough: line(style.strikethrough),
            ..Default::default()
        };
        let mut job = LayoutJob::single_section(text.as_str().to_owned(), format);
        job.break_on_newline = wraps;
        if wraps {
            job.wrap.max_width = width;
        }
        job.halign = align;
        // The spaces typed at the end are seen at once.
        job.keep_trailing_whitespace = true;
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    })
}

#[cfg(test)]
pub(crate) mod tests;
