//! What is computed again after an intent: the texts, the problems, the forms, the mark of the
//! changes not saved and the title.

use ortelia_config::{SetId, TableDocument};
use ortelia_model::message::{ToUserMessage, UserMessage};
use ortelia_service::app::{OpenError, SourceStatus};

use super::dialogs::DialogKind;
use super::{AppState, OpenedApp};
use crate::labels::LabelLookup;
use crate::layout::ViewContent;
use crate::texts::Message;
use crate::units::UnitsInForce;
use crate::{UiTexts, actions, creator, form, object_label, problems, sources, validation};

/// The number of problems the dialog of the validation errors shows at most.
pub(super) const MAX_VALIDATION_LINES: usize = 100;

impl AppState {
    /// Renders in `text_language` the texts of Ortelia, the lines of the warnings and of the
    /// errors of the sources, and the status bar: the only place where they are computed, at
    /// the opening and at each change of language.
    pub(crate) fn refresh_texts(&mut self) {
        let language = self.text_language;
        self.texts = UiTexts::new(&self.catalog, language);
        if let Some(app) = &mut self.app {
            actions::Action::retext(&mut app.actions, &self.catalog, language);
        }
        self.deletion_lines = self.deletion_text();
        self.dialog_lines = self.dialog_text();
        self.render_validation();
        self.render_stale();
        self.render_lost();
        // Only the catalog is borrowed by the closure: the other fields stay free.
        let catalog = &self.catalog;
        let text = |message: Message<'_>| catalog.text(language, &message);
        let user = |message: &UserMessage| catalog.user_text(language, message);
        let mut warnings = Vec::new();
        let mut source_errors = Vec::new();
        self.open_lines = self
            .open_error
            .iter()
            .flat_map(OpenError::user_messages)
            .map(|message| user(&message))
            .collect();
        self.save_lines = self
            .save_errors
            .iter()
            .map(|error| user(&error.user_message()))
            .collect();
        if let Some(app) = &self.app {
            let context = &app.context;
            warnings.extend(
                context
                    .warnings()
                    .iter()
                    .map(|w| user(&w.what.user_message())),
            );
            warnings.extend(context.missing_files().iter().map(|missing| {
                text(Message::SourceFileMissing {
                    file: &missing.file.display().to_string(),
                    source: &missing.source,
                })
            }));
            warnings.extend(self.left_behind.then(|| text(Message::PreviewLeftBehind)));
            warnings.extend(app.missing_labels.iter().map(|key| {
                text(Message::MissingLabel {
                    key,
                    lang: &app.language,
                })
            }));
            for source in context.sources() {
                // A source fails only reading a file, which it keeps as its location.
                if let (SourceStatus::Failed(error), Some(file)) =
                    (&source.status, &source.location)
                {
                    source_errors.extend(sources::error_lines(
                        catalog, language, &source.id, error, file,
                    ));
                }
            }
        }
        self.status_bar = (!warnings.is_empty()).then(|| {
            text(Message::WarningCount {
                count: warnings.len(),
            })
        });
        self.warnings = warnings;
        self.source_errors = source_errors;
    }

    /// Validates the document again if its revision changed, and renders again what shows its
    /// problems: at most once per intent and per revision.
    pub(crate) fn refresh_validation(&mut self) {
        let Some(app) = &mut self.app else {
            return;
        };
        if app.validation.refresh(&app.context, &app.images) {
            self.render_validation();
        }
        self.refresh_problems();
    }

    /// Rebuilds the document of the problems, if a view shows it and if it is not that of the
    /// revision validated in the current language. Each table of the problems keeps the problems
    /// it had selected that still exist, found again by their keys, and sends nothing.
    pub(super) fn refresh_problems(&mut self) {
        let Some(OpenedApp {
            context,
            layout,
            validation,
            problems: Some(current),
            language,
            units,
            ..
        }) = &mut self.app
        else {
            return;
        };
        if !current.is_stale(validation.validations, language, units) {
            return;
        }
        let rebuilt = current.rebuild(&problems::Sources {
            app: context.app(),
            store: context.document().store(),
            validation,
            language,
            units,
            catalog: &self.catalog,
            text_language: self.text_language,
        });
        // The image of an object of the previous document: the object of the new one that has
        // its key.
        let image = |obj| {
            current
                .key(obj)
                .and_then(|key| rebuilt.object_of(key, validation))
        };
        for view in layout.views_mut() {
            if let ViewContent::Table(table) = &mut view.content
                && table.document() == TableDocument::Problems
            {
                table.remap(&image);
                // Prepared at once, so that the table never reads the new document with the
                // indexes of the previous one. Its event is thrown away: a rebuild sends nothing.
                let _ = table.prepare(rebuilt.document());
            }
        }
        *current = rebuilt;
    }

    /// Renders in the language of the texts the numbers of validation problems, and the lines
    /// of their dialog if it is open.
    fn render_validation(&mut self) {
        let counts = self
            .app
            .as_ref()
            .map_or_else(Default::default, |app| app.validation.counts());
        self.validation_count = validation::count_text(&self.catalog, self.text_language, counts);
        self.validation_lines = self.validation_text();
    }

