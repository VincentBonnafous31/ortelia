# The texts of Ortelia itself, in English. Every message is also in fr/ui.ftl, with the same
# parameters: a test of `texts` checks it.

## Dialogs

dialog-open-failed = Cannot open the application
dialog-sources-failed = Some data could not be loaded
dialog-warnings = Warnings
button-quit = Quit
button-continue = Continue
button-close = Close
# The end of a list too long for a dialog.
dialog-more = … and { $count } more

## Table

filter-hint = Filter
filter-clear = Clear the filter
filter-clear-all = Clear all filters
filter-prepared = Prepared filter
filter-all-rows = All rows
filter-column = Filter the column
filter-search = Search
filter-all = (all)
filter-mixed-units = Several quantities: filter the rows first, to keep only one.
filter-from = From
filter-to = To
columns-reset = Reset columns

## Chart

# For a screen reader: the label of the value, the period shown and the number of values there.
chart-name = { $value }, { $period }, { $count ->
    [one] { $count } value
   *[other] { $count } values
}

## Form

button-apply = Apply
button-cancel = Cancel
button-discard = Discard
# The list of the classes and the buttons of a row of a content.
content-class = Class
content-add = Add
content-remove = Remove
content-move-up = Move up
content-move-down = Move down
content-enter = Move in
content-leave = Move out
# Above the menu bar, in design mode.
menu-bar-default = Default bar
menu-bar-default-tip = Writes in the configuration the menus that Ortelia shows without a declared bar, with their actions and their texts
# In a form view without class, as long as it shows no object.
form-select-object = Select an object to see its properties
# Beside a tree of a form, without item selected.
content-select-node = Select an item to see its properties
# Beside a table of a form whose row selected is shown in a form.
content-select-row-form = Select a row to see its properties
# Beside a table that shows every setting of the row selected.
content-no-other-setting = Nothing else to set
chooser-choose = Choose
chooser-cancel = Cancel
chooser-open = Choose…
creator-create = Create
# The dialog of images: its buttons, its text without image, and what failed.
image-import = Import a file…
image-edit = Edit…
image-none = No image in this folder.
image-import-failed = { $file } cannot be imported: { $error }.
image-open-failed = { $file } cannot be opened: { $error }.
image-write-failed = { $file } cannot be written: { $error }.
# Its tabs, for a chooser with a library of icons, and those of the settings of the library.
image-tab-folder = My images
image-tab-library = Library
image-theme = Theme
image-all-themes = All themes
image-color = Color
image-color-invalid = Six hexadecimal digits expected, #2f7fd6 for example.
image-background = Background
image-background-none = None
image-background-square = Square
image-background-disc = Disc
image-no-icon = No icon matches.
image-credits = Icons: Fluent UI System Icons (MIT), Material Design Icons (Apache 2.0) and Ortelia
action-sync-labels = Synchronize labels…
# The dialog that brings the labels in line with the model: its title, its button, the text of a
# dialog without gap, and the checkboxes of its three groups.
dialog-sync-labels = Synchronize labels
sync-labels-apply = Synchronize
sync-labels-up-to-date = The labels are up to date.
sync-labels-missing =
    { $count ->
        [one] Create { $count } missing label
       *[other] Create { $count } missing labels
    }
sync-labels-stray =
    { $count ->
        [one] Delete { $count } label without element
       *[other] Delete { $count } labels without element
    }
sync-labels-unused =
    { $count ->
        [one] Delete { $count } unused text
       *[other] Delete { $count } unused texts
    }
action-sync-presentations = Synchronize presentations…
# The same dialog for the default presentations: its title, its text without gap, its three groups.
dialog-sync-presentations = Synchronize presentations
sync-presentations-up-to-date = The presentations are up to date.
sync-presentations-missing =
    { $count ->
        [one] Create { $count } missing presentation
       *[other] Create { $count } missing presentations
    }
sync-presentations-stray =
    { $count ->
        [one] Delete { $count } presentation in excess
       *[other] Delete { $count } presentations in excess
    }
sync-presentations-ambiguous =
    { $count ->
        [one] Delete { $count } presentation with an ambiguous name
       *[other] Delete { $count } presentations with an ambiguous name
    }
