//! What the rows of a content show by conditions on their object: the icon of a row of a table or
//! of a node, the styles of the cells of a table. Each is computed when it is asked: for the rows
//! drawn only.
//!
//! The values are those of the working copy. A draft keeps the targets of its references by name:
//! what depends on one of them stays that of the document until the copy is applied.

use ortelia_config::{CheckedStyle, CheckedStyleSection};
use ortelia_model::condition::Evaluator;
use ortelia_model::document::Target;
use ortelia_model::metamodel::{ClassId, RefId};
use ortelia_model::store::{ObjectId, Store};

use super::choosing::Place;
use super::table::TableColumn;
use super::{ContentCell, ContentId, FormRef, Owner, RowLine};
use crate::cell_style::{CellStyle, RowStyle};
use crate::images::Images;
use crate::object_icon::{ObjectIcon, ObjectIcons};
use crate::sections::{Section, choice_among};

/// The objects of a content, read for the time of a drawing. One value serves a whole drawing: a
/// condition that compares an object to its neighbours counts them once, not for each row.
struct RowObjects<'a> {
    form: FormRef<'a>,
    field: RefId,
    /// The conditions read in the document.
    document: Evaluator<'a>,
    /// Those read in the copy of the content, once it is changed.
    copy: Option<Evaluator<'a>>,
}

/// An object of a content, in the store where its conditions are read.
struct RowObject<'r, 'a> {
    store: &'a Store,
    obj: ObjectId,
    evaluator: &'r mut Evaluator<'a>,
    in_copy: bool,
}

impl<'a> RowObjects<'a> {
    fn new(form: FormRef<'a>, field: RefId) -> RowObjects<'a> {
        RowObjects {
            form,
            field,
            document: Evaluator::new(form.store),
            copy: (form.view.draft(field)).map(|draft| Evaluator::new(draft.store())),
        }
    }

    /// `object`, of key `key` (see [`RowLine::key`]). `follows_links` tells if what is asked of it
    /// depends on an object that it designates: it is then read in the document, if it is there.
    fn find(
        &mut self,
        object: ContentId,
        key: ContentId,
        follows_links: impl FnOnce(&Store, ObjectId) -> bool,
    ) -> Option<RowObject<'_, 'a>> {
        let owner = Owner::Row {
            field: self.field,
            object,
        };
        let place = self.form.owned(owner).place()?;
        let (store, obj) = self.form.at(place);
        let in_document = match (place, key) {
            (Place::Document(obj), _) => Some(obj),
            (Place::Draft(..), ContentId::Document(original)) => Some(original)
                .filter(|&original| self.form.store.class_of(original) == store.class_of(obj))
                .filter(|_| follows_links(store, obj)),
            (Place::Draft(..), ContentId::Draft(_)) => None,
        };
        Some(match in_document {
            Some(obj) => RowObject {
                store: self.form.store,
                obj,
                evaluator: &mut self.document,
                in_copy: false,
            },
            None => RowObject {
                store,
                obj,
                evaluator: self.copy.as_mut()?,
                in_copy: true,
            },
        })
    }
}

/// The icons of the rows of a table, or of the nodes of a tree.
pub struct RowIcons<'a> {
    objects: RowObjects<'a>,
    icons: &'a ObjectIcons,
    /// The images of the objects of the copy.
    copy_images: Option<Images<'a>>,
}

impl RowIcons<'_> {
    /// The icon of the object of `row`, from the values of the copy; `None` if its class gives it
    /// none. While a text is typed, no file is read: each beginning of a path would be looked for
    /// on the disk.
    pub fn icon(&mut self, row: &RowLine) -> Option<ObjectIcon> {
        self.icon_of(row.object, row.key)
    }

    /// The icon of `object`, of key `key` (see [`RowLine::key`]).
    pub(super) fn icon_of(&mut self, object: ContentId, key: ContentId) -> Option<ObjectIcon> {
        let icons = self.icons;
        let follows_links = |store: &Store, obj| icons.follows_links(store, obj);
        let images = self.objects.form.images;
        let row = self.objects.find(object, key, follows_links)?;
        let images = if row.in_copy {
            self.copy_images
        } else {
            images
        };
        icons.icon_among(row.store, row.evaluator, row.obj, images)
    }
}

/// The styles of the cells of a table.
pub struct RowStyles<'a> {
    objects: RowObjects<'a>,
    /// The key of the row selected.
    selected: Option<ContentId>,
}

impl<'a> RowStyles<'a> {
    /// The style of `row`: that of the place of its icon, and what [`RowStyles::cell`] completes.
    pub fn row(&mut self, row: &RowLine) -> RowStyle {
        let form = self.objects.form;
        let section = (form.row_form(row.class)).and_then(|form| form.style.as_deref());
        let own = self.choose(section, row);
        RowStyle::new(own, self.selected == Some(row.key))
    }

    /// The style of the cell of `row`, whose style is `style`, in `column`.
    pub fn cell(&mut self, row: &RowLine, column: &TableColumn, style: RowStyle) -> CellStyle {
        let form = self.objects.form;
        style.of_cell(self.choose(form.column_style(row.class, column), row))
    }

    /// The style that `section` gives to the object of `row`.
    fn choose(
        &mut self,
        section: Option<&CheckedStyleSection>,
        row: &RowLine,
    ) -> Option<CheckedStyle> {
        let section = section?;
        let follows_links = |store: &Store, _| section.follows_links(store.model());
        let row = self.objects.find(row.object, row.key, follows_links)?;
        choice_among(section, row.evaluator, row.obj)
    }
}

impl<'a> FormRef<'a> {
    /// The icons of the rows of `cell`, for the time of its drawing; `None` unless they begin with
    /// them ([`ContentCell::has_row_icons`]).
    pub fn row_icons(&self, cell: &ContentCell) -> Option<RowIcons<'a>> {
        (cell
            .has_row_icons()
            .then(|| self.icons_of(self.content_field(cell))))
        .flatten()
    }

    /// The icons of the objects of the content `reference` of the object shown.
    pub(super) fn icons_of(&self, reference: RefId) -> Option<RowIcons<'a>> {
        let icons = &self.view.names.as_ref()?.icons;
        let parent = self.object?;
        // No source holds an object of a draft: its paths start where those of the list do.
        let target = Target::Reference { parent, reference };
        let images = self.images.and_then(|images| images.from(target));
        Some(RowIcons {
            objects: RowObjects::new(*self, reference),
            icons,
            copy_images: match self.view.text_typed {
                true => images.map(Images::already_read),
                false => images,
            },
        })
    }

    /// The styles of the cells of the table `cell`, for the time of its drawing.
    pub fn row_styles(&self, cell: &ContentCell) -> RowStyles<'a> {
        let path = self.content_path(cell);
        RowStyles {
            objects: RowObjects::new(*self, path.root()),
            selected: self.view.selected_key(&path),
        }
    }

    /// The section `style` of `column` for the rows of `class`, if it is a column of the section
    /// `table` of this class.
    fn column_style(
        &self,
        class: ClassId,
        column: &TableColumn,
    ) -> Option<&'a CheckedStyleSection> {
        let field = self.row_form(class)?.fields.get(column.field_of(class)?)?;
        field.style.as_deref()
    }
}
