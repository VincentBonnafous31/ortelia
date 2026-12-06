# Messages of the errors and diagnostics of data files, for the user. The identifiers and
# parameters come from `ToUserMessage` in the lower layers; the log keeps their English
# `Display`, which never cites a value of the file.

data-located = { $path } : { $detail }
data-located-found = { $path } : { $detail }, trouvé `{ $found }`
data-unknown-key = clé inconnue
data-wrong-value-type = l'attribut `{ $attribute }` attend une valeur de type `{ $expected }`
data-unknown-class = nom de classe inconnu dans `_type_`
data-abstract-class = la classe `{ $class }` est abstraite
data-non-conforming-class = la classe `{ $class }` n'est pas une `{ $expected }`
data-reference-already-set = la référence simple `{ $reference }` contient plus d'un objet
data-syntax = JSON invalide à la ligne { $line }, colonne { $column }
data-expected-array-of-objects = une liste d'objets était attendue
data-expected-object = un objet était attendu
data-expected-class-name = un nom de classe était attendu
data-expected-text = un texte était attendu
data-expected-array-of-texts = une liste de textes était attendue
data-missing-required = l'attribut obligatoire `{ $attribute }` n'a pas de valeur
data-unresolved-reference = aucun objet de la classe `{ $target }` n'a l'identifiant `{ $identifier }`
data-ambiguous-reference = plusieurs objets de la classe `{ $target }` ont l'identifiant `{ $identifier }`
