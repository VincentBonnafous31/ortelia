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

## Status bar

status-warnings = { $count ->
    [one] ⚠ { $count } warning
   *[other] ⚠ { $count } warnings
}

## Menu bar

menu-view = View
menu-language = Language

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
