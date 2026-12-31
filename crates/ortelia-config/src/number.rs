//! How a field or a column shows its numbers: the unit that it imposes, whatever the user chooses
//! in the menu of the units, and its number of decimals.

use std::ops::RangeInclusive;

use ortelia_model::metamodel::Attribute;
use serde::Deserialize;

use crate::error::ConfigError;
use crate::location::Errors;
use crate::units::UnitCatalog;

/// The numbers of decimals that a field or a column can declare.
pub const DECIMALS: RangeInclusive<u32> = 0..=10;

/// The options of a field of a number.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NumberFieldDef {
    /// The name of the unit in which the value is shown and typed, of the same quantity as that of
    /// the model. By default, the unit chosen in the menu of the units, else that of the model. Not
    /// for an attribute that reads its unit in the data (`unitFrom`).
    #[serde(default)]
    pub unit: Option<String>,
    /// The number of decimals shown, from 0 to 10, zeros included. The field shows them all while
    /// it is edited. By default, those that the value needs.
    #[serde(default)]
    pub decimals: Option<u32>,
    /// Where the unit is shown. In a table or in a row, always in the header or in the label.
    #[serde(default)]
    pub unit_place: UnitPlace,
}

/// Where a field shows the unit of its value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum UnitPlace {
    /// After its label, between parentheses.
    #[default]
    Label,
    /// After its value.
    After,
    /// In a list after its value, where the user chooses another unit for this field alone.
    List,
}

/// How numbers are shown, checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NumberLook {
    /// The name of a unit of the quantity of the attribute; `None`: the unit chosen for this
    /// quantity.
    pub unit: Option<String>,
    /// `None`: those that the value needs.
    pub decimals: Option<usize>,
}

/// Checks the unit and the number of decimals that a field or a column gives to the numbers of
/// `attribute`; `named` gives its class and its path, for the errors.
pub(crate) fn check_look(
    attribute: &Attribute,
    (unit, decimals): (Option<&str>, Option<u32>),
    units: &UnitCatalog,
    named: impl Fn() -> (String, String),
    errors: &mut Errors<'_>,
) -> NumberLook {
    if let Some(name) = unit {
        let (class, path) = named();
        let unit = name.to_owned();
        let own = attribute.unit().and_then(|own| units.find(own));
        if attribute.unit_from().is_some() {
            errors.push("unit", ConfigError::UnitOfData { class, path, unit });
        } else if own.is_none_or(|own| units.unit_of(own.quantity, name).is_none()) {
            errors.push("unit", ConfigError::OtherQuantity { class, path, unit });
        }
    }
    if let Some(decimals) = decimals.filter(|decimals| !DECIMALS.contains(decimals)) {
        let (class, path) = named();
        let error = ConfigError::Decimals {
            class,
            path,
            decimals,
        };
        errors.push("decimals", error);
    }
    NumberLook {
        unit: unit.map(str::to_owned),
        decimals: decimals.and_then(|decimals| usize::try_from(decimals).ok()),
    }
}
