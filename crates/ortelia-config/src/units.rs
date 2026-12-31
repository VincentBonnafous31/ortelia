//! The units: the quantities that Ortelia supplies (`builtin/units.json`), those that an
//! application adds (`units`), and the conversion from a unit to another one of the same
//! quantity.
//!
//! An attribute only has the name of its unit, which belongs to a single quantity.
//!
//! The geographic coordinates have a quantity of their own, apart from the other angles: the units
//! `deg` and `rad` of their attributes are looked up in it, with a third one, `dms`, which writes
//! degrees, minutes and seconds.
//!
//! This layer checks the declarations and converts numbers; the unit that the user chooses, and the
//! values shown in it, belong to ortelia-presentation.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use ortelia_model::metamodel::Attribute;
use serde::Deserialize;

use crate::error::ConfigError;
use crate::location::Errors;

/// The quantities supplied by Ortelia: a list of [`QuantityDef`], as `units.quantities`.
pub const BUILTIN_UNITS: &str = include_str!("../builtin/units.json");

/// The units of the application.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct UnitsDef {
    /// The quantities that the application adds to those of Ortelia (`angle`, `distance`,
    /// `temperature`, `duration`, `area` and `speed`). One of the same name as one of Ortelia adds
    /// its units to it.
    #[serde(default)]
    pub quantities: Vec<QuantityDef>,
    /// The units in which the values are shown until the user chooses others: at most one for
    /// each quantity. The values of the other quantities are shown in the units of the model.
    #[serde(default)]
    pub shown: Vec<ShownUnitDef>,
    /// How the latitudes and the longitudes are shown until the user chooses another way. By
    /// default, in the unit of the model.
    #[serde(default)]
    pub coordinates: Option<CoordinateUnit>,
}

/// A unit in which geographic coordinates are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum CoordinateUnit {
    /// Decimal degrees.
    Deg,
    /// Radians.
    Rad,
    /// Degrees, minutes and seconds, with the hemisphere.
    Dms,
}

impl CoordinateUnit {
    /// Its name in the catalogue.
    fn name(self) -> &'static str {
        match self {
            CoordinateUnit::Deg => "deg",
            CoordinateUnit::Rad => "rad",
            CoordinateUnit::Dms => "dms",
        }
    }
}

/// A quantity: what several units measure.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct QuantityDef {
    /// Its name, distinct from those of the other quantities of the application; not `coordinate`,
    /// that of the latitudes and of the longitudes.
    pub name: String,
    /// The key of its label (in `labels`), the title of its menu. By default, the text of Ortelia
    /// for a quantity that it supplies, else the name.
    #[serde(default)]
    pub label: Option<String>,
    /// Its units, in the order of its menu: at least one.
    pub units: Vec<UnitDef>,
}

/// A unit, and its conversion: value in the unit of reference = value × `factor` + `offset`. The
/// unit of reference is the same for all the units of a quantity: the degree, the metre, the
/// kelvin, the second, the square metre and the metre per second for the quantities of Ortelia.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct UnitDef {
    /// Its name, that the attributes of the model cite; distinct from those of all the other
    /// units, whatever their quantity.
    pub name: String,
    /// What the user reads (`°C`). By default, the name.
    #[serde(default)]
    pub symbol: Option<String>,
    /// Strictly positive.
    #[serde(default = "one")]
    pub factor: f64,
    #[serde(default)]
    pub offset: f64,
}

/// A unit in which the values of its quantity are shown.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ShownUnitDef {
    /// The name of a unit, of Ortelia or of the application.
    pub unit: String,
}

fn one() -> f64 {
    1.0
}

/// A quantity, with the units of Ortelia and those of the application.
#[derive(Debug, Clone, PartialEq)]
pub struct Quantity {
    pub name: String,
    /// The key of its label, if the application gives one.
    pub label: Option<String>,
    pub units: Vec<Unit>,
    /// The index in `units` of the one that `app.json` shows; `None`: those of the model.
    pub shown: Option<usize>,
}

/// A unit, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub name: String,
    pub symbol: String,
    scale: Scale,
    /// `true` if the value is written in degrees, minutes and seconds.
    is_dms: bool,
}

/// The place of a unit in the catalogue: the indexes of its quantity, and of the unit among those
/// of the quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitId {
    pub quantity: usize,
    pub unit: usize,
}

/// value in the unit of reference = value × factor + offset.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Scale {
    factor: f64,
    offset: f64,
}

/// The name of the quantity of the geographic coordinates.
const COORDINATES: &str = "coordinate";

/// The quantities that an application knows: those of Ortelia, then its own.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitCatalog {
    pub quantities: Vec<Quantity>,
    /// Without the units of the coordinates.
    by_name: HashMap<String, UnitId>,
}

