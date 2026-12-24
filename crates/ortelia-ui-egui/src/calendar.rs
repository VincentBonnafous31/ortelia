//! The calendar of a date field: a button next to the text of the field, and the calendar it
//! opens, over the window.
//!
//! The presentation holds everything: whether the calendar is open, the month shown, its weeks,
//! and the intents of its buttons (`CalendarViewModel`). The calendar of egui_extras is not
//! used: its texts are written in English in the library, and it keeps its state in the memory
//! of egui. Here, the popup of egui only draws what the presentation describes, and says when
//! the user closed it (Escape, a click outside).

use egui::{Popup, PopupCloseBehavior, RectAlign};
use ortelia_presentation::{CalendarViewModel, FieldCell, FormRef, Intent, UiTexts};

/// The glyph of the button that opens the calendar, in the emoji font of egui.
const CALENDAR_GLYPH: &str = "📆";

/// The width of the button of the calendar, to leave room for it next to the text.
pub(crate) fn button_width(ui: &egui::Ui) -> f32 {
    ui.spacing().interact_size.y + 2.0 * ui.spacing().button_padding.x
}

/// Draws the button of the calendar of `field`, of sense `sense`, then the calendar if it is
/// open; gives the intents of the user.
pub(crate) fn draw(
    ui: &mut egui::Ui,
    form: FormRef<'_>,
    field: &FieldCell,
    sense: egui::Sense,
    texts: &UiTexts,
) -> Vec<Intent> {
    let mut intents = Vec::new();
    // Without text, the button is named for the accessibility (and found so by the tests).
    let glyph = egui::Button::new(CALENDAR_GLYPH)
        .min_size(egui::vec2(button_width(ui), 0.0))
        .sense(sense);
    let button = ui.add(glyph).accessible_name(&texts.calendar);
    if button.clicked() {
        intents.push(form.calendar_button_intent(field));
    }
    let Some(calendar) = form.calendar(field) else {
        return intents;
    };
    // The open state is that of the presentation: egui sets it to false at Escape, and the
    // presentation is told.
    let mut open = true;
    // The clicks are not left to egui: a click in the list of the months or of the years, a
    // popup of its own, would count for it as a click outside, and close the calendar.
    Popup::from_response(&button)
        .open_bool(&mut open)
        .align(RectAlign::BOTTOM_START)
        .close_behavior(PopupCloseBehavior::IgnoreClicks)
        .show(|ui| intents.extend(draw_calendar(ui, &calendar, texts)));
    // A click on the button closes the calendar too: its intent already says so.
    if (!open || clicked_outside(ui.ctx(), button.rect)) && !button.clicked() {
        intents.push(calendar.close_intent());
    }
    intents
}

/// `true` if the pointer clicked out of the button `button` and of every popup: on the window
/// itself, whose layers are below those of the popups (the calendar, its open lists).
fn clicked_outside(ctx: &egui::Context, button: egui::Rect) -> bool {
    let click = ctx.input(|i| {
        i.pointer
            .any_click()
            .then(|| i.pointer.interact_pos())
            .flatten()
    });
    click.is_some_and(|pos| {
        !button.contains(pos)
            && ctx
                .layer_id_at(pos)
                .is_none_or(|layer| layer.order < egui::Order::Foreground)
    })
}

/// Draws the calendar: the month and the year, with the buttons of the neighbour months, then
/// the days in weeks, under the names of the days.
fn draw_calendar(ui: &mut egui::Ui, calendar: &CalendarViewModel, texts: &UiTexts) -> Vec<Intent> {
    let mut intents = Vec::new();
    ui.horizontal(|ui| {
        let previous = ui
            .add_enabled(calendar.previous.is_some(), egui::Button::new("⏴"))
            .accessible_name(&texts.previous_month);
        if previous.clicked() {
            intents.extend(calendar.previous.clone());
        }
        let month = usize::try_from(calendar.month - 1).unwrap_or(0);
        egui::ComboBox::from_id_salt("calendar_month")
            .selected_text(calendar.month_names[month])
            .show_ui(ui, |ui| {
                for (index, name) in calendar.month_names.iter().enumerate() {
                    if ui.selectable_label(index == month, *name).clicked() && index != month {
                        let chosen = i8::try_from(index + 1).unwrap_or(1);
                        intents.push(calendar.month_intent(chosen));
                    }
                }
            })
            .response
            .accessible_name(&texts.calendar_month);
        egui::ComboBox::from_id_salt("calendar_year")
            .selected_text(calendar.year.to_string())
            .show_ui(ui, |ui| {
                for &year in &calendar.years {
                    let shown = year == calendar.year;
                    if ui.selectable_label(shown, year.to_string()).clicked() && !shown {
                        intents.push(calendar.year_intent(year));
                    }
                }
            })
            .response
            .accessible_name(&texts.calendar_year);
        let next = ui
            .add_enabled(calendar.next.is_some(), egui::Button::new("⏵"))
            .accessible_name(&texts.next_month);
        if next.clicked() {
            intents.extend(calendar.next.clone());
        }
    });
    egui::Grid::new("calendar_days")
        .min_col_width(28.0)
        .show(ui, |ui| {
            for name in calendar.weekdays {
                ui.label(*name);
            }
            ui.end_row();
            for week in &calendar.weeks {
                for day in week {
                    match day {
                        Some(day) => {
                            let text = day.day.to_string();
                            if ui.selectable_label(day.selected, text).clicked() {
                                intents.push(calendar.day_intent(day.day));
                            }
                        }
                        None => {
                            ui.label("");
                        }
                    }
                }
                ui.end_row();
            }
        });
    intents
}
