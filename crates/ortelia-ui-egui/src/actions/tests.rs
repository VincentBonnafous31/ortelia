//! Tests of the module `actions`.

use super::*;

#[test]
fn shortcuts_of_egui() {
    let of = |text: &str| keyboard_shortcut(Shortcut::parse(text).expect(text)).expect(text);
    assert_eq!(
        of("Ctrl+N"),
        KeyboardShortcut::new(Modifiers::COMMAND, Key::N)
    );
    assert_eq!(
        of("Delete"),
        KeyboardShortcut::new(Modifiers::NONE, Key::Delete)
    );
    assert_eq!(
        of("Insert"),
        KeyboardShortcut::new(Modifiers::NONE, Key::Insert)
    );
    assert_eq!(
        of("Ctrl+Shift+Alt+7"),
        KeyboardShortcut::new(
            Modifiers::COMMAND | Modifiers::SHIFT | Modifiers::ALT,
            Key::Num7
        )
    );
    assert_eq!(of("F12"), KeyboardShortcut::new(Modifiers::NONE, Key::F12));
}