dialog-unapplied-changes = Unapplied changes
dialog-unapplied-changes-text = The changes in the form have not been applied.
dialog-content-changed = Content changed elsewhere
dialog-content-changed-text = A content being edited in the form was changed elsewhere: its unapplied changes have been given up.
# The names of the buttons of the calendar, for the accessibility.
calendar-open = Calendar
calendar-previous-month = Previous month
calendar-next-month = Next month
calendar-month = Month
calendar-year = Year
# The colours of the palette of a colour field, and their tints.
color-name = { $id ->
    [blue] blue
    [cyan] cyan
    [green] green
    [olive] olive
    [ochre] ochre
    [orange] orange
    [red] red
    [pink] pink
    [purple] purple
    [brown] brown
    [grey] grey
    [white] white
    [silver] silver
    [charcoal] charcoal
   *[black] black
}
color-light = light { $name }
color-dark = dark { $name }
# The parts of a colour field: its swatch, the square and the bar of the other colours, the buttons.
color-open = Palette
color-shade = Saturation and brightness
color-hue = Hue
color-other = Other color…
color-none = None
# The name, for the accessibility, of the empty entry of a list, which removes the value.
choice-none = No value
value-true = true
value-false = false
operator-among = among…
# The value of the list of a reference not resolved: the identifier it keeps.
form-unresolved-link = { $identifier } (not found)
# The names, for the accessibility, of the triangle of a node of a tree.
tree-expand = Expand
tree-collapse = Collapse
# The button of a tree that unfolds and selects the objects it receives, and its tooltip.
tree-follow-selection = Follow selection
# The buttons of a tree that unfold and fold everything, and their tooltips.
tree-expand-all = Expand all
tree-collapse-all = Collapse all

## Table of the problems

# The headers of its columns.
problems-severity = Severity
problems-message = Message
problems-object = Object
problems-feature = Property
problems-location = Location
# The texts of the severities, each with its mark.
problems-error = ✖ Error
problems-warning = ⚠ Warning
problems-info = ℹ Notice

## Status bar

status-warnings = { $count ->
    [one] ⚠ { $count } configuration warning
   *[other] ⚠ { $count } configuration warnings
}
# The numbers of validation problems of each severity: in the status bar, and in the banner of
# a form, joined by " · ".
validation-count-errors = { $count ->
    [one] ✖ { $count } error
   *[other] ✖ { $count } errors
}
validation-count-warnings = { $count ->
    [one] ⚠ { $count } warning
   *[other] ⚠ { $count } warnings
}
validation-count-infos = { $count ->
    [one] ℹ { $count } notice
   *[other] ℹ { $count } notices
}
# The dialog of the validation problems: its title, and the line of a problem (the mark of its
# severity, the label of the object, the label of the property, the message of the problem).
dialog-validation = Validation problems
validation-line = { $severity ->
    [error] ✖
    [warning] ⚠
   *[info] ℹ
} { $object } — { $feature }: { $message }
# The line of a problem on the object as a whole.
validation-line-object = { $severity ->
    [error] ✖
    [warning] ⚠
   *[info] ℹ
} { $object }: { $message }
# The line of a problem in the banner of a form: the label of the property and the message (a
# problem on the object as a whole gives its message alone).
validation-banner-line = { $feature }: { $message }

## Menu bar

menu-file = File
menu-view = View
menu-language = Language
# The menu of a quantity: those of Ortelia, then any other by its name.
quantity-name = { $name ->
    [angle] Angle
    [distance] Distance
    [temperature] Temperature
    [duration] Duration
    [area] Area
    [speed] Speed
    [coordinate] Coordinates
   *[other] { $name }
}
menu-unit-of-model = As in the model
unit-default = Default unit
unit-list = Unit

## Saving

button-save = Save
button-dont-save = Don't save
dialog-save-failed = Cannot save
dialog-unsaved-changes = Unsaved changes
dialog-unsaved-changes-text = The changes have not been saved.

## Sources

action-new-source = New
action-open-source = Open…
action-reload-source = Reload
action-save-source-as = Save as…
action-export = Export to { $format }…

## Design mode

action-toggle-design = Design mode
# The title of the window of design: that of the application, then « — Design ».
design-title = { $title } — Design
dialog-save-source-first = Save the changes?
dialog-save-source-first-text = The source “{ $source }” has unsaved changes.
dialog-source-open-failed = Cannot open the file
filter-files = { $extension } files
filter-svg-files = SVG images
warning-source-file-missing = The file { $file } kept for the source { $source } no longer exists.

## Layout of the window, in design mode

arrange-view = View: { $id }
arrange-split = Split: { $id }
arrange-tabs = Tabs: { $id }
arrange-window = Window
arrange-other-window = Window: { $title }
arrange-windows = Windows
arrange-add-window = Add a window
arrange-move-to = Move to
arrange-main-window = Main window
arrange-new-window = New window
arrange-add = Add a view
arrange-right = to the right
arrange-left = to the left
arrange-above = above
arrange-below = below
arrange-in-tab = in a tab
arrange-configure = Configure…
arrange-side-by-side = Put side by side
arrange-stacked = Put one below the other
arrange-in-tabs = Put in tabs
arrange-tab-left = Move the current tab to the left
arrange-tab-right = Move the current tab to the right
arrange-reverse = Reverse the order
arrange-equalize = Make the sizes equal
arrange-keep-size = Keep this size
arrange-busy = First finish the input or the open dialog
new-view-prefix = view
new-split-prefix = split
new-tabs-prefix = tabs
new-window-prefix = window
remove-view = Delete the view “{ $view }” from the window?

