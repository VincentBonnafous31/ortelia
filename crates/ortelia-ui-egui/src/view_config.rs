//! The band of a view in design mode, and its configuration, drawn in the place of the view
//! (specification `view-configuration`).
//!
//! Drawing only: the settings, their choices, what is refused and why come from the
//! presentation, and each interaction gives one intent.

use egui::{
    Align, Button, ComboBox, Frame, Layout, Margin, Response, RichText, Role, Sense, UiBuilder,
};
use ortelia_presentation::{
    ActionLine, ActionPlace, Choices, DataFile, FileSetting, Intent, UiTexts, ViewBand,
    ViewConfigIntent, ViewConfigRef, ViewConfigTexts,
};

use crate::icon;

/// The widest a list or a field: beyond, a wide view would stretch them for nothing.
const MAX_WIDTH: f32 = 360.0;
/// The room of the frame of a field that has the focus, which the scroll area would cut.
const MARGIN: i8 = 4;
/// The room of the boxes of the actions, on the right of their names.
const BOXES_ROOM: f32 = 130.0;

/// Draws the band of the view `view` at the top of `ui`: its name and the button that turns it
/// over, in a node of role `TitleBar`, where the tests find them. Gives the response of the band,
/// which senses `sense` around the button.
pub(crate) fn draw_band(
    ui: &mut egui::Ui,
    view: &str,
    band: &ViewBand<'_>,
    sense: Sense,
    intents: &mut Vec<Intent>,
) -> Response {
    egui::Panel::top(("view_band", view))
        .resizable(false)
        .frame(Frame::new().inner_margin(Margin {
            bottom: 4,
            ..Margin::ZERO
        }))
        .show(ui, |ui| {
            let builder = UiBuilder::new()
                .accessibility_role(Role::TitleBar)
                .sense(sense);
            let band = ui.scope_builder(builder, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let image = icon::builtin(icon::CONFIGURE_URI);
                    let button = ui
                        .add(Button::selectable(band.is_flipped, image))
                        .on_hover_text(band.button)
                        .accessible_name(band.button);
                    if button.clicked() {
                        intents.push(Intent::view_config(view, ViewConfigIntent::Flip));
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let title = RichText::new(&band.title).strong();
                        ui.add(egui::Label::new(title).selectable(false).truncate());
                    });
                });
            });
            band.response
        })
        .inner
}

/// Draws the configuration of the view `view` in what is left of `ui`.
pub(crate) fn draw_config(
    ui: &mut egui::Ui,
    view: &str,
    config: ViewConfigRef<'_>,
    texts: &UiTexts,
    intents: &mut Vec<Intent>,
) {
    let mut chosen = Vec::new();
    egui::Panel::bottom(("view_config_buttons", view))
        .resizable(false)
        .frame(Frame::new().inner_margin(Margin {
            top: 4,
            ..Margin::ZERO
        }))
        .show(ui, |ui| draw_end(ui, config, texts, &mut chosen));
    let builder = UiBuilder::new().accessibility_role(Role::Form);
    ui.scope_builder(builder, |ui| {
        egui::ScrollArea::vertical()
            .id_salt(("view_config", view))
            .auto_shrink(false)
            .show(ui, |ui| {
                Frame::new()
                    .inner_margin(Margin::same(MARGIN))
                    .show(ui, |ui| draw_settings(ui, config, texts, &mut chosen));
            });
    });
    intents.extend((chosen.into_iter()).map(|intent| Intent::view_config(view, intent)));
}

/// What applying takes away, why it cannot be done, and the buttons.
fn draw_end(
    ui: &mut egui::Ui,
    config: ViewConfigRef<'_>,
    texts: &UiTexts,
    chosen: &mut Vec<ViewConfigIntent>,
) {
    for lost in &config.settings.lost {
        ui.label(RichText::new(lost).color(ui.visuals().warn_fg_color));
    }
    if let Some(refusal) = config.refusal {
        ui.label(RichText::new(refusal).color(ui.visuals().error_fg_color));
    }
    ui.horizontal_wrapped(|ui| {
        let apply = Button::new(&texts.button_apply);
        if ui.add_enabled(config.can_apply, apply).clicked() {
            chosen.push(ViewConfigIntent::Apply);
        }
        if ui.button(&texts.button_cancel).clicked() {
            chosen.push(ViewConfigIntent::Cancel);
        }
        let all = Button::new(&texts.view_config.configure_all);
        if ui.add_enabled(config.can_configure_all, all).clicked() {
            chosen.push(ViewConfigIntent::ConfigureAll);
        }
    });
}

