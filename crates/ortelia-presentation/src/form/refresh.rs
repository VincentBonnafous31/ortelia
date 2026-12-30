//! What a form computes again after each intent: the cells visible, and the widgets of the fields
//! whose type depends on a path.

use std::sync::Arc;

use ortelia_model::document::Document;
use ortelia_model::metamodel::{ClassId, Model, RefId};
use ortelia_model::store::{ObjectId, Store};

use super::calendar::CalendarState;
use super::cells::{FormCell, OwnerClasses, class_of_owner, form_fields};
use super::content::{ContentId, ContentLine, ContentPath, ContentShown, GridFor, Owner};
use super::layout::Placer;
use super::table::RowTable;
use super::typing::TypingContext;
use super::{FormView, content, tree, typing};

impl FormView {
    /// Computes again which cells of the form of the object shown are shown, with the working
    /// copy, if the object shown, the revision of the document or the copy changed since the
    /// last time: after each intent and at the beginning of each frame, a comparison only.
    pub(crate) fn refresh_if_stale(&mut self, document: &Document, context: &TypingContext<'_>) {
        self.drop_stale_drafts(document);
        let validations = context.validation.validations;
        let key = Some((
            self.object,
            document.revision(),
            validations,
            self.copy_changes,
        ));
        // An object received may be in a tab that is not current.
        let changed = self.layout_key != key || self.received.is_some();
        if changed {
            self.prepare_rows(document.store(), context.validation);
            self.edited_classes = context.validation.analysis();
            if self.drafts_key != key {
                self.validate_drafts(document.store(), context.validation);
                self.drafts_key = key;
            }
            self.compute_layout(document.store(), context);
            self.compute_typed(document.store(), context);
            self.layout_key = key;
        }
        if changed || self.tables_changed {
            self.arrange_lines(document);
            self.tables_changed = false;
        }
        if changed {
            self.remember_rows(document.store());
        }
    }

    /// Computes the fields typed by their path for the object shown and the objects of the
    /// rows of its contents, with the lines just computed (see `typing`).
    fn compute_typed(&mut self, store: &Store, context: &TypingContext<'_>) {
        self.typed.clear();
        self.typing_classes = None;
        let Some(conditions) = &self.conditions else {
            return;
        };
        let (object, form) = self.current(store);
        let (Some(shown), Some(form)) = (object, form) else {
            return;
        };
        let Some(analysis) = context.validation.analysis_model() else {
            return;
        };
        let read = self.read(store);
        let rows = self.lines.iter().flat_map(|(path, lines)| {
            (lines.iter().filter_map(ContentLine::row)).map(|row| Owner::Row {
                field: path.root(),
                object: row.object,
            })
        });
        let contained = self
            .contained
            .iter()
            .map(|&(ref path, object, _)| Owner::Row {
                field: path.root(),
                object,
            });
        // The class of context of each condition, that of the object shown or of a row.
        let classes: OwnerClasses = std::iter::once(Owner::Shown)
            .chain(contained)
            .chain(rows)
            .filter_map(|owner| {
                let class = read.owned(owner).condition_class(conditions, context)?;
                Some((owner, class))
            })
            .collect();
        // No condition here: no field is typed by a path.
        if classes.is_empty() {
            return;
        }
        let class_of = |owner: Owner| class_of_owner(&classes, owner);
        // Computed apart, then stored: `form` and `conditions` borrow `self`.
        let new_lines: Vec<(ContentPath, Vec<ContentLine>)> = self
            .lines
            .iter()
            .map(|(path, lines)| {
                let field = path.root();
                let lines =
                    self.with_literals(store, shown, field, lines, conditions, analysis, &classes);
                (path.clone(), lines)
            })
            .collect();
        let mut typed = Vec::new();
        // The object shown, then those shown in their form.
        let mut forms = vec![(Owner::Shown, store, shown, self.edits.as_slice(), form)];
        for &(ref path, object, place) in &self.contained {
            let field = path.root();
            if let Some((held, obj)) = self.row_object(store, Some(shown), field, object)
                && let Some(grid) = self.object_grid(held.class_of(obj), place)
            {
                forms.push((Owner::Row { field, object }, held, obj, &[], grid));
            }
        }
        for (owner, held, obj, edits, grid) in forms {
            let Some(class) = class_of(owner) else {
                continue;
            };
            let fields = typing::typed_fields(
                conditions,
                (analysis, class),
                context.texts,
                held,
                obj,
                edits,
                form_fields(grid),
            );
            typed.extend(fields.into_iter().map(|field| (owner, field)));
        }
        let mut new_lines = new_lines;
        for (path, lines) in &mut new_lines {
            let field = path.root();
            for line in lines {
                let ContentLine::Row(row) = line else {
                    continue;
                };
                let (Some((row_store, obj)), Some(row_form)) = (
                    self.row_object(store, Some(shown), field, row.object),
                    content::row_form(&self.rows, row.class),
                ) else {
                    continue;
                };
                let fields = row_form.fields.iter().filter_map(|f| match &f.cell {
                    FormCell::Widget(field) => Some(field),
                    _ => None,
                });
                let owner = Owner::Row {
                    field,
                    object: row.object,
                };
                let Some(class) = class_of(owner) else {
                    continue;
                };
                for field in typing::typed_fields(
                    conditions,
                    (analysis, class),
                    context.texts,
                    row_store,
                    obj,
                    &[],
                    fields,
                ) {
                    // The only operator, `=`, is not shown (its value is `=`, see
                    // `reset_operator`).
                    if field
                        .typed
                        .as_ref()
                        .is_some_and(typing::Typed::single_operator)
                    {
                        row.fields.retain(|&index| {
                            !matches!(&row_form.fields[index].cell,
                                FormCell::Widget(f) if f.attr == field.attr)
                        });
                    }
                    typed.push((owner, field));
                }
            }
        }
        let analysis = analysis.clone();
        self.lines = new_lines;
        self.typed = typed;
        self.typing_classes = Some((analysis, classes));
    }

