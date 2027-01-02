//! The errors and the warnings in English, for the log. The user reads their messages in the
//! catalogs of the presentation (module `message`).

use std::fmt;

use ortelia_model::naming::quoted_list;

use super::{ConfigError, ConfigWarning};
use crate::app::{
    APP_FORMAT_VERSION, MAX_COLUMN_WIDTH, MAX_EXPAND_LEVELS, MAX_WINDOW_SIZE, MIN_COLUMN_WIDTH,
    MIN_WINDOW_SIZE,
};
use crate::form::{ContentRefusal, FillFault, Prefill, RowPerFault, TEXT_AREA_ROWS, ToolbarFault};
use crate::image_chooser::ImageLibrary;
use crate::number::DECIMALS;

impl fmt::Display for ConfigWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigWarning::UnknownElementLabel {
                element,
                class: None,
            } => write!(
                f,
                "labels: `{element}` names no class, attribute, reference or enum literal of the \
                 model"
            ),
            ConfigWarning::UnknownElementLabel {
                element,
                class: Some(class),
            } => write!(
                f,
                "labels: `{element}` names no attribute or reference of a class `{class}` of the \
                 model"
            ),
            ConfigWarning::AmbiguousElementLabel { name, candidates } => write!(
                f,
                "labels: `{name}` is ambiguous: it fits {}",
                quoted_list(candidates)
            ),
            ConfigWarning::DuplicateElementLabel { element } => write!(
                f,
                "labels: `{element}` already has a label: the first one is kept"
            ),
            ConfigWarning::UnusedText { key } => {
                write!(f, "labels: nothing cites the text `{key}`")
            }
            ConfigWarning::ChannelWithoutSender { channel } => write!(
                f,
                "channel `{channel}` is received, but no widget sends on it"
            ),
            ConfigWarning::UnusedChannel { channel } => {
                write!(f, "channel `{channel}` is neither sent nor received")
            }
            ConfigWarning::UnusedIcon { icon } => {
                write!(f, "icon `{icon}` is cited by no presentation")
            }
            ConfigWarning::UnusedStyle { style } => {
                write!(f, "style `{style}` is cited by no presentation")
            }
            ConfigWarning::WindowNeverOpened { window } => write!(
                f,
                "window `{window}`: no menu entry outside it opens it, so that it stays closed once closed"
            ),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Syntax(error) => write!(f, "{error}"),
            ConfigError::Version { found } => write!(
                f,
                "unsupported formatVersion `{found}` (expected `{APP_FORMAT_VERSION}`)"
            ),
            ConfigError::NoModel { kind, name } => write!(
                f,
                "{} `{name}` needs a model, and the application declares no `model`",
                kind.name()
            ),
            ConfigError::NoRoot { kind, name } => write!(
                f,
                "{} `{name}` needs a root object, and the application declares no `model.root`",
                kind.name()
            ),
            ConfigError::UnknownRoot { class } => {
                write!(f, "model.root: no class `{class}` in the model")
            }
            ConfigError::AmbiguousClass { class, candidates } => write!(
                f,
                "class name `{class}` is ambiguous: it fits {}",
                quoted_list(candidates)
            ),
            ConfigError::AbstractRoot { class } => {
                write!(f, "model.root: class `{class}` is abstract")
            }
            ConfigError::InvalidTarget { source, target } => write!(
                f,
                "source `{source}`: invalid target `{target}` (expected `/` or `/r1/.../rn`)"
            ),
            ConfigError::UnknownSegment {
                source,
                segment,
                class,
            } => write!(
                f,
                "source `{source}`: `{segment}` is not a containment reference of `{class}`"
            ),
            ConfigError::ListTraversed {
                source,
                segment,
                class,
            } => write!(
                f,
                "source `{source}`: `{class}.{segment}` is a list and cannot be traversed"
            ),
            ConfigError::AbstractTraversed {
                source,
                segment,
                class,
            } => write!(
                f,
                "source `{source}`: `{segment}` cannot be traversed, its class `{class}` is \
                 abstract"
            ),
            ConfigError::DuplicateSource { id } => {
                write!(f, "two sources have the identifier `{id}`")
            }
            ConfigError::SourceConflict { first, second } => write!(
                f,
                "sources `{first}` and `{second}` fill the same branch, or one inside the other"
            ),
            ConfigError::NoLanguage => f.write_str("languages: at least one language is needed"),
            ConfigError::DuplicateLanguage { lang } => {
                write!(f, "languages: `{lang}` is declared twice")
            }
            ConfigError::WindowSize { key, value } => write!(
                f,
                "window.{key}: {value} is out of range ({MIN_WINDOW_SIZE} to {MAX_WINDOW_SIZE})"
            ),
            ConfigError::InvalidData { view, data } => write!(
                f,
                "view `{view}`: invalid data `{data}` (expected `/r1/.../rn`, the last one a list)"
            ),
            ConfigError::UnknownDataSegment {
                view,
                segment,
                class,
            } => write!(
                f,
                "view `{view}`: `{segment}` is not a containment reference of `{class}`"
            ),
            ConfigError::DataListTraversed {
                view,
                segment,
                class,
            } => write!(
                f,
                "view `{view}`: `{class}.{segment}` is a list and cannot be traversed"
            ),
            ConfigError::DataNotList { view, segment } => {
                write!(f, "view `{view}`: `{segment}` is not a list")
            }
            ConfigError::UnknownWidgetClass { view, class } => {
                write!(f, "view `{view}`: no class `{class}` in the model")
            }
            ConfigError::TreeDataList { view, segment } => write!(
                f,
                "view `{view}`: `{segment}` is a list, and a tree starts from a single object"
            ),
            ConfigError::ExpandLevels { view, value } => write!(
                f,
                "view `{view}`: `expandLevels` {value} is out of range (0 to {MAX_EXPAND_LEVELS})"
            ),
            ConfigError::UnknownDocument { view, document } => write!(
                f,
                "view `{view}`: unknown document `{document}` (expected `ortelia:problems`)"
            ),
            ConfigError::ProblemsTableKey { view, key } => write!(
                f,
                "view `{view}`: a table of the document of the problems cannot have `{key}`"
            ),
            ConfigError::KeyWithoutReceive { view, key } => write!(
                f,
                "view `{view}`: `{key}` needs a channel received by the view"
            ),
            ConfigError::ChartSeriesCount { view, count } => write!(
                f,
                "view `{view}`: `series` must have one series, not {count}"
            ),
            ConfigError::ChartClass { view, class, list } => write!(
                f,
                "view `{view}`: `{class}` is neither `{list}`, the class of the list, nor one of its subclasses"
            ),
            ConfigError::UnknownChartAttribute {
                view,
                class,
                attribute,
            } => write!(f, "view `{view}`: `{class}` has no attribute `{attribute}`"),
            ConfigError::ChartTime { view, attribute } => write!(
                f,
                "view `{view}`: `{attribute}` is neither a `Date` nor a `DateTime`"
            ),
            ConfigError::ChartNumber { view, attribute } => write!(
                f,
                "view `{view}`: `{attribute}` is neither an `Int` nor a `Float`"
            ),
            ConfigError::ChartList { view, attribute } => write!(
                f,
                "view `{view}`: `{attribute}` has several values, and a chart reads a single one"
            ),
            ConfigError::ThresholdClass { view, class, list } => write!(
                f,
                "view `{view}`: a threshold is read in the `{class}` that contains the values, but no \
                 `{class}` can contain a `{list}`"
            ),
            ConfigError::ThresholdWithoutUnit { view } => write!(
                f,
                "view `{view}`: a fixed threshold needs a `unit`, for that of the values is read in \
                 the data"
            ),
            ConfigError::UnknownThresholdUnit { view, unit } => write!(
                f,
                "view `{view}`: a threshold has the unknown unit `{unit}`"
            ),
            ConfigError::OtherThresholdUnit { view, unit } => write!(
                f,
                "view `{view}`: `{unit}`, the unit of a threshold, does not measure the quantity of \
                 the values"
            ),
            ConfigError::DuplicateChannel { channel } => {
                write!(f, "channels: `{channel}` is declared twice")
            }
            ConfigError::UnknownChannel { view, channel } => {
                write!(f, "view `{view}`: no channel `{channel}` in `channels`")
            }
            ConfigError::DuplicateReceive { view, channel } => write!(
                f,
                "view `{view}`: `receive` names the channel `{channel}` twice"
            ),
            ConfigError::TabStackChildren { stack, count } => write!(
                f,
                "tab stack `{stack}`: `children` needs at least two contents (it has {count})"
            ),
            ConfigError::SplitChildren { split, count } => write!(
                f,
                "split `{split}`: `children` needs at least two contents (it has {count})"
            ),
            ConfigError::Weight { id } => write!(
                f,
                "window: `{id}`: `weight` is not a number strictly positive"
            ),
            ConfigError::SecondaryWindowSize { window, key, value } => write!(
                f,
                "window `{window}`: `{key}`: {value} is out of range ({MIN_WINDOW_SIZE} to {MAX_WINDOW_SIZE})"
            ),
            ConfigError::DuplicateWindow { id } => {
                write!(f, "windows: two windows have the identifier `{id}`")
            }
            ConfigError::DuplicateContentId { id } => write!(
                f,
                "window: `{id}` names two contents: views, splits and tab stacks share one set of identifiers"
            ),
            ConfigError::UnknownPresentationClass { class } => {
                write!(
                    f,
                    "presentation of `{class}`: no class `{class}` in the model"
                )
            }
            ConfigError::DuplicatePresentation { class } => {
                write!(f, "two presentations of the class `{class}`")
            }
            ConfigError::InSet { set, error } => write!(f, "set `{set}`: {error}"),
            ConfigError::DuplicatePresentationSet { set } => {
                write!(f, "two sets of presentations are named `{set}`")
            }
            ConfigError::UnknownParentSet { set, parent } => write!(
                f,
                "set `{set}` extends `{parent}`, which is not a declared set of presentations"
            ),
            ConfigError::PresentationSetCycle { sets } => write!(
                f,
                "sets of presentations extend each other: {}",
                sets.join(" -> ")
            ),
            ConfigError::UnknownWidgetSet { view, set } => write!(
                f,
                "view `{view}`: `{set}` is not a declared set of presentations"
            ),
            ConfigError::DuplicateChooser { chooser } => {
                write!(f, "two choosers have the identifier `{chooser}`")
            }
            ConfigError::UnknownChooserSet { chooser, set } => write!(
                f,
                "chooser `{chooser}`: `{set}` is not a declared set of presentations"
            ),
            ConfigError::InvalidChooserSource { chooser, source } => write!(
                f,
                "chooser `{chooser}`: the source `{source}` is neither `.`, `..`, `/` nor a path \
                 `/r1/…/rn`"
            ),
            ConfigError::ChooserStart { chooser } => write!(
                f,
                "chooser `{chooser}`: it must have either a `source` or `origins`"
            ),
            ConfigError::UnknownOriginClass { chooser, class } => write!(
                f,
                "chooser `{chooser}`: `origins` names `{class}`, which is not a class of the \
                 model"
            ),
            ConfigError::DuplicateOrigin { chooser, class } => {
                write!(
                    f,
                    "chooser `{chooser}`: two origins name the class `{class}`"
                )
            }
            ConfigError::UnknownChooserSourceSegment {
                chooser,
                segment,
                class,
            } => write!(
                f,
                "chooser `{chooser}`: the source names `{segment}`, which is not a reference of \
                 `{class}`"
            ),
            ConfigError::ChooserSourceList { chooser, segment } => write!(
                f,
                "chooser `{chooser}`: the reference `{segment}` of the source is a list, the \
                 source must be one object"
            ),
            ConfigError::NoSelectableClass { chooser } => {
                write!(f, "chooser `{chooser}`: `selectable` names no class")
            }
            ConfigError::UnknownSelectableClass { chooser, class } => write!(
                f,
                "chooser `{chooser}`: `selectable` names `{class}`, which is not a class of the \
                 model"
            ),
            ConfigError::ChooserCondition {
                chooser,
                class,
                error,
            } => write!(f, "chooser `{chooser}`, class `{class}`: {error}"),
            ConfigError::ImageAttribute {
                chooser,
                file,
                class,
            } => write!(
                f,
                "chooser `{chooser}`: `{file}` is not an attribute of type text of `{class}`, \
                 other than its identifier"
            ),
            ConfigError::ImageFolder { chooser, folder } => write!(
                f,
                "chooser `{chooser}`: the folder `{folder}` is not a relative path without `..`, \
                 whose parts are joined by `/`"
            ),
            ConfigError::UnknownImageLibrary { chooser, library } => write!(
                f,
                "chooser `{chooser}`: the library of images `{library}` does not exist, \
                 expected `{}`",
                ImageLibrary::Icons.name()
            ),
            ConfigError::FileExtension { chooser, extension } => write!(
                f,
                "chooser `{chooser}`: the extension `{extension}` is not made of letters and \
                 digits only, without a dot"
            ),
            ConfigError::DuplicateCreator { creator } => {
                write!(f, "two creators have the identifier `{creator}`")
            }
            ConfigError::UnknownCreatorSet { creator, set } => write!(
                f,
                "creator `{creator}`: `{set}` is not a declared set of presentations"
            ),
            ConfigError::InvalidListTarget { kind, name, target } => write!(
                f,
                "{kind} `{name}`: the target `{target}` is not a path `/r1/…/rn` whose last \
                 reference alone is a list"
            ),
            ConfigError::UnknownListSegment {
                kind,
                name,
                segment,
                class,
            } => write!(
                f,
                "{kind} `{name}`: the target names `{segment}`, which is not a reference of \
                 `{class}`"
            ),
            ConfigError::UnknownListClass { kind, name, class } => {
                write!(f, "{kind} `{name}`: no class `{class}` in the model")
            }
            ConfigError::ClassNotInList {
                kind,
                name,
                class,
                target,
            } => write!(
                f,
                "{kind} `{name}`: the list `{target}` does not accept the class `{class}`"
            ),
            ConfigError::AbstractListClass { kind, name, class } => {
                write!(f, "{kind} `{name}`: the class `{class}` is abstract")
            }
            ConfigError::CreatorRowContent { creator, content } => write!(
                f,
                "creator `{creator}`: the form of its class shows the content `{content}` in rows or in a table; the dialog shows a content in columns only"
            ),
            ConfigError::ListClassWithoutIdentifier { kind, name, class } => write!(
                f,
                "{kind} `{name}`: the class `{class}` has no identifier, nothing could \
                 designate its objects"
            ),
            ConfigError::UnknownFeatureCreator {
                class,
                path,
                creator,
            } => write!(
                f,
                "presentation of `{class}`: `features` cites the creator `{creator}` for \
                 `{path}`, which is not declared"
            ),
            ConfigError::FeatureCreatorMismatch {
                class,
                path,
                creator,
            } => write!(
                f,
                "presentation of `{class}`: `{path}` cannot designate the objects of the creator \
                 `{creator}`"
            ),
            ConfigError::UnknownFeatureChooser {
                class,
                path,
                chooser,
            } => write!(
                f,
                "presentation of `{class}`: `features` cites the chooser `{chooser}` for \
                 `{path}`, which is not declared"
            ),
            ConfigError::FeatureChooserMismatch {
                class,
                path,
                chooser,
            } => write!(
                f,
                "presentation of `{class}`: the answer of the chooser `{chooser}` does not fit \
                 `{path}`"
            ),
            ConfigError::UnknownColumn { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}` is not an attribute of `{class}`"
            ),
            ConfigError::EmptyColumn { class } => write!(
                f,
                "presentation of `{class}`: a column of its table has neither `path` nor `of`"
            ),
            ConfigError::UnknownColumnClass { class, of } => write!(
                f,
                "presentation of `{class}`: the class `{of}` of a column is not in the model"
            ),
            ConfigError::ColumnClassNotContainer { class, of } => write!(
                f,
                "presentation of `{class}`: a column shows the `{of}` that contains the row, but \
                 no `{of}` can contain a `{class}`"
            ),
            ConfigError::UnknownContainerColumn { class, of, path } => write!(
                f,
                "presentation of `{class}`: column `{of}.{path}`: `{path}` is not an attribute of \
                 `{of}`"
            ),
            ConfigError::DuplicateColumn { class, path } => {
                write!(
                    f,
                    "presentation of `{class}`: column `{path}` appears twice"
                )
            }
            ConfigError::ColumnWidth { class, path, width } => write!(
                f,
                "presentation of `{class}`: column `{path}`: width {width} is out of range \
                 ({MIN_COLUMN_WIDTH} to {MAX_COLUMN_WIDTH})"
            ),
            ConfigError::FormatNotDate { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}`: a format applies only to a date or \
                 a date-time"
            ),
            ConfigError::NotNumber {
                class,
                path,
                option,
            } => write!(
                f,
                "presentation of `{class}`: column `{path}`: `{option}` applies only to a number"
            ),
            ConfigError::OtherQuantity { class, path, unit } => write!(
                f,
                "presentation of `{class}`: `{path}`: `{unit}` is not a unit of the quantity of \
                 this attribute"
            ),
            ConfigError::UnitOfData { class, path, unit } => write!(
                f,
                "presentation of `{class}`: `{path}`: the unit `{unit}` cannot be imposed, for \
                 this attribute reads its own in the data (`unitFrom`)"
            ),
            ConfigError::Decimals {
                class,
                path,
                decimals,
            } => write!(
                f,
                "presentation of `{class}`: `{path}`: {decimals} decimals is out of range ({} to {})",
                DECIMALS.start(),
                DECIMALS.end()
            ),
            ConfigError::InvalidPattern {
                class,
                path,
                pattern,
                error,
            } => write!(
                f,
                "presentation of `{class}`: column `{path}`: invalid format `{pattern}`: {error}"
            ),
            ConfigError::UnknownLabelAttribute { class, path } => write!(
                f,
                "presentation of `{class}`: label `{path}` is not an attribute of `{class}`"
            ),
            ConfigError::BooleanLabel { class, path } => write!(
                f,
                "presentation of `{class}`: label `{path}` is a boolean, which cannot name an \
                 object"
            ),
            ConfigError::LabelPathOrText { class } => write!(
                f,
                "presentation of `{class}`: the label declares either an attribute (`path`) or a \
                 template (`text`), exactly one of them"
            ),
            ConfigError::UnknownTemplateAttribute {
                class,
                key,
                lang,
                path,
            } => write!(
                f,
                "presentation of `{class}`: template `{key}` ({lang}): `{path}` is not an \
                 attribute of `{class}`"
            ),
            ConfigError::BooleanTemplateAttribute {
                class,
                key,
                lang,
                path,
            } => write!(
                f,
                "presentation of `{class}`: template `{key}` ({lang}): `{path}` is a boolean, \
                 which cannot name an object"
            ),
            ConfigError::InvalidTemplate {
                class,
                key,
                lang,
                text,
            } => write!(
                f,
                "presentation of `{class}`: template `{key}` ({lang}): `{text}` has a lone \
                 brace, an empty name, or a tag of italics without its pair (a brace is written \
                 `{{{{` or `}}}}`, a part in italics `<i>…</i>`)"
            ),
            ConfigError::UnknownFeature { class, path } => write!(
                f,
                "presentation of `{class}`: feature `{path}` is not an attribute of `{class}`"
            ),
            ConfigError::DuplicateFeature { class, path } => write!(
                f,
                "presentation of `{class}`: feature `{path}` is described twice"
            ),
            ConfigError::FeatureValuesType { class, path } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: values shown by a text apply only \
                 to an integer, a decimal, a date or a date-time"
            ),
            ConfigError::InvalidFeatureValue { class, path, value } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: `{value}` is not a value of its \
                 type (expected a number with a point, a date `yyyy-MM-dd` or a date-time with \
                 its offset)"
            ),
            ConfigError::DuplicateFeatureValue { class, path, value } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: the value `{value}` is cited twice"
            ),
            ConfigError::DuplicateValueText { class, path, lang } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: two values have the same text in \
                 `{lang}`"
            ),
            ConfigError::Condition { class, error } => {
                write!(f, "presentation of `{class}`: {error}")
            }
            ConfigError::DuplicateIcon { icon } => {
                write!(f, "icons: `{icon}` is declared twice")
            }
            ConfigError::UnknownIcon {
                class,
                location,
                icon,
            } => write!(
                f,
                "presentation of `{class}`: `{location}`: icon `{icon}` is not declared in \
                 `icons`"
            ),
            ConfigError::EmptyIconSection { class } => write!(
                f,
                "presentation of `{class}`: the section `icon` has no image, no default, no rule and \
                 no decoration"
            ),
            ConfigError::EmptyStyleName => write!(f, "styles: a style has an empty name"),
            ConfigError::DuplicateStyle { style } => {
                write!(f, "styles: `{style}` is declared twice")
            }
            ConfigError::InvalidColor { style, code } => write!(
                f,
                "style `{style}`: `{code}` is not a colour: `#` then six hexadecimal digits is \
                 expected"
            ),
            ConfigError::EmptyUnitName => {
                write!(f, "units: a quantity or a unit has an empty name")
            }
            ConfigError::DuplicateQuantity { quantity } => {
                write!(f, "units: the quantity `{quantity}` is declared twice")
            }
            ConfigError::ReservedQuantity { quantity } => {
                write!(f, "units: the quantity `{quantity}` is reserved to Ortelia")
            }
            ConfigError::EmptyQuantity { quantity } => {
                write!(f, "units: the quantity `{quantity}` has no unit")
            }
            ConfigError::DuplicateUnit { unit } => {
                write!(f, "units: another unit already has the name `{unit}`")
            }
            ConfigError::UnitFactor { unit } => {
                write!(f, "unit `{unit}`: `factor` must be strictly positive")
            }
            ConfigError::UnknownUnit { unit } => {
                write!(f, "units: `shown` cites the unknown unit `{unit}`")
            }
            ConfigError::TwoShownUnits { quantity } => {
                write!(
                    f,
                    "units: `shown` has two units of the quantity `{quantity}`"
                )
            }
            ConfigError::UnknownStyle {
                class,
                location,
                style,
            } => write!(
                f,
                "presentation of `{class}`: `{location}`: style `{style}` is not declared in \
                 `styles`"
            ),
            ConfigError::EmptyStyleSection { class, location } => write!(
                f,
                "presentation of `{class}`: `{location}` has no default and no rule"
            ),
            ConfigError::UnknownViewStyle {
                view,
                location,
                style,
            } => write!(
                f,
                "view `{view}`: `{location}`: style `{style}` is not declared in `styles`"
            ),
            ConfigError::ViewCondition { view, error } => write!(f, "view `{view}`: {error}"),
            ConfigError::EmptyViewStyle { view, location } => {
                write!(f, "view `{view}`: `{location}` has no default and no rule")
            }
            ConfigError::EmptyColumnIcon { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}`: `icon` has no image, no default, no \
                 rule and no decoration"
            ),
            ConfigError::HiddenColumn { class, path } => write!(
                f,
                "presentation of `{class}`: column `{path}`: `hideValue` needs an icon"
            ),
            ConfigError::NoShownColumn { class } => write!(
                f,
                "presentation of `{class}`: all the columns of its table are `hidden`"
            ),
            ConfigError::UnnamedPreparedFilter { class } => write!(
                f,
                "presentation of `{class}`: a prepared filter has an empty name"
            ),
            ConfigError::DuplicatePreparedFilter { class, name } => write!(
                f,
                "presentation of `{class}`: two prepared filters are named `{name}`"
            ),
            ConfigError::SecondActiveFilter { class, name } => write!(
                f,
                "presentation of `{class}`: prepared filter `{name}`: another one is already \
                 `active`"
            ),
            ConfigError::IconImage {
                class,
                location,
                path,
            } => write!(
                f,
                "presentation of `{class}`: `{location}`: `{path}` does not lead to an \
                 attribute of type text"
            ),
            ConfigError::UnknownTreeChild {
                class,
                path,
                segment,
                owner,
            } => write!(
                f,
                "presentation of `{class}`: in tree child `{path}`, `{segment}` is not a \
                 reference of `{owner}`"
            ),
            ConfigError::TreeChildList {
                class,
                path,
                segment,
            } => write!(
                f,
                "presentation of `{class}`: in tree child `{path}`, reference `{segment}` is a \
                 list: only the last link may be one"
            ),
            ConfigError::NotContainment { class, reference } => write!(
                f,
                "reference `{reference}` of `{class}` does not contain its objects: it cannot be \
                 a branch of the tree of objects"
            ),
            ConfigError::FeatureReference { class, path } => write!(
                f,
                "presentation of `{class}`: `features` describes the reference `{path}`, which \
                 only a `chooser`, a `creator` and `removable` can describe"
            ),
            ConfigError::FeatureRemovable { class, path } => write!(
                f,
                "presentation of `{class}`: `features` gives `removable` to `{path}`, which is not a \
                 containment reference with several objects"
            ),
            ConfigError::FeatureList { class, path, key } => write!(
                f,
                "presentation of `{class}`: feature `{path}`: `{key}` does not apply to an \
                 attribute with several values"
            ),
            ConfigError::SeveralValues { class, path } => write!(
                f,
                "`{class}.{path}` has several values, and a single one is read here"
            ),
            ConfigError::DuplicateTreeChild { class, path } => write!(
                f,
                "presentation of `{class}`: tree child `{path}` appears twice"
            ),
            ConfigError::TreeChildClass {
                class,
                path,
                only,
                target,
            } => write!(
                f,
                "presentation of `{class}`: tree child `{path}`: `{only}` is neither `{target}` \
                 nor one of its subclasses"
            ),
            ConfigError::WindowTreeChild { view, class, path } => write!(
                f,
                "view `{view}`: tree child `{path}` of `{class}` must be a single containment \
                 reference, without `class` nor `when`, in a tree of the window"
            ),
            ConfigError::UnknownSortColumn { class, path } => write!(
                f,
                "presentation of `{class}`: the sort names `{path}`, which is not a column of the \
                 table"
            ),
            ConfigError::DuplicateSort { class, path } => {
                write!(
                    f,
                    "presentation of `{class}`: `{path}` appears twice in the sort"
                )
            }
            ConfigError::UnknownField {
                class,
                location,
                path,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}` is not an attribute of \
                 `{class}`"
            ),
            ConfigError::ContentWidget {
                class,
                location,
                path,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}` shows a content and \
                 accepts only the widgets `ContentTable`, `ContentColumns`, `ContentForm`, \
                 `ContentTree` and `ContentWithForm`"
            ),
            ConfigError::OtherModelFile { file } => {
                write!(f, "model.file: `{file}` is not the model edited")
            }
            ConfigError::NoTab { class, location } => write!(
                f,
                "presentation of `{class}`: {location}: `tabs` has no tab"
            ),
            ConfigError::ContentTarget {
                class,
                location,
                path,
                widget,
                reason,
            } => {
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}` cannot have the widget \
                     `{widget}`: "
                )?;
                match reason {
                    ContentRefusal::NotAList => f.write_str("it is not a list"),
                    ContentRefusal::List => f.write_str("it is a list"),
                    ContentRefusal::NoClass => f.write_str("no concrete class suits it"),
                    ContentRefusal::NoColumn { content } => write!(
                        f,
                        "the forms of its rows give no column, and the content `{content}` is \
                         shown for the row selected only"
                    ),
                    ContentRefusal::NotOneClass => {
                        f.write_str("its objects are not all of one concrete class")
                    }
                }
            }
            ConfigError::ContentToolbar {
                class,
                location,
                fault,
            } => {
                write!(f, "presentation of `{class}`: {location}: `toolbar`: ")?;
                match fault {
                    ToolbarFault::UnknownAction { action } => {
                        write!(f, "no action `{action}` in `actions`")
                    }
                    ToolbarFault::DuplicateAction { action } => {
                        write!(f, "the action `{action}` is cited twice in the same list")
                    }
                    ToolbarFault::WidgetAction { action } => write!(
                        f,
                        "the action `{action}` needs the selection of a widget: only the actions \
                         of the window are accepted here"
                    ),
                    ToolbarFault::EmptyMenu { label } => {
                        write!(f, "the menu `{label}` has no entry")
                    }
                    ToolbarFault::EntryOutsideMenu { entry } => {
                        write!(f, "an entry `{entry}` must be in a menu")
                    }
                }
            }
            ConfigError::ContentTreeChild {
                class,
                location,
                path,
                child,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: in the tree of a content, \
                 tree child `{child}` must be a single containment reference, \
                 without `inline`, `class` nor `when`"
            ),
            ConfigError::ContentFill {
                class,
                location,
                path,
                fault,
            } => {
                write!(f, "presentation of `{class}`: {location}: field `{path}`: ")?;
                match fault {
                    FillFault::UnknownClass { class } => {
                        write!(f, "`fill.class`: no class `{class}` in the model")
                    }
                    FillFault::ClassNotShown { class } => write!(
                        f,
                        "`fill.class`: `{class}` is not a concrete class that the tree can show"
                    ),
                    FillFault::Attribute { attribute } => write!(
                        f,
                        "`fill.attribute`: `{attribute}` is not an attribute of type text"
                    ),
                    FillFault::UnknownChooser { chooser } => {
                        write!(f, "`fill.chooser`: no chooser `{chooser}` in `choosers`")
                    }
                    FillFault::ChooserResult { chooser } => write!(
                        f,
                        "`fill.chooser`: `{chooser}` is not a tree chooser that answers by a path"
                    ),
                }
            }
            ConfigError::ContentColumnsBy {
                class,
                location,
                path,
                by,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: `by`: `{by}` is not a \
                 single non-containment reference"
            ),
            ConfigError::ContentRowPer {
                class,
                location,
                path,
                fault,
            } => {
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}`: `rowPer`: "
                )?;
                match fault {
                    RowPerFault::Reference { reference } => {
                        write!(f, "`{reference}` is not a single non-containment reference")
                    }
                    RowPerFault::Ordered => f.write_str("the list is ordered"),
                    RowPerFault::Bounded => f.write_str("the list has an upper bound"),
                    RowPerFault::NotOneClass => {
                        f.write_str("its objects are not all of one concrete class")
                    }
                }
            }
            ConfigError::UnknownPrefill {
                class,
                location,
                path,
                prefill,
                expected,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: `prefill`: `{prefill}` \
                 does not exist, expected `{}`",
                expected.name()
            ),
            ConfigError::PrefillTarget {
                class,
                location,
                path,
                prefill,
            } => {
                let filled = match prefill {
                    Prefill::Presentation => "the sections of a presentation",
                    Prefill::MenuBar => "the menu bar of a window",
                };
                write!(
                    f,
                    "presentation of `{class}`: {location}: field `{path}`: `{}` fills {filled} \
                     only",
                    prefill.name()
                )
            }
            ConfigError::ContentColumnsValue {
                class,
                location,
                path,
                value,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: `value`: `{value}` is not \
                 an attribute"
            ),
            ConfigError::WidgetMismatch {
                class,
                location,
                path,
                widget,
                attr_type,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: widget `{widget}` cannot \
                 show a value of type `{attr_type}`"
            ),
            ConfigError::SpanOutOfGrid {
                class,
                location,
                span,
                columns,
            } => write!(
                f,
                "presentation of `{class}`: {location}: `span` {span} is out of the grid (1 to \
                 {columns} columns)"
            ),
            ConfigError::GrowValue {
                class,
                location,
                index,
            } => write!(
                f,
                "presentation of `{class}`: {location}: `grow` of column {} of `columns` is not a \
                 number positive or zero",
                index + 1
            ),
            ConfigError::TextAreaRows {
                class,
                location,
                rows,
            } => write!(
                f,
                "presentation of `{class}`: {location}: `rows` {rows} is out of range ({} to {})",
                TEXT_AREA_ROWS.start(),
                TEXT_AREA_ROWS.end()
            ),
            ConfigError::FieldPattern {
                class,
                location,
                path,
                pattern,
                error,
            } => write!(
                f,
                "presentation of `{class}`: {location}: field `{path}`: invalid format \
                 `{pattern}`: {error}"
            ),
            ConfigError::UndeclaredLabelLanguage { lang, label } => write!(
                f,
                "labels: the language `{lang}` of a text of `{label}` is not in `languages`"
            ),
            ConfigError::DuplicateLabelLanguage { label, lang } => write!(
                f,
                "labels: `{label}` has two texts in the language `{lang}`"
            ),
            ConfigError::DuplicateText { key } => {
                write!(f, "labels: two texts have the key `{key}`")
            }
            ConfigError::TextKey { key } => write!(
                f,
                "labels: `{key}` is not the key of a text: a key is not empty, and has no `.`"
            ),
            ConfigError::DuplicateAction { id } => {
                write!(f, "actions: two actions have the identifier `{id}`")
            }
            ConfigError::UnknownActionClass { action, class } => {
                write!(f, "action `{action}`: no class `{class}` in the model")
            }
            ConfigError::UnknownActionSource { action, source } => {
                write!(f, "action `{action}`: no source `{source}`")
            }
            ConfigError::UnknownActionWindow { action, window } => {
                write!(f, "action `{action}`: no window `{window}` in `windows`")
            }
            ConfigError::ActionSourceNotFile { action, source } => {
                write!(
                    f,
                    "action `{action}`: the source `{source}` is not read from a file"
                )
            }
            ConfigError::ModelImportsOf { source, of } => write!(
                f,
                "source `{source}`: `of` must name a source of kind `File` that reads a model of Ortelia, which `{of}` is not"
            ),
            ConfigError::ModelImportsTarget { source, target } => write!(
                f,
                "source `{source}`: the target `{target}` must be a containment list of models"
            ),
            ConfigError::UnknownActionReference {
                action,
                class,
                reference,
            } => write!(
                f,
                "action `{action}`: `{reference}` is not a containment reference of `{class}`"
            ),
            ConfigError::AbstractActionClass { action, class } => write!(
                f,
                "action `{action}`: class `{class}` is abstract, and cannot be created"
            ),
            ConfigError::ActionClassMismatch {
                action,
                class,
                reference,
            } => write!(
                f,
                "action `{action}`: class `{class}` cannot be held by the reference `{reference}`"
            ),
            ConfigError::InvalidShortcut { action, shortcut } => write!(
                f,
                "action `{action}`: invalid shortcut `{shortcut}` (expected `Ctrl`, `Shift`, \
                 `Alt` in this order, then a key, separated by `+`)"
            ),
            ConfigError::WindowShortcutTaken { shortcut, actions } => write!(
                f,
                "shortcut `{shortcut}` of an action of the window is shared by the actions {}",
                quoted_list(actions)
            ),
            ConfigError::UnknownAction { view, action } => {
                write!(f, "view `{view}`: no action `{action}` in `actions`")
            }
            ConfigError::DuplicateWidgetAction { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` is cited twice in the same list"
            ),
            ConfigError::EmptyMenu { view, label } => {
                write!(f, "view `{view}`: the menu `{label}` has no entry")
            }
            ConfigError::EntryOutsideMenu { view, entry } => write!(
                f,
                "view `{view}`: an entry `{entry}` must be placed in a menu"
            ),
            ConfigError::MenuBarUnknownAction { action } => {
                write!(f, "menu bar: no action `{action}` in `actions`")
            }
            ConfigError::MenuBarDuplicateAction { action } => write!(
                f,
                "menu bar: the action `{action}` is cited twice in the same list"
            ),
            ConfigError::MenuBarEmptyMenu { label } => {
                write!(f, "menu bar: the menu `{label}` has no entry")
            }
            ConfigError::MenuBarNotMenu { entry } => write!(
                f,
                "menu bar: an entry `{entry}` is at its first level, where only menus are allowed"
            ),
            ConfigError::MenuBarWidgetAction { action } => write!(
                f,
                "menu bar: the action `{action}` needs the selection of a widget, and cannot be \
                 in the menu bar"
            ),
            ConfigError::TableActionMismatch { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` can never apply to the list of the table"
            ),
            ConfigError::TreeActionHidden { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` creates in a reference that the tree does \
                 not show"
            ),
            ConfigError::TreeExport { view, action } => write!(
                f,
                "view `{view}`: the action `{action}` exports a table, and cannot be proposed by \
                 a tree"
            ),
            ConfigError::DuplicateShortcut { view, shortcut } => write!(
                f,
                "view `{view}`: two actions have the shortcut `{shortcut}`"
            ),
        }
    }
}
