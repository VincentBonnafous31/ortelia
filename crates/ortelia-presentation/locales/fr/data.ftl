# Messages of the errors of data files and of the problems of validation, for the user. The
# identifiers and parameters come from `ToUserMessage` in the lower layers; the log keeps their English
# `Display`, which never cites a value of the file.

data-located = { $path } : { $detail }
data-located-found = { $path } : { $detail }, trouvé `{ $found }`
data-unknown-key = clé inconnue
data-wrong-value-type = l'attribut `{ $attribute }` attend une valeur de type `{ $expected }`
data-unknown-class = nom de classe inconnu dans `_type_`
data-ambiguous-class = nom de classe ambigu dans `_type_` : il convient à { $candidates }
data-abstract-class = la classe `{ $class }` est abstraite
data-non-conforming-class = la classe `{ $class }` n'est pas une `{ $expected }`
data-reference-already-set = la référence simple `{ $reference }` contient plus d'un objet
data-syntax = JSON invalide à la ligne { $line }, colonne { $column }
import-no-object = le fichier ne contient ni un objet, ni une liste d'objets
import-schema-no-object = le schéma ne décrit ni un objet, ni une liste d'objets
import-schema-too-big = le schéma décrit plus de { $max } propriétés, ou se répète sans fin
import-too-many-keys = le fichier a plus de { $max } clés différentes : ce sont des données, pas des noms
data-expected-array-of-objects = une liste d'objets était attendue
data-expected-object = un objet était attendu
data-expected-class-name = un nom de classe était attendu
data-expected-text = un texte était attendu
data-expected-array-of-texts = une liste de textes était attendue
data-expected-array-of-values = une liste de valeurs était attendue

# Problems of validation: the rules deduced from the model. The object and the feature are given
# by the line around the message; the faulty value is never cited.
validation-required = { $lower_bound ->
        [one] valeur obligatoire absente
       *[other] au moins { $lower_bound } éléments attendus
    }
validation-pattern = la valeur ne respecte pas le motif `{ $pattern }`
validation-min = la valeur est inférieure au minimum { $min }
validation-max = la valeur est supérieure au maximum { $max }
validation-min-length = { $min ->
        [one] la valeur doit avoir au moins { $min } caractère
       *[other] la valeur doit avoir au moins { $min } caractères
    }
validation-max-length = { $max ->
        [one] la valeur doit avoir au plus { $max } caractère
       *[other] la valeur doit avoir au plus { $max } caractères
    }
validation-too-many-values = au plus { $upper_bound } valeurs attendues
validation-repeated-value = une valeur est répétée, alors que les valeurs doivent être distinctes
validation-duplicate-identifier = identifiant porté par un autre objet
validation-identifier-separator = un identifiant qu'une référence peut désigner ne doit pas contenir `.`, qui sépare les parties d'un nom qualifié
validation-unresolved = `{ $identifier }` ne désigne aucun objet unique de la classe `{ $target }`
validation-ambiguous-reference = `{ $identifier }` est ambigu pour la classe `{ $target }` : il convient à { $candidates }
validation-constraint = Contrainte `{ $name }` non respectée.
image-invalid = le fichier n'est pas un SVG valide
image-linked-file = le SVG désigne un autre fichier ; seule une image incorporée au SVG est acceptée
