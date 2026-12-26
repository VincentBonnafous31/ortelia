//! The content field of a form: the objects of a containment reference of the object shown, in
//! rows, each with the list of its class, its fields and its buttons (specification
//! `form-contents`).
//!
//! The rows are read in the document as long as the content has not changed: showing a content
//! copies nothing. The first change of a content (a class chosen, an object added, removed or
//! moved, a value) copies it into a [`Draft`], and changes the draft; Apply grafts each draft in
//! place of its branch, in the transaction of the other values (design D121 to D125).
//!
//! An object of a row is named by a [`ContentId`]: its identifier in the document, or in the
//! draft, which has a store of its own. An identifier of the document received while the draft
//! exists is translated by the draft ([`FormView::translate`]).

use std::collections::HashMap;
use std::sync::Arc;

use ortelia_config::{
    CheckedApp, CheckedContentField, CheckedContentWidget, CheckedElement, CheckedField,
    CheckedGrid, CheckedMenuEntry, SetId, Shown, default_widget,
};
use ortelia_model::condition::{CheckedCondition, Evaluator};
use ortelia_model::document::{Change, Document, OwnedValue, Target};
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::{Edits, Feature, validate_object};

use super::creation::Created;
use super::table::ColumnsContent;
use super::{
    Builder, CalendarState, FormCell, FormGrid, FormIntent, FormLayout, FormView, deduced_form,
    spec,
};
use crate::format::Conventions;
use crate::grid::CellSpec;
use crate::labels::LabelLookup;
use crate::validation::ValidationState;

/// An object of a content: in the document while its content has not changed, in the draft of
/// the content after. A sum type, like a `std::variant` in C++: an identifier of the document
/// never passes for one of the draft, whose store starts at zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentId {
    Document(ObjectId),
    Draft(ObjectId),
}

impl ContentId {
    /// The object `obj` of the same store.
    pub(super) fn beside(self, obj: ObjectId) -> ContentId {
        match self {
            ContentId::Document(_) => ContentId::Document(obj),
            ContentId::Draft(_) => ContentId::Draft(obj),
        }
    }
}

/// Where a class is chosen in a content: the object of a row, or the empty single reference
/// `reference` of `parent` (`None`: the object shown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Object(ContentId),
    Empty {
        parent: Option<ContentId>,
        reference: RefId,
    },
}

/// Who a field of a form belongs to: the object shown, the object of a row of the content field
/// of the reference `field`, or that of a cell of this row. The text being typed and the calendar
/// open are kept under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Shown,
    Row {
        field: RefId,
        object: ContentId,
    },
    /// The object that designates `key` in the content `content`, in columns, of the row `row`:
    /// named by its place, for it may not exist yet.
    Cell {
        field: RefId,
        row: ContentId,
        content: RefId,
        key: ObjectId,
    },
}

impl Owner {
    /// The content field of a row or of a cell.
    pub(super) fn content_field(self) -> Option<RefId> {
        match self {
            Owner::Shown => None,
            Owner::Row { field, .. } | Owner::Cell { field, .. } => Some(field),
        }
    }
}

/// The widget of a content field: the containment reference whose objects it shows, in rows or in
/// a table.
#[derive(Debug, Clone)]
pub struct ContentCell {
    reference: RefId,
    /// What the table has above its rows (widget `ContentTable`); `None` for a content shown in
    /// rows.
    pub(super) table: Option<TableHead>,
}

/// What a table has above its rows.
#[derive(Debug, Clone, Default)]
pub(super) struct TableHead {
    /// Its label: it has no cell of its own, the table being as wide as the form.
    label: String,
    /// `true` for a table with a filter.
    pub(super) filter: bool,
    /// `true` for a table whose rows begin with the icon of their object.
    pub(super) object_icon: bool,
    /// The entries after its buttons, as declared.
    pub(super) toolbar: Vec<CheckedMenuEntry>,
}

impl ContentCell {
    /// The table of `reference` alone, for the form of a creation dialog.
    pub(super) fn table(reference: RefId) -> ContentCell {
        ContentCell {
            reference,
            table: Some(TableHead::default()),
        }
    }

    /// The containment reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// The label of a table, to draw above it; `None` for a content shown in rows, whose label
    /// is the cell before it.
    pub fn label(&self) -> Option<&str> {
        self.table.as_ref().map(|table| table.label.as_str())
    }

    /// `true` for a content shown in a table, `false` for one shown in rows.
    pub fn is_table(&self) -> bool {
        self.table.is_some()
    }

    /// `true` for a table whose rows begin with the icon of their object: it has a column for
    /// them, before the others (see [`FormRef::row_icons`]).
    pub fn has_row_icons(&self) -> bool {
        self.table.as_ref().is_some_and(|table| table.object_icon)
    }
}

/// The form of a row, for one class: the fields of the form of the class one after the other,
/// groups flattened, without separator nor fixed text, then its content fields apart (design
/// D123). Built at the opening, and again at each change of language.
#[derive(Debug, Default)]
pub struct RowForm {
    pub fields: Vec<RowField>,
    /// The content fields.
    pub(super) contents: Vec<RowContent>,
    /// The fields and the content fields, in the order of the form.
    pub(super) order: Vec<RowPart>,
}

/// A field or a content field of a row form, by its index among them.
#[derive(Debug, Clone, Copy)]
pub(super) enum RowPart {
    Field(usize),
    Content(usize),
}

