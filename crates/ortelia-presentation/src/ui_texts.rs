//! The fixed texts of the interface in the language chosen, looked up once per language.

use crate::layout_editor::ArrangeTexts;
use crate::palette::Palette;
use crate::texts::{Catalog, Message, TextLanguage};
use crate::view_config::ViewConfigTexts;

/// The fixed texts of Ortelia in the current language, rendered once per language: the
/// interface reads them at each frame. The details of the errors come from the lower layers,
/// in English.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UiTexts {
    pub title_open_failed: String,
    pub title_sources_failed: String,
    pub title_warnings: String,
    pub button_quit: String,
    pub button_repair: String,
    pub button_continue: String,
    pub button_close: String,
    /// The hint of the field of the filter of a table.
    pub filter_hint: String,
    /// The tooltip of the button that clears the filter.
    pub clear_filter: String,
    /// The filter of a column: the name of its funnel, the hint of the text that searches its
    /// values, the box of all of them, its two bounds, and the entry that clears every filter.
    pub filter_column: String,
    pub search_values: String,
    pub all_values: String,
    /// What replaces the bounds of a column that shows several quantities.
    pub mixed_units: String,
    pub bound_from: String,
    pub bound_to: String,
    pub clear_filters: String,
    /// The list of the prepared filters of a table: its name, and the choice of every row.
    pub prepared_filter: String,
    pub all_rows: String,
    /// The last entry of the menu of the columns of a table.
    pub reset_columns: String,
    /// The menu « Fichier ».
    pub menu_file: String,
    /// The menu « Affichage ».
    pub menu_view: String,
    /// Its submenu « Langue ».
    pub menu_language: String,
    pub button_apply: String,
    pub button_cancel: String,
    pub button_discard: String,
    /// The names of the list of the classes and of the buttons of a row of a content.
    pub content_class: String,
    pub content_add: String,
    pub content_remove: String,
    pub content_move_up: String,
    pub content_move_down: String,
    /// The buttons that move the node selected of a tree into the previous one, or out of the one
    /// that holds it.
    pub content_enter: String,
    pub content_leave: String,
    /// The button that writes the default menu bar, and its tooltip.
    pub menu_bar_default: String,
    pub menu_bar_default_tip: String,
    /// The buttons of the choice dialog, and the name of the button of a field that opens it.
    pub chooser_choose: String,
    pub chooser_cancel: String,
    pub chooser_open: String,
    /// In a form view without class that shows no object.
    pub form_select_object: String,
    /// The button of the creation dialog that creates.
    pub creator_create: String,
    /// The buttons of the dialog of images, and its text without image.
    pub image_import: String,
    pub image_edit: String,
    pub image_none: String,
    /// Its two tabs, and the texts of that of the library.
    pub image_tab_folder: String,
    pub image_tab_library: String,
    pub image_theme: String,
    pub image_all_themes: String,
    pub image_color: String,
    pub image_color_invalid: String,
    pub image_background: String,
    pub image_background_none: String,
    pub image_background_square: String,
    pub image_background_disc: String,
    pub image_no_icon: String,
    pub image_credits: String,
    /// The dialogs of the synchronization of the labels and of the presentations.
    pub title_sync_labels: String,
    pub title_sync_presentations: String,
    pub sync_apply: String,
    pub sync_labels_up_to_date: String,
    pub sync_presentations_up_to_date: String,
    pub title_unapplied_changes: String,
    pub text_unapplied_changes: String,
    pub title_content_changed: String,
    pub text_content_changed: String,
    /// The names of the buttons of the calendar, for the accessibility.
    pub calendar: String,
    pub previous_month: String,
    pub next_month: String,
    pub calendar_month: String,
    pub calendar_year: String,
    /// The colours that a colour field offers, and the names of what surrounds them.
    pub palette: Palette,
    pub color_open: String,
    pub color_shade: String,
    pub color_hue: String,
    pub color_other: String,
    pub color_none: String,
    /// The name of the empty entry of a list, which removes the value.
    pub no_value: String,
    /// The entry of the list of the units of a field that follows the menu, and the name of this
    /// list.
    pub unit_default: String,
    pub unit_list: String,
    /// The entries of the list of a boolean value of a condition: `vrai`, `faux`.
    pub value_true: String,
    pub value_false: String,
    /// The entry « parmi » of the list of the operators of a comparison.
    pub operator_among: String,
    /// The names of the triangle of a node of a tree, for the accessibility: it unfolds a
    /// folded node, and folds an unfolded one.
    pub tree_expand: String,
    pub tree_collapse: String,
    /// The name and the tooltip of the button of a tree that follows the selection.
    pub follow_selection: String,
    /// The names and the tooltips of the buttons of a tree that unfold and fold everything.
    pub expand_all: String,
    pub collapse_all: String,
    pub button_save: String,
    pub button_dont_save: String,
    pub title_save_failed: String,
    pub title_unsaved_changes: String,
    pub text_unsaved_changes: String,
    /// The title of the dialog that confirms a deletion, and its button.
    pub title_delete: String,
    pub button_delete: String,
    pub button_delete_clear: String,
    pub button_delete_keep: String,
    /// The title of the dialog of the validation errors.
    pub title_validation: String,
    /// The title of the dialog « Enregistrer les modifications ? », before an operation that
    /// replaces the branch of a modified source.
    pub title_save_source_first: String,
    /// The title of the dialog of a file that Ouvrir or Recharger could not read.
    pub title_source_open_failed: String,
    /// The status bar, and the title of its dialog, when the preview does not follow the models.
    pub preview_stale: String,
    /// The dialog of a model written alone or with the data, in the window of design.
    pub title_save_model: String,
    pub text_save_model: String,
    pub button_save_both: String,
    pub button_save_model_only: String,
    /// The dialogs of data that follow a model not saved.
    pub title_save_data: String,
    pub text_save_data: String,
    pub title_invalid_configuration: String,
    pub text_invalid_configuration: String,
    pub button_save_anyway: String,
    pub text_model_to_fix: String,
    pub text_form_first: String,
    /// The entries of the layout of the window, in design mode.
    pub arrange: ArrangeTexts,
    pub view_config: ViewConfigTexts,
}

