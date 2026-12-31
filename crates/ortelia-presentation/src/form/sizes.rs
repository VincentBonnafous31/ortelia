//! The sizes that the user gives to the lists of a form shown with the form of their row (widget
//! `ContentWithForm`), and which of them ends the form of a view (specification `form-contents`).
//!
//! A size is kept for a reference, whatever the object that holds it and the depth where it is
//! shown: another object of the same class changes nothing. The interface bounds it when it draws,
//! for the bounds depend on the fonts and on the view; the size kept does not change.

use ortelia_config::FormSide;
use ortelia_model::metamodel::{Model, RefId};

use super::content::{ContentCell, Owner};
use super::{FormCell, FormIntent, FormRef, FormView};
use crate::Intent;
use crate::session::{FormSession, ListSession};

/// The sizes chosen in a form view: a few lists, searched linearly.
#[derive(Debug, Default)]
pub(super) struct ListSizes(Vec<ListSize>);

/// The size of the list of a reference, in points; `None` for the one it starts with.
#[derive(Debug)]
struct ListSize {
    reference: RefId,
    /// With the form of its row under it.
    height: Option<f32>,
    /// With the form of its row on its right.
    width: Option<f32>,
}

impl ListSizes {
    fn get(&self, reference: RefId, side: FormSide) -> Option<f32> {
        let list = self.0.iter().find(|list| list.reference == reference)?;
        match side {
            FormSide::Below => list.height,
            FormSide::Right => list.width,
        }
    }

    /// Keeps `size`, unless it is not one: the list then starts again.
    pub(super) fn set(&mut self, reference: RefId, side: FormSide, size: Option<f32>) {
        let size = size.filter(|size| size.is_finite() && *size > 0.0);
        let index = match self.0.iter().position(|list| list.reference == reference) {
            Some(index) => index,
            None => {
                self.0.push(ListSize {
                    reference,
                    height: None,
                    width: None,
                });
                self.0.len() - 1
            }
        };
        match side {
            FormSide::Below => self.0[index].height = size,
            FormSide::Right => self.0[index].width = size,
        }
    }
}

impl FormView {
    /// The sizes chosen, and the units of the fields, for the session state; `None` without choice.
    /// The identifiers of `model` last as long as it does: the names go to the file.
    pub(crate) fn session(&self, model: &Model) -> Option<FormSession> {
        let lists: Vec<ListSession> = (self.sizes.0.iter())
            .filter(|list| list.height.is_some() || list.width.is_some())
            .map(|list| ListSession {
                class: model.class_name(list.reference.owner()).into_owned(),
                reference: model.reference(list.reference).name().to_owned(),
                height: list.height,
                width: list.width,
            })
            .collect();
        let session = FormSession {
            lists,
            units: self.units.session(model),
            coordinates: self.units.coordinates().map(str::to_owned),
        };
        (session != FormSession::default()).then_some(session)
    }

    /// Takes the choices of `saved`, but those of the lists and of the fields that `model` does not
    /// have.
    pub(crate) fn restore(&mut self, saved: &FormSession, model: &Model) {
        self.units.restore(&saved.units, model);
        self.units.choose_coordinates(saved.coordinates.clone());
        self.stale_texts |= saved.coordinates.is_some();
        for list in &saved.lists {
            let class = model.class_id(&list.class);
            let reference = class.and_then(|class| model.class(class).reference(&list.reference));
            if let Some(reference) = reference {
                self.sizes.set(reference, FormSide::Below, list.height);
                self.sizes.set(reference, FormSide::Right, list.width);
            }
        }
    }
}

impl FormRef<'_> {
    /// The size that the user gave to the list of `cell`, shown with the form of its row: its
    /// height, or its width if this form is on its right. `None`: the one it starts with.
    pub fn list_size(&self, cell: &ContentCell) -> Option<f32> {
        self.view.sizes.get(cell.reference(), cell.form_side()?)
    }

    /// The intent that gives `size` to the list of `cell`, or the one it starts with; `None` for a
    /// list without the form of its row.
    pub fn resize_intent(&self, cell: &ContentCell, size: Option<f32>) -> Option<Intent> {
        Some(self.intent(FormIntent::ResizeList {
            reference: cell.reference(),
            side: cell.form_side()?,
            size,
        }))
    }

    /// `true` if the list of `cell` and the form of its row fill what the rest of the view leaves:
    /// it is the last element of the form of the object shown. As declared, not as shown: an element
    /// that a condition hides does not change how the list is drawn.
    pub fn fills_view(&self, cell: &ContentCell) -> bool {
        if self.owner != Owner::Shown || cell.form_side().is_none() {
            return false;
        }
        // The cell itself, as `==` compares two objects in Java: a tab may show the same reference.
        // It is alone on its line, as any list.
        let last = self.form.and_then(|grid| grid.cells.last());
        matches!(last, Some(FormCell::Content(last)) if std::ptr::eq(last, cell))
    }
}