/// A content field of a row.
#[derive(Debug)]
pub(super) struct RowContent {
    pub(super) reference: RefId,
    /// Its label, empty if it is never shown (see [`Builder::label_contents`]), and the key of
    /// the one declared by the field.
    pub(super) label: String,
    pub(super) key: Option<String>,
    /// The conditions under which it is shown: that of the field and those of its groups, all
    /// of which must hold.
    visible: Vec<Arc<CheckedCondition>>,
    /// For the widget `ContentColumns`: its objects are cells of the row in a table.
    pub(super) columns: Option<ColumnsContent>,
}

impl RowContent {
    /// `true` for a list: a button adds to it.
    fn is_list(&self, model: &Model) -> bool {
        model.reference(self.reference).is_many()
    }
}

impl RowForm {
    fn push_field(&mut self, field: RowField) {
        self.order.push(RowPart::Field(self.fields.len()));
        self.fields.push(field);
    }

    fn push_content(&mut self, content: RowContent) {
        self.order.push(RowPart::Content(self.contents.len()));
        self.contents.push(content);
    }

    /// Removes the buttons that open a dialog after its fields.
    pub(super) fn remove_buttons(&mut self) {
        let columns = self.contents.iter_mut().filter_map(|c| c.columns.as_mut());
        let cells = columns.flat_map(|c| &mut c.form.fields);
        for field in self.fields.iter_mut().chain(cells) {
            match &mut field.cell {
                FormCell::Widget(field) => (field.chooser, field.creator) = (None, None),
                FormCell::Link(link) => (link.chooser, link.creator) = (None, None),
                _ => {}
            }
        }
    }

    /// The references that its content fields show.
    pub(super) fn content_references(&self) -> impl Iterator<Item = RefId> + '_ {
        self.contents.iter().map(|content| content.reference)
    }

    /// The contents that a table shows under its rows, for the one selected: those that are not
    /// cells.
    pub(super) fn detail(&self) -> impl Iterator<Item = &RowContent> {
        self.contents
            .iter()
            .filter(|content| content.columns.is_none())
    }
}

/// A field of a row: its label, then its widget.
#[derive(Debug)]
pub struct RowField {
    pub label: String,
    /// The key of the label declared by the field: two classes share a column by it.
    pub(super) key: Option<String>,
    /// A [`FormCell::Widget`] or a [`FormCell::Link`].
    pub cell: FormCell,
    /// The conditions under which it is shown: that of the field and those of its groups.
    visible: Vec<Arc<CheckedCondition>>,
}

impl RowField {
    /// The property it shows.
    pub(super) fn feature(&self) -> Option<Feature> {
        match &self.cell {
            FormCell::Widget(field) => Some(Feature::Attribute(field.attr)),
            FormCell::Link(link) => Some(Feature::Reference(link.reference)),
            _ => None,
        }
    }
}

/// A line of a content, as the interface draws it, from top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentLine {
    /// An object of the content.
    Row(RowLine),
    /// An empty single reference: a row whose list of the classes has the empty entry chosen.
    Empty {
        parent: Option<ContentId>,
        reference: RefId,
        depth: usize,
    },
    /// The button that adds an object at the end of a list.
    Add(AddLine),
}

impl ContentLine {
    /// The row of an object; `None` for another line.
    pub fn row(&self) -> Option<&RowLine> {
        match self {
            ContentLine::Row(row) => Some(row),
            _ => None,
        }
    }

    /// The depth of the line in the content: its shift.
    pub fn depth(&self) -> usize {
        match self {
            ContentLine::Row(row) => row.depth,
            ContentLine::Empty { depth, .. } => *depth,
            ContentLine::Add(add) => add.depth,
        }
    }
}

/// The row of an object of a content.
#[derive(Debug, Clone, PartialEq)]
pub struct RowLine {
    pub object: ContentId,
    /// Its object as the interface names its widgets: that of the document it is a copy of,
    /// once the content is copied. The copy at the first change keeps the focus and the cursor,
    /// and another object never gets what was typed in this row.
    pub key: ContentId,
    /// 0 for an object of the reference of the field, 1 for an object it contains, and so on.
    pub depth: usize,
    pub class: ClassId,
    /// The containment reference that holds the object.
    pub reference: RefId,
    /// The indices of the fields of the row form of its class shown for the object.
    pub fields: Vec<usize>,
    /// In a table, the indices of its contents in columns shown for the object.
    pub(super) contents: Vec<usize>,
    /// In a table, its other contents shown for the object, under the table once it is selected:
    /// the index of each one in the row form, and its lines.
    pub(crate) detail: Vec<(usize, Vec<ContentLine>)>,
    /// `true` for the object of a single reference: its list of the classes has the empty
    /// entry, which removes it.
    pub single: bool,
    /// The buttons that move it up and down, active or not; `None` out of an ordered list.
    pub moves: Option<(bool, bool)>,
    /// `true` for the object of a list: its button removes it.
    pub removable: bool,
    /// For a value among of an enum (a condition `In` of the metamodel), one box per literal,
    /// in their order: its name, and `true` if one of the values is this literal. The rows of
    /// those values are not shown. `None` for any other row.
    pub literals: Option<Vec<(String, bool)>>,
}

impl RowLine {
    /// The rows of its detail, in a table.
    pub(super) fn detail_rows(&self) -> impl Iterator<Item = &RowLine> {
        let lines = self.detail.iter().flat_map(|(_, lines)| lines);
        lines.filter_map(ContentLine::row)
    }
}

