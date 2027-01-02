# Messages of the errors and warnings of app.json, for the user. The identifiers and parameters
# come from `ToUserMessage` in ortelia-config; the log keeps their English `Display`.

config-version = version de format `{ $found }` non prise en charge (`{ $expected }` attendue)
config-no-model = { $kind ->
    [source] la source
    [presentation] la présentation de
    [chooser] le sélecteur
    [creator] le créateur
    [action] l'action
   *[view] la vue
} `{ $name }` a besoin d'un modèle, et l'application n'en déclare pas (`model`)
config-no-root = { $kind ->
    [source] la source
    [presentation] la présentation de
    [chooser] le sélecteur
    [creator] le créateur
    [action] l'action
   *[view] la vue
} `{ $name }` a besoin d'une racine, et l'application n'en déclare pas la classe (`model.root`)
config-unknown-root = model.root : aucune classe `{ $class }` dans le modèle
config-ambiguous-class = le nom de classe `{ $class }` est ambigu : il convient à { $candidates }
config-abstract-root = model.root : la classe `{ $class }` est abstraite
config-invalid-target = source `{ $source }` : cible `{ $target }` invalide (`/` ou `/r1/.../rn` attendu)
config-unknown-segment = source `{ $source }` : `{ $segment }` n'est pas une référence de contenance de `{ $class }`
config-list-traversed = source `{ $source }` : `{ $class }.{ $segment }` est une liste et ne peut pas être traversée
config-abstract-traversed = source `{ $source }` : `{ $segment }` ne peut pas être traversé, sa classe `{ $class }` est abstraite
config-duplicate-source = deux sources ont l'identifiant `{ $id }`
config-source-conflict = les sources `{ $first }` et `{ $second }` remplissent la même branche, ou l'une est dans l'autre
config-no-language = languages : il faut au moins une langue
config-duplicate-language = languages : `{ $lang }` est déclarée deux fois
config-window-size = window.{ $key } : { $value } est hors limites ({ $min } à { $max })
config-secondary-window-size = fenêtre `{ $window }` : `{ $key }` : { $value } est hors limites ({ $min } à { $max })
config-duplicate-window = deux fenêtres ont l'identifiant `{ $id }`
config-invalid-data = vue `{ $view }` : données `{ $data }` invalides (`/r1/.../rn` attendu, le dernier une liste)
config-unknown-data-segment = vue `{ $view }` : `{ $segment }` n'est pas une référence de contenance de `{ $class }`
config-data-list-traversed = vue `{ $view }` : `{ $class }.{ $segment }` est une liste et ne peut pas être traversée
config-data-not-list = vue `{ $view }` : `{ $segment }` n'est pas une liste
config-unknown-widget-class = vue `{ $view }` : aucune classe `{ $class }` dans le modèle
config-tree-data-list = vue `{ $view }` : `{ $segment }` est une liste, et un arbre part d'un seul objet
config-expand-levels = vue `{ $view }` : `expandLevels` { $value } est hors limites (0 à { $max })
config-unknown-document = vue `{ $view }` : document `{ $document }` inconnu (attendu : `ortelia:problems`)
config-problems-table-key = vue `{ $view }` : une table du document des problèmes ne peut pas avoir `{ $key }`
config-key-without-receive = vue `{ $view }` : `{ $key }` demande un canal reçu par la vue
config-chart-series-count = vue `{ $view }` : `series` doit avoir une série, et une seule ({ $count } déclarées)
config-chart-class = vue `{ $view }` : `{ $class }` n'est ni `{ $list }`, la classe de la liste, ni l'une de ses sous-classes
config-unknown-chart-attribute = vue `{ $view }` : `{ $class }` n'a pas d'attribut `{ $attribute }`
config-chart-time = vue `{ $view }` : `{ $attribute }` n'est ni un `Date`, ni un `DateTime`
config-chart-number = vue `{ $view }` : `{ $attribute }` n'est ni un `Int`, ni un `Float`
config-chart-list = vue `{ $view }` : `{ $attribute }` a plusieurs valeurs, et une courbe n'en lit qu'une
config-threshold-class = vue `{ $view }` : un seuil est lu dans le `{ $class }` qui contient les valeurs, mais aucun `{ $class }` ne peut contenir un `{ $list }`
config-threshold-without-unit = vue `{ $view }` : un seuil fixe doit avoir une unité (`unit`), car celle des valeurs est lue dans les données
config-unknown-threshold-unit = vue `{ $view }` : un seuil a l'unité inconnue `{ $unit }`
config-other-threshold-unit = vue `{ $view }` : `{ $unit }`, l'unité d'un seuil, ne mesure pas la grandeur des valeurs
config-duplicate-channel = channels : `{ $channel }` est déclaré deux fois
config-duplicate-icon = icons : `{ $icon }` est déclarée deux fois
config-empty-style-name = styles : un style a un nom vide
config-duplicate-style = styles : `{ $style }` est déclaré deux fois
config-invalid-color = style `{ $style }` : `{ $code }` n'est pas une couleur : il faut `#` suivi de six chiffres hexadécimaux
config-empty-unit-name = units : une grandeur ou une unité a un nom vide
config-reserved-quantity = units : la grandeur `{ $quantity }` est réservée à Ortelia
config-duplicate-quantity = units : la grandeur `{ $quantity }` est déclarée deux fois
config-empty-quantity = units : la grandeur `{ $quantity }` n'a pas d'unité
config-duplicate-unit = units : une autre unité a déjà le nom `{ $unit }`
config-unit-factor = unité `{ $unit }` : `factor` doit être strictement positif
config-unknown-unit = units : `shown` cite l'unité inconnue `{ $unit }`
config-two-shown-units = units : `shown` a deux unités de la grandeur `{ $quantity }`
config-unknown-channel = vue `{ $view }` : aucun canal `{ $channel }` dans `channels`
config-duplicate-receive = vue `{ $view }` : `receive` nomme deux fois le canal `{ $channel }`
config-split-children = split `{ $split }` : `children` demande au moins deux contenus (il en a { $count })
config-tab-stack-children = pile d'onglets `{ $stack }` : `children` demande au moins deux contenus (elle en a { $count })
config-weight = fenêtre : `{ $id }` : `weight` n'est pas un nombre strictement positif
config-duplicate-content-id = fenêtre : `{ $id }` nomme deux contenus : vues, splits et piles d'onglets partagent les mêmes identifiants
config-unknown-presentation-class = présentation de `{ $class }` : aucune classe `{ $class }` dans le modèle
config-duplicate-presentation = deux présentations de la classe `{ $class }`
config-in-set = jeu `{ $set }` : { $detail }
config-duplicate-presentation-set = deux jeux de présentations s'appellent `{ $set }`
config-unknown-parent-set = le jeu `{ $set }` étend `{ $parent }`, qui n'est pas un jeu de présentations déclaré
config-presentation-set-cycle = des jeux de présentations s'étendent les uns les autres : { $sets }
config-unknown-widget-set = vue `{ $view }` : `{ $set }` n'est pas un jeu de présentations déclaré
config-duplicate-chooser = deux sélecteurs ont l'identifiant `{ $chooser }`
config-unknown-chooser-set = sélecteur `{ $chooser }` : `{ $set }` n'est pas un jeu de présentations déclaré
config-invalid-chooser-source = sélecteur `{ $chooser }` : la source `{ $source }` n'est ni `.`, ni `..`, ni `/`, ni un chemin `/r1/…/rn`
config-chooser-start = sélecteur `{ $chooser }` : il lui faut soit une `source`, soit des `origins`
config-unknown-origin-class = sélecteur `{ $chooser }` : `origins` nomme `{ $class }`, qui n'est pas une classe du modèle
config-duplicate-origin = sélecteur `{ $chooser }` : deux origines nomment la classe `{ $class }`
config-unknown-chooser-source-segment = sélecteur `{ $chooser }` : la source nomme `{ $segment }`, qui n'est pas une référence de `{ $class }`
config-chooser-source-list = sélecteur `{ $chooser }` : la référence `{ $segment }` de la source est une liste, la source doit être un seul objet
config-no-selectable-class = sélecteur `{ $chooser }` : `selectable` ne nomme aucune classe
config-unknown-selectable-class = sélecteur `{ $chooser }` : `selectable` nomme `{ $class }`, qui n'est pas une classe du modèle
config-chooser-condition = sélecteur `{ $chooser }`, classe `{ $class }` : condition `{ $location }` : { $detail }
config-unknown-feature-chooser = présentation de `{ $class }` : `features` cite pour `{ $path }` le sélecteur `{ $chooser }`, qui n'est pas déclaré
config-feature-chooser-mismatch = présentation de `{ $class }` : la réponse du sélecteur `{ $chooser }` ne convient pas à `{ $path }`
config-image-attribute = sélecteur `{ $chooser }` : `{ $file }` n'est pas un attribut de type texte de `{ $class }`, autre que son identifiant
config-image-folder = sélecteur `{ $chooser }` : le dossier `{ $folder }` n'est pas un chemin relatif sans `..`, dont les parties sont séparées par `/`
config-unknown-image-library = sélecteur `{ $chooser }` : la bibliothèque d'images `{ $library }` n'existe pas ; attendu : `{ $expected }`
config-file-extension = sélecteur `{ $chooser }` : l'extension `{ $extension }` ne doit avoir que des lettres et des chiffres, sans point
config-duplicate-creator = deux créateurs ont l'identifiant `{ $creator }`
config-unknown-creator-set = créateur `{ $creator }` : `{ $set }` n'est pas un jeu de présentations déclaré
config-list-declaration = { $kind ->
    [chooser] sélecteur
   *[creator] créateur
} `{ $name }`
config-invalid-list-target = { $declaration } : la cible `{ $target }` n'est pas un chemin `/r1/…/rn` dont seule la dernière référence est une liste
config-unknown-list-segment = { $declaration } : la cible nomme `{ $segment }`, qui n'est pas une référence de `{ $class }`
config-unknown-list-class = { $declaration } : aucune classe `{ $class }` dans le modèle
config-class-not-in-list = { $declaration } : la liste `{ $target }` n'accepte pas la classe `{ $class }`
config-abstract-list-class = { $declaration } : la classe `{ $class }` est abstraite
config-list-class-without-identifier = { $declaration } : la classe `{ $class }` n'a pas d'identifiant, rien ne pourrait désigner ses objets
config-creator-row-content = créateur `{ $creator }` : le formulaire de sa classe montre le contenu `{ $content }` en lignes ou en table ; la boîte de création ne montre un contenu qu'en colonnes
config-unknown-feature-creator = présentation de `{ $class }` : `features` cite pour `{ $path }` le créateur `{ $creator }`, qui n'est pas déclaré
config-feature-creator-mismatch = présentation de `{ $class }` : `{ $path }` ne peut pas désigner les objets du créateur `{ $creator }`
config-unknown-column = présentation de `{ $class }` : la colonne `{ $path }` n'est pas un attribut de `{ $class }`
config-empty-column = présentation de `{ $class }` : une colonne de sa table n'a ni `path` ni `of`
config-unknown-column-class = présentation de `{ $class }` : la classe `{ $of }` d'une colonne n'est pas dans le modèle
config-column-class-not-container = présentation de `{ $class }` : une colonne montre l'objet `{ $of }` qui contient la ligne, mais aucun objet `{ $of }` ne peut contenir un objet `{ $class }`
config-unknown-container-column = présentation de `{ $class }` : colonne `{ $of }.{ $path }` : `{ $path }` n'est pas un attribut de `{ $of }`
config-duplicate-column = présentation de `{ $class }` : la colonne `{ $path }` apparaît deux fois
config-column-width = présentation de `{ $class }` : colonne `{ $path }` : la largeur { $width } est hors limites ({ $min } à { $max })
config-format-not-date = présentation de `{ $class }` : colonne `{ $path }` : un format ne s'applique qu'à une date ou à une date et heure
config-not-number = présentation de `{ $class }` : colonne `{ $path }` : `{ $option }` ne s'applique qu'à un nombre
config-other-quantity = présentation de `{ $class }` : `{ $path }` : `{ $unit }` n'est pas une unité de la grandeur de cet attribut
config-unit-of-data = présentation de `{ $class }` : `{ $path }` : l'unité `{ $unit }` ne peut pas être imposée, car cet attribut lit la sienne dans les données (`unitFrom`)
config-decimals = présentation de `{ $class }` : `{ $path }` : { $decimals } décimales est hors limites ({ $min } à { $max })
config-invalid-pattern = présentation de `{ $class }` : colonne `{ $path }` : format `{ $pattern }` invalide : { $error }
config-unknown-label-attribute = présentation de `{ $class }` : le libellé `{ $path }` n'est pas un attribut de `{ $class }`
config-boolean-label = présentation de `{ $class }` : le libellé `{ $path }` est un booléen, qui ne peut pas désigner un objet
config-label-path-or-text = présentation de `{ $class }` : le libellé déclare soit un attribut (`path`), soit un gabarit (`text`), l'un des deux exactement
config-unknown-template-attribute = présentation de `{ $class }` : gabarit `{ $key }` ({ $lang }) : `{ $path }` n'est pas un attribut de `{ $class }`
config-boolean-template-attribute = présentation de `{ $class }` : gabarit `{ $key }` ({ $lang }) : `{ $path }` est un booléen, qui ne peut pas désigner un objet
config-invalid-template = présentation de `{ $class }` : gabarit `{ $key }` ({ $lang }) : `{ $text }` a une accolade seule, un nom vide, ou une balise d'italique sans sa paire (une accolade s'écrit `{"{{"}` ou `{"}}"}`, une partie en italique `<i>…</i>`)
config-unknown-feature = présentation de `{ $class }` : le descripteur `{ $path }` n'est pas un attribut de `{ $class }`
config-duplicate-feature = présentation de `{ $class }` : l'attribut `{ $path }` est décrit deux fois
config-feature-values-type = présentation de `{ $class }` : descripteur `{ $path }` : des valeurs montrées par un texte ne s'appliquent qu'à un entier, un décimal, une date ou une date et heure
config-invalid-feature-value = présentation de `{ $class }` : descripteur `{ $path }` : `{ $value }` n'est pas une valeur de son type (attendu : un nombre avec un point, une date `yyyy-MM-dd` ou une date et heure avec son décalage)
config-duplicate-feature-value = présentation de `{ $class }` : descripteur `{ $path }` : la valeur `{ $value }` est citée deux fois
config-duplicate-value-text = présentation de `{ $class }` : descripteur `{ $path }` : deux valeurs ont le même texte en `{ $lang }`
config-condition = présentation de `{ $class }` : condition `{ $location }` : { $detail }
config-unknown-icon = présentation de `{ $class }` : `{ $location }` : l'icône `{ $icon }` n'est pas déclarée dans `icons`
config-empty-icon-section = présentation de `{ $class }` : la section `icon` n'a ni image, ni icône par défaut, ni règle, ni décoration
config-unknown-style = présentation de `{ $class }` : `{ $location }` : le style `{ $style }` n'est pas déclaré dans `styles`
config-empty-style-section = présentation de `{ $class }` : `{ $location }` n'a ni style par défaut, ni règle
config-unknown-view-style = vue `{ $view }` : `{ $location }` : le style `{ $style }` n'est pas déclaré dans `styles`
config-view-condition = vue `{ $view }` : condition `{ $location }` : { $detail }
config-empty-view-style = vue `{ $view }` : `{ $location }` n'a ni style par défaut, ni règle
config-icon-image = présentation de `{ $class }` : `{ $location }` : `{ $path }` ne mène pas à un attribut de type texte
config-empty-column-icon = présentation de `{ $class }` : colonne `{ $path }` : `icon` n'a ni image, ni icône par défaut, ni règle, ni décoration
config-hidden-column = présentation de `{ $class }` : colonne `{ $path }` : `hideValue` demande une icône
config-no-shown-column = présentation de `{ $class }` : toutes les colonnes de sa table sont masquées (`hidden`)
config-unnamed-prepared-filter = présentation de `{ $class }` : un filtre préparé a un nom vide
config-duplicate-prepared-filter = présentation de `{ $class }` : deux filtres préparés ont le nom `{ $name }`
config-second-active-filter = présentation de `{ $class }` : filtre préparé `{ $name }` : un autre est déjà actif à l'ouverture (`active`)
config-unknown-tree-child = présentation de `{ $class }` : dans l'enfant `{ $path }` de l'arbre, `{ $segment }` n'est pas une référence de `{ $owner }`
config-tree-child-list = présentation de `{ $class }` : dans l'enfant `{ $path }` de l'arbre, la référence `{ $segment }` est une liste : seul le dernier maillon peut en être une
config-not-containment = la référence `{ $reference }` de `{ $class }` ne contient pas ses objets : elle ne peut pas être une branche de l'arbre des objets
config-feature-reference = présentation de `{ $class }` : `features` décrit la référence `{ $path }`, que seuls un `chooser`, un `creator` et `removable` peuvent décrire
config-feature-removable = présentation de `{ $class }` : `features` donne `removable` à `{ $path }`, qui n'est pas une référence contenante de plusieurs objets
config-feature-list = présentation de `{ $class }` : descripteur `{ $path }` : `{ $key }` ne s'applique pas à un attribut à plusieurs valeurs
config-several-values = `{ $class }.{ $path }` a plusieurs valeurs, et une seule est lue ici
config-duplicate-tree-child = présentation de `{ $class }` : l'enfant `{ $path }` de l'arbre apparaît deux fois
config-tree-child-class = présentation de `{ $class }` : enfant `{ $path }` de l'arbre : `{ $only }` n'est ni `{ $target }`, ni une de ses sous-classes
config-window-tree-child = vue `{ $view }` : dans un arbre de la fenêtre, l'enfant `{ $path }` de `{ $class }` doit être une seule référence de contenance, sans `class` ni `when`
config-unknown-sort-column = présentation de `{ $class }` : le tri nomme `{ $path }`, qui n'est pas une colonne de la table
config-duplicate-sort = présentation de `{ $class }` : `{ $path }` apparaît deux fois dans le tri
config-unknown-field = présentation de `{ $class }` : { $location } : le champ `{ $path }` n'est pas un attribut de `{ $class }`
config-other-model-file = model.file : `{ $file }` n'est pas le modèle ouvert dans la fenêtre de design : la configuration n'est vérifiée que contre celui-ci
config-no-tab = présentation de `{ $class }` : { $location } : `tabs` n'a aucun onglet
config-content-widget = présentation de `{ $class }` : { $location } : le champ `{ $path }` montre un contenu et n'accepte que les widgets `ContentTable`, `ContentColumns`, `ContentForm`, `ContentTree` et `ContentWithForm`
config-content-not-a-list = présentation de `{ $class }` : { $location } : le champ `{ $path }` ne peut pas avoir le widget `{ $widget }` : ce n'est pas une liste
config-content-list = présentation de `{ $class }` : { $location } : le champ `{ $path }` ne peut pas avoir le widget `{ $widget }` : c'est une liste
config-content-no-class = présentation de `{ $class }` : { $location } : le champ `{ $path }` ne peut pas avoir le widget `{ $widget }` : aucune classe concrète ne lui convient
config-content-not-one-class = présentation de `{ $class }` : { $location } : le champ `{ $path }` ne peut pas avoir le widget `{ $widget }` : ses objets ne sont pas tous d'une même classe concrète
config-content-no-column = présentation de `{ $class }` : { $location } : le champ `{ $path }` ne peut pas avoir le widget `{ $widget }` : les formulaires de ses lignes ne donnent aucune colonne, alors que le contenu `{ $content }` ne se montre que pour la ligne sélectionnée
config-content-toolbar-unknown-action = présentation de `{ $class }` : { $location } : aucune action `{ $action }` dans `actions`
config-content-toolbar-duplicate-action = présentation de `{ $class }` : { $location } : l'action `{ $action }` est citée deux fois dans la même liste
config-content-toolbar-widget-action = présentation de `{ $class }` : { $location } : l'action `{ $action }` demande la sélection d'un widget ; ce bandeau n'accepte que des actions de la fenêtre
config-content-toolbar-empty-menu = présentation de `{ $class }` : { $location } : le menu `{ $label }` n'a aucune entrée
config-content-toolbar-entry = présentation de `{ $class }` : { $location } : une entrée `{ $entry }` doit être placée dans un menu
config-content-tree-child = présentation de `{ $class }` : { $location } : champ `{ $path }` : dans l'arbre d'un contenu, l'enfant `{ $child }` doit être une seule référence de contenance, sans `inline`, `class` ni `when`
config-content-fill-unknown-class = présentation de `{ $class }` : { $location } : champ `{ $path }` : `fill.class` : aucune classe `{ $added }` dans le modèle
config-content-fill-class = présentation de `{ $class }` : { $location } : champ `{ $path }` : `fill.class` : `{ $added }` n'est pas une classe concrète que l'arbre peut montrer
config-content-fill-attribute = présentation de `{ $class }` : { $location } : champ `{ $path }` : `fill.attribute` : `{ $attribute }` n'est pas un attribut de type texte
config-content-fill-unknown-chooser = présentation de `{ $class }` : { $location } : champ `{ $path }` : `fill.chooser` : aucun sélecteur `{ $chooser }` dans `choosers`
config-content-fill-chooser = présentation de `{ $class }` : { $location } : champ `{ $path }` : `fill.chooser` : `{ $chooser }` n'est pas un sélecteur en arbre qui répond par un chemin
config-content-row-per = présentation de `{ $class }` : { $location } : champ `{ $path }` : `rowPer` : `{ $reference }` n'est pas une référence simple non contenante
config-content-row-per-ordered = présentation de `{ $class }` : { $location } : champ `{ $path }` : `rowPer` : la liste est ordonnée
config-content-row-per-bounded = présentation de `{ $class }` : { $location } : champ `{ $path }` : `rowPer` : la liste a une borne supérieure
config-content-row-per-class = présentation de `{ $class }` : { $location } : champ `{ $path }` : `rowPer` : ses objets ne sont pas tous d'une même classe concrète
config-unknown-prefill = présentation de `{ $class }` : { $location } : champ `{ $path }` : `prefill` : `{ $prefill }` n'existe pas ; attendu : `{ $expected }`
config-prefill-target = présentation de `{ $class }` : { $location } : champ `{ $path }` : `{ $prefill }` ne remplit que les sections d'une présentation
config-prefill-target-menu-bar = présentation de `{ $class }` : { $location } : champ `{ $path }` : `{ $prefill }` ne remplit que la barre de menus d'une fenêtre
config-content-columns-by = présentation de `{ $class }` : { $location } : champ `{ $path }` : `by` : `{ $by }` n'est pas une référence simple non contenante
config-content-columns-value = présentation de `{ $class }` : { $location } : champ `{ $path }` : `value` : `{ $value }` n'est pas un attribut
config-widget-mismatch = présentation de `{ $class }` : { $location } : champ `{ $path }` : le widget `{ $widget }` ne peut pas montrer une valeur de type `{ $attr_type }`
config-span-out-of-grid = présentation de `{ $class }` : { $location } : `span` { $span } sort de la grille (1 à { $columns } { $columns ->
        [one] colonne
       *[other] colonnes
    })
