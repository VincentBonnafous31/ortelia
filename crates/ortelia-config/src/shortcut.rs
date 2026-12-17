//! The keyboard shortcut of an action, as `app.json` writes it: `Delete`, `F2`, `Ctrl+N`,
//! `Ctrl+Shift+N`.
//!
//! Pure data, without any interface library: the presentation derives the text shown in the
//! current language, and the interface translates it into a shortcut of its own library.

use std::fmt;

/// A keyboard shortcut: modifiers and a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shortcut {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: ShortcutKey,
}

/// The key of a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShortcutKey {
    /// A letter, `A` to `Z`, in upper case.
    Letter(char),
    /// A digit, 0 to 9.
    Digit(u8),
    /// A function key, `F1` to `F12`.
    F(u8),
    Delete,
    Insert,
}

/// The shortcut of « Affichage > Mode design » in the default menu bar.
pub const DESIGN_SHORTCUT: Shortcut = Shortcut {
    ctrl: true,
    shift: true,
    alt: false,
    key: ShortcutKey::Letter('D'),
};

/// The shortcut of « Fichier > Enregistrer », taken by Ortelia.
pub const SAVE_SHORTCUT: Shortcut = Shortcut {
    ctrl: true,
    shift: false,
    alt: false,
    key: ShortcutKey::Letter('S'),
};

impl Shortcut {
    /// Reads the text of a shortcut: the modifiers `Ctrl`, `Shift` and `Alt`, optional and in
    /// this order, then a key, separated by `+`. `None` for any other text.
    ///
    /// The form is unique, so that two writings of one shortcut (`Shift+Ctrl+N`, `Ctrl+Shift+N`)
    /// cannot escape the check of the duplicates.
    pub fn parse(text: &str) -> Option<Shortcut> {
        let mut parts: Vec<&str> = text.split('+').collect();
        let key = ShortcutKey::parse(parts.pop()?)?;
        let mut shortcut = Shortcut {
            ctrl: false,
            shift: false,
            alt: false,
            key,
        };
        // Each modifier at most once, in the order `Ctrl`, `Shift`, `Alt`: a modifier is
        // accepted only after those that come before it.
        let mut next = 0;
        for part in parts {
            let rank = match part {
                "Ctrl" => 0,
                "Shift" => 1,
                "Alt" => 2,
                _ => return None,
            };
            if rank < next {
                return None;
            }
            next = rank + 1;
            match rank {
                0 => shortcut.ctrl = true,
                1 => shortcut.shift = true,
                _ => shortcut.alt = true,
            }
        }
        Some(shortcut)
    }

    /// The number of modifiers: the shortcuts with more modifiers are read first, since an
    /// interface may ignore the extra ones.
    pub fn modifier_count(&self) -> usize {
        usize::from(self.ctrl) + usize::from(self.shift) + usize::from(self.alt)
    }
}

impl ShortcutKey {
    fn parse(text: &str) -> Option<ShortcutKey> {
        match text {
            "Delete" => return Some(ShortcutKey::Delete),
            "Insert" => return Some(ShortcutKey::Insert),
            _ => {}
        }
        if let Some(number) = text.strip_prefix('F')
            && !number.is_empty()
        {
            // `F01` is refused: the form is unique.
            return match number.parse::<u8>() {
                Ok(n @ 1..=12) if !number.starts_with('0') => Some(ShortcutKey::F(n)),
                _ => None,
            };
        }
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_uppercase() => Some(ShortcutKey::Letter(c)),
            // `to_digit` gives at most 9: the cast cannot lose anything.
            (Some(c), None) if c.is_ascii_digit() => {
                c.to_digit(10).map(|d| ShortcutKey::Digit(d as u8))
            }
            _ => None,
        }
    }
}

/// The English form of the shortcut, as `app.json` writes it: for the log and the errors.
impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (on, name) in [
            (self.ctrl, "Ctrl"),
            (self.shift, "Shift"),
            (self.alt, "Alt"),
        ] {
            if on {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

impl fmt::Display for ShortcutKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShortcutKey::Letter(c) => write!(f, "{c}"),
            ShortcutKey::Digit(d) => write!(f, "{d}"),
            ShortcutKey::F(n) => write!(f, "F{n}"),
            ShortcutKey::Delete => f.write_str("Delete"),
            ShortcutKey::Insert => f.write_str("Insert"),
        }
    }
}

#[cfg(test)]
mod tests {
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
}
