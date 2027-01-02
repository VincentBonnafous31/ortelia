//! The cells of a form, built from its definition: the grid, the fields, the lists of a reference,
//! and the search of a cell by what it shows.

use std::borrow::Cow;
use std::sync::Arc;

use ortelia_config::{
    Align, CheckedApp, CheckedCell, CheckedElement, CheckedField, CheckedGrid, CheckedWidget,
    CitedChooser, CreatorId, NumberLook, SetId, Shown, UnitPlace, deduced_form,
};
use ortelia_model::condition::CheckedCondition;
use ortelia_model::metamodel::{AttrId, AttrType, ClassId, Model, RefId};
use ortelia_model::validation::Feature;

use super::content::{ContentCell, Owner};
use super::layout::TabsCell;
use super::typing;
use crate::chooser::FieldChooser;
use crate::format::{Conventions, ValueFormat, align_of, is_reversible};
use crate::grid::CellSpec;
use crate::labels::{LabelLookup, with_unit};
use crate::units::{ShownUnit, Symbols, UnitPick, UnitSource};

/// A grid of a form: what each cell holds, and what it asks of the grid; the cells shown for
/// an object are placed by its [`FormLayout`](super::FormLayout).
#[derive(Debug)]
pub struct FormGrid {
    pub cells: Vec<FormCell>,
    /// How the columns share the width left (see [`Grid::new`]).
    pub(super) grow: Vec<f32>,
    /// What each cell asks of the grid, at the same index.
    pub(super) specs: Vec<CellSpec>,
    /// The condition under which each cell is shown; `None`: always. The two cells of a field
    /// share the same, evaluated once.
    pub(super) conditions: Vec<Option<Arc<CheckedCondition>>>,
}

/// What a cell of a form holds.
#[derive(Debug)]
pub enum FormCell {
    /// The label of a field, followed by the unit of its attribute.
    Label(String),
    /// The label of a field whose unit is read in the data (see
    /// [`FormRef::label_text`](super::FormRef::label_text)).
    UnitLabel(UnitLabel),
    /// The widget of a field.
    Widget(FieldCell),
    /// The field of a non-containment reference: a list of its targets, for a single
    /// reference, or the identifiers of its targets in a text field always disabled.
    Link(LinkCell),
    /// The field of a containment reference: the objects of its content, in rows.
    Content(ContentCell),
    /// A group: its title, and its own grid. A `Box`, as for `ViewContent::Table`: a grid is
    /// much larger than the other variants.
    Group {
        title: Option<String>,
        grid: Box<FormGrid>,
    },
    /// Tabs, of which one is shown at a time.
    Tabs(TabsCell),
    Separator,
    /// A fixed text.
    Text(String),
}

/// A label that the unit of the object shown follows.
#[derive(Debug)]
pub struct UnitLabel {
    /// Without the unit.
    pub(super) text: String,
    pub(super) units: UnitSource,
}

/// The field of a non-containment reference: a list of its targets (`ComboBox`), or a text
/// that cannot be edited (`TextField`).
#[derive(Debug, Clone)]
pub struct LinkCell {
    pub(super) reference: RefId,
    /// The index of the cell of its label, in the same grid.
    label_cell: usize,
    /// `true` for a list of the targets, `false` for a text.
    pub(super) list: bool,
    /// The chooser cited by the description of the reference: a button follows the list.
    pub(super) chooser: Option<FieldChooser>,
    /// The creator cited by the description of the reference: another button follows.
    pub(super) creator: Option<CreatorId>,
}

impl LinkCell {
    /// The reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// `true` if a button follows the list, which opens a choice dialog.
    pub fn has_chooser(&self) -> bool {
        self.chooser.is_some()
    }

    /// `true` if a button follows the list, which opens a creation dialog.
    pub fn has_creator(&self) -> bool {
        self.creator.is_some()
    }

    /// `true` if the reference is chosen in a list (`ComboBox`), `false` if it is shown as a
    /// text that cannot be edited.
    pub fn list(&self) -> bool {
        self.list
    }