config-grow-value = présentation de `{ $class }` : { $location } : `grow` de la colonne { $number } de `columns` n'est pas un nombre positif ou nul
config-text-area-rows = présentation de `{ $class }` : { $location } : `rows` { $rows } est hors limites ({ $min } à { $max })
config-field-pattern = présentation de `{ $class }` : { $location } : champ `{ $path }` : format `{ $pattern }` invalide : { $error }
config-undeclared-label-language = labels : la langue `{ $lang }` d'un texte de `{ $label }` n'est pas dans `languages`
config-duplicate-label-language = labels : `{ $label }` a deux textes dans la langue `{ $lang }`
config-duplicate-text = labels : deux textes ont la clé `{ $key }`
config-text-key = labels : `{ $key }` n'est pas la clé d'un texte : une clé n'est pas vide, et n'a pas de `.`
config-duplicate-action = actions : deux actions ont l'identifiant `{ $id }`
config-unknown-action-class = action `{ $action }` : aucune classe `{ $class }` dans le modèle
config-unknown-action-source = action `{ $action }` : aucune source `{ $source }`
config-unknown-action-window = action `{ $action }` : aucune fenêtre `{ $window }` dans `windows`
config-action-source-not-file = action `{ $action }` : la source `{ $source }` n'est pas lue d'un fichier
config-model-imports-of = source `{ $source }` : `of` doit désigner une source `File` qui lit un modèle d'Ortelia, ce que `{ $of }` n'est pas
config-model-imports-target = source `{ $source }` : la cible `{ $target }` doit être une liste de contenance de modèles
config-unknown-action-reference = action `{ $action }` : `{ $reference }` n'est pas une référence de contenance de `{ $class }`
config-abstract-action-class = action `{ $action }` : la classe `{ $class }` est abstraite, et ne peut pas être créée
config-action-class-mismatch = action `{ $action }` : la classe `{ $class }` ne peut pas être contenue par la référence `{ $reference }`
config-invalid-shortcut = action `{ $action }` : raccourci `{ $shortcut }` invalide (attendu : `Ctrl`, `Shift`, `Alt` dans cet ordre, puis une touche, séparés par `+`)
config-window-shortcut-taken = le raccourci `{ $shortcut }` d'une action de la fenêtre est partagé par les actions { $actions }
config-unknown-action = vue `{ $view }` : aucune action `{ $action }` dans `actions`
config-duplicate-widget-action = vue `{ $view }` : l'action `{ $action }` est citée deux fois dans la même liste
config-empty-menu = vue `{ $view }` : le menu `{ $label }` n'a aucune entrée
config-entry-outside-menu = vue `{ $view }` : une entrée `{ $entry }` doit être placée dans un menu
config-menu-bar-unknown-action = barre de menus : aucune action `{ $action }` dans `actions`
config-menu-bar-duplicate-action = barre de menus : l'action `{ $action }` est citée deux fois dans la même liste
config-menu-bar-empty-menu = barre de menus : le menu `{ $label }` n'a aucune entrée
config-menu-bar-not-menu = barre de menus : une entrée `{ $entry }` est à son premier niveau, où seuls des menus sont permis
config-menu-bar-widget-action = barre de menus : l'action `{ $action }` demande la sélection d'un widget, et ne peut pas être dans la barre de menus
config-table-action-mismatch = vue `{ $view }` : l'action `{ $action }` ne peut jamais s'appliquer à la liste de la table
config-tree-action-hidden = vue `{ $view }` : l'action `{ $action }` crée dans une référence que l'arbre ne montre pas
config-tree-export = vue `{ $view }` : l'action `{ $action }` exporte une table, un arbre ne peut pas la proposer
config-duplicate-shortcut = vue `{ $view }` : deux actions ont le raccourci `{ $shortcut }`

