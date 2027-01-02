# Messages of the errors and warnings of app.json, for the user. The identifiers and parameters
# come from `ToUserMessage` in ortelia-config; the log keeps their English `Display`.

config-version = unsupported formatVersion `{ $found }` (expected `{ $expected }`)
config-no-model = { $kind ->
    [source] the source
    [presentation] the presentation of
    [chooser] the chooser
    [creator] the creator
    [action] the action
   *[view] the view
} `{ $name }` needs a model, and the application declares none (`model`)
config-no-root = { $kind ->
    [source] the source
    [presentation] the presentation of
    [chooser] the chooser
    [creator] the creator
    [action] the action
   *[view] the view
} `{ $name }` needs a root object, and the application does not declare its class (`model.root`)
config-unknown-root = model.root: no class `{ $class }` in the model
config-ambiguous-class = class name `{ $class }` is ambiguous: it fits { $candidates }
config-abstract-root = model.root: class `{ $class }` is abstract
config-invalid-target = source `{ $source }`: invalid target `{ $target }` (expected `/` or `/r1/.../rn`)
config-unknown-segment = source `{ $source }`: `{ $segment }` is not a containment reference of `{ $class }`
config-list-traversed = source `{ $source }`: `{ $class }.{ $segment }` is a list and cannot be traversed
config-abstract-traversed = source `{ $source }`: `{ $segment }` cannot be traversed, its class `{ $class }` is abstract
config-duplicate-source = two sources have the identifier `{ $id }`
config-source-conflict = sources `{ $first }` and `{ $second }` fill the same branch, or one inside the other
config-no-language = languages: at least one language is needed
config-duplicate-language = languages: `{ $lang }` is declared twice
config-window-size = window.{ $key }: { $value } is out of range ({ $min } to { $max })
config-secondary-window-size = window `{ $window }`: `{ $key }`: { $value } is out of range ({ $min } to { $max })
config-duplicate-window = two windows have the identifier `{ $id }`
config-invalid-data = view `{ $view }`: invalid data `{ $data }` (expected `/r1/.../rn`, the last one a list)
config-unknown-data-segment = view `{ $view }`: `{ $segment }` is not a containment reference of `{ $class }`
config-data-list-traversed = view `{ $view }`: `{ $class }.{ $segment }` is a list and cannot be traversed
config-data-not-list = view `{ $view }`: `{ $segment }` is not a list
config-tree-data-list = view `{ $view }`: `{ $segment }` is a list, and a tree starts from a single object
config-expand-levels = view `{ $view }`: `expandLevels` { $value } is out of range (0 to { $max })
config-unknown-document = view `{ $view }`: unknown document `{ $document }` (expected `ortelia:problems`)
config-problems-table-key = view `{ $view }`: a table of the document of the problems cannot have `{ $key }`
config-key-without-receive = view `{ $view }`: `{ $key }` needs a channel received by the view
config-unknown-widget-class = view `{ $view }`: no class `{ $class }` in the model
config-chart-series-count = view `{ $view }`: `series` must have one series, and only one ({ $count } declared)
config-chart-class = view `{ $view }`: `{ $class }` is neither `{ $list }`, the class of the list, nor one of its subclasses
config-unknown-chart-attribute = view `{ $view }`: `{ $class }` has no attribute `{ $attribute }`
config-chart-time = view `{ $view }`: `{ $attribute }` is neither a `Date` nor a `DateTime`
config-chart-number = view `{ $view }`: `{ $attribute }` is neither an `Int` nor a `Float`
config-chart-list = view `{ $view }`: `{ $attribute }` has several values, and a chart reads a single one
config-threshold-class = view `{ $view }`: a threshold is read in the `{ $class }` that contains the values, but no `{ $class }` can contain a `{ $list }`
config-threshold-without-unit = view `{ $view }`: a fixed threshold needs a `unit`, for that of the values is read in the data
config-unknown-threshold-unit = view `{ $view }`: a threshold has the unknown unit `{ $unit }`
config-other-threshold-unit = view `{ $view }`: `{ $unit }`, the unit of a threshold, does not measure the quantity of the values
config-duplicate-channel = channels: `{ $channel }` is declared twice
config-duplicate-icon = icons: `{ $icon }` is declared twice
config-empty-style-name = styles: a style has an empty name
config-duplicate-style = styles: `{ $style }` is declared twice
config-invalid-color = style `{ $style }`: `{ $code }` is not a colour: `#` then six hexadecimal digits is expected
config-empty-unit-name = units: a quantity or a unit has an empty name
config-reserved-quantity = units: the quantity `{ $quantity }` is reserved to Ortelia
config-duplicate-quantity = units: the quantity `{ $quantity }` is declared twice
config-empty-quantity = units: the quantity `{ $quantity }` has no unit
config-duplicate-unit = units: another unit already has the name `{ $unit }`
config-unit-factor = unit `{ $unit }`: `factor` must be strictly positive
config-unknown-unit = units: `shown` cites the unknown unit `{ $unit }`
config-two-shown-units = units: `shown` has two units of the quantity `{ $quantity }`
config-unknown-channel = view `{ $view }`: no channel `{ $channel }` in `channels`
config-duplicate-receive = view `{ $view }`: `receive` names the channel `{ $channel }` twice
config-split-children = split `{ $split }`: `children` needs at least two contents (it has { $count })
config-tab-stack-children = tab stack `{ $stack }`: `children` needs at least two contents (it has { $count })
config-weight = window: `{ $id }`: `weight` is not a number strictly positive
config-duplicate-content-id = window: `{ $id }` names two contents: views, splits and tab stacks share one set of identifiers
config-unknown-presentation-class = presentation of `{ $class }`: no class `{ $class }` in the model
config-duplicate-presentation = two presentations of the class `{ $class }`
config-in-set = set `{ $set }`: { $detail }
config-duplicate-presentation-set = two sets of presentations are named `{ $set }`
config-unknown-parent-set = set `{ $set }` extends `{ $parent }`, which is not a declared set of presentations
config-presentation-set-cycle = sets of presentations extend each other: { $sets }
config-unknown-widget-set = view `{ $view }`: `{ $set }` is not a declared set of presentations
config-duplicate-chooser = two choosers have the identifier `{ $chooser }`
config-unknown-chooser-set = chooser `{ $chooser }`: `{ $set }` is not a declared set of presentations
config-invalid-chooser-source = chooser `{ $chooser }`: the source `{ $source }` is neither `.`, `..`, `/` nor a path `/r1/…/rn`
config-chooser-start = chooser `{ $chooser }`: it must have either a `source` or `origins`
config-unknown-origin-class = chooser `{ $chooser }`: `origins` names `{ $class }`, which is not a class of the model
config-duplicate-origin = chooser `{ $chooser }`: two origins name the class `{ $class }`
config-unknown-chooser-source-segment = chooser `{ $chooser }`: the source names `{ $segment }`, which is not a reference of `{ $class }`
config-chooser-source-list = chooser `{ $chooser }`: the reference `{ $segment }` of the source is a list, the source must be one object
config-no-selectable-class = chooser `{ $chooser }`: `selectable` names no class
config-unknown-selectable-class = chooser `{ $chooser }`: `selectable` names `{ $class }`, which is not a class of the model
config-chooser-condition = chooser `{ $chooser }`, class `{ $class }`: condition `{ $location }`: { $detail }
config-unknown-feature-chooser = presentation of `{ $class }`: `features` cites the chooser `{ $chooser }` for `{ $path }`, which is not declared
config-feature-chooser-mismatch = presentation of `{ $class }`: the answer of the chooser `{ $chooser }` does not fit `{ $path }`
config-image-attribute = chooser `{ $chooser }`: `{ $file }` is not an attribute of type text of `{ $class }`, other than its identifier
config-image-folder = chooser `{ $chooser }`: the folder `{ $folder }` is not a relative path without `..`, whose parts are joined by `/`
config-unknown-image-library = chooser `{ $chooser }`: the library of images `{ $library }` does not exist, expected `{ $expected }`
config-file-extension = chooser `{ $chooser }`: the extension `{ $extension }` must have only letters and digits, without a dot
config-duplicate-creator = two creators have the identifier `{ $creator }`
config-unknown-creator-set = creator `{ $creator }`: `{ $set }` is not a declared set of presentations
config-list-declaration = { $kind ->
    [chooser] chooser
   *[creator] creator
} `{ $name }`
config-invalid-list-target = { $declaration }: the target `{ $target }` is not a path `/r1/…/rn` whose last reference alone is a list
config-unknown-list-segment = { $declaration }: the target names `{ $segment }`, which is not a reference of `{ $class }`
config-unknown-list-class = { $declaration }: no class `{ $class }` in the model
config-class-not-in-list = { $declaration }: the list `{ $target }` does not accept the class `{ $class }`
config-abstract-list-class = { $declaration }: the class `{ $class }` is abstract
config-list-class-without-identifier = { $declaration }: the class `{ $class }` has no identifier, nothing could designate its objects
config-creator-row-content = creator `{ $creator }`: the form of its class shows the content `{ $content }` in rows or in a table; the creation dialog shows a content in columns only
config-unknown-feature-creator = presentation of `{ $class }`: `features` cites the creator `{ $creator }` for `{ $path }`, which is not declared
config-feature-creator-mismatch = presentation of `{ $class }`: `{ $path }` cannot designate the objects of the creator `{ $creator }`
config-unknown-column = presentation of `{ $class }`: column `{ $path }` is not an attribute of `{ $class }`
config-empty-column = presentation of `{ $class }`: a column of its table has neither `path` nor `of`
config-unknown-column-class = presentation of `{ $class }`: the class `{ $of }` of a column is not in the model
config-column-class-not-container = presentation of `{ $class }`: a column shows the `{ $of }` that contains the row, but no `{ $of }` can contain a `{ $class }`
config-unknown-container-column = presentation of `{ $class }`: column `{ $of }.{ $path }`: `{ $path }` is not an attribute of `{ $of }`
config-duplicate-column = presentation of `{ $class }`: column `{ $path }` appears twice
config-column-width = presentation of `{ $class }`: column `{ $path }`: width { $width } is out of range ({ $min } to { $max })
config-format-not-date = presentation of `{ $class }`: column `{ $path }`: a format applies only to a date or a date-time
config-not-number = presentation of `{ $class }`: column `{ $path }`: `{ $option }` applies only to a number
config-other-quantity = presentation of `{ $class }`: `{ $path }`: `{ $unit }` is not a unit of the quantity of this attribute
config-unit-of-data = presentation of `{ $class }`: `{ $path }`: the unit `{ $unit }` cannot be imposed, for this attribute reads its own in the data (`unitFrom`)
config-decimals = presentation of `{ $class }`: `{ $path }`: { $decimals } decimals is out of range ({ $min } to { $max })
config-invalid-pattern = presentation of `{ $class }`: column `{ $path }`: invalid format `{ $pattern }`: { $error }
config-unknown-label-attribute = presentation of `{ $class }`: label `{ $path }` is not an attribute of `{ $class }`
config-boolean-label = presentation of `{ $class }`: label `{ $path }` is a boolean, which cannot name an object
config-label-path-or-text = presentation of `{ $class }`: the label declares either an attribute (`path`) or a template (`text`), exactly one of them
config-unknown-template-attribute = presentation of `{ $class }`: template `{ $key }` ({ $lang }): `{ $path }` is not an attribute of `{ $class }`
config-boolean-template-attribute = presentation of `{ $class }`: template `{ $key }` ({ $lang }): `{ $path }` is a boolean, which cannot name an object
config-invalid-template = presentation of `{ $class }`: template `{ $key }` ({ $lang }): `{ $text }` has a lone brace, an empty name, or a tag of italics without its pair (a brace is written `{"{{"}` or `{"}}"}`, a part in italics `<i>…</i>`)
config-unknown-feature = presentation of `{ $class }`: feature `{ $path }` is not an attribute of `{ $class }`
config-duplicate-feature = presentation of `{ $class }`: feature `{ $path }` is described twice
config-feature-values-type = presentation of `{ $class }`: feature `{ $path }`: values shown by a text apply only to an integer, a decimal, a date or a date-time
config-invalid-feature-value = presentation of `{ $class }`: feature `{ $path }`: `{ $value }` is not a value of its type (expected a number with a point, a date `yyyy-MM-dd` or a date-time with its offset)
config-duplicate-feature-value = presentation of `{ $class }`: feature `{ $path }`: the value `{ $value }` is cited twice
config-duplicate-value-text = presentation of `{ $class }`: feature `{ $path }`: two values have the same text in `{ $lang }`
config-condition = presentation of `{ $class }`: condition `{ $location }`: { $detail }
config-unknown-icon = presentation of `{ $class }`: `{ $location }`: icon `{ $icon }` is not declared in `icons`
config-empty-icon-section = presentation of `{ $class }`: the section `icon` has no image, no default, no rule and no decoration
config-unknown-style = presentation of `{ $class }`: `{ $location }`: style `{ $style }` is not declared in `styles`
config-empty-style-section = presentation of `{ $class }`: `{ $location }` has no default and no rule
config-unknown-view-style = view `{ $view }`: `{ $location }`: style `{ $style }` is not declared in `styles`
config-view-condition = view `{ $view }`: condition `{ $location }`: { $detail }
config-empty-view-style = view `{ $view }`: `{ $location }` has no default and no rule
config-icon-image = presentation of `{ $class }`: `{ $location }`: `{ $path }` does not lead to an attribute of type text
config-empty-column-icon = presentation of `{ $class }`: column `{ $path }`: `icon` has no image, no default, no rule and no decoration
config-hidden-column = presentation of `{ $class }`: column `{ $path }`: `hideValue` needs an icon
config-no-shown-column = presentation of `{ $class }`: all the columns of its table are `hidden`
config-unnamed-prepared-filter = presentation of `{ $class }`: a prepared filter has an empty name
config-duplicate-prepared-filter = presentation of `{ $class }`: two prepared filters are named `{ $name }`
config-second-active-filter = presentation of `{ $class }`: prepared filter `{ $name }`: another one is already `active`
config-unknown-tree-child = presentation of `{ $class }`: in tree child `{ $path }`, `{ $segment }` is not a reference of `{ $owner }`
config-tree-child-list = presentation of `{ $class }`: in tree child `{ $path }`, reference `{ $segment }` is a list: only the last link may be one
config-not-containment = reference `{ $reference }` of `{ $class }` does not contain its objects: it cannot be a branch of the tree of objects
config-feature-reference = presentation of `{ $class }`: `features` describes the reference `{ $path }`, which only a `chooser`, a `creator` and `removable` can describe
config-feature-removable = presentation of `{ $class }`: `features` gives `removable` to `{ $path }`, which is not a containment reference with several objects
config-feature-list = presentation of `{ $class }`: feature `{ $path }`: `{ $key }` does not apply to an attribute with several values
config-several-values = `{ $class }.{ $path }` has several values, and a single one is read here
config-duplicate-tree-child = presentation of `{ $class }`: tree child `{ $path }` appears twice
config-tree-child-class = presentation of `{ $class }`: tree child `{ $path }`: `{ $only }` is neither `{ $target }` nor one of its subclasses
config-window-tree-child = view `{ $view }`: in a tree of the window, tree child `{ $path }` of `{ $class }` must be a single containment reference, without `class` nor `when`
config-unknown-sort-column = presentation of `{ $class }`: the sort names `{ $path }`, which is not a column of the table
config-duplicate-sort = presentation of `{ $class }`: `{ $path }` appears twice in the sort
config-unknown-field = presentation of `{ $class }`: { $location }: field `{ $path }` is not an attribute of `{ $class }`
config-other-model-file = model.file: `{ $file }` is not the model opened in the design window: the configuration is only checked against that one
config-no-tab = presentation of `{ $class }`: { $location }: `tabs` has no tab
config-content-widget = presentation of `{ $class }`: { $location }: field `{ $path }` shows a content and accepts only the widgets `ContentTable`, `ContentColumns`, `ContentForm`, `ContentTree` and `ContentWithForm`
config-content-not-a-list = presentation of `{ $class }`: { $location }: field `{ $path }` cannot have the widget `{ $widget }`: it is not a list
config-content-list = presentation of `{ $class }`: { $location }: field `{ $path }` cannot have the widget `{ $widget }`: it is a list
config-content-no-class = presentation of `{ $class }`: { $location }: field `{ $path }` cannot have the widget `{ $widget }`: no concrete class suits it
config-content-not-one-class = presentation of `{ $class }`: { $location }: field `{ $path }` cannot have the widget `{ $widget }`: its objects are not all of one concrete class
config-content-no-column = presentation of `{ $class }`: { $location }: field `{ $path }` cannot have the widget `{ $widget }`: the forms of its rows give no column, and the content `{ $content }` is shown for the row selected only
config-content-toolbar-unknown-action = presentation of `{ $class }`: { $location }: no action `{ $action }` in `actions`
config-content-toolbar-duplicate-action = presentation of `{ $class }`: { $location }: the action `{ $action }` is cited twice in the same list
config-content-toolbar-widget-action = presentation of `{ $class }`: { $location }: the action `{ $action }` needs the selection of a widget; this toolbar accepts only actions of the window
config-content-toolbar-empty-menu = presentation of `{ $class }`: { $location }: the menu `{ $label }` has no entry
config-content-toolbar-entry = presentation of `{ $class }`: { $location }: an entry `{ $entry }` must be placed in a menu
config-content-tree-child = presentation of `{ $class }`: { $location }: field `{ $path }`: in the tree of a content, tree child `{ $child }` must be a single containment reference, without `inline`, `class` nor `when`
config-content-fill-unknown-class = presentation of `{ $class }`: { $location }: field `{ $path }`: `fill.class`: no class `{ $added }` in the model
config-content-fill-class = presentation of `{ $class }`: { $location }: field `{ $path }`: `fill.class`: `{ $added }` is not a concrete class that the tree can show
config-content-fill-attribute = presentation of `{ $class }`: { $location }: field `{ $path }`: `fill.attribute`: `{ $attribute }` is not an attribute of type text
config-content-fill-unknown-chooser = presentation of `{ $class }`: { $location }: field `{ $path }`: `fill.chooser`: no chooser `{ $chooser }` in `choosers`
config-content-fill-chooser = presentation of `{ $class }`: { $location }: field `{ $path }`: `fill.chooser`: `{ $chooser }` is not a tree chooser that answers by a path
config-content-row-per = presentation of `{ $class }`: { $location }: field `{ $path }`: `rowPer`: `{ $reference }` is not a single non-containment reference
config-content-row-per-ordered = presentation of `{ $class }`: { $location }: field `{ $path }`: `rowPer`: the list is ordered
config-content-row-per-bounded = presentation of `{ $class }`: { $location }: field `{ $path }`: `rowPer`: the list has an upper bound
config-content-row-per-class = presentation of `{ $class }`: { $location }: field `{ $path }`: `rowPer`: its objects are not all of one concrete class
config-unknown-prefill = presentation of `{ $class }`: { $location }: field `{ $path }`: `prefill`: `{ $prefill }` does not exist, expected `{ $expected }`
config-prefill-target = presentation of `{ $class }`: { $location }: field `{ $path }`: `{ $prefill }` fills the sections of a presentation only
config-prefill-target-menu-bar = presentation of `{ $class }`: { $location }: field `{ $path }`: `{ $prefill }` fills the menu bar of a window only
config-content-columns-by = presentation of `{ $class }`: { $location }: field `{ $path }`: `by`: `{ $by }` is not a single non-containment reference
config-content-columns-value = presentation of `{ $class }`: { $location }: field `{ $path }`: `value`: `{ $value }` is not an attribute
config-widget-mismatch = presentation of `{ $class }`: { $location }: field `{ $path }`: widget `{ $widget }` cannot show a value of type `{ $attr_type }`
config-span-out-of-grid = presentation of `{ $class }`: { $location }: `span` { $span } is out of the grid (1 to { $columns } { $columns ->
        [one] column
       *[other] columns
    })
