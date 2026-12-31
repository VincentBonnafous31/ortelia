//! The units in which the values are shown: for each quantity (distance, temperature…), the one
//! that the user chose in the menu, else the one that `app.json` declares, else that of the model,
//! which each attribute has of its own.
//!
//! Only the display follows them. The labels and the formats take the unit of an attribute from
//! [`crate::labels::LabelLookup`] when they are built and at each change; the values of the
//! document, the conditions and the constraints stay in the unit of the model.
//!
//! An attribute may also read its unit in the data, on a container (`unitFrom`): the measurements
//! of a sensor have that of the sensor. Its [`UnitSource`] then shows each value in its own unit.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use ortelia_config::{CheckedApp, Conversion, UnitCatalog, UnitId};
use ortelia_model::metamodel::{AttrType, Attribute, Model, UnitFrom};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use crate::labels::LabelLookup;
use crate::session::UnitSession;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::tree::nearest_container;

/// The units that the user chose, by the name of their quantity: at most one for each. One that
/// the application no longer has is kept, for it may come back in design mode, and ignored.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct UnitChoices(Vec<UnitSession>);

impl UnitChoices {
    /// Those of a session state; the first one of a quantity counts.
    pub(crate) fn restored(saved: &[UnitSession]) -> UnitChoices {
        let mut choices = UnitChoices::default();
        for choice in saved {
            if choices.of(&choice.quantity).is_none() {
                choices.0.push(choice.clone());
            }
        }
        choices
    }

    /// Those to write in the session state.
    pub(crate) fn session(&self) -> Vec<UnitSession> {
        self.0.clone()
    }

    fn of(&self, quantity: &str) -> Option<&UnitSession> {
        self.0.iter().find(|choice| choice.quantity == quantity)
    }

    /// Chooses `unit` for `quantity`; `None`: the unit of the model.
    pub(crate) fn choose(&mut self, quantity: &str, unit: Option<&str>) {
        self.0.retain(|choice| choice.quantity != quantity);
        self.0.push(UnitSession {
            quantity: quantity.to_owned(),
            unit: unit.map(str::to_owned),
        });
    }

    /// Those that stay when the units declared change from `before` to `after`.
    pub(crate) fn follow(self, before: &[UnitSession], after: &[UnitSession]) -> UnitChoices {
        UnitChoices(kept(self.0, before, after))
    }
}

/// The units that `app` declares as shown, as a session state holds them.
pub(crate) fn declared(app: &CheckedApp) -> Vec<UnitSession> {
    (app.units.quantities.iter())
        .filter_map(|quantity| {
            Some(UnitSession {
                quantity: quantity.name.clone(),
                unit: Some(quantity.units[quantity.shown?].name.clone()),
            })
        })
        .collect()
}

/// The choices that stay when the units declared change from `before` to `after`: a declaration
/// that changes is shown at once.
pub(crate) fn kept(
    mut choices: Vec<UnitSession>,
    before: &[UnitSession],
    after: &[UnitSession],
) -> Vec<UnitSession> {
    let of = |declared: &[UnitSession], quantity: &str| {
        declared.iter().find(|d| d.quantity == quantity).cloned()
    };
    choices.retain(|choice| of(before, &choice.quantity) == of(after, &choice.quantity));
    choices
}

/// The unit in which the values of an attribute are shown.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ShownUnit<'a> {
    /// What follows its label; `None` without unit.
    pub(crate) symbol: Option<&'a str>,
    /// From the unit of the model; `None` if it is the one shown.
    pub(crate) conversion: Option<Conversion>,
}

impl<'a> ShownUnit<'a> {
    /// That of the model, as it is written.
    pub(crate) fn of_model(attribute: &'a Attribute) -> ShownUnit<'a> {
        ShownUnit {
            symbol: attribute.unit(),
            conversion: None,
        }
    }
}

/// The units of an application, and those chosen.
#[derive(Debug, Clone, Copy)]
pub(crate) struct UnitsInForce<'a> {
    catalog: &'a UnitCatalog,
    choices: &'a UnitChoices,
}