/// The rows among `lines`, each followed by those of its detail.
pub(super) fn every_row(lines: &[ContentLine]) -> impl Iterator<Item = &RowLine> {
    let rows = lines.iter().filter_map(ContentLine::row);
    rows.flat_map(|row| std::iter::once(row).chain(row.detail_rows()))
}

/// Calls `act` with each row of `lines`, then with those of its detail.
pub(super) fn change_rows(lines: &mut [ContentLine], act: &mut impl FnMut(&mut RowLine)) {
    for line in lines {
        if let ContentLine::Row(row) = line {
            act(row);
            for (_, lines) in &mut row.detail {
                change_rows(lines, act);
            }
        }
    }
}

/// The button that adds an object at the end of a list.
#[derive(Debug, Clone, PartialEq)]
pub struct AddLine {
    /// The object that holds the list; `None`: the object shown.
    pub parent: Option<ContentId>,
    pub reference: RefId,
    /// The label of the list, if the object that holds it shows several of them in its row: one
    /// button under the other.
    pub label: Option<String>,
    pub depth: usize,
    /// `true` if the list holds as many objects as its upper bound: the button is disabled.
    pub full: bool,
}

/// The classes a containment reference accepts: its type and its concrete subclasses, in the
/// order of the model, with their labels.
pub(super) type ClassChoices = Vec<(RefId, Vec<(ClassId, String)>)>;

/// Adds to `refs` the reference of each content cell of `grid`, groups included.
pub(super) fn content_references(grid: &FormGrid, refs: &mut Vec<RefId>) {
    references_of(grid, false, refs);
}

/// Adds to `refs` the reference of each content cell of `grid`, groups included, or of those in
/// a table only.
pub(super) fn references_of(grid: &FormGrid, tables: bool, refs: &mut Vec<RefId>) {
    for cell in &grid.cells {
        match cell {
            FormCell::Content(content)
                if (content.is_table() || !tables) && !refs.contains(&content.reference) =>
            {
                refs.push(content.reference);
            }
            FormCell::Group { grid, .. } => references_of(grid, tables, refs),
            _ => {}
        }
    }
}

/// The row forms of the classes that can appear in the contents of `grids`, nested contents
/// included, and the classes each of these references accepts; for that of `created`, the class
/// created only.
pub(super) fn row_forms(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    grids: &[&FormGrid],
    created: Option<Created>,
    lookup: &mut LabelLookup<'_>,
) -> (Vec<(ClassId, RowForm)>, ClassChoices) {
    let mut forms: Vec<(ClassId, RowForm)> = Vec::new();
    let mut choices = Vec::new();
    let (mut refs, mut tables) = (Vec::new(), Vec::new());
    for grid in grids {
        content_references(grid, &mut refs);
        references_of(grid, true, &mut tables);
    }
    // The classes of the rows of the tables.
    let in_table: Vec<ClassId> = (tables.into_iter())
        .flat_map(|table| model.concrete_classes_of(model.reference(table).target()))
        .map(|class| class.id())
        .collect();
    // A worklist: the references of the nested contents are added as their classes are met.
    let mut next = 0;
    while let Some(&reference) = refs.get(next) {
        next += 1;
        let target = model.reference(reference).target();
        let classes: Vec<ClassId> = match created {
            Some(created) if created.list == reference => vec![created.class],
            _ => model.concrete_classes_of(target).map(|c| c.id()).collect(),
        };
        choices.push((
            reference,
            classes.iter().map(|&c| (c, lookup.class(c))).collect(),
        ));
        for class in classes {
            if forms.iter().any(|(c, _)| *c == class) {
                continue;
            }
            let form = row_form_of(app, model, set, class, in_table.contains(&class), lookup);
            for inner in form.content_references() {
                if !refs.contains(&inner) {
                    refs.push(inner);
                }
            }
            forms.push((class, form));
        }
    }
    (forms, choices)
}

/// The row form of `class`: from the form of its presentation, or of its nearest super class
/// that declares one, or else from the form deduced from the model, with its containments.
/// `in_table`: its objects can be rows of a table.
fn row_form_of(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
    in_table: bool,
    lookup: &mut LabelLookup<'_>,
) -> RowForm {
    let deduced;
    let checked = match app.form_of(model, set, class) {
        Some(form) => form,
        None => {
            deduced = deduced_form(model, class, true);
            &deduced
        }
    };
    let mut builder = Builder {
        app,
        model,
        set,
        class,
        conventions: Conventions::of(lookup.lang()),
        lookup,
    };
    let mut form = RowForm::default();
    builder.flatten(checked, &[], &mut form);
    builder.label_contents(&mut form, in_table);
    form
}

impl Builder<'_, '_> {
    /// Adds the fields and the content fields of `checked` to `form`, groups flattened, each
    /// with `conditions` and its own condition.
    fn flatten(
        &mut self,
        checked: &CheckedGrid,
        conditions: &[Arc<CheckedCondition>],
        form: &mut RowForm,
    ) {
        let with = |visible: &Option<CheckedCondition>| {
            let mut all = conditions.to_vec();
            all.extend(visible.clone().map(Arc::new));
            all
        };
        for element in &checked.elements {
            match element {
                CheckedElement::Field(field) => {
                    let cell = match field.shown {
                        Shown::Attribute(attr) => FormCell::Widget(self.field(field, attr, 0)),
                        Shown::Link(reference) => FormCell::Link(self.link(field, reference, 0)),
                    };
                    form.push_field(RowField {
                        label: self.label(field),
                        key: field.label.clone(),
                        cell,
                        visible: with(&field.visible),
                    });
                }
                CheckedElement::Content(content) => {
                    form.push_content(RowContent {
                        reference: content.reference,
                        label: String::new(),
                        key: content.label.clone(),
                        visible: with(&content.visible),
                        columns: self.columns_content(content),
                    });
                }
                CheckedElement::Group { grid, visible, .. } => {
                    self.flatten(grid, &with(visible), form);
                }
                CheckedElement::Separator { .. } | CheckedElement::Text { .. } => {}
            }
        }
    }

