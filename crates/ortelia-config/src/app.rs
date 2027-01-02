//! The file `app.json`, as read by serde, and the errors of `app.json`.

use ortelia_model::json_error::{JsonError, declared_format_version};
use serde::Deserialize;

use crate::error::ConfigError;
use crate::icon::IconDef;
use crate::style::StyleDef;
use crate::units::UnitsDef;
mod actions;
mod chart;
mod choosers;
pub(super) mod presentations;
pub(super) mod window;

pub(crate) use actions::Need;
pub use actions::{
    ActionDef, ActionsDef, CreateActionDef, CsvSeparator, DecimalSeparator, DeleteActionDef,
    ExportCsvActionDef, ItemDef, MenuDef, MenuEntryDef, NoKeys, OpenWindowActionDef,
    SourceActionDef, WindowActionDef,
};
pub use chart::{
    AttributeThresholdDef, ChartWidget, FixedThresholdDef, GapDef, SeriesDef, ThresholdDef,
};
pub use choosers::{
    ChooserDef, ChooserResult, CreatorDef, FileChooserDef, ImageChooserDef, OriginDef,
    SelectableDef, TreeChooserDef,
};
pub use presentations::{
    Align, ColumnDef, FeatureDef, LabelDef, MAX_COLUMN_WIDTH, MIN_COLUMN_WIDTH, PreparedFilterDef,
    PresentationDef, PresentationSetDef, PresentationsDef, RowHeight, SortDef, SortOrder, TableDef,
    TreeChildDef, TreeDef, ValueTextDef,
};
pub use window::{
    Content, DEFAULT_EXPAND_LEVELS, Direction, EmptyWidget, FormWidget, MAX_EXPAND_LEVELS,
    MAX_WINDOW_SIZE, MIN_WINDOW_SIZE, SecondaryWindowDef, SplitDef, TabStackDef, TableWidget,
    TreeWidget, ViewDef, Widget, WindowDef,
};

/// The version of the format of `app.json` that this version of Ortelia reads.
pub const APP_FORMAT_VERSION: &str = "0.73";

/// A whole `app.json`: the definition of an application.
//
// Like the model file, it refuses a misspelt key (`deny_unknown_fields`), and
// `rename_all = "camelCase"` maps `formatVersion` to `format_version`. Plain comments, not doc
// comments: those become the descriptions of the JSON Schema, shown by text editors.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AppFile {
    pub format_version: String,
    /// The identifier of the application.
    pub id: String,
    /// Its name, for the user.
    pub name: String,
    /// The languages of the application, and its texts in each of them.
    pub labels: LabelsDef,
    /// The icons of the application.
    pub icons: IconsDef,
    /// The styles of the application.
    pub styles: StylesDef,
    /// The units of the application; without it, those of Ortelia.
    #[serde(default)]
    pub units: Option<UnitsDef>,
    /// The model; without it, the application has no data.
    #[serde(default)]
    pub model: Option<ModelSection>,
    #[serde(default)]
    pub sources: Vec<SourceDef>,
    /// The channels of the events between widgets: a widget sends on one of them (`send`), and
    /// receives some (`receive`).
    #[serde(default)]
    pub channels: Vec<ChannelDef>,
    /// The actions that the menus propose, in the menu bar, the toolbar of a table or a context
    /// menu: create an object, delete the selected objects, save, quit.
    pub actions: ActionsDef,
    /// How the objects of each class are presented.
    pub presentations: PresentationsDef,
    /// Named sets of presentations, which a view or a chooser can use instead of the
    /// presentations above (the default set). A set holds only the presentations that change:
    /// a section it does not declare is taken from its parent, then from the default set.
    #[serde(default)]
    pub presentation_sets: Vec<PresentationSetDef>,
    /// The choosers: choice dialogs that show a tree of the objects, or the images of a folder. A
    /// description of property (`features`) cites one by its identifier, and its field then has a
    /// button that opens it.
    #[serde(default)]
    pub choosers: Vec<ChooserDef>,
    /// The creators: dialogs that create an object. A description of property (`features`) cites
    /// one by its identifier, and its field then has a button `+` that opens it.
    #[serde(default)]
    pub creators: Vec<CreatorDef>,
    /// The main window.
    pub window: WindowDef,
    /// The other windows of the application, which an action `OpenWindow` opens. They share the
    /// data, the channels and the shortcuts of the main window, and close with it.
    #[serde(default)]
    pub windows: Vec<SecondaryWindowDef>,
}

/// The languages and the labels of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelsDef {
    /// The languages of the application, at least one. The first one is the current language
    /// when neither the user nor the system chooses another.
    pub languages: Vec<LanguageDef>,
    /// The labels of the elements of the model, and the texts cited by their keys. Their order
    /// has no meaning.
    #[serde(default)]
    pub items: Vec<LabelItem>,
}

/// The icons of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct IconsDef {
    /// The icons, as SVG files: the presentations cite them by their identifier. Their order has
    /// no meaning.
    #[serde(default)]
    pub items: Vec<IconDef>,
}

/// The styles of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct StylesDef {
    /// The styles: the presentations cite them by their name. Their order has no meaning.
    #[serde(default)]
    pub items: Vec<StyleDef>,
}

/// The model of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ModelSection {
    /// The root model file, relative to the folder of `app.json`, or the reserved name of a
    /// model built into Ortelia (`ortelia:metamodel`). The other model files are those that it
    /// imports, from file to file.
    pub file: String,
    /// The name of the class of the root object; without it, the application has no data, only
    /// the model.
    #[serde(default)]
    pub root: Option<String>,
}

