//! The columns of a table view: those of each class of its rows. Two classes share the column of
//! their properties of the same name, where each row shows the property of its class.

use ortelia_config::{
    Align, CheckedApp, CheckedColumn, CheckedTable, CheckedWidget, ColumnShown, Conversion, SetId,
    Shown,
};
use ortelia_model::metamodel::{AttrType, ClassId, Model};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::Feature;
use ortelia_model::value::{Value, Values};

use super::filters::ColumnFilter;
use super::{CELL_ICON_ROOM, CellLayout, SortCriteria, first_sort};
use crate::cell_style::ListStyles;
use crate::fold::{fold, fold_into, push_cell};
use crate::format::{
    COORDINATE_WIDTH, Cell, Conventions, ValueFormat, converted_number, default_align,
    default_width,
};
use crate::labels::{LabelLookup, with_unit};
use crate::object_icon::CellIcons;
use crate::object_label::ObjectLabels;
use crate::sections::ClassSections;
use crate::session::ColumnName;
use crate::shown::link_text;
use crate::sort_key::SortKey;
use crate::tree::nearest_container;
use crate::units::{DataUnit, Symbols, UnitSource};

/// A column of a table.
#[derive(Debug, Clone)]
pub struct Column {
    /// What it shows for its first class: names the column in the sort.
    pub(super) shown: ColumnShown,
    header: String,
    /// The class that gives its label: that of the list, or its first class if the class of the
    /// list lacks the property; the class of the container for a column that shows one.
    label_class: ClassId,
    cell_layout: CellLayout,
    pub(super) width: f32,
    /// `false`: neither its header nor its cells are shown. It keeps its place among the others.
    pub(super) visible: bool,
    pub(super) declared: Declared,
    /// The rows that it keeps; `None`: all of them. Whoever changes it forgets the rows computed
    /// (`TableView::rows_for`).
    pub(super) filter: Option<ColumnFilter>,
    /// What it shows for the rows of each class that has it, in the order of the model.
    pub(super) sources: Vec<Source>,
    /// For each class of the model, the place of its source.
    places: Vec<Option<usize>>,
    /// The icons of its cells, if a class declares one.
    pub(super) icons: Option<CellIcons>,
    /// The styles of its cells.
    pub(super) styles: ListStyles,
}

/// What the presentation gives to a column, before the user changes it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Declared {
    pub(super) place: usize,
    pub(super) visible: bool,
    pub(super) width: f32,
}

/// What a column shows for the rows of a class.
#[derive(Debug, Clone)]
pub(super) struct Source {
    /// The class whose property is read: that of the rows, or of their container.
    class: ClassId,
    pub(super) shown: ColumnShown,
    /// The labels of the containers, for a column that shows them.
    labels: Option<ObjectLabels>,
    /// The type of the attribute, that of each value of a list; `None` for a reference or a label,
    /// shown as a text.
    pub(super) attr_type: Option<AttrType>,
    /// `true` for an attribute with several values.
    is_many: bool,
    pub(super) format: ValueFormat,
    /// `true`: its cells show their icon only.
    pub(super) hide_value: bool,
    /// See [`Source::compared`]; `None`: its values are compared as they are.
    aligned: Option<Aligned>,
    /// The units of its values, if they are read in the data: each cell shows its own.
    pub(super) units: Option<UnitSource>,
    /// The name of the unit that the column declares.
    imposed: Option<String>,
    /// The symbols of its unit, if it is not read in the data.
    symbols: Symbols,
}

/// How the numbers of a source compare to those of the others, when the classes of a column have
/// different units in the model and one is shown: all of them in the unit of the first class. The
/// numbers whose unit is read in the data stay in it, but are all decimal: they compare converted.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Aligned {
    /// From the unit of the source to that of the first class; `None` if it is the same.
    to_first: Option<Conversion>,
}

/// What a source reads for a row.
#[derive(Clone)]
pub(super) enum Held<'s> {
    /// The value of an attribute, absent or not; its list of values if it has several.
    Value(Value<'s>),
    /// The identifiers of the targets of a reference, or a label: not empty.
    Text(String),
}

impl Column {
    /// The label of the attribute, followed by its unit between parentheses; after that of its
    /// class if it is one of a container.
    pub fn header(&self) -> &str {
        &self.header
    }

    pub fn align(&self) -> Align {
        self.cell_layout.align
    }

    /// In points.
    pub fn width(&self) -> f32 {
        self.width
    }

    /// `true` if its cells keep room for an icon at their left edge, [`CELL_ICON_ROOM`], whether
    /// their row has one or not: their values stay aligned.
    pub fn has_icon_room(&self) -> bool {
        self.cell_layout.icon_room
    }