    /// Gives their label to the contents of `form` that show it: each one for a row of a table, in
    /// a header or in its detail; elsewhere the lists that follow one another, on their button
    /// that adds. The label of another content is not looked up: it would be reported missing
    /// without being shown anywhere.
    fn label_contents(&mut self, form: &mut RowForm, in_table: bool) {
        let model = self.model;
        let several = form.contents.iter().filter(|c| c.is_list(model)).count() > 1;
        for content in &mut form.contents {
            if in_table || (several && content.is_list(model)) {
                content.label = self.content_label(content.key.as_deref(), content.reference);
            }
        }
    }

    /// The label of a content field: the text of its key, or the label of its reference.
    fn content_label(&mut self, key: Option<&str>, reference: RefId) -> String {
        match key {
            Some(key) => self.lookup.key(key),
            None => self.lookup.reference(self.class, reference),
        }
    }

    /// The columns that a content field of a row gives in a table, with the widget
    /// `ContentColumns`: the field of a cell is that of the attribute it shows, with its
    /// default widget and its description in the class of the objects of the content.
    fn columns_content(&mut self, content: &CheckedContentField) -> Option<ColumnsContent> {
        let CheckedContentWidget::Columns { class, by, value } = content.widget else {
            return None;
        };
        let widget = default_widget(self.model.attribute(value).attr_type());
        let field = CheckedField::with_defaults(Shown::Attribute(value), widget);
        let row = std::mem::replace(&mut self.class, class);
        let field = RowField {
            label: self.label(&field),
            key: None,
            cell: FormCell::Widget(self.field(&field, value, 0)),
            visible: Vec::new(),
        };
        self.class = row;
        let mut form = RowForm::default();
        form.push_field(field);
        Some(ColumnsContent {
            reference: content.reference,
            class,
            by,
            value,
            form,
        })
    }

    /// The cells of a content field, with what they ask of a grid of `columns` columns: its label,
    /// then its rows; or a table, alone on its row, which shows its label itself.
    pub(super) fn content(
        &mut self,
        content: &CheckedContentField,
        columns: usize,
    ) -> Vec<(FormCell, CellSpec)> {
        let label = self.content_label(content.label.as_deref(), content.reference);
        let cell = |table| {
            FormCell::Content(ContentCell {
                reference: content.reference,
                table,
            })
        };
        if let CheckedContentWidget::Table {
            filter,
            object_icon,
            toolbar,
        } = &content.widget
        {
            let whole_row = CellSpec {
                span: columns,
                new_row: true,
            };
            let head = TableHead {
                label,
                filter: *filter,
                object_icon: *object_icon,
                toolbar: toolbar.clone(),
            };
            return vec![(cell(Some(head)), whole_row)];
        }
        // Out of a table, a content in columns is shown in rows.
        vec![
            (FormCell::Label(label), spec(&content.label_cell)),
            (cell(None), spec(&content.cell)),
        ]
    }
}

/// The row form of `class` among `forms`.
pub(super) fn row_form(forms: &[(ClassId, RowForm)], class: ClassId) -> Option<&RowForm> {
    forms.iter().find(|(c, _)| *c == class).map(|(_, f)| f)
}

/// The walk of a content, in the document or in a draft, that makes its lines.
struct Walker<'a> {
    store: &'a Store,
    forms: &'a [(ClassId, RowForm)],
    /// The object whose content is walked: the object shown, or the holder of the draft.
    top: ObjectId,
    /// For a draft, the object of the document that each of its objects stands for.
    originals: Option<HashMap<ObjectId, ObjectId>>,
    evaluator: Evaluator<'a>,
}

