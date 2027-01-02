# Messages of the errors of model files, and of the JSON errors of the configuration files, for
# the user. The identifiers and parameters come from `ToUserMessage` in the lower layers; the
# log keeps their English `Display`.

## JSON errors of the configuration files (app.json, model files)

json-position = line { $line }, column { $column }: { $detail }
json-eof-in-list = end of file in the middle of a list
json-eof-in-object = end of file in the middle of an object
json-eof-in-string = end of file in the middle of a string
json-eof-in-value = end of file where a value was expected
json-expected-colon = `:` expected
json-expected-comma-or-bracket = `,` or `]` expected
json-expected-comma-or-brace = `,` or `{ "}" }` expected
json-expected-ident = unknown word (`true`, `false` or `null` expected)
json-expected-value = value expected
json-expected-double-quote = double quote `"` expected
json-invalid-escape = invalid escape sequence
json-invalid-number = invalid number
json-number-out-of-range = number out of range
json-invalid-unicode-code-point = invalid Unicode code point
json-control-character-in-string = control character in a string
json-key-must-be-a-string = a key must be a string in double quotes
json-expected-numeric-key = a key must be a number in double quotes
json-float-key-must-be-finite = a float key must be finite
json-lone-surrogate = lone surrogate in an escape sequence
json-trailing-comma = trailing comma
json-trailing-characters = characters after the end of the data
json-unexpected-end-of-hex-escape = incomplete hexadecimal escape sequence
json-recursion-limit-exceeded = nesting too deep
json-unknown-key = unknown key `{ $key }` (allowed keys: { $expected })
json-unknown-key-none = unknown key `{ $key }` (no key allowed)
json-missing-key = missing key `{ $key }`
json-unknown-value = unknown value `{ $value }` (allowed values: { $expected })
json-unknown-value-none = unknown value `{ $value }` (no value allowed)
json-duplicate-key = duplicate key `{ $key }`
json-wrong-type = value of a wrong type: { $found }, expected: { $expected }
json-wrong-value = invalid value: { $found }, expected: { $expected }
json-other = { $message }

## Model files

model-file = { $file }: { $detail }
model-version = unsupported formatVersion `{ $found }` (expected `{ $expected }`)
model-duplicate-class = class `{ $name }` is declared twice
model-duplicate-type = type `{ $name }` is declared twice
model-ambiguous-name = name `{ $name }` is ambiguous: it fits { $candidates }
model-unknown-super-class = class `{ $class }`: unknown super class `{ $super_class }`
model-inheritance-cycle = inheritance cycle: { $classes }
model-unknown-type = `{ $class }.{ $feature }`: unknown type `{ $type_name }`
model-data-type-base = data type `{ $name }`: its base type `{ $base_type }` is not a base type (String, Int, Float, Boolean, Date or DateTime)
model-duplicate-feature = class `{ $class }`: `{ $name }` is already declared in class `{ $declared_in }`
model-identifier-list = `{ $class }.{ $attribute }`: an identifier cannot have several values
model-list-default-value = `{ $class }.{ $attribute }`: an attribute that has several values cannot have a default value
model-two-units = `{ $class }.{ $attribute }`: a unit and a unit read on a container exclude each other
model-unit-from-class = `{ $class }.{ $attribute }`: its unit is read on the unknown class `{ $of }`
model-unit-from-attribute = `{ $class }.{ $attribute }`: its unit is read in `{ $path }`, which class `{ $of }` does not have
model-unit-from-not-text = `{ $class }.{ $attribute }`: its unit is read in `{ $of }.{ $path }`, which is not a single text (type String, one value)
model-invalid-default-value = `{ $class }.{ $attribute }`: default value `{ $value }` is not a value of type `{ $type_name }`
model-invalid-bounds = `{ $class }.{ $feature }`: invalid bounds (lowerBound { $lower }, upperBound { $upper })
model-duplicate-literal = enum `{ $enum_name }`: literal `{ $literal }` is declared twice
model-duplicate-literal-text = enum `{ $enum_name }`: two literals have the text `{ $text }` in the data files
model-duplicate-identifier = class `{ $class }`: two identifier attributes, `{ $first }` and `{ $second }`
model-target-without-identifier = `{ $class }.{ $reference }`: target class `{ $target }` has no identifier attribute
model-identifier-not-text = `{ $reference }`: identifier `{ $target }.{ $attribute }` is not a text
model-coordinate-type = data type `{ $data_type }`: the base type of a coordinate is Float
model-coordinate-unit = `{ $name }`: the unit of a coordinate is `deg` or `rad`
model-invalid-pattern = data type `{ $data_type }`: `{ $pattern }` is not a valid regular expression
model-constraint = class `{ $class }`: constraint `{ $constraint }`: condition `{ $location }`: { $detail }
model-duplicate-constraint = class `{ $class }`: two constraints are named `{ $constraint }`
model-reserved-package = package `{ $name }` is reserved to the metamodel built into Ortelia
model-not-imported = `{ $name }` is declared in `{ $file }`, which this file does not import
model-unknown-builtin = `{ $name }` is no model built into Ortelia
model-import-not-found = import `{ $import }`: file not found
model-import-unreadable = import `{ $import }`: { $detail }
model-import-cycle = cycle of imports: { $files }
model-import-not-model-data = import `{ $import }`: the file cannot be read as a model
model-too-large = too many { $what ->
        [classes] classes
        [enums] enums
        [attributes] attributes
       *[references] references
    } in the model

## Conditions (the class and the location are given by the message around them)

condition-unknown-segment = path `{ $path }`: `{ $segment }` is neither an attribute nor a reference of `{ $class }`
condition-list-in-path = path `{ $path }`: `{ $segment }` is a multiple reference, which a path cannot follow
condition-attribute-in-path = path `{ $path }`: `{ $segment }` is an attribute, which a path cannot follow
condition-not-an-attribute = `{ $path }` is not an attribute
condition-containment-not-set = `{ $path }` is a containment reference: `IsSet` tests an attribute or a non-containment reference
condition-not-a-single-reference = `{ $path }` is not a single reference
condition-invalid-value = `{ $value }` is not a value of the type of `{ $path }`
condition-operator-not-allowed = `{ $op }` cannot compare `{ $path }`: its type does not allow it
condition-operator-on-list = `{ $op }` cannot compare `{ $path }`, which has several values: only `CONTAINS` can
condition-list-not-allowed = `{ $kind }` cannot read `{ $path }`, which has several values
condition-in-not-allowed = `In` cannot test `{ $path }`: only a text, an integer, a date or an enum can be
condition-different-types = `{ $path }` and `{ $other }` are not of the same type
condition-empty-list = `{ $kind }` has an empty list
condition-unknown-class = class `{ $class }` is not in the model
condition-ambiguous-class = class name `{ $class }` is ambiguous: it fits { $candidates }
condition-not-imported = class `{ $class }` is declared in `{ $file }`, which this file does not import
condition-unknown-sibling = `{ $name }` is no containment reference that can hold the neighbours of the object
condition-cycle-impossible = following `{ $path }` can never come back to the object: its target class is related to the class of the condition by no inheritance
