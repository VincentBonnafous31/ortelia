//! The errors and the warnings of the check of `app.json`.

mod display;

use std::fmt;

use ortelia_model::condition::ConditionError;
use ortelia_model::json_error::JsonError;

use crate::form::{ContentRefusal, FillFault, Prefill, RowPerFault, ToolbarFault};
use crate::pattern::PatternError;

/// The kind of a declaration of `app.json` that needs a model or a root object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclarationKind {
    Source,
    Presentation,
    Chooser,
    Creator,
    Action,
    View,
}

impl fmt::Display for DeclarationKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl DeclarationKind {
    /// Its name: in the log, and the value that its translated messages select on.
    pub fn name(self) -> &'static str {
        match self {
            DeclarationKind::Source => "source",
            DeclarationKind::Presentation => "presentation",
            DeclarationKind::Chooser => "chooser",
            DeclarationKind::Creator => "creator",
            DeclarationKind::Action => "action",
            DeclarationKind::View => "view",
        }
    }
}

/// An error of `app.json`: when reading it, or when checking it against its model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// The file is not valid JSON, or does not have the expected keys and types.
    Syntax(JsonError),
    /// `formatVersion` is not the version this version of Ortelia reads.
    Version { found: String },
    /// A declaration needs a model, and `app.json` declares none. `name`: its identifier, or the
    /// class of a presentation.
    NoModel { kind: DeclarationKind, name: String },
    /// A declaration needs a root object, and `app.json` declares no class for it.
    NoRoot { kind: DeclarationKind, name: String },
    /// `model.root` names no class of the model.
    UnknownRoot { class: String },
    /// A class name of the file (the root, a presentation, a form, an action, a chooser) fits
    /// several classes of the model (see [`ortelia_model::naming`]): `candidates`, their full
    /// names, sorted.
    AmbiguousClass {
        class: String,
        candidates: Vec<String>,
    },
    /// `model.root` names an abstract class.
    AbstractRoot { class: String },
    /// A target is not `/` nor a path `/r1/…/rn` of names.
    InvalidTarget { source: String, target: String },
    /// A segment of a target names no containment reference of the class reached.
    UnknownSegment {
        source: String,
        segment: String,
        class: String,
    },
    /// An intermediate segment of a target is a list, which cannot be traversed.
    ListTraversed {
        source: String,
        segment: String,
        class: String,
    },
    /// An intermediate segment of a target has an abstract type: the object to create there
    /// would have no class.
    AbstractTraversed {
        source: String,
        segment: String,
        class: String,
    },
    /// Two sources have the same identifier.
    DuplicateSource { id: String },
    /// Two sources fill the same branch, or one fills a branch inside the other's.
    SourceConflict { first: String, second: String },
    /// `languages` is empty.
    NoLanguage,
    /// A language is declared twice in `languages`.
    DuplicateLanguage { lang: String },
    /// The width or the height of the window is out of its range.
    WindowSize { key: &'static str, value: u32 },
    /// The data of a view is not a path `/r1/…/rn` of names.
    InvalidData { view: String, data: String },
    /// A segment of the data of a view names no containment reference of the class reached.
    UnknownDataSegment {
        view: String,
        segment: String,
        class: String,
    },
    /// An intermediate segment of the data of a view is a list.
    DataListTraversed {
        view: String,
        segment: String,
        class: String,
    },
    /// The last segment of the data of a view is not a list.
    DataNotList { view: String, segment: String },
    /// A form view, or the data of a table, names no class of the model.
    UnknownWidgetClass { view: String, class: String },
    /// The data of a tree view ends with a list: a tree starts from a single object.
    TreeDataList { view: String, segment: String },
    /// The number of levels a tree unfolds is out of its range.
    ExpandLevels { view: String, value: u32 },
    /// The widget of a table names a document that is not `ortelia:problems`.
    UnknownDocument { view: String, document: String },
    /// A table of the document of the problems has a key it does not accept: `from`, `receive`,
    /// `followSelection`, `toolbar`, `contextMenu` or `presentations`.
    ProblemsTableKey { view: String, key: String },
    /// A widget declares `key`, about the selection received, but receives no channel: a button
    /// "Follow selection" would do nothing, and a table would never have data.
    KeyWithoutReceive { view: String, key: String },
    /// A chart has no series, or several.
    ChartSeriesCount { view: String, count: usize },
    /// A series or a gap of a chart names a class whose objects are not in its list, of the class
    /// `list`.
    ChartClass {
        view: String,
        class: String,
        list: String,
    },
    /// A series or a gap of a chart names an attribute that its class does not have.
    UnknownChartAttribute {
        view: String,
        class: String,
        attribute: String,
    },
    /// An attribute that places the objects of a chart in time is neither a `Date` nor a
    /// `DateTime`.
    ChartTime { view: String, attribute: String },
    /// The attribute of the values of a chart is neither an `Int` nor a `Float`.
    ChartNumber { view: String, attribute: String },
    /// An attribute read by a chart has several values.
    ChartList { view: String, attribute: String },
    /// A threshold of a chart is read in an object of a class that cannot contain those of the list,
    /// of the class `list`.
    ThresholdClass {
        view: String,
        class: String,
        list: String,
    },
    /// A fixed threshold of a chart has no unit, and that of the values is read in the data.
    ThresholdWithoutUnit { view: String },
    /// A fixed threshold of a chart has a unit that neither Ortelia nor the application knows.
    UnknownThresholdUnit { view: String, unit: String },
    /// The unit of a threshold of a chart does not measure the quantity of the values.
    OtherThresholdUnit { view: String, unit: String },
    /// Two channels have the same identifier.
    DuplicateChannel { channel: String },
    /// The widget of a view names a channel not declared in `channels`.
    UnknownChannel { view: String, channel: String },
    /// The widget of a view receives a channel twice.
    DuplicateReceive { view: String, channel: String },
    /// A split has fewer than two children.
    SplitChildren { split: String, count: usize },
    /// A tab stack has fewer than two children.
    TabStackChildren { stack: String, count: usize },
    /// The weight of the view or of the split `id` is not a finite number strictly positive.
    Weight { id: String },
    /// The width or the height of the secondary window `window` is out of range.
    SecondaryWindowSize {
        window: String,
        key: &'static str,
        value: u32,
    },
    /// Two secondary windows have the same identifier.
    DuplicateWindow { id: String },
    /// Two views, splits or tab stacks have the same identifier, in one window or in two.
    DuplicateContentId { id: String },
    /// A presentation names no class of the model.
    UnknownPresentationClass { class: String },
    /// Two presentations name the same class.
    DuplicatePresentation { class: String },
    /// An error in a presentation of the named set `set`: the error of the default set, with
    /// the name of the set.
    // A `Box`: `ConfigError` holds itself.
    InSet {
        set: String,
        error: Box<ConfigError>,
    },
    /// Two sets of presentations have the same name.
    DuplicatePresentationSet { set: String },
    /// A set of presentations extends a set that is not declared.
    UnknownParentSet { set: String, parent: String },
    /// Sets of presentations extend each other: `sets` lists the cycle, its first set again at
    /// its end.
    PresentationSetCycle { sets: Vec<String> },
    /// The widget of a view names a set of presentations that is not declared.
    UnknownWidgetSet { view: String, set: String },
    /// Two choosers have the same identifier.
    DuplicateChooser { chooser: String },
    /// A chooser names a set of presentations that is not declared.
    UnknownChooserSet { chooser: String, set: String },
    /// The source of a chooser is neither `.`, `..`, nor a path `/r1/…/rn`.
    InvalidChooserSource { chooser: String, source: String },
    /// A chooser has both a source and origins, or neither.
    ChooserStart { chooser: String },
    /// An origin of a chooser names a class that the model does not have.
    UnknownOriginClass { chooser: String, class: String },
    /// Two origins of a chooser name the same class.
    DuplicateOrigin { chooser: String, class: String },
    /// A segment of the source of a chooser names no reference of `class`.
    UnknownChooserSourceSegment {
        chooser: String,
        segment: String,
        class: String,
    },
    /// A reference of the source of a chooser is a list: the source is one object.
    ChooserSourceList { chooser: String, segment: String },
    /// A chooser has no selectable class.
    NoSelectableClass { chooser: String },
    /// A selectable class of a chooser is not in the model.
    UnknownSelectableClass { chooser: String, class: String },
    /// The condition of a selectable class of a chooser has an error.
    ChooserCondition {
        chooser: String,
        class: String,
        // Boxed: the variant would make every `ConfigError` larger (clippy `result_large_err`).
        error: Box<ConditionError>,
    },
    /// A description of property cites a chooser that is not declared.
    UnknownFeatureChooser {
        class: String,
        path: String,
        chooser: String,
    },
    /// A description of property cites a chooser whose answer does not fit the property: a
    /// `Path` for an attribute that is not a text, an `Objects` for a property that is not a
    /// single non-containment reference whose target is that of each selectable class or one
    /// of its super classes.
    FeatureChooserMismatch {
        class: String,
        path: String,
        chooser: String,
    },
    /// The key `file` of an image chooser names no attribute of type text of its class, or its
    /// identifier.
    ImageAttribute {
        chooser: String,
        file: String,
        class: String,
    },
    /// The folder of an image chooser is not a relative path without `..`.
    ImageFolder { chooser: String, folder: String },
    /// An image chooser names a library that Ortelia does not have.
    UnknownImageLibrary { chooser: String, library: String },
    /// The extension of a file chooser is not made of letters and digits.
    FileExtension { chooser: String, extension: String },
    /// Two creators have the same identifier.
    DuplicateCreator { creator: String },
    /// A creator names a set of presentations that is not declared.
    UnknownCreatorSet { creator: String, set: String },
    /// The target of a creator, or of an image chooser, is not a path `/r1/…/rn` of single
    /// references, then a list.
    InvalidListTarget {
        kind: DeclarationKind,
        name: String,
        target: String,
    },
    /// A segment of such a target names no reference of `class`.
    UnknownListSegment {
        kind: DeclarationKind,
        name: String,
        segment: String,
        class: String,
    },
    /// The class of a creator, or of an image chooser, is not in the model.
    UnknownListClass {
        kind: DeclarationKind,
        name: String,
        class: String,
    },
    /// The list of a creator, or of an image chooser, does not accept the objects of its class.
    ClassNotInList {
        kind: DeclarationKind,
        name: String,
        class: String,
        target: String,
    },
    /// The class of a creator, or of an image chooser, is abstract.
    AbstractListClass {
        kind: DeclarationKind,
        name: String,
        class: String,
    },
    /// The class of a creator, or of an image chooser, has no identifier: nothing could designate
    /// the object created.
    ListClassWithoutIdentifier {
        kind: DeclarationKind,
        name: String,
        class: String,
    },
    /// The dialog has no field for a content shown in rows: `content` is `Class.reference`.
    CreatorRowContent { creator: String, content: String },
    /// A description of property cites a creator that is not declared.
    UnknownFeatureCreator {
        class: String,
        path: String,
        creator: String,
    },
    /// A description of property cites a creator whose objects the property cannot designate: it
    /// is neither an attribute of type text, nor a single non-containment reference to the class
    /// of the creator or to one of its super classes.
    FeatureCreatorMismatch {
        class: String,
        path: String,
        creator: String,
    },
    /// A column names no attribute of the class.
    UnknownColumn { class: String, path: String },
    /// A column, or a criterion of the sort, has neither `path` nor `of`.
    EmptyColumn { class: String },
    /// The class `of` of a column is not a class of the model.
    UnknownColumnClass { class: String, of: String },
    /// No object of the class `of` of a column can contain one of `class`.
    ColumnClassNotContainer { class: String, of: String },
    /// A column names no property of its class `of`.
    UnknownContainerColumn {
        class: String,
        of: String,
        path: String,
    },
    /// Two columns name the same attribute.
    DuplicateColumn { class: String, path: String },
    /// The width of a column is out of its range.
    ColumnWidth {
        class: String,
        path: String,
        width: u32,
    },
    /// A column that is neither a date nor a date-time has a format.
    FormatNotDate { class: String, path: String },
    /// A column that does not show a number has the option `option` of a number.
    NotNumber {
        class: String,
        path: String,
        option: String,
    },
    /// The unit of a field or of a column does not measure the quantity of its attribute.
    OtherQuantity {
        class: String,
        path: String,
        unit: String,
    },
    /// A field or a column gives a unit to an attribute that reads its own in the data.
    UnitOfData {
        class: String,
        path: String,
        unit: String,
    },
    /// The number of decimals of a field or of a column is out of its range.
    Decimals {
        class: String,
        path: String,
        decimals: u32,
    },
    /// The format of a date column is not a valid pattern.
    InvalidPattern {
        class: String,
        path: String,
        pattern: String,
        error: PatternError,
    },
    /// The label of a presentation names no attribute of the class.
    UnknownLabelAttribute { class: String, path: String },
    /// The label of a presentation names a boolean attribute.
    BooleanLabel { class: String, path: String },
    /// The label of a presentation declares neither an attribute (`path`) nor a template
    /// (`text`), or both.
    LabelPathOrText { class: String },
    // The errors of a template name the key of the template and the language of its text.
    /// A template cites an attribute that the class does not have.
    UnknownTemplateAttribute {
        class: String,
        key: String,
        lang: String,
        path: String,
    },
    /// A template cites a boolean attribute.
    BooleanTemplateAttribute {
        class: String,
        key: String,
        lang: String,
        path: String,
    },
    /// A template has a lone brace, an empty name between braces, or a tag of italics without its
    /// pair: `text` is the faulty part, from its brace, or the tag.
    InvalidTemplate {
        class: String,
        key: String,
        lang: String,
        text: String,
    },
    /// An entry of the descriptions of a presentation names no attribute of the class.
    UnknownFeature { class: String, path: String },
    /// An attribute is described twice by a presentation.
    DuplicateFeature { class: String, path: String },
    /// An attribute that is neither an integer, a decimal, a date nor a date-time has values
    /// shown by a text.
    FeatureValuesType { class: String, path: String },
    /// A value of a description cannot be read as a value of its attribute.
    InvalidFeatureValue {
        class: String,
        path: String,
        value: String,
    },
    /// A value is cited twice by the description of an attribute.
    DuplicateFeatureValue {
        class: String,
        path: String,
        value: String,
    },
    /// Two values of the description of an attribute have the same text in a language.
    DuplicateValueText {
        class: String,
        path: String,
        lang: String,
    },
    /// A condition of the presentation of `class` is wrong, as the check of ortelia-model tells:
    /// the error names the condition by its location (`icon.rules[0].when.conditions[1]`).
    Condition {
        class: String,
        error: ConditionError,
    },
    /// Two icons have the same identifier.
    DuplicateIcon { icon: String },
    /// The section `icon` of a presentation cites an icon that `icons` does not declare.
    UnknownIcon {
        class: String,
        location: String,
        icon: String,
    },
    /// The section `icon` of a presentation has no image, no default, no rule and no decoration.
    EmptyIconSection { class: String },
    /// The key `image` of a section `icon`, or of the icon of a column, at `location`, leads to
    /// no attribute of type text.
    IconImage {
        class: String,
        location: String,
        path: String,
    },
    /// The icon of the column `path` has no image, no default, no rule and no decoration.
    EmptyColumnIcon { class: String, path: String },
    /// A style has an empty name.
    EmptyStyleName,
    /// Two styles have the same name.
    DuplicateStyle { style: String },
    /// A colour of a style is not `#` followed by six hexadecimal digits.
    InvalidColor { style: String, code: String },
    /// A quantity or a unit has an empty name.
    EmptyUnitName,
    /// Two quantities of the application have the same name.
    DuplicateQuantity { quantity: String },
    /// A quantity of the application has the name of that of the coordinates.
    ReservedQuantity { quantity: String },
    /// A quantity has no unit.
    EmptyQuantity { quantity: String },
    /// A unit has the name of another one, of Ortelia or of the application.
    DuplicateUnit { unit: String },
    /// The factor of a unit is not strictly positive.
    UnitFactor { unit: String },
    /// `units.shown` cites a unit that neither Ortelia nor the application knows.
    UnknownUnit { unit: String },
    /// `units.shown` has two units of the same quantity.
    TwoShownUnits { quantity: String },
    /// The section `style` of a presentation, or of a column of its table, cites at `location` a
    /// style that `styles` does not declare.
    UnknownStyle {
        class: String,
        location: String,
        style: String,
    },
    /// The section `style` at `location` has no default and no rule.
    EmptyStyleSection { class: String, location: String },
    /// A widget cites at `location` a style that `styles` does not declare.
    UnknownViewStyle {
        view: String,
        location: String,
        style: String,
    },
    /// A condition of the widget of a view is wrong: see [`ConfigError::Condition`].
    ViewCondition {
        view: String,
        // Boxed: see `ChooserCondition`.
        error: Box<ConditionError>,
    },
    /// The section `style` of a widget, at `location`, has no default and no rule.
    EmptyViewStyle { view: String, location: String },
    /// The column `path` hides its value and has no icon: its cells would be empty.
    HiddenColumn { class: String, path: String },
    /// All the columns of the table of `class` are hidden at first.
    NoShownColumn { class: String },
    /// A prepared filter of the table of `class` has an empty name.
    UnnamedPreparedFilter { class: String },
    /// Two prepared filters of the table of `class` have the same name.
    DuplicatePreparedFilter { class: String, name: String },
    /// The prepared filter `name` is active, after another one of the same table.
    SecondActiveFilter { class: String, name: String },
    /// A link of the path of a child of the tree of a presentation names no reference of the
    /// class reached (`owner`).
    UnknownTreeChild {
        class: String,
        path: String,
        segment: String,
        owner: String,
    },
    /// A link before the last of the path of a child of a tree is a list.
    TreeChildList {
        class: String,
        path: String,
        segment: String,
    },
    /// A branch of the tree of objects (a target, the data of a view, the reference of a
    /// creation) goes through a reference of `class` that does not contain its objects.
    NotContainment { class: String, reference: String },
    /// A description of property (`features`) names a reference without `chooser`, `creator` nor
    /// `removable`, or with `editable` or `values`.
    FeatureReference { class: String, path: String },
    /// A description of property has the key `removable`, and is not that of a containment
    /// reference with several objects.
    FeatureRemovable { class: String, path: String },
    /// A description of an attribute with several values has the key `key`, which changes a single
    /// value.
    FeatureList {
        class: String,
        path: String,
        key: String,
    },
    /// The attribute `path` of `class` has several values, where a single one is read.
    SeveralValues { class: String, path: String },
    /// A path appears twice among the children of the tree of a presentation.
    DuplicateTreeChild { class: String, path: String },
    /// The class `only` of a child of a tree is not `target`, the class of the objects of its
    /// path, nor one of its subclasses.
    TreeChildClass {
        class: String,
        path: String,
        only: String,
        target: String,
    },
    /// A child of the tree of a presentation that a tree view of the window reads is not a
    /// single containment reference, or has `class` or `when`.
    WindowTreeChild {
        view: String,
        class: String,
        path: String,
    },
    /// A criterion of the sort names no column of the table.
    UnknownSortColumn { class: String, path: String },
    /// A column appears twice in the sort.
    DuplicateSort { class: String, path: String },
    // The errors of a form name the element by its `location`: `form.elements[0].elements[2]`.
    /// A field names no attribute of the class.
    UnknownField {
        class: String,
        location: String,
        path: String,
    },
    /// In design mode, the file of `model.file` is not the model edited beside the
    /// configuration. Reported by the design mode, never by the check: only it knows that model.
    OtherModelFile { file: String },
    /// A field of a containment reference declares the widget of a value.
    ContentWidget {
        class: String,
        location: String,
        path: String,
    },
    /// An element `Tabs` without tab.
    NoTab { class: String, location: String },
    /// The widget of a content of a field cannot show its
    /// containment reference.
    ContentTarget {
        class: String,
        location: String,
        path: String,
        widget: &'static str,
        reason: ContentRefusal,
    },
    /// An entry of the toolbar of a widget `ContentTable` is not accepted.
    ContentToolbar {
        class: String,
        location: String,
        fault: ToolbarFault,
    },
    /// Under a tree of a content, the child `child` (`Class.reference`) is not a single containment
    /// reference, or has `inline` or `when`.
    ContentTreeChild {
        class: String,
        location: String,
        path: String,
        child: String,
    },
    /// The key `fill` of a widget `ContentTree` is not accepted.
    ContentFill {
        class: String,
        location: String,
        path: String,
        fault: FillFault,
    },
    /// `by` of a widget `ContentColumns` is not a single non-containment reference of the
    /// class of the objects of the content (`LabelText.lang`).
    ContentColumnsBy {
        class: String,
        location: String,
        path: String,
        by: String,
    },
    /// `value` of a widget `ContentColumns` is not an attribute of this class
    /// (`LabelText.text`).
    ContentColumnsValue {
        class: String,
        location: String,
        path: String,
        value: String,
    },
    /// The key `rowPer` of a widget `ContentTable` is not accepted.
    ContentRowPer {
        class: String,
        location: String,
        path: String,
        fault: RowPerFault,
    },
    /// The key `prefill` of a widget is not the name of what Ortelia fills.
    UnknownPrefill {
        class: String,
        location: String,
        path: String,
        prefill: String,
        expected: Prefill,
    },
    /// A widget with `prefill` does not show what this name fills.
    PrefillTarget {
        class: String,
        location: String,
        path: String,
        prefill: Prefill,
    },
    /// The widget of a field does not suit the type of its attribute.
    WidgetMismatch {
        class: String,
        location: String,
        path: String,
        widget: &'static str,
        attr_type: String,
    },
    /// The span of a cell is 0, or more than the number of columns of its grid.
    SpanOutOfGrid {
        class: String,
        location: String,
        span: usize,
        columns: usize,
    },
    /// The weight of a column of a grid is not a finite number positive or zero; `index` counts
    /// from 0.
    GrowValue {
        class: String,
        location: String,
        index: usize,
    },
    /// The number of lines of a text area is out of its range.
    TextAreaRows {
        class: String,
        location: String,
        rows: u32,
    },
    /// The format of a date field is not a valid pattern.
    FieldPattern {
        class: String,
        location: String,
        path: String,
        pattern: String,
        // Boxed: four texts and the error would make `ConfigError` too large to return by value.
        error: Box<PatternError>,
    },
    /// Texts of labels are in a language not in `languages`: reported once per language, with the
    /// first label (its element or its key) that has one.
    UndeclaredLabelLanguage { lang: String, label: String },
    /// A label (its element or its key) has two texts in the same language.
    DuplicateLabelLanguage { label: String, lang: String },
    /// Two texts have the same key.
    DuplicateText { key: String },
    /// The key of a text is empty, or holds a `.`, the separator of the qualified names.
    TextKey { key: String },
    /// Two actions have the same identifier.
    DuplicateAction { id: String },
    /// An action names no class of the model (`owner` or `class`).
    UnknownActionClass { action: String, class: String },
    /// An action on a source names no source of `sources`.
    UnknownActionSource { action: String, source: String },
    /// An action `OpenWindow` names no window of `windows`.
    UnknownActionWindow { action: String, window: String },
    /// An action on a source names a source that is not read from a file.
    ActionSourceNotFile { action: String, source: String },
    /// The source `of` of a source of the imported models is not a source of kind `File` that
    /// reads a model of Ortelia.
    ModelImportsOf { source: String, of: String },
    /// The target of a source of the imported models is not a containment list of models.
    ModelImportsTarget { source: String, target: String },
    /// The reference of a creation is not a containment reference of its owner.
    UnknownActionReference {
        action: String,
        class: String,
        reference: String,
    },
    /// The class a creation would instantiate is abstract: the declared one, or the type of
    /// the reference when none is declared.
    AbstractActionClass { action: String, class: String },
    /// The class of a creation is neither the type of the reference nor one of its subclasses.
    ActionClassMismatch {
        action: String,
        class: String,
        reference: String,
    },
    /// The shortcut of an action cannot be read.
    InvalidShortcut { action: String, shortcut: String },
    /// The shortcut of an action of the window is that of other actions too: `actions` names
    /// them all, in the order of `actions`; `SaveAll` stands for the default menu bar.
    WindowShortcutTaken {
        shortcut: String,
        actions: Vec<String>,
    },
    /// The widget of a view names an action not declared in `actions`.
    UnknownAction { view: String, action: String },
    /// The toolbar or the context menu of a widget names an action twice in the same list of
    /// entries.
    DuplicateWidgetAction { view: String, action: String },
    /// A menu of the toolbar or of the context menu of a widget has no entry.
    EmptyMenu { view: String, label: String },
    /// An entry `Languages` or `UnitMenus` of the toolbar or of the context menu of a widget is
    /// not in a menu.
    EntryOutsideMenu { view: String, entry: &'static str },
    /// The menu bar names an action not declared in `actions`.
    MenuBarUnknownAction { action: String },
    /// The menu bar names an action twice in the same list of entries.
    MenuBarDuplicateAction { action: String },
    /// A menu of the menu bar has no entry.
    MenuBarEmptyMenu { label: String },
    /// An entry of the first level of the menu bar is not a menu: `entry` is its kind.
    MenuBarNotMenu { entry: &'static str },
    /// The menu bar names an action that needs the selection of a widget.
    MenuBarWidgetAction { action: String },
    /// An action proposed by a table could never apply to its list.
    TableActionMismatch { view: String, action: String },
    /// A creation proposed by a tree creates in a reference that the tree does not show.
    TreeActionHidden { view: String, action: String },
    /// A tree proposes an export, which writes the rows of a table.
    TreeExport { view: String, action: String },
    /// Two actions proposed by the widget of a view have the same shortcut.
    DuplicateShortcut { view: String, shortcut: String },
}

/// Something odd in `app.json` that does not prevent the opening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigWarning {
    /// The element of a label is not in the model, or its class is unknown or does not have it:
    /// the label names nothing.
    UnknownElementLabel {
        element: String,
        class: Option<String>,
    },
    /// The element or the class `name` of a label fits several of the model (see
    /// [`ortelia_model::naming`]): the label names nothing. `candidates`: their full names,
    /// sorted.
    AmbiguousElementLabel {
        name: String,
        candidates: Vec<String>,
    },
    /// The element of a label, for the same class, already has one, the first of `labels`, which
    /// is kept: `element` is the name that the ignored label uses.
    DuplicateElementLabel { element: String },
    /// Nothing cites the key of a text.
    UnusedText { key: String },
    /// A channel is received by a widget, but no widget sends on it.
    ChannelWithoutSender { channel: String },
    /// A channel is neither sent nor received by any widget.
    UnusedChannel { channel: String },
    /// An icon is cited by no presentation.
    UnusedIcon { icon: String },
    /// A style is cited by no presentation.
    UnusedStyle { style: String },
    /// No entry outside the secondary window `window` opens it: closed, it stays so.
    WindowNeverOpened { window: String },
}

impl std::error::Error for ConfigError {}
