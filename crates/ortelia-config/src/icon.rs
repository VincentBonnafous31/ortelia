//! The icons of an application (`icons`) and the icon of the objects of a class (section `icon`
//! of a presentation): an icon by default, rules whose first true one replaces it, and
//! decorations, a small icon in a corner for each true condition.
//!
//! This layer checks the identifiers, and has the conditions checked by ortelia-model against
//! the class of the presentation; the files are read by ortelia-service, and the icon of an
//! object is computed by ortelia-presentation.

use std::collections::{HashMap, HashSet};

use ortelia_model::condition::{CheckedCondition, ConditionDef, ConditionError, check_condition};
use ortelia_model::metamodel::{ClassId, Model};
use serde::Deserialize;

use crate::app::{ConfigError, ConfigWarning};

/// Checks the condition `def` of `app.json`, at `location`, against `class`: its errors are
/// reported as [`ConfigError::Condition`], which names the class.
pub(crate) fn check_condition_at(
    model: &Model,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
    errors: &mut Vec<ConfigError>,
) -> Option<CheckedCondition> {
    let (condition, found) = condition_errors(model, class, def, location);
    let class_name = model.class(class).name();
    errors.extend(found.into_iter().map(|error| ConfigError::Condition {
        class: class_name.to_owned(),
        error,
    }));
    condition
}

/// Checks the condition `def` against `class`, at `location`: the condition, `None` after an
/// error, and the errors, for a caller that wraps them in its own way.
pub(crate) fn condition_errors(
    model: &Model,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
) -> (Option<CheckedCondition>, Vec<ConditionError>) {
    let mut errors = Vec::new();
    let condition = check_condition(model, class, def, location, &mut errors);
    (condition, errors)
}

/// An icon of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct IconDef {
    /// Its identifier, cited by the presentations; distinct from those of the other icons.
    pub id: String,
    /// Its SVG file, relative to the folder of `app.json`. A missing or unreadable file prevents
    /// the opening.
    pub file: String,
}

/// The icon of the objects of a class: at least one of its three keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct IconSectionDef {
    /// The identifier of the icon shown when no rule holds. Absent: no icon then.
    // `default` is a keyword of Rust: the field is renamed for serde only.
    #[serde(default, rename = "default")]
    pub default_icon: Option<String>,
    /// Rules, in order: the icon of the first one whose condition holds replaces the default.
    #[serde(default)]
    pub rules: Vec<IconRuleDef>,
    /// Decorations: for each one whose condition holds, a small icon drawn in its corner, over
    /// the icon, in this order.
    #[serde(default)]
    pub decorations: Vec<DecorationDef>,
}

/// A rule of an icon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct IconRuleDef {
    /// The condition, on the objects of the class.
    pub when: ConditionDef,
    /// The identifier of the icon shown when it holds.
    pub icon: String,
}

/// A decoration of an icon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DecorationDef {
    /// The condition, on the objects of the class.
    pub when: ConditionDef,
    /// The identifier of the small icon drawn when it holds.
    pub icon: String,
    /// The corner of the icon where it is drawn; `bottomRight` by default.
    #[serde(default)]
    pub corner: Option<Corner>,
}

/// A corner of an icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

/// An icon of the application, by its index in [`CheckedApp::icons`](crate::CheckedApp::icons).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IconId(pub usize);

/// The section `icon` of a presentation, checked.
// `PartialEq` without `Eq`: a condition may compare an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedIconSection {
    pub default_icon: Option<IconId>,
    pub rules: Vec<(CheckedCondition, IconId)>,
    pub decorations: Vec<CheckedDecoration>,
}

/// A decoration, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedDecoration {
    pub condition: CheckedCondition,
    pub icon: IconId,
    pub corner: Corner,
}

/// The icons of the application, while the presentations are checked: their identifiers, and
/// whether a presentation cites them.
pub(crate) struct IconTable {
    /// The icons declared, each identifier once, in their order.
    pub(crate) icons: Vec<IconDef>,
    by_id: HashMap<String, IconId>,
    cited: Vec<bool>,
}

