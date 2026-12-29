//! The icons of an application (`icons`) and the icon of the objects of a class (section `icon`
//! of a presentation): an icon by default, rules whose first true one replaces it, and
//! decorations, a small icon in a corner for each true condition.
//!
//! This layer checks the identifiers, and has the conditions checked by ortelia-model against
//! the class of the presentation; the files are read by ortelia-service, and the icon of an
//! object is computed by ortelia-presentation. A column of a table has an icon too: that of the
//! object of the row, or one of its own, declared and checked as a section `icon`.

use std::collections::{HashMap, HashSet};

use ortelia_model::condition::{
    CheckedCondition, ConditionDef, ConditionError, ConditionErrorKind, check_condition,
    resolve_attribute,
};
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use serde::Deserialize;

use crate::error::{ConfigError, ConfigWarning};
use crate::form::NoOptions;
use crate::location::{Errors, Warnings};

/// Checks the condition `def` of `app.json`, at `location`, against `class`: its errors are
/// reported as [`ConfigError::Condition`], which names the class.
pub(crate) fn check_condition_at(
    model: &Model,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
    errors: &mut Errors<'_>,
) -> Option<CheckedCondition> {
    let (condition, found) = condition_errors(model, class, def, location);
    let class_name = model.class(class).name();
    for (place, key, error) in found {
        errors.at(&place).push(
            key,
            ConfigError::Condition {
                class: class_name.to_owned(),
                error,
            },
        );
    }
    condition
}

/// Checks the condition `def` against `class`, at `location`: the condition, `None` after an
/// error, and the errors with their place and the key at fault, for a caller that wraps them in
/// its own way.
pub(crate) fn condition_errors(
    model: &Model,
    class: ClassId,
    def: &ConditionDef,
    location: &str,
) -> (
    Option<CheckedCondition>,
    Vec<(String, &'static str, ConditionError)>,
) {
    let mut errors = Vec::new();
    let condition = check_condition(model, class, def, location, &mut errors);
    let located = errors.into_iter().map(|error| {
        let (place, key) = condition_place(def, location, &error);
        (place, key, error)
    });
    (condition, located.collect())
}

/// The object and the key at fault of `error`, found in the condition `def` checked at
/// `location`.
fn condition_place(
    def: &ConditionDef,
    location: &str,
    error: &ConditionError,
) -> (String, &'static str) {
    use ConditionErrorKind as Kind;
    let inner = (error.location.strip_prefix(location)).and_then(|path| condition_in(def, path));
    let key = match &error.kind {
        // The two paths of a comparison of attributes give the same errors.
        Kind::UnknownSegment { path, .. }
        | Kind::ListInPath { path, .. }
        | Kind::AttributeInPath { path, .. }
        | Kind::NotAnAttribute { path } => match inner {
            Some(ConditionDef::CompareAttributes(compare))
                if *path == compare.other && *path != compare.path =>
            {
                "other"
            }
            _ => "path",
        },
        Kind::ContainmentNotSet { .. }
        | Kind::NotASingleReference { .. }
        | Kind::InNotAllowed { .. }
        | Kind::CycleImpossible { .. } => "path",
        Kind::DifferentTypes { .. } => "other",
        Kind::InvalidValue { .. } => "value",
        Kind::OperatorNotAllowed { .. } => "op",
        Kind::EmptyList { kind } if kind == "In" => "values",
        Kind::EmptyList { .. } => "conditions",
        Kind::UnknownClass { .. } | Kind::AmbiguousClass { .. } | Kind::NotImported { .. } => {
            "class"
        }
        Kind::UnknownSibling { name } => {
            if let Some(ConditionDef::Unique(unique)) = inner
                && let Some(index) = unique.among.iter().position(|a| a.reference == *name)
            {
                return (format!("{}.among[{index}]", error.location), "reference");
            }
            "among"
        }
    };
    (error.location.clone(), key)
}

/// The condition at `path` in `def` (`.conditions[1].condition`), `def` itself for an empty path.
/// `None` for a part that is no condition (`.values[0]`).
fn condition_in<'a>(def: &'a ConditionDef, path: &str) -> Option<&'a ConditionDef> {
    if path.is_empty() {
        return Some(def);
    }
    match def {
        ConditionDef::Not(not) => condition_in(&not.condition, path.strip_prefix(".condition")?),
        ConditionDef::And(list) | ConditionDef::Or(list) => {
            let (index, rest) = path.strip_prefix(".conditions[")?.split_once(']')?;
            condition_in(list.conditions.get(index.parse::<usize>().ok()?)?, rest)
        }
        _ => None,
    }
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

/// The icon of the objects of a class: at least one of its keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct IconSectionDef {
    /// The attribute of type text that holds the path of the SVG file of each object, relative to
    /// the folder of the file of its source: its image is the icon of the object. An attribute of
    /// the class, or reached through single references joined by points. The rules, then the
    /// default, hold for an object without a readable file.
    #[serde(default)]
    pub image: Option<String>,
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