    /// The model of the analysis and the class of context of the condition of `owner`, computed
    /// with `typed`: a row copied since into the draft is named again by its copy.
    pub(super) fn typing_class(&self, owner: Owner) -> Option<(&Arc<Model>, ClassId)> {
        let (analysis, classes) = self.typing_classes.as_ref()?;
        let owner = self.translate_owner(owner);
        let found = classes
            .iter()
            .find(|(o, _)| self.translate_owner(*o) == owner);
        found.map(|&(_, class)| (analysis, class))
    }

    /// The lines of a content in that of `reference` with the values among of an enum shown as
    /// boxes: the row of such an `In` gets one box per literal, checked if one of its values is
    /// that literal; the rows of those values, and its button that adds, are removed. A value
    /// that is no literal keeps its row.
    #[allow(clippy::too_many_arguments)]
    fn with_literals(
        &self,
        store: &Store,
        shown: ObjectId,
        reference: RefId,
        lines: &[ContentLine],
        conditions: &typing::Conditions,
        analysis: &Model,
        classes: &[(Owner, ClassId)],
    ) -> Vec<ContentLine> {
        let object = |id: ContentId| self.row_object(store, Some(shown), reference, id);
        let mut out = Vec::with_capacity(lines.len());
        // The literals of the `In` being walked, and the depth of its values.
        let mut current: Option<(Vec<String>, usize)> = None;
        for line in lines.iter().cloned() {
            let depth = line.depth();
            if current.as_ref().is_some_and(|(_, values)| depth < *values) {
                current = None;
            }
            if let Some((names, values_depth)) = &current
                && depth == *values_depth
            {
                let literal = match &line {
                    ContentLine::Row(row) => object(row.object)
                        .and_then(|(s, obj)| conditions.literal_value(s, obj))
                        .is_some_and(|value| names.iter().any(|name| name == value)),
                    // The boxes add the values.
                    ContentLine::Add(_) => true,
                    ContentLine::Empty { .. } => false,
                };
                if literal {
                    continue;
                }
            }
            match line {
                ContentLine::Row(mut row) => {
                    let names = object(row.object).and_then(|(s, obj)| {
                        let owner = Owner::Row {
                            field: reference,
                            object: row.object,
                        };
                        let class = class_of_owner(classes, owner)?;
                        let names = conditions.in_literals(s, obj, analysis, class)?;
                        let values = conditions.in_values(s, obj);
                        Some((names, values))
                    });
                    if let Some((names, values)) = names {
                        row.literals = Some(
                            names
                                .iter()
                                .map(|name| (name.clone(), values.iter().any(|v| v == name)))
                                .collect(),
                        );
                        current = Some((names, row.depth + 1));
                    }
                    out.push(ContentLine::Row(row));
                }
                other => out.push(other),
            }
        }
        out
    }

