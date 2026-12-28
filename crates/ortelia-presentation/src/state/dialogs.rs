//! The dialog shown over the window: its title, its lines and its buttons.

use ortelia_config::SourceOp;

use super::AppState;
use super::refresh::MAX_VALIDATION_LINES;
use crate::form::{FormIntent, Resolution};
use crate::layout_editor::ArrangeIntent;
use crate::sources::Pending;
use crate::texts::Message;
use crate::{Intent, LinkFate, actions};

/// The number of lines a dialog shows at most; then, the number of the others.
const MAX_DIALOG_LINES: usize = 20;

/// A modal dialog: a title, lines, and its buttons. It borrows its texts from the state, like
/// [`TableRef`](crate::table::TableRef): nothing is copied at each frame.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogViewModel<'a> {
    pub title: &'a str,
    /// Twenty at most; a hundred for the validation problems.
    pub lines: &'a [String],
    /// The number of the other lines, as a text: `… et 5 autres`.
    pub more: Option<String>,
    /// After the lines, in a dialog that writes: the configuration would prevent the opening.
    pub warning: Option<&'a str>,
    /// From left to right; one at least.
    pub buttons: Vec<DialogButton<'a>>,
}

/// A button of a dialog: its text, and the intent of a click.
#[derive(Debug, Clone, PartialEq)]
pub struct DialogButton<'a> {
    pub text: &'a str,
    pub intent: Intent,
}

