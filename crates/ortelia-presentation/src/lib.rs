//! Layer 3: the presentation layer. It computes *what* to display (view-models, selection
//! broker, intents, labels, formats, session state, design mode) without knowing *how* it is
//! drawn. User interfaces (`ortelia-ui-*`) only read the view-models and draw them.
//!
//! This crate must never depend on a UI library: everything here is tested without a window.
//!
//! Each frame has three steps: [`AppState::prepare`] (brings the indexes up to date), the
//! drawing, which only reads the state (`&AppState`) and gathers intents, then
//! [`AppState::dispatch`] of each intent. Reading and writing apart: the interface never holds
//! a reference to the state while changing it, which is what the borrow checker of Rust asks.

mod actions;
pub mod broker;
mod cell_style;
mod chart;
mod chooser;
mod configuration;
mod creator;
mod design;
pub mod fold;
pub mod form;
pub mod format;
pub mod grid;
mod icon_names;
mod image_chooser;
mod images;
mod intent;
mod kept_lists;
mod label_sync;
pub mod labels;
mod language;
pub mod layout;
mod layout_editor;
mod list_path;
mod menu;
mod menu_bar_copy;
mod menu_entries;
mod model_import;
mod object_icon;
mod object_label;
mod palette;
mod prefill;
mod presentation_sync;
mod preview;
mod problems;
mod renames;
mod sections;
mod selection;
pub mod session;
mod shown;
mod sort_key;
mod sources;
mod state;
mod sync;
pub mod table;
mod texts;
pub mod tree;
mod ui_texts;
mod units;
mod validation;
mod view_config;
mod view_moves;
mod windows;

// Re-exported, so that the user interfaces need not depend on `ortelia-config` nor on
// `ortelia-model`.
pub use ortelia_config::{
    Align, Color, Corner, Direction, FormSide, IconId, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH,
    RowHeight, Shortcut, ShortcutKey,
};
pub use ortelia_model::document::OwnedValue;
pub use ortelia_model::metamodel::{AttrId, ClassId, RefId};
pub use ortelia_model::store::ObjectId;
pub use ortelia_model::validation::Severity;
pub use ortelia_service::icons::LoadedIcon;
pub use ortelia_service::images::ImageError;

pub use actions::ActionShortcut;
pub use broker::{Event, EventKind};
pub use cell_style::{CellStyle, RowStyle};
pub use chart::{
    ChartIntent, ChartRef, ChartView, ColoredPoints, Interval, Plot, Reading, SelectedMarks,
    ThresholdLine, Tick,
};
pub use chooser::{ChooserButton, ChooserIntent, ChooserRef};
pub use creator::{CreatorIntent, CreatorRef};
pub use form::{
    AddButton, AddLine, Banner, CalendarDay, CalendarViewModel, CellProblems, ContentCell,
    ContentForm, ContentId, ContentLine, ContentPath, ContentTree, CreationField, CreatorButton,
    DropMark, DropPlace, FieldCell, FieldKind, FieldValue, FormCell, FormGrid, FormIntent,
    FormLayout, FormProblemSet, FormProblems, FormRef, FormTab, LinkCell, LinkEntry, LinkTarget,
    MenuBarButton, Owner, Resolution, RevealedRow, RowField, RowForm, RowIcons, RowLine, RowStyles,
    RowTexts, Slot, TableButtons, TableCell, TableColumn, TabsCell, TabsKey, TabsLayout,
    TreeAction, TreeArrow, TreeButtons, TreeDetail, TreePointer, UnitAfter, UnitChoice, UnitLabel,
};
pub use format::Cell;
pub use grid::{ColumnWidths, Grid, Placement};
pub use image_chooser::{
    ImageCell, ImageChooserIntent, ImageChooserRef, ImageColor, ImageLibraryRef, ImageTab,
    LibraryIntent, OpenRequest,
};
pub use images::FileImage;
pub use layout::{LayoutNode, SplitNode, TabStackNode, ViewNode};
pub use layout_editor::{ArrangeIntent, ArrangeTexts, ChildrenLayout, FirstViewButton, Side};
pub use menu::{MenuNode, WindowShortcut};
pub use model_import::{ImportField, ImportRow, ModelImportIntent, ModelImportRef};
pub use object_icon::{IconImage, ObjectIcon};
pub use object_label::ObjectLabel;
pub use palette::{NamedColor, Palette};
pub use sources::{FileFilter, FileMode, FileRequest};
pub use sync::{SyncGroup, SyncGroupRef, SyncIntent, SyncRef, SyncSubject};
pub use table::{
    Bound, BoundView, CELL_ICON_ROOM, CellLayout, CellView, Column, FilterContent, FilterIntent,
    FilterValues, OpenFilterRef, PreparedFilter, TableIntent, TableRef, TableView, ValueChoice,
};
pub use texts::TextLanguage;
pub use tree::{NodeView, TreeIntent, TreeRef, TreeView};
pub use view_config::{
    ActionBox, ActionKey, ActionLine, ActionPlace, Choice, Choices, DataFile, DataPath,
    FileSetting, SharedWith, ViewBand, ViewButton, ViewButtonBox, ViewConfigIntent, ViewConfigRef,
    ViewConfigTexts, ViewKind, ViewSettings,
};
pub use view_moves::{Area, ContentPlace, DropTarget};
pub use windows::{WindowGeometry, WindowRef};

pub use intent::{Intent, LinkFate};
pub(crate) use state::object_at_path;
pub use state::{
    AppState, DialogButton, DialogViewModel, MainContent, ViewRef, WindowResize, WindowViewModel,
};
pub use ui_texts::UiTexts;

#[cfg(test)]
mod test_support;

#[cfg(test)]
mod tests;
