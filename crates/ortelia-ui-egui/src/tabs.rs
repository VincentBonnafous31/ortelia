//! The titles of tabs, those of a form, of the image dialog and of the window: one after another,
//! on as many lines as the width asks. The presentation tells which one is current, and which
//! marks and which intents they have; what the current one holds is drawn by the caller.

use egui::{Atoms, Image, IntoAtoms, Role, Vec2, WidgetInfo};
use ortelia_presentation::Severity;

use crate::icon;

/// The side of the mark of the problems of a tab, in points.
const MARK_SIZE: f32 = 12.0;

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
    ui.horizontal_wrapped(|ui| {
        for (rank, title) in titles.into_iter().enumerate() {
            let selected = rank == current;
            let mark = title.problems.as_ref().map(|(severity, _)| *severity);
            let response = draw_title(ui, title.text, mark, selected);
            if response.clicked() && !selected {
                clicked = Some(rank);
            }
            if let Some((_, messages)) = title.problems {
                response.on_hover_text(messages);
            }
        }
    });
    clicked
}

/// Draws the title `text` of one tab, with its mark.
pub(crate) fn draw_title(
    ui: &mut egui::Ui,
    text: &str,
    mark: Option<Severity>,
    selected: bool,
) -> egui::Response {
    let response = ui.selectable_label(selected, atoms(text, mark));
    let info = || WidgetInfo::selected(Role::Tab, ui.is_enabled(), selected, text);
    response.widget_info(info);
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

fn atoms(text: &str, mark: Option<Severity>) -> Atoms<'_> {
    match mark {
        Some(severity) => {
            let mark = Image::new(icon::mark_uri(severity));
            (text, mark.fit_to_exact_size(Vec2::splat(MARK_SIZE))).into_atoms()
        }
        None => text.into_atoms(),
    }
}
