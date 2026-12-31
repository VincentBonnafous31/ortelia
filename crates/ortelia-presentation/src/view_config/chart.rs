//! The series and the gaps that Apply writes in a chart, for its new data.

use ortelia_config::{ChartProposal, ViewData};
use ortelia_model::document::Edit;
use ortelia_model::metamodel::{AttrId, ClassId, Model};
use ortelia_model::store::{ObjectId, Position, StoreError};

use super::actions::ClassObjects;
use super::{class_named, reference, set_text};

/// What a chart draws of its list, by names.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ChartPlan {
    series: Drawn,
    gap: Option<Drawn>,
}

/// A series, or a gap.
#[derive(Debug, Clone, PartialEq)]
struct Drawn {
    /// The full name of its class.
    class: String,
    /// The keys of its attributes, and their names.
    attributes: Vec<(&'static str, String)>,
}

impl Drawn {
    fn new(model: &Model, class: ClassId, attributes: &[(&'static str, AttrId)]) -> Drawn {
        let name = |attr| model.attribute(attr).name().to_owned();
        Drawn {
            class: model.class_name(class).into_owned(),
            attributes: (attributes.iter())
                .map(|&(key, attr)| (key, name(attr)))
                .collect(),
        }
    }

    /// Adds it to the list `list` of the chart `widget`.
    fn write(
        &self,
        edit: &mut Edit<'_>,
        (widget, list): (ObjectId, &str),
        kind: &str,
        classes: &ClassObjects,
    ) -> Result<(), StoreError> {
        let list = reference(edit.store(), widget, list);
        let created = class_named(edit.store(), kind);
        let created = edit.create_child(widget, list, Position::End, created)?;
        let class = reference(edit.store(), created, "class");
        edit.set_link(created, class, classes.get(&self.class).copied())?;
        for (key, name) in &self.attributes {
            set_text(edit, created, key, name)?;
        }
        Ok(())
    }
}

impl ChartPlan {
    /// That of the list `data`; `None` if nothing of it can be drawn.
    pub(super) fn new(model: &Model, data: &ViewData) -> Option<ChartPlan> {
        let ChartProposal { series, gap } = ChartProposal::of(model, data.class)?;
        let gap = gap.map(|gap| {
            let end = gap.end.map(|end| ("end", end));
            let attributes: Vec<_> = [("start", gap.start)].into_iter().chain(end).collect();
            Drawn::new(model, gap.class, &attributes)
        });
        Some(ChartPlan {
            series: Drawn::new(model, series.class, &[("x", series.x), ("y", series.y)]),
            gap,
        })
    }

    /// The full names of the classes that it designates.
    pub(super) fn classes(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.series)
            .chain(&self.gap)
            .map(|drawn| &drawn.class)
    }

    /// Writes it in the chart `widget`, instead of what it draws; its thresholds, those of the data
    /// that it leaves, are removed.
    pub(super) fn write(
        &self,
        edit: &mut Edit<'_>,
        widget: ObjectId,
        classes: &ClassObjects,
    ) -> Result<(), StoreError> {
        for list in ["series", "gaps", "thresholds"] {
            let list = reference(edit.store(), widget, list);
            let old = edit.store().children(widget, list).to_vec();
            edit.delete_many(&old)?;
        }
        (self.series).write(edit, (widget, "series"), "Series", classes)?;
        if let Some(gap) = &self.gap {
            gap.write(edit, (widget, "gaps"), "Gap", classes)?;
        }
        Ok(())
    }
}
