//! The cells of a table of texts: a content in a table with the form of its row, where the values
//! are edited (specification `form-contents`). A cell shows its value as a table of the window
//! does, read in the working copy, the text being typed included.

use std::sync::Arc;

use ortelia_config::{
    Align, CheckedApp, CheckedColumn, CheckedIconSection, CheckedStyleSection, DatePattern, SetId,
};
use ortelia_model::metamodel::{ClassId, Model};
use ortelia_model::store::{ObjectId, Store};

use super::content::row_form;
use super::looks::RowObjects;
use super::table::ColumnPlan;
use super::{ContentCell, FieldCell, FormCell, FormRef, FormView, RowLine, TableCell, TableColumn};
use crate::format::{Cell, one_line};
use crate::object_icon::{column_section, icon_among};
use crate::sections::Section;
use crate::table::{CellLayout, CellView};
use crate::texts::Message;

/// What a column of the section `table` of a class gives to its cells. In a table whose cells are
/// edited in place, only their style counts.
#[derive(Debug)]
pub(super) struct ColumnLook {
    pub(super) style: Option<Arc<CheckedStyleSection>>,
    /// `None`: the alignment of the type.
    align: Option<Align>,
    /// `true` if it declares an icon, even one that the class does not give.
    has_icon: bool,
    icon: Option<CheckedIconSection>,
    hides_value: bool,
    /// The pattern of a date, even one that cannot be read back.
    pattern: Option<DatePattern>,
}

impl ColumnLook {
    /// That of `column`, for the objects of `class` in the set `set`.
    pub(super) fn new(
        app: &CheckedApp,
        model: &Model,
        set: SetId,
        class: ClassId,
        column: &CheckedColumn,
    ) -> ColumnLook {
        ColumnLook {
            style: column.style.clone(),
            align: column.align,
            has_icon: column.icon.is_some(),
            icon: (column.icon.as_ref())
                .and_then(|icon| column_section(app, model, set, class, icon))
                .cloned(),
            hides_value: column.hide_value,
            pattern: column.format.clone(),
        }
    }
}

/// The cells of a table of texts, read for the time of a drawing.
pub struct RowTexts<'a> {
    objects: RowObjects<'a>,
}

impl RowTexts<'_> {
    /// What `cell`, that of `row` in `column`, shows.
    pub fn view(&mut self, row: &RowLine, column: &TableColumn, cell: &TableCell<'_>) -> CellView {
        let form = self.objects.form;
        let look = form.column_look(row.class, column);
        let value = cell.shown(look);
        let icon = look
            .and_then(|look| look.icon.as_ref())
            .and_then(|section| {
                let follows_links =
                    |store: &Store, _: ObjectId| section.follows_links(store.model());
                let row = self.objects.find(row.object, row.key, follows_links)?;
                icon_among(section, row.store, row.evaluator, row.obj, row.images)
            });
        let hides_value = look.is_some_and(|look| look.hides_value);
        CellView::new(icon, value, hides_value, |checked| {
            let (catalog, language) = form.texts?;
            let message = match checked {
                true => Message::ValueTrue,
                false => Message::ValueFalse,
            };
            Some(catalog.text(language, &message))
        })
    }
}

impl TableCell<'_> {
    /// The tooltip of its text: what tells a number (see [`FormRef::hint`]), else `hidden`, the
    /// value that its icon replaces.
    pub fn hint(&self, hidden: Option<String>) -> Option<String> {
        let number = match self.cell {
            FormCell::Widget(field) => self.form.hint(field),
            _ => None,
        };
        number.or(hidden)
    }
}

impl FormView {
    /// How the cells of the column of `plan` are placed: as in a view of the same list.
    pub(super) fn text_layout(&self, plan: &ColumnPlan<'_>) -> CellLayout {
        if plan.check {
            return CellLayout::new(None, Align::Center, false, false);
        }
        let fields: Vec<_> = (plan.members.iter())
            .filter_map(|&(class, index)| {
                row_form(&self.rows, class)?.column_field(index, plan.by.is_some())
            })
            .collect();
        let looks = || fields.iter().map(|field| field.column.as_ref());
        let align = looks().flatten().find_map(|look| look.align);
        let has_icon = looks().flatten().any(|look| look.has_icon);
        // A class without section hides nothing.
        let hides_value = looks().all(|look| look.is_some_and(|look| look.hides_value));
        let of_type = match fields.first().map(|field| &field.cell) {
            Some(FormCell::Widget(field)) => field.align,
            _ => Align::Left,
        };
        CellLayout::new(align, of_type, has_icon, hides_value)
    }
}

impl TableCell<'_> {
    /// Its value as a text or a box, `look` being that of its column.
    pub(super) fn shown(&self, look: Option<&ColumnLook>) -> Cell {
        let text = match self.cell {
            FormCell::Widget(field) => return self.form.cell_value(field, look),
            FormCell::Link(link) if link.list() => self.form.link_choice_text(link),
            FormCell::Link(link) => self.form.link_text(link),
            FormCell::Content(content) => {
                return Cell::Check(self.form.content_form(content).class.is_some());
            }
            _ => String::new(),
        };
        text_cell(&text)
    }
}

/// The cell of a text, on one line.
fn text_cell(text: &str) -> Cell {
    match text.is_empty() {
        true => Cell::Empty,
        false => Cell::Text(one_line(text)),
    }
}

impl<'a> FormRef<'a> {
    /// The cells of the table `cell`, for the time of its drawing; `None` unless it is a table of
    /// texts ([`ContentCell::is_text_table`]).
    pub fn row_texts(&self, cell: &ContentCell) -> Option<RowTexts<'a>> {
        cell.is_text_table().then(|| RowTexts {
            objects: RowObjects::new(*self, self.content_field(cell)),
        })
    }

    /// The value that `cell`, that of `row` in `column`, shows, without its icon nor what hides it.
    pub fn cell_text(&self, row: &RowLine, column: &TableColumn, cell: &TableCell<'_>) -> Cell {
        cell.shown(self.column_look(row.class, column))
    }

    /// What the section `table` of `class` gives to `column`, if it is one of its columns.
    pub(super) fn column_look(
        &self,
        class: ClassId,
        column: &TableColumn,
    ) -> Option<&'a ColumnLook> {
        let field = self.row_form(class)?.fields.get(column.field_of(class)?)?;
        field.column.as_ref()
    }

    /// The value of `field` in the copy, or the text being typed in it, as a cell shows it.
    fn cell_value(&self, field: &FieldCell, look: Option<&ColumnLook>) -> Cell {
        let field = self.shown_field(field);
        if let Some(text) = self
            .text_typed(field)
            .or_else(|| self.hidden_operator(field))
        {
            return text_cell(text);
        }
        let pattern = look.and_then(|look| look.pattern.as_ref());
        self.format(field).cell_in(pattern, self.field_value(field))
    }
}