impl Walker<'_> {
    fn id(&self, obj: ObjectId) -> ContentId {
        if self.originals.is_some() {
            ContentId::Draft(obj)
        } else {
            ContentId::Document(obj)
        }
    }

    /// The name of the row of `obj` for the interface (see [`RowLine::key`]).
    fn key(&self, obj: ObjectId) -> ContentId {
        let original = self.originals.as_ref().and_then(|all| all.get(&obj));
        original.map_or_else(|| self.id(obj), |&obj| ContentId::Document(obj))
    }

    fn parent(&self, obj: ObjectId) -> Option<ContentId> {
        (obj != self.top).then(|| self.id(obj))
    }

    /// The lines of the reference `reference` of `parent`, at `depth`, each row followed by those
    /// of the contents of its object. `label`: that of the button that adds. With `table`, the
    /// contents are in the row itself: those in columns are its cells, the others its detail.
    fn walk(
        &mut self,
        parent: ObjectId,
        reference: RefId,
        label: Option<&str>,
        depth: usize,
        table: bool,
    ) -> Vec<ContentLine> {
        // Copied out of `self`, which `holds` borrows mutably.
        let (store, forms) = (self.store, self.forms);
        let model = store.model();
        let shape = model.reference(reference);
        let children = store.children(parent, reference);
        let mut lines = Vec::new();
        if !shape.is_many() && children.is_empty() {
            lines.push(ContentLine::Empty {
                parent: self.parent(parent),
                reference,
                depth,
            });
        }
        let last = children.len().saturating_sub(1);
        let edits = Edits::default();
        for (index, &child) in children.iter().enumerate() {
            let class = store.class_of(child);
            // The indices of the fields and of the contents that are cells of the row, then the
            // contents whose objects have lines, with their indices.
            let (mut fields, mut cells, mut inner) = (Vec::new(), Vec::new(), Vec::new());
            if let Some(form) = row_form(forms, class) {
                let mut shown = |conditions: &[Arc<CheckedCondition>]| {
                    (conditions.iter()).all(|c| self.evaluator.holds(c, child, &edits))
                };
                fields.extend((0..form.fields.len()).filter(|&i| shown(&form.fields[i].visible)));
                for (index, content) in form.contents.iter().enumerate() {
                    if !shown(&content.visible) {
                        continue;
                    }
                    if table && content.columns.is_some() {
                        cells.push(index);
                    } else {
                        inner.push((index, content));
                    }
                }
            }
            let several = inner.iter().filter(|(_, c)| c.is_list(model)).count() > 1;
            let (mut detail, mut under) = (Vec::new(), Vec::new());
            for (index, content) in inner {
                let label = several.then_some(content.label.as_str());
                if table {
                    let lines = self.walk(child, content.reference, label, 0, false);
                    detail.push((index, lines));
                } else {
                    under.extend(self.walk(child, content.reference, label, depth + 1, false));
                }
            }
            lines.push(ContentLine::Row(RowLine {
                object: self.id(child),
                key: self.key(child),
                depth,
                class,
                reference,
                fields,
                contents: cells,
                detail,
                single: !shape.is_many(),
                moves: (shape.is_many() && shape.is_ordered()).then_some((index > 0, index < last)),
                removable: shape.is_many(),
                literals: None,
            }));
            lines.append(&mut under);
        }
        if shape.is_many() {
            lines.push(ContentLine::Add(AddLine {
                parent: self.parent(parent),
                reference,
                label: label.map(str::to_owned),
                depth,
                full: store.is_full(parent, reference),
            }));
        }
        lines
    }
}

impl FormView {
    /// The draft of the content field of `reference`, if its content changed.
    pub(super) fn draft(&self, reference: RefId) -> Option<&Draft> {
        self.drafts
            .iter()
            .find(|(r, _)| *r == reference)
            .map(|(_, d)| d)
    }

    /// `object` as it is named now: an identifier of the document becomes that of its copy
    /// once the content is copied (an object removed from the draft keeps its identifier of the
    /// document, which no longer names anything).
    pub(super) fn translate(&self, field: RefId, object: ContentId) -> ContentId {
        match (object, self.draft(field)) {
            (ContentId::Document(obj), Some(draft)) => {
                draft.copy_of(obj).map_or(object, ContentId::Draft)
            }
            _ => object,
        }
    }

    /// `owner` as it is named now (see [`FormView::translate`]).
    pub(super) fn translate_owner(&self, owner: Owner) -> Owner {
        match owner {
            Owner::Row { field, object } => Owner::Row {
                field,
                object: self.translate(field, object),
            },
            Owner::Cell {
                field,
                row,
                content,
                key,
            } => Owner::Cell {
                field,
                row: self.translate(field, row),
                content,
                key,
            },
            Owner::Shown => owner,
        }
    }

