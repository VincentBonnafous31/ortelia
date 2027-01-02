//! The texts of Ortelia itself: those the interface shows on its own, outside the labels of
//! `app.json` (titles and buttons of the dialogs, filter, status bar, menu, frames of the
//! warnings and errors).
//!
//! They are Fluent messages, in two catalogs included in the program at compile time, one per
//! language, each made of files by origin (`locales/fr/ui.ftl`, `config.ftl`…): the equivalent
//! in Java of a `ResourceBundle` per language with `MessageFormat` patterns, and `ChoiceFormat`
//! for the plurals. On the Rust side, [`Message`] gives each message of Ortelia its identifier
//! and typed parameters; the messages of the lower layers come with theirs
//! ([`ortelia_model::message::UserMessage`]).
//!
//! The log never goes through the catalogs: it stays in English.

mod model_import;
mod view;

use std::borrow::Cow;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use ortelia_model::message::{MessageArg, UserMessage};
use unic_langid::LanguageIdentifier;

use crate::language::is_french;
pub use model_import::ImportText;
pub use view::ViewText;

/// One file of a catalog: its path, for the messages of the tests and of the panics, and its
/// text, included in the program at compile time.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CatalogFile {
    pub(crate) path: &'static str,
    pub(crate) text: &'static str,
}

// `include_str!` takes a literal path only: one line per file. The files are split by the
// origin of their messages: Ortelia itself (`ui`), then the lower layers.
const FRENCH: [CatalogFile; 5] = [
    CatalogFile {
        path: "locales/fr/ui.ftl",
        text: include_str!("../locales/fr/ui.ftl"),
    },
    CatalogFile {
        path: "locales/fr/config.ftl",
        text: include_str!("../locales/fr/config.ftl"),
    },
    CatalogFile {
        path: "locales/fr/model.ftl",
        text: include_str!("../locales/fr/model.ftl"),
    },
    CatalogFile {
        path: "locales/fr/data.ftl",
        text: include_str!("../locales/fr/data.ftl"),
    },
    CatalogFile {
        path: "locales/fr/system.ftl",
        text: include_str!("../locales/fr/system.ftl"),
    },
];
const ENGLISH: [CatalogFile; 5] = [
    CatalogFile {
        path: "locales/en/ui.ftl",
        text: include_str!("../locales/en/ui.ftl"),
    },
    CatalogFile {
        path: "locales/en/config.ftl",
        text: include_str!("../locales/en/config.ftl"),
    },
    CatalogFile {
        path: "locales/en/model.ftl",
        text: include_str!("../locales/en/model.ftl"),
    },
    CatalogFile {
        path: "locales/en/data.ftl",
        text: include_str!("../locales/en/data.ftl"),
    },
    CatalogFile {
        path: "locales/en/system.ftl",
        text: include_str!("../locales/en/system.ftl"),
    },
];

/// The language of the texts of Ortelia: French for a French current language (`fr`,
/// `fr-CA`…), English for any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextLanguage {
    French,
    English,
}

impl TextLanguage {
    /// The language of the texts for the language `lang` of an application.
    pub fn of(lang: &str) -> TextLanguage {
        if is_french(lang) {
            TextLanguage::French
        } else {
            TextLanguage::English
        }
    }
}

