//! The columns of a table view: those of each class of its rows. Two classes share the column of
//! their properties of the same name, where each row shows the property of its class.

use ortelia_config::{Align, CheckedApp, CheckedColumn, CheckedTable, SetId, Shown, SortOrder};
use ortelia_model::metamodel::{AttrType, ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::Value;

use super::{CELL_ICON_ROOM, SortCriteria};
use crate::fold::fold;
use crate::format::{Cell, Conventions, ValueFormat, default_align, default_width};
use crate::labels::{LabelLookup, with_unit};
use crate::object_icon::CellIcons;
use crate::shown::link_text;
use crate::sort_key::SortKey;

/// A column of a table.
#[derive(Debug, Clone)]
pub struct Column {
    /// The property of its first class: names the column in the sort.
    pub(super) shown: Shown,
    header: String,
    /// The class that gives its label: that of the list, or its first class if the class of the
    /// list lacks the property.
    label_class: ClassId,
    align: Align,
    pub(super) width: f32,
    /// What it shows for the rows of each class that has it, in the order of the model.
    pub(super) sources: Vec<Source>,
    /// For each class of the model, the place of its source.
    places: Vec<Option<usize>>,
    /// The icons of its cells, if a class declares one.
    pub(super) icons: Option<CellIcons>,
}

/// What a column shows for the rows of a class.
#[derive(Debug, Clone)]
pub(super) struct Source {
    class: ClassId,
    pub(super) shown: Shown,
    /// The type of the attribute; `None` for a reference, shown as a text.
    attr_type: Option<AttrType>,
    format: ValueFormat,
    /// `true`: its cells show their icon only.
    pub(super) hide_value: bool,
}

impl Column {
    /// The label of the attribute, followed by its unit between parentheses.
    pub fn header(&self) -> &str {
        &self.header
    }

    pub fn align(&self) -> Align {
        self.align
    }

    /// In points.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// `true` if its cells keep room for an icon at their left edge, [`CELL_ICON_ROOM`], whether
    /// their row has one or not: their values stay aligned.
    pub fn has_icon_room(&self) -> bool {
        self.icons.is_some() && !self.hides_value()
    }

    /// `true` if its cells show their icon only, placed by [`Column::align`].
    pub fn hides_value(&self) -> bool {
        hides_value(&self.sources)
    }

    /// What it shows for the rows of `class`; `None` if the class does not have it.
    pub(super) fn source(&self, class: ClassId) -> Option<&Source> {
        let place = self.places[class.index()]?;
        Some(&self.sources[place])
    }

    /// Computes its texts in the language of `lookup`; those of the values described come from
    /// the presentations of `set`, if there is one.
    pub(super) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        set: Option<SetId>,
        lookup: &mut LabelLookup<'_>,
    ) {
        let conventions = Conventions::of(lookup.lang());
        for source in &mut self.sources {
            if let Shown::Attribute(attr) = source.shown {
                source.format.literals = lookup.literals(model.attribute(attr).attr_type());
                let feature = set.and_then(|set| {
                    app.feature_of(model, set, source.class, Feature::Attribute(attr))
                });
                source.format.texts = lookup.value_texts(feature);
            }
            source.format.conventions = conventions;
        }
        let unit = |source: &Source| {
            let attr = source.shown.attribute()?;
            model.attribute(attr).unit()
        };
        let first = unit(&self.sources[0]);
        let is_shared = self.sources.iter().all(|source| unit(source) == first);
        self.header = with_unit(
            lookup.shown(self.label_class, self.shown),
            first.filter(|_| is_shared),
        );
    }
}

impl Source {
    /// `true` if it can hold text for the filter: not check boxes.
    pub(super) fn filterable(&self) -> bool {
        self.attr_type != Some(AttrType::Boolean)
    }

    /// `true` if it is sorted by a text: that of a reference is the identifiers of its targets.
    pub(super) fn is_text(&self) -> bool {
        matches!(self.attr_type, None | Some(AttrType::String))
    }

    /// The text of `obj`, folded: what it gives to the sort if it shows a text. `None` for a
    /// text absent, or a value of another type.
    pub(super) fn folded_text(&self, store: &Store, obj: ObjectId) -> Option<Box<str>> {
        let folded = |text: &str| fold(text).into_boxed_str();
        match self.shown {
            Shown::Attribute(attr) => match store.get(obj, attr) {
                Value::Str(text) => Some(folded(text)),
                _ => None,
            },
            // The identifiers of its targets.
            Shown::Link(reference) => link_text(store, obj, reference).map(|text| folded(&text)),
        }
    }

    /// What `obj` gives to the sort without [`Source::folded_text`].
    pub(super) fn sort_key<'s>(&self, store: &'s Store, obj: ObjectId) -> SortKey<'s> {
        match (self.shown, self.attr_type) {
            (Shown::Attribute(attr), Some(attr_type)) => {
                SortKey::of(store.get(obj, attr), attr_type)
            }
            _ => SortKey::Absent,
        }
    }

    /// The cell of `obj`, formatted now.
    pub(super) fn cell(&self, store: &Store, obj: ObjectId) -> Cell {
        match self.shown {
            Shown::Attribute(attr) => self.format.cell(store.get(obj, attr)),
            Shown::Link(reference) => {
                link_text(store, obj, reference).map_or(Cell::Empty, Cell::Text)
            }
        }
    }
}