    /// The store and the identifier of the object of a row: in the document while the content
    /// has no draft, and only an object of the content of `field` of the object shown; in the
    /// draft after. `None` for an object that no longer exists.
    pub(super) fn row_object<'a>(
        &'a self,
        store: &'a Store,
        shown: Option<ObjectId>,
        field: RefId,
        object: ContentId,
    ) -> Option<(&'a Store, ObjectId)> {
        match object {
            ContentId::Document(obj) => {
                let shown = shown?;
                (self.draft(field).is_none()
                    && store.is_alive(obj)
                    && in_content(store, obj, shown, field))
                .then_some((store, obj))
            }
            ContentId::Draft(obj) => {
                let draft = self.draft(field)?;
                draft.contains(obj).then_some((draft.store(), obj))
            }
        }
    }

    /// Gives up the drafts whose content a transaction changed since they were checked: Apply
    /// would replace the branch with an old copy, and bring back an object deleted elsewhere
    /// or drop one added there (design D131). Gives up too a draft one of whose targets no
    /// longer fits its name, kept by full name: a container of the target renamed elsewhere
    /// (`Draft::lost_targets`). A comparison only while the revision is the same.
    pub(super) fn drop_stale_drafts(&mut self, document: &Document) {
        let revision = document.revision();
        if self.drafts_revision == revision {
            return;
        }
        let since = std::mem::replace(&mut self.drafts_revision, revision);
        let Some(holder) = self.object.filter(|_| !self.drafts.is_empty()) else {
            return;
        };
        let store = document.store();
        let changes: Vec<&Change> = document
            .changes_since(since)
            .iter()
            .flat_map(|transaction| &transaction.changes)
            .collect();
        let copied: Vec<RefId> = self.drafts.iter().map(|&(field, _)| field).collect();
        // Each draft is checked against the names, even one whose content changed: it remembers
        // the names that fit now.
        self.drafts.retain_mut(|(reference, draft)| {
            let lost = draft.lost_targets(store);
            !lost
                && !changes
                    .iter()
                    .any(|change| changes_content(store, change, holder, *reference))
        });
        let given_up: Vec<RefId> = (copied.into_iter())
            .filter(|&field| self.draft(field).is_none())
            .collect();
        if given_up.is_empty() {
            return;
        }
        let gone = |owner: Owner| (owner.content_field()).is_some_and(|f| given_up.contains(&f));
        if (self.typing.as_ref()).is_some_and(|&(owner, ..)| gone(owner)) {
            self.typing = None;
        }
        if self.emptied.is_some_and(gone) {
            self.emptied = None;
        }
        // The table of a draft kept keeps its rows, even changed.
        self.reset_tables(|field| given_up.contains(&field));
        self.copy_changes += 1;
        self.content_reset = true;
    }

    /// `true` once, after a draft was given up: the application then opens its dialog.
    pub(crate) fn take_content_reset(&mut self) -> bool {
        std::mem::take(&mut self.content_reset)
    }

    /// Changes the draft of the content of `field`, copying it first if needed: `op` receives
    /// the draft and the object `object` in it (`None`: the holder, for the object shown), and
    /// tells whether it changed something. A copy made for nothing is given up.
    pub(super) fn edit_content(
        &mut self,
        field: RefId,
        object: Option<ContentId>,
        store: &Store,
        op: impl FnOnce(&mut Draft, ObjectId) -> bool,
    ) {
        let existed = self.drafts.iter().position(|(r, _)| *r == field);
        // An identifier of a draft names nothing before the draft exists.
        if existed.is_none() && matches!(object, Some(ContentId::Draft(_))) {
            return;
        }
        let index = match existed {
            Some(index) => index,
            None => {
                let Some(shown) = self.object.filter(|&obj| store.is_alive(obj)) else {
                    return;
                };
                let model = store.model();
                let holds = model.reference(field).is_containment()
                    && model.is_subclass_of(store.class_of(shown), field.owner());
                if !holds {
                    return;
                }
                self.drafts.push((field, Draft::copy(store, shown, field)));
                self.drafts.len() - 1
            }
        };
        let draft = &mut self.drafts[index].1;
        let obj = match object {
            None => Some(draft.holder()),
            Some(ContentId::Document(obj)) => draft.copy_of(obj),
            Some(ContentId::Draft(obj)) => draft.contains(obj).then_some(obj),
        };
        let done = obj.is_some_and(|obj| op(draft, obj));
        match (done, existed) {
            (false, None) => {
                self.drafts.remove(index);
            }
            // The text being typed and the calendar of a row now name the copy of its object.
            (true, None) => {
                if let Some((owner, attr, text)) = self.typing.take() {
                    self.typing = Some((self.retarget(owner, field), attr, text));
                }
                if let Some(calendar) = self.calendar {
                    self.calendar = Some(CalendarState {
                        owner: self.retarget(calendar.owner, field),
                        ..calendar
                    });
                }
            }
            _ => {}
        }
    }

    /// `owner` translated if it is a row of the content of `field`.
    fn retarget(&self, owner: Owner, field: RefId) -> Owner {
        if owner.content_field() == Some(field) {
            self.translate_owner(owner)
        } else {
            owner
        }
    }

    /// Gives `value` to `attr` of the object of a row. A value equal to that of the document,
    /// before any copy, makes no copy.
    pub(super) fn set_row(
        &mut self,
        field: RefId,
        object: ContentId,
        attr: AttrId,
        value: OwnedValue,
        store: &Store,
    ) {
        if let ContentId::Document(obj) = object
            && self.draft(field).is_none()
            && store.is_alive(obj)
            && ortelia_model::document::same_value(&store.get(obj, attr), &value.as_value())
        {
            return;
        }
        let view = self.id.clone();
        self.edit_content(field, Some(object), store, |draft, obj| {
            match draft.set(obj, attr, value.as_value()) {
                Ok(()) => true,
                Err(error) => {
                    tracing::warn!(view = %view, %error, "a value of a content was not set");
                    false
                }
            }
        });
    }

    /// Makes the single non-containment reference `reference` of the object of a row designate
    /// `target`, an object of the document, by its identifier, or empties it. A target without
    /// identifier cannot be kept in a draft.
    pub(super) fn set_row_link(
        &mut self,
        field: RefId,
        object: ContentId,
        reference: RefId,
        target: Option<ObjectId>,
        store: &Store,
    ) {
        if let ContentId::Document(obj) = object
            && self.draft(field).is_none()
            && store.is_alive(obj)
            && store.link(obj, reference) == target.map(LinkRef::Object)
        {
            return;
        }
        // By full name: it designates the target exactly, homonyms or not.
        let identifier = match target {
            Some(target) => match store.full_name(target) {
                Some(name) => Some(name),
                None => return,
            },
            None => None,
        };
        self.edit_content(field, Some(object), store, |draft, obj| {
            draft.set_target(obj, reference, identifier.as_deref());
            true
        });
    }

    /// Applies an intent that changes the structure of a content: a class chosen, an object
    /// added, removed or moved. The class and the place are checked by the draft.
    pub(super) fn apply_structure(&mut self, intent: FormIntent, store: &Store) {
        let model = store.model();
        match intent {
            FormIntent::ContentClass {
                field,
                slot: Slot::Object(object),
                class,
            } => {
                let object = self.translate(field, object);
                // Read first: the class already chosen changes nothing, and copies nothing.
                let current = self
                    .row_object(store, self.object, field, object)
                    .map(|(store, obj)| store.class_of(obj));
                if current.is_none() || current == class {
                    return;
                }
                let view = self.id.clone();
                self.edit_content(field, Some(object), store, |draft, obj| match class {
                    Some(class) => match draft.change_class(obj, class) {
                        Ok(_) => true,
                        Err(error) => {
                            tracing::warn!(view = %view, %error, "a class of a content was refused");
                            false
                        }
                    },
                    // The empty entry: only that of a single reference.
                    None => {
                        let single = draft
                            .store()
                            .container(obj)
                            .is_some_and(|(_, r)| !model.reference(r).is_many());
                        single && draft.remove(obj)
                    }
                });
            }
            FormIntent::ContentClass {
                field,
                slot: Slot::Empty { parent, reference },
                class: Some(class),
            } => self.create_in(store, field, parent, reference, class, false),
            FormIntent::ContentAdd {
                field,
                parent,
                reference,
                class,
            } => self.create_in(store, field, parent, reference, class, true),
            FormIntent::ContentRemove { field, object } => {
                self.select_neighbour(field, object);
                let object = self.translate(field, object);
                self.edit_content(field, Some(object), store, |draft, obj| {
                    let many = draft
                        .store()
                        .container(obj)
                        .is_some_and(|(_, r)| model.reference(r).is_many());
                    many && draft.remove(obj)
                });
            }
            FormIntent::ContentMove { field, object, up } => {
                self.show_moved(field, object);
                let object = self.translate(field, object);
                self.edit_content(field, Some(object), store, |draft, obj| {
                    draft.move_by(obj, up)
                });
            }
            FormIntent::ContentLiteral {
                field,
                object,
                literal,
                on,
            } => {
                // The literals as the row shows them: the boxes clicked.
                let names: Option<Vec<String>> = self
                    .row_line(field, object)
                    .and_then(|row| row.literals.as_ref())
                    .map(|boxes| boxes.iter().map(|(name, _)| name.clone()).collect());
                let (Some(names), Some(conditions)) = (names, self.conditions) else {
                    return;
                };
                let object = self.translate(field, object);
                self.edit_content(field, Some(object), store, |draft, obj| {
                    conditions.toggle_literal(draft, obj, &names, &literal, on)
                });
            }
            _ => {}
        }
    }

    /// Creates an object of class `class` in the containment reference `reference` of `parent`
    /// (`None`: the object shown), a list (`many`) or an empty single reference; the draft
    /// checks that the reference belongs to the class of `parent` and has room.
    fn create_in(
        &mut self,
        store: &Store,
        field: RefId,
        parent: Option<ContentId>,
        reference: RefId,
        class: ClassId,
        many: bool,
    ) {
        if store.model().reference(reference).is_many() != many
            || (parent.is_none() && reference != field)
        {
            return;
        }
        let top = parent.is_none();
        let parent = parent.map(|p| self.translate(field, p));
        let mut created = None;
        self.edit_content(field, parent, store, |draft, parent| {
            created = draft.create(parent, reference, class);
            created.is_some()
        });
        if let Some(created) = created.filter(|_| top) {
            self.show_added(field, created);
        }
    }

    /// Computes the columns and the lines of the content fields `cells` for the object shown (no
    /// line without object), and validates the objects of the drafts: with the placements, under
    /// the same key (design D112).
    pub(super) fn compute_contents(
        &mut self,
        store: &Store,
        object: Option<ObjectId>,
        contents: Vec<(RefId, bool)>,
        validation: &ValidationState,
    ) {
        self.texts_changed();
        self.columns = (contents.iter())
            .filter(|(_, table)| *table)
            .map(|&(reference, _)| {
                let columns = self.table_columns(store, object, reference, validation);
                (reference, columns)
            })
            .collect();
        let Some(object) = object else {
            self.lines.clear();
            self.draft_problems.clear();
            return;
        };
        let mut lines = Vec::with_capacity(contents.len());
        for (reference, table) in contents {
            let draft = self.draft(reference);
            let (store, top) = match draft {
                Some(draft) => (draft.store(), draft.holder()),
                None => (store, object),
            };
            let mut walker = Walker {
                store,
                forms: &self.rows,
                top,
                originals: draft.map(Draft::originals),
                evaluator: Evaluator::new(store),
            };
            lines.push((reference, walker.walk(top, reference, None, 0, table)));
        }
        self.lines = lines;
        self.draft_problems = self
            .drafts
            .iter()
            .flat_map(|(field, draft)| {
                let store = draft.store();
                store
                    .descendants(draft.holder())
                    .into_iter()
                    .skip(1)
                    .map(move |obj| {
                        let problems = validate_object(store, obj, &Edits::default());
                        ((*field, obj), problems)
                    })
            })
            .filter(|(_, problems)| !problems.is_empty())
            .collect();
    }

    /// `true` if the field of `attr` is shown in a row of the object `object` of the content of
    /// `field`: the calendar of a field no longer drawn is closed.
    pub(super) fn shows_row_field(&self, field: RefId, object: ContentId, attr: AttrId) -> bool {
        self.row_line(field, object).is_some_and(|row| {
            row_form(&self.rows, row.class).is_some_and(|form| {
                row.fields
                    .iter()
                    .any(|&i| matches!(&form.fields[i].cell, FormCell::Widget(f) if f.attr == attr))
            })
        })
    }

    /// The row of `object` among the lines of the content field `field`, details included.
    pub(super) fn row_line(&self, field: RefId, object: ContentId) -> Option<&RowLine> {
        every_row(self.lines_of(field)?).find(|row| row.object == object)
    }
}

