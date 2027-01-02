//! Layer 1: the format of `app.json`, the definition of an application.
//!
//! Depends only on `ortelia-model`. Two steps, as for a model file:
//! - [`AppFile::parse`] reads the file (format 0.73), and refuses a malformed one;
//! - [`AppFile::check`] checks it against its model (the languages, the class of the root, the
//!   branch of each source, the presentations and their forms, the splits and views of the
//!   window, the labels) before any data is read, and gives a [`CheckedApp`], resolved to model
//!   identifiers.

mod app;
mod check;
mod chooser;
mod color;
mod creator;
mod declared;
mod error;
mod features;
mod file_chooser;
mod form;
mod icon;
mod image_chooser;
mod labels;
mod location;
mod message;
mod number;
mod object_list;
mod pattern;
mod sets;
mod shortcut;
mod shown;
mod style;
mod template;
mod units;
mod view_data;

pub use app::{
    APP_FORMAT_VERSION, ActionDef, Align, AppFile, AttributeThresholdDef, ChannelDef, ChartWidget,
    ChooserDef, ChooserResult, ColumnDef, Content, CreateActionDef, CreatorDef, CsvSeparator,
    DEFAULT_EXPAND_LEVELS, DecimalSeparator, DeleteActionDef, Direction, EmptyWidget,
    ExportCsvActionDef, FeatureDef, FileChooserDef, FileSourceDef, FixedThresholdDef, FormWidget,
    GapDef, ImageChooserDef, ItemDef, LabelDef, LabelItem, LabelText, LanguageDef,
    MAX_COLUMN_WIDTH, MAX_EXPAND_LEVELS, MAX_WINDOW_SIZE, MIN_COLUMN_WIDTH, MIN_WINDOW_SIZE,
    MenuDef, MenuEntryDef, ModelImportsSourceDef, ModelSection, NoKeys, OpenWindowActionDef,
    OriginDef, PreparedFilterDef, PresentationDef, PresentationSetDef, RowHeight,
    SecondaryWindowDef, SelectableDef, SeriesDef, SortDef, SortOrder, SourceActionDef, SourceDef,
    SourceFormat, SplitDef, TabStackDef, TableDef, TableWidget, ThresholdDef, TreeChildDef,
    TreeChooserDef, TreeDef, TreeWidget, ValueTextDef, ViewDef, Widget, WindowActionDef, WindowDef,
};
pub use check::{
    CheckedAction, CheckedActionKind, CheckedApp, CheckedChannel, CheckedChartView, CheckedColumn,
    CheckedContent, CheckedGap, CheckedLabel, CheckedMenuEntry, CheckedModelImports,
    CheckedPreparedFilter, CheckedPresentation, CheckedSecondaryWindow, CheckedSeries,
    CheckedSource, CheckedSplit, CheckedTabStack, CheckedTable, CheckedTableView, CheckedThreshold,
    CheckedTitle, CheckedTreeChild, CheckedTreeView, CheckedView, CheckedWindow, ExportFormat,
    SourceOp, TableDocument, TableOptions, TargetPath, ThresholdLevel, default_weight,
};
pub use chooser::{CheckedChooser, ChooserId, ChooserSource, CitedChooser, Origin};
pub use color::Color;
pub use creator::{CheckedCreator, CreatorId};
pub use error::{ConfigError, ConfigWarning, DeclarationKind};
pub use features::{CheckedFeature, folded_value_text};
pub use file_chooser::{CheckedFileChooser, FileChooserId};
pub use form::{
    ButtonsPlace, CellDef, CheckedCell, CheckedContentField, CheckedContentWidget, CheckedElement,
    CheckedField, CheckedFill, CheckedGrid, CheckedTab, CheckedWidget, ContentColumnsDef,
    ContentFormDef, ContentRefusal, ContentTableDef, ContentTreeDef, ContentViewer,
    ContentWithFormDef, DEFAULT_TEXT_AREA_ROWS, DateFieldDef, Element, FieldDef, FieldWidget,
    FillDef, FillFault, FormDef, FormSide, GridColumnDef, GroupDef, NoOptions, Prefill,
    RowPerFault, SeparatorDef, TEXT_AREA_ROWS, TabDef, TabsDef, TextAreaDef, TextDef, ToolbarFault,
    accepts, deduced_form, default_grid, default_widget, default_widget_of,
};
pub use icon::{
    CheckedColumnIcon, CheckedDecoration, CheckedIconSection, ColumnIconDef, Corner, DecorationDef,
    IconDef, IconId, IconRuleDef, IconSectionDef,
};
pub use image_chooser::{CheckedImageChooser, ImageChooserId, ImageLibrary};
pub use labels::Labels;
pub use location::{Located, Location, Step};
pub use style::{CheckedStyle, CheckedStyleSection, StyleDef, StyleRuleDef, StyleSectionDef};
pub use template::rename_in_template;
// The conditions are defined, checked and evaluated by the model; re-exported for `app.json`.
pub use number::{DECIMALS, NumberFieldDef, NumberLook, UnitPlace};
pub use ortelia_model::condition::{
    AmongDef, CheckedCondition, CompareAttributesDef, CompareDef, CompareOp, ConditionDef,
    ConditionError, ConditionErrorKind, ConditionListDef, CycleDef, InstanceOfDef, IsSetDef,
    NotDef, Target, UniqueDef,
};
pub use pattern::{DatePattern, Field, PatternError, PatternItem};
pub use sets::{CheckedSet, SetId};
pub use shortcut::{DESIGN_SHORTCUT, SAVE_SHORTCUT, Shortcut, ShortcutKey};
pub use shown::{ColumnShown, Shown};
pub use template::{CheckedPart, CheckedPiece, CheckedTemplate};
pub use units::{
    BUILTIN_UNITS, Conversion, CoordinateUnit, Quantity, QuantityDef, ShownUnitDef, Unit,
    UnitCatalog, UnitDef, UnitId, UnitsDef, decimals_like, round_like,
};
pub use view_data::{ChartProposal, FilledBy, ProposedAction, ViewData};

/// One example of each error, warning and diagnostic of this crate that can be shown, for the
/// tests of the catalogs in ortelia-presentation (feature `test-support`).
#[cfg(feature = "test-support")]
pub fn message_samples() -> Vec<ortelia_model::message::UserMessage> {
    message::samples()
}