    /// Computes which cells of the form of the object shown are shown, with the working copy,
    /// and the lines of its contents. Without object, a cell with a condition is hidden.
    fn compute_layout(&mut self, store: &Store, context: &TypingContext<'_>) {
        self.place_cells(store);
        if let Some(obj) = self.received {
            // The rows and the nodes that show it, the outermost content first: the form of each
            // may have another one.
            while self.select_received(store, obj) {
                self.place_cells(store);
            }
            // The tabs that hold it are shown.
            if self.show_tabs_of(store, obj) {
                self.place_cells(store);
            }
        }
        if let Some(path) = self.section_created.take()
            && self.show_tabs_to(store, &path)
        {
            self.place_cells(store);
        }
        let form = self.read(store);
        let mut contents: Vec<ContentShown> = Vec::new();
        let mut contained: Vec<(ContentPath, ContentId, GridFor)> = Vec::new();
        let mut trees = Vec::new();
        // The calendar of a field hidden is closed: the interface no longer draws its button, so
        // nothing else would close it.
        let mut calendar_shown = false;
        if let (Some(grid), Some(layout)) = (form.form, form.layout) {
            for shown in form.cells_shown(grid, layout) {
                if let Some((path, cell)) = shown.content() {
                    if !cell.is_form() && !cell.is_tree() {
                        content::add_shown(&mut contents, path.clone(), cell, shown.around.hidden);
                    }
                    if let Some(kind) = cell.grid_for()
                        && contained.iter().all(|(other, ..)| *other != path)
                        && let Some((object, _)) = form.object_in(cell, &path, shown.around.place)
                    {
                        contained.push((path.clone(), object.content_id(), kind));
                    }
                    if let (Some(head), Some(place)) = (cell.tree_head(), shown.around.place) {
                        // A tree that two cells show is computed once, drawn if one of them is.
                        let known = trees
                            .iter_mut()
                            .find(|t: &&mut tree::TreeShown| t.path == path);
                        if let Some(known) = known {
                            known.hidden &= shown.around.hidden;
                        } else {
                            trees.push(tree::TreeShown {
                                path,
                                place,
                                hidden: shown.around.hidden,
                                fill: head.fill.clone(),
                            });
                        }
                    }
                }
                calendar_shown |= self
                    .calendar
                    .is_some_and(|calendar| shown.is_drawn_field(calendar.owner, calendar.attr));
            }
        }
        let object = form.object;
        self.contained = contained;
        let marks = self.compute_contents(store, object, contents, context.validation);
        self.compute_trees(store, trees, &marks, context);
        match self.calendar {
            Some(CalendarState {
                owner: Owner::Row { field, object },
                attr,
                ..
            }) => calendar_shown |= self.shows_row_field(field, object, attr),
            Some(CalendarState {
                owner: Owner::Cell { field, row, .. },
                ..
            }) => calendar_shown = self.row_line(field, row).is_some(),
            _ => {}
        }
        if !calendar_shown {
            self.calendar = None;
        }
    }

    /// Places the cells of the form of the object shown, those of every tab.
    fn place_cells(&mut self, store: &Store) {
        self.follow_nodes(store);
        let form = self.read(store);
        let layout = (form.form).map(|grid| Placer::new(form).place(grid, form.place(), None));
        self.layout = layout;
        let form = self.read(store);
        let mut tables = Vec::new();
        if let (Some(grid), Some(layout)) = (form.form, form.layout) {
            let cells = form.cells_shown(grid, layout);
            let contents = cells.iter().filter_map(|shown| shown.content());
            tables.extend(
                contents
                    .filter(|(_, cell)| cell.has_row_form())
                    .map(|(path, cell)| RowTable {
                        path,
                        texts: cell.is_text_table(),
                    }),
            );
        }
        self.row_tables = tables;
    }
}
