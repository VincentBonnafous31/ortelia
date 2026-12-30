//! The buttons of a list (a content in a table or in a tree), which add, remove and move its
//! objects: on the line above it, each with its text, or in a column at its left, each with its
//! icon, as its widget declares (key `buttons`).
//!
//! Drawing only: the buttons and their intents come from the presentation, the same for both
//! places.

use egui::containers::menu::MenuButton;
use egui::{Button, Response};
use ortelia_presentation::{
    AddButton, ContentCell, FormRef, Intent, MenuBarButton, TableButtons, TreeButtons, UiTexts,
};

use super::Drawer;
use crate::icon::{self, ICON_SIZE};

/// The room between a column of buttons and its list.
const COLUMN_GAP: f32 = 4.0;
/// The room at the left and at the right of the icon of a button in a column.
const COLUMN_PADDING: f32 = 4.0;
/// Beyond this number of classes, a menu above a table adds the objects instead of a button per
/// class.
const MAX_ADD_BUTTONS: usize = 3;

/// The buttons of a list, in their order.
pub(super) struct ListButtons<'a> {
    /// Those that add an object, one per class; none for a list where nothing is added.
    add: Vec<AddButton<'a>>,
    /// Beyond this number of them, a menu takes their place on the line above the list.
    most_add: usize,
    commands: Vec<Command<'a>>,
}

/// The text and the intent of the button that adds the missing objects of a tree.
type FillButton<'a> = (&'a str, Option<Intent>);

/// A button that acts on the object selected.
struct Command<'a> {
    name: &'a str,
    /// The URI of its icon.
    icon: &'static str,
    /// `None`: it is disabled.
    intent: Option<Intent>,
}

impl<'a> ListButtons<'a> {
    pub(super) fn of_table(buttons: TableButtons<'a>, texts: &'a UiTexts) -> ListButtons<'a> {
        let remove = |intent| Command::new(&texts.button_delete, icon::REMOVE_URI, intent);
        let mut commands: Vec<Command<'_>> = buttons.remove.map(remove).into_iter().collect();
        if let Some([up, down]) = buttons.moves {
            commands.push(Command::new(&texts.content_move_up, icon::MOVE_UP_URI, up));
            commands.push(Command::new(
                &texts.content_move_down,
                icon::MOVE_DOWN_URI,
                down,
            ));
        }
        ListButtons {
            add: buttons.add,
            most_add: MAX_ADD_BUTTONS,
            commands,
        }
    }

    /// Gives apart the button that fills the tree and that of the menu bar, whose texts say what an
    /// icon would not: they stay above the tree.
    pub(super) fn of_tree(
        buttons: TreeButtons<'a>,
        texts: &'a UiTexts,
    ) -> (
        ListButtons<'a>,
        Option<FillButton<'a>>,
        Option<MenuBarButton>,
    ) {
        // Every field: a new button has to be placed here.
        let TreeButtons {
            add,
            remove,
            moves: [up, down],
            nest: [enter, leave],
            fill,
            menu_bar,
        } = buttons;
        let commands = vec![
            Command::new(&texts.button_delete, icon::REMOVE_URI, remove),
            Command::new(&texts.content_move_up, icon::MOVE_UP_URI, up),
            Command::new(&texts.content_move_down, icon::MOVE_DOWN_URI, down),
            Command::new(&texts.content_enter, icon::MOVE_IN_URI, enter),
            Command::new(&texts.content_leave, icon::MOVE_OUT_URI, leave),
        ];
        let list = ListButtons {
            add,
            most_add: 1,
            commands,
        };
        (list, fill, menu_bar)
    }
}

impl<'a> Command<'a> {
    fn new(name: &'a str, icon: &'static str, intent: Option<Intent>) -> Command<'a> {
        Command { name, icon, intent }
    }
}

/// The width that the column of buttons of the list `cell` of `form` takes from it, the room after
/// it included; 0 without column.
pub(super) fn column_room(form: FormRef<'_>, cell: &ContentCell) -> f32 {
    match form.has_button_column(cell) {
        true => ICON_SIZE + 2.0 * COLUMN_PADDING + COLUMN_GAP,
        false => 0.0,
    }
}

impl Drawer<'_> {
    /// Draws the buttons of a list on the line of `ui`, each with its text.
    pub(super) fn draw_button_line(&mut self, ui: &mut egui::Ui, buttons: ListButtons<'_>) {
        let texts = self.texts;
        let add = |class: Option<&str>| format!("+ {}", class.unwrap_or(&texts.content_add));
        if buttons.add.len() > buttons.most_add {
            self.draw_add_menu(ui, Button::new(add(None)), buttons.add);
        } else {
            for button in buttons.add {
                self.draw_button(ui, Button::new(add(button.class)), button.intent);
            }
        }
        for command in buttons.commands {
            self.draw_button(ui, Button::new(command.name), command.intent);
        }
    }

    /// Draws the buttons of a list in the column of `ui`, each with its icon; one only adds an
    /// object, with a menu if there are several classes.
    pub(super) fn draw_button_column(&mut self, ui: &mut egui::Ui, mut buttons: ListButtons<'_>) {
        ui.spacing_mut().button_padding.x = COLUMN_PADDING;
        if !buttons.add.is_empty() {
            let icon = icon::button(icon::ADD_URI);
            let response = match buttons.add.len() {
                1 => self.draw_button(ui, icon, buttons.add.remove(0).intent),
                _ => self.draw_add_menu(ui, icon, buttons.add),
            };
            icon::named(response, &self.texts.content_add);
        }
        for command in buttons.commands {
            let response = self.draw_button(ui, icon::button(command.icon), command.intent);
            icon::named(response, command.name);
        }
    }

    /// Draws `button`, disabled without intent.
    pub(super) fn draw_button(
        &mut self,
        ui: &mut egui::Ui,
        button: Button<'_>,
        intent: Option<Intent>,
    ) -> Response {
        let response = ui.add_enabled(intent.is_some(), button);
        if response.clicked() {
            self.intents.extend(intent);
        }
        response
    }

    /// Draws `button`, which opens a menu of the classes to add; disabled if none can be.
    fn draw_add_menu(
        &mut self,
        ui: &mut egui::Ui,
        button: Button<'_>,
        classes: Vec<AddButton<'_>>,
    ) -> Response {
        let enabled = classes.iter().any(|class| class.intent.is_some());
        let shown = ui.add_enabled_ui(enabled, |ui| {
            let (response, _) = MenuButton::from_button(button).ui(ui, |ui| {
                for class in classes {
                    if ui.button(class.class.unwrap_or_default()).clicked() {
                        self.intents.extend(class.intent);
                        ui.close();
                    }
                }
            });
            response
        });
        shown.inner
    }
}