/// The catalogue without application, read once.
static BUILTIN: LazyLock<UnitCatalog> = LazyLock::new(|| {
    let defs: Vec<QuantityDef> = serde_json::from_str(BUILTIN_UNITS).expect("the built-in units");
    let mut catalog = UnitCatalog {
        quantities: Vec::new(),
        by_name: HashMap::new(),
    };
    for def in &defs {
        let quantity = catalog.quantity(def);
        if def.name == COORDINATES {
            catalog.add_coordinates(quantity, def);
            continue;
        }
        for unit in &def.units {
            catalog.add(quantity, unit);
        }
    }
    catalog
});

impl Default for UnitCatalog {
    /// The quantities of Ortelia.
    fn default() -> UnitCatalog {
        BUILTIN.clone()
    }
}

impl UnitCatalog {
    /// The unit of name `name`, for another value than a coordinate; `None` if neither Ortelia nor
    /// the application knows it.
    pub fn find(&self, name: &str) -> Option<UnitId> {
        self.by_name.get(name).copied()
    }

    /// The unit of the numbers of `attribute`: `None` for another value, or if the catalogue does
    /// not know its unit.
    pub fn of_attribute(&self, attribute: &Attribute) -> Option<UnitId> {
        let name = (attribute.unit()).filter(|_| attribute.attr_type().is_number())?;
        match attribute.coordinate() {
            Some(_) => self.coordinate_unit(name),
            None => self.find(name),
        }
    }

    /// The unit of name `name` of the coordinates.
    pub fn coordinate_unit(&self, name: &str) -> Option<UnitId> {
        let quantity = self.find_quantity(COORDINATES)?;
        let unit = self.unit_of(quantity, name)?;
        Some(UnitId { quantity, unit })
    }

    /// The unit of name `name` of the quantity `quantity`, by their indexes; `None` for a unit of
    /// another quantity.
    pub fn unit_of(&self, quantity: usize, name: &str) -> Option<usize> {
        let units = &self.quantities[quantity].units;
        units.iter().position(|unit| unit.name == name)
    }

    /// The quantity of name `name`, by its index.
    pub fn find_quantity(&self, name: &str) -> Option<usize> {
        self.quantities.iter().position(|q| q.name == name)
    }

    pub fn unit(&self, id: UnitId) -> &Unit {
        &self.quantities[id.quantity].units[id.unit]
    }

    /// How to convert a value of `from` into `to`, two units of the same quantity; `None` for the
    /// same unit.
    pub fn conversion(&self, from: UnitId, to: UnitId) -> Option<Conversion> {
        debug_assert_eq!(from.quantity, to.quantity, "units of one quantity");
        (from != to).then(|| Conversion {
            from: self.unit(from).scale,
            to: self.unit(to).scale,
            is_dms: self.unit(to).is_dms,
        })
    }

    /// The index of the quantity that `def` declares or completes.
    fn quantity(&mut self, def: &QuantityDef) -> usize {
        let index = self.find_quantity(&def.name).unwrap_or_else(|| {
            self.quantities.push(Quantity {
                name: def.name.clone(),
                label: None,
                units: Vec::new(),
                shown: None,
            });
            self.quantities.len() - 1
        });
        if def.label.is_some() {
            self.quantities[index].label.clone_from(&def.label);
        }
        index
    }

    /// Gives to `quantity`, that of the coordinates, the units of the angles, then those of `def`,
    /// written in degrees, minutes and seconds.
    fn add_coordinates(&mut self, quantity: usize, def: &QuantityDef) {
        let angle = self.find_quantity("angle").expect("a quantity of Ortelia");
        let mut units = self.quantities[angle].units.clone();
        units.extend(def.units.iter().map(|def| Unit::new(def, true)));
        self.quantities[quantity].units = units;
    }

    /// Adds a unit to the quantity `quantity`; `false` if a unit has its name.
    fn add(&mut self, quantity: usize, def: &UnitDef) -> bool {
        if self.by_name.contains_key(&def.name) {
            return false;
        }
        let units = &mut self.quantities[quantity].units;
        let id = UnitId {
            quantity,
            unit: units.len(),
        };
        units.push(Unit::new(def, false));
        self.by_name.insert(def.name.clone(), id);
        true
    }
}

impl Unit {
    fn new(def: &UnitDef, is_dms: bool) -> Unit {
        Unit {
            name: def.name.clone(),
            symbol: def.symbol.clone().unwrap_or_else(|| def.name.clone()),
            scale: Scale {
                factor: def.factor,
                offset: def.offset,
            },
            is_dms,
        }
    }
}

impl Quantity {
    /// `true` for that of the latitudes and of the longitudes, whose units are those of no other
    /// value.
    pub fn is_coordinates(&self) -> bool {
        self.name == COORDINATES
    }
}

