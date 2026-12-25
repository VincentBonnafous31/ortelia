//! The drawing of the tab « Bibliothèque » of the dialog of images: the list of the themes, next
//! to the filter, then, under the cells, the colours and their field, the backgrounds, and the
//! origin of the icons, with their licences.

use egui::{
    Color32, ComboBox, Popup, PopupCloseBehavior, RichText, Role, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, Vec2, WidgetInfo, vec2,
};
use ortelia_presentation::{ImageColor, ImageLibraryRef, LibraryIntent, Severity};

use crate::form;

/// The width of the list of the themes.
const THEME_WIDTH: f32 = 200.0;
/// The side of a colour, and the space around it, where its frame is drawn when it is chosen.
const SWATCH: f32 = 20.0;
const SWATCH_MARGIN: f32 = 3.0;
/// The width of the field of the colour: a code, and a little more.
const CODE_WIDTH: f32 = 70.0;
/// The place of the texts of the licences, and their size: 80 characters are as wide as it.
const LICENCES: Vec2 = vec2(500.0, 320.0);
const LICENCE_SIZE: f32 = 10.0;

/// Draws the list of the themes; gives the one chosen.
pub(super) fn draw_themes(
    ui: &mut egui::Ui,
    library: ImageLibraryRef<'_>,
) -> Option<LibraryIntent> {
    let label = ui.label(library.theme_text());
    let current = library.themes().nth(library.theme()).unwrap_or_default();
    let mut chosen = None;
    let list = ComboBox::from_id_salt("theme")
        .width(THEME_WIDTH)
        .truncate()
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (place, theme) in library.themes().enumerate() {
                let selected = place == library.theme();
                if ui.selectable_label(selected, theme).clicked() {
                    chosen = Some(LibraryIntent::Theme(place));
                }
            }
        });
    list.response.labelled_by(label.id);
    chosen
}

/// Draws what is under the cells, from top to bottom; gives the settings changed.
pub(super) fn draw_settings(ui: &mut egui::Ui, library: ImageLibraryRef<'_>) -> Vec<LibraryIntent> {
    let mut intents = Vec::new();
    ui.horizontal(|ui| {
        let label = ui.label(library.color_text());
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (place, color) in library.colors().enumerate() {
                if draw_color(ui, color) {
                    intents.push(LibraryIntent::Color(place));
                }
            }
        });
        // The text of the presentation, edited in a copy: the change goes back as an intent.
        let mut code = library.code().to_owned();
        let field = TextEdit::singleline(&mut code)
            .id_salt("color")
            .desired_width(CODE_WIDTH);
        let mut field = ui.add(field).labelled_by(label.id);
        if field.changed() {
            intents.push(LibraryIntent::ColorCode(code));
        }
        if let Some(error) = library.code_error() {
            field = form::outlined(ui.painter(), ui.visuals(), field, Severity::Error, error);
        }
        field
    });
    ui.horizontal(|ui| {
        ui.label(library.background_text());
        for (place, (name, selected)) in library.backgrounds().enumerate() {
            if ui.radio(selected, name).clicked() {
                intents.push(LibraryIntent::Background(place));
            }
        }
    });
    draw_credits(ui, library);
    intents
}

/// Draws a colour, framed if it is the one chosen; `true` if it is clicked.
fn draw_color(ui: &mut egui::Ui, color: ImageColor<'_>) -> bool {
    let size = Vec2::splat(SWATCH + 2.0 * SWATCH_MARGIN);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        WidgetInfo::selected(
            Role::RadioButton,
            ui.is_enabled(),
            color.selected,
            color.name,
        )
    });
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let [red, green, blue] = color.rgb;
    let fill = Color32::from_rgb(red, green, blue);
    ui.painter()
        .rect_filled(rect.shrink(SWATCH_MARGIN), radius, fill);
    let frame = if color.selected {
        Stroke::new(2.0, ui.visuals().strong_text_color())
    } else if response.hovered() || response.has_focus() {
        ui.style().interact(&response).bg_stroke
    } else {
        Stroke::NONE
    };
    (ui.painter()).rect_stroke(rect, radius, frame, StrokeKind::Inside);
    response.on_hover_text(color.name).clicked()
}

/// Draws the origin of the icons, its notices in a tooltip; a click shows the licences. Not all
/// in the tooltip, which egui closes at the first turn of the wheel.
fn draw_credits(ui: &mut egui::Ui, library: ImageLibraryRef<'_>) {
    let credits = RichText::new(library.credits()).small();
    let response = ui.link(credits).on_hover_text(library.notices());
    Popup::from_toggle_button_response(&response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ScrollArea::vertical()
                .max_height(LICENCES.y)
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.set_width(LICENCES.x);
                    ui.label(
                        RichText::new(library.licences())
                            .monospace()
                            .size(LICENCE_SIZE),
                    );
                });
        });
}