## Preview of the model

# The status bar of both windows, and the title of the dialog of the reasons.
preview-stale = Preview not up to date
preview-model-errors = { $count ->
    [one] The model has { $count } error.
   *[other] The model has { $count } errors.
}
preview-source-modified = The source “{ $source }” has unsaved changes. Save the data first.
preview-lost = { $count ->
    [one] { $count } value missing from the preview
   *[other] { $count } values missing from the preview
}
warning-preview-left-behind = The application does not follow the saved files: the model or app.json has errors.
dialog-save-model = Save the model
dialog-save-model-text = The data files would no longer match the model.
button-save-model-and-data = Save the model and the data
button-save-model-only = The model only
dialog-save-data = Save the data
dialog-save-data-text = The data follow a model that is not saved.
dialog-save-data-model-to-fix = The data do not follow the saved model, and the preview is not up to date. Correct the model first.
dialog-save-data-form-first = The model changed while a form was being filled in. Apply or cancel its changes first.
dialog-invalid-configuration = Configuration in error
dialog-invalid-configuration-text = The application will no longer open with this configuration.
button-save-anyway = Save anyway
button-repair = Open in design mode

## Actions

# The dialog that confirms a deletion: its title, its button, and its text.
dialog-delete = Delete
button-delete = Delete
delete-one = Delete "{ $label }"?
delete-one-with-content = Delete "{ $label }" and all its content?
delete-many = Delete the { $count } selected objects?
delete-many-with-content = Delete the { $count } selected objects and all their content?
# The labels of the elements of the model deleted, deleted with them.
delete-labels =
    { $count ->
        [one] { $count } label will be deleted too.
       *[other] { $count } labels will be deleted too.
    }
# The default presentations of the classes deleted, deleted with them.
delete-presentations =
    { $count ->
        [one] { $count } presentation will be deleted too.
       *[other] { $count } presentations will be deleted too.
    }
# When references designate the deleted objects: the announce, one line per reference (the
# label of the object that holds it, the label of the reference), and the two answers that delete.
delete-referrers = References to the deleted objects:
delete-referrer = "{ $label }" ({ $feature })
delete-referrer-read-only = "{ $label }" ({ $feature }), read-only
button-delete-clear = Delete and clear references
button-delete-keep = Delete and keep identifiers
# The names of the modifiers and of the named keys of a shortcut.
key-ctrl = Ctrl
key-shift = Shift
key-alt = Alt
key-delete = Delete
key-insert = Insert

## Frames of the warnings and errors; `detail` is written by the lower layers.

missing-label = missing label: `{ $key }` ({ $lang })
source-line = source `{ $source }`: { $detail }
source-more-errors = { $count ->
    [one] source `{ $source }`: { $count } more error
   *[other] source `{ $source }`: { $count } more errors
}

## The configuration of a view in its place, in design mode

# The button of the band of a view, by the side it shows.
view-config-show = Configure the view
view-config-hide = Show the view
view-config-kind = Kind
view-config-table = Table
view-config-tree = Tree
view-config-form = Form
view-config-chart = Chart
view-config-empty = Empty
view-config-data = Data
view-config-file = File
# A list of the object selected in another view, of the class $class.
view-config-data-of-selected = Selected { $class }: { $data }

# The source that fills the data of the view.
view-config-source = Source “{ $source }”
view-config-new-file = New file
view-config-existing-file = Existing file
view-config-no-file = None
view-config-no-file-chosen = no file chosen
view-config-selection = Selection
view-config-apart = On its own
view-config-unchanged = Current setting
view-config-shared = Shared with { $views }
view-config-id = Identifier

# The identifiers proposed for a tree and for a form.
view-config-tree-prefix = tree
view-config-form-prefix = form
view-config-all = Configure all…

# The actions of a view: the columns of their boxes, then the name of a box.
view-config-actions = Actions
view-config-toolbar = Toolbar
view-config-menu = Menu
view-config-action-box = { $action }: { $place }

# The label of an action proposed, also given to the one that is created; the second tells apart
# two creations of the same class, by the class that holds the list and by the list.
view-config-add = Add: { $name }
view-config-add-in = Add: { $name } ({ $owner }, { $list })
view-config-delete = Delete

# The beginning of the identifier of an action created.
view-config-add-prefix = add
view-config-delete-prefix = delete
view-config-export-prefix = export

# The buttons of a tree or of a table, and why the following of the selection cannot be chosen.
view-config-buttons = Band
view-config-follow-refused = First share the selection of this view with a view that sends its own
view-config-existing-action = Existing action: { $action }
view-config-new-action = Applying will create this action
view-config-same-shortcut = Two actions of this view would have the same shortcut, { $shortcut }

