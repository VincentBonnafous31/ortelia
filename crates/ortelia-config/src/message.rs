//! The messages for the user of the errors and warnings of `app.json`: an identifier and its
//! parameters (`ToUserMessage`), rendered in the current language by ortelia-presentation from
//! its catalog `config.ftl`. The English `Display` stays the text of the log.

use ortelia_model::message::{ToUserMessage, UserMessage};

use crate::app::{
    APP_FORMAT_VERSION, MAX_COLUMN_WIDTH, MAX_EXPAND_LEVELS, MAX_WINDOW_SIZE, MIN_COLUMN_WIDTH,
    MIN_WINDOW_SIZE,
};
use crate::error::{ConfigError, ConfigWarning, DeclarationKind};
use crate::form::{ContentRefusal, FillFault, Prefill, RowPerFault, TEXT_AREA_ROWS, ToolbarFault};
use crate::image_chooser::ImageLibrary;
use crate::number::DECIMALS;
use crate::pattern::PatternError;

/// A number of the file (a size, a width, a number of lines) as a count, for the plural forms
/// of the catalogs.
fn count(value: u32) -> usize {
    // u32 always fits in usize on the 32- and 64-bit targets of Ortelia.
    value as usize
}

impl ToUserMessage for ConfigError {
    fn user_message(&self) -> UserMessage {
        let m = UserMessage::new;
        match self {
            ConfigError::Syntax(error) => error.user_message(),
            ConfigError::Version { found } => m("config-version")
                .text("found", found)
                .text("expected", APP_FORMAT_VERSION),
            ConfigError::NoModel { kind, name } => m("config-no-model")
                .text("kind", kind.name())
                .text("name", name),
            ConfigError::NoRoot { kind, name } => m("config-no-root")
                .text("kind", kind.name())
                .text("name", name),
            ConfigError::UnknownRoot { class } => m("config-unknown-root").text("class", class),
            ConfigError::AmbiguousClass { class, candidates } => m("config-ambiguous-class")
                .text("class", class)
                .list("candidates", candidates),
            ConfigError::AbstractRoot { class } => m("config-abstract-root").text("class", class),
            ConfigError::InvalidTarget { source, target } => m("config-invalid-target")
                .text("source", source)
                .text("target", target),
            ConfigError::UnknownSegment {
                source,
                segment,
                class,
            } => m("config-unknown-segment")
                .text("source", source)
                .text("segment", segment)
                .text("class", class),
            ConfigError::ListTraversed {
                source,
                segment,
                class,
            } => m("config-list-traversed")
                .text("source", source)
                .text("segment", segment)
                .text("class", class),
            ConfigError::AbstractTraversed {
                source,
                segment,
                class,
            } => m("config-abstract-traversed")
                .text("source", source)
                .text("segment", segment)
                .text("class", class),
            ConfigError::DuplicateSource { id } => m("config-duplicate-source").text("id", id),
            ConfigError::SourceConflict { first, second } => m("config-source-conflict")
                .text("first", first)
                .text("second", second),
            ConfigError::NoLanguage => m("config-no-language"),
            ConfigError::DuplicateLanguage { lang } => {
                m("config-duplicate-language").text("lang", lang)
            }
            ConfigError::WindowSize { key, value } => m("config-window-size")
                .text("key", key)
                .count("value", count(*value))
                .count("min", count(MIN_WINDOW_SIZE))
                .count("max", count(MAX_WINDOW_SIZE)),
            ConfigError::InvalidData { view, data } => m("config-invalid-data")
                .text("view", view)
                .text("data", data),
            ConfigError::UnknownDataSegment {
                view,
                segment,
                class,
            } => m("config-unknown-data-segment")
                .text("view", view)
                .text("segment", segment)
                .text("class", class),
            ConfigError::DataListTraversed {
                view,
                segment,
                class,
            } => m("config-data-list-traversed")
                .text("view", view)
                .text("segment", segment)
                .text("class", class),
            ConfigError::DataNotList { view, segment } => m("config-data-not-list")
                .text("view", view)
                .text("segment", segment),
            ConfigError::UnknownWidgetClass { view, class } => m("config-unknown-widget-class")
                .text("view", view)
                .text("class", class),
            ConfigError::TreeDataList { view, segment } => m("config-tree-data-list")
                .text("view", view)
                .text("segment", segment),
            ConfigError::ExpandLevels { view, value } => m("config-expand-levels")
                .text("view", view)
                .count("value", count(*value))
                .count("max", count(MAX_EXPAND_LEVELS)),
            ConfigError::UnknownDocument { view, document } => m("config-unknown-document")
                .text("view", view)
                .text("document", document),
            ConfigError::ProblemsTableKey { view, key } => m("config-problems-table-key")
                .text("view", view)
                .text("key", key),
            ConfigError::KeyWithoutReceive { view, key } => m("config-key-without-receive")
                .text("view", view)
                .text("key", key),
            ConfigError::ChartSeriesCount {
                view,
                count: series,
            } => m("config-chart-series-count")
                .text("view", view)
                .count("count", *series),
            ConfigError::ChartClass { view, class, list } => m("config-chart-class")
                .text("view", view)
                .text("class", class)
                .text("list", list),
            ConfigError::UnknownChartAttribute {
                view,
                class,
                attribute,
            } => m("config-unknown-chart-attribute")
                .text("view", view)
                .text("class", class)
                .text("attribute", attribute),
            ConfigError::ChartTime { view, attribute } => m("config-chart-time")
                .text("view", view)
                .text("attribute", attribute),
            ConfigError::ChartNumber { view, attribute } => m("config-chart-number")
                .text("view", view)
                .text("attribute", attribute),
            ConfigError::ChartList { view, attribute } => m("config-chart-list")
                .text("view", view)
                .text("attribute", attribute),
            ConfigError::ThresholdClass { view, class, list } => m("config-threshold-class")
                .text("view", view)
                .text("class", class)
                .text("list", list),
            ConfigError::ThresholdWithoutUnit { view } => {
                m("config-threshold-without-unit").text("view", view)
            }
            ConfigError::UnknownThresholdUnit { view, unit } => m("config-unknown-threshold-unit")
                .text("view", view)
                .text("unit", unit),
            ConfigError::OtherThresholdUnit { view, unit } => m("config-other-threshold-unit")
                .text("view", view)
                .text("unit", unit),
            ConfigError::DuplicateChannel { channel } => {
                m("config-duplicate-channel").text("channel", channel)
            }
            ConfigError::UnknownChannel { view, channel } => m("config-unknown-channel")
                .text("view", view)
                .text("channel", channel),
            ConfigError::DuplicateReceive { view, channel } => m("config-duplicate-receive")
                .text("view", view)
                .text("channel", channel),
            ConfigError::TabStackChildren { stack, count } => m("config-tab-stack-children")
                .text("stack", stack)
                .count("count", *count),
            ConfigError::SplitChildren { split, count } => m("config-split-children")
                .text("split", split)
                .count("count", *count),
            ConfigError::Weight { id } => m("config-weight").text("id", id),
            ConfigError::SecondaryWindowSize { window, key, value } => {
                m("config-secondary-window-size")
                    .text("window", window)
                    .text("key", key)
                    .count("value", count(*value))
                    .count("min", count(MIN_WINDOW_SIZE))
                    .count("max", count(MAX_WINDOW_SIZE))
            }
            ConfigError::DuplicateWindow { id } => m("config-duplicate-window").text("id", id),
            ConfigError::DuplicateContentId { id } => {
                m("config-duplicate-content-id").text("id", id)
            }
            ConfigError::UnknownPresentationClass { class } => {
                m("config-unknown-presentation-class").text("class", class)
            }
            ConfigError::DuplicatePresentation { class } => {
                m("config-duplicate-presentation").text("class", class)
            }
            ConfigError::InSet { set, error } => m("config-in-set")
                .text("set", set)
                .message("detail", error.user_message()),
            ConfigError::DuplicatePresentationSet { set } => {
                m("config-duplicate-presentation-set").text("set", set)
            }
            ConfigError::UnknownParentSet { set, parent } => m("config-unknown-parent-set")
                .text("set", set)
                .text("parent", parent),
            ConfigError::PresentationSetCycle { sets } => {
                m("config-presentation-set-cycle").text("sets", sets.join(" -> "))
            }
            ConfigError::UnknownWidgetSet { view, set } => m("config-unknown-widget-set")
                .text("view", view)
                .text("set", set),
            ConfigError::DuplicateChooser { chooser } => {
                m("config-duplicate-chooser").text("chooser", chooser)
            }
            ConfigError::UnknownChooserSet { chooser, set } => m("config-unknown-chooser-set")
                .text("chooser", chooser)
                .text("set", set),
            ConfigError::InvalidChooserSource { chooser, source } => {
                m("config-invalid-chooser-source")
                    .text("chooser", chooser)
                    .text("source", source)
            }
            ConfigError::ChooserStart { chooser } => {
                m("config-chooser-start").text("chooser", chooser)
            }
            ConfigError::UnknownOriginClass { chooser, class } => m("config-unknown-origin-class")
                .text("chooser", chooser)
                .text("class", class),
            ConfigError::DuplicateOrigin { chooser, class } => m("config-duplicate-origin")
                .text("chooser", chooser)
                .text("class", class),
            ConfigError::UnknownChooserSourceSegment {
                chooser,
                segment,
                class,
            } => m("config-unknown-chooser-source-segment")
                .text("chooser", chooser)
                .text("segment", segment)
                .text("class", class),
            ConfigError::ChooserSourceList { chooser, segment } => m("config-chooser-source-list")
                .text("chooser", chooser)
                .text("segment", segment),
            ConfigError::NoSelectableClass { chooser } => {
                m("config-no-selectable-class").text("chooser", chooser)
            }
            ConfigError::UnknownSelectableClass { chooser, class } => {
                m("config-unknown-selectable-class")
                    .text("chooser", chooser)
                    .text("class", class)
            }
            ConfigError::ChooserCondition {
                chooser,
                class,
                error,
            } => m("config-chooser-condition")
                .text("chooser", chooser)
                .text("class", class)
                .text("location", &error.location)
                .message("detail", error.kind.user_message()),
            ConfigError::UnknownFeatureChooser {
                class,
                path,
                chooser,
            } => m("config-unknown-feature-chooser")
                .text("class", class)
                .text("path", path)
                .text("chooser", chooser),
            ConfigError::FeatureChooserMismatch {
                class,
                path,
                chooser,
            } => m("config-feature-chooser-mismatch")
                .text("class", class)
                .text("path", path)
                .text("chooser", chooser),
            ConfigError::ImageAttribute {
                chooser,
                file,
                class,
            } => m("config-image-attribute")
                .text("chooser", chooser)
                .text("file", file)
                .text("class", class),
            ConfigError::ImageFolder { chooser, folder } => m("config-image-folder")
                .text("chooser", chooser)
                .text("folder", folder),
            ConfigError::UnknownImageLibrary { chooser, library } => {
                m("config-unknown-image-library")
                    .text("chooser", chooser)
                    .text("library", library)
                    .text("expected", ImageLibrary::Icons.name())
            }
            ConfigError::FileExtension { chooser, extension } => m("config-file-extension")
                .text("chooser", chooser)
                .text("extension", extension),
            ConfigError::DuplicateCreator { creator } => {
                m("config-duplicate-creator").text("creator", creator)
            }
            ConfigError::UnknownCreatorSet { creator, set } => m("config-unknown-creator-set")
                .text("creator", creator)
                .text("set", set),
            ConfigError::InvalidListTarget { kind, name, target } => {
                m("config-invalid-list-target")
                    .message("declaration", list_declaration(*kind, name))
                    .text("target", target)
            }
            ConfigError::UnknownListSegment {
                kind,
                name,
                segment,
                class,
            } => m("config-unknown-list-segment")
                .message("declaration", list_declaration(*kind, name))
                .text("segment", segment)
                .text("class", class),
            ConfigError::UnknownListClass { kind, name, class } => m("config-unknown-list-class")
                .message("declaration", list_declaration(*kind, name))
                .text("class", class),
            ConfigError::ClassNotInList {
                kind,
                name,
                class,
                target,
            } => m("config-class-not-in-list")
                .message("declaration", list_declaration(*kind, name))
                .text("class", class)
                .text("target", target),
            ConfigError::AbstractListClass { kind, name, class } => m("config-abstract-list-class")
                .message("declaration", list_declaration(*kind, name))
                .text("class", class),
            ConfigError::CreatorRowContent { creator, content } => m("config-creator-row-content")
                .text("creator", creator)
                .text("content", content),
            ConfigError::ListClassWithoutIdentifier { kind, name, class } => {
                m("config-list-class-without-identifier")
                    .message("declaration", list_declaration(*kind, name))
                    .text("class", class)
            }
            ConfigError::UnknownFeatureCreator {
                class,
                path,
                creator,
            } => m("config-unknown-feature-creator")
                .text("class", class)
                .text("path", path)
                .text("creator", creator),
            ConfigError::FeatureCreatorMismatch {
                class,
                path,
                creator,
            } => m("config-feature-creator-mismatch")
                .text("class", class)
                .text("path", path)
                .text("creator", creator),
            ConfigError::UnknownColumn { class, path } => m("config-unknown-column")
                .text("class", class)
                .text("path", path),
            ConfigError::EmptyColumn { class } => m("config-empty-column").text("class", class),
            ConfigError::UnknownColumnClass { class, of } => m("config-unknown-column-class")
                .text("class", class)
                .text("of", of),
            ConfigError::ColumnClassNotContainer { class, of } => {
                m("config-column-class-not-container")
                    .text("class", class)
                    .text("of", of)
            }
            ConfigError::UnknownContainerColumn { class, of, path } => {
                m("config-unknown-container-column")
                    .text("class", class)
                    .text("of", of)
                    .text("path", path)
            }
            ConfigError::DuplicateColumn { class, path } => m("config-duplicate-column")
                .text("class", class)
                .text("path", path),
            ConfigError::ColumnWidth { class, path, width } => m("config-column-width")
                .text("class", class)
                .text("path", path)
                .count("width", count(*width))
                .count("min", count(MIN_COLUMN_WIDTH))
                .count("max", count(MAX_COLUMN_WIDTH)),
            ConfigError::FormatNotDate { class, path } => m("config-format-not-date")
                .text("class", class)
                .text("path", path),
            ConfigError::NotNumber {
                class,
                path,
                option,
            } => m("config-not-number")
                .text("class", class)
                .text("path", path)
                .text("option", option),
            ConfigError::OtherQuantity { class, path, unit } => m("config-other-quantity")
                .text("class", class)
                .text("path", path)
                .text("unit", unit),
            ConfigError::UnitOfData { class, path, unit } => m("config-unit-of-data")
                .text("class", class)
                .text("path", path)
                .text("unit", unit),
            ConfigError::Decimals {
                class,
                path,
                decimals,
            } => m("config-decimals")
                .text("class", class)
                .text("path", path)
                .count("decimals", count(*decimals))
                .count("min", count(*DECIMALS.start()))
                .count("max", count(*DECIMALS.end())),
            ConfigError::InvalidPattern {
                class,
                path,
                pattern,
                error,
            } => m("config-invalid-pattern")
                .text("class", class)
                .text("path", path)
                .text("pattern", pattern)
                .message("error", error.user_message()),
            ConfigError::UnknownLabelAttribute { class, path } => {
                m("config-unknown-label-attribute")
                    .text("class", class)
                    .text("path", path)
            }
            ConfigError::BooleanLabel { class, path } => m("config-boolean-label")
                .text("class", class)
                .text("path", path),
            ConfigError::LabelPathOrText { class } => {
                m("config-label-path-or-text").text("class", class)
            }
            ConfigError::UnknownTemplateAttribute {
                class,
                key,
                lang,
                path,
            } => m("config-unknown-template-attribute")
                .text("class", class)
                .text("key", key)
                .text("lang", lang)
                .text("path", path),
            ConfigError::BooleanTemplateAttribute {
                class,
                key,
                lang,
                path,
            } => m("config-boolean-template-attribute")
                .text("class", class)
                .text("key", key)
                .text("lang", lang)
                .text("path", path),
            ConfigError::InvalidTemplate {
                class,
                key,
                lang,
                text,
            } => m("config-invalid-template")
                .text("class", class)
                .text("key", key)
                .text("lang", lang)
                .text("text", text),
            ConfigError::UnknownFeature { class, path } => m("config-unknown-feature")
                .text("class", class)
                .text("path", path),
            ConfigError::DuplicateFeature { class, path } => m("config-duplicate-feature")
                .text("class", class)
                .text("path", path),
            ConfigError::FeatureValuesType { class, path } => m("config-feature-values-type")
                .text("class", class)
                .text("path", path),
            ConfigError::InvalidFeatureValue { class, path, value } => {
                m("config-invalid-feature-value")
                    .text("class", class)
                    .text("path", path)
                    .text("value", value)
            }
            ConfigError::DuplicateFeatureValue { class, path, value } => {
                m("config-duplicate-feature-value")
                    .text("class", class)
                    .text("path", path)
                    .text("value", value)
            }
            ConfigError::DuplicateValueText { class, path, lang } => {
                m("config-duplicate-value-text")
                    .text("class", class)
                    .text("path", path)
                    .text("lang", lang)
            }
            ConfigError::Condition { class, error } => m("config-condition")
                .text("class", class)
                .text("location", &error.location)
                .message("detail", error.kind.user_message()),
            ConfigError::DuplicateIcon { icon } => m("config-duplicate-icon").text("icon", icon),
            ConfigError::UnknownIcon {
                class,
                location,
                icon,
            } => m("config-unknown-icon")
                .text("class", class)
                .text("location", location)
                .text("icon", icon),
            ConfigError::EmptyStyleName => m("config-empty-style-name"),
            ConfigError::DuplicateStyle { style } => {
                m("config-duplicate-style").text("style", style)
            }
            ConfigError::InvalidColor { style, code } => m("config-invalid-color")
                .text("style", style)
                .text("code", code),
            ConfigError::EmptyUnitName => m("config-empty-unit-name"),
            ConfigError::DuplicateQuantity { quantity } => {
                m("config-duplicate-quantity").text("quantity", quantity)
            }
            ConfigError::ReservedQuantity { quantity } => {
                m("config-reserved-quantity").text("quantity", quantity)
            }
            ConfigError::EmptyQuantity { quantity } => {
                m("config-empty-quantity").text("quantity", quantity)
            }
            ConfigError::DuplicateUnit { unit } => m("config-duplicate-unit").text("unit", unit),
            ConfigError::UnitFactor { unit } => m("config-unit-factor").text("unit", unit),
            ConfigError::UnknownUnit { unit } => m("config-unknown-unit").text("unit", unit),
            ConfigError::TwoShownUnits { quantity } => {
                m("config-two-shown-units").text("quantity", quantity)
            }
            ConfigError::UnknownStyle {
                class,
                location,
                style,
            } => m("config-unknown-style")
                .text("class", class)
                .text("location", location)
                .text("style", style),
            ConfigError::EmptyStyleSection { class, location } => m("config-empty-style-section")
                .text("class", class)
                .text("location", location),
            ConfigError::UnknownViewStyle {
                view,
                location,
                style,
            } => m("config-unknown-view-style")
                .text("view", view)
                .text("location", location)
                .text("style", style),
            ConfigError::ViewCondition { view, error } => m("config-view-condition")
                .text("view", view)
                .text("location", &error.location)
                .message("detail", error.kind.user_message()),
            ConfigError::EmptyViewStyle { view, location } => m("config-empty-view-style")
                .text("view", view)
                .text("location", location),
            ConfigError::EmptyIconSection { class } => {
                m("config-empty-icon-section").text("class", class)
            }
            ConfigError::IconImage {
                class,
                location,
                path,
            } => m("config-icon-image")
                .text("class", class)
                .text("location", location)
                .text("path", path),
            ConfigError::EmptyColumnIcon { class, path } => m("config-empty-column-icon")
                .text("class", class)
                .text("path", path),
            ConfigError::HiddenColumn { class, path } => m("config-hidden-column")
                .text("class", class)
                .text("path", path),
            ConfigError::NoShownColumn { class } => {
                m("config-no-shown-column").text("class", class)
            }
            ConfigError::UnnamedPreparedFilter { class } => {
                m("config-unnamed-prepared-filter").text("class", class)
            }
            ConfigError::DuplicatePreparedFilter { class, name } => {
                m("config-duplicate-prepared-filter")
                    .text("class", class)
                    .text("name", name)
            }
            ConfigError::SecondActiveFilter { class, name } => m("config-second-active-filter")
                .text("class", class)
                .text("name", name),
            ConfigError::UnknownTreeChild {
                class,
                path,
                segment,
                owner,
            } => m("config-unknown-tree-child")
                .text("class", class)
                .text("path", path)
                .text("segment", segment)
                .text("owner", owner),
            ConfigError::TreeChildList {
                class,
                path,
                segment,
            } => m("config-tree-child-list")
                .text("class", class)
                .text("path", path)
                .text("segment", segment),
            ConfigError::NotContainment { class, reference } => m("config-not-containment")
                .text("class", class)
                .text("reference", reference),
            ConfigError::FeatureReference { class, path } => m("config-feature-reference")
                .text("class", class)
                .text("path", path),
            ConfigError::FeatureRemovable { class, path } => m("config-feature-removable")
                .text("class", class)
                .text("path", path),
            ConfigError::FeatureList { class, path, key } => m("config-feature-list")
                .text("class", class)
                .text("path", path)
                .text("key", key),
            ConfigError::SeveralValues { class, path } => m("config-several-values")
                .text("class", class)
                .text("path", path),
            ConfigError::DuplicateTreeChild { class, path } => m("config-duplicate-tree-child")
                .text("class", class)
                .text("path", path),
            ConfigError::TreeChildClass {
                class,
                path,
                only,
                target,
            } => m("config-tree-child-class")
                .text("class", class)
                .text("path", path)
                .text("only", only)
                .text("target", target),
            ConfigError::WindowTreeChild { view, class, path } => m("config-window-tree-child")
                .text("view", view)
                .text("class", class)
                .text("path", path),
            ConfigError::UnknownSortColumn { class, path } => m("config-unknown-sort-column")
                .text("class", class)
                .text("path", path),
            ConfigError::DuplicateSort { class, path } => m("config-duplicate-sort")
                .text("class", class)
                .text("path", path),
            ConfigError::UnknownField {
                class,
                location,
                path,
            } => m("config-unknown-field")
                .text("class", class)
                .text("location", location)
                .text("path", path),
            ConfigError::ContentWidget {
                class,
                location,
                path,
            } => m("config-content-widget")
                .text("class", class)
                .text("location", location)
                .text("path", path),
            ConfigError::OtherModelFile { file } => m("config-other-model-file").text("file", file),
            ConfigError::NoTab { class, location } => m("config-no-tab")
                .text("class", class)
                .text("location", location),
            ConfigError::ContentTarget {
                class,
                location,
                path,
                widget,
                reason,
            } => {
                let message = match reason {
                    ContentRefusal::NotAList => m("config-content-not-a-list"),
                    ContentRefusal::List => m("config-content-list"),
                    ContentRefusal::NoClass => m("config-content-no-class"),
                    ContentRefusal::NotOneClass => m("config-content-not-one-class"),
                    ContentRefusal::NoColumn { content } => {
                        m("config-content-no-column").text("content", content)
                    }
                };
                (message.text("class", class))
                    .text("location", location)
                    .text("path", path)
                    .text("widget", *widget)
            }
            ConfigError::ContentToolbar {
                class,
                location,
                fault,
            } => {
                let message = match fault {
                    ToolbarFault::UnknownAction { action } => {
                        m("config-content-toolbar-unknown-action").text("action", action)
                    }
                    ToolbarFault::DuplicateAction { action } => {
                        m("config-content-toolbar-duplicate-action").text("action", action)
                    }
                    ToolbarFault::WidgetAction { action } => {
                        m("config-content-toolbar-widget-action").text("action", action)
                    }
                    ToolbarFault::EmptyMenu { label } => {
                        m("config-content-toolbar-empty-menu").text("label", label)
                    }
                    ToolbarFault::EntryOutsideMenu { entry } => {
                        m("config-content-toolbar-entry").text("entry", entry)
                    }
                };
                message.text("class", class).text("location", location)
            }
            ConfigError::ContentTreeChild {
                class,
                location,
                path,
                child,
            } => m("config-content-tree-child")
                .text("class", class)
                .text("location", location)
                .text("path", path)
                .text("child", child),
            ConfigError::ContentFill {
                class,
                location,
                path,
                fault,
            } => {
                let message = match fault {
                    FillFault::UnknownClass { class } => {
                        m("config-content-fill-unknown-class").text("added", class)
                    }
                    FillFault::ClassNotShown { class } => {
                        m("config-content-fill-class").text("added", class)
                    }
                    FillFault::Attribute { attribute } => {
                        m("config-content-fill-attribute").text("attribute", attribute)
                    }
                    FillFault::UnknownChooser { chooser } => {
                        m("config-content-fill-unknown-chooser").text("chooser", chooser)
                    }
                    FillFault::ChooserResult { chooser } => {
                        m("config-content-fill-chooser").text("chooser", chooser)
                    }
                };
                (message.text("class", class))
                    .text("location", location)
                    .text("path", path)
            }
            ConfigError::ContentColumnsBy {
                class,
                location,
                path,
                by,
            } => m("config-content-columns-by")
                .text("class", class)
                .text("location", location)
                .text("path", path)
                .text("by", by),
            ConfigError::ContentRowPer {
                class,
                location,
                path,
                fault,
            } => {
                let message = match fault {
                    RowPerFault::Reference { reference } => {
                        m("config-content-row-per").text("reference", reference)
                    }
                    RowPerFault::Ordered => m("config-content-row-per-ordered"),
                    RowPerFault::Bounded => m("config-content-row-per-bounded"),
                    RowPerFault::NotOneClass => m("config-content-row-per-class"),
                };
                (message.text("class", class))
                    .text("location", location)
                    .text("path", path)
            }
            ConfigError::UnknownPrefill {
                class,
                location,
                path,
                prefill,
                expected,
            } => m("config-unknown-prefill")
                .text("class", class)
                .text("location", location)
                .text("path", path)
                .text("prefill", prefill)
                .text("expected", expected.name()),
            ConfigError::PrefillTarget {
                class,
                location,
                path,
                prefill,
            } => m(match prefill {
                Prefill::Presentation => "config-prefill-target",
                Prefill::MenuBar => "config-prefill-target-menu-bar",
            })
            .text("class", class)
            .text("location", location)
            .text("path", path)
            .text("prefill", prefill.name()),
            ConfigError::ContentColumnsValue {
                class,
                location,
                path,
                value,
            } => m("config-content-columns-value")
                .text("class", class)
                .text("location", location)
                .text("path", path)
                .text("value", value),
            ConfigError::WidgetMismatch {
                class,
                location,
                path,
                widget,
                attr_type,
            } => m("config-widget-mismatch")
                .text("class", class)
                .text("location", location)
                .text("path", path)
                .text("widget", widget)
                .text("attr_type", attr_type),
            ConfigError::SpanOutOfGrid {
                class,
                location,
                span,
                columns,
            } => m("config-span-out-of-grid")
                .text("class", class)
                .text("location", location)
                .count("span", *span)
                .count("columns", *columns),
            ConfigError::GrowValue {
                class,
                location,
                index,
            } => m("config-grow-value")
                .text("class", class)
                .text("location", location)
                .count("number", index + 1),
            ConfigError::TextAreaRows {
                class,
                location,
                rows,
            } => m("config-text-area-rows")
                .text("class", class)
                .text("location", location)
                .count("rows", count(*rows))
                .count("min", count(*TEXT_AREA_ROWS.start()))
                .count("max", count(*TEXT_AREA_ROWS.end())),
            ConfigError::FieldPattern {
                class,
                location,
                path,
                pattern,
                error,
            } => m("config-field-pattern")
                .text("class", class)
                .text("location", location)
                .text("path", path)
                .text("pattern", pattern)
                .message("error", error.user_message()),
            ConfigError::UndeclaredLabelLanguage { lang, label } => {
                m("config-undeclared-label-language")
                    .text("lang", lang)
                    .text("label", label)
            }
            ConfigError::DuplicateLabelLanguage { label, lang } => {
                m("config-duplicate-label-language")
                    .text("label", label)
                    .text("lang", lang)
            }
            ConfigError::DuplicateText { key } => m("config-duplicate-text").text("key", key),
            ConfigError::TextKey { key } => m("config-text-key").text("key", key),
            ConfigError::DuplicateAction { id } => m("config-duplicate-action").text("id", id),
            ConfigError::UnknownActionClass { action, class } => m("config-unknown-action-class")
                .text("action", action)
                .text("class", class),
            ConfigError::UnknownActionSource { action, source } => {
                m("config-unknown-action-source")
                    .text("action", action)
                    .text("source", source)
            }
            ConfigError::UnknownActionWindow { action, window } => {
                m("config-unknown-action-window")
                    .text("action", action)
                    .text("window", window)
            }
            ConfigError::ActionSourceNotFile { action, source } => {
                m("config-action-source-not-file")
                    .text("action", action)
                    .text("source", source)
            }
            ConfigError::ModelImportsOf { source, of } => m("config-model-imports-of")
                .text("source", source)
                .text("of", of),
            ConfigError::ModelImportsTarget { source, target } => m("config-model-imports-target")
                .text("source", source)
                .text("target", target),
            ConfigError::UnknownActionReference {
                action,
                class,
                reference,
            } => m("config-unknown-action-reference")
                .text("action", action)
                .text("class", class)
                .text("reference", reference),
            ConfigError::AbstractActionClass { action, class } => m("config-abstract-action-class")
                .text("action", action)
                .text("class", class),
            ConfigError::ActionClassMismatch {
                action,
                class,
                reference,
            } => m("config-action-class-mismatch")
                .text("action", action)
                .text("class", class)
                .text("reference", reference),
            ConfigError::InvalidShortcut { action, shortcut } => m("config-invalid-shortcut")
                .text("action", action)
                .text("shortcut", shortcut),
            ConfigError::WindowShortcutTaken { shortcut, actions } => {
                m("config-window-shortcut-taken")
                    .text("shortcut", shortcut)
                    .list("actions", actions)
            }
            ConfigError::UnknownAction { view, action } => m("config-unknown-action")
                .text("view", view)
                .text("action", action),
            ConfigError::DuplicateWidgetAction { view, action } => {
                m("config-duplicate-widget-action")
                    .text("view", view)
                    .text("action", action)
            }
            ConfigError::EmptyMenu { view, label } => m("config-empty-menu")
                .text("view", view)
                .text("label", label),
            ConfigError::EntryOutsideMenu { view, entry } => m("config-entry-outside-menu")
                .text("view", view)
                .text("entry", entry),
            ConfigError::MenuBarUnknownAction { action } => {
                m("config-menu-bar-unknown-action").text("action", action)
            }
            ConfigError::MenuBarDuplicateAction { action } => {
                m("config-menu-bar-duplicate-action").text("action", action)
            }
            ConfigError::MenuBarEmptyMenu { label } => {
                m("config-menu-bar-empty-menu").text("label", label)
            }
            ConfigError::MenuBarNotMenu { entry } => {
                m("config-menu-bar-not-menu").text("entry", *entry)
            }
            ConfigError::MenuBarWidgetAction { action } => {
                m("config-menu-bar-widget-action").text("action", action)
            }
            ConfigError::TableActionMismatch { view, action } => m("config-table-action-mismatch")
                .text("view", view)
                .text("action", action),
            ConfigError::TreeActionHidden { view, action } => m("config-tree-action-hidden")
                .text("view", view)
                .text("action", action),
            ConfigError::TreeExport { view, action } => m("config-tree-export")
                .text("view", view)
                .text("action", action),
            ConfigError::DuplicateShortcut { view, shortcut } => m("config-duplicate-shortcut")
                .text("view", view)
                .text("shortcut", shortcut),
        }
    }
}