## Warnings

config-unknown-element-label = labels : `{ $element }` ne nomme aucune classe, aucun attribut, aucune référence ni aucun littéral d'énuméré du modèle
config-unknown-element-label-of-class = labels : `{ $element }` ne nomme aucun attribut ni aucune référence d'une classe `{ $class }` du modèle
config-ambiguous-element-label = labels : `{ $name }` est ambigu : il convient à { $candidates }
config-duplicate-element-label = labels : `{ $element }` a déjà un libellé : le premier est gardé
config-unused-text = labels : rien ne cite le texte `{ $key }`
config-text-to-translate =
    { $count ->
        [one] texte à traduire dans la langue { $languages }
       *[other] textes à traduire dans les langues { $languages }
    }
config-constraint-message = aucun texte n'a la clé `{ $key }` : le message de la contrainte ne peut pas être montré
config-channel-without-sender = canal `{ $channel }` reçu, mais aucun widget n'y envoie
config-unused-channel = canal `{ $channel }` ni envoyé ni reçu
config-unused-icon = icône `{ $icon }` citée par aucune présentation
config-unused-style = style `{ $style }` cité par aucune présentation
config-window-never-opened = fenêtre `{ $window }` : aucune entrée située hors d'elle ne l'ouvre, elle ne pourrait plus être rouverte
config-icon-unreadable = icône `{ $icon }` : { $detail }

## Errors of a date format

pattern-unknown-field = champ `{ $run }` inconnu
pattern-unclosed-quote = apostrophe non fermée
pattern-time-in-date = le champ `{ $run }` est une heure, et la valeur est une date
