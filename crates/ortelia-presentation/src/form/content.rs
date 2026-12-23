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

use std::sync::Arc;

use ortelia_config::{CheckedApp, CheckedElement, CheckedGrid, SetId, Shown};
use ortelia_model::condition::{CheckedCondition, Evaluator};
use ortelia_model::document::{Change, Document, OwnedValue, Target};
use ortelia_model::draft::Draft;
use ortelia_model::metamodel::{AttrId, ClassId, Model, RefId};
use ortelia_model::store::{LinkRef, ObjectId, Store};
use ortelia_model::validation::{Edits, validate_object};

use super::{
    Builder, CalendarState, FormCell, FormGrid, FormIntent, FormLayout, FormView, deduced_form,
};
use crate::format::Conventions;
use crate::labels::LabelLookup;

/// An object of a content: in the document while its content has not changed, in the draft of
/// the content after. A sum type, like a `std::variant` in C++: an identifier of the document
/// never passes for one of the draft, whose store starts at zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentId {
    Document(ObjectId),
    Draft(ObjectId),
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

/// Who a field of a form belongs to: the object shown, or the object of a row of the content
/// field of the reference `field`. The text being typed and the calendar open are kept under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Shown,
    Row { field: RefId, object: ContentId },
}

/// The widget of a content field: the containment reference whose objects it shows, in rows or in
/// a table.
#[derive(Debug, Clone)]
pub struct ContentCell {
    reference: RefId,
    /// `true` for the widget `ContentTable`.
    pub(super) table: bool,
    /// The index of the cell of its label, in the same grid.
    label_cell: usize,
}

impl ContentCell {
    /// The containment reference shown.
    pub fn reference(&self) -> RefId {
        self.reference
    }

    /// The index of the cell of its label, in the same grid: the interface links the rows to
    /// it, for the accessibility.
    pub fn label_cell(&self) -> usize {
        self.label_cell
    }
}

/// The form of a row, for one class: the fields of the form of the class one after the other,
/// groups flattened, without separator nor fixed text, then its content fields apart (design
/// D123). Built at the opening, and again at each change of language.
#[derive(Debug)]
pub struct RowForm {
    pub fields: Vec<RowField>,
    /// The content fields: their reference, and the conditions under which they are shown
    /// (that of the field and those of its groups, all of which must hold).
    contents: Vec<(RefId, Vec<Arc<CheckedCondition>>)>,
}

impl RowForm {
    /// The references that its content fields show.
    pub(super) fn content_references(&self) -> impl Iterator<Item = RefId> + '_ {
        self.contents.iter().map(|&(reference, _)| reference)
    }
}