/// A text of Ortelia itself, with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message<'a> {
    OpenFailed,
    SourcesFailed,
    Warnings,
    Quit,
    Continue,
    Close,
    /// The end of a list too long for a dialog: `… et 5 autres`.
    MoreLines {
        count: usize,
    },
    FilterHint,
    ClearFilter,
    ClearFilters,
    PreparedFilter,
    AllRows,
    FilterColumn,
    SearchValues,
    AllValues,
    MixedUnits,
    BoundFrom,
    BoundTo,
    /// Of the menu of the columns of a table.
    ResetColumns,
    /// The name of a chart: the label of its value, its period, and the number of its values there.
    ChartName {
        value: &'a str,
        period: &'a str,
        count: usize,
    },
    /// The status bar: `⚠ 3 avertissements de configuration`.
    WarningCount {
        count: usize,
    },
    /// The numbers of validation problems of each severity, in the status bar and in the banner
    /// of a form: `✖ 2 erreurs`, `⚠ 1 avertissement`, `ℹ 1 information`.
    ValidationErrors {
        count: usize,
    },
    ValidationWarnings {
        count: usize,
    },
    ValidationInfos {
        count: usize,
    },
    /// The title of the dialog of the validation problems.
    ValidationTitle,
    /// A line of that dialog: the mark of the severity (`error`, `warning` or `info`), the
    /// label of the object, of the property, and the message.
    ValidationLine {
        severity: &'a str,
        object: &'a str,
        feature: &'a str,
        message: &'a str,
    },
    /// A line of that dialog for a problem on the object as a whole.
    ValidationLineObject {
        severity: &'a str,
        object: &'a str,
        message: &'a str,
    },
    /// A line of the banner of a form: the label of the property, and the message.
    ValidationBannerLine {
        feature: &'a str,
        message: &'a str,
    },
    MenuFile,
    MenuView,
    MenuLanguage,
    /// The menu of a quantity: its label, for those of Ortelia, else its name.
    QuantityName {
        name: &'a str,
    },
    /// The entry of that menu that shows each value in the unit of the model.
    UnitOfModel,
    /// The entry of the list of the units of a field that follows the menu, and the name of this
    /// list.
    UnitDefault,
    UnitList,
    /// The entry of the menu and the button that save the data.
    Save,
    DontSave,
    /// The default labels of the actions on a source (`SaveSource` is [`Message::Save`]).
    NewSourceAction,
    OpenSourceAction,
    ReloadSourceAction,
    /// The entry of the menu « Affichage » that enters the design mode or leaves it.
    ToggleDesignAction,
    /// The title of the window of design: that of the application, then ` — Design`.
    DesignTitle {
        title: &'a str,
    },
    SaveSourceAsAction,
    /// The dialog that asks whether to save a source before an operation that replaces its
    /// branch: its title, and its text, naming the source.
    SaveSourceFirst,
    SaveSourceFirstText {
        source: &'a str,
    },
    /// The dialog of a file that Ouvrir or Recharger could not read.
    SourceOpenFailed,
    /// The preview does not follow the models: the status bar, and the title of the dialog of its
    /// reasons.
    PreviewStale,
    /// The reason when the models have errors.
    PreviewModelErrors {
        count: usize,
    },
    /// The reason when a source modified would be read again or removed.
    PreviewSourceModified {
        source: &'a str,
    },
    /// The status bar: `3 valeurs absentes de l'aperçu`.
    PreviewLost {
        count: usize,
    },
    /// The warning of an application that cannot follow the files saved.
    PreviewLeftBehind,
    /// The menu of the layout of the windows, in design mode: its levels, then their entries.
    ArrangeView {
        id: &'a str,
    },
    ArrangeSplit {
        id: &'a str,
    },
    ArrangeTabs {
        id: &'a str,
    },
    ArrangeWindow,
    ArrangeOtherWindow {
        title: &'a str,
    },
    ArrangeWindows,
    ArrangeAddWindow,
    ArrangeMoveTo,
    ArrangeMainWindow,
    ArrangeNewWindow,
    ArrangeAdd,
    ArrangeRight,
    ArrangeLeft,
    ArrangeAbove,
    ArrangeBelow,
    ArrangeConfigure,
    ArrangeSideBySide,
    ArrangeStacked,
    ArrangeInTab,
    ArrangeInTabs,
    ArrangeTabLeft,
    ArrangeTabRight,
    ArrangeReverse,
    ArrangeEqualize,
    ArrangeKeepSize,
    ArrangeBusy,
    /// The dialog that asks whether to delete a view.
    RemoveViewText {
        view: &'a str,
    },
    /// The first word of the identifier given to a content or a window added.
    NewViewPrefix,
    NewSplitPrefix,
    NewTabsPrefix,
    NewWindowPrefix,
    /// The dialog of a model about to be written whose data would not follow.
    SaveModel,
    SaveModelText,
    SaveBoth,
    SaveModelOnly,
    /// The dialogs of data about to be written that follow a model not saved.
    SaveData,
    SaveDataText,
    /// The dialog of a configuration edited that would prevent the opening.
    InvalidConfiguration,
    InvalidConfigurationText,
    SaveAnyway,
    /// The button that corrects, in the window of design, an application that does not open.
    Repair,
    ModelToFix,
    FormFirst,
    /// The name of the filter of the file chooser for the files of an extension, in capitals.
    FilesOf {
        extension: &'a str,
    },
    /// A warning: the file kept by the session state for a source no longer exists.
    SourceFileMissing {
        file: &'a str,
        source: &'a str,
    },
    /// The dialog of a failed writing.
    SaveFailed,
    /// The dialog of the unsaved changes, at the closing: its title and its text.
    UnsavedChanges,
    UnsavedChangesText,
    /// The dialog of the unapplied changes of a form: its title and its text.
    UnappliedChanges,
    UnappliedChangesText,
    /// The dialog that says the copy of a content was given up, its content having changed
    /// elsewhere: its title and its text.
    ContentChanged,
    ContentChangedText,
    /// The buttons of a form, and that of the dialog of the unapplied changes.
    Apply,
    Cancel,
    Discard,
    /// The names, for the accessibility and in a tooltip, of the list of the classes and of
    /// the buttons of a row of a content.
    ContentClass,
    ContentAdd,
    ContentRemove,
    ContentMoveUp,
    ContentMoveDown,
    /// The buttons that move the node selected of a tree into the previous one, or out of the one
    /// that holds it.
    ContentEnter,
    ContentLeave,
    /// The button that writes the default menu bar, and its tooltip.
    MenuBarDefault,
    MenuBarDefaultTip,
    /// Beside a tree without node selected.
    SelectNode,
    /// Beside a table without row selected, whose row selected is shown in its form.
    SelectRowForm,
    /// In a form view without class that shows no object.
    SelectObject,
    /// Beside a table all of whose cells show the row selected: nothing remains for its form.
    NoOtherSetting,
    /// The buttons « Choisir » and « Annuler » of the choice dialog, and the name of the button
    /// of a field that opens it.
    ChooserChoose,
    ChooserCancel,
    ChooserOpen,
    CreatorCreate,
    /// The dialog of images: its buttons, its text without image, the filter of the file it
    /// asks, and what failed.
    ImageImport,
    ImageEdit,
    ImageNone,
    /// The two tabs of that dialog, for a chooser with a library of icons.
    ImageTabFolder,
    ImageTabLibrary,
    /// The settings of the library: the theme, the colour and its field, the background.
    ImageTheme,
    ImageAllThemes,
    ImageColor,
    ImageColorInvalid,
    ImageBackground,
    ImageBackgroundNone,
    ImageBackgroundSquare,
    ImageBackgroundDisc,
    /// The text without icon, and the origin of the icons.
    ImageNoIcon,
    ImageCredits,
    SvgFiles,
    ImageImportFailed {
        file: &'a str,
        error: &'a str,
    },
    ImageOpenFailed {
        file: &'a str,
        error: &'a str,
    },
    /// An image of the library could not be written in the folder.
    ImageWriteFailed {
        file: &'a str,
        error: &'a str,
    },
    /// The action `SyncLabels`, and its dialog: title, buttons, groups.
    SyncLabelsAction,
    SyncLabels,
    SyncApply,
    SyncLabelsUpToDate,
    SyncLabelsMissing {
        count: usize,
    },
    SyncLabelsStray {
        count: usize,
    },
    SyncLabelsUnused {
        count: usize,
    },
    /// The action `SyncPresentations`, and what its dialog has of its own.
    SyncPresentationsAction,
    SyncPresentations,
    SyncPresentationsUpToDate,
    SyncPresentationsMissing {
        count: usize,
    },
    SyncPresentationsStray {
        count: usize,
    },
    SyncPresentationsAmbiguous {
        count: usize,
    },
    /// The action `ImportModel`; for its dialog, see [`ImportText`].
    ImportModelAction,
    /// An action that exports a table: `format` is `CSV`, `JSON` or `XML`.
    ExportAction {
        format: &'a str,
    },
    /// The names, for the accessibility, of the buttons of the calendar.
    Calendar,
    PreviousMonth,
    NextMonth,
    CalendarMonth,
    CalendarYear,
    /// A colour of the palette, by its identifier.
    ColorName {
        id: &'a str,
    },
    /// A tint of the colour `name`.
    ColorLight {
        name: &'a str,
    },
    ColorDark {
        name: &'a str,
    },
    /// The names, for the accessibility and in tooltips, of the parts of a colour field: its
    /// swatch, then its square and its bar.
    ColorOpen,
    ColorShade,
    ColorHue,
    /// The buttons under the palette.
    ColorOther,
    ColorNone,
    /// The name, for the accessibility, of the empty entry of a list; a chart without measurement, or
    /// a gap of a chart.
    NoValue,
    /// The entries of a list of a boolean value (`true`, `false`): the value of a typed comparison
    /// in the editor of models.
    ValueTrue,
    ValueFalse,
    /// The last entry of the list of the operators of a comparison, which changes it into a
    /// value among.
    OperatorAmong,
    /// The names, for the accessibility, of the triangle of a node of a tree: folded, then
    /// unfolded.
    TreeExpand,
    TreeCollapse,
    /// The name of the button of a tree that follows the selection, and its tooltip.
    FollowSelection,
    /// The names of the buttons of a tree that unfold and fold everything, and their tooltips.
    ExpandAll,
    CollapseAll,
    /// The headers of the columns of a table of the document of the problems, in their order
    /// (`ProblemsText` heads the message: a variant ending with `Message` would repeat the enum).
    ProblemsSeverity,
    ProblemsText,
    ProblemsObject,
    ProblemsFeature,
    ProblemsLocation,
    /// The texts of the severities in such a table, each with its mark.
    ProblemsError,
    ProblemsWarning,
    ProblemsInfo,
    /// The value of the list of a reference that is not resolved: the identifier it keeps,
    /// marked as not found.
    UnresolvedLink {
        identifier: &'a str,
    },
    MissingLabel {
        key: &'a str,
        lang: &'a str,
    },
    /// A line about a source: its identifier, then the detail written by the lower layers.
    SourceLine {
        source: &'a str,
        detail: &'a str,
    },
    /// The errors of a source that are not listed.
    MoreErrors {
        source: &'a str,
        count: usize,
    },
    /// The title of the dialog that confirms a deletion, and its button.
    DeleteTitle,
    DeleteButton,
    /// The text of the dialog, for one object named by its label, without or with content.
    DeleteOne {
        label: &'a str,
    },
    DeleteOneWithContent {
        label: &'a str,
    },
    /// The text of the dialog, for `count` objects, without or with content.
    DeleteMany {
        count: usize,
    },
    DeleteManyWithContent {
        count: usize,
    },
    /// The line that announces the references to the deleted objects, then the line of one of
    /// them: the label of the object that holds it and the label of the reference, as in a form;
    /// marked when the object is in a read-only source.
    DeleteReferrers,
    /// The labels of elements deleted with them.
    DeleteLabels {
        count: usize,
    },
    /// The default presentations of classes deleted with them.
    DeletePresentations {
        count: usize,
    },
    DeleteReferrer {
        label: &'a str,
        feature: &'a str,
    },
    DeleteReferrerReadOnly {
        label: &'a str,
        feature: &'a str,
    },
    /// The buttons of the dialog when references designate the deleted objects.
    DeleteClearButton,
    DeleteKeepButton,
    /// The names of the modifiers and of the named keys of a shortcut.
    KeyCtrl,
    KeyShift,
    KeyAlt,
    KeyDelete,
    KeyInsert,
    /// The configuration of a view in its place.
    View(ViewText<'a>),
    /// A text of the dialog that creates a model from a file.
    Import(ImportText<'a>),
}

impl Message<'_> {
    /// The identifier of the message in the catalogs: the only place where they are written.
    fn id(&self) -> &'static str {
        // Exhaustive: a new variant does not compile until it has its identifier.
        match self {
            Message::OpenFailed => "dialog-open-failed",
            Message::SourcesFailed => "dialog-sources-failed",
            Message::Warnings => "dialog-warnings",
            Message::Quit => "button-quit",
            Message::Continue => "button-continue",
            Message::Close => "button-close",
            Message::MoreLines { .. } => "dialog-more",
            Message::FilterHint => "filter-hint",
            Message::ClearFilter => "filter-clear",
            Message::ClearFilters => "filter-clear-all",
            Message::PreparedFilter => "filter-prepared",
            Message::AllRows => "filter-all-rows",
            Message::FilterColumn => "filter-column",
            Message::SearchValues => "filter-search",
            Message::AllValues => "filter-all",
            Message::MixedUnits => "filter-mixed-units",
            Message::BoundFrom => "filter-from",
            Message::BoundTo => "filter-to",
            Message::ResetColumns => "columns-reset",
            Message::ChartName { .. } => "chart-name",
            Message::WarningCount { .. } => "status-warnings",
            Message::ValidationErrors { .. } => "validation-count-errors",
            Message::ValidationWarnings { .. } => "validation-count-warnings",
            Message::ValidationInfos { .. } => "validation-count-infos",
            Message::ValidationTitle => "dialog-validation",
            Message::ValidationLine { .. } => "validation-line",
            Message::ValidationLineObject { .. } => "validation-line-object",
            Message::ValidationBannerLine { .. } => "validation-banner-line",
            Message::MenuFile => "menu-file",
            Message::MenuView => "menu-view",
            Message::Save => "button-save",
            Message::DontSave => "button-dont-save",
            Message::NewSourceAction => "action-new-source",
            Message::OpenSourceAction => "action-open-source",
            Message::ReloadSourceAction => "action-reload-source",
            Message::ToggleDesignAction => "action-toggle-design",
            Message::DesignTitle { .. } => "design-title",
            Message::SaveSourceAsAction => "action-save-source-as",
            Message::SaveSourceFirst => "dialog-save-source-first",
            Message::SaveSourceFirstText { .. } => "dialog-save-source-first-text",
            Message::SourceOpenFailed => "dialog-source-open-failed",
            Message::PreviewModelErrors { .. } => "preview-model-errors",
            Message::PreviewSourceModified { .. } => "preview-source-modified",
            Message::PreviewLost { .. } => "preview-lost",
            Message::PreviewStale => "preview-stale",
            Message::PreviewLeftBehind => "warning-preview-left-behind",
            Message::ArrangeView { .. } => "arrange-view",
            Message::ArrangeSplit { .. } => "arrange-split",
            Message::ArrangeTabs { .. } => "arrange-tabs",
            Message::ArrangeInTab => "arrange-in-tab",
            Message::ArrangeInTabs => "arrange-in-tabs",
            Message::ArrangeTabLeft => "arrange-tab-left",
            Message::ArrangeTabRight => "arrange-tab-right",
            Message::NewTabsPrefix => "new-tabs-prefix",
            Message::NewWindowPrefix => "new-window-prefix",
            Message::RemoveViewText { .. } => "remove-view",
            Message::ArrangeWindow => "arrange-window",
            Message::ArrangeOtherWindow { .. } => "arrange-other-window",
            Message::ArrangeWindows => "arrange-windows",
            Message::ArrangeAddWindow => "arrange-add-window",
            Message::ArrangeMoveTo => "arrange-move-to",
            Message::ArrangeMainWindow => "arrange-main-window",
            Message::ArrangeNewWindow => "arrange-new-window",
            Message::ArrangeAdd => "arrange-add",
            Message::ArrangeRight => "arrange-right",
            Message::ArrangeLeft => "arrange-left",
            Message::ArrangeAbove => "arrange-above",
            Message::ArrangeBelow => "arrange-below",
            Message::ArrangeConfigure => "arrange-configure",
            Message::ArrangeSideBySide => "arrange-side-by-side",
            Message::ArrangeStacked => "arrange-stacked",
            Message::ArrangeReverse => "arrange-reverse",
            Message::ArrangeEqualize => "arrange-equalize",
            Message::ArrangeKeepSize => "arrange-keep-size",
            Message::ArrangeBusy => "arrange-busy",
            Message::NewViewPrefix => "new-view-prefix",
            Message::NewSplitPrefix => "new-split-prefix",
            Message::SaveModel => "dialog-save-model",
            Message::SaveModelText => "dialog-save-model-text",
            Message::SaveBoth => "button-save-model-and-data",
            Message::SaveModelOnly => "button-save-model-only",
            Message::SaveData => "dialog-save-data",
            Message::SaveDataText => "dialog-save-data-text",
            Message::InvalidConfiguration => "dialog-invalid-configuration",
            Message::InvalidConfigurationText => "dialog-invalid-configuration-text",
            Message::SaveAnyway => "button-save-anyway",
            Message::Repair => "button-repair",
            Message::ModelToFix => "dialog-save-data-model-to-fix",
            Message::FormFirst => "dialog-save-data-form-first",
            Message::FilesOf { .. } => "filter-files",
            Message::SourceFileMissing { .. } => "warning-source-file-missing",
            Message::SaveFailed => "dialog-save-failed",
            Message::UnsavedChanges => "dialog-unsaved-changes",
            Message::UnsavedChangesText => "dialog-unsaved-changes-text",
            Message::MenuLanguage => "menu-language",
            Message::QuantityName { .. } => "quantity-name",
            Message::UnitOfModel => "menu-unit-of-model",
            Message::UnitDefault => "unit-default",
            Message::UnitList => "unit-list",
            Message::UnappliedChanges => "dialog-unapplied-changes",
            Message::UnappliedChangesText => "dialog-unapplied-changes-text",
            Message::ContentChanged => "dialog-content-changed",
            Message::ContentChangedText => "dialog-content-changed-text",
            Message::Apply => "button-apply",
            Message::Cancel => "button-cancel",
            Message::Discard => "button-discard",
            Message::ContentClass => "content-class",
            Message::ContentAdd => "content-add",
            Message::ContentRemove => "content-remove",
            Message::ContentMoveUp => "content-move-up",
            Message::ContentMoveDown => "content-move-down",
            Message::ContentEnter => "content-enter",
            Message::ContentLeave => "content-leave",
            Message::MenuBarDefault => "menu-bar-default",
            Message::MenuBarDefaultTip => "menu-bar-default-tip",
            Message::SelectNode => "content-select-node",
            Message::SelectRowForm => "content-select-row-form",
            Message::SelectObject => "form-select-object",
            Message::NoOtherSetting => "content-no-other-setting",
            Message::ChooserChoose => "chooser-choose",
            Message::ChooserCancel => "chooser-cancel",
            Message::ChooserOpen => "chooser-open",
            Message::CreatorCreate => "creator-create",
            Message::ImageImport => "image-import",
            Message::ImageEdit => "image-edit",
            Message::ImageNone => "image-none",
            Message::ImageTabFolder => "image-tab-folder",
            Message::ImageTabLibrary => "image-tab-library",
            Message::ImageTheme => "image-theme",
            Message::ImageAllThemes => "image-all-themes",
            Message::ImageColor => "image-color",
            Message::ImageColorInvalid => "image-color-invalid",
            Message::ImageBackground => "image-background",
            Message::ImageBackgroundNone => "image-background-none",
            Message::ImageBackgroundSquare => "image-background-square",
            Message::ImageBackgroundDisc => "image-background-disc",
            Message::ImageNoIcon => "image-no-icon",
            Message::ImageCredits => "image-credits",
            Message::SvgFiles => "filter-svg-files",
            Message::ImageImportFailed { .. } => "image-import-failed",
            Message::ImageOpenFailed { .. } => "image-open-failed",
            Message::ImageWriteFailed { .. } => "image-write-failed",
            Message::SyncLabelsAction => "action-sync-labels",
            Message::SyncLabels => "dialog-sync-labels",
            Message::SyncApply => "sync-labels-apply",
            Message::SyncLabelsUpToDate => "sync-labels-up-to-date",
            Message::SyncLabelsMissing { .. } => "sync-labels-missing",
            Message::SyncLabelsStray { .. } => "sync-labels-stray",
            Message::SyncLabelsUnused { .. } => "sync-labels-unused",
            Message::SyncPresentationsAction => "action-sync-presentations",
            Message::SyncPresentations => "dialog-sync-presentations",
            Message::SyncPresentationsUpToDate => "sync-presentations-up-to-date",
            Message::SyncPresentationsMissing { .. } => "sync-presentations-missing",
            Message::SyncPresentationsStray { .. } => "sync-presentations-stray",
            Message::SyncPresentationsAmbiguous { .. } => "sync-presentations-ambiguous",
            Message::ImportModelAction => "action-import-model",
            Message::ExportAction { .. } => "action-export",
            Message::Calendar => "calendar-open",
            Message::PreviousMonth => "calendar-previous-month",
            Message::NextMonth => "calendar-next-month",
            Message::CalendarMonth => "calendar-month",
            Message::CalendarYear => "calendar-year",
            Message::ColorName { .. } => "color-name",
            Message::ColorLight { .. } => "color-light",
            Message::ColorDark { .. } => "color-dark",
            Message::ColorOpen => "color-open",
            Message::ColorShade => "color-shade",
            Message::ColorHue => "color-hue",
            Message::ColorOther => "color-other",
            Message::ColorNone => "color-none",
            Message::NoValue => "choice-none",
            Message::ValueTrue => "value-true",
            Message::ValueFalse => "value-false",
            Message::OperatorAmong => "operator-among",
            Message::UnresolvedLink { .. } => "form-unresolved-link",
            Message::TreeExpand => "tree-expand",
            Message::TreeCollapse => "tree-collapse",
            Message::FollowSelection => "tree-follow-selection",
            Message::ExpandAll => "tree-expand-all",
            Message::CollapseAll => "tree-collapse-all",
            Message::ProblemsSeverity => "problems-severity",
            Message::ProblemsText => "problems-message",
            Message::ProblemsObject => "problems-object",
            Message::ProblemsFeature => "problems-feature",
            Message::ProblemsLocation => "problems-location",
            Message::ProblemsError => "problems-error",
            Message::ProblemsWarning => "problems-warning",
            Message::ProblemsInfo => "problems-info",
            Message::MissingLabel { .. } => "missing-label",
            Message::SourceLine { .. } => "source-line",
            Message::MoreErrors { .. } => "source-more-errors",
            Message::DeleteTitle => "dialog-delete",
            Message::DeleteButton => "button-delete",
            Message::DeleteOne { .. } => "delete-one",
            Message::DeleteOneWithContent { .. } => "delete-one-with-content",
            Message::DeleteMany { .. } => "delete-many",
            Message::DeleteManyWithContent { .. } => "delete-many-with-content",
            Message::DeleteReferrers => "delete-referrers",
            Message::DeleteLabels { .. } => "delete-labels",
            Message::DeletePresentations { .. } => "delete-presentations",
            Message::DeleteReferrer { .. } => "delete-referrer",
            Message::DeleteReferrerReadOnly { .. } => "delete-referrer-read-only",
            Message::DeleteClearButton => "button-delete-clear",
            Message::DeleteKeepButton => "button-delete-keep",
            Message::KeyCtrl => "key-ctrl",
            Message::KeyShift => "key-shift",
            Message::KeyAlt => "key-alt",
            Message::KeyDelete => "key-delete",
            Message::KeyInsert => "key-insert",
            Message::View(text) => text.id(),
            Message::Import(text) => text.id(),
        }
    }

    /// The parameters of the message, by name.
    fn args(&self) -> FluentArgs<'_> {
        let mut args = FluentArgs::new();
        match *self {
            Message::View(ref text) => text.add_args(&mut args),
            Message::Import(ref text) => text.add_args(&mut args),
            Message::MoreLines { count }
            | Message::WarningCount { count }
            | Message::PreviewModelErrors { count }
            | Message::PreviewLost { count }
            | Message::ValidationErrors { count }
            | Message::ValidationWarnings { count }
            | Message::ValidationInfos { count }
            | Message::SyncLabelsMissing { count }
            | Message::SyncLabelsStray { count }
            | Message::SyncLabelsUnused { count }
            | Message::SyncPresentationsMissing { count }
            | Message::SyncPresentationsStray { count }
            | Message::SyncPresentationsAmbiguous { count }
            | Message::DeleteLabels { count }
            | Message::DeletePresentations { count }
            | Message::DeleteMany { count }
            | Message::DeleteManyWithContent { count } => {
                args.set("count", count);
            }
            Message::DeleteOne { label } | Message::DeleteOneWithContent { label } => {
                args.set("label", label);
            }
            Message::DeleteReferrer { label, feature }
            | Message::DeleteReferrerReadOnly { label, feature } => {
                args.set("label", label);
                args.set("feature", feature);
            }
            Message::ValidationLine {
                severity,
                object,
                feature,
                message,
            } => {
                args.set("severity", severity);
                args.set("object", object);
                args.set("feature", feature);
                args.set("message", message);
            }
            Message::QuantityName { name } => args.set("name", name),
            Message::ValidationLineObject {
                severity,
                object,
                message,
            } => {
                args.set("severity", severity);
                args.set("object", object);
                args.set("message", message);
            }
            Message::ValidationBannerLine { feature, message } => {
                args.set("feature", feature);
                args.set("message", message);
            }
            Message::ChartName {
                value,
                period,
                count,
            } => {
                args.set("value", value);
                args.set("period", period);
                args.set("count", count);
            }
            Message::ColorName { id } => {
                args.set("id", id);
            }
            Message::ColorLight { name } | Message::ColorDark { name } => {
                args.set("name", name);
            }
            Message::UnresolvedLink { identifier } => {
                args.set("identifier", identifier);
            }
            Message::MissingLabel { key, lang } => {
                args.set("key", key);
                args.set("lang", lang);
            }
            Message::SourceLine { source, detail } => {
                args.set("source", source);
                args.set("detail", detail);
            }
            Message::MoreErrors { source, count } => {
                args.set("source", source);
                args.set("count", count);
            }
            Message::SaveSourceFirstText { source } | Message::PreviewSourceModified { source } => {
                args.set("source", source);
            }
            Message::FilesOf { extension } => args.set("extension", extension),
            Message::ExportAction { format } => args.set("format", format),
            Message::SourceFileMissing { file, source } => {
                args.set("file", file);
                args.set("source", source);
            }
            Message::ArrangeView { id }
            | Message::ArrangeSplit { id }
            | Message::ArrangeTabs { id } => {
                args.set("id", id);
            }
            Message::ArrangeOtherWindow { title } => {
                args.set("title", title);
            }
            Message::RemoveViewText { view } => {
                args.set("view", view);
            }
            Message::DesignTitle { title } => {
                args.set("title", title);
            }
            Message::ImageImportFailed { file, error }
            | Message::ImageOpenFailed { file, error }
            | Message::ImageWriteFailed { file, error } => {
                args.set("file", file);
                args.set("error", error);
            }
            Message::OpenFailed
            | Message::SourcesFailed
            | Message::Warnings
            | Message::Quit
            | Message::Continue
            | Message::Close
            | Message::FilterHint
            | Message::ClearFilter
            | Message::ClearFilters
            | Message::PreparedFilter
            | Message::AllRows
            | Message::FilterColumn
            | Message::SearchValues
            | Message::AllValues
            | Message::MixedUnits
            | Message::BoundFrom
            | Message::BoundTo
            | Message::ResetColumns
            | Message::MenuFile
            | Message::MenuView
            | Message::Save
            | Message::DontSave
            | Message::NewSourceAction
            | Message::OpenSourceAction
            | Message::ReloadSourceAction
            | Message::ToggleDesignAction
            | Message::SaveSourceAsAction
            | Message::SaveSourceFirst
            | Message::SourceOpenFailed
            | Message::PreviewStale
            | Message::PreviewLeftBehind
            | Message::ArrangeWindow
            | Message::ArrangeWindows
            | Message::ArrangeAddWindow
            | Message::ArrangeMoveTo
            | Message::ArrangeMainWindow
            | Message::ArrangeNewWindow
            | Message::ArrangeAdd
            | Message::ArrangeRight
            | Message::ArrangeLeft
            | Message::ArrangeAbove
            | Message::ArrangeBelow
            | Message::ArrangeConfigure
            | Message::ArrangeSideBySide
            | Message::ArrangeStacked
            | Message::ArrangeInTab
            | Message::ArrangeInTabs
            | Message::ArrangeTabLeft
            | Message::ArrangeTabRight
            | Message::NewTabsPrefix
            | Message::NewWindowPrefix
            | Message::ArrangeReverse
            | Message::ArrangeEqualize
            | Message::ArrangeKeepSize
            | Message::ArrangeBusy
            | Message::NewViewPrefix
            | Message::NewSplitPrefix
            | Message::SaveModel
            | Message::SaveModelText
            | Message::SaveBoth
            | Message::SaveModelOnly
            | Message::SaveData
            | Message::SaveDataText
            | Message::InvalidConfiguration
            | Message::InvalidConfigurationText
            | Message::SaveAnyway
            | Message::Repair
            | Message::ModelToFix
            | Message::FormFirst
            | Message::SaveFailed
            | Message::UnsavedChanges
            | Message::UnsavedChangesText
            | Message::MenuLanguage
            | Message::UnitOfModel
            | Message::UnitDefault
            | Message::UnitList
            | Message::UnappliedChanges
            | Message::UnappliedChangesText
            | Message::ContentChanged
            | Message::ContentChangedText
            | Message::Apply
            | Message::Cancel
            | Message::Discard
            | Message::ContentClass
            | Message::ContentAdd
            | Message::ContentRemove
            | Message::ContentMoveUp
            | Message::ContentMoveDown
            | Message::ContentEnter
            | Message::ContentLeave
            | Message::MenuBarDefault
            | Message::MenuBarDefaultTip
            | Message::SelectNode
            | Message::SelectRowForm
            | Message::SelectObject
            | Message::NoOtherSetting
            | Message::ChooserChoose
            | Message::ChooserCancel
            | Message::ChooserOpen
            | Message::CreatorCreate
            | Message::ImageImport
            | Message::ImageEdit
            | Message::ImageNone
            | Message::ImageTabFolder
            | Message::ImageTabLibrary
            | Message::ImageTheme
            | Message::ImageAllThemes
            | Message::ImageColor
            | Message::ImageColorInvalid
            | Message::ImageBackground
            | Message::ImageBackgroundNone
            | Message::ImageBackgroundSquare
            | Message::ImageBackgroundDisc
            | Message::ImageNoIcon
            | Message::ImageCredits
            | Message::SvgFiles
            | Message::SyncLabelsAction
            | Message::SyncLabels
            | Message::SyncApply
            | Message::SyncLabelsUpToDate
            | Message::SyncPresentationsAction
            | Message::SyncPresentations
            | Message::SyncPresentationsUpToDate
            | Message::ImportModelAction
            | Message::Calendar
            | Message::PreviousMonth
            | Message::NextMonth
            | Message::CalendarMonth
            | Message::CalendarYear
            | Message::ColorOpen
            | Message::ColorShade
            | Message::ColorHue
            | Message::ColorOther
            | Message::ColorNone
            | Message::NoValue
            | Message::ValueTrue
            | Message::ValueFalse
            | Message::OperatorAmong
            | Message::TreeExpand
            | Message::TreeCollapse
            | Message::FollowSelection
            | Message::ExpandAll
            | Message::CollapseAll
            | Message::ProblemsSeverity
            | Message::ProblemsText
            | Message::ProblemsObject
            | Message::ProblemsFeature
            | Message::ProblemsLocation
            | Message::ProblemsError
            | Message::ProblemsWarning
            | Message::ProblemsInfo
            | Message::ValidationTitle
            | Message::DeleteTitle
            | Message::DeleteButton
            | Message::DeleteReferrers
            | Message::DeleteClearButton
            | Message::DeleteKeepButton
            | Message::KeyCtrl
            | Message::KeyShift
            | Message::KeyAlt
            | Message::KeyDelete
            | Message::KeyInsert => {}
        }
        args
    }
}

