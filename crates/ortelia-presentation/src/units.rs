//! The units in which the values are shown: for each quantity (distance, temperature…), the one
//! that the user chose in the menu, else the one that `app.json` declares, else that of the model,
//! which each attribute has of its own.
//!
//! Only the display follows them. The labels and the formats take the unit of an attribute from
//! [`crate::labels::LabelLookup`] when they are built and at each change; the values of the
//! document, the conditions and the constraints stay in the unit of the model.

use std::collections::HashSet;

use ortelia_config::{CheckedApp, Conversion, UnitCatalog, UnitId};
use ortelia_model::metamodel::{AttrType, Attribute, Model};

use crate::labels::LabelLookup;
use crate::session::UnitSession;
use crate::texts::{Catalog, Message, TextLanguage};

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

    /// The unit shown for the values of `attribute`: that of the model, as it is written, if the
    /// catalogue does not know it or if they are not numbers.
    pub(crate) fn of(self, attribute: &'a Attribute) -> ShownUnit<'a> {
        let Some(id) = known_unit(self.catalog, attribute) else {
            return ShownUnit::of_model(attribute);
        };
        let mut shown = id;
        if let Some(unit) = self.shown(id.quantity) {
            shown.unit = unit;
        }
        ShownUnit {
            symbol: Some(&self.catalog.unit(shown).symbol),
            conversion: self.catalog.conversion(id, shown),
        }
    }
}

/// The unit of the numbers of `attribute`, if `catalog` knows it.
fn known_unit(catalog: &UnitCatalog, attribute: &Attribute) -> Option<UnitId> {
    if !matches!(attribute.attr_type(), AttrType::Int | AttrType::Float) {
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

/// The menus of the quantities that the attributes of `model` use, in the order of the catalogue.
pub(crate) fn unit_menus(
    app: &CheckedApp,
    choices: &UnitChoices,
    model: &Model,
    lookup: &mut LabelLookup<'_>,
    (catalog, language): (&Catalog, TextLanguage),
) -> Vec<UnitMenu> {
    let attributes = model.classes().iter().flat_map(|class| class.attributes());
    let used: HashSet<usize> = attributes
        .filter_map(|attribute| Some(known_unit(&app.units, attribute)?.quantity))
        .collect();
    let units = UnitsInForce::new(app, choices);
    (app.units.quantities.iter().enumerate())
        .filter(|(index, _)| used.contains(index))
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
                label: match &quantity.label {
                    Some(key) => lookup.key(key),
                    None => {
                        let name = &quantity.name;
                        catalog.text(language, &Message::QuantityName { name })
                    }
                },
                entries: std::iter::once(of_model).chain(entries).collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