    /// The index of the cell of its label, in the same grid: the interface links the widget to
    /// it, for the accessibility.
    pub fn label_cell(&self) -> usize {
        self.label_cell
    }
}

/// The kind of the widget of a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    TextField,
    TextArea {
        rows: u32,
    },
    NumberField,
    CheckBox,
    ComboBox,
    RadioGroup,
    DateField,
    DateTimeField,
    /// A swatch, then the code of the colour, a text.
    ColorField,
}

/// The widget of a field: the attribute it shows, and how.
#[derive(Debug, Clone)]
pub struct FieldCell {
    pub(super) attr: AttrId,
    pub(super) attr_type: AttrType,
    pub(super) kind: FieldKind,
    /// The index of the cell of its label, in the same grid: the interface links the widget to
    /// it, for the accessibility.
    pub(super) label_cell: usize,
    /// The alignment of its text: that of the type of its attribute, as in a table.
    pub(super) align: Align,
    /// The pattern of a date (that of the widget if it is reversible, else none: the default
    /// of the language), the labels of the literals of an enum, the texts of the values
    /// described.
    pub(super) format: ValueFormat,
    /// `false`: the description of the attribute makes its field read-only, in every form of
    /// the class.
    pub(super) editable: bool,
    /// The chooser cited by the description of the attribute: a button follows the widget.
    pub(super) chooser: Option<FieldChooser>,
    /// The creator cited by the description of the attribute: another button follows.
    pub(super) creator: Option<CreatorId>,
    /// For a field of a condition of the metamodel typed by its path, and for a list of units: how
    /// its value is kept in its attribute (see `typing`); else `None`.
    pub(super) typed: Option<typing::Typed>,
    /// Its unit; `None` for a value that is not a number and whose unit is not read in the data.
    pub(super) unit: Option<Box<FieldUnit>>,
    /// The titles of its list, each with the index of the entry that it precedes.
    pub(super) titles: Vec<(usize, String)>,
}

/// The unit of a field, and how it is shown.
#[derive(Debug, Clone)]
pub(super) struct FieldUnit {
    /// The units of its value, if they are read in the data (see `units`).
    pub(super) source: Option<UnitSource>,
    /// Its symbols, if it is not read in the data.
    pub(super) symbols: Symbols,
    pub(super) place: UnitPlace,
    /// The units that its list proposes, if it is not read in the data.
    pub(super) pick: Option<UnitPick>,
}

impl FieldCell {
    /// This field, in a row or in a table: its unit is in the label or in the header.
    pub(super) fn in_row(mut self) -> FieldCell {
        if let Some(unit) = &mut self.unit {
            unit.place = UnitPlace::Label;
            unit.pick = None;
        }
        self
    }

    /// The units of its value, if they are read in the data.
    pub(super) fn units(&self) -> Option<&UnitSource> {
        self.unit.as_ref()?.source.as_ref()
    }

    /// Where its unit is shown.
    pub(super) fn unit_place(&self) -> UnitPlace {
        (self.unit.as_ref()).map_or(UnitPlace::Label, |unit| unit.place)
    }

    pub fn kind(&self) -> FieldKind {
        self.kind
    }

    /// `true` if a button follows the widget, which opens a choice dialog.
    pub fn has_chooser(&self) -> bool {
        self.chooser.is_some()
    }

    /// `true` if a button follows the widget, which opens a creation dialog.
    pub fn has_creator(&self) -> bool {
        self.creator.is_some()
    }

    /// `true` for a field whose text is read when it loses the focus: a number, a date, a
    /// date-time. The text of a text field is the value itself.
    pub(super) fn reads_on_commit(&self) -> bool {
        matches!(
            self.kind,
            FieldKind::NumberField | FieldKind::DateField | FieldKind::DateTimeField
        )
    }

    /// The index of the cell of the label of the field, in its grid.
    pub fn label_cell(&self) -> usize {
        self.label_cell
    }

