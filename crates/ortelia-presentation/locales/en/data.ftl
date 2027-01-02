# Messages of the errors of data files and of the problems of validation, for the user. The
# identifiers and parameters come from `ToUserMessage` in the lower layers; the log keeps their English
# `Display`, which never cites a value of the file.

data-located = { $path }: { $detail }
data-located-found = { $path }: { $detail }, found `{ $found }`
data-unknown-key = unknown key
data-wrong-value-type = attribute `{ $attribute }` expects a value of type `{ $expected }`
data-unknown-class = unknown class name in `_type_`
data-ambiguous-class = ambiguous class name in `_type_`: it fits { $candidates }
data-abstract-class = class `{ $class }` is abstract
data-non-conforming-class = class `{ $class }` is not a `{ $expected }`
data-reference-already-set = single reference `{ $reference }` holds more than one object
data-syntax = invalid JSON at line { $line }, column { $column }
import-no-object = the file holds neither an object nor a list of objects
import-schema-no-object = the schema describes neither an object nor a list of objects
import-schema-too-big = the schema describes more than { $max } properties, or repeats itself endlessly
import-too-many-keys = the file has more than { $max } different keys: they are data, not names
data-expected-array-of-objects = expected an array of objects
data-expected-object = expected an object
data-expected-class-name = expected a class name
data-expected-text = expected a text
data-expected-array-of-texts = expected an array of texts
data-expected-array-of-values = expected an array of values

# Problems of validation: the rules deduced from the model. The object and the feature are given
# by the line around the message; the faulty value is never cited.
validation-required = { $lower_bound ->
        [one] required value missing
       *[other] at least { $lower_bound } elements expected
    }
validation-pattern = value does not match the pattern `{ $pattern }`
validation-min = value below the minimum { $min }
validation-max = value above the maximum { $max }
validation-min-length = { $min ->
        [one] value must have at least { $min } character
       *[other] value must have at least { $min } characters
    }
validation-max-length = { $max ->
        [one] value must have at most { $max } character
       *[other] value must have at most { $max } characters
    }
validation-too-many-values = at most { $upper_bound } values expected
validation-repeated-value = a value is repeated, though the values must be distinct
validation-duplicate-identifier = identifier carried by another object
validation-identifier-separator = an identifier that a reference can designate must not contain `.`, which separates the parts of a qualified name
validation-unresolved = `{ $identifier }` designates no single object of class `{ $target }`
validation-ambiguous-reference = `{ $identifier }` is ambiguous for class `{ $target }`: it fits { $candidates }
validation-constraint = Constraint `{ $name }` not satisfied.
image-invalid = the file is not a valid SVG
image-linked-file = the SVG refers to another file; only an image embedded in the SVG is accepted
