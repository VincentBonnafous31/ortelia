//! The cell of a content field: how the objects of its reference are shown, and what a table or a
//! tree has around them.

use ortelia_config::{ButtonsPlace, CheckedMenuEntry, FormSide, RowHeight, TableOptions};
use ortelia_model::metamodel::RefId;

use crate::form::tree::TreeHead;
use crate::table::SortCriteria;

/// The widget of a content field: the containment reference whose objects it shows, and how.
#[derive(Debug, Clone)]
pub struct ContentCell {
    pub(super) reference: RefId,
    pub(super) display: Display,
    /// For a table or a tree, where the form of its object selected is; `None`: no such form.
    pub(super) form_side: Option<FormSide>,
    pub(super) buttons: ButtonsPlace,
}

/// How a content field shows its objects.
#[derive(Debug, Clone)]
pub(super) enum Display {
    Rows,
    /// In a table, with what it has around its rows (widget `ContentTable`).
    Table(TableHead),
    /// Its only object in the form of its class (widget `ContentForm`), under this label;
    /// `prefill`: Ortelia fills the object that its box creates.
    Form {
        label: String,
        prefill: bool,
    },
    /// In a tree (widget `ContentTree`).
    Tree(TreeHead),
}

/// What a table has around its rows.
#[derive(Debug, Clone, Default)]
pub(in crate::form) struct TableHead {
    /// Its label: it has no cell of its own, the table being as wide as the form.
    pub(super) label: String,
    /// Those of the section `table` that speaks for its list.
    pub(in crate::form) options: TableOptions,
    /// The sorts that the sections `table` give to its list: the first one that has a column is its
    /// first sort, as in a view.
    pub(in crate::form) first_sorts: Vec<SortCriteria>,
    /// The entries after its buttons, as declared.
    pub(in crate::form) toolbar: Vec<CheckedMenuEntry>,
    /// For a table with a row per object, the reference of its rows that designates them.
    pub(in crate::form) row_per: Option<RefId>,
    /// `true`: its cells are texts, edited in the form of their row.
    pub(super) texts: bool,
    /// `true`: its rows open, and do not stand for their objects.
    pub(super) open_rows: bool,
}

impl ContentCell {
    /// The table of `reference` alone, for the form of a creation dialog.
    pub(in crate::form) fn table(reference: RefId) -> ContentCell {
        ContentCell {
            reference,
            display: Display::Table(TableHead::default()),
            form_side: None,
            buttons: ButtonsPlace::Above,
        }
    }

    /// The containment reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// The label of a table or of a form, to draw above it; `None` for a content shown in rows,
    /// whose label is the cell before it.
    pub fn label(&self) -> Option<&str> {
        match &self.display {
            Display::Rows => None,
            Display::Table(head) => Some(&head.label),
            Display::Form { label, .. } => Some(label),
            Display::Tree(head) => Some(&head.label),
        }
    }

    /// What the table has around its rows; `None` for a content that is not in a table.
    pub(in crate::form) fn head(&self) -> Option<&TableHead> {
        match &self.display {
            Display::Table(head) => Some(head),
            _ => None,
        }
    }

    /// `true` for a content shown in a table.
    pub fn is_table(&self) -> bool {
        self.head().is_some()
    }

    /// `true` for a content whose object is shown in its form (see
    /// [`FormRef::content_form`](crate::FormRef::content_form)).
    pub fn is_form(&self) -> bool {
        matches!(self.display, Display::Form { .. })
    }

    /// `true` if Ortelia fills the object that its box creates (see `prefill`).
    pub(in crate::form) fn is_prefilled(&self) -> bool {
        matches!(self.display, Display::Form { prefill: true, .. })
    }

    /// For a table with a row per object, the reference of its rows that designates them.
    pub(crate) fn row_per(&self) -> Option<RefId> {
        self.head()?.row_per
    }

    /// For a table or a tree, where the form of its object selected is; `None`: no such form.
    pub fn form_side(&self) -> Option<FormSide> {
        self.form_side
    }

