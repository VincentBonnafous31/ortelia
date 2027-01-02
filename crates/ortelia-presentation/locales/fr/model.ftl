# Messages of the errors of model files, and of the JSON errors of the configuration files, for
# the user. The identifiers and parameters come from `ToUserMessage` in the lower layers; the
# log keeps their English `Display`.

## JSON errors of the configuration files (app.json, model files)

json-position = ligne { $line }, colonne { $column } : { $detail }
json-eof-in-list = fin du fichier au milieu d'une liste
json-eof-in-object = fin du fichier au milieu d'un objet
json-eof-in-string = fin du fichier au milieu d'un texte
json-eof-in-value = fin du fichier à la place d'une valeur
json-expected-colon = `:` attendu
json-expected-comma-or-bracket = `,` ou `]` attendu
json-expected-comma-or-brace = `,` ou `{ "}" }` attendu
json-expected-ident = mot inconnu (`true`, `false` ou `null` attendu)
json-expected-value = valeur attendue
json-expected-double-quote = guillemet `"` attendu
json-invalid-escape = séquence d'échappement invalide
json-invalid-number = nombre invalide
json-number-out-of-range = nombre hors limites
json-invalid-unicode-code-point = caractère Unicode invalide
json-control-character-in-string = caractère de contrôle dans un texte
json-key-must-be-a-string = une clé doit être un texte entre guillemets
json-expected-numeric-key = une clé doit être un nombre entre guillemets
json-float-key-must-be-finite = une clé décimale doit être finie
json-lone-surrogate = demi-caractère Unicode isolé dans une séquence d'échappement
json-trailing-comma = virgule en trop
json-trailing-characters = caractères après la fin des données
json-unexpected-end-of-hex-escape = séquence d'échappement hexadécimale incomplète
json-recursion-limit-exceeded = imbrication trop profonde
json-unknown-key = clé inconnue `{ $key }` (clés permises : { $expected })
json-unknown-key-none = clé inconnue `{ $key }` (aucune clé permise)
json-missing-key = clé `{ $key }` manquante
json-unknown-value = valeur inconnue `{ $value }` (valeurs permises : { $expected })
json-unknown-value-none = valeur inconnue `{ $value }` (aucune valeur permise)
json-duplicate-key = clé `{ $key }` en double
json-wrong-type = valeur d'un type incorrect : { $found }, attendu : { $expected }
json-wrong-value = valeur incorrecte : { $found }, attendu : { $expected }
json-other = { $message }

## Model files

