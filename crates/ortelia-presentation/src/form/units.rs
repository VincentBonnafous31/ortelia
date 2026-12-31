//! The units that a form reads in the data (`unitFrom`): that of a field depends on the container
//! of its object, read in the working copy. The unit chosen for a sensor is at once that of its
//! measurements, before Apply.

use std::borrow::Cow;

use ortelia_config::UnitPlace;
use ortelia_model::metamodel::{AttrId, Model, UnitFrom};
use ortelia_model::store::{ObjectId, Store};

use super::cells::{FieldCell, FormCell};
use super::choosing::Place;
use super::content::{ContentId, ContentPath, Owner, RowField};
use super::{FormIntent, FormRef};
use crate::Intent;
use crate::format::ValueFormat;
use crate::labels::with_unit;
use crate::session::FieldUnitSession;
use crate::units::{DataUnit, KnownUnits, ShownUnit, UnitSource, unit_name};

/// The units that the user chose in the lists of the fields of a form view.
#[derive(Debug, Default)]
pub(super) struct FieldUnits {
    /// By the attribute that they show: a few, searched linearly. An attribute that reads its unit in
    /// the data may have one for each quantity.
    fields: Vec<(AttrId, String)>,
    /// That of all the coordinates of the view.
    coordinates: Option<String>,
}

impl FieldUnits {
    fn of(&self, attr: AttrId) -> impl Iterator<Item = &str> {
        (self.fields.iter())
            .filter(move |(a, _)| *a == attr)
            .map(|(_, unit)| unit.as_str())
    }

    /// Replaces `former` by `unit`, both for `attr`; `None`: no choice.
    pub(super) fn choose(&mut self, attr: AttrId, former: Option<&str>, unit: Option<String>) {
        (self.fields).retain(|(a, name)| *a != attr || Some(name.as_str()) != former);
        self.fields.extend(unit.map(|unit| (attr, unit)));
    }

    /// The name of the unit of the coordinates; `None` without choice.
    pub(super) fn coordinates(&self) -> Option<&str> {
        self.coordinates.as_deref()
    }

    /// Shows the coordinates in `unit`; `None`: in that of each field. The texts of the view are to be
    /// made again.
    pub(super) fn choose_coordinates(&mut self, unit: Option<String>) {
        self.coordinates = unit;
    }

    /// For the session state.
    pub(super) fn session(&self, model: &Model) -> Vec<FieldUnitSession> {
        let saved = |(attr, unit): &(AttrId, String)| FieldUnitSession {
            class: model.class_name(attr.owner()).into_owned(),
            attribute: model.attribute(*attr).name().to_owned(),
            unit: unit.clone(),
        };
        self.fields.iter().map(saved).collect()
    }

    /// Takes those of `saved`, but those of the attributes that `model` does not have, or that are
    /// now coordinates. A unit that the application does not have is ignored when it is read.
    pub(super) fn restore(&mut self, saved: &[FieldUnitSession], model: &Model) {
        for field in saved {
            let class = model.class_id(&field.class);
            let attr = class.and_then(|class| model.class(class).attribute(&field.attribute));
            if let Some(attr) = attr
                && model.attribute(attr).coordinate().is_none()
            {
                self.choose(attr, Some(&field.unit), Some(field.unit.clone()));
            }
        }
    }
}

/// What follows the widget of a field: its unit, as `unitPlace` tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitAfter<'a> {
    /// The unit is in the label, or there is none.
    Nothing,
    /// The symbol of the unit.
    Text(&'a str),
    /// A list, closed on this symbol: its entries are those of [`FormRef::unit_entries`].
    List(&'a str),
}

/// A unit that the list of a field proposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitChoice<'a> {
    /// The name that [`FormRef::choose_unit`] takes.
    pub name: &'a str,
    pub symbol: &'a str,
    /// `true` if the user chose it: for none of them, the unit is that by default.
    pub is_chosen: bool,
}