# Why a setting is refused.
view-config-no-root = First choose the root class in the design window
view-config-no-list = No list can be reached from the root class
view-config-no-chart = No list has both a date and a number to show
view-config-data-gone = These data no longer exist
view-config-data-not-received = These data are those of the selection: share that of this view with a view that sends its own
view-config-file-name-empty = Give the file a name
view-config-file-name-invalid = This file name is not valid
view-config-file-exists = The file { $file } already exists
view-config-file-cited = The application already uses the file { $file }
view-config-file-missing = Choose a file
view-config-selection-gone = This selection can no longer be shared
view-config-id-empty = Give the view an identifier
view-config-id-taken = The identifier { $id } is already taken

# What applying takes away from the view: some of the names below, then the labels of actions.
view-config-lost = Applying will remove from this view: { $items }
view-config-lost-toolbar = toolbar
view-config-lost-menu = context menu
view-config-lost-presentations = set of presentations
view-config-lost-problems = table of the problems
view-config-lost-levels = unfolded levels
view-config-lost-follow = following of the selection
view-config-lost-buttons = buttons and filter of the band
view-config-lost-class = class of the form
view-config-lost-banner = hidden banner
view-config-lost-series = series and gaps of the chart
view-config-lost-thresholds = thresholds of the chart
view-config-lost-actions = Applying will remove these actions, which no longer suit: { $actions }
view-config-lost-objects = Applying will erase the objects already entered in these data, which are in no file

# The dialog that creates a model from a file, data or a JSON Schema: its names to choose, what was
# found in the file, and what the configuration will receive.
action-import-model = New package from a JSON or JSON Schema file…
import-model-title = Create the model
import-model-data-file = From the data file { $file }
import-model-schema-file = From the JSON Schema { $file }
import-model-package = Package
import-model-root-class = Root class
import-model-create = Create
import-model-name-empty = Give a name
import-model-name-invalid = A name only has letters without accent, digits and `_`, and does not begin with a digit
import-model-package-taken = A package already has this name
import-model-class-taken = A class, an enumeration or a data type already has this name
import-model-classes =
    { $count ->
        [one] { $count } class
       *[other] { $count } classes
    }
import-model-enums =
    { $count ->
        [one] { $count } enumeration
       *[other] { $count } enumerations
    }
import-model-data-types =
    { $count ->
        [one] { $count } data type
       *[other] { $count } data types
    }
import-model-dropped = Content left out
import-model-lost-rules = Rules of the schema left out
import-model-unsure = To check in the model
import-model-class =
    { $count ->
        [one] { $name }: { $count } property
       *[other] { $name }: { $count } properties
    }
import-model-subclass =
    { $count ->
        [one] { $name }, subclass of { $parent }: { $count } property
       *[other] { $name }, subclass of { $parent }: { $count } properties
    }
import-model-enum = { $name }: { $literals }
import-model-data-type = { $name }: { $base }
import-model-dropped-nested-lists = { $key }: list of lists
import-model-dropped-null-element = { $key }: list with a `null` element
import-model-dropped-mixed-kinds = { $key }: values of different kinds
import-model-dropped-key-name = { $key }: this key cannot be a name in a model
import-model-dropped-type-name = { $key }: `_type_` that cannot be the name of a class
import-model-dropped-repeated = { $key }: key repeated in the same object
import-model-dropped-inheritance-cycle = { $key }: its classes would inherit from each other
import-model-dropped-untyped = { $key }: value without type
import-model-dropped-free-keys = { $key }: free keys, which the schema does not name
import-model-dropped-place-types = { $key }: list where each place has its type
import-model-dropped-reference = { $key }: reference to another file, or not found
import-model-lost-rule = { $key }: { $rule }
import-model-unsure-list = { $key }: list always empty
import-model-unsure-value = { $key }: value always absent
import-model-unsure-alternatives = { $key }: several shapes put together in one class
import-model-unsure-type = { $key }: `_type_`, which gives the class, is optional
import-model-link-declared = The configuration will receive the root class and a source for { $file }.
import-model-link-root = The configuration will receive the root class. A schema holds no data: their source remains to be added, under “Application”.
import-model-link-abstract-root = The root class is abstract: the configuration will receive neither it nor a source.
import-model-link-no-model = The configuration declares no model: it will receive neither a root class nor a source.
import-model-link-kept = The configuration already has a root class or a source: it does not change.
import-model-link-incomplete = The model does not have the whole file: the configuration will receive neither a root class nor a source.
import-model-failure = { $file }: { $detail }
import-model-link-own-file = This file is part of the application: the configuration will receive neither a root class nor a source.
import-model-link-same-class = The model already has a class { $name }, which `_type_` also designates in the data: the configuration will receive neither a root class nor a source.
