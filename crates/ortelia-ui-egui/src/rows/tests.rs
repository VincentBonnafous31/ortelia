//! Tests of the drawing of the headers, shared by the tables of the views and of the forms.

use egui::{Pos2, Rect, Sense, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::*;

mod look;

const LABEL: &str = "Date d'inscription";

/// `true` if a header of `LABEL`, `extra` points wider than its text, with the indicator of a sort,
/// shows its label under the pointer: it is cut.
fn is_cut(extra: f32) -> bool {
    let mut harness = Harness::new_ui(move |ui| {
        let font = egui::TextStyle::Button.resolve(ui.style());
        let text = (ui.painter()).layout_no_wrap(LABEL.to_owned(), font, ui.visuals().text_color());
        let size = Vec2::new(text.size().x + extra, HEADER_HEIGHT);
        let rect = Rect::from_min_size(Pos2::new(10.0, 10.0), size);
        let response = ui.interact(rect, Id::unique("header"), Sense::click());
        draw_header(ui, &response, 10.0, 10.0, LABEL, Some("⏶"));
    });
    harness.hover_at(Pos2::new(30.0, 20.0));
    harness.run_steps(60);
    harness.query_all_by_label(LABEL).count() > 1
}

/// A header as wide as a table of a form makes it, its label, its margins and the room of the
/// indicator, shows its whole label; a narrower one cuts it, and shows it under the pointer.
#[test]
fn label_cut_only_without_room() {
    assert!(!is_cut(2.0 * 10.0 + 16.0));
    assert!(is_cut(10.0));
}