/// The chooser or the creator `name` whose list is wrong, nested in the message of its error.
fn list_declaration(kind: DeclarationKind, name: &str) -> UserMessage {
    UserMessage::new("config-list-declaration")
        .text("kind", kind.name())
        .text("name", name)
}

impl ToUserMessage for ConfigWarning {
    fn user_message(&self) -> UserMessage {
        match self {
            ConfigWarning::UnknownElementLabel {
                element,
                class: None,
            } => UserMessage::new("config-unknown-element-label").text("element", element),
            ConfigWarning::UnknownElementLabel {
                element,
                class: Some(class),
            } => UserMessage::new("config-unknown-element-label-of-class")
                .text("element", element)
                .text("class", class),
            ConfigWarning::AmbiguousElementLabel { name, candidates } => {
                UserMessage::new("config-ambiguous-element-label")
                    .text("name", name)
                    .list("candidates", candidates)
            }
            ConfigWarning::DuplicateElementLabel { element } => {
                UserMessage::new("config-duplicate-element-label").text("element", element)
            }
            ConfigWarning::UnusedText { key } => {
                UserMessage::new("config-unused-text").text("key", key)
            }
            ConfigWarning::ChannelWithoutSender { channel } => {
                UserMessage::new("config-channel-without-sender").text("channel", channel)
            }
            ConfigWarning::UnusedChannel { channel } => {
                UserMessage::new("config-unused-channel").text("channel", channel)
            }
            ConfigWarning::UnusedIcon { icon } => {
                UserMessage::new("config-unused-icon").text("icon", icon)
            }
            ConfigWarning::UnusedStyle { style } => {
                UserMessage::new("config-unused-style").text("style", style)
            }
            ConfigWarning::WindowNeverOpened { window } => {
                UserMessage::new("config-window-never-opened").text("window", window)
            }
        }
    }
}

