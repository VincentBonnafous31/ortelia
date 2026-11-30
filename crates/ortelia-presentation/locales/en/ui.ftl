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

## Form

button-apply = Apply
button-cancel = Cancel
button-discard = Discard
dialog-unapplied-changes = Unapplied changes
dialog-unapplied-changes-text = The changes in the form have not been applied.
# The names of the buttons of the calendar, for the accessibility.
calendar-open = Calendar
calendar-previous-month = Previous month
calendar-next-month = Next month
calendar-month = Month
calendar-year = Year
# The name, for the accessibility, of the empty entry of a list, which removes the value.
choice-none = No value
# The names, for the accessibility, of the triangle of a node of a tree.
tree-expand = Expand
tree-collapse = Collapse

## Status bar

status-warnings = { $count ->
    [one] ⚠ { $count } warning
   *[other] ⚠ { $count } warnings
}

## Menu bar

menu-file = File
menu-view = View
menu-language = Language

## Saving

button-save = Save
button-dont-save = Don't save
dialog-save-failed = Cannot save
dialog-unsaved-changes = Unsaved changes
dialog-unsaved-changes-text = The changes have not been saved.

## Frames of the warnings and errors; `detail` is written by the lower layers.

missing-label = missing label: `{ $key }` ({ $lang })
source-line = source `{ $source }`: { $detail }
source-more-errors = { $count ->
    [one] source `{ $source }`: { $count } more error
   *[other] source `{ $source }`: { $count } more errors
}
source-more-diagnostics = { $count ->
    [one] source `{ $source }`: { $count } more diagnostic
   *[other] source `{ $source }`: { $count } more diagnostics
}