impl<'a> UnitsInForce<'a> {
    pub(crate) fn new(app: &'a CheckedApp, choices: &'a UnitChoices) -> UnitsInForce<'a> {
        UnitsInForce {
            catalog: &app.units,
            choices,
        }
    }

    /// The index of the unit shown among those of the quantity `quantity`; `None`: that of the
    /// model.
    pub(crate) fn shown(self, quantity: usize) -> Option<usize> {
        let declared = &self.catalog.quantities[quantity];
        let Some(choice) = self.choices.of(&declared.name) else {
            return declared.shown;
        };
        let Some(name) = &choice.unit else {
            return None;
        };
        // A unit that the application no longer has: as without choice.
        (self.catalog.unit_of(quantity, name)).or(declared.shown)
    }

    /// The unit in which the values of the unit `id` are shown: this one, for that of the model.
    fn shown_for(self, id: UnitId) -> UnitId {
        let unit = self.shown(id.quantity).unwrap_or(id.unit);
        UnitId { unit, ..id }
    }

    /// The unit shown for the values of `attribute`: that of the model, as it is written, if the
    /// catalogue does not know it or if they are not numbers.
    pub(crate) fn of(self, attribute: &'a Attribute) -> ShownUnit<'a> {
        let Some(id) = known_unit(self.catalog, attribute) else {
            return ShownUnit::of_model(attribute);
        };
        let shown = self.shown_for(id);
        ShownUnit {
            symbol: Some(&self.catalog.unit(shown).symbol),
            conversion: self.catalog.conversion(id, shown),
        }
    }

    /// How the values of an attribute that reads its unit in the data are converted, for the unit
    /// of name `name`.
    pub(crate) fn conversion_of(self, name: &str) -> Option<Conversion> {
        let id = self.catalog.find(name)?;
        self.catalog.conversion(id, self.shown_for(id))
    }

    pub(crate) fn catalog(self) -> &'a UnitCatalog {
        self.catalog
    }

    /// How the values of each unit of the catalogue are shown.
    pub(crate) fn known_units(self) -> KnownUnits {
        let mut known = HashMap::new();
        for (quantity, declared) in self.catalog.quantities.iter().enumerate() {
            for (unit, own) in declared.units.iter().enumerate() {
                let id = UnitId { quantity, unit };
                let shown = self.shown_for(id);
                let known_unit = KnownUnit {
                    quantity,
                    shown: self.catalog.unit(shown).name.clone(),
                    symbol: self.catalog.unit(shown).symbol.clone(),
                    conversion: self.catalog.conversion(id, shown),
                    to_first: self.catalog.conversion(id, UnitId { unit: 0, ..id }),
                };
                known.insert(own.name.clone(), known_unit);
            }
        }
        KnownUnits(known)
    }
}

/// The units of an attribute that reads its own on a container of its object: where, and how the
/// values of each unit are shown. The columns and the fields keep it from one change of the units
/// shown to the next.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UnitSource {
    from: UnitFrom,
    /// `None` for another value than a number: shown with its unit as it is written.
    known: Option<Arc<KnownUnits>>,
}

/// The units of the catalogue that data may name, by their name. It holds copies, shared by all the
/// attributes that read their unit in the data.
#[derive(Debug, PartialEq)]
pub(crate) struct KnownUnits(HashMap<String, KnownUnit>);

/// A unit of the catalogue that data may name.
#[derive(Debug, PartialEq)]
struct KnownUnit {
    /// The index of its quantity.
    quantity: usize,
    /// The name of the unit in which its values are shown.
    shown: String,
    /// The symbol of this unit.
    symbol: String,
    /// From this unit to the one shown; `None` if it is the same.
    conversion: Option<Conversion>,
    /// From this unit to the first one of the quantity, in which the values of several units
    /// compare; `None` if it is the same.
    to_first: Option<Conversion>,
}

