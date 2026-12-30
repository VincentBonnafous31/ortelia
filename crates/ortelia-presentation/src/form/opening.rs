//! The opening of a row of a content table (key `openRows` of the widget `ContentTable`,
//! specification `form-contents`): its object, in the document, is sent on the channel of the view,
//! as a table of the window sends its selection.

use ortelia_model::store::{ObjectId, Store};

use super::{ContentCell, ContentId, ContentPath, FormIntent, FormRef, FormView, Pending, RowLine};
use crate::Intent;

impl FormRef<'_> {
    /// The intent of a double click on `row` of the table of `cell`, out of a cell being edited:
    /// opens it. `None` if the rows of the table do not open, or if the view sends on no channel.
    pub fn open_intent(&self, cell: &ContentCell, row: &RowLine) -> Option<Intent> {
        (self.view.sends && cell.opens_rows()).then(|| {
            self.intent(FormIntent::ContentOpen {
                path: self.content_path(cell),
                row: row.key,
            })
        })
    }
}

impl FormView {
    /// Selects the row of key `row` of the table of `path`, then opens it: gives its object, to be
    /// sent, or `None` until the dialog of the unapplied changes is answered. Nothing more for a row
    /// without object, now or after Apply, nor in a view without channel.
    pub(super) fn open_row(
        &mut self,
        store: &Store,
        path: ContentPath,
        row: ContentId,
    ) -> Option<ObjectId> {
        self.select_row(store, &path, row);
        // The row may be empty until the text being typed in it is read.
        self.leave_field(store);
        if !self.sends || self.is_empty_row(&path) {
            return None;
        }
        if self.read(store).modified() {
            self.pending = Some(Pending::Open(path));
            return None;
        }
        self.selected_object(store, &path)
    }

    /// The object of the document of the row selected of the table of `path`. After Apply, the row is
    /// selected again among the objects that replace those of the copy; after Discard, a row of the
    /// document is still selected, and one created in the copy is not.
    pub(super) fn selected_object(&self, store: &Store, path: &ContentPath) -> Option<ObjectId> {
        match self.selected_key(path)? {
            ContentId::Document(obj) => Some(obj).filter(|&obj| store.is_alive(obj)),
            ContentId::Draft(_) => None,
        }
    }

    /// `true` if the row selected of the table of `path`, which has a row per object, stands for no
    /// object: neither in the document, nor once the copy is applied.
    fn is_empty_row(&self, path: &ContentPath) -> bool {
        let (Some(table), Some(ContentId::Draft(obj))) =
            (self.per_object(path), self.selected_key(path))
        else {
            return false;
        };
        (self.draft(path.root())).is_some_and(|draft| draft.is_blank(obj, table.by))
    }
}