    /// `true` if its cells show their icon only, placed by [`Column::align`].
    pub fn hides_value(&self) -> bool {
        self.cell_layout.hides_value
    }

    /// How its cells are placed.
    pub fn cell_layout(&self) -> CellLayout {
        self.cell_layout
    }

    /// What it shows for the rows of `class`; `None` if the class does not have it.
    pub(super) fn source(&self, class: ClassId) -> Option<&Source> {
        let place = self.places[class.index()]?;
        Some(&self.sources[place])
    }

    /// Computes its texts in the language of `lookup`; those of the values described come from
    /// the presentations of `set`, if there is one. `true` if its values compare in another way than
    /// before, because of the units shown.
    pub(super) fn relabel(
        &mut self,
        app: &CheckedApp,
        model: &Model,
        set: Option<SetId>,
        lookup: &mut LabelLookup<'_>,
    ) -> bool {
        let conventions = Conventions::of(lookup.lang());
        for source in &mut self.sources {
            if let ColumnShown::Container { class, shown: None } = source.shown {
                let classes = model.concrete_classes_of(class).map(|c| c.id()).collect();
                source.labels = set.map(|set| ObjectLabels::new(app, model, set, classes, lookup));
            }
            if let Some(Shown::Attribute(attr)) = source.shown.property() {
                source.format.literals = lookup.literals(model.attribute(attr));
                let feature = set.and_then(|set| {
                    app.feature_of(model, set, source.class, Feature::Attribute(attr))
                });
                source.format.texts = lookup.value_texts(feature);
                let unit = lookup.unit(Feature::Attribute(attr), source.imposed.as_deref());
                source.format.conversion = unit.conversion;
                source.format.coordinate = unit.coordinate;
                source.symbols = unit.symbols();
                source.units = lookup.unit_source(Feature::Attribute(attr));
            }
            source.format.conventions = conventions;
        }
        let first = &self.sources[0];
        let is_shared = (self.sources.iter()).all(|s| s.symbols.shown == first.symbols.shown);
        let unit = first.symbols.with(first.format.conversion).suffix();
        let unit = unit.filter(|_| is_shared);
        let label = (self.shown.property()).map(|shown| {
            let label = lookup.shown(self.label_class, shown);
            with_unit(label, unit)
        });
        let class = (self.shown.container()).map(|class| lookup.class_label(class));
        self.header = match (class, label) {
            (Some(class), Some(label)) => conventions.of_class(&class, &label),
            (class, label) => class.or(label).unwrap_or_default(),
        };
        self.align_units(is_shared)
    }

    /// Brings [`Source::aligned`] up to date with the conversions; `true` if it changed. `is_shared`:
    /// all its classes are shown in one unit.
    fn align_units(&mut self, is_shared: bool) -> bool {
        let first = self.sources[0].format.conversion;
        let differ = (self.sources.iter()).any(|source| source.format.conversion != first);
        let aligned = |source: &Source| match source.units {
            Some(_) => Some(Aligned { to_first: None }),
            None => (is_shared && differ).then(|| Aligned {
                to_first: Conversion::between(source.format.conversion, first),
            }),
        };
        if (self.sources.iter()).all(|source| source.aligned == aligned(source)) {
            return false;
        }
        let was_bounded = self.bounded().is_some();
        for source in &mut self.sources {
            source.aligned = aligned(source);
        }
        // A filter of the other kind could not be shown.
        if self.bounded().is_some() != was_bounded {
            self.filter = None;
        }
        true
    }

    /// `true` if it shows the labels of the containers, which depend on the language.
    pub(super) fn shows_labels(&self) -> bool {
        self.shown.property().is_none()
    }
}

/// The texts of `list`, folded, one after the other: compared as one text, they are in the order of
/// [`SortKey::List`], as what separates them comes before any character.
fn folded_texts(list: Values<'_>) -> Box<str> {
    let mut texts = String::new();
    for (index, value) in list.iter().enumerate() {
        if index > 0 {
            texts.push('\0');
        }
        if let Value::Str(text) = value {
            fold_into(text, &mut texts);
        }
    }
    texts.into()
}

impl Source {
    /// The object that it reads for the row of `obj`: this one, or its container.
    #[inline]
    pub(super) fn read(&self, store: &Store, obj: ObjectId) -> Option<ObjectId> {
        match self.shown.container() {
            None => Some(obj),
            Some(class) => nearest_container(store, obj, class),
        }
    }