impl<'a> DialogButton<'a> {
    fn new(text: &'a str, intent: Intent) -> DialogButton<'a> {
        DialogButton { text, intent }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialogKind {
    OpenFailed,
    SourcesFailed,
    Warnings,
    /// The writing of a source failed: the errors of the last Save.
    SaveFailed,
    /// The window was asked to close with unsaved changes.
    UnsavedChanges,
    /// The configuration edited is about to be written, and would prevent the application from
    /// opening. Only if no other dialog asks: the others that write say it too.
    InvalidConfiguration,
    /// An action asks to delete objects: the deletion waits for the answer.
    ConfirmDelete,
    /// The deletion of a view of the window, in design mode, waits for the answer.
    RemoveView,
    /// The list of the validation problems of the document.
    Validation,
    /// An operation that replaces the branch of a modified source asks first whether to save it.
    SaveSourceFirst {
        source: usize,
        op: SourceOp,
    },
    /// A file that Ouvrir or Recharger could not read.
    SourceOpenFailed,
    /// The draft of a content was given up: its content changed elsewhere.
    ContentChanged,
    /// Why the preview does not follow the models, in design mode.
    Preview,
    /// The model is about to be written, and the files of the data would not follow it: in the
    /// window of design.
    SaveDataWithModel,
    /// The data are about to be written, and follow a model not saved.
    SaveModelWithData,
    /// The same, but the models must be corrected first.
    ModelToFix,
    /// The same, but a form has changes to apply or to give up first.
    FormFirst,
}

impl AppState {
    /// `true` while a dialog is shown over the window: one opened by the application, or that of
    /// a form that waits. The intents of the window (Save, the warnings) do nothing then.
    pub(crate) fn dialog_shown(&self) -> bool {
        self.dialog.is_some()
            || self.waiting_form().is_some()
            || self.waiting.is_some()
            || self.own_dialog_open()
    }

    /// `true` while a dialog with its own state is open, that of a choice, of images, of a
    /// creation, of the synchronization of the labels or of a model to create, or while a field
    /// waits for its file: the rest of the window receives nothing.
    pub(super) fn own_dialog_open(&self) -> bool {
        let field_waits = matches!(self.waiting, Some((_, Pending::FieldFile { .. })));
        field_waits
            || (self.app.as_ref()).is_some_and(|app| {
                app.chooser.is_some()
                    || app.image_chooser.is_some()
                    || app.creator.is_some()
                    || app.label_sync.is_some()
                    || app.model_import.is_some()
            })
    }

    /// The dialog shown over the window, if any: a dialog opened by the application first, then
    /// that of a form that waits.
    pub fn dialog(&self) -> Option<DialogViewModel<'_>> {
        let texts = &self.texts;
        let Some(kind) = &self.dialog else {
            let view = self.waiting_form()?;
            let resolve = |resolution| Intent::form(view, FormIntent::Resolve(resolution));
            return Some(DialogViewModel {
                title: &texts.title_unapplied_changes,
                // A slice of one line, without copy.
                lines: std::slice::from_ref(&texts.text_unapplied_changes),
                more: None,
                warning: None,
                buttons: vec![
                    DialogButton::new(&texts.button_apply, resolve(Resolution::Apply)),
                    DialogButton::new(&texts.button_discard, resolve(Resolution::Discard)),
                ],
            });
        };
        let (title, lines, buttons): (_, &[String], _) = match kind {
            DialogKind::OpenFailed => (&texts.title_open_failed, &self.open_lines, {
                let repair = (self.can_repair())
                    .then(|| DialogButton::new(&texts.button_repair, Intent::Repair));
                let quit = DialogButton::new(&texts.button_quit, Intent::Quit);
                repair.into_iter().chain([quit]).collect()
            }),
            DialogKind::SourcesFailed => (
                &texts.title_sources_failed,
                &self.source_errors,
                vec![DialogButton::new(
                    &texts.button_continue,
                    Intent::CloseDialog,
                )],
            ),
            DialogKind::Warnings => (
                &texts.title_warnings,
                &self.warnings,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::Validation => (
                &texts.title_validation,
                &self.validation_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::ContentChanged => (
                &texts.title_content_changed,
                std::slice::from_ref(&texts.text_content_changed),
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::Preview => (
                &texts.preview_stale,
                &self.stale_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::SaveDataWithModel => (
                &texts.title_save_model,
                std::slice::from_ref(&texts.text_save_model),
                vec![
                    DialogButton::new(&texts.button_save_both, Intent::SaveModelAndData),
                    DialogButton::new(&texts.button_save_model_only, Intent::SaveModelOnly),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::SaveModelWithData => (
                &texts.title_save_data,
                std::slice::from_ref(&texts.text_save_data),
                vec![
                    DialogButton::new(&texts.button_save_both, Intent::SaveModelAndData),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::ModelToFix => (
                &texts.title_save_data,
                std::slice::from_ref(&texts.text_model_to_fix),
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::FormFirst => (
                &texts.title_save_data,
                std::slice::from_ref(&texts.text_form_first),
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::SaveFailed => (
                &texts.title_save_failed,
                &self.save_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::UnsavedChanges => (
                &texts.title_unsaved_changes,
                std::slice::from_ref(&texts.text_unsaved_changes),
                vec![
                    DialogButton::new(&texts.button_save, Intent::SaveAndClose),
                    DialogButton::new(&texts.button_dont_save, Intent::Quit),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::InvalidConfiguration => (
                &texts.title_invalid_configuration,
                std::slice::from_ref(&texts.text_invalid_configuration),
                vec![
                    DialogButton::new(&texts.button_save_anyway, Intent::SaveAnyway),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::SaveSourceFirst { .. } => (
                &texts.title_save_source_first,
                &self.dialog_lines,
                vec![
                    DialogButton::new(&texts.button_save, Intent::SaveSourceFirst),
                    DialogButton::new(&texts.button_dont_save, Intent::DiscardSourceChanges),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ],
            ),
            DialogKind::SourceOpenFailed => (
                &texts.title_source_open_failed,
                &self.dialog_lines,
                vec![DialogButton::new(&texts.button_close, Intent::CloseDialog)],
            ),
            DialogKind::RemoveView => (&texts.title_delete, &self.dialog_lines, {
                let view = self.pending_removal.clone().unwrap_or_default();
                let remove = Intent::Arrange(ArrangeIntent::RemoveView { view });
                vec![
                    DialogButton::new(&texts.button_delete, remove),
                    DialogButton::new(&texts.button_cancel, Intent::CloseDialog),
                ]
            }),
            DialogKind::ConfirmDelete => (&texts.title_delete, &self.deletion_lines, {
                let clearable = self
                    .pending_deletion
                    .as_ref()
                    .is_some_and(actions::PendingDeletion::clearable);
                let mut buttons = if clearable {
                    vec![
                        DialogButton::new(
                            &texts.button_delete_clear,
                            Intent::ConfirmDelete(LinkFate::Clear),
                        ),
                        DialogButton::new(
                            &texts.button_delete_keep,
                            Intent::ConfirmDelete(LinkFate::Keep),
                        ),
                    ]
                } else {
                    // No reference that can be emptied (none, or only read-only ones):
                    // the single answer that deletes keeps them unresolved.
                    vec![DialogButton::new(
                        &texts.button_delete,
                        Intent::ConfirmDelete(LinkFate::Keep),
                    )]
                };
                buttons.push(DialogButton::new(&texts.button_cancel, Intent::CloseDialog));
                buttons
            }),
        };
        // The lines of the validation problems are rendered for the first ones only.
        let (max, total) = match kind {
            DialogKind::Validation => (
                MAX_VALIDATION_LINES,
                self.app
                    .as_ref()
                    .map_or(0, |app| app.validation.problems().len()),
            ),
            _ => (MAX_DIALOG_LINES, lines.len()),
        };
        // The dialogs that write also say that the configuration would prevent the opening.
        let refused = match kind {
            DialogKind::UnsavedChanges
            | DialogKind::SaveSourceFirst { .. }
            | DialogKind::SaveDataWithModel => self.configuration_refused(),
            DialogKind::SaveModelWithData => {
                self.design().is_some_and(AppState::configuration_refused)
            }
            _ => false,
        };
        let others = total.saturating_sub(max);
        Some(DialogViewModel {
            title,
            lines: &lines[..lines.len().min(max)],
            more: (others > 0).then(|| {
                self.catalog
                    .text(self.text_language, &Message::MoreLines { count: others })
            }),
            warning: refused.then_some(texts.text_invalid_configuration.as_str()),
            buttons,
        })
    }
}
