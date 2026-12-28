//! The form of the creation dialog: the working copy of one new object, in a draft begun empty
//! for the list that will receive it. Its fields are the cells of its row in a table of this
//! list, shown one under another by the dialog.

use ortelia_config::{CheckedApp, CheckedCreator, CreatorId};
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};
use ortelia_model::validation::{Feature, Severity, validate_new};

use super::table::{TableCell, TableColumn};
use super::{
    ContentCell, ContentId, FieldCell, FormCell, FormGrid, FormIntent, FormProblemSet, FormRef,
    FormView, LinkCell, RowLine,
};
use crate::Intent;
use crate::grid::CellSpec;
use crate::labels::LabelLookup;

/// What the form of a creation dialog creates.
#[derive(Debug, Clone, Copy)]
pub(super) struct Created {
    /// The list that receives the object.
    pub(super) list: RefId,
    pub(super) class: ClassId,
    /// The number of the last texts validated (see [`FormView::validate_created`]).
    validated: Option<u64>,
}

/// What the button of a creator needs, computed after each intent.
#[derive(Debug, Clone)]
pub(crate) struct CreatorEntry {
    /// The label of the creator: the title of its dialog, and the name of its button.
    pub(crate) title: String,
    /// The contents of the document that hold its list, from the list itself up to the root:
    /// each one, an object and one of its containment references. Empty if no object can be
    /// created there now.
    pub(crate) holders: Vec<(ObjectId, RefId)>,
}

impl CreatorEntry {
    /// The object that holds its list, if an object can be created there now.
    fn parent(&self) -> Option<ObjectId> {
        self.holders.first().map(|&(parent, _)| parent)
    }
}

/// The button of a field whose property cites a creator: whether it can be clicked, and its
/// name. Its intent is given by [`FormRef::creator_intent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatorButton<'a> {
    pub enabled: bool,
    pub name: &'a str,
    feature: Feature,
}

/// A field of the creation dialog.
pub struct CreationField<'a> {
    pub label: &'a str,
    pub cell: TableCell<'a>,
    /// Its column: the key of its widget.
    pub column: &'a TableColumn,
    /// The table of the list.
    content: &'a ContentCell,
}

impl<'a> CreationField<'a> {
    /// Among `problems`, those of the object of the field.
    pub fn problems(&self, problems: &FormProblemSet<'a>) -> FormProblemSet<'a> {
        problems.table_cell(self.content, &self.cell)
    }
}

impl FormView {
    /// The form of the dialog of `creator`, without object yet (see [`FormView::begin`]).
    pub(crate) fn of_creator(
        app: &CheckedApp,
        creator: &CheckedCreator,
        model: &Model,
        lookup: &mut LabelLookup<'_>,
    ) -> FormView {
        let (_, list) = creator.list();
        let created = Created {
            list,
            class: creator.class,
            validated: None,
        };
        let holder = Some(list.owner());
        let set = creator.set;
        FormView::build(
            app,
            &creator.id,
            holder,
            false,
            set,
            Some(created),
            model,
            lookup,
        )
    }

    /// The grid of the form of a creation dialog: the list, in a table.
    pub(super) fn creation_grid(created: Created) -> FormGrid {
        FormGrid {
            grow: vec![1.0],
            cells: vec![FormCell::Content(ContentCell::table(created.list))],
            specs: vec![CellSpec {
                span: 1,
                new_row: true,
            }],
            conditions: vec![None],
        }
    }

    /// Removes from the forms of a creation dialog the buttons that would open another dialog.
    pub(super) fn remove_dialog_buttons(&mut self) {
        for (_, row) in &mut self.rows {
            row.remove_buttons();
        }
    }

    /// Begins an object of the class of the creator, for its list in `parent`: `false` if it
    /// cannot be created there.
    pub(crate) fn begin(&mut self, store: &Store, parent: ObjectId, revision: u64) -> bool {
        let Some(created) = self.created else {
            return false;
        };
        let mut draft = Draft::empty(store, parent, created.list);
        let holder = draft.holder();
        if draft.create(holder, created.list, created.class).is_none() {
            return false;
        }
        self.object = Some(parent);
        self.drafts = vec![(created.list, draft)];
        self.drafts_revision = revision;
        true
    }

    /// The object being created; `None` once its draft was given up.
    fn created_object(&self) -> Option<(RefId, ObjectId)> {
        let list = self.created?.list;
        Some((list, *self.draft(list)?.heads().first()?))
    }

    /// Validates the object being created, with the names of the document, if it changed since
    /// the last time.
    pub(crate) fn validate_created(&mut self, store: &Store) {
        let (Some(created), Some(parent)) = (&mut self.created, self.object) else {
            return;
        };
        let version = Some(self.content_version);
        if created.validated == version {
            return;
        }
        created.validated = version;
        let created = *created;
        let Some(draft) = self.draft(created.list) else {
            return;
        };
        let problems = validate_new(store, parent, draft);
        self.draft_problems.clear();
        for problem in problems {
            let key = (created.list, problem.object);
            self.draft_problems.entry(key).or_default().push(problem);
        }
    }