impl UiTexts {
    pub(crate) fn new(catalog: &Catalog, language: TextLanguage) -> UiTexts {
        let text = |message| catalog.text(language, &message);
        UiTexts {
            title_open_failed: text(Message::OpenFailed),
            title_sources_failed: text(Message::SourcesFailed),
            title_warnings: text(Message::Warnings),
            button_quit: text(Message::Quit),
            button_repair: text(Message::Repair),
            button_continue: text(Message::Continue),
            button_close: text(Message::Close),
            filter_hint: text(Message::FilterHint),
            clear_filter: text(Message::ClearFilter),
            filter_column: text(Message::FilterColumn),
            search_values: text(Message::SearchValues),
            all_values: text(Message::AllValues),
            mixed_units: text(Message::MixedUnits),
            bound_from: text(Message::BoundFrom),
            bound_to: text(Message::BoundTo),
            clear_filters: text(Message::ClearFilters),
            prepared_filter: text(Message::PreparedFilter),
            all_rows: text(Message::AllRows),
            reset_columns: text(Message::ResetColumns),
            menu_file: text(Message::MenuFile),
            menu_view: text(Message::MenuView),
            menu_language: text(Message::MenuLanguage),
            button_apply: text(Message::Apply),
            button_cancel: text(Message::Cancel),
            button_discard: text(Message::Discard),
            content_class: text(Message::ContentClass),
            content_add: text(Message::ContentAdd),
            content_remove: text(Message::ContentRemove),
            content_move_up: text(Message::ContentMoveUp),
            content_move_down: text(Message::ContentMoveDown),
            content_enter: text(Message::ContentEnter),
            content_leave: text(Message::ContentLeave),
            menu_bar_default: text(Message::MenuBarDefault),
            menu_bar_default_tip: text(Message::MenuBarDefaultTip),
            chooser_choose: text(Message::ChooserChoose),
            chooser_cancel: text(Message::ChooserCancel),
            chooser_open: text(Message::ChooserOpen),
            form_select_object: text(Message::SelectObject),
            creator_create: text(Message::CreatorCreate),
            image_import: text(Message::ImageImport),
            image_edit: text(Message::ImageEdit),
            image_none: text(Message::ImageNone),
            image_tab_folder: text(Message::ImageTabFolder),
            image_tab_library: text(Message::ImageTabLibrary),
            image_theme: text(Message::ImageTheme),
            image_all_themes: text(Message::ImageAllThemes),
            image_color: text(Message::ImageColor),
            image_color_invalid: text(Message::ImageColorInvalid),
            image_background: text(Message::ImageBackground),
            image_background_none: text(Message::ImageBackgroundNone),
            image_background_square: text(Message::ImageBackgroundSquare),
            image_background_disc: text(Message::ImageBackgroundDisc),
            image_no_icon: text(Message::ImageNoIcon),
            image_credits: text(Message::ImageCredits),
            title_sync_labels: text(Message::SyncLabels),
            title_sync_presentations: text(Message::SyncPresentations),
            sync_apply: text(Message::SyncApply),
            sync_labels_up_to_date: text(Message::SyncLabelsUpToDate),
            sync_presentations_up_to_date: text(Message::SyncPresentationsUpToDate),
            title_unapplied_changes: text(Message::UnappliedChanges),
            text_unapplied_changes: text(Message::UnappliedChangesText),
            title_content_changed: text(Message::ContentChanged),
            text_content_changed: text(Message::ContentChangedText),
            calendar: text(Message::Calendar),
            previous_month: text(Message::PreviousMonth),
            next_month: text(Message::NextMonth),
            calendar_month: text(Message::CalendarMonth),
            calendar_year: text(Message::CalendarYear),
            palette: Palette::new(catalog, language),
            color_open: text(Message::ColorOpen),
            color_shade: text(Message::ColorShade),
            color_hue: text(Message::ColorHue),
            color_other: text(Message::ColorOther),
            color_none: text(Message::ColorNone),
            no_value: text(Message::NoValue),
            unit_default: text(Message::UnitDefault),
            unit_list: text(Message::UnitList),
            value_true: text(Message::ValueTrue),
            value_false: text(Message::ValueFalse),
            operator_among: text(Message::OperatorAmong),
            tree_expand: text(Message::TreeExpand),
            tree_collapse: text(Message::TreeCollapse),
            follow_selection: text(Message::FollowSelection),
            expand_all: text(Message::ExpandAll),
            collapse_all: text(Message::CollapseAll),
            button_save: text(Message::Save),
            button_dont_save: text(Message::DontSave),
            title_save_failed: text(Message::SaveFailed),
            title_unsaved_changes: text(Message::UnsavedChanges),
            text_unsaved_changes: text(Message::UnsavedChangesText),
            title_delete: text(Message::DeleteTitle),
            button_delete: text(Message::DeleteButton),
            button_delete_clear: text(Message::DeleteClearButton),
            button_delete_keep: text(Message::DeleteKeepButton),
            title_validation: text(Message::ValidationTitle),
            title_save_source_first: text(Message::SaveSourceFirst),
            title_source_open_failed: text(Message::SourceOpenFailed),
            arrange: ArrangeTexts::new(catalog, language),
            view_config: ViewConfigTexts::new(catalog, language),
            preview_stale: text(Message::PreviewStale),
            title_save_model: text(Message::SaveModel),
            text_save_model: text(Message::SaveModelText),
            button_save_both: text(Message::SaveBoth),
            button_save_model_only: text(Message::SaveModelOnly),
            title_save_data: text(Message::SaveData),
            text_save_data: text(Message::SaveDataText),
            title_invalid_configuration: text(Message::InvalidConfiguration),
            text_invalid_configuration: text(Message::InvalidConfigurationText),
            button_save_anyway: text(Message::SaveAnyway),
            text_model_to_fix: text(Message::ModelToFix),
            text_form_first: text(Message::FormFirst),
        }
    }
}
