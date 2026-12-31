//! What the interface reads of a form ([`FormRef`]): its grid, its values, the lines of its
//! contents, and the intents of its widgets.

use std::borrow::Cow;

use ortelia_model::document::OwnedValue;
use ortelia_model::metamodel::{AttrId, ClassId, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::value::Value;

use super::cells::{FieldCell, FieldKind, FieldValue, FormCell, FormGrid, find_field};
use super::content::{
    AddLine, ContentCell, ContentLine, Owner, RowForm, RowLine, Slot, owned_intent,
};
use super::layout::FormLayout;
use super::{Banner, FormIntent, FormRef, Typing, content};
use crate::Intent;
use crate::format::ValueFormat;
use crate::images::Images;
use crate::menu::NodeBuilder;
use crate::texts::{Catalog, TextLanguage};

impl<'a> FormRef<'a> {
    /// The identifier of the view: a key for the state the interface keeps.
    pub fn id(&self) -> &'a str {
        &self.view.id
    }

    /// The same form, whose fields cannot be edited if `read_only`: the object shown is in the
    /// branch of a source in read-only mode, which the application knows.
    pub(crate) fn read_only(self, read_only: bool) -> FormRef<'a> {
        FormRef { read_only, ..self }
    }

    /// The same form, with the images of the objects that it names.
    pub(crate) fn images(self, images: Images<'a>) -> FormRef<'a> {
        FormRef {
            images: Some(images),
            ..self
        }
    }

    /// The same form, whose toolbars of contents are made by `menus`.
    pub(crate) fn menus(self, menus: Option<NodeBuilder<'a>>) -> FormRef<'a> {
        FormRef { menus, ..self }
    }

    /// The same form, whose texts of Ortelia are rendered by `catalog` in `language`.
    pub(crate) fn texts(self, catalog: &'a Catalog, language: TextLanguage) -> FormRef<'a> {
        FormRef {
            texts: Some((catalog, language)),
            ..self
        }
    }

    /// The grid of the form: that of the class of the view, empty without object; without
    /// class, that of the class of the object shown, and `None` without object: nothing to
    /// draw.
    pub fn form(&self) -> Option<&'a FormGrid> {
        self.form
    }

    /// The cells of the form shown for the object shown, placed: what the interface draws.
    /// `Some` with [`FormRef::form`]; for the object of a content, see [`FormLayout::object`].
    pub fn layout(&self) -> Option<&'a FormLayout> {
        self.layout
    }

    /// The object shown: `None` without object, or if it was removed from the document, or if
    /// it is not of the class of the view.
    pub fn object(&self) -> Option<ObjectId> {
        self.object
    }

    /// The banner of the view, computed now from the values of the document; `None` if the
    /// view has no banner (`"banner": false`). Empty without object shown.
    pub fn banner(&self) -> Option<Banner> {
        if !self.view.banner {
            return None;
        }
        // Prepared whenever the banner is shown.
        let names = self.view.names.as_ref()?;
        Some(match self.object {
            Some(obj) => Banner {
                icon: names.icons.icon(self.store, obj, self.images),
                label: Some(names.labels.text(self.store, obj)),
                marked: self.validation.and_then(|v| v.state.severity_of(obj)),
            },
            None => Banner {
                icon: None,
                label: None,
                marked: None,
            },
        })
    }

    /// `true` if the widgets can be edited: an object is shown.
    pub fn editable(&self) -> bool {
        self.object.is_some()
    }

    /// `true` if the widget of `field` can be edited: an object is shown, not in a source in
    /// read-only mode, and the description of its attribute does not make it read-only.
    pub fn field_editable(&self, field: &FieldCell) -> bool {
        self.editable() && field.editable && !self.read_only
    }

    /// `true` if the copy differs from the object, or if the text being typed differs from the
    /// text of the value of the copy: the buttons Apply and Cancel are then active.
    pub fn modified(&self) -> bool {
        if self.object.is_none() {
            return false;
        }
        if !self.view.edits.is_empty()
            || !self.view.link_edits.is_empty()
            || self.view.changed_drafts().next().is_some()
        {
            return true;
        }
        match &self.view.typing {
            Some(typing) => {
                let form = self.owned(typing.owner);
                form.field(typing.attr).is_some_and(|field| {
                    let format = form.typing_format(typing, field);
                    typing.text != format.typed_text(form.copy_value(typing.attr))
                })
            }
            None => false,
        }
    }

    /// The first field of `attr` in the form, groups included; in the form of the row, for the
    /// object of a row.
    pub(crate) fn field(&self, attr: AttrId) -> Option<&'a FieldCell> {
        if let Some(typed) = self.typed_field(attr) {
            return Some(typed);
        }
        match self.owner {
            Owner::Shown => self.form.and_then(|grid| find_field(grid, attr)),
            Owner::Row { .. } | Owner::Cell { .. } => {
                let row = self.row?;
                // Where the value is edited, whose format counts: in the cell of its column, or in
                // the form of the row.
                let in_table = match self.owner {
                    Owner::Row { field, object } if row.section.is_some() => {
                        self.view.edits_section(self.store, field, object)
                    }
                    _ => false,
                };
                (row.fields[row.fields_in(in_table)].iter())
                    .chain(&row.fields)
                    .find_map(|f| match &f.cell {
                        FormCell::Widget(field) if field.attr == attr => Some(field),
                        _ => None,
                    })
            }
        }
    }

    /// The store and the object whose fields this form reads: the object shown, or the object
    /// of the row or of the cell, in the document or in its draft.
    pub(super) fn target(&self) -> Option<(&'a Store, ObjectId)> {
        match self.owner {
            Owner::Shown => self.object.map(|obj| (self.store, obj)),
            Owner::Row { field, object } => {
                self.view.row_object(self.store, self.object, field, object)
            }
            Owner::Cell {
                field,
                row,
                content,
                key,
            } => {
                let (store, row) = self.view.row_object(self.store, self.object, field, row)?;
                let columns = self.view.columns_of(store.class_of(row), content)?;
                let object = columns.designating(self.store, store, row, key)?;
                Some((store, object))
            }
        }
    }

    /// The value of `attr` in the copy: the value changed, else that of the object, read now
    /// in the store; absent without object.
    pub(super) fn copy_value(&self, attr: AttrId) -> Value<'a> {
        if self.owner != Owner::Shown {
            // A row has no list of changes: its draft holds them.
            return match self.target() {
                Some((store, obj)) => store.get(obj, attr),
                None => Value::Unset,
            };
        }
        let Some(object) = self.object else {
            return Value::Unset;
        };
        match self.view.edits.iter().find(|(a, _)| *a == attr) {
            Some((_, value)) => value.as_value(),
            None => self.store.get(object, attr),
        }
    }

    /// The field that the interface draws for `field`, a field of the form of a class: the
    /// field typed by the path of a condition of the metamodel for this object, if there is one
    /// (a number, a date, a list), else `field` itself.
    pub fn shown_field<'f>(&self, field: &'f FieldCell) -> &'f FieldCell
    where
        'a: 'f,
    {
        self.typed_field(field.attr).unwrap_or(field)
    }

    /// The field of `attr` typed by the path of a condition for this object. The typed fields
    /// name their row as it was when they were computed: a row copied since into the draft is
    /// named again by its copy.
    fn typed_field(&self, attr: AttrId) -> Option<&'a FieldCell> {
        self.view
            .typed
            .iter()
            .find(|(owner, typed)| {
                typed.attr == attr && self.view.translate_owner(*owner) == self.owner
            })
            .map(|(_, typed)| typed)
    }

    /// The value of the field `field` in the copy, as its widget shows it: for a field typed
    /// by its path, read for its type (see `typing`).
    pub(super) fn field_value(&self, field: &FieldCell) -> Value<'a> {
        let value = self.copy_value(field.attr);
        match &field.typed {
            Some(typed) => typed.shown(field, self.store, value),
            None => value,
        }
    }

    /// The format that reads the text of `typing`, typed in `field` or in another field of the same
    /// attribute.
    pub(super) fn typing_format<'f>(
        &self,
        typing: &'f Typing,
        field: &'f FieldCell,
    ) -> Cow<'f, ValueFormat>
    where
        'a: 'f,
    {
        (typing.format.as_deref()).map_or_else(|| self.format(field), Cow::Borrowed)
    }

    /// The text being typed in `field`, which is not read yet.
    pub(super) fn text_typed(&self, field: &FieldCell) -> Option<&'a str> {
        let typing = self.view.typing.as_ref()?;
        let is_typed = typing.owner == self.owner
            && typing.attr == field.attr
            && field.reads_on_commit()
            // Not in another field of the same attribute, in another unit.
            && (typing.format.as_deref()).is_none_or(|format| *format == *self.format(field));
        is_typed.then_some(typing.text.as_str())
    }

    /// The label of the operator of `field` that its list does not propose for the property of its
    /// condition.
    pub(super) fn hidden_operator<'f>(&self, field: &'f FieldCell) -> Option<&'f str> {
        let typed = field.typed.as_ref()?;
        typed.hidden_operator(self.copy_value(field.attr))
    }

    /// The value shown by the widget of a field: the text being typed, else the value of the
    /// copy; the empty value of the widget without object.
    pub fn value(&self, field: &FieldCell) -> FieldValue {
        let field = self.shown_field(field);
        if let Some(text) = self.text_typed(field) {
            return FieldValue::Text(text.to_owned());
        }
        if let Some(label) = self.hidden_operator(field) {
            return FieldValue::Choice {
                selected: None,
                text: label.to_owned(),
            };
        }
        let value = self.field_value(field);
        let format = self.format(field);
        match field.kind {
            FieldKind::CheckBox => FieldValue::Check(match value {
                Value::Bool(b) => Some(b),
                _ => None,
            }),
            FieldKind::ComboBox | FieldKind::RadioGroup => FieldValue::Choice {
                selected: match value {
                    Value::Enum(index) => usize::try_from(index).ok(),
                    _ => None,
                },
                text: format.text(value, false),
            },
            FieldKind::TextArea { .. } => FieldValue::Text(format.text(value, true)),
            _ => FieldValue::Text(format.text(value, false)),
        }
    }

    /// The text of `field` while it has the focus: a number with all its decimals.
    pub fn entered_text(&self, field: &FieldCell) -> String {
        let field = self.shown_field(field);
        match self.text_typed(field) {
            Some(text) => text.to_owned(),
            None => self.format(field).typed_text(self.field_value(field)),
        }
    }

    /// The intent `intent` of this form.
    pub fn intent(&self, intent: FormIntent) -> Intent {
        Intent::form(&self.view.id, owned_intent(self.owner, intent))
    }

    /// The same form, that reads the fields of `owner`.
    pub(crate) fn owned(self, owner: Owner) -> FormRef<'a> {
        let owner = self.view.translate_owner(owner);
        let scoped = FormRef {
            owner,
            row: None,
            ..self
        };
        let row = match owner {
            Owner::Shown => None,
            Owner::Row { .. } => scoped
                .target()
                .and_then(|(store, obj)| content::row_form(&self.view.rows, store.class_of(obj))),
            // Even without object: the field of the cell is that of the object to create.
            Owner::Cell {
                field,
                row,
                content,
                ..
            } => (self.view)
                .row_object(self.store, self.object, field, row)
                .and_then(|(store, row)| self.view.columns_of(store.class_of(row), content))
                .map(|columns| &columns.form),
        };
        FormRef { row, ..scoped }
    }

    /// The form of the object of the row `row` of `cell`: its fields are read, and their
    /// intents made, as those of the object shown.
    pub fn row(&self, cell: &ContentCell, row: &RowLine) -> FormRef<'a> {
        self.owned(Owner::Row {
            field: self.content_field(cell),
            object: row.object,
        })
    }

    /// The lines of the content of `cell`, from top to bottom; none without object. In a source
    /// in read-only mode, without the buttons that add, remove or move. The rows that a table
    /// shows, filtered and sorted, are those of [`FormRef::table_rows`].
    pub fn content_lines(&self, cell: &ContentCell) -> Cow<'a, [ContentLine]> {
        if self.object.is_none() {
            return Cow::Borrowed(&[]);
        }
        let lines = self.view.lines_of(&self.content_path(cell)).unwrap_or(&[]);
        // Read every frame: borrowed, copied only for the read-only mode.
        if !self.read_only {
            return Cow::Borrowed(lines);
        }
        lines
            .iter()
            .filter(|line| !matches!(line, ContentLine::Add(_)))
            .cloned()
            .map(|mut line| {
                if let ContentLine::Row(row) = &mut line {
                    row.moves = None;
                    row.removable = false;
                }
                line
            })
            .collect()
    }

    /// The row form of `class`: the fields of a row.
    pub fn row_form(&self, class: ClassId) -> Option<&'a RowForm> {
        content::row_form(&self.view.rows, class)
    }

    /// The classes the containment reference `reference` accepts, in the order of the model,
    /// with their labels: the list of the classes of a row, and the button that adds.
    pub fn content_classes(&self, reference: RefId) -> &'a [(ClassId, String)] {
        self.view
            .classes
            .iter()
            .find(|(r, _)| *r == reference)
            .map_or(&[][..], |(_, classes)| classes)
    }

    /// `true` if the contents can be changed, and a value chosen in a choice dialog: an object
    /// is shown, not in a source in read-only mode.
    pub fn content_editable(&self) -> bool {
        self.editable() && !self.read_only
    }

    /// The intent of the choice of `class` (`None`: the empty entry) at `slot` of `cell`.
    pub fn class_intent(&self, cell: &ContentCell, slot: Slot, class: Option<ClassId>) -> Intent {
        self.intent(FormIntent::ContentClass {
            field: self.content_field(cell),
            slot,
            class,
        })
    }

    /// The intent of the button `add` of `cell`, for an object of class `class`.
    pub fn add_intent(&self, cell: &ContentCell, add: &AddLine, class: ClassId) -> Intent {
        self.intent(FormIntent::ContentAdd {
            field: self.content_field(cell),
            parent: add.parent,
            reference: add.reference,
            class,
        })
    }

    /// The intent of the button that removes the object of `row`.
    pub fn remove_intent(&self, cell: &ContentCell, row: &RowLine) -> Intent {
        self.intent(FormIntent::ContentRemove {
            field: self.content_field(cell),
            object: row.object,
        })
    }

    /// The intent of the button that moves the object of `row` up (`up`) or down.
    pub fn move_intent(&self, cell: &ContentCell, row: &RowLine, up: bool) -> Intent {
        self.intent(FormIntent::ContentMove {
            field: self.content_field(cell),
            object: row.object,
            up,
        })
    }

    /// The intent of a click on the box of the literal `literal` of `row`, a value among of an
    /// enum: checks it (`on`) or unchecks it.
    pub fn literal_intent(
        &self,
        cell: &ContentCell,
        row: &RowLine,
        literal: &str,
        on: bool,
    ) -> Intent {
        self.intent(FormIntent::ContentLiteral {
            field: self.content_field(cell),
            object: row.object,
            literal: literal.to_owned(),
            on,
        })
    }

    /// The intent of a text typed in a field.
    pub fn type_intent(&self, field: &FieldCell, text: String) -> Intent {
        self.intent(FormIntent::Type {
            attr: field.attr,
            text,
            format: Some(Box::new(self.format(field).into_owned())),
        })
    }

    /// The number of the request to give the focus to the first field, if the object shown was
    /// just created, or the row just added to a table of texts: it takes it once per number.
    pub fn focus_request(&self) -> Option<u64> {
        if let Owner::Row { field, object } = self.owner {
            let reveal = self.view.revealed.as_ref()?;
            let is_row = reveal.path.root() == field
                && reveal.row == self.view.node_key(field, object)
                && self.view.is_text_table(&reveal.path);
            return (reveal.added && is_row).then_some(reveal.count);
        }
        let (object, number) = self.view.focus?;
        (self.view.object == Some(object)).then_some(number)
    }

    /// The intent of a field that loses the focus, or of Enter.
    pub fn commit_intent(&self, field: &FieldCell) -> Intent {
        self.intent(FormIntent::Commit { attr: field.attr })
    }

    /// The intent of a click on a check box: the next value, true for an indeterminate box.
    pub fn toggle_intent(&self, field: &FieldCell) -> Intent {
        let next = !matches!(self.copy_value(field.attr), Value::Bool(true));
        self.intent(FormIntent::Set {
            attr: field.attr,
            value: OwnedValue::Bool(next),
        })
    }

    /// The intent of the choice of a literal of an enum, by its index; `None`: the empty
    /// entry of a list, which removes the value.
    pub fn choose_intent(&self, field: &FieldCell, literal: Option<usize>) -> Intent {
        let value = literal
            .and_then(|i| u32::try_from(i).ok())
            .map_or(OwnedValue::Unset, OwnedValue::Enum);
        self.intent(FormIntent::Set {
            attr: field.attr,
            value,
        })
    }
}
