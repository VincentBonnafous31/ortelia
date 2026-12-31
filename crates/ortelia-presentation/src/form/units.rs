//! The units that a form reads in the data (`unitFrom`): that of a field depends on the container
//! of its object, read in the working copy. The unit chosen for a sensor is at once that of its
//! measurements, before Apply.

use std::borrow::Cow;

use ortelia_model::metamodel::UnitFrom;
use ortelia_model::store::{ObjectId, Store};

use super::FormRef;
use super::cells::{FieldCell, FormCell};
use super::choosing::Place;
use super::content::{ContentId, ContentPath, Owner, RowField};
use crate::format::ValueFormat;
use crate::labels::with_unit;
use crate::units::{DataUnit, UnitSource, unit_name};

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
        match &field.cell {
            FormCell::Widget(FieldCell {
                units: Some(units), ..
            }) => self.with_unit(&field.label, units),
            _ => Cow::Borrowed(&field.label),
        }
    }

    fn with_unit<'f>(&self, label: &'f str, units: &UnitSource) -> Cow<'f, str> {
        match self.unit(units).symbol() {
            Some(symbol) => Cow::Owned(with_unit(label.to_owned(), Some(symbol))),
            None => Cow::Borrowed(label),
        }
    }

    /// How the value of `field` is shown and read: in the unit of the object of this form.
    pub(super) fn format<'f>(&self, field: &'f FieldCell) -> Cow<'f, ValueFormat> {
        match &field.units {
            None => Cow::Borrowed(&field.format),
            Some(units) => field.format.converted_by(self.unit(units).conversion()),
        }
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