/// The icon of the cells of a column, whose kind is given by `_type_`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum ColumnIconDef {
    /// The icon of the object of the row, given by the presentation of its class, as in a tree.
    ObjectIcon(NoOptions),
    /// An icon of the column, with at least one of its keys. Its conditions are on the object of
    /// the row, whether the table shows their attributes or not.
    ConditionalIcon(IconSectionDef),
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

/// The section `icon` of a presentation, or an icon of a column, checked.
// `PartialEq` without `Eq`: a condition may compare an `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedIconSection {
    /// The references followed from the object, and the attribute that holds the path of its
    /// file.
    pub image: Option<(Vec<RefId>, AttrId)>,
    pub default_icon: Option<IconId>,
    pub rules: Vec<(CheckedCondition, IconId)>,
    pub decorations: Vec<CheckedDecoration>,
}

/// The icon of the cells of a column, checked.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckedColumnIcon {
    /// The icon of the object of the row.
    Object,
    /// An icon of the column.
    Conditional(CheckedIconSection),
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
    pub(crate) fn new(defs: &[IconDef], errors: &mut Errors<'_>) -> IconTable {
        let mut table = IconTable {
            icons: Vec::new(),
            by_id: HashMap::new(),
            cited: Vec::new(),
        };
        // The identifiers declared more than once, reported once each.
        let mut reported = HashSet::new();
        for (index, def) in defs.iter().enumerate() {
            if table.by_id.contains_key(&def.id) {
                if reported.insert(def.id.as_str()) {
                    let errors = &mut errors.at(&format!("icons.items[{index}]"));
                    errors.push(
                        "id",
                        ConfigError::DuplicateIcon {
                            icon: def.id.clone(),
                        },
                    );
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

    /// The icon `id`, now cited; if there is none, an error on the key `key` of the object that
    /// `errors` is at, which names `class` and `location`.
    pub(crate) fn cite(
        &mut self,
        model: &Model,
        class: ClassId,
        location: &str,
        key: &str,
        id: &str,
        errors: &mut Errors<'_>,
    ) -> Option<IconId> {
        let Some(&icon) = self.by_id.get(id) else {
            errors.push(
                key,
                ConfigError::UnknownIcon {
                    class: model.class(class).name().to_owned(),
                    location: location.to_owned(),
                    icon: id.to_owned(),
                },
            );
            return None;
        };
        self.cited[icon.0] = true;
        Some(icon)
    }

    /// Checks a section `icon` for the objects of `class`: each icon declared, each condition
    /// checked against the class. `location` is its place from that of `errors`, the
    /// presentation: `icon`, or that of the icon of a column. `empty`: the error of a section
    /// without any key. Every error is reported; `None` if there is one.
    pub(crate) fn check_section(
        &mut self,
        model: &Model,
        class: ClassId,
        def: &IconSectionDef,
        location: &str,
        empty: ConfigError,
        errors: &mut Errors<'_>,
    ) -> Option<CheckedIconSection> {
        if def.image.is_none()
            && def.default_icon.is_none()
            && def.rules.is_empty()
            && def.decorations.is_empty()
        {
            errors.at(location).push_here(empty);
            return None;
        }
        let error_count = errors.len();
        let image = def.image.as_deref().and_then(|path| {
            // As the path of a condition: through single references, contained or not.
            match resolve_attribute(model, class, path) {
                Ok(found) if found.attr_type == AttrType::String => {
                    Some((found.references, found.attribute))
                }
                _ => {
                    errors.at(location).push(
                        "image",
                        ConfigError::IconImage {
                            class: model.class(class).name().to_owned(),
                            location: format!("{location}.image"),
                            path: path.to_owned(),
                        },
                    );
                    None
                }
            }
        });
        let default_icon = def.default_icon.as_deref().and_then(|id| {
            let errors = &mut errors.at(location);
            let place = format!("{location}.default");
            self.cite(model, class, &place, "default", id, errors)
        });
        let mut rules = Vec::new();
        for (i, rule) in def.rules.iter().enumerate() {
            let location = format!("{location}.rules[{i}]");
            rules.extend(self.check_rule(model, class, &location, &rule.when, &rule.icon, errors));
        }
        let mut decorations = Vec::new();
        for (i, decoration) in def.decorations.iter().enumerate() {
            let location = format!("{location}.decorations[{i}]");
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
            image,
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
        errors: &mut Errors<'_>,
    ) -> Option<(CheckedCondition, IconId)> {
        let icon = self.cite(
            model,
            class,
            location,
            "icon",
            icon,
            &mut errors.at(location),
        );
        let condition = check_condition_at(model, class, when, &format!("{location}.when"), errors);
        Some((condition?, icon?))
    }

    /// The warnings of the icons that no presentation cites, in the order of the file.
    pub(crate) fn warnings(&self, warnings: &mut Warnings<'_>) {
        // Without error, the icons are those of the file, in the same order.
        for (index, (icon, &cited)) in self.icons.iter().zip(&self.cited).enumerate() {
            if !cited {
                let warnings = &mut warnings.at(&format!("icons.items[{index}]"));
                warnings.push(
                    "id",
                    ConfigWarning::UnusedIcon {
                        icon: icon.id.clone(),
                    },
                );
            }
        }
    }
}
