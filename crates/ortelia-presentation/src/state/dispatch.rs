//! The intents of the interface, applied one by one, and what follows each of them.

use ortelia_config::TableDocument;
use ortelia_model::store::Store;
use ortelia_service::builtin::DESIGN_MODEL_SOURCE;

use super::dialogs::DialogKind;
use super::opening::{check_constraint_messages, check_source_labels};
use super::{AppState, OpenedApp, shows_read_only, window_title};
use crate::broker::Event;
use crate::labels::LabelLookup;
use crate::language::Initial;
use crate::layout::ViewContent;
use crate::sources::same_name;
use crate::sync::Followed;
use crate::texts::TextLanguage;
use crate::units::{self, UnitsInForce};
use crate::{Intent, actions, broker, chooser, configuration, creator, menu, problems, renames};

impl AppState {
    /// Applies an intent to the content of `view` by `apply`, which gives the event to send, if
    /// any.
    fn apply_to(
        &mut self,
        view: &str,
        apply: impl FnOnce(&mut ViewContent, &Store) -> Option<Event>,
    ) {
        let Some(OpenedApp {
            context,
            layout,
            broker,
            ..
        }) = &mut self.app
        else {
            return;
        };
        let store = context.document().store();
        // As for a table: the borrow of the view ends before the event is delivered.
        let event = (layout.view_mut(view)).and_then(|node| apply(&mut node.content, store));
        if let Some(event) = event {
            broker::publish(layout, broker, store, view, &event);
        }
    }

    /// Delivers `event` on the channel `channel`, as if a widget outside the window had sent
    /// it: for the tests, which send events no widget produces (the object `Annuaire`).
    #[cfg(test)]
    pub(crate) fn publish_on(&mut self, channel: &str, event: &broker::Event) {
        let app = self.app.as_mut().expect("an application");
        let channel = app.broker.channel(channel).expect("a channel").clone();
        broker::deliver(
            &mut app.layout,
            app.context.document().store(),
            &channel,
            None,
            event,
        );
    }

    /// Applies an intent of the main window, then computes again whether the application is
    /// modified: only an intent changes the document. [`AppState::dispatch_from`] for those of the
    /// other windows.
    pub fn dispatch(&mut self, intent: Intent) {
        self.dispatch_from(None, intent);
    }

    /// Applies an intent, and does what follows it.
    pub(crate) fn apply(&mut self, intent: Intent) {
        self.dispatch_one(intent);
        self.after_intent();
    }

    /// What follows each intent, whatever it changed.
    pub(crate) fn after_intent(&mut self) {
        self.settle_design_closing();
        // An import changed, added or removed by the intent loads or unloads its models, in a
        // transaction of its own; at the cost of a signature otherwise.
        self.name_model_to_create();
        if let Some(app) = &mut self.app {
            app.context.refresh_model_imports();
        }
        // The validation first: the forms type the fields of the conditions by the analysis
        // of the revision.
        self.refresh_validation();
        self.refresh_forms();
        self.refresh_modified();
        self.refresh_preview();
        self.refresh_view_configs();
    }

    /// In the window of design, the model whose file does not exist yet takes the name that the
    /// configuration gives it, unless another file has it.
    fn name_model_to_create(&mut self) {
        let Some(app) = self.app.as_mut().filter(|_| self.is_design) else {
            return;
        };
        let mut sources = app.context.sources().iter();
        let Some(index) = sources.position(|s| s.id == DESIGN_MODEL_SOURCE && s.to_create) else {
            return;
        };
        if let Some(file) = configuration::cited_model(&app.context)
            && !(app.context.sources().iter())
                .any(|s| (s.location.as_deref()).is_some_and(|other| same_name(other, &file)))
            && !file.exists()
        {
            app.context.rename_file_to_create(index, file);
        }
    }