    /// What it reads for the row of `obj`; `None` without a container of its class, or for an empty
    /// text. Inlined: called for every row by the sort and the filters.
    #[inline]
    pub(super) fn held<'s>(&self, store: &'s Store, obj: ObjectId) -> Option<Held<'s>> {
        let read = self.read(store, obj)?;
        let text = match self.shown.property() {
            Some(Shown::Attribute(attr)) => return Some(Held::Value(store.get(read, attr))),
            Some(Shown::Link(reference)) => link_text(store, read, reference)?,
            None => self.labels.as_ref()?.text(store, read),
        };
        (!text.is_empty()).then_some(Held::Text(text))
    }

    /// The unit of its value for the row of `obj`; `None` if it is not read in the data.
    #[inline]
    pub(super) fn unit<'s>(&'s self, store: &'s Store, obj: ObjectId) -> Option<DataUnit<'s>> {
        let units = self.units.as_ref()?;
        Some(units.of(store, self.read(store, obj)?))
    }

    /// What it reads for the row of `obj`, with its unit (see [`Source::unit`]); `None` without value.
    #[inline]
    pub(super) fn measured<'s>(
        &'s self,
        store: &'s Store,
        obj: ObjectId,
    ) -> Option<(Held<'s>, Option<DataUnit<'s>>)> {
        match self.held(store, obj)? {
            Held::Value(Value::Unset) => None,
            held => Some((held, self.unit(store, obj))),
        }
    }

    /// What the sort and the filters compare for `value`, single or one of a list: itself, but for
    /// the numbers of a column whose classes have different units in the model, in the unit of the
    /// first one. A whole number whose unit is read in the data is a decimal one, as in another unit.
    #[inline]
    pub(super) fn compared<'s>(&self, value: Value<'s>) -> Value<'s> {
        let number = (self.aligned).and_then(|aligned| converted_number(value, aligned.to_first));
        number.map_or(value, Value::Float)
    }

    /// The type of what [`Source::compared`] gives.
    pub(super) fn compared_type(&self) -> Option<AttrType> {
        match self.attr_type {
            Some(AttrType::Int) if self.aligned.is_some() => Some(AttrType::Float),
            attr_type => attr_type,
        }
    }

    /// Adds to `row` what the filter of text searches for `obj`: the text of its cell, and the values
    /// that it leaves out of a long list; nothing for a check box, nor without value.
    pub(super) fn push_searched(&self, store: &Store, obj: ObjectId, row: &mut String) {
        if self.attr_type == Some(AttrType::Boolean) && !self.is_many {
            return;
        }
        let Some((held, unit)) = self.measured(store, obj) else {
            return;
        };
        if let Held::Value(value) = held {
            self.format.push_left_out(value, unit, row);
        }
        push_cell(self.cell_of(held, unit).text().unwrap_or_default(), row);
    }

    /// `true` if it is sorted by a text, or by a list of texts.
    pub(super) fn is_text(&self) -> bool {
        matches!(self.attr_type, None | Some(AttrType::String))
    }

    /// The text of `obj`, folded: what it gives to the sort if it shows a text, or a list of texts.
    /// `None` for a text absent, or a value of another type.
    pub(super) fn folded_text(&self, store: &Store, obj: ObjectId) -> Option<Box<str>> {
        let folded = |text: &str| fold(text).into_boxed_str();
        match self.held(store, obj)? {
            Held::Value(Value::Str(text)) => Some(folded(text)),
            Held::Value(Value::List(list)) if self.is_text() => Some(folded_texts(list)),
            Held::Value(_) => None,
            Held::Text(text) => Some(folded(&text)),
        }
    }

    /// What `obj` gives to the sort without [`Source::folded_text`].
    pub(super) fn sort_key<'s>(&'s self, store: &'s Store, obj: ObjectId) -> SortKey<'s> {
        // A text without folded text is absent: not read again.
        if self.is_text() {
            return SortKey::Absent;
        }
        match self.measured(store, obj) {
            Some((Held::Value(value), unit)) => {
                SortKey::of_each(value, |value| self.key_of(&Held::Value(value), unit))
            }
            Some((text, _)) => self.key_of(&text, None),
            None => SortKey::Absent,
        }
    }

    /// What `held`, single or a value of a list, gives to the sort; `unit`: see [`Source::unit`].
    pub(super) fn key_of<'s>(&self, held: &Held<'s>, unit: Option<DataUnit<'s>>) -> SortKey<'s> {
        let value = match held {
            Held::Value(value) => self.compared(*value),
            Held::Text(text) => return SortKey::Text(fold(text).into()),
        };
        let number = unit.and_then(|unit| converted_number(value, unit.to_first()));
        match (unit.zip(number), self.compared_type()) {
            (Some((unit, number)), _) => SortKey::Measure(unit.group(), number),
            (None, Some(attr_type)) => SortKey::of(value, attr_type),
            (None, None) => SortKey::Absent,
        }
    }

    /// The cell of `obj`, formatted now.
    pub(super) fn cell(&self, store: &Store, obj: ObjectId) -> Cell {
        (self.measured(store, obj)).map_or(Cell::Empty, |(held, unit)| self.cell_of(held, unit))
    }

    /// The cell of `held`; `unit`: see [`Source::unit`].
    pub(super) fn cell_of(&self, held: Held<'_>, unit: Option<DataUnit<'_>>) -> Cell {
        match (held, unit) {
            (Held::Value(value), Some(unit)) => self.format.cell_with(value, unit),
            (Held::Value(value), None) => self.format.cell(value),
            (Held::Text(text), _) => Cell::Text(text),
        }
    }

    /// What the tooltip of the cell of `obj` tells of a number converted or rounded.
    pub(super) fn hint(&self, store: &Store, obj: ObjectId) -> Option<String> {
        let Held::Value(value) = self.held(store, obj)? else {
            return None;
        };
        match self.unit(store, obj) {
            Some(unit) => self.format.hint(value, unit.shown()),
            None => (self.format).hint(value, self.symbols.with(self.format.conversion)),
        }
    }
}