/// A field of a row: its label, then its widget.
#[derive(Debug)]
pub struct RowField {
    pub label: String,
    /// A [`FormCell::Widget`] or a [`FormCell::Link`].
    pub cell: FormCell,
    /// The conditions under which it is shown: that of the field and those of its groups.
    visible: Vec<Arc<CheckedCondition>>,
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
    /// 0 for an object of the reference of the field, 1 for an object it contains, and so on.
    pub depth: usize,
    pub class: ClassId,
    /// The containment reference that holds the object.
    pub reference: RefId,
    /// The indices of the fields of the row form of its class shown for the object.
    pub fields: Vec<usize>,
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

/// The button that adds an object at the end of a list.
#[derive(Debug, Clone, PartialEq)]
pub struct AddLine {
    /// The object that holds the list; `None`: the object shown.
    pub parent: Option<ContentId>,
    pub reference: RefId,
    pub depth: usize,
    /// `true` if the list holds as many objects as its upper bound: the button is disabled.
    pub full: bool,
}

/// The classes a containment reference accepts: its type and its concrete subclasses, in the
/// order of the model, with their labels.
pub(super) type ClassChoices = Vec<(RefId, Vec<(ClassId, String)>)>;

/// Adds to `refs` the reference of each content cell of `grid`, groups included.
pub(super) fn content_references(grid: &FormGrid, refs: &mut Vec<RefId>) {
    for cell in &grid.cells {
        match cell {
            FormCell::Content(content) if !refs.contains(&content.reference) => {
                refs.push(content.reference);
            }
            FormCell::Group { grid, .. } => content_references(grid, refs),
            _ => {}
        }
    }
}

/// The row forms of the classes that can appear in the contents of `refs`, nested contents
/// included, and the classes each of these references accepts.
pub(super) fn row_forms(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    mut refs: Vec<RefId>,
    lookup: &mut LabelLookup<'_>,
) -> (Vec<(ClassId, RowForm)>, ClassChoices) {
    let mut forms: Vec<(ClassId, RowForm)> = Vec::new();
    let mut choices = Vec::new();
    // A worklist: the references of the nested contents are added as their classes are met.
    let mut next = 0;
    while let Some(&reference) = refs.get(next) {
        next += 1;
        let target = model.reference(reference).target();
        let classes: Vec<ClassId> = model.concrete_classes_of(target).map(|c| c.id()).collect();
        choices.push((
            reference,
            classes.iter().map(|&c| (c, lookup.class(c))).collect(),
        ));
        for class in classes {
            if forms.iter().any(|(c, _)| *c == class) {
                continue;
            }
            let form = row_form_of(app, model, set, class, lookup);
            for (inner, _) in &form.contents {
                if !refs.contains(inner) {
                    refs.push(*inner);
                }
            }
            forms.push((class, form));
        }
    }
    (forms, choices)
}

/// The row form of `class`: from the form of its presentation, or of its nearest super class
/// that declares one, or else from the form deduced from the model, with its containments.
fn row_form_of(
    app: &CheckedApp,
    model: &Model,
    set: SetId,
    class: ClassId,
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
    let mut form = RowForm {
        fields: Vec::new(),
        contents: Vec::new(),
    };
    builder.flatten(checked, &[], &mut form);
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
                    form.fields.push(RowField {
                        label: self.label(field),
                        cell,
                        visible: with(&field.visible),
                    });
                }
                CheckedElement::Content(content) => {
                    form.contents
                        .push((content.reference, with(&content.visible)));
                }
                CheckedElement::Group { grid, visible, .. } => {
                    self.flatten(grid, &with(visible), form);
                }
                CheckedElement::Separator { .. } | CheckedElement::Text { .. } => {}
            }
        }
    }

    /// The cells of a content field: its label, then its rows.
    pub(super) fn content(
        &mut self,
        reference: RefId,
        table: bool,
        label: Option<&str>,
        label_cell: usize,
    ) -> [FormCell; 2] {
        let text = match label {
            Some(key) => self.lookup.key(key),
            None => self.lookup.reference(self.class, reference),
        };
        [
            FormCell::Label(text),
            FormCell::Content(ContentCell {
                reference,
                table,
                label_cell,
            }),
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
    draft: bool,
    evaluator: Evaluator<'a>,
    lines: Vec<ContentLine>,
}

impl Walker<'_> {
    fn id(&self, obj: ObjectId) -> ContentId {
        if self.draft {
            ContentId::Draft(obj)
        } else {
            ContentId::Document(obj)
        }
    }

    fn parent(&self, obj: ObjectId) -> Option<ContentId> {
        (obj != self.top).then(|| self.id(obj))
    }

    /// Adds the lines of the reference `reference` of `parent`, at `depth`, then those of the
    /// contents of each of its objects, under its row.
    fn walk(&mut self, parent: ObjectId, reference: RefId, depth: usize) {
        // Copied out of `self`, which `holds` borrows mutably.
        let (store, forms) = (self.store, self.forms);
        let model = store.model();
        let shape = model.reference(reference);
        let children = store.children(parent, reference);
        if !shape.is_many() && children.is_empty() {
            self.lines.push(ContentLine::Empty {
                parent: self.parent(parent),
                reference,
                depth,
            });
        }
        let last = children.len().saturating_sub(1);
        let edits = Edits::default();
        for (index, &child) in children.iter().enumerate() {
            let class = store.class_of(child);
            let form = row_form(forms, class);
            let fields = form.map_or_else(Vec::new, |form| {
                (0..form.fields.len())
                    .filter(|&i| {
                        form.fields[i]
                            .visible
                            .iter()
                            .all(|c| self.evaluator.holds(c, child, &edits))
                    })
                    .collect()
            });
            self.lines.push(ContentLine::Row(RowLine {
                object: self.id(child),
                depth,
                class,
                reference,
                fields,
                single: !shape.is_many(),
                moves: (shape.is_many() && shape.is_ordered()).then_some((index > 0, index < last)),
                removable: shape.is_many(),
                literals: None,
            }));
            for (inner, conditions) in form.map_or(&[][..], |f| &f.contents) {
                if conditions
                    .iter()
                    .all(|c| self.evaluator.holds(c, child, &edits))
                {
                    self.walk(child, *inner, depth + 1);
                }
            }
        }
        if shape.is_many() {
            self.lines.push(ContentLine::Add(AddLine {
                parent: self.parent(parent),
                reference,
                depth,
                full: self.store.is_full(parent, reference),
            }));
        }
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

    /// Changes the draft of the content of `field`, copying it first if needed: `op` receives
    /// the draft and the object `object` in it (`None`: the holder, for the object shown), and
    /// tells whether it changed something. A copy made for nothing is given up.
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
        let before = self.drafts.len();
        // Each draft is checked against the names, even one whose content changed: it remembers
        // the names that fit now.
        self.drafts.retain_mut(|(reference, draft)| {
            let lost = draft.lost_targets(store);
            !lost
                && !changes
                    .iter()
                    .any(|change| changes_content(store, change, holder, *reference))
        });
        if self.drafts.len() == before {
            return;
        }
        let kept = |field: RefId| self.drafts.iter().any(|(r, _)| *r == field);
        if matches!(&self.typing, Some((Owner::Row { field, .. }, ..)) if !kept(*field)) {
            self.typing = None;
        }
        self.copy_changes += 1;
        self.content_reset = true;
    }

    /// `true` once, after a draft was given up: the application then opens its dialog.
    pub(crate) fn take_content_reset(&mut self) -> bool {
        std::mem::take(&mut self.content_reset)
    }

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
        match owner {
            Owner::Row { field: f, .. } if f == field => self.translate_owner(owner),
            _ => owner,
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
        let parent = parent.map(|p| self.translate(field, p));
        self.edit_content(field, parent, store, |draft, parent| {
            draft.create(parent, reference, class).is_some()
        });
    }

    /// Computes the lines of the content fields `refs` for the object shown (none without
    /// object), and validates the objects of the drafts: with the placements, under the same key
    /// (design D112).
    pub(super) fn compute_contents(
        &mut self,
        store: &Store,
        object: Option<ObjectId>,
        refs: Vec<RefId>,
    ) {
        let Some(object) = object else {
            self.lines.clear();
            self.draft_problems.clear();
            return;
        };
        let mut lines = Vec::with_capacity(refs.len());
        for reference in refs {
            let (store, top, draft) = match self.draft(reference) {
                Some(draft) => (draft.store(), draft.holder(), true),
                None => (store, object, false),
            };
            let mut walker = Walker {
                store,
                forms: &self.rows,
                top,
                draft,
                evaluator: Evaluator::new(store),
                lines: Vec::new(),
            };
            walker.walk(top, reference, 0);
            lines.push((reference, walker.lines));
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
                        (*field, obj, problems)
                    })
            })
            .filter(|(_, _, problems)| !problems.is_empty())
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

    /// The row of `object` among the lines of the content field `field`.
    fn row_line(&self, field: RefId, object: ContentId) -> Option<&RowLine> {
        let (_, lines) = self.lines.iter().find(|(r, _)| *r == field)?;
        lines.iter().find_map(|line| match line {
            ContentLine::Row(row) if row.object == object => Some(row),
            _ => None,
        })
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
        let mut refs = Vec::new();
        shown_contents(grid, &layout, &mut refs);
        // Only the contents that hold `obj`, at any depth, are walked.
        refs.into_iter()
            .filter(|&field| in_content(store, obj, holder, field))
            .any(|field| {
                let mut walker = Walker {
                    store,
                    forms: &self.rows,
                    top: holder,
                    draft: false,
                    evaluator: Evaluator::new(store),
                    lines: Vec::new(),
                };
                walker.walk(holder, field, 0);
                walker.lines.iter().any(
                    |line| matches!(line, ContentLine::Row(row) if row.object == ContentId::Document(obj)),
                )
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

/// Adds to `refs` the reference of each content cell of `grid` that `layout` shows.
pub(super) fn shown_contents(grid: &FormGrid, layout: &FormLayout, refs: &mut Vec<RefId>) {
    for (index, cell) in grid.cells.iter().enumerate() {
        match cell {
            FormCell::Content(content)
                if layout.placement(index).is_some() && !refs.contains(&content.reference) =>
            {
                refs.push(content.reference);
            }
            FormCell::Group { grid, .. } => {
                if let Some(inner) = layout.group(index) {
                    shown_contents(grid, inner, refs);
                }
            }
            _ => {}
        }
    }
}

/// The intent `intent` for a field of `owner`: a field intent of a row is wrapped with its row.
pub(super) fn owned_intent(owner: Owner, intent: FormIntent) -> FormIntent {
    match owner {
        Owner::Row { field, object } if intent.is_field_intent() => FormIntent::Row {
            field,
            object,
            intent: Box::new(intent),
        },
        _ => intent,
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
