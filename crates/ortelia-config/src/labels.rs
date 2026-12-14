//! The labels of `app.json`: checked against the model, then gathered in a lookup table.
//!
//! A key names a class (`Personne`), an attribute or a non-containment reference of a class
//! (`Personne.nom`, `Class.superClass`, inherited ones included) or a literal of an enum
//! (`SituationFamiliale.MARIE`); the name of the class or the enum is resolved by the rule of
//! qualified names (`rh.Personne`, `rh.Personne.nom`, see [`ortelia_model::naming`]). A key cited
//! by a form (title of a group, fixed text, label of a field) or as the title of the window may
//! be free (`Personne.identite`, `annuaire.titre`).
//! The lookup itself,
//! with the inheritance and the `#key#` of a missing label, belongs to the presentation layer.

use std::collections::{HashMap, HashSet};

use ortelia_model::metamodel::{Model, NameError};

use crate::app::{ConfigError, ConfigWarning, LabelGroup};
use crate::shown::resolve_shown;

/// The labels of an application, by language then by key.
//
// A `HashMap` in memory: the rule "no dictionaries" is about the file formats, which are lists
// of pairs; a lookup table inside the program is another matter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Labels {
    by_lang: HashMap<String, HashMap<String, String>>,
}

impl Labels {
    /// Labels of a single language `lang`, by key: those that Ortelia gives to a document of its
    /// own (the headers of the table of the problems), looked up like those of `app.json`.
    pub fn of_language(lang: &str, entries: impl IntoIterator<Item = (String, String)>) -> Labels {
        Labels {
            by_lang: HashMap::from([(lang.to_owned(), entries.into_iter().collect())]),
        }
    }

    /// The text of `key` in the language `lang`, if it has one.
    pub fn text(&self, lang: &str, key: &str) -> Option<&str> {
        self.by_lang.get(lang)?.get(key).map(String::as_str)
    }
}

/// Checks the groups of labels (errors: undeclared language, two groups of one language, a key
/// twice in a group; warning: a key that names nothing and that no form cites), and builds the
/// lookup table. `cited` are the keys cited by the forms and the title of the window, which may
/// be free.
pub(crate) fn check_labels(
    groups: &[LabelGroup],
    languages: &[String],
    model: &Model,
    cited: &HashSet<&str>,
    errors: &mut Vec<ConfigError>,
    warnings: &mut Vec<ConfigWarning>,
) -> Labels {
    let mut labels = Labels::default();
    for (index, group) in groups.iter().enumerate() {
        if !languages.contains(&group.lang) {
            errors.push(ConfigError::UndeclaredLabelLanguage {
                lang: group.lang.clone(),
            });
        }
        // Reported once, at the second group of the language.
        let earlier = groups[..index]
            .iter()
            .filter(|g| g.lang == group.lang)
            .count();
        if earlier >= 1 {
            if earlier == 1 {
                errors.push(ConfigError::DuplicateLabelGroup {
                    lang: group.lang.clone(),
                });
            }
            // Its keys are not checked: they would all be reported again as duplicates.
            continue;
        }
        let table = labels.by_lang.entry(group.lang.clone()).or_default();
        for entry in &group.entries {
            let cited = cited.contains(&entry.key.as_str());
            // A key cited by a form or as the title is used as it is: it may be free.
            match names_something(model, &entry.key) {
                Named::Something => {}
                Named::Nothing | Named::Ambiguous(_) if cited => {}
                Named::Nothing => warnings.push(ConfigWarning::UnknownLabelKey {
                    lang: group.lang.clone(),
                    key: entry.key.clone(),
                }),
                Named::Ambiguous(candidates) => warnings.push(ConfigWarning::AmbiguousLabelKey {
                    lang: group.lang.clone(),
                    key: entry.key.clone(),
                    candidates,
                }),
            }
            // `insert` returns the previous value: a key already there is a duplicate.
            if table
                .insert(entry.key.clone(), entry.text.clone())
                .is_some()
            {
                errors.push(ConfigError::DuplicateLabel {
                    lang: group.lang.clone(),
                    key: entry.key.clone(),
                });
            }
        }
    }
    labels
}

/// What a label key names.
enum Named {
    Something,
    Nothing,
    /// The name of a class or an enum of the key fits several: their full names, sorted.
    Ambiguous(Vec<String>),
}

/// What `key` names: a class, an attribute or a reference of a class (shown in a form, as an
/// attribute is: a non-containment reference by its targets, a containment reference by its
/// content), or a literal of an enum. The whole key is first read as a class name (`Personne`,
/// `rh.Personne`); else its last segment is the name of a feature or a literal, and the rest a
/// class or enum name (`rh.Personne.nom`, `SituationFamiliale.MARIE`).
fn names_something(model: &Model, key: &str) -> Named {
    let whole = match model.find_class(key) {
        Ok(_) => return Named::Something,
        Err(NameError::Ambiguous(candidates)) => return Named::Ambiguous(candidates),
        Err(NameError::Unknown) => Named::Nothing,
    };
    let Some((owner, member)) = key.rsplit_once('.') else {
        return whole;
    };
    let mut candidates = Vec::new();
    match model.find_class(owner) {
        Ok(class) => {
            if resolve_shown(model, class, member).is_some()
                || model.class(class).reference(member).is_some()
            {
                return Named::Something;
            }
        }
        Err(NameError::Ambiguous(found)) => candidates.extend(found),
        Err(NameError::Unknown) => {}
    }
    match model.find_enum(owner) {
        Ok(e) => {
            if model.enum_type(e).literal(member).is_some() {
                return Named::Something;
            }
        }
        Err(NameError::Ambiguous(found)) => candidates.extend(found),
        Err(NameError::Unknown) => {}
    }
    if candidates.is_empty() {
        Named::Nothing
    } else {
        candidates.sort();
        Named::Ambiguous(candidates)
    }
}
