//! Tests of the module `shortcut`.

use super::*;

#[test]
fn shortcuts_read() {
    let read = |text: &str| Shortcut::parse(text).map(|s| s.to_string());
    for text in [
        "Delete",
        "Insert",
        "F2",
        "F12",
        "N",
        "7",
        "Ctrl+N",
        "Ctrl+Shift+N",
        "Alt+F4",
        "Ctrl+Shift+Alt+Delete",
    ] {
        assert_eq!(read(text).as_deref(), Some(text), "{text}");
    }
    let n = Shortcut::parse("Ctrl+Shift+N").expect("read");
    assert!(n.ctrl && n.shift && !n.alt);
    assert_eq!(n.key, ShortcutKey::Letter('N'));
    assert_eq!(n.modifier_count(), 2);
    assert_eq!(Shortcut::parse("Ctrl+S"), Some(SAVE_SHORTCUT));
}

#[test]
fn wrong_shortcuts_refused() {
    for text in [
        "",
        "Suppr",
        "n",
        "Ctrl+",
        "+N",
        "Shift+Ctrl+N",
        "Ctrl+Ctrl+N",
        "Control+N",
        "F0",
        "F13",
        "F01",
        "NN",
        "Ctrl+Shift",
        "ctrl+N",
        "Ctrl + N",
    ] {
        assert_eq!(Shortcut::parse(text), None, "{text}");
    }
}