    /// The alignment of the text of a text, number or date field.
    pub fn align(&self) -> Align {
        self.align
    }

    /// The entries of its list: the labels of the literals of an enum, in their order, or the
    /// symbols of the units; empty for another type.
    pub fn choices(&self) -> &[String] {
        &self.format.literals
    }

    /// The title that precedes the entry `choice` of its list, if a group starts there.
    pub fn title(&self, choice: usize) -> Option<&str> {
        let title = self.titles.iter().find(|(first, _)| *first == choice);
        title.map(|(_, title)| title.as_str())
    }
}

/// The value a widget shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// The text of a text, number, date or date-time field; empty without value.
    Text(String),
    /// A check box; `None`: indeterminate, without value.
    Check(Option<bool>),
    /// The literal of an enum: its index, `None` without value, and its label, empty without
    /// value.
    Choice {
        selected: Option<usize>,
        text: String,
    },
}

impl FormGrid {
    /// Its cells, each with the grid that holds it: those of a group or of tabs are in its place,
    /// those of the tabs that are not current included.
    pub(super) fn every_cell(&self) -> impl Iterator<Item = (&FormGrid, &FormCell)> {
        // A stack of the grids being walked, not a recursion: an iterator has a single type.
        let mut walked = vec![(self, self.cells.iter())];
        std::iter::from_fn(move || {
            loop {
                let (grid, cells) = walked.last_mut()?;
                let grid: &FormGrid = grid;
                match cells.next() {
                    None => {
                        walked.pop();
                    }
                    Some(FormCell::Group { grid, .. }) => walked.push((&**grid, grid.cells.iter())),
                    Some(FormCell::Tabs(tabs)) => {
                        // The last one pushed is the first one walked.
                        walked.extend(
                            tabs.tabs
                                .iter()
                                .rev()
                                .map(|t| (&t.grid, t.grid.cells.iter())),
                        );
                    }
                    Some(cell) => return Some((grid, cell)),
                }
            }
        })
    }
}

/// Adds to `targets` the target class of each list of a reference in `grid`.
pub(super) fn list_targets(grid: &FormGrid, model: &Model, targets: &mut Vec<ClassId>) {
    targets.extend(grid.every_cell().filter_map(|(_, cell)| {
        let reference = match cell {
            FormCell::Link(link) if link.list => link.reference,
            FormCell::Content(content) if content.has_row_icons() => content.reference(),
            _ => return None,
        };
        Some(model.reference(reference).target())
    }));
}

/// `true` if a field of `grid` has a button that opens the tree chooser of index `chooser`.
pub(super) fn grid_cites(grid: &FormGrid, chooser: usize) -> bool {
    (grid.every_cell()).any(|(_, cell)| cell_cites(cell, chooser))
}

/// `true` if the field of `cell` has a button that opens the tree chooser of index `chooser`.
pub(super) fn cell_cites(cell: &FormCell, chooser: usize) -> bool {
    let cited = match cell {
        FormCell::Widget(field) => field.chooser.as_ref(),
        FormCell::Link(link) => link.chooser.as_ref(),
        _ => None,
    };
    matches!(cited, Some(FieldChooser::Tree { id, .. }) if id.index() == chooser)
}

/// The form of the presentation of `class`, or of its nearest super class that declares one, or else
/// the form deduced from the model, with its containments if `contents`.
pub(super) fn checked_form<'a>(
    app: &'a CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
    contents: bool,
) -> Cow<'a, CheckedGrid> {
    match app.form_of(model, set, class) {
        Some(form) => Cow::Borrowed(form),
        None => Cow::Owned(deduced_form(model, class, contents)),
    }
}

/// The form of `class`: that of its presentation, or of its nearest super class that declares
/// one, or else the form deduced from the model, with its containments if `contents`. The properties
/// `left_out` are not in it.
pub(super) fn form_of(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
    contents: bool,
    left_out: &[Feature],
    lookup: &mut LabelLookup<'_>,
) -> FormGrid {
    let checked = &checked_form(app, model, set, class, contents);
    let mut builder = Builder {
        app,
        model,
        set,
        class,
        conventions: Conventions::of(lookup.lang()),
        lookup,
        tabs_count: 0,
        left_out,
    };
    builder.grid(checked)
}