    /// The lines of the dialog of the validation problems, if it is open: one per problem, the
    /// first ones, each with the mark of its severity, the label of its object (that of its
    /// class if it is empty), the label of its property if it has one, and its message.
    pub(super) fn validation_text(&self) -> Vec<String> {
        let (Some(DialogKind::Validation), Some(app)) = (self.dialog, self.app.as_ref()) else {
            return Vec::new();
        };
        let store = app.context.document().store();
        let model = store.model();
        let checked = app.context.app();
        // Quiet: rendered again at each revision while the dialog is open.
        let mut lookup = LabelLookup::quiet(&checked.labels, model, &app.language)
            .with_units(app.units_in_force())
            .with_texts((&self.catalog, self.text_language));
        let problems = app.validation.problems();
        let shown = &problems[..problems.len().min(MAX_VALIDATION_LINES)];
        let mut classes: Vec<_> = shown.iter().map(|p| store.class_of(p.object)).collect();
        classes.sort();
        classes.dedup();
        let labels =
            object_label::ObjectLabels::new(checked, model, SetId::DEFAULT, classes, &mut lookup);
        let (catalog, language) = (&self.catalog, self.text_language);
        shown
            .iter()
            .map(|problem| {
                let object = labels.text(store, problem.object);
                validation::dialog_line(catalog, language, &mut lookup, store, &object, problem)
            })
            .collect()
    }

    /// Computes again which cells each form view shows, if its object, its working copy or the
    /// document changed since: after each intent and at the beginning of each frame.
    pub(super) fn refresh_forms(&mut self) {
        let Some(OpenedApp {
            context,
            layout,
            validation,
            creators,
            creator,
            chooser_trees,
            language,
            units,
            ..
        }) = &mut self.app
        else {
            return;
        };
        let created = creator.iter_mut().map(|state| &mut state.form);
        let forms = layout.forms_mut().chain(created);
        for form in forms.filter(|form| form.has_stale_texts()) {
            let (app, store) = (context.app(), context.document().store());
            // Quiet: a missing label was reported at the opening.
            let mut lookup = LabelLookup::quiet(&app.labels, store.model(), language)
                .with_units(UnitsInForce::new(app, units))
                .with_texts((&self.catalog, self.text_language));
            form.relabel(app, store.model(), store, &mut lookup);
        }
        creator::refresh_entries(creators, context);
        let document = context.document();
        let typing = form::TypingContext {
            validation,
            app: context.app(),
            choosers: chooser_trees,
            texts: form::TypingTexts {
                booleans: [&self.texts.value_true, &self.texts.value_false],
                among: &self.texts.operator_among,
            },
        };
        let mut reset = false;
        for form in layout.forms_mut() {
            form.refresh_if_stale(document, &typing);
            reset |= form.take_content_reset();
        }
        if let Some(state) = creator {
            state.form.refresh_if_stale(document, &typing);
            // Its list changed elsewhere, or a name it gave: the object begun is given up.
            if state.form.take_content_reset() {
                *creator = None;
            } else {
                state.form.validate_created(document.store());
            }
        }
        // Another dialog open keeps its place: the form shows the document again anyway.
        if reset && self.dialog.is_none() {
            self.dialog = Some(DialogKind::ContentChanged);
        }
    }

    /// Computes again which sources are modified, among those that are not yet, if the document
    /// changed since the last time; then the title and the marks of the tree. At most once per
    /// intent and per revision: the cost is that of the transactions since the last writing of
    /// each source not modified.
    pub(crate) fn refresh_modified(&mut self) {
        let Some(app) = &mut self.app else {
            return;
        };
        let revision = app.context.document().revision();
        if app.checked_at == revision {
            return;
        }
        let checked = std::mem::replace(&mut app.checked_at, revision);
        let mut changed = false;
        for index in 0..app.modified.len() {
            if !app.modified[index] && app.context.is_source_modified_since(index, checked) {
                app.modified[index] = true;
                changed = true;
            }
        }
        // The holder of a list may have been replaced, though no source changed state.
        let holders = sources::modified_holders(&app.context, &app.modified);
        if changed || holders != app.modified_holders {
            app.modified_holders = holders;
            self.refresh_title();
        }
    }

    /// A source changed state, written, read again or emptied: the title and the marks of the
    /// tree follow.
    pub(crate) fn modification_changed(&mut self) {
        if let Some(app) = &mut self.app {
            app.modified_holders = sources::modified_holders(&app.context, &app.modified);
        }
        self.refresh_title();
    }

    /// The title of the window: that of the application, preceded by `*` while it is modified.
    pub(crate) fn refresh_title(&mut self) {
        if let Some(app) = &self.app {
            self.window.title = if app.is_modified() {
                format!("*{}", app.title)
            } else {
                app.title.clone()
            };
        }
    }
}