config-grow-value = presentation of `{ $class }`: { $location }: `grow` of column { $number } of `columns` is not a number positive or zero
config-text-area-rows = presentation of `{ $class }`: { $location }: `rows` { $rows } is out of range ({ $min } to { $max })
config-field-pattern = presentation of `{ $class }`: { $location }: field `{ $path }`: invalid format `{ $pattern }`: { $error }
config-undeclared-label-language = labels: the language `{ $lang }` of a text of `{ $label }` is not in `languages`
config-duplicate-label-language = labels: `{ $label }` has two texts in the language `{ $lang }`
config-duplicate-text = labels: two texts have the key `{ $key }`
config-text-key = labels: `{ $key }` is not the key of a text: a key is not empty, and has no `.`
config-duplicate-action = actions: two actions have the identifier `{ $id }`
config-unknown-action-class = action `{ $action }`: no class `{ $class }` in the model
config-unknown-action-source = action `{ $action }`: no source `{ $source }`
config-unknown-action-window = action `{ $action }`: no window `{ $window }` in `windows`
config-action-source-not-file = action `{ $action }`: the source `{ $source }` is not read from a file
config-model-imports-of = source `{ $source }`: `of` must name a source of kind `File` that reads a model of Ortelia, which `{ $of }` is not
config-model-imports-target = source `{ $source }`: the target `{ $target }` must be a containment list of models
config-unknown-action-reference = action `{ $action }`: `{ $reference }` is not a containment reference of `{ $class }`
config-abstract-action-class = action `{ $action }`: class `{ $class }` is abstract, and cannot be created
config-action-class-mismatch = action `{ $action }`: class `{ $class }` cannot be held by the reference `{ $reference }`
config-invalid-shortcut = action `{ $action }`: invalid shortcut `{ $shortcut }` (expected `Ctrl`, `Shift`, `Alt` in this order, then a key, separated by `+`)
config-window-shortcut-taken = shortcut `{ $shortcut }` of an action of the window is shared by the actions { $actions }
config-unknown-action = view `{ $view }`: no action `{ $action }` in `actions`
config-duplicate-widget-action = view `{ $view }`: the action `{ $action }` is cited twice in the same list
config-empty-menu = view `{ $view }`: the menu `{ $label }` has no entry
config-entry-outside-menu = view `{ $view }`: an entry `{ $entry }` must be placed in a menu
config-menu-bar-unknown-action = menu bar: no action `{ $action }` in `actions`
config-menu-bar-duplicate-action = menu bar: the action `{ $action }` is cited twice in the same list
config-menu-bar-empty-menu = menu bar: the menu `{ $label }` has no entry
config-menu-bar-not-menu = menu bar: an entry `{ $entry }` is at its first level, where only menus are allowed
config-menu-bar-widget-action = menu bar: the action `{ $action }` needs the selection of a widget, and cannot be in the menu bar
config-table-action-mismatch = view `{ $view }`: the action `{ $action }` can never apply to the list of the table
config-tree-action-hidden = view `{ $view }`: the action `{ $action }` creates in a reference that the tree does not show
config-tree-export = view `{ $view }`: the action `{ $action }` exports a table, a tree cannot propose it
config-duplicate-shortcut = view `{ $view }`: two actions have the shortcut `{ $shortcut }`