impl ToUserMessage for PatternError {
    fn user_message(&self) -> UserMessage {
        match self {
            PatternError::UnknownField(run) => {
                UserMessage::new("pattern-unknown-field").text("run", run)
            }
            PatternError::UnclosedQuote => UserMessage::new("pattern-unclosed-quote"),
            PatternError::TimeInDate(run) => {
                UserMessage::new("pattern-time-in-date").text("run", run)
            }
        }
    }
}

/// One example of each error and warning of `app.json`, for the tests of the catalogs in
/// ortelia-presentation (feature `test-support`). A variant added to `ConfigError` or
/// `ConfigWarning` must get its example here, next to its message in `config.ftl`.
#[cfg(any(test, feature = "test-support"))]
pub fn samples() -> Vec<UserMessage> {
    let s = |text: &str| text.to_owned();
    let (class, path, location) = (s("Personne"), s("nom"), s("form.elements[0]"));
    let prefill_target = |prefill: Prefill| ConfigError::PrefillTarget {
        class: s("Personne"),
        location: s("form.elements[0]"),
        path: s("adresse"),
        prefill,
    };
    let errors = [
        ConfigError::Version { found: s("0.7") },
        ConfigError::OtherModelFile {
            file: s("autre.model.json"),
        },
        ConfigError::NoModel {
            kind: crate::DeclarationKind::Source,
            name: s("personnes"),
        },
        ConfigError::NoRoot {
            kind: crate::DeclarationKind::View,
            name: s("personnes"),
        },
        ConfigError::UnknownRoot { class: s("Racin") },
        ConfigError::AmbiguousClass {
            class: s("Personne"),
            candidates: vec![s("annuaire.Personne"), s("rh.Personne")],
        },
        ConfigError::AbstractRoot { class: s("Base") },
        ConfigError::InvalidTarget {
            source: s("personnes"),
            target: s("annuaire"),
        },
        ConfigError::UnknownSegment {
            source: s("personnes"),
            segment: s("annuair"),
            class: s("Racine"),
        },
        ConfigError::ListTraversed {
            source: s("personnes"),
            segment: s("annuaires"),
            class: s("Racine"),
        },
        ConfigError::AbstractTraversed {
            source: s("personnes"),
            segment: s("annuaire"),
            class: s("Base"),
        },
        ConfigError::DuplicateSource { id: s("personnes") },
        ConfigError::SourceConflict {
            first: s("a"),
            second: s("b"),
        },
        ConfigError::NoLanguage,
        ConfigError::DuplicateLanguage { lang: s("fr") },
        ConfigError::WindowSize {
            key: "width",
            value: 100,
        },
        ConfigError::InvalidData {
            view: s("personnes"),
            data: s("annuaire"),
        },
        ConfigError::UnknownDataSegment {
            view: s("personnes"),
            segment: s("annuair"),
            class: s("Racine"),
        },
        ConfigError::DataListTraversed {
            view: s("personnes"),
            segment: s("annuaires"),
            class: s("Racine"),
        },
        ConfigError::DataNotList {
            view: s("personnes"),
            segment: s("annuaire"),
        },
        ConfigError::UnknownWidgetClass {
            view: s("proprietes"),
            class: s("Persone"),
        },
        ConfigError::TreeDataList {
            view: s("arbre"),
            segment: s("personnes"),
        },
        ConfigError::ChartSeriesCount {
            view: s("courbe"),
            count: 2,
        },
        ConfigError::ChartClass {
            view: s("courbe"),
            class: s("Station"),
            list: s("Mesure"),
        },
        ConfigError::UnknownChartAttribute {
            view: s("courbe"),
            class: s("Mesure"),
            attribute: s("valeur"),
        },
        ConfigError::ChartTime {
            view: s("courbe"),
            attribute: s("cause"),
        },
        ConfigError::ChartNumber {
            view: s("courbe"),
            attribute: s("qualite"),
        },
        ConfigError::ChartList {
            view: s("courbe"),
            attribute: s("seuils"),
        },
        ConfigError::ThresholdClass {
            view: s("courbe"),
            class: s("ZoneAlerte"),
            list: s("Mesure"),
        },
        ConfigError::ThresholdWithoutUnit { view: s("courbe") },
        ConfigError::UnknownThresholdUnit {
            view: s("courbe"),
            unit: s("celsius"),
        },
        ConfigError::OtherThresholdUnit {
            view: s("courbe"),
            unit: s("m/s"),
        },
        ConfigError::ExpandLevels {
            view: s("arbre"),
            value: 11,
        },
        ConfigError::UnknownDocument {
            view: s("problemes"),
            document: s("ortelia:sources"),
        },
        ConfigError::ProblemsTableKey {
            view: s("problemes"),
            key: s("receive"),
        },
        ConfigError::KeyWithoutReceive {
            view: s("arbre"),
            key: s("followSelection"),
        },
        ConfigError::DuplicateChannel {
            channel: s("personne"),
        },
        ConfigError::UnknownChannel {
            view: s("proprietes"),
            channel: s("persone"),
        },
        ConfigError::DuplicateReceive {
            view: s("proprietes"),
            channel: s("personne"),
        },
        ConfigError::TabStackChildren {
            stack: s("fiches"),
            count: 1,
        },
        ConfigError::SplitChildren {
            split: s("principal"),
            count: 1,
        },
        ConfigError::Weight {
            id: s("proprietes"),
        },
        ConfigError::SecondaryWindowSize {
            window: s("fiches"),
            key: "width",
            value: 50,
        },
        ConfigError::DuplicateWindow { id: s("fiches") },
        ConfigError::DuplicateContentId { id: s("principal") },
        ConfigError::UnknownPresentationClass {
            class: s("Persone"),
        },
        ConfigError::DuplicatePresentation {
            class: class.clone(),
        },
        ConfigError::InSet {
            set: s("compact"),
            error: Box::new(ConfigError::DuplicatePresentation {
                class: class.clone(),
            }),
        },
        ConfigError::DuplicatePresentationSet { set: s("compact") },
        ConfigError::UnknownParentSet {
            set: s("compact"),
            parent: s("court"),
        },
        ConfigError::PresentationSetCycle {
            sets: vec![s("a"), s("b"), s("a")],
        },
        ConfigError::UnknownWidgetSet {
            view: s("proprietes"),
            set: s("compact"),
        },
        ConfigError::DuplicateChooser {
            chooser: s("classe"),
        },
        ConfigError::UnknownChooserSet {
            chooser: s("classe"),
            set: s("compact"),
        },
        ConfigError::InvalidChooserSource {
            chooser: s("chemin"),
            source: s("../.."),
        },
        ConfigError::ChooserStart {
            chooser: s("chemin"),
        },
        ConfigError::UnknownOriginClass {
            chooser: s("chemin"),
            class: s("Presentatio"),
        },
        ConfigError::DuplicateOrigin {
            chooser: s("chemin"),
            class: s("Presentation"),
        },
        ConfigError::UnknownChooserSourceSegment {
            chooser: s("chemin"),
            segment: s("modele"),
            class: s("Workspace"),
        },
        ConfigError::ChooserSourceList {
            chooser: s("chemin"),
            segment: s("personnes"),
        },
        ConfigError::NoSelectableClass {
            chooser: s("classe"),
        },
        ConfigError::UnknownSelectableClass {
            chooser: s("chemin"),
            class: s("Atribute"),
        },
        ConfigError::ChooserCondition {
            chooser: s("chemin"),
            class: s("Attribute"),
            error: Box::new(ortelia_model::condition::ConditionError {
                location: s("selectable[0].when"),
                kind: ortelia_model::condition::ConditionErrorKind::UnknownSegment {
                    path: s("containment"),
                    segment: s("containment"),
                    class: s("Attribute"),
                },
            }),
        },
        ConfigError::UnknownFeatureChooser {
            class: s("Compare"),
            path: s("path"),
            chooser: s("chemin"),
        },
        ConfigError::FeatureChooserMismatch {
            class: s("Class"),
            path: s("superClass"),
            chooser: s("chemin-attribut"),
        },
        ConfigError::ImageAttribute {
            chooser: s("icone"),
            file: s("fichier"),
            class: s("Icon"),
        },
        ConfigError::ImageFolder {
            chooser: s("icone"),
            folder: s("../icons"),
        },
        ConfigError::UnknownImageLibrary {
            chooser: s("icone"),
            library: s("ortelia:photos"),
        },
        ConfigError::FileExtension {
            chooser: s("fichier"),
            extension: s(".json"),
        },
        ConfigError::DuplicateCreator {
            creator: s("texte"),
        },
        ConfigError::UnknownCreatorSet {
            creator: s("texte"),
            set: s("creation"),
        },
        ConfigError::InvalidListTarget {
            kind: crate::DeclarationKind::Creator,
            name: s("texte"),
            target: s("/annuaire"),
        },
        ConfigError::UnknownListSegment {
            kind: crate::DeclarationKind::Creator,
            name: s("texte"),
            segment: s("textes"),
            class: s("Annuaire"),
        },
        ConfigError::UnknownListClass {
            kind: crate::DeclarationKind::Chooser,
            name: s("icone"),
            class: s("Icone"),
        },
        ConfigError::ClassNotInList {
            kind: crate::DeclarationKind::Creator,
            name: s("texte"),
            class: s("Annuaire"),
            target: s("/annuaire/personnes"),
        },
        ConfigError::AbstractListClass {
            kind: crate::DeclarationKind::Creator,
            name: s("texte"),
            class: s("Label"),
        },
        ConfigError::CreatorRowContent {
            creator: s("texte"),
            content: s("TextLabel.texts"),
        },
        ConfigError::ListClassWithoutIdentifier {
            kind: crate::DeclarationKind::Creator,
            name: s("texte"),
            class: s("Texte"),
        },
        ConfigError::UnknownFeatureCreator {
            class: s("Create"),
            path: s("label"),
            creator: s("texte"),
        },
        ConfigError::FeatureCreatorMismatch {
            class: s("Class"),
            path: s("superClass"),
            creator: s("texte"),
        },
        ConfigError::UnknownColumn {
            class: class.clone(),
            path: s("nm"),
        },
        ConfigError::EmptyColumn {
            class: class.clone(),
        },
        ConfigError::UnknownColumnClass {
            class: class.clone(),
            of: s("Services"),
        },
        ConfigError::ColumnClassNotContainer {
            class: class.clone(),
            of: s("Service"),
        },
        ConfigError::UnknownContainerColumn {
            class: class.clone(),
            of: s("Service"),
            path: s("nm"),
        },
        ConfigError::DuplicateColumn {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::ColumnWidth {
            class: class.clone(),
            path: path.clone(),
            width: 5,
        },
        ConfigError::FormatNotDate {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::NotNumber {
            class: class.clone(),
            path: path.clone(),
            option: s("decimals"),
        },
        ConfigError::OtherQuantity {
            class: class.clone(),
            path: s("taille"),
            unit: s("K"),
        },
        ConfigError::UnitOfData {
            class: class.clone(),
            path: s("taille"),
            unit: s("K"),
        },
        ConfigError::Decimals {
            class: class.clone(),
            path: s("taille"),
            decimals: 11,
        },
        ConfigError::InvalidPattern {
            class: class.clone(),
            path: s("date_naissance"),
            pattern: s("dd/MM/yyyy Q"),
            error: PatternError::UnknownField(s("Q")),
        },
        ConfigError::UnknownLabelAttribute {
            class: class.clone(),
            path: s("nmo"),
        },
        ConfigError::BooleanLabel {
            class: class.clone(),
            path: s("contact_autorise"),
        },
        ConfigError::LabelPathOrText {
            class: class.clone(),
        },
        ConfigError::UnknownTemplateAttribute {
            class: class.clone(),
            key: s("libelle.personne"),
            lang: s("en"),
            path: s("first"),
        },
        ConfigError::BooleanTemplateAttribute {
            class: class.clone(),
            key: s("libelle.personne"),
            lang: s("fr"),
            path: s("contact_autorise"),
        },
        ConfigError::InvalidTemplate {
            class: class.clone(),
            key: s("libelle.personne"),
            lang: s("fr"),
            text: s("{nom"),
        },
        ConfigError::UnknownFeature {
            class: class.clone(),
            path: s("prenon"),
        },
        ConfigError::DuplicateFeature {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::FeatureValuesType {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::InvalidFeatureValue {
            class: class.clone(),
            path: s("nombre_enfants"),
            value: s("zéro"),
        },
        ConfigError::DuplicateFeatureValue {
            class: class.clone(),
            path: s("nombre_enfants"),
            value: s("0"),
        },
        ConfigError::DuplicateValueText {
            class: class.clone(),
            path: s("nombre_enfants"),
            lang: s("fr"),
        },
        ConfigError::Condition {
            class: s("Feature"),
            error: ortelia_model::condition::ConditionError {
                location: s("icon.decorations[0].when"),
                kind: ortelia_model::condition::ConditionErrorKind::UnknownSegment {
                    path: s("upperBond"),
                    segment: s("upperBond"),
                    class: s("Feature"),
                },
            },
        },
        ConfigError::DuplicateIcon {
            icon: s("personne"),
        },
        ConfigError::UnknownIcon {
            class: class.clone(),
            location: s("icon.default"),
            icon: s("persone"),
        },
        ConfigError::EmptyIconSection {
            class: class.clone(),
        },
        ConfigError::EmptyStyleName,
        ConfigError::DuplicateStyle { style: s("alerte") },
        ConfigError::EmptyUnitName,
        ConfigError::DuplicateQuantity {
            quantity: s("vitesse"),
        },
        ConfigError::ReservedQuantity {
            quantity: s("coordinate"),
        },
        ConfigError::EmptyQuantity {
            quantity: s("vitesse"),
        },
        ConfigError::DuplicateUnit { unit: s("km") },
        ConfigError::UnitFactor { unit: s("ft") },
        ConfigError::UnknownUnit { unit: s("ft") },
        ConfigError::TwoShownUnits {
            quantity: s("distance"),
        },
        ConfigError::InvalidColor {
            style: s("alerte"),
            code: s("red"),
        },
        ConfigError::UnknownStyle {
            class: s("Personne"),
            location: s("style.default"),
            style: s("alert"),
        },
        ConfigError::EmptyStyleSection {
            class: s("Personne"),
            location: s("style"),
        },
        ConfigError::UnknownViewStyle {
            view: s("courbe"),
            location: s("thresholds[0].style"),
            style: s("gele"),
        },
        ConfigError::ViewCondition {
            view: s("courbe"),
            error: Box::new(ortelia_model::condition::ConditionError {
                location: s("series[0].style.rules[0].when"),
                kind: ortelia_model::condition::ConditionErrorKind::UnknownSegment {
                    path: s("fiabilite"),
                    segment: s("fiabilite"),
                    class: s("Releve"),
                },
            }),
        },
        ConfigError::EmptyViewStyle {
            view: s("courbe"),
            location: s("series[0].style"),
        },
        ConfigError::IconImage {
            class: class.clone(),
            location: s("icon.image"),
            path: s("photo"),
        },
        ConfigError::EmptyColumnIcon {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::HiddenColumn {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::NoShownColumn {
            class: class.clone(),
        },
        ConfigError::UnnamedPreparedFilter {
            class: class.clone(),
        },
        ConfigError::DuplicatePreparedFilter {
            class: class.clone(),
            name: s("maries"),
        },
        ConfigError::SecondActiveFilter {
            class: class.clone(),
            name: s("maries"),
        },
        ConfigError::UnknownTreeChild {
            class: s("Racine"),
            path: s("annuaire.personne"),
            segment: s("personne"),
            owner: s("Annuaire"),
        },
        ConfigError::TreeChildList {
            class: s("Racine"),
            path: s("annuaire.personnes.nom"),
            segment: s("personnes"),
        },
        ConfigError::DuplicateTreeChild {
            class: s("Annuaire"),
            path: s("personnes"),
        },
        ConfigError::TreeChildClass {
            class: s("Labels"),
            path: s("items"),
            only: s("Icon"),
            target: s("Label"),
        },
        ConfigError::WindowTreeChild {
            view: s("arbre"),
            class: s("Class"),
            path: s("superClass"),
        },
        ConfigError::NotContainment {
            class: s("Class"),
            reference: s("superClass"),
        },
        ConfigError::FeatureReference {
            class: s("Class"),
            path: s("superClass"),
        },
        ConfigError::FeatureRemovable {
            class: s("Personne"),
            path: s("nom"),
        },
        ConfigError::FeatureList {
            class: s("Station"),
            path: s("tags"),
            key: s("chooser"),
        },
        ConfigError::SeveralValues {
            class: s("Station"),
            path: s("tags"),
        },
        ConfigError::UnknownSortColumn {
            class: class.clone(),
            path: s("age"),
        },
        ConfigError::DuplicateSort {
            class: class.clone(),
            path: path.clone(),
        },
        ConfigError::UnknownField {
            class: class.clone(),
            location: location.clone(),
            path: s("nm"),
        },
        ConfigError::ContentWidget {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
        },
        ConfigError::ContentTarget {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            widget: "ContentTable",
            reason: ContentRefusal::NotAList,
        },
        ConfigError::ContentTarget {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            widget: "ContentForm",
            reason: ContentRefusal::List,
        },
        ConfigError::NoTab {
            class: class.clone(),
            location: location.clone(),
        },
        ConfigError::ContentTarget {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            widget: "ContentTable",
            reason: ContentRefusal::NoClass,
        },
        ConfigError::ContentTarget {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            widget: "ContentColumns",
            reason: ContentRefusal::NotOneClass,
        },
        ConfigError::ContentTarget {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            widget: "ContentTable",
            reason: ContentRefusal::NoColumn {
                content: s("Personne.adresses"),
            },
        },
        ConfigError::ContentToolbar {
            class: class.clone(),
            location: location.clone(),
            fault: ToolbarFault::UnknownAction { action: s("suppr") },
        },
        ConfigError::ContentToolbar {
            class: class.clone(),
            location: location.clone(),
            fault: ToolbarFault::DuplicateAction { action: s("suppr") },
        },
        ConfigError::ContentToolbar {
            class: class.clone(),
            location: location.clone(),
            fault: ToolbarFault::WidgetAction { action: s("suppr") },
        },
        ConfigError::ContentToolbar {
            class: class.clone(),
            location: location.clone(),
            fault: ToolbarFault::EmptyMenu { label: s("plus") },
        },
        ConfigError::ContentToolbar {
            class: class.clone(),
            location: location.clone(),
            fault: ToolbarFault::EntryOutsideMenu { entry: "Languages" },
        },
        ConfigError::ContentTreeChild {
            class: class.clone(),
            location: location.clone(),
            path: s("elements"),
            child: s("Groupe.titre"),
        },
        ConfigError::ContentFill {
            class: class.clone(),
            location: location.clone(),
            path: s("elements"),
            fault: FillFault::UnknownClass { class: s("Champ") },
        },
        ConfigError::ContentFill {
            class: class.clone(),
            location: location.clone(),
            path: s("elements"),
            fault: FillFault::ClassNotShown { class: s("Champ") },
        },
        ConfigError::ContentFill {
            class: class.clone(),
            location: location.clone(),
            path: s("elements"),
            fault: FillFault::Attribute {
                attribute: s("Champ.rang"),
            },
        },
        ConfigError::ContentFill {
            class: class.clone(),
            location: location.clone(),
            path: s("elements"),
            fault: FillFault::UnknownChooser {
                chooser: s("propriete"),
            },
        },
        ConfigError::ContentFill {
            class: class.clone(),
            location: location.clone(),
            path: s("elements"),
            fault: FillFault::ChooserResult {
                chooser: s("classe"),
            },
        },
        ConfigError::ContentColumnsBy {
            class: class.clone(),
            location: location.clone(),
            path: s("textes"),
            by: s("Texte.texte"),
        },
        ConfigError::ContentRowPer {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            fault: RowPerFault::Reference {
                reference: s("Personne.ville"),
            },
        },
        ConfigError::ContentRowPer {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            fault: RowPerFault::Ordered,
        },
        ConfigError::ContentRowPer {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            fault: RowPerFault::Bounded,
        },
        ConfigError::ContentRowPer {
            class: class.clone(),
            location: location.clone(),
            path: s("personnes"),
            fault: RowPerFault::NotOneClass,
        },
        ConfigError::UnknownPrefill {
            class: class.clone(),
            location: location.clone(),
            path: s("adresse"),
            prefill: s("ortelia:autre"),
            expected: Prefill::Presentation,
        },
        prefill_target(Prefill::Presentation),
        prefill_target(Prefill::MenuBar),
        ConfigError::ContentColumnsValue {
            class: class.clone(),
            location: location.clone(),
            path: s("textes"),
            value: s("Texte.text"),
        },
        ConfigError::WidgetMismatch {
            class: class.clone(),
            location: location.clone(),
            path: path.clone(),
            widget: "CheckBox",
            attr_type: s("String"),
        },
        ConfigError::SpanOutOfGrid {
            class: class.clone(),
            location: location.clone(),
            span: 3,
            columns: 2,
        },
        ConfigError::GrowValue {
            class: class.clone(),
            location: location.clone(),
            index: 0,
        },
        ConfigError::TextAreaRows {
            class: class.clone(),
            location: location.clone(),
            rows: 0,
        },
        ConfigError::FieldPattern {
            class: class.clone(),
            location,
            path: s("date_naissance"),
            pattern: s("dd/MM/yyyy 'à"),
            error: Box::new(PatternError::UnclosedQuote),
        },
        ConfigError::UndeclaredLabelLanguage {
            lang: s("de"),
            label: s("Personne.nom"),
        },
        ConfigError::DuplicateLabelLanguage {
            label: s("Personne.nom"),
            lang: s("fr"),
        },
        ConfigError::DuplicateText {
            key: s("annuaire-titre"),
        },
        ConfigError::TextKey {
            key: s("menu.fichier"),
        },
        ConfigError::DuplicateAction {
            id: s("supprimer-personne"),
        },
        ConfigError::UnknownActionClass {
            action: s("ajouter-personne"),
            class: s("Anuaire"),
        },
        ConfigError::UnknownActionSource {
            action: s("ouvrir-modele"),
            source: s("modeles"),
        },
        ConfigError::UnknownActionWindow {
            action: s("ouvrir-fiches"),
            window: s("fiche"),
        },
        ConfigError::ActionSourceNotFile {
            action: s("recharger-modele"),
            source: s("modeles-importes"),
        },
        ConfigError::ModelImportsOf {
            source: s("modeles-importes"),
            of: s("types-de-base"),
        },
        ConfigError::ModelImportsTarget {
            source: s("modeles-importes"),
            target: s("/model"),
        },
        ConfigError::UnknownActionReference {
            action: s("a"),
            class: s("Personne"),
            reference: s("nom"),
        },
        ConfigError::AbstractActionClass {
            action: s("a"),
            class: s("Capteur"),
        },
        ConfigError::ActionClassMismatch {
            action: s("ajouter-personne"),
            class: s("Annuaire"),
            reference: s("personnes"),
        },
        ConfigError::InvalidShortcut {
            action: s("supprimer-personne"),
            shortcut: s("Suppr"),
        },
        ConfigError::WindowShortcutTaken {
            shortcut: s("Ctrl+S"),
            actions: vec![s("enregistrer"), s("ajouter-personne")],
        },
        ConfigError::UnknownAction {
            view: s("personnes"),
            action: s("ajouter-personnes"),
        },
        ConfigError::DuplicateWidgetAction {
            view: s("arbre"),
            action: s("supprimer-personne"),
        },
        ConfigError::EmptyMenu {
            view: s("personnes"),
            label: s("menu.plus"),
        },
        ConfigError::EntryOutsideMenu {
            view: s("arbre"),
            entry: "Languages",
        },
        ConfigError::MenuBarUnknownAction {
            action: s("enregistrer"),
        },
        ConfigError::MenuBarDuplicateAction {
            action: s("quitter"),
        },
        ConfigError::MenuBarEmptyMenu {
            label: s("menu.fichier"),
        },
        ConfigError::MenuBarNotMenu { entry: "Item" },
        ConfigError::MenuBarWidgetAction {
            action: s("supprimer-personne"),
        },
        ConfigError::TableActionMismatch {
            view: s("personnes"),
            action: s("d"),
        },
        ConfigError::TreeActionHidden {
            view: s("arbre"),
            action: s("ajouter-personne"),
        },
        ConfigError::TreeExport {
            view: s("arbre"),
            action: s("exporter"),
        },
        ConfigError::DuplicateShortcut {
            view: s("personnes"),
            shortcut: s("Delete"),
        },
    ];
    let warnings = [
        ConfigWarning::UnknownElementLabel {
            element: s("Persone"),
            class: None,
        },
        ConfigWarning::UnknownElementLabel {
            element: s("Personne.nom"),
            class: Some(s("Annuaire")),
        },
        ConfigWarning::AmbiguousElementLabel {
            name: s("Personne.nom"),
            candidates: vec![s("annuaire.Personne.nom"), s("rh.Personne.nom")],
        },
        ConfigWarning::DuplicateElementLabel {
            element: s("Personne.nom"),
        },
        ConfigWarning::UnusedText {
            key: s("annuaire-ttire"),
        },
        ConfigWarning::ChannelWithoutSender {
            channel: s("personne"),
        },
        ConfigWarning::UnusedChannel {
            channel: s("personne"),
        },
        ConfigWarning::UnusedIcon { icon: s("station") },
        ConfigWarning::UnusedStyle { style: s("alerte") },
        ConfigWarning::WindowNeverOpened {
            window: s("fiches"),
        },
    ];
    let mut samples: Vec<UserMessage> = errors.iter().map(ToUserMessage::user_message).collect();
    samples.extend(warnings.iter().map(ToUserMessage::user_message));
    // The third error of a pattern, nested as the others are.
    samples.push(
        ConfigError::InvalidPattern {
            class,
            path: s("date_naissance"),
            pattern: s("dd/MM/yyyy HH"),
            error: PatternError::TimeInDate(s("HH")),
        }
        .user_message(),
    );
    samples
}