    /// `true` if the object being created has no error.
    pub(crate) fn can_create(&self) -> bool {
        self.created_object().is_some()
            && !(self.draft_problems.values().flatten()).any(|p| p.severity == Severity::Error)
    }

    /// Reads the text being typed, as when its field is left.
    pub(crate) fn finish(&mut self, store: &Store) {
        self.commit(store);
        self.texts_changed();
    }

    /// The object that holds the list, and the draft of the object created.
    pub(crate) fn into_created(mut self) -> Option<(ObjectId, Draft)> {
        Some((self.object?, self.drafts.pop()?.1))
    }
}

impl FormIntent {
    /// `true` for an intent of a creation dialog: that of one of its fields, or of its calendar.
    pub(crate) fn is_of_creation(&self) -> bool {
        matches!(
            self,
            FormIntent::Owned { .. } | FormIntent::ShowMonth { .. } | FormIntent::CloseCalendar
        )
    }

    /// `true` if it gives a value to a field, or the text of one.
    pub(crate) fn is_typing(&self) -> bool {
        match self {
            FormIntent::Owned { intent, .. } => intent.is_typing(),
            intent => matches!(
                intent,
                FormIntent::Type { .. } | FormIntent::Set { .. } | FormIntent::Link { .. }
            ),
        }
    }
}

impl<'a> FormRef<'a> {
    /// The same form, whose buttons of creation read `creators`, by the index of the creator.
    pub(crate) fn creators(self, creators: &'a [CreatorEntry]) -> FormRef<'a> {
        FormRef { creators, ..self }
    }

    /// The button of the creator of `field`, if the description of its attribute cites one:
    /// active if an object is shown, not in a source in read-only mode, and the list of the
    /// creator can receive an object. A field that cannot be typed in keeps it.
    pub fn creator(&self, field: &FieldCell) -> Option<CreatorButton<'a>> {
        let feature = Feature::Attribute(field.attr);
        self.creator_button(field.creator?, feature, self.content_editable())
    }

    /// The button of the creator of the list of `cell`, as [`FormRef::creator`].
    pub fn link_creator(&self, cell: &LinkCell) -> Option<CreatorButton<'a>> {
        let feature = Feature::Reference(cell.reference);
        self.creator_button(cell.creator?, feature, self.link_editable(cell))
    }

    fn creator_button(
        &self,
        creator: CreatorId,
        feature: Feature,
        editable: bool,
    ) -> Option<CreatorButton<'a>> {
        let entry = self.creators.get(creator.index())?;
        Some(CreatorButton {
            enabled: editable && entry.parent().is_some() && !self.edits_list(&entry.holders),
            name: &entry.title,
            feature,
        })
    }

    /// `true` if a list, held by the contents `holders`, is in a content copied by the form: an
    /// object added to the document would give the copy up, with all that was typed in it.
    pub(super) fn edits_list(&self, holders: &[(ObjectId, RefId)]) -> bool {
        self.view.object.is_some_and(|shown| {
            (self.view.changed_drafts()).any(|&(field, _)| holders.contains(&(shown, field)))
        })
    }

    /// The intent of a click on `button`: opens the creation dialog of its field.
    pub fn creator_intent(&self, button: &CreatorButton<'_>) -> Intent {
        Intent::OpenCreator {
            view: self.view.id.clone(),
            owner: self.owner,
            feature: button.feature,
        }
    }

    /// The creator of the field of `feature` and the object that holds its list, if its button
    /// is active.
    pub(crate) fn creator_field(&self, feature: Feature) -> Option<(CreatorId, ObjectId)> {
        let (creator, button) = match self.labelled(feature)?.1 {
            FormCell::Widget(field) => (field.creator?, self.creator(field)?),
            FormCell::Link(link) => (link.creator?, self.link_creator(link)?),
            _ => return None,
        };
        let parent = self.creators.get(creator.index())?.parent()?;
        button.enabled.then_some((creator, parent))
    }

    /// The fields of the object being created, from top to bottom.
    pub(crate) fn creation_fields(&self) -> Vec<CreationField<'a>> {
        let Some((cell, row)) = self.created_row() else {
            return Vec::new();
        };
        let columns = self.content_columns(cell).unwrap_or(&[]);
        (columns.iter())
            .filter_map(|column| {
                Some(CreationField {
                    label: &column.label,
                    cell: self.table_cell(cell, row, column)?,
                    column,
                    content: cell,
                })
            })
            .collect()
    }

    /// The table of the list, and the row of the object being created.
    fn created_row(&self) -> Option<(&'a ContentCell, &'a RowLine)> {
        let (list, object) = self.view.created_object()?;
        let cell = self.form?.cells.iter().find_map(|cell| match cell {
            FormCell::Content(content) => Some(content),
            _ => None,
        })?;
        Some((cell, self.view.row_line(list, ContentId::Draft(object))?))
    }
}