/// The catalogue of an application that declares `def`: the quantities of Ortelia completed by its
/// own. Every error is reported.
pub(crate) fn check_units(def: Option<&UnitsDef>, errors: &mut Errors<'_>) -> UnitCatalog {
    let mut catalog = UnitCatalog::default();
    let Some(def) = def else {
        return catalog;
    };
    let errors = &mut errors.at("units");
    let mut names = HashSet::new();
    for (index, quantity) in def.quantities.iter().enumerate() {
        let errors = &mut errors.at(&format!("quantities[{index}]"));
        if quantity.name.is_empty() {
            errors.push("name", ConfigError::EmptyUnitName);
        }
        let name = || quantity.name.clone();
        if quantity.name == COORDINATES {
            errors.push("name", ConfigError::ReservedQuantity { quantity: name() });
            continue;
        }
        if !names.insert(quantity.name.as_str()) {
            errors.push("name", ConfigError::DuplicateQuantity { quantity: name() });
        }
        if quantity.units.is_empty() {
            errors.push("units", ConfigError::EmptyQuantity { quantity: name() });
        }
        let place = catalog.quantity(quantity);
        for (index, unit) in quantity.units.iter().enumerate() {
            let errors = &mut errors.at(&format!("units[{index}]"));
            let name = || unit.name.clone();
            if unit.name.is_empty() {
                errors.push("name", ConfigError::EmptyUnitName);
            } else if !catalog.add(place, unit) {
                errors.push("name", ConfigError::DuplicateUnit { unit: name() });
            }
            if unit.factor <= 0.0 {
                errors.push("factor", ConfigError::UnitFactor { unit: name() });
            }
        }
    }
    for (index, shown) in def.shown.iter().enumerate() {
        let errors = &mut errors.at(&format!("shown[{index}]"));
        let Some(id) = catalog.find(&shown.unit) else {
            let unit = shown.unit.clone();
            errors.push("unit", ConfigError::UnknownUnit { unit });
            continue;
        };
        let quantity = &mut catalog.quantities[id.quantity];
        if quantity.shown.is_some() {
            let quantity = quantity.name.clone();
            errors.push("unit", ConfigError::TwoShownUnits { quantity });
        }
        quantity.shown = Some(id.unit);
    }
    let coordinates = def.coordinates;
    if let Some(id) = coordinates.and_then(|unit| catalog.coordinate_unit(unit.name())) {
        catalog.quantities[id.quantity].shown = Some(id.unit);
    }
    catalog
}

/// The significant digits of a value converted: enough for any measurement, and less than an
/// `f64` has, so that the noise of the computation goes (36.6 °C gives 309.75 K).
const CONVERTED_DIGITS: i32 = 12;

/// How to convert a value from a unit to another one of the same quantity. It keeps the order of
/// the values: the factors are positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conversion {
    from: Scale,
    to: Scale,
    is_dms: bool,
}

impl Conversion {
    /// `true` if the value converted, in degrees, is written in degrees, minutes and seconds.
    pub fn is_dms(self) -> bool {
        self.is_dms
    }

    pub fn convert(self, value: f64) -> f64 {
        let Conversion { from, to, .. } = self;
        let reference = value * from.factor + from.offset;
        let converted = (reference - to.offset) / to.factor;
        // The noise is relative to the largest term of the difference: close to 0 °C, it is that
        // of 273.15.
        let largest = (converted.abs())
            .max((reference / to.factor).abs())
            .max((to.offset / to.factor).abs());
        round_like(converted, largest, CONVERTED_DIGITS)
    }

    /// How to convert a value of the unit of `own` into that of `other`, both converted to the same
    /// unit; `None`, for one of them, if it is already in this unit, and as an answer for the same
    /// unit.
    pub fn between(own: Option<Conversion>, other: Option<Conversion>) -> Option<Conversion> {
        match (own, other) {
            (Some(own), Some(other)) => (own.from != other.from).then_some(Conversion {
                from: own.from,
                to: other.from,
                is_dms: false,
            }),
            (own, None) => own,
            (None, Some(other)) => Some(other.inverse()),
        }
    }

    /// The conversion the other way round, to the unit of the model: never degrees, minutes and
    /// seconds.
    #[must_use]
    pub fn inverse(self) -> Conversion {
        Conversion {
            from: self.to,
            to: self.from,
            is_dms: false,
        }
    }
}

/// `value` rounded where the significant digits of `scale` stop, `digits` of them, but never above
/// the units: its integer part is kept whole.
pub fn round_like(value: f64, scale: f64, digits: i32) -> f64 {
    let decimals = decimals_like(scale, digits);
    // Through the text: the closest `f64` to the decimal number, which is then shown as such.
    let rounded = format!("{value:.decimals$}").parse().unwrap_or(value);
    // Not `-0`.
    rounded + 0.0
}

/// The number of decimals of a number of `digits` significant digits as large as `scale`; none
/// for a number that has them all before the point.
pub fn decimals_like(scale: f64, digits: i32) -> usize {
    if scale == 0.0 || !scale.is_finite() {
        return 0;
    }
    // Between -324 and 308: exact as an `i32`.
    let magnitude = scale.abs().log10().floor() as i32;
    usize::try_from(digits - 1 - magnitude).unwrap_or(0)
}

#[cfg(test)]
mod tests;