fn draw_settings(
    ui: &mut egui::Ui,
    config: ViewConfigRef<'_>,
    texts: &UiTexts,
    chosen: &mut Vec<ViewConfigIntent>,
) {
    let settings = config.settings;
    let names = &texts.view_config;
    ui.label(&names.id);
    let typed = draw_field(ui, &names.id, "id", &settings.id);
    chosen.extend(typed.map(ViewConfigIntent::Id));

    ui.label(&names.kind);
    let kind = draw_radios(ui, &settings.kind);
    chosen.extend(kind.map(ViewConfigIntent::Kind));

    if let Some(data) = &settings.data {
        let path = draw_list(ui, &names.data, "data", data);
        chosen.extend(path.map(ViewConfigIntent::Data));
    }
    if let Some(text) = &settings.fixed_data {
        ui.label(&names.data);
        ui.weak(text);
    }
    match &settings.file {
        None => {}
        Some(FileSetting::Filled(source)) => {
            ui.weak(source);
        }
        Some(FileSetting::Asked {
            kind,
            name,
            chosen: file,
        }) => {
            ui.label(&names.file);
            let answer = draw_radios(ui, kind);
            chosen.extend(answer.map(ViewConfigIntent::File));
            match kind.selected {
                DataFile::New => {
                    let typed = draw_field(ui, &names.file, "file", name);
                    chosen.extend(typed.map(ViewConfigIntent::FileName));
                }
                DataFile::Existing => {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(&texts.chooser_open).clicked() {
                            chosen.push(ViewConfigIntent::ChooseFile);
                        }
                        ui.weak(file);
                    });
                }
                DataFile::None => {}
            }
        }
    }
    if let Some(selection) = &settings.selection {
        let with = draw_list(ui, &names.selection, "selection", selection);
        chosen.extend(with.map(ViewConfigIntent::Selection));
    }
    if !settings.buttons.is_empty() {
        ui.label(&names.buttons);
        for shown in &settings.buttons {
            let mut is_checked = shown.is_checked;
            let checkbox = egui::Checkbox::new(&mut is_checked, &shown.label);
            let mut response = ui.add_enabled(shown.refused.is_none(), checkbox);
            if let Some(reason) = &shown.refused {
                response = response.on_disabled_hover_text(reason);
            }
            if response.clicked() {
                chosen.push(ViewConfigIntent::TreeButton {
                    button: shown.button,
                    is_checked,
                });
            }
        }
    }
    if !settings.actions.is_empty() {
        draw_actions(ui, &settings.actions, names, chosen);
    }
}

/// The actions, one under the other, each with its boxes under the names of the places.
fn draw_actions(
    ui: &mut egui::Ui,
    lines: &[ActionLine],
    names: &ViewConfigTexts,
    chosen: &mut Vec<ViewConfigIntent>,
) {
    // In a narrow view, the names of the actions are cut, not the boxes.
    let width = (ui.available_width().min(MAX_WIDTH) - BOXES_ROOM).max(BOXES_ROOM);
    egui::Grid::new("actions").show(ui, |ui| {
        ui.label(&names.actions);
        for shown in lines.first().iter().flat_map(|line| &line.boxes) {
            ui.weak(match shown.place {
                ActionPlace::Toolbar => &names.toolbar,
                ActionPlace::Menu => &names.menu,
            });
        }
        ui.end_row();
        for line in lines {
            ui.scope(|ui| {
                ui.set_max_width(width);
                ui.add(egui::Label::new(&line.label).truncate())
                    .on_hover_text(&line.hint);
            });
            for shown in &line.boxes {
                let mut is_checked = shown.is_checked;
                let response = ui
                    .add(egui::Checkbox::without_text(&mut is_checked))
                    .on_hover_text(&line.hint);
                response.clone().accessible_name(&shown.name);
                if response.clicked() {
                    chosen.push(ViewConfigIntent::Action {
                        action: line.key.clone(),
                        place: shown.place,
                        is_checked,
                    });
                }
            }
            ui.end_row();
        }
    });
}

/// The answers side by side; gives the one clicked. The reason of an answer greyed out is in its
/// tooltip.
fn draw_radios<T: PartialEq + Clone>(ui: &mut egui::Ui, choices: &Choices<T>) -> Option<T> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for choice in &choices.choices {
            let selected = choice.value == choices.selected;
            let radio = egui::RadioButton::new(selected, &choice.label);
            let mut response = ui.add_enabled(choice.refused.is_none(), radio);
            if let Some(reason) = &choice.refused {
                response = response.on_disabled_hover_text(reason);
            }
            if response.clicked() {
                clicked = Some(choice.value.clone());
            }
        }
    });
    clicked
}

/// A list under its name; gives the answer clicked.
fn draw_list<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    name: &str,
    salt: &str,
    choices: &Choices<T>,
) -> Option<T> {
    ui.label(name);
    let mut clicked = None;
    let width = ui.available_width().min(MAX_WIDTH);
    let list = ComboBox::from_id_salt(salt)
        .width(width)
        .truncate()
        .selected_text(&choices.selected_label)
        .show_ui(ui, |ui| {
            for choice in &choices.choices {
                let selected = choice.value == choices.selected;
                if ui.selectable_label(selected, &choice.label).clicked() {
                    clicked = Some(choice.value.clone());
                }
            }
        });
    // Cut in a narrow view.
    list.response
        .on_hover_text(&choices.selected_label)
        .accessible_name(name);
    clicked
}

/// A field of text named `name`; gives the text typed.
fn draw_field(ui: &mut egui::Ui, name: &str, salt: &str, value: &str) -> Option<String> {
    let mut text = value.to_owned();
    let width = ui.available_width().min(MAX_WIDTH);
    let field = egui::TextEdit::singleline(&mut text)
        .id_salt(salt)
        .desired_width(width);
    let response = ui.add(field).accessible_name(name);
    response.changed().then_some(text)
}

#[cfg(test)]
pub(crate) mod tests;