/// A source of data, chosen by `_type_` after the way it is reached: it fills a branch of the
/// data. `File` reads a file; `ModelImports` reads the models that a model imports.
//
// Like a sealed interface in Java with one implementation today; `Rest` and `Plugin` will add
// variants, each with its own keys.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum SourceDef {
    /// A file, read when the application opens and written by the actions that save.
    File(FileSourceDef),
    /// The models that the model of another source imports, from file to file, one object per
    /// file; only read.
    ModelImports(ModelImportsSourceDef),
}

impl SourceDef {
    /// The identifier of the source, whatever its kind.
    pub fn id(&self) -> &str {
        match self {
            SourceDef::File(def) => &def.id,
            SourceDef::ModelImports(def) => &def.id,
        }
    }

    /// The branch it fills.
    pub fn target(&self) -> &str {
        match self {
            SourceDef::File(def) => &def.target,
            SourceDef::ModelImports(def) => &def.target,
        }
    }

    /// The key of its label, if it declares one.
    pub fn label(&self) -> Option<&str> {
        match self {
            SourceDef::File(def) => def.label.as_deref(),
            SourceDef::ModelImports(def) => def.label.as_deref(),
        }
    }

    /// The keys of a source read from a file; `None` for another kind.
    pub fn as_file(&self) -> Option<&FileSourceDef> {
        match self {
            SourceDef::File(def) => Some(def),
            SourceDef::ModelImports(_) => None,
        }
    }
}

/// A source of the models imported by the model of another source: one object `Model` per
/// file that its imports reach, from file to file, each once. Never written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ModelImportsSourceDef {
    pub id: String,
    /// The identifier of the source of kind `File` that reads the model whose imports are
    /// followed.
    pub of: String,
    /// The key of the label that names the source; without it, the source is named by its
    /// identifier.
    #[serde(default)]
    pub label: Option<String>,
    /// The branch it fills: a containment list of models (`/r1/…/rn`).
    pub target: String,
}

/// A source read from a file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FileSourceDef {
    pub id: String,
    pub format: SourceFormat,
    /// The file opened when the application starts, relative to the folder of `app.json`.
    /// Without it, the source starts empty.
    #[serde(default)]
    pub file: Option<String>,
    /// The key of the label that names the source in the dialogs; without it, the source is
    /// named by its identifier.
    #[serde(default)]
    pub label: Option<String>,
    /// The branch it fills: `/` for the root, or `/r1/…/rn`, names of containment references.
    pub target: String,
    /// `true` if the source is only read: never written, its objects cannot be modified.
    #[serde(default)]
    pub read_only: bool,
}

/// A channel of events between widgets: a widget sends on it, and the widgets that receive it
/// get the events.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ChannelDef {
    /// The identifier of the channel, unique among the channels. The views and the splits have
    /// their own identifiers.
    pub id: String,
}

/// A language of the application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LanguageDef {
    /// Its code (`fr`, `en`, `en-GB`).
    pub code: String,
}

/// A label, chosen by `_type_`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(tag = "_type_", deny_unknown_fields)]
pub enum LabelItem {
    /// The label of an element of the model: a class, an attribute, a reference or an enum
    /// literal.
    ElementLabel(ElementLabelDef),
    /// A text cited by its key: the title of the window, the label of an action or of a menu,
    /// the title of a group, a template, the message of a constraint.
    TextLabel(TextLabelDef),
}

impl LabelItem {
    /// What the label names, for the messages: its element or its key.
    pub fn name(&self) -> &str {
        match self {
            LabelItem::ElementLabel(label) => &label.element,
            LabelItem::TextLabel(label) => &label.key,
        }
    }

    /// Its text in each language.
    pub fn texts(&self) -> &[LabelText] {
        match self {
            LabelItem::ElementLabel(label) => &label.texts,
            LabelItem::TextLabel(label) => &label.texts,
        }
    }
}

/// The label of an element of the model.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ElementLabelDef {
    /// The name of the element: a class (`Personne`), an attribute or a reference with the class
    /// that declares it (`Personne.nom`), or an enum literal (`SituationFamiliale.MARIE`).
    pub element: String,
    /// For an inherited attribute or reference: the subclass for which this label replaces that
    /// of the class that declares it.
    #[serde(default)]
    pub class: Option<String>,
    /// Its texts, at most one per language.
    #[serde(default)]
    pub texts: Vec<LabelText>,
}

/// A text cited by its key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TextLabelDef {
    /// Its key, without `.` (`annuaire-titre`).
    pub key: String,
    /// Its texts, at most one per language.
    #[serde(default)]
    pub texts: Vec<LabelText>,
}

/// The text of a label in a language.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LabelText {
    /// The language, one of `languages`.
    pub lang: String,
    pub text: String,
}

/// The format of a source.
// serde refuses any other value, and its error names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum SourceFormat {
    Json,
}

impl AppFile {
    /// Reads the text of an `app.json`, and checks its version.
    pub fn parse(text: &str) -> Result<AppFile, ConfigError> {
        // The version first: a file of another format is refused for its version, not for a
        // key that its format allowed. A file whose version cannot be read fails the reading
        // below.
        if let Some(found) = declared_format_version(text)
            && found != APP_FORMAT_VERSION
        {
            return Err(ConfigError::Version { found });
        }
        // The JSON error keeps the key or the value that serde_json names in its sentence
        // ("unknown field `sourcse`", "missing field `target`", "unknown variant `xml`").
        serde_json::from_str(text)
            .map_err(|error| ConfigError::Syntax(JsonError::from_serde(&error)))
    }
}