impl<'a> FormRef<'a> {
    /// The label that `cell` shows, with the unit of the object of this form; `None` for a cell
    /// of another kind.
    pub fn label_text<'f>(&self, cell: &'f FormCell) -> Option<Cow<'f, str>> {
        match cell {
            FormCell::Label(text) => Some(Cow::Borrowed(text)),
            FormCell::UnitLabel(label) => Some(self.with_unit(&label.text, &label.units)),
            _ => None,
        }
    }

    /// The label of `field`, a field of the row of this form, with its unit.
    pub fn row_label<'f>(&self, field: &'f RowField) -> Cow<'f, str> {
        let units = match &field.cell {
            FormCell::Widget(cell) => cell.units(),
            _ => None,
        };
        units.map_or(Cow::Borrowed(&*field.label), |units| {
            self.with_unit(&field.label, units)
        })
    }

    fn with_unit<'f>(&self, label: &'f str, units: &UnitSource) -> Cow<'f, str> {
        match self.unit(units).symbol() {
            Some(symbol) => Cow::Owned(with_unit(label.to_owned(), Some(symbol))),
            None => Cow::Borrowed(label),
        }
    }

    /// The unit that the user chose for `field`, by its name: that of all the coordinates for one of
    /// them.
    fn chosen_unit<'f>(&self, field: &FieldCell, unit: DataUnit<'f>) -> Option<&'f str>
    where
        'a: 'f,
    {
        match field.format.coordinate {
            Some(_) => self.view.units.coordinates(),
            None => unit.chosen_name(),
        }
    }

    /// How the value of `field` is shown and read: in the unit of the object of this form, or in
    /// the one that the user chose for this field.
    pub(super) fn format<'f>(&self, field: &'f FieldCell) -> Cow<'f, ValueFormat>
    where
        'a: 'f,
    {
        match self.changing_unit(field) {
            None => Cow::Borrowed(&field.format),
            Some(unit) => field.format.converted_by(unit.conversion()),
        }
    }

    /// The unit of `field`, if it is read in the data or chosen in its list; `None` for the one
    /// that its format knows.
    fn changing_unit<'f>(&self, field: &'f FieldCell) -> Option<DataUnit<'f>>
    where
        'a: 'f,
    {
        let listed = self.listed_unit(field).map(|(unit, _)| unit);
        match field.units() {
            Some(units) => Some(listed.unwrap_or_else(|| self.unit(units))),
            None => listed.filter(|unit| unit.chosen_name().is_some()),
        }
    }

    /// The unit of the value of `field`, with the one chosen, and those of its list; `None` if it
    /// has no list, as for a unit that the catalogue does not know.
    fn listed_unit<'f>(&self, field: &'f FieldCell) -> Option<(DataUnit<'f>, &'f KnownUnits)>
    where
        'a: 'f,
    {
        let own = field.unit.as_deref();
        let own = own.filter(|unit| unit.place == UnitPlace::List)?;
        let (unit, known) = match (&own.source, &own.pick) {
            (Some(units), _) => (self.unit(units), units.known()?),
            (None, Some(pick)) => (pick.known.unit(Some(&pick.own)), &*pick.known),
            (None, None) => return None,
        };
        let unit = unit.shown_among(known, self.view.units.of(field.attr));
        unit.is_known().then_some((unit, known))
    }

    /// What follows the widget of `field`: its unit, or the list of its units.
    pub fn unit_after<'f>(&self, field: &'f FieldCell) -> UnitAfter<'f>
    where
        'a: 'f,
    {
        if field.unit_place() == UnitPlace::Label {
            return UnitAfter::Nothing;
        }
        let unit = self.shown_unit(field);
        match (self.listed_unit(field), unit.symbol, unit.suffix()) {
            (Some(_), Some(symbol), _) => UnitAfter::List(symbol),
            (None, _, Some(symbol)) => UnitAfter::Text(symbol),
            _ => UnitAfter::Nothing,
        }
    }

    /// The units that the list of `field` proposes after « default unit »: none without list.
    pub fn unit_entries<'f>(&self, field: &'f FieldCell) -> Vec<UnitChoice<'f>>
    where
        'a: 'f,
    {
        let Some((unit, known)) = self.listed_unit(field) else {
            return Vec::new();
        };
        let chosen = self.chosen_unit(field, unit);
        (known.alternatives(unit))
            .map(|(name, symbol)| UnitChoice {
                name,
                symbol,
                is_chosen: chosen == Some(name),
            })
            .collect()
    }

    /// The intent that shows the value of `field` in the unit of name `unit`, one of its list;
    /// `None`: the unit by default.
    pub fn choose_unit(&self, field: &FieldCell, unit: Option<&str>) -> Intent {
        let former = (self.listed_unit(field)).and_then(|(unit, _)| self.chosen_unit(field, unit));
        let intent = FormIntent::ChooseUnit {
            attr: field.attr,
            former: former.map(str::to_owned),
            unit: unit.map(str::to_owned),
        };
        // Of the view, whatever the object that holds the value.
        Intent::form(&self.view.id, intent)
    }

    /// The symbol of the unit in which `field` is typed, if it has one.
    pub fn unit_symbol<'f>(&self, field: &'f FieldCell) -> Option<&'f str>
    where
        'a: 'f,
    {
        self.shown_unit(field).symbol
    }

    /// The unit in which `field` is shown.
    fn shown_unit<'f>(&self, field: &'f FieldCell) -> ShownUnit<'f>
    where
        'a: 'f,
    {
        match (self.changing_unit(field), &field.unit) {
            (Some(unit), _) => unit.shown(),
            (None, Some(unit)) => unit.symbols.with(field.format.conversion),
            (None, None) => ShownUnit::default(),
        }
    }

    /// The tooltip of `field`, a number converted or rounded: its complete value and that of the
    /// model. `None` while it is typed.
    pub fn hint(&self, field: &FieldCell) -> Option<String> {
        let field = self.shown_field(field);
        if self.text_typed(field).is_some() {
            return None;
        }
        let format = self.format(field);
        format.hint(self.field_value(field), self.shown_unit(field))
    }

    /// The unit of the values of the object of this form, among those of `units`.
    fn unit<'f>(&self, units: &'f UnitSource) -> DataUnit<'f>
    where
        'a: 'f,
    {
        let above = match self.place() {
            Some(place) => self.container(place),
            // The object of a cell that has none yet: its row would hold it.
            None => self.field_place(),
        };
        units.unit(above.and_then(|above| self.unit_name_at(above, units.from())))
    }

    /// The symbol of the unit of the objects of the content of `path`, for the header of their
    /// table.
    pub(super) fn content_unit<'f>(
        &self,
        path: &ContentPath,
        units: &'f UnitSource,
    ) -> Option<&'f str>
    where
        'a: 'f,
    {
        let holder = self.holder_place(path)?;
        units.unit(self.unit_name_at(holder, units.from())).symbol()
    }

    /// The name of the unit of the values of `obj`, an object of `store`: that of the document, or
    /// that of a draft.
    pub(super) fn unit_name_of(
        &self,
        store: &Store,
        obj: ObjectId,
        from: UnitFrom,
    ) -> Option<&'a str> {
        let place = match std::ptr::eq(store, self.store) {
            true => Place::Document(obj),
            false => Place::Draft(self.view.reference_of(store)?, obj),
        };
        self.unit_name_at(self.container(place)?, from)
    }

    /// The name of the unit that `place`, or its nearest container of the class of `from`, gives.
    fn unit_name_at(&self, place: Place, from: UnitFrom) -> Option<&'a str> {
        let giver = std::iter::successors(Some(place), |&at| self.container(at)).find(|&at| {
            let (store, obj) = self.at(at);
            store
                .model()
                .is_subclass_of(store.class_of(obj), from.class)
        })?;
        unit_name(if self.is_shown(giver) {
            self.owned(Owner::Shown).copy_value(from.attr)
        } else {
            let (store, obj) = self.at(giver);
            store.get(obj, from.attr)
        })
    }

    /// The place of the object that holds the content of `path`.
    fn holder_place(&self, path: &ContentPath) -> Option<Place> {
        let (_, holder, id) = self.view.content_holder(self.store, path)?;
        match id(holder) {
            ContentId::Document(obj) => Some(Place::Document(obj)),
            ContentId::Draft(obj) => self.in_draft(path.root(), obj),
        }
    }
}