/// What the flattening of a checked grid needs.
pub(super) struct Builder<'a, 'b> {
    pub(super) app: &'a CheckedApp,
    pub(super) model: &'a Model,
    /// The set of presentations of the forms and of the descriptions.
    pub(super) set: SetId,
    pub(super) class: ClassId,
    pub(super) conventions: Conventions,
    pub(super) lookup: &'a mut LabelLookup<'b>,
    /// The number of elements `Tabs` built so far.
    pub(super) tabs_count: usize,
    /// The properties left out of the grid: a tree shows their contents, or a table shows them.
    pub(super) left_out: &'a [Feature],
}

impl Builder<'_, '_> {
    /// Flattens a checked grid into cells: two per field, one per other element.
    pub(super) fn grid(&mut self, checked: &CheckedGrid) -> FormGrid {
        let mut cells = Vec::new();
        let mut specs = Vec::new();
        let mut conditions = Vec::new();
        for element in &checked.elements {
            match element {
                CheckedElement::Field(field) if self.left_out.contains(&field.shown.feature()) => {}
                CheckedElement::Field(field) => {
                    let label_cell = cells.len();
                    let units = self.lookup.unit_source(field.shown.feature());
                    cells.push(match units {
                        _ if unit_place(field) != UnitPlace::Label => {
                            FormCell::Label(self.bare_label(field))
                        }
                        Some(units) => FormCell::UnitLabel(UnitLabel {
                            text: self.bare_label(field),
                            units,
                        }),
                        None => FormCell::Label(self.label(field)),
                    });
                    specs.push(spec(&field.label_cell));
                    cells.push(match field.shown {
                        Shown::Attribute(attr) => {
                            FormCell::Widget(self.field(field, attr, label_cell))
                        }
                        Shown::Link(reference) => {
                            FormCell::Link(self.link(field, reference, label_cell))
                        }
                    });
                    specs.push(spec(&field.cell));
                    let visible = field.visible.clone().map(Arc::new);
                    conditions.extend([visible.clone(), visible]);
                }
                CheckedElement::Content(content)
                    if (self.left_out).contains(&Feature::Reference(content.reference)) => {}
                CheckedElement::Content(content) => {
                    let visible = content.visible.clone().map(Arc::new);
                    for (cell, spec) in self.content(content, checked.grow.len()) {
                        cells.push(cell);
                        specs.push(spec);
                        conditions.push(visible.clone());
                    }
                }
                CheckedElement::Group {
                    label,
                    grid,
                    cell,
                    visible,
                } => {
                    let inner = self.grid(grid);
                    // Everything it holds is left out: no empty frame.
                    if inner.cells.is_empty() && !grid.elements.is_empty() {
                        continue;
                    }
                    let title = label.as_deref().map(|key| self.lookup.key(key));
                    cells.push(FormCell::Group {
                        title,
                        grid: Box::new(inner),
                    });
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
                CheckedElement::Tabs {
                    tabs,
                    cell,
                    visible,
                } => {
                    cells.push(FormCell::Tabs(self.tabs(tabs)));
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
                CheckedElement::Separator { cell, visible } => {
                    cells.push(FormCell::Separator);
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
                CheckedElement::Text {
                    label,
                    cell,
                    visible,
                } => {
                    cells.push(FormCell::Text(self.lookup.key(label)));
                    specs.push(spec(cell));
                    conditions.push(visible.clone().map(Arc::new));
                }
            }
        }
        FormGrid {
            grow: checked.grow.clone(),
            cells,
            specs,
            conditions,
        }
    }

    /// The label of a field: the text of its key, or the label of its attribute, then the unit.
    pub(super) fn label(&mut self, field: &CheckedField) -> String {
        let label = self.bare_label(field);
        with_unit(label, self.unit(field).suffix())
    }

    /// The unit in which the value of a field is shown: the one that it declares, if it does.
    pub(super) fn unit(&self, field: &CheckedField) -> ShownUnit<'_> {
        let imposed = number_look(field).and_then(|look| look.unit.as_deref());
        self.lookup.unit(field.shown.feature(), imposed)
    }

    /// The label of a field without its unit.
    pub(super) fn bare_label(&mut self, field: &CheckedField) -> String {
        match &field.label {
            Some(key) => self.lookup.key(key),
            None => self.lookup.shown(self.class, field.shown),
        }
    }

    /// The widget of a field; the labels of the literals of an enum and the texts of the values
    /// described by the attribute are looked up here.
    pub(super) fn field(
        &mut self,
        field: &CheckedField,
        attr: AttrId,
        label_cell: usize,
    ) -> FieldCell {
        let (kind, pattern) = match &field.widget {
            CheckedWidget::TextField => (FieldKind::TextField, None),
            CheckedWidget::TextArea { rows } => (FieldKind::TextArea { rows: *rows }, None),
            CheckedWidget::NumberField { .. } => (FieldKind::NumberField, None),
            CheckedWidget::CheckBox => (FieldKind::CheckBox, None),
            CheckedWidget::ComboBox => (FieldKind::ComboBox, None),
            CheckedWidget::RadioGroup => (FieldKind::RadioGroup, None),
            CheckedWidget::Date(pattern) => (FieldKind::DateField, pattern.clone()),
            CheckedWidget::DateTime(pattern) => (FieldKind::DateTimeField, pattern.clone()),
            CheckedWidget::Color => (FieldKind::ColorField, None),
            CheckedWidget::Unit => (FieldKind::ComboBox, None),
        };
        let attribute = self.model.attribute(attr);
        let attr_type = attribute.attr_type();
        // One pattern to show and to read a date: one types what one sees. A pattern that could
        // not be read back (`MMMM yyyy`, `dd/MM/yy`) gives way to that of the language.
        let with_time = kind == FieldKind::DateTimeField;
        let pattern = pattern.filter(|p| is_reversible(p, with_time));
        let feature =
            self.app
                .feature_of(self.model, self.set, self.class, Feature::Attribute(attr));
        // A list of names, which the attribute holds as texts.
        let units = (field.widget == CheckedWidget::Unit).then(|| self.lookup.unit_list());
        let (literals, typed, titles) = match units {
            Some(list) => (
                list.symbols,
                Some(typing::Typed::Names(list.names)),
                list.groups,
            ),
            None => (self.lookup.literals(attribute), None, Vec::new()),
        };
        let unit = self.unit(field);
        let (conversion, coordinate) = (unit.conversion, unit.coordinate);
        let symbols = unit.symbols();
        let place = unit_place(field);
        let source = self.lookup.unit_source(Feature::Attribute(attr));
        FieldCell {
            attr,
            attr_type,
            kind,
            label_cell,
            align: align_of(attribute),
            format: ValueFormat {
                conventions: self.conventions,
                pattern,
                literals,
                texts: self.lookup.value_texts(feature),
                is_color: kind == FieldKind::ColorField,
                conversion,
                coordinate,
                decimals: number_look(field).and_then(|look| look.decimals),
            },
            // A list is shown by its text, which does not read back.
            editable: !attribute.is_many() && feature.is_none_or(|f| f.editable),
            chooser: feature.and_then(|f| self.chooser(f.chooser)),
            creator: feature.and_then(|f| f.creator),
            typed,
            unit: (attr_type.is_number() || source.is_some()).then(|| {
                Box::new(FieldUnit {
                    source,
                    symbols,
                    place,
                    pick: (place == UnitPlace::List)
                        .then(|| self.lookup.unit_pick(attr))
                        .flatten(),
                })
            }),
            titles,
        }
    }

    /// The field of a non-containment reference, with the chooser of its description.
    pub(super) fn link(
        &self,
        field: &CheckedField,
        reference: RefId,
        label_cell: usize,
    ) -> LinkCell {
        let feature = self.app.feature_of(
            self.model,
            self.set,
            self.class,
            Feature::Reference(reference),
        );
        LinkCell {
            reference,
            label_cell,
            list: field.widget == CheckedWidget::ComboBox,
            chooser: feature.and_then(|f| self.chooser(f.chooser)),
            creator: feature.and_then(|f| f.creator),
        }
    }

    /// The chooser that a description cites, with the source of a tree.
    fn chooser(&self, cited: Option<CitedChooser>) -> Option<FieldChooser> {
        Some(match cited? {
            CitedChooser::Tree(id) => FieldChooser::Tree {
                id,
                source: self.app.chooser(id).source.clone(),
            },
            CitedChooser::Image(id) => FieldChooser::Image(id),
            CitedChooser::File(id) => FieldChooser::File(id),
        })
    }
}

/// How `field` shows its numbers; `None` for another widget.
fn number_look(field: &CheckedField) -> Option<&NumberLook> {
    match &field.widget {
        CheckedWidget::NumberField { look, .. } => Some(look),
        _ => None,
    }
}

/// Where `field` shows its unit.
fn unit_place(field: &CheckedField) -> UnitPlace {
    match field.widget {
        CheckedWidget::NumberField { place, .. } => place,
        _ => UnitPlace::Label,
    }
}

/// What a cell checked asks of the grid.
pub(super) fn spec(cell: &CheckedCell) -> CellSpec {
    CellSpec {
        span: cell.span,
        new_row: cell.new_row,
    }
}

/// The classes of context of the conditions of a form: of the object shown, and of its rows.
pub(super) type OwnerClasses = Vec<(Owner, ClassId)>;

/// The class of context of the condition of `owner`, among `classes`.
pub(super) fn class_of_owner(classes: &[(Owner, ClassId)], owner: Owner) -> Option<ClassId> {
    let found = classes.iter().find(|(o, _)| *o == owner);
    found.map(|&(_, class)| class)
}

/// The first list of `reference` in `grid`.
pub(super) fn find_link_list(grid: &FormGrid, reference: RefId) -> Option<&LinkCell> {
    grid.every_cell().find_map(|(_, cell)| match cell {
        FormCell::Link(link) if link.list && link.reference == reference => Some(link),
        _ => None,
    })
}

/// `true` if `cell` is the widget or the list of `feature`.
pub(super) fn shows(cell: &FormCell, feature: Feature) -> bool {
    match (cell, feature) {
        (FormCell::Widget(field), Feature::Attribute(attr)) => field.attr == attr,
        (FormCell::Link(link), Feature::Reference(reference)) => link.reference == reference,
        _ => false,
    }
}

/// The first field of `feature` in `grid`, with the text of its label.
pub(super) fn find_labelled(grid: &FormGrid, feature: Feature) -> Option<(&str, &FormCell)> {
    grid.every_cell().find_map(|(grid, cell)| {
        let label_cell = match cell {
            FormCell::Widget(field) if shows(cell, feature) => field.label_cell,
            FormCell::Link(link) if shows(cell, feature) => link.label_cell,
            _ => return None,
        };
        match &grid.cells[label_cell] {
            FormCell::Label(text) | FormCell::UnitLabel(UnitLabel { text, .. }) => {
                Some((text.as_str(), cell))
            }
            _ => None,
        }
    })
}

/// The fields of a grid, in its order.
pub(super) fn form_fields(grid: &FormGrid) -> impl Iterator<Item = &FieldCell> {
    grid.every_cell().filter_map(|(_, cell)| match cell {
        FormCell::Widget(field) => Some(field),
        _ => None,
    })
}

/// The first field of `attr` in `grid`.
pub(super) fn find_field(grid: &FormGrid, attr: AttrId) -> Option<&FieldCell> {
    form_fields(grid).find(|field| field.attr == attr)
}