model-file = { $file } : { $detail }
model-version = version de format `{ $found }` non prise en charge (`{ $expected }` attendue)
model-duplicate-class = classe `{ $name }` déclarée deux fois
model-duplicate-type = type `{ $name }` déclaré deux fois
model-ambiguous-name = nom `{ $name }` ambigu : il convient à { $candidates }
model-unknown-super-class = classe `{ $class }` : classe mère `{ $super_class }` inconnue
model-inheritance-cycle = cycle d'héritage : { $classes }
model-unknown-type = `{ $class }.{ $feature }` : type `{ $type_name }` inconnu
model-data-type-base = type dérivé `{ $name }` : son type de base `{ $base_type }` n'est pas un type de base (String, Int, Float, Boolean, Date ou DateTime)
model-duplicate-feature = classe `{ $class }` : `{ $name }` est déjà déclaré dans la classe `{ $declared_in }`
model-identifier-list = `{ $class }.{ $attribute }` : un identifiant ne peut pas avoir plusieurs valeurs
model-list-default-value = `{ $class }.{ $attribute }` : un attribut à plusieurs valeurs ne peut pas avoir de valeur par défaut
model-two-units = `{ $class }.{ $attribute }` : une unité et une unité lue sur un conteneur s'excluent
model-unit-from-class = `{ $class }.{ $attribute }` : l'unité est lue sur la classe `{ $of }`, inconnue
model-unit-from-attribute = `{ $class }.{ $attribute }` : l'unité est lue dans `{ $path }`, que la classe `{ $of }` n'a pas
model-unit-from-not-text = `{ $class }.{ $attribute }` : l'unité est lue dans `{ $of }.{ $path }`, qui n'est pas un texte seul (type String, une valeur)
model-invalid-default-value = `{ $class }.{ $attribute }` : la valeur par défaut `{ $value }` n'est pas une valeur du type `{ $type_name }`
model-invalid-bounds = `{ $class }.{ $feature }` : bornes incohérentes (lowerBound { $lower }, upperBound { $upper })
model-duplicate-literal = énuméré `{ $enum_name }` : littéral `{ $literal }` déclaré deux fois
model-duplicate-literal-text = énuméré `{ $enum_name }` : deux littéraux ont le texte `{ $text }` dans les fichiers de données
model-duplicate-identifier = classe `{ $class }` : deux attributs identifiants, `{ $first }` et `{ $second }`
model-target-without-identifier = `{ $class }.{ $reference }` : la classe cible `{ $target }` n'a pas d'attribut identifiant
model-identifier-not-text = `{ $reference }` : l'identifiant `{ $target }.{ $attribute }` n'est pas un texte
model-coordinate-type = type dérivé `{ $data_type }` : une coordonnée a pour type de base Float
model-coordinate-unit = `{ $name }` : l'unité d'une coordonnée est `deg` ou `rad`
model-invalid-pattern = type dérivé `{ $data_type }` : `{ $pattern }` n'est pas une expression régulière valide
model-constraint = classe `{ $class }` : contrainte `{ $constraint }` : condition `{ $location }` : { $detail }
model-duplicate-constraint = classe `{ $class }` : deux contraintes s'appellent `{ $constraint }`
model-reserved-package = le package `{ $name }` est réservé au métamodèle intégré à Ortelia
model-not-imported = `{ $name }` est déclaré dans `{ $file }`, que ce fichier n'importe pas
model-unknown-builtin = `{ $name }` ne désigne aucun modèle intégré à Ortelia
model-import-not-found = import `{ $import }` : fichier introuvable
model-import-unreadable = import `{ $import }` : { $detail }
model-import-cycle = cycle d'imports : { $files }
model-import-not-model-data = import `{ $import }` : le fichier ne se lit pas comme un modèle
model-too-large = trop { $what ->
        [classes] de classes
        [enums] d'énumérés
        [attributes] d'attributs
       *[references] de références
    } dans le modèle

## Conditions (the class and the location are given by the message around them)

condition-unknown-segment = chemin `{ $path }` : `{ $segment }` n'est ni un attribut ni une référence de `{ $class }`
condition-list-in-path = chemin `{ $path }` : `{ $segment }` est une référence multiple, qu'un chemin ne peut pas suivre
condition-attribute-in-path = chemin `{ $path }` : `{ $segment }` est un attribut, qu'un chemin ne peut pas suivre
condition-not-an-attribute = `{ $path }` n'est pas un attribut
condition-containment-not-set = `{ $path }` est une référence de contenance : `IsSet` teste un attribut ou une référence non contenante
condition-not-a-single-reference = `{ $path }` n'est pas une référence simple
condition-invalid-value = `{ $value }` n'est pas une valeur du type de `{ $path }`
condition-operator-not-allowed = `{ $op }` ne peut pas comparer `{ $path }` : son type ne le permet pas
condition-operator-on-list = `{ $op }` ne peut pas comparer `{ $path }`, qui a plusieurs valeurs : seul `CONTAINS` le peut
condition-list-not-allowed = `{ $kind }` ne peut pas lire `{ $path }`, qui a plusieurs valeurs
condition-in-not-allowed = `In` ne peut pas tester `{ $path }` : seul un texte, un entier, une date ou un énuméré le peut
condition-different-types = `{ $path }` et `{ $other }` ne sont pas du même type
condition-empty-list = `{ $kind }` a une liste vide
condition-unknown-class = la classe `{ $class }` n'est pas dans le modèle
condition-ambiguous-class = le nom de classe `{ $class }` est ambigu : il convient à { $candidates }
condition-not-imported = la classe `{ $class }` est déclarée dans `{ $file }`, que ce fichier n'importe pas
condition-unknown-sibling = `{ $name }` n'est pas une référence de contenance qui peut tenir les voisins de l'objet
condition-cycle-impossible = suivre `{ $path }` ne peut jamais ramener à l'objet : sa classe cible n'est liée à celle de la condition par aucun héritage