/// The columns of a list of objects of `list_class`, without their texts, which [`Column::relabel`]
/// gives, and its first sort. Without `set`, the list has no presentation. With `choice`, the other
/// properties of its classes follow, hidden.
pub(super) fn columns_of(
    app: &CheckedApp,
    model: &Model,
    set: Option<SetId>,
    list_class: ClassId,
    choice: bool,
) -> (Vec<Column>, SortCriteria) {
    let mut classes: Vec<ClassId> = (model.concrete_classes_of(list_class))
        .map(|class| class.id())
        .collect();
    // Without any class of objects: the headers of an empty list.
    if classes.is_empty() {
        classes.push(list_class);
    }
    let mut shared = Vec::new();
    for &class in &classes {
        let section = set.and_then(|set| app.table_of(model, set, class));
        let declared = section.and_then(CheckedTable::declared_columns);
        for spec in declared.map_or_else(|| deduced_columns(model, class), <[_]>::to_vec) {
            share(&mut shared, model, class, spec);
        }
    }
    if choice {
        // A column declared stays as it is, for the classes that declare it.
        let declared: Vec<ColumnKey> = shared.iter().map(|&(key, _)| key).collect();
        for &class in &classes {
            for shown in Shown::all_of(model, class) {
                if !declared.contains(&column_key(shown.into(), model)) {
                    let mut spec = CheckedColumn::with_defaults(shown);
                    spec.hidden = true;
                    share(&mut shared, model, class, spec);
                }
            }
        }
    }
    let columns: Vec<Column> = (shared.into_iter().enumerate())
        .map(|(place, (_, specs))| column(app, model, set, list_class, specs, place))
        .collect();

    let sorts = (set.into_iter())
        .flat_map(|set| app.list_tables(model, set, list_class))
        .map(|table| &table.sort);
    // One column for the properties of a name.
    let sort = first_sort(sorts, |shown| {
        let key = column_key(shown, model);
        let column = (columns.iter()).find(|c| column_key(c.shown, model) == key)?;
        Some(column.shown)
    });
    (columns, sort)
}

/// What tells a column from the others: the class of the container that it shows, if it does, and
/// the name of the property.
type ColumnKey<'m> = (Option<ClassId>, Option<&'m str>);

fn column_key(shown: ColumnShown, model: &Model) -> ColumnKey<'_> {
    let property = shown.property();
    (shown.container(), property.map(|shown| shown.name(model)))
}

/// What names the column of `shown` in the session state, by names as in the presentation: the
/// class of its container and the property, empty for a label.
pub(super) fn session_name(shown: ColumnShown, model: &Model) -> ColumnName {
    let (class, property) = column_key(shown, model);
    ColumnName {
        of: class.map(|class| model.class_name(class).into_owned()),
        path: property.unwrap_or_default().to_owned(),
    }
}

/// The classes that share a column, and what each one declares.
type SharedColumn<'m> = (ColumnKey<'m>, Vec<(ClassId, CheckedColumn)>);

/// Adds the column `spec` of `class` to that of the same key, or after the others.
fn share<'m>(
    shared: &mut Vec<SharedColumn<'m>>,
    model: &'m Model,
    class: ClassId,
    spec: CheckedColumn,
) {
    let key = column_key(spec.shown, model);
    match shared.iter_mut().find(|(other, _)| *other == key) {
        Some((_, specs)) => specs.push((class, spec)),
        None => shared.push((key, vec![(class, spec)])),
    }
}