/// The two catalogs, parsed once per [`crate::AppState`].
//
// The non-concurrent `FluentBundle` keeps memos in a `RefCell` (like a `mutable` field in C++),
// so it is not `Sync`: fine for a state that no other thread sees.
pub struct Catalog {
    french: FluentBundle<FluentResource>,
    english: FluentBundle<FluentResource>,
}

impl std::fmt::Debug for Catalog {
    // `FluentBundle` has no `Debug`: the catalogs are not worth printing.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Catalog")
    }
}

impl Catalog {
    pub fn new() -> Catalog {
        Catalog::of_files(&FRENCH, &ENGLISH)
    }

    /// The catalogs made of `french` and `english`: other files for the tests.
    fn of_files(french: &[CatalogFile], english: &[CatalogFile]) -> Catalog {
        Catalog {
            french: bundle("fr", french),
            english: bundle("en", english),
        }
    }

    /// The text of `message`, a message of the lower layers, in `language`. A message or a
    /// parameter not found is logged, by its identifier and the names of its parameters, never
    /// their values (data of the user), and the text that Fluent gives is shown anyway.
    pub fn user_text(&self, language: TextLanguage, message: &UserMessage) -> String {
        match self.render_user(language, message) {
            Ok(text) => text,
            Err((text, errors)) => {
                tracing::warn!(id = message.id, errors = ?errors, "message of a lower layer not resolved");
                text
            }
        }
    }