fn hides_value(sources: &[Source]) -> bool {
    sources.iter().all(|source| source.hide_value)
}

/// The columns of a list of objects of `list_class`, without their texts, which [`Column::relabel`]
/// gives, and its first sort. Without `set`, the list has no presentation.
pub(super) fn columns_of(
    app: &CheckedApp,
    model: &Model,
    set: Option<SetId>,
    list_class: ClassId,
) -> (Vec<Column>, SortCriteria) {
    let mut classes: Vec<ClassId> = (model.concrete_classes_of(list_class))
        .map(|class| class.id())
        .collect();
    // Without any class of objects: the headers of an empty list.
    if classes.is_empty() {
        classes.push(list_class);
    }
    let section = |class: ClassId| app.table_of(model, set?, class);

    // The classes and their column of each name.
    let mut shared: Vec<(&str, Vec<(ClassId, CheckedColumn)>)> = Vec::new();
    for &class in &classes {
        for spec in declared_columns(section(class), model, class) {
            let name = spec.shown.name(model);
            match shared.iter_mut().find(|(other, _)| *other == name) {
                Some((_, specs)) => specs.push((class, spec)),
                None => shared.push((name, vec![(class, spec)])),
            }
        }
    }
    let columns: Vec<Column> = (shared.into_iter())
        .map(|(_, specs)| column(app, model, set, list_class, specs))
        .collect();

    // The first sort of which a criterion has a column.
    let sort = std::iter::once(list_class)
        .chain(classes)
        .filter_map(section)
        .map(|table| criteria(&table.sort, &columns, model))
        .find(|criteria| !criteria.is_empty());
    (columns, sort.unwrap_or_default())
}

/// The columns of the rows of `class`: those of `section`, the table of its presentation, or else
/// its attributes, inherited ones first.
fn declared_columns(
    section: Option<&CheckedTable>,
    model: &Model,
    class: ClassId,
) -> Vec<CheckedColumn> {
    match section {
        Some(table) => table.columns.clone(),
        None => (model.class(class).attributes().iter())
            .map(|attribute| CheckedColumn {
                icon: None,
                hide_value: false,
                shown: Shown::Attribute(attribute.id()),
                width: None,
                align: None,
                format: None,
            })
            .collect(),
    }
}

/// The criteria of `sort` that have a column, by the name of their property.
fn criteria(sort: &[(Shown, SortOrder)], columns: &[Column], model: &Model) -> SortCriteria {
    (sort.iter())
        .filter_map(|&(shown, order)| {
            let name = shown.name(model);
            let column = columns.iter().find(|c| c.shown.name(model) == name)?;
            Some((column.shown, order))
        })
        .collect()
}

/// The column of the properties `specs` of the same name, one per class, at least one.
fn column(
    app: &CheckedApp,
    model: &Model,
    set: Option<SetId>,
    list_class: ClassId,
    specs: Vec<(ClassId, CheckedColumn)>,
) -> Column {
    // The first class that declares them.
    let width = specs.iter().find_map(|(_, spec)| spec.width);
    let align = specs.iter().find_map(|(_, spec)| spec.align);
    let icons = specs.iter().any(|(_, spec)| spec.icon.is_some());
    let icons = set.filter(|_| icons).map(|set| {
        let declared = specs
            .iter()
            .filter_map(|(class, spec)| Some((*class, spec.icon.as_ref()?)));
        CellIcons::new(app, model, set, declared)
    });
    let mut places = vec![None; model.classes().len()];
    let mut sources = Vec::with_capacity(specs.len());
    for (class, spec) in specs {
        places[class.index()] = Some(sources.len());
        let attribute = spec.shown.attribute();
        sources.push(Source {
            class,
            shown: spec.shown,
            attr_type: attribute.map(|attr| model.attribute(attr).attr_type()),
            format: ValueFormat {
                conventions: Conventions::English,
                // `None`: the default pattern of the language, chosen by the format.
                pattern: spec.format,
                literals: Vec::new(),
                texts: Vec::new(),
            },
            hide_value: spec.hide_value,
        });
    }
    let shown = sources[0].shown;
    let owner = match shown {
        Shown::Attribute(attr) => attr.owner(),
        Shown::Link(reference) => reference.owner(),
    };
    let label_class = match model.is_subclass_of(list_class, owner) {
        true => list_class,
        false => sources[0].class,
    };
    // A reference has the alignment and the width of a text.
    let like = sources[0].attr_type.unwrap_or(AttrType::String);
    let hides_value = hides_value(&sources);
    let default_align = match hides_value {
        // An icon alone.
        true => Align::Center,
        false => default_align(like),
    };
    let icon_room = match icons.is_some() && !hides_value {
        true => CELL_ICON_ROOM,
        false => 0.0,
    };
    Column {
        shown,
        header: String::new(),
        label_class,
        align: align.unwrap_or(default_align),
        // At most 2 000 points (checked): exact as a float.
        width: width.map_or(default_width(like) + icon_room, |w| w as f32),
        sources,
        places,
        icons,
    }
}