impl IconTable {
    /// Checks the declared icons: each identifier once. A second declaration is reported once,
    /// and left out.
    pub(crate) fn new(defs: &[IconDef], errors: &mut Vec<ConfigError>) -> IconTable {
        let mut table = IconTable {
            icons: Vec::new(),
            by_id: HashMap::new(),
            cited: Vec::new(),
        };
        // The identifiers declared more than once, reported once each.
        let mut reported = HashSet::new();
        for def in defs {
            if table.by_id.contains_key(&def.id) {
                if reported.insert(def.id.as_str()) {
                    errors.push(ConfigError::DuplicateIcon {
                        icon: def.id.clone(),
                    });
                }
                continue;
            }
            table
                .by_id
                .insert(def.id.clone(), IconId(table.icons.len()));
            table.icons.push(def.clone());
            table.cited.push(false);
        }
        table
    }

    /// The icon `id`, now cited; an error that names `class` and `location` if there is none.
    fn cite(
        &mut self,
        model: &Model,
        class: ClassId,
        location: &str,
        id: &str,
        errors: &mut Vec<ConfigError>,
    ) -> Option<IconId> {
        let Some(&icon) = self.by_id.get(id) else {
            errors.push(ConfigError::UnknownIcon {
                class: model.class(class).name().to_owned(),
                location: location.to_owned(),
                icon: id.to_owned(),
            });
            return None;
        };
        self.cited[icon.0] = true;
        Some(icon)
    }

    /// Checks the section `icon` of the presentation of `class`: not empty, each icon declared,
    /// each condition checked against the class. Every error is reported; `None` if there is
    /// one.
    pub(crate) fn check_section(
        &mut self,
        model: &Model,
        class: ClassId,
        def: &IconSectionDef,
        errors: &mut Vec<ConfigError>,
    ) -> Option<CheckedIconSection> {
        if def.default_icon.is_none() && def.rules.is_empty() && def.decorations.is_empty() {
            errors.push(ConfigError::EmptyIconSection {
                class: model.class(class).name().to_owned(),
            });
            return None;
        }
        let error_count = errors.len();
        let default_icon = def
            .default_icon
            .as_deref()
            .and_then(|id| self.cite(model, class, "icon.default", id, errors));
        let mut rules = Vec::new();
        for (i, rule) in def.rules.iter().enumerate() {
            let location = format!("icon.rules[{i}]");
            rules.extend(self.check_rule(model, class, &location, &rule.when, &rule.icon, errors));
        }
        let mut decorations = Vec::new();
        for (i, decoration) in def.decorations.iter().enumerate() {
            let location = format!("icon.decorations[{i}]");
            let checked = self.check_rule(
                model,
                class,
                &location,
                &decoration.when,
                &decoration.icon,
                errors,
            );
            if let Some((condition, icon)) = checked {
                decorations.push(CheckedDecoration {
                    condition,
                    icon,
                    corner: decoration.corner.unwrap_or_default(),
                });
            }
        }
        (errors.len() == error_count).then_some(CheckedIconSection {
            default_icon,
            rules,
            decorations,
        })
    }

    /// Checks a rule or a decoration at `location`: its icon declared, its condition `when`
    /// checked against the class. Both are checked, so that every error is reported.
    fn check_rule(
        &mut self,
        model: &Model,
        class: ClassId,
        location: &str,
        when: &ConditionDef,
        icon: &str,
        errors: &mut Vec<ConfigError>,
    ) -> Option<(CheckedCondition, IconId)> {
        let icon = self.cite(model, class, location, icon, errors);
        let condition = check_condition_at(model, class, when, &format!("{location}.when"), errors);
        Some((condition?, icon?))
    }

    /// The warnings of the icons that no presentation cites, in the order of `icons`.
    pub(crate) fn warnings(&self, warnings: &mut Vec<ConfigWarning>) {
        for (icon, &cited) in self.icons.iter().zip(&self.cited) {
            if !cited {
                warnings.push(ConfigWarning::UnusedIcon {
                    icon: icon.id.clone(),
                });
            }
        }
    }
}