## Warnings

config-unknown-element-label = labels: `{ $element }` names no class, attribute, reference or enum literal of the model
config-unknown-element-label-of-class = labels: `{ $element }` names no attribute or reference of a class `{ $class }` of the model
config-ambiguous-element-label = labels: `{ $name }` is ambiguous: it fits { $candidates }
config-duplicate-element-label = labels: `{ $element }` already has a label: the first one is kept
config-unused-text = labels: nothing cites the text `{ $key }`
config-text-to-translate =
    { $count ->
        [one] text to translate in the language { $languages }
       *[other] texts to translate in the languages { $languages }
    }
config-constraint-message = no text has the key `{ $key }`: the message of the constraint cannot be shown
config-channel-without-sender = channel `{ $channel }` is received, but no widget sends on it
config-unused-channel = channel `{ $channel }` is neither sent nor received
config-unused-icon = icon `{ $icon }` is cited by no presentation
config-unused-style = style `{ $style }` is cited by no presentation
config-window-never-opened = window `{ $window }`: no entry outside it opens it, so it could not be reopened
config-icon-unreadable = icon `{ $icon }`: { $detail }

## Errors of a date format

pattern-unknown-field = unknown field `{ $run }`
pattern-unclosed-quote = unclosed quote
pattern-time-in-date = field `{ $run }` is a time, and the value is a date