impl UnitSource {
    /// That of `attribute`, with the units that `known` gives; `None` if its unit is that of the
    /// model.
    pub(crate) fn new(
        attribute: &Attribute,
        known: impl FnOnce() -> Arc<KnownUnits>,
    ) -> Option<UnitSource> {
        Some(UnitSource {
            from: attribute.unit_from()?,
            known: is_number(attribute).then(known),
        })
    }

    /// Where the unit is read.
    pub(crate) fn from(&self) -> UnitFrom {
        self.from
    }

    /// The unit of the values of `obj`: that of its nearest container of the class that gives it.
    pub(crate) fn of<'s>(&'s self, store: &'s Store, obj: ObjectId) -> DataUnit<'s> {
        self.unit(name_in(store, obj, self.from))
    }

    /// The unit of name `name`, as the data write it; `None`: no unit.
    pub(crate) fn unit<'s>(&'s self, name: Option<&'s str>) -> DataUnit<'s> {
        DataUnit {
            name,
            known: (name.zip(self.known.as_ref())).and_then(|(name, known)| known.0.get(name)),
        }
    }
}

/// The name of the unit of the values of `obj`, read where `from` tells.
pub(crate) fn name_in(store: &Store, obj: ObjectId, from: UnitFrom) -> Option<&str> {
    let giver = nearest_container(store, obj, from.class)?;
    unit_name(store.get(giver, from.attr))
}

/// The name of a unit that data hold; `None` for an empty text.
pub(crate) fn unit_name(value: Value<'_>) -> Option<&str> {
    match value {
        Value::Str(name) if !name.is_empty() => Some(name),
        _ => None,
    }
}

/// The unit of a value, as the data name it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DataUnit<'a> {
    name: Option<&'a str>,
    /// `None` for a unit that the catalogue does not know.
    known: Option<&'a KnownUnit>,
}

/// What tells the values that compare with one another from the others, in the order of a sort: the
/// quantities, the unknown units, then no unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnitGroup<'a> {
    /// The index of a quantity of the catalogue.
    Quantity(usize),
    /// The name of a unit that the catalogue does not know; empty without unit. Not a third variant,
    /// which would make the keys of every sort larger.
    Unknown(&'a str),
}

impl Ord for UnitGroup<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (UnitGroup::Quantity(a), UnitGroup::Quantity(b)) => a.cmp(b),
            (UnitGroup::Quantity(_), UnitGroup::Unknown(_)) => Ordering::Less,
            (UnitGroup::Unknown(_), UnitGroup::Quantity(_)) => Ordering::Greater,
            (UnitGroup::Unknown(a), UnitGroup::Unknown(b)) => {
                (a.is_empty().cmp(&b.is_empty())).then_with(|| a.cmp(b))
            }
        }
    }
}

impl PartialOrd for UnitGroup<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<'a> DataUnit<'a> {
    /// Its name in the data.
    pub(crate) fn name(self) -> Option<&'a str> {
        self.name
    }

    /// The name of the unit in which its values are shown.
    pub(crate) fn shown_name(self) -> Option<&'a str> {
        self.known.map_or(self.name, |known| Some(&known.shown))
    }

    /// The symbol of the unit in which its values are shown: the unit as it is written if the
    /// catalogue does not know it.
    pub(crate) fn symbol(self) -> Option<&'a str> {
        self.known.map_or(self.name, |known| Some(&known.symbol))
    }

    /// How its values are converted to be shown; `None`: they are not.
    pub(crate) fn conversion(self) -> Option<Conversion> {
        self.known?.conversion
    }

    pub(crate) fn group(self) -> UnitGroup<'a> {
        match self.known {
            Some(known) => UnitGroup::Quantity(known.quantity),
            None => UnitGroup::Unknown(self.name.unwrap_or_default()),
        }
    }

    /// How its values are converted to compare with those of its group.
    pub(crate) fn to_first(self) -> Option<Conversion> {
        self.known?.to_first
    }

    /// How its values are converted into `other`, a unit of its group; `None` for the same unit.
    pub(crate) fn to(self, other: DataUnit<'_>) -> Option<Conversion> {
        Conversion::between(self.to_first(), other.to_first())
    }
}