impl FormView {
    /// The object the view shows for `obj` received: `obj`, unless a row of a content field
    /// shows it in the form of one of its ancestors; then the nearest such ancestor, and the
    /// same rule again from it (specification `form-view`, design D10). The form of an
    /// ancestor is the one the view would show for it; its rows are those of the walk of the
    /// contents in the document, with the conditions of the cells and of the rows.
    pub(super) fn shown_for(&self, store: &Store, obj: ObjectId) -> ObjectId {
        let mut shown = obj;
        while let Some(ancestor) = crate::tree::ancestors(store, shown)
            .skip(1)
            .find(|&a| self.shows_in_line(store, a, shown))
        {
            shown = ancestor;
        }
        shown
    }

    /// `true` if the form the view shows for `holder` has a row of `obj` in one of its content
    /// fields shown.
    fn shows_in_line(&self, store: &Store, holder: ObjectId, obj: ObjectId) -> bool {
        let Some(grid) = self.grid_for(store, holder) else {
            return false;
        };
        // The cells shown for `holder` as the view would place them, then their content fields.
        let edits = Edits::default();
        let mut evaluator = Evaluator::new(store);
        let layout = FormLayout::of(grid, &mut |condition| {
            evaluator.holds(condition, holder, &edits)
        });
        let mut contents = Vec::new();
        shown_contents(grid, &layout, &mut contents);
        // Only the contents that hold `obj`, at any depth, are walked.
        (contents.into_iter().map(|(field, _)| field))
            .filter(|&field| in_content(store, obj, holder, field))
            .any(|field| {
                let mut walker = Walker {
                    store,
                    forms: &self.rows,
                    top: holder,
                    originals: None,
                    evaluator: Evaluator::new(store),
                };
                // As in rows, even for a table: the object of a cell is shown too, by its row.
                let lines = walker.walk(holder, field, None, 0, false);
                (lines.iter().filter_map(ContentLine::row))
                    .any(|row| row.object == ContentId::Document(obj))
            })
    }
}