    /// The text of `message`, its nested messages rendered first, or, after an error, the text
    /// shown anyway and the errors (those of the nested messages too).
    fn render_user(
        &self,
        language: TextLanguage,
        message: &UserMessage,
    ) -> Result<String, (String, Vec<String>)> {
        let mut args = FluentArgs::new();
        let mut errors = Vec::new();
        for (name, arg) in &message.args {
            match arg {
                MessageArg::Text(text) => args.set(*name, text.as_str()),
                MessageArg::Count(count) => args.set(*name, *count),
                // A comma in French: `0,5`.
                MessageArg::Decimal(text) => match language {
                    TextLanguage::French => args.set(*name, text.replace('.', ",")),
                    TextLanguage::English => args.set(*name, text.as_str()),
                },
                MessageArg::List(items) => args.set(*name, joined(items)),
                MessageArg::Message(inner) => {
                    let text = self
                        .render_user(language, inner)
                        .unwrap_or_else(|(text, e)| {
                            errors.extend(e);
                            text
                        });
                    args.set(*name, text);
                }
            }
        }
        match self.format(language, message.id, &args) {
            Ok(text) if errors.is_empty() => Ok(text),
            Ok(text) => Err((text, errors)),
            Err((text, more)) => {
                errors.extend(more);
                Err((text, errors))
            }
        }
    }