/// The columns of the rows of `class` when its presentation declares none: its attributes,
/// inherited ones first.
fn deduced_columns(model: &Model, class: ClassId) -> Vec<CheckedColumn> {
    (model.class(class).attributes().iter())
        .map(|attribute| CheckedColumn::with_defaults(Shown::Attribute(attribute.id())))
        .collect()
}

/// The column of the properties `specs` of the same key, one per class, at least one, at `place`
/// among the others.
fn column(
    app: &CheckedApp,
    model: &Model,
    set: Option<SetId>,
    list_class: ClassId,
    specs: Vec<(ClassId, CheckedColumn)>,
    place: usize,
) -> Column {
    // The first class that declares them.
    let width = specs.iter().find_map(|(_, spec)| spec.width);
    let align = specs.iter().find_map(|(_, spec)| spec.align);
    // Its header shows one unit, and its filter reads one kind of numbers.
    let decimals = specs.iter().find_map(|(_, spec)| spec.look.decimals);
    let imposed = specs.iter().find_map(|(_, spec)| spec.look.unit.clone());
    let visible = specs.iter().any(|(_, spec)| !spec.hidden);
    let icons = specs.iter().any(|(_, spec)| spec.icon.is_some());
    let icons = set.filter(|_| icons).map(|set| {
        let declared = specs
            .iter()
            .filter_map(|(class, spec)| Some((*class, spec.icon.as_ref()?)));
        CellIcons::new(app, model, set, declared)
    });
    let styles = (specs.iter()).filter_map(|(class, spec)| Some((*class, spec.style.as_deref()?)));
    let styles = ListStyles::new(ClassSections::new(model, styles));
    let mut places = vec![None; model.classes().len()];
    let mut sources = Vec::with_capacity(specs.len());
    for (class, spec) in specs {
        places[class.index()] = Some(sources.len());
        // The class of the rows, or of their container.
        let class = spec.shown.container().unwrap_or(class);
        let property = spec.shown.property();
        let attribute = property.and_then(Shown::attribute);
        let attr_type = attribute.map(|attr| model.attribute(attr).attr_type());
        // A text, as the form of the class shows it.
        let form = (set.filter(|_| attr_type == Some(AttrType::String)))
            .and_then(|set| app.form_of(model, set, class));
        let field = form.and_then(|form| form.field_of(property?));
        sources.push(Source {
            class,
            shown: spec.shown,
            labels: None,
            attr_type,
            is_many: attribute.is_some_and(|attr| model.attribute(attr).is_many()),
            format: ValueFormat {
                // `None`: the default pattern of the language, chosen by the format.
                pattern: spec.format,
                is_color: field.is_some_and(|(field, _)| field.widget == CheckedWidget::Color),
                decimals,
                ..ValueFormat::plain(Conventions::English)
            },
            imposed: imposed.clone(),
            symbols: Symbols::default(),
            hide_value: spec.hide_value,
            aligned: None,
            units: None,
        });
    }
    let shown = sources[0].shown;
    let owner = shown.own().map(|shown| match shown {
        Shown::Attribute(attr) => attr.owner(),
        Shown::Link(reference) => reference.owner(),
    });
    let label_class = match owner {
        Some(owner) if model.is_subclass_of(list_class, owner) => list_class,
        _ => sources[0].class,
    };
    // A reference, a label or a list has the alignment and the width of a text.
    let like = (sources[0].attr_type.filter(|_| !sources[0].is_many)).unwrap_or(AttrType::String);
    let hides_value = sources.iter().all(|source| source.hide_value);
    let cell_layout = CellLayout::new(align, default_align(like), icons.is_some(), hides_value);
    let icon_room = match cell_layout.icon_room {
        true => CELL_ICON_ROOM,
        false => 0.0,
    };
    let is_coordinate = !sources[0].is_many
        && (sources[0].shown.property().and_then(Shown::attribute))
            .is_some_and(|attr| model.attribute(attr).coordinate().is_some());
    let by_default = match is_coordinate {
        true => COORDINATE_WIDTH,
        false => default_width(like),
    };
    // At most 2 000 points (checked): exact as a float.
    let width = width.map_or(by_default + icon_room, |w| w as f32);
    Column {
        shown,
        header: String::new(),
        label_class,
        cell_layout,
        width,
        visible,
        declared: Declared {
            place,
            visible,
            width,
        },
        filter: None,
        sources,
        places,
        icons,
        styles,
    }
}