    pub(crate) fn dispatch_one(&mut self, intent: Intent) {
        // The fields of the creation dialog open are the only ones that can be typed in.
        if let Intent::Form { intent, .. } = &intent
            && self.type_in_creator(intent)
        {
            return;
        }
        // While one of these dialogs is open, the rest of the window receives nothing.
        if self.own_dialog_open()
            && matches!(
                intent,
                Intent::Form { .. }
                    | Intent::Table { .. }
                    | Intent::Tree { .. }
                    | Intent::Chart { .. }
            )
        {
            return;
        }
        match intent {
            Intent::OpenChooser {
                view,
                owner,
                feature,
            } => self.open_chooser(view, owner, feature),
            Intent::OpenCreator {
                view,
                owner,
                feature,
            } => self.open_creator(view, owner, feature),
            Intent::Creator(intent) => self.apply_creator(intent),
            Intent::OpenSync(subject) => self.open_sync(subject),
            Intent::WriteMenuBar => self.write_menu_bar(),
            Intent::Sync(intent) => self.apply_sync(intent),
            Intent::ModelImport(intent) => self.apply_model_import(intent),
            Intent::Form { view, intent } => {
                let Some(OpenedApp {
                    context,
                    layout,
                    broker,
                    validation,
                    chooser_trees,
                    path_choosers,
                    ..
                }) = &mut self.app
                else {
                    return;
                };
                // Two fields borrowed apart: the layout changed, and the document, changed by
                // Apply.
                let opened = if let Some(node) = layout.view_mut(&view)
                    && let ViewContent::Form(form) = &mut node.content
                {
                    let read_only = shows_read_only(context, form);
                    // The paths through the object renamed are found before it is.
                    let renaming = form.renaming(&intent, context.document().store());
                    let in_contents = if path_choosers.has_identifiers(context.app()) {
                        form.content_renamings(&intent, context.document().store())
                    } else {
                        Vec::new()
                    };
                    let mut follow = |renaming: &renames::Renaming, in_content| {
                        let follower = renames::Follower {
                            app: context.app(),
                            store: context.document().store(),
                            trees: chooser_trees,
                            choosers: path_choosers,
                            validation,
                            renaming,
                            in_content,
                        };
                        form.follow_in_copy(&follower);
                        renames::followed_paths(context, &follower)
                    };
                    let mut followed = renaming.map_or(Followed::default(), |renaming| {
                        let paths = follow(&renaming, false);
                        Followed::new(context, &renaming, paths)
                    });
                    for renaming in &in_contents {
                        followed.paths.extend(follow(renaming, true));
                    }
                    form.apply(intent, read_only, context.document_mut(), &followed)
                } else {
                    None
                };
                if let Some(obj) = opened {
                    broker::open(layout, broker, context.document().store(), &view, obj);
                }
            }
            Intent::Table { view, intent } => {
                let Some(OpenedApp {
                    context,
                    layout,
                    broker,
                    problems,
                    ..
                }) = &mut self.app
                else {
                    return;
                };
                // `if let` chained with `&&` (Rust 2024): each step goes on only if the
                // previous one matched. The borrow of the table ends with the block, before the
                // event is delivered to the other views.
                let event = if let Some(node) = layout.view_mut(&view)
                    && let ViewContent::Table(table) = &mut node.content
                {
                    match (table.document(), problems.as_ref()) {
                        (TableDocument::App, _) => table.apply(intent, context.document().store()),
                        // The problems selected are replaced by their faulty objects: an object
                        // of the document of the problems never reaches the broker.
                        (TableDocument::Problems, Some(problems)) => {
                            let event = table.apply(intent, problems.document().store());
                            event.map(|event| Event::select(problems.targets(&event.objects)))
                        }
                        (TableDocument::Problems, None) => None,
                    }
                } else {
                    None
                };
                // Delivered now, before any other intent.
                if let Some(event) = event {
                    broker::publish(layout, broker, context.document().store(), &view, &event);
                }
            }
            Intent::Tree { view, intent } => self.apply_to(&view, |content, store| match content {
                ViewContent::Tree(tree) => tree.apply(intent, store),
                _ => None,
            }),
            Intent::Chart { view, intent } => {
                self.apply_to(&view, |content, store| match content {
                    ViewContent::Chart(chart) => chart.apply(intent, store),
                    _ => None,
                })
            }
            Intent::SplitResized { split, shares } => {
                if let Some(split) = self.app.as_mut().and_then(|a| a.layout.split_mut(&split)) {
                    // Ignored if the shares are not one per child, each finite and positive.
                    split.set_parts(&shares);
                }
            }
            Intent::ShowTab { stack, tab } => {
                if let Some(app) = &mut self.app
                    && let Some(stack) = app.layout.tab_stack_mut(&stack)
                {
                    stack.choose(&tab, app.context.document().store());
                }
            }
            Intent::SplitReleased { split } => self.split_released(&split),
            Intent::Arrange(intent) => self.arrange(intent),
            Intent::ViewConfig { view, intent } => self.configure_view(&view, intent),
            Intent::ShowWarnings => {
                if !self.dialog_shown() && self.status_bar.is_some() {
                    self.dialog = Some(DialogKind::Warnings);
                }
            }
            Intent::ShowValidation => {
                if !self.dialog_shown() && self.validation_count.is_some() {
                    self.dialog = Some(DialogKind::Validation);
                    self.validation_lines = self.validation_text();
                }
            }
            Intent::ShowPreview => {
                if !self.dialog_shown() && self.stale.is_some() {
                    self.dialog = Some(DialogKind::Preview);
                }
            }
            Intent::SaveModelAndData => self.save_model_then_data(),
            // Of the window of design: see `dispatch_design`.
            Intent::SaveModelOnly => {}
            Intent::CloseDialog => {
                // The dialog of an opening that failed only closes with the window; that of the
                // unapplied changes is not stored, and closes by one of its answers only.
                if self.dialog != Some(DialogKind::OpenFailed) {
                    self.dialog = None;
                    self.pending_deletion = None;
                    self.pending_removal = None;
                    self.deletion_lines.clear();
                    self.validation_lines.clear();
                    self.dialog_lines.clear();
                    self.open_failure = None;
                    self.pending_save = None;
                }
            }
            Intent::SetLanguage(language) => {
                self.set_language(&language);
                self.design_follows_language(&language);
            }
            Intent::SetUnit { quantity, unit } => self.set_unit(&quantity, unit.as_deref()),
            Intent::Action { view, action } => self.run_action(&view, &action),
            Intent::ConfirmDelete(fate) => self.confirm_deletion(fate),
            Intent::WindowAction { action } => self.run_window_action(&action),
            Intent::SaveSourceFirst => self.save_source_first(),
            Intent::DiscardSourceChanges => self.discard_source_changes(),
            Intent::FileChosen { id, path } => self.file_chosen(id, path),
            Intent::Chooser(intent) => self.apply_chooser(intent),
            Intent::ImageChooser(intent) => self.apply_image_chooser(intent),
            Intent::OpenFailed { id, error } => self.open_failed(id, error),
            Intent::Quit => self.quit_requested = true,
            Intent::Save => {
                // Not over a dialog: the interface draws none of its entries then.
                if self.dialog_shown() {
                    return;
                }
                let writes = self.app.as_ref().is_some_and(OpenedApp::has_to_write);
                if writes && self.configuration_refused() {
                    self.dialog = Some(DialogKind::InvalidConfiguration);
                } else {
                    self.save_all(false);
                }
            }
            Intent::SaveAnyway => {
                if self.dialog == Some(DialogKind::InvalidConfiguration) {
                    self.dialog = None;
                    self.save_all(false);
                }
            }
            Intent::SaveAndClose => {
                if self.dialog == Some(DialogKind::UnsavedChanges) {
                    self.dialog = None;
                    self.install_trial();
                    self.save_all(true);
                }
            }
            Intent::RequestClose => self.request_close(),
            Intent::ToggleDesign => self.toggle_design(),
            Intent::Repair => self.begin_repair(),
            Intent::CloseDesign => self.dispatch_design(Intent::CloseDesign),
            Intent::RefreshImages => self.refresh_images(),
            Intent::Design(intent) => self.dispatch_design(*intent),
            Intent::WindowResized { width, height } => {
                if width.is_finite() && height.is_finite() {
                    self.reported_size = Some((width, height));
                }
            }
            Intent::DesignWindowChanged(geometry) => self.design_window_changed(geometry),
            Intent::OpenWindow { window } => self.open_window_named(&window),
            Intent::CloseWindow { window } => self.close_window(&window),
            Intent::SecondaryWindowChanged { window, geometry } => {
                self.window_changed(&window, geometry);
            }
        }
    }