    /// The text of `message` in `language`. A message missing from the catalog shows its
    /// identifier; an error of resolution (a parameter missing) is logged, and the text that
    /// Fluent gives is shown anyway.
    pub fn text(&self, language: TextLanguage, message: &Message<'_>) -> String {
        match self.render(language, message) {
            Ok(text) => text,
            Err((text, errors)) => {
                tracing::warn!(id = message.id(), errors = ?errors, "message of Ortelia not resolved");
                text
            }
        }
    }

    /// The text of `message` in `language`, or, after an error, the text shown anyway and the
    /// errors.
    fn render(
        &self,
        language: TextLanguage,
        message: &Message<'_>,
    ) -> Result<String, (String, Vec<String>)> {
        self.format(language, message.id(), &message.args())
    }

    /// The message `id` of the catalog of `language` with `args`, or, after an error, the text
    /// shown anyway (the identifier for a missing message) and the errors.
    fn format(
        &self,
        language: TextLanguage,
        id: &str,
        args: &FluentArgs<'_>,
    ) -> Result<String, (String, Vec<String>)> {
        let bundle = match language {
            TextLanguage::French => &self.french,
            TextLanguage::English => &self.english,
        };
        let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
            return Err((id.to_owned(), vec![format!("no message `{id}`")]));
        };
        let mut errors = Vec::new();
        let text = Cow::into_owned(bundle.format_pattern(pattern, Some(args), &mut errors));
        if errors.is_empty() {
            Ok(text)
        } else {
            Err((text, errors.iter().map(ToString::to_string).collect()))
        }
    }
}

/// Names joined for a message: `` `a`, `b`, `c` ``, each between backquotes like the other
/// technical names of the messages; the same in both languages.
fn joined(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|item| format!("`{item}`")).collect();
    quoted.join(", ")
}

/// The bundle of one language, made of all its files. A file that does not parse, or a message
/// in two files, is a programming error, which the tests catch.
pub(crate) fn bundle(lang: &str, files: &[CatalogFile]) -> FluentBundle<FluentResource> {
    let lang: LanguageIdentifier = lang.parse().expect("a language identifier");
    let mut bundle = FluentBundle::new(vec![lang]);
    // Without the marks U+2068 and U+2069 around each parameter: the fonts of the interface do
    // not have them.
    bundle.set_use_isolating(false);
    for file in files {
        let resource = FluentResource::try_new(file.text.to_owned())
            .unwrap_or_else(|(_, errors)| panic!("{}: {errors:?}", file.path));
        bundle
            .add_resource(resource)
            .unwrap_or_else(|errors| panic!("{}: {errors:?}", file.path));
    }
    bundle
}

#[cfg(test)]
pub(crate) mod tests;