/// `true` if the values of `attribute` are numbers: only they are converted.
fn is_number(attribute: &Attribute) -> bool {
    matches!(attribute.attr_type(), AttrType::Int | AttrType::Float)
}

/// The unit of the numbers of `attribute`, if `catalog` knows it.
fn known_unit(catalog: &UnitCatalog, attribute: &Attribute) -> Option<UnitId> {
    if !is_number(attribute) {
        return None;
    }
    catalog.find(attribute.unit()?)
}

/// The menu of a quantity, with its texts in the current language.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UnitMenu {
    /// The name of the quantity.
    pub(crate) quantity: String,
    pub(crate) label: String,
    /// The unit of the model, then those of the quantity.
    pub(crate) entries: Vec<UnitEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UnitEntry {
    /// The name of the unit; `None`: that of the model.
    pub(crate) unit: Option<String>,
    pub(crate) text: String,
    /// `true` for the one shown.
    pub(crate) shown: bool,
}

/// The menus of the quantities that the attributes of `model` use, in the order of the catalogue:
/// all of them if one reads its unit in the data, for the model does not tell which.
pub(crate) fn unit_menus(
    app: &CheckedApp,
    choices: &UnitChoices,
    model: &Model,
    lookup: &mut LabelLookup<'_>,
    (catalog, language): (&Catalog, TextLanguage),
) -> Vec<UnitMenu> {
    let attributes = || model.classes().iter().flat_map(|class| class.attributes());
    let in_data = attributes().any(|a| is_number(a) && a.unit_from().is_some());
    let used: HashSet<usize> = attributes()
        .filter_map(|attribute| Some(known_unit(&app.units, attribute)?.quantity))
        .collect();
    let units = UnitsInForce::new(app, choices);
    (app.units.quantities.iter().enumerate())
        .filter(|(index, _)| in_data || used.contains(index))
        .map(|(index, quantity)| {
            let shown = units.shown(index);
            let of_model = UnitEntry {
                unit: None,
                text: catalog.text(language, &Message::UnitOfModel),
                shown: shown.is_none(),
            };
            let entries = quantity.units.iter().enumerate();
            let entries = entries.map(|(index, unit)| UnitEntry {
                unit: Some(unit.name.clone()),
                text: unit.symbol.clone(),
                shown: shown == Some(index),
            });
            UnitMenu {
                quantity: quantity.name.clone(),
                label: lookup.quantity(quantity),
                entries: std::iter::once(of_model).chain(entries).collect(),
            }
        })
        .collect()
}

/// The units that a field proposes, those of the catalogue, in its order.
#[derive(Debug, Default)]
pub(crate) struct UnitList {
    pub(crate) names: Vec<String>,
    pub(crate) symbols: Vec<String>,
    /// The label of each quantity that has a unit, with the index of its first one.
    pub(crate) groups: Vec<(usize, String)>,
}

impl UnitList {
    pub(crate) fn new(catalog: &UnitCatalog, lookup: &mut LabelLookup<'_>) -> UnitList {
        let mut list = UnitList::default();
        let quantities = catalog.quantities.iter();
        for quantity in quantities.filter(|quantity| !quantity.units.is_empty()) {
            (list.groups).push((list.names.len(), lookup.quantity(quantity)));
            for unit in &quantity.units {
                list.names.push(unit.name.clone());
                list.symbols.push(unit.symbol.clone());
            }
        }
        list
    }
}

#[cfg(test)]
mod data_tests;
#[cfg(test)]
mod tests;
