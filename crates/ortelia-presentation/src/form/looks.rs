//! What the rows of a content show by conditions on their object: the icon of a row of a table or
//! of a node, the styles of the cells of a table. Each is computed when it is asked: for the rows
//! drawn only.
//!
//! The values are those of the working copy. A draft keeps the targets of its references by name:
//! what depends on one of them stays that of the document until the copy is applied.

use ortelia_config::{CheckedStyle, CheckedStyleSection};
use ortelia_model::condition::{Evaluator, UniqueAnswers};
use ortelia_model::document::Target;
use ortelia_model::metamodel::RefId;
use ortelia_model::store::{ObjectId, Store};

use super::choosing::Place;
use super::table::TableColumn;
use super::{ContentCell, ContentId, FormRef, FormView, Owner, RowLine};
use crate::cell_style::{CellStyle, RowStyle};
use crate::images::Images;
use crate::object_icon::{ObjectIcon, ObjectIcons};
use crate::sections::{Section, choice_among};

/// The objects of a content, read for the time of a drawing. What a condition finds by comparing
/// an object to its neighbours is kept by the view, for the next drawings ([`KeptAnswers`]).
pub(super) struct RowObjects<'a> {
    pub(super) form: FormRef<'a>,
    field: RefId,
    /// The conditions read in the document.
    document: Evaluator<'a>,
    /// Those read in the copy of the content, once it is changed.
    copy: Option<Evaluator<'a>>,
    /// The images of the objects of the copy.
    copy_images: Option<Images<'a>>,
}

/// What the conditions that compare an object to its neighbours found, kept from one drawing to the
/// next: apart for each store, whose objects have their own identifiers.
#[derive(Debug, Default)]
pub(super) struct KeptAnswers {
    document: UniqueAnswers,
    /// For the copy of each content changed.
    copies: Vec<(RefId, UniqueAnswers)>,
}

impl KeptAnswers {
    /// Those of the document are forgotten: it changed.
    pub(super) fn document_changed(&mut self) {
        self.document = UniqueAnswers::default();
    }

    /// Those of the copy of the content `field` are forgotten: it changed, or was just made.
    pub(super) fn copy_changed(&mut self, field: RefId) {
        self.copies.retain(|(changed, _)| *changed != field);
        self.copies.push((field, UniqueAnswers::default()));
    }

    /// Those of all the copies are forgotten: they are now the copies of the contents `changed`.
    fn copies_changed(&mut self, changed: impl Iterator<Item = RefId>) {
        self.copies = changed
            .map(|field| (field, UniqueAnswers::default()))
            .collect();
    }

    /// The evaluator of the conditions read in `copy`, that of the content `field`.
    fn in_copy<'a>(&'a self, field: RefId, copy: &'a Store) -> Evaluator<'a> {
        match self.copies.iter().find(|(changed, _)| *changed == field) {
            Some((_, answers)) => Evaluator::keeping(copy, answers),
            // Changed since the last refresh.
            None => Evaluator::new(copy),
        }
    }

    /// The number of lists whose neighbours were counted.
    #[cfg(test)]
    fn counted(&self) -> usize {
        let copies = self.copies.iter().map(|(_, answers)| answers.counted());
        self.document.counted() + copies.sum::<usize>()
    }
}

impl FormView {
    /// The copies may have changed: what the conditions found in them is forgotten.
    pub(super) fn forget_copy_answers(&mut self) {
        (self.answers).copies_changed(self.drafts.iter().map(|&(field, _)| field));
    }

    /// The conditions changed: all that they found is forgotten.
    pub(super) fn forget_answers(&mut self) {
        self.answers.document_changed();
        self.forget_copy_answers();
    }
}

/// An object of a content, in the store where its conditions are read.
pub(super) struct RowObject<'r, 'a> {
    pub(super) store: &'a Store,
    pub(super) obj: ObjectId,
    pub(super) evaluator: &'r mut Evaluator<'a>,
    /// Those of its store.
    pub(super) images: Option<Images<'a>>,
}

impl<'a> RowObjects<'a> {
    pub(super) fn new(form: FormRef<'a>, field: RefId) -> RowObjects<'a> {
        // No source holds an object of a draft: its paths start where those of the list do.
        let images = (form.object.zip(form.images)).and_then(|(parent, images)| {
            images.from(Target::Reference {
                parent,
                reference: field,
            })
        });
        RowObjects {
            form,
            field,
            document: Evaluator::keeping(form.store, &form.view.answers.document),
            copy: (form.view.draft(field))
                .map(|draft| form.view.answers.in_copy(field, draft.store())),
            // While a text is typed, no file is read: each beginning of a path would be looked for
            // on the disk.
            copy_images: match form.view.text_typed {
                true => images.map(Images::already_read),
                false => images,
            },
        }
    }

    /// `object`, of key `key` (see [`RowLine::key`]). `follows_links` tells if what is asked of it
    /// depends on an object that it designates: it is then read in the document, if it is there.
    pub(super) fn find(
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
                images: self.form.images,
            },
            None => RowObject {
                store,
                obj,
                evaluator: self.copy.as_mut()?,
                images: self.copy_images,
            },
        })
    }
}

/// The icons of the rows of a table, or of the nodes of a tree.
pub struct RowIcons<'a> {
    objects: RowObjects<'a>,
    icons: &'a ObjectIcons,
}

impl RowIcons<'_> {
    /// The icon of the object of `row`, from the values of the copy; `None` if its class gives it
    /// none.
    pub fn icon(&mut self, row: &RowLine) -> Option<ObjectIcon> {
        self.icon_of(row.object, row.key)
    }

    /// The icon of `object`, of key `key` (see [`RowLine::key`]).
    pub(super) fn icon_of(&mut self, object: ContentId, key: ContentId) -> Option<ObjectIcon> {
        let icons = self.icons;
        let follows_links = |store: &Store, obj| icons.follows_links(store, obj);
        let row = self.objects.find(object, key, follows_links)?;
        icons.icon_among(row.store, row.evaluator, row.obj, row.images)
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
        let look = form.column_look(row.class, column);
        style.of_cell(self.choose(look.and_then(|look| look.style.as_deref()), row))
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
    /// The number of lists whose neighbours were counted since the last change, for the tests.
    #[cfg(test)]
    pub(crate) fn answers_counted(&self) -> usize {
        self.view.answers.counted()
    }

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
        Some(RowIcons {
            objects: RowObjects::new(*self, reference),
            icons,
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
}
