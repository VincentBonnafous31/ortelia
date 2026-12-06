# Messages of the errors and diagnostics of data files, for the user. The identifiers and
# parameters come from `ToUserMessage` in the lower layers; the log keeps their English
# `Display`, which never cites a value of the file.

data-located = { $path }: { $detail }
data-located-found = { $path }: { $detail }, found `{ $found }`
data-unknown-key = unknown key
data-wrong-value-type = attribute `{ $attribute }` expects a value of type `{ $expected }`
data-unknown-class = unknown class name in `_type_`
data-abstract-class = class `{ $class }` is abstract
data-non-conforming-class = class `{ $class }` is not a `{ $expected }`
data-reference-already-set = single reference `{ $reference }` holds more than one object
data-syntax = invalid JSON at line { $line }, column { $column }
data-expected-array-of-objects = expected an array of objects
data-expected-object = expected an object
data-expected-class-name = expected a class name
data-expected-text = expected a text
data-expected-array-of-texts = expected an array of texts
data-missing-required = required attribute `{ $attribute }` has no value
data-unresolved-reference = no object of class `{ $target }` has the identifier `{ $identifier }`
data-ambiguous-reference = several objects of class `{ $target }` have the identifier `{ $identifier }`