    /// The user asks to close the window (its close button, the action `Quit`): the application
    /// of design asks first, by its dialog, if its models have unsaved changes; then the
    /// application closes, at once without unsaved changes, else after the dialog of the unsaved
    /// changes.
    pub(crate) fn request_close(&mut self) {
        if self.close_design_first() {
            return;
        }
        // A file request that waits is given up, with what waited for it.
        self.abandon_file_request();
        if self.data_modified_at_close() {
            // Over any other dialog but that of an opening that failed, which has no
            // application, hence no change.
            self.dialog = Some(DialogKind::UnsavedChanges);
        } else {
            self.quit_requested = true;
        }
    }

    /// `true` in the window of design if the application would not open with the configuration
    /// edited: whatever source is written, the model may be at fault.
    pub(super) fn configuration_refused(&self) -> bool {
        (self.app.as_ref()).is_some_and(|app| app.validation.configuration_refused())
    }

    /// Makes `language` the current language, if `languages` has it: it becomes the choice of
    /// the user, saved in the session state. If it is already the current one, nothing is
    /// computed; otherwise everything that depends on the language is computed again, by the
    /// same functions as at the opening, and the state of the views stays.
    fn set_language(&mut self, language: &str) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let app = opened.context.app();
        if !app.languages.iter().any(|l| l == language) {
            return;
        }
        // The current language, chosen in the menu, becomes the choice of the user, saved even
        // if the system changes language; nothing else changes.
        opened.wanted = Initial {
            language: language.to_owned(),
            chosen: true,
        };
        if opened.language == language {
            return;
        }
        opened.language = language.to_owned();
        self.relabel();
    }

    /// Shows the values of the quantity `quantity` in `unit`, or in that of the model: it becomes
    /// the choice of the user, saved in the session state. The data do not change.
    fn set_unit(&mut self, quantity: &str, unit: Option<&str>) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let app = opened.context.app();
        let Some(index) = app.units.find_quantity(quantity) else {
            return;
        };
        if unit.is_some_and(|unit| app.units.unit_of(index, unit).is_none()) {
            return;
        }
        let before = UnitsInForce::new(app, &opened.units).shown(index);
        opened.units.choose(quantity, unit);
        if UnitsInForce::new(app, &opened.units).shown(index) != before {
            self.relabel();
        }
    }

    /// Computes again all that depends on the current language and on the units shown, by the same
    /// functions as at the opening. The state of the views stays; a form first reads what is typed
    /// in it, as it was shown.
    fn relabel(&mut self) {
        let Some(opened) = &mut self.app else {
            return;
        };
        let app = opened.context.app();
        let language = opened.language.as_str();
        let model = opened.context.document().model();
        let text_language = TextLanguage::of(language);
        let mut lookup = LabelLookup::new(&app.labels, model, language)
            .with_units(UnitsInForce::new(app, &opened.units))
            .with_texts((&self.catalog, text_language));
        let problem_labels = problems::labels(&self.catalog, text_language, language);
        opened.layout.relabel(
            app,
            model,
            opened.context.document().store(),
            &mut lookup,
            &problem_labels,
        );
        opened.title = window_title(app, &mut lookup);
        actions::Action::relabel(&mut opened.actions, app, &opened.menu_bar, &mut lookup);
        opened.menu_labels = menu::menu_labels(app, &mut lookup);
        let texts = (&self.catalog, text_language);
        opened.unit_menus = units::unit_menus(app, &opened.units, model, &mut lookup, texts);
        chooser::ChooserTree::relabel(&mut opened.chooser_trees, app, model, &mut lookup);
        opened.creators = creator::entries(app, model, &mut lookup);
        if let Some(state) = &mut opened.creator {
            let store = opened.context.document().store();
            state.form.relabel(app, model, store, &mut lookup);
        }
        if let Some(state) = &mut opened.image_chooser {
            state.relabel(text_language);
        }
        check_constraint_messages(model, &mut lookup);
        check_source_labels(app, &mut lookup);
        // The missing labels of the new language replace those of the previous one.
        opened.missing_labels = lookup.missing().to_vec();
        self.text_language = text_language;
        self.refresh_texts();
        self.refresh_title();
        // The texts of the problems in the new language, and their bounds in the new units.
        self.refresh_problems();
    }
}