/// `true` if `obj` is in the content of the reference `field` of `shown`: one of its ancestors,
/// or itself, is held by `field` in `shown`.
fn in_content(store: &Store, obj: ObjectId, shown: ObjectId, field: RefId) -> bool {
    let mut current = obj;
    while let Some((parent, reference)) = store.container(current) {
        if parent == shown && reference == field {
            return true;
        }
        current = parent;
    }
    false
}

/// Adds to `contents` the reference of each content cell of `grid` that `layout` shows, with
/// `true` for a table. A content shown in rows and in a table is there once, as a table: the
/// objects of its contents in columns are not repeated in the rows.
pub(super) fn shown_contents(
    grid: &FormGrid,
    layout: &FormLayout,
    contents: &mut Vec<(RefId, bool)>,
) {
    for (index, cell) in grid.cells.iter().enumerate() {
        match cell {
            FormCell::Content(content) if layout.placement(index).is_some() => {
                match contents.iter_mut().find(|(r, _)| *r == content.reference) {
                    Some((_, table)) => *table |= content.is_table(),
                    None => contents.push((content.reference, content.is_table())),
                }
            }
            FormCell::Group { grid, .. } => {
                if let Some(inner) = layout.group(index) {
                    shown_contents(grid, inner, contents);
                }
            }
            _ => {}
        }
    }
}

/// The intent `intent` for a field of `owner`: a field intent of a row or of a cell is wrapped
/// with it.
pub(super) fn owned_intent(owner: Owner, intent: FormIntent) -> FormIntent {
    if owner == Owner::Shown || !intent.is_field_intent() {
        return intent;
    }
    FormIntent::Owned {
        owner,
        intent: Box::new(intent),
    }
}

/// `true` if `change` changes the content of the reference `reference` of `holder`: a value or
/// a link of one of its objects, or an object created, deleted or replaced in it.
fn changes_content(store: &Store, change: &Change, holder: ObjectId, reference: RefId) -> bool {
    // A dead object is in no content: the change that deleted it tells.
    let inside = |obj: ObjectId| store.is_alive(obj) && in_content(store, obj, holder, reference);
    // The list `held_in` of `parent` is the content itself or one of its lists.
    let list_in = |parent: ObjectId, held_in: RefId| {
        (parent == holder && held_in == reference) || inside(parent)
    };
    match change {
        Change::Set { obj, .. } | Change::Linked { obj, .. } | Change::Unlinked { obj, .. } => {
            inside(*obj)
        }
        Change::Created {
            parent,
            reference: held_in,
            ..
        }
        | Change::Deleted {
            parent,
            reference: held_in,
            ..
        }
        | Change::Appended {
            parent,
            reference: held_in,
            ..
        }
        | Change::Replaced {
            target:
                Target::Reference {
                    parent,
                    reference: held_in,
                },
            ..
        } => list_in(*parent, *held_in),
        Change::Replaced {
            target: Target::Root,
            ..
        } => true,
    }
}