    /// `true` if its widget declares the buttons of the table or of the tree at its left (see
    /// [`FormRef::has_button_column`](crate::FormRef::has_button_column)).
    pub(crate) fn buttons_at_left(&self) -> bool {
        self.buttons == ButtonsPlace::Left
    }

    /// `true` for a table with the form of its row selected (see
    /// [`FormRef::row_detail`](crate::FormRef::row_detail)).
    pub fn has_row_form(&self) -> bool {
        self.is_table() && self.form_side.is_some()
    }

    /// `true` for a table whose cells are texts, edited in the form of their row (see
    /// [`FormRef::row_texts`](crate::FormRef::row_texts)).
    pub fn is_text_table(&self) -> bool {
        self.head().is_some_and(|table| table.texts)
    }

    /// `true` for a table whose rows open (see [`FormRef::open_intent`](crate::FormRef::open_intent)):
    /// an object received is not shown by its row, but by its own form if the view has one.
    pub(in crate::form) fn opens_rows(&self) -> bool {
        self.head().is_some_and(|table| table.open_rows)
    }

    /// `true` for a tree with the form of its node selected (see
    /// [`FormRef::tree_detail`](crate::FormRef::tree_detail)).
    pub fn has_node_form(&self) -> bool {
        self.is_tree() && self.form_side.is_some()
    }

    /// Which form of their class its objects are shown in, if they are.
    pub(in crate::form) fn grid_for(&self) -> Option<GridFor> {
        match &self.display {
            Display::Form { .. } => Some(GridFor::Content),
            Display::Tree(_) => self.form_side.map(|_| GridFor::Node),
            Display::Table(head) => self.form_side.map(|_| {
                GridFor::Row(match head.row_per {
                    Some(by) => LeftOut::Reference(by),
                    None if head.texts => LeftOut::Nothing,
                    None => LeftOut::Columns,
                })
            }),
            Display::Rows => None,
        }
    }

    /// `true` for a content shown in a tree (see
    /// [`FormRef::content_tree`](crate::FormRef::content_tree)).
    pub fn is_tree(&self) -> bool {
        self.tree_head().is_some()
    }

    /// What the tree has above its nodes; `None` for a content that is not in a tree.
    pub(in crate::form) fn tree_head(&self) -> Option<&TreeHead> {
        match &self.display {
            Display::Tree(head) => Some(head),
            _ => None,
        }
    }

    /// `true` for a table whose rows begin with the icon of their object: it has a column for
    /// them, before the others (see [`FormRef::row_icons`](crate::FormRef::row_icons)).
    pub fn has_row_icons(&self) -> bool {
        self.head().is_some_and(|table| table.options.object_icon)
    }

    /// `true` for a table that shows the headers of its columns.
    pub fn has_header(&self) -> bool {
        self.head().is_some_and(|table| table.options.header)
    }

    /// `true` for a table one row out of two of which is tinted.
    pub fn is_striped(&self) -> bool {
        self.head().is_some_and(|table| table.options.striped)
    }

    /// The height of the rows of this table, the same for all; the least one if its cells are
    /// edited in place, whose fields may need more.
    pub fn row_height(&self) -> RowHeight {
        self.head()
            .map_or_else(RowHeight::default, |table| table.options.row_height)
    }

    /// `true` if the user changes the width of the columns of this table.
    pub fn is_resizable(&self) -> bool {
        self.head().is_some_and(|table| table.options.resizable)
    }
}

/// Where the form of an object is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::form) enum GridFor {
    /// Under the box of its content.
    Content,
    /// Beside the tree whose node it is: without the contents that the tree shows.
    Node,
    /// Beside the table whose row it is.
    Row(LeftOut),
}

/// What the form of a row beside its table leaves out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::form) enum LeftOut {
    /// The properties edited in the cells of the table.
    Columns,
    /// In a table with a row per object, the reference that designates it: it names the row.
    Reference(RefId),
    /// Nothing: the table is one of texts, and the form is where its values are edited.
    Nothing,
}
