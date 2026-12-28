//! The patterns of a schema, written in the syntax of ECMA-262, for the library that reads those
//! of a model.

use regex::Regex;

/// A pattern as a model writes it, compiled once: a clone shares it.
#[derive(Debug, Clone)]
pub(super) struct Pattern(Regex);

impl Pattern {
    pub(super) fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub(super) fn accepts(&self, text: &str) -> bool {
        self.0.is_match(text)
    }
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Pattern) -> bool {
        self.as_str() == other.as_str()
    }
}

/// The pattern that accepts for [`Regex`] the texts that `pattern` accepts in ECMA-262: there,
/// `\d` and `\w` are ASCII only, and `[` is an ordinary character inside a class. `None` if it
/// has no equivalent (a look-ahead, a back reference).
pub(super) fn translate(pattern: &str) -> Option<Pattern> {
    let mut out = String::with_capacity(pattern.len());
    let mut in_class = false;
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let escaped = chars.next()?;
                let set = match escaped {
                    'd' if in_class => "0-9",
                    'd' => "[0-9]",
                    'w' if in_class => "0-9A-Za-z_",
                    'w' => "[0-9A-Za-z_]",
                    'D' => "[^0-9]",
                    'W' => "[^0-9A-Za-z_]",
                    's' => r"\s",
                    'S' => r"\S",
                    'b' if in_class => r"\x08",
                    'b' => r"(?-u:\b)",
                    'B' if !in_class => r"(?-u:\B)",
                    // Word boundaries for `Regex`.
                    '<' => "<",
                    '>' => ">",
                    't' | 'n' | 'r' | 'f' | 'v' | 'x' | 'u' => {
                        out.extend(['\\', escaped]);
                        continue;
                    }
                    _ if escaped.is_ascii_punctuation() => {
                        out.extend(['\\', escaped]);
                        continue;
                    }
                    _ => return None,
                };
                out.push_str(set);
                // `[\w-.]`: the hyphen that follows a set is an ordinary character.
                if in_class && is_set(['\\', escaped].into_iter()) {
                    out.extend(chars.next_if_eq(&'-').map(|_| r"\-"));
                }
            }
            '[' if in_class => out.push_str(r"\["),
            '[' => {
                in_class = true;
                out.push('[');
                out.extend(chars.next_if_eq(&'^'));
                // `[]` accepts nothing and `[^]` accepts everything.
                if chars.peek() == Some(&']') {
                    return None;
                }
            }
            ']' if in_class => {
                in_class = false;
                out.push(']');
            }
            // The operators of `Regex` between two sets.
            '&' | '~' if in_class => out.extend(['\\', c]),
            '-' if in_class && chars.peek() == Some(&'-') => return None,
            // `[+-\d]`: before a set too.
            '-' if in_class && is_set(chars.clone()) => out.push_str(r"\-"),
            _ => out.push(c),
        }
    }
    Regex::new(&out).ok().map(Pattern)
}

/// `true` if the next characters are an escape that stands for a set of characters.
fn is_set(mut chars: impl Iterator<Item = char>) -> bool {
    chars.next() == Some('\\') && matches!(chars.next(), Some('d' | 'w' | 's' | 'D' | 'W' | 'S'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_texts_accepted() {
        for (pattern, accepted, refused) in [
            ("^[A-Z]{3}$", "ABC", "AB"),
            (r"^\d+$", "12", "١٢"),
            (r"^\W$", "é", "a"),
            (r"^[^\w]$", "é", "a"),
            (r"^[\w-.]+$", "a-b.c", "a b"),
            (r"^[+-\d]+$", "+1-5", "1,5"),
            (r"^[ -\w]+$", "a-b 5", "a!b"),
            (r"^[[(]$", "[", "a"),
            (r"^[a&&b]+$", "a&b", "c"),
            (r"^\/a\-b\<$", "/a-b<", "/a-b"),
            (r"\bab\b", "éab", "xab"),
            ("^é$", "é", "e"),
            (r"^\u0041$", "A", "B"),
        ] {
            let translated = translate(pattern).unwrap_or_else(|| panic!("{pattern}"));
            let shown = translated.as_str();
            assert!(translated.accepts(accepted), "{pattern} as {shown}");
            assert!(!translated.accepts(refused), "{pattern} as {shown}");
        }
        let unchanged = translate("^[A-Z]{3}$").expect("translated");
        assert_eq!(unchanged.as_str(), "^[A-Z]{3}$");
    }

    #[test]
    fn patterns_without_equivalent() {
        for pattern in [
            "(?=.*[0-9]).+",
            r"^(a)\1$",
            "(",
            "[]",
            "[^]",
            r"\cA",
            r"\p{L}",
            "a\\",
        ] {
            assert_eq!(translate(pattern), None, "{pattern}");
        }
    }
}
