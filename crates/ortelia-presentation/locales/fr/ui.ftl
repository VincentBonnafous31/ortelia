# The texts of Ortelia itself, in French. Every message is also in en/ui.ftl, with the same
# parameters: a test of `texts` checks it.

## Dialogs

dialog-open-failed = Impossible d'ouvrir l'application
dialog-sources-failed = Certaines données n'ont pas pu être chargées
dialog-warnings = Avertissements
button-quit = Quitter
button-continue = Continuer
button-close = Fermer
# The end of a list too long for a dialog.
dialog-more = { $count ->
    [one] … et { $count } autre
   *[other] … et { $count } autres
}

## Table

filter-hint = Filtrer
filter-clear = Effacer le filtre
filter-clear-all = Effacer tous les filtres
filter-prepared = Filtre préparé
filter-all-rows = Toutes les lignes
filter-column = Filtrer la colonne
filter-search = Rechercher
filter-all = (tout)
filter-mixed-units = Plusieurs grandeurs : filtrez d'abord les lignes pour n'en garder qu'une.
filter-from = De
filter-to = À
columns-reset = Rétablir les colonnes

## Courbe

# For a screen reader: the label of the value, the period shown and the number of values there.
chart-name = { $value }, { $period }, { $count ->
    [one] { $count } valeur
   *[other] { $count } valeurs
}

## Form

button-apply = Appliquer
button-cancel = Annuler
button-discard = Abandonner
# The list of the classes and the buttons of a row of a content.
content-class = Classe
content-add = Ajouter
content-remove = Retirer
content-move-up = Monter
content-move-down = Descendre
content-enter = Entrer
content-leave = Sortir
# Au-dessus de la barre de menus, en mode design.
menu-bar-default = Barre par défaut
menu-bar-default-tip = Écrit dans la configuration les menus qu'Ortelia montre sans barre déclarée, avec leurs actions et leurs textes
# Dans une vue formulaire sans classe, tant qu'elle ne montre aucun objet.
form-select-object = Sélectionnez un objet pour voir ses propriétés
# À côté d'un arbre du formulaire, sans élément sélectionné.
content-select-node = Sélectionnez un élément pour voir ses propriétés
# À côté d'une table du formulaire dont la ligne sélectionnée est montrée par un formulaire.
content-select-row-form = Sélectionnez une ligne pour voir ses propriétés
# Beside a table that shows every setting of the row selected.
content-no-other-setting = Pas d'autre réglage
chooser-choose = Choisir
chooser-cancel = Annuler
chooser-open = Choisir…
creator-create = Créer
# The dialog of images: its buttons, its text without image, and what failed.
image-import = Importer un fichier…
image-edit = Modifier…
image-none = Aucune image dans ce dossier.
image-import-failed = Import de { $file } impossible : { $error }.
image-open-failed = Ouverture de { $file } impossible : { $error }.
image-write-failed = Écriture de { $file } impossible : { $error }.
# Its tabs, for a chooser with a library of icons, and those of the settings of the library.
image-tab-folder = Mes images
image-tab-library = Bibliothèque
image-theme = Thème
image-all-themes = Tous les thèmes
image-color = Couleur
image-color-invalid = Six chiffres hexadécimaux attendus, par exemple #2f7fd6.
image-background = Fond
image-background-none = Aucun
image-background-square = Carré
image-background-disc = Disque
image-no-icon = Aucune icône ne correspond.
image-credits = Icônes : Fluent UI System Icons (MIT), Material Design Icons (Apache 2.0) et Ortelia
action-sync-labels = Synchroniser les libellés…
# The dialog that brings the labels in line with the model: its title, its button, the text of a
# dialog without gap, and the checkboxes of its three groups.
dialog-sync-labels = Synchroniser les libellés
sync-labels-apply = Synchroniser
sync-labels-up-to-date = Les libellés sont à jour.
sync-labels-missing =
    { $count ->
        [one] Créer { $count } libellé manquant
       *[other] Créer { $count } libellés manquants
    }
sync-labels-stray =
    { $count ->
        [one] Supprimer { $count } libellé sans élément
       *[other] Supprimer { $count } libellés sans élément
    }
sync-labels-unused =
    { $count ->
        [one] Supprimer { $count } texte inutilisé
       *[other] Supprimer { $count } textes inutilisés
    }
action-sync-presentations = Synchroniser les présentations…
# The same dialog for the default presentations: its title, its text without gap, its three groups.
dialog-sync-presentations = Synchroniser les présentations
sync-presentations-up-to-date = Les présentations sont à jour.
sync-presentations-missing =
    { $count ->
        [one] Créer { $count } présentation manquante
       *[other] Créer { $count } présentations manquantes
    }
sync-presentations-stray =
    { $count ->
        [one] Supprimer { $count } présentation en trop
       *[other] Supprimer { $count } présentations en trop
    }
sync-presentations-ambiguous =
    { $count ->
        [one] Supprimer { $count } présentation au nom ambigu
       *[other] Supprimer { $count } présentations au nom ambigu
    }
dialog-unapplied-changes = Modifications non appliquées
dialog-unapplied-changes-text = Les modifications du formulaire n'ont pas été appliquées.
dialog-content-changed = Contenu modifié ailleurs
dialog-content-changed-text = Un contenu en cours d'édition dans le formulaire a été modifié ailleurs : ses modifications non appliquées sont abandonnées.
# The names of the buttons of the calendar, for the accessibility.
calendar-open = Calendrier
calendar-previous-month = Mois précédent
calendar-next-month = Mois suivant
calendar-month = Mois
calendar-year = Année
# The colours of the palette of a colour field, and their tints.
color-name = { $id ->
    [blue] bleu
    [cyan] cyan
    [green] vert
    [olive] olive
    [ochre] ocre
    [orange] orange
    [red] rouge
    [pink] rose
    [purple] violet
    [brown] brun
    [grey] gris
    [white] blanc
    [silver] argent
    [charcoal] anthracite
   *[black] noir
}
color-light = { $name } clair
color-dark = { $name } foncé
# The parts of a colour field: its swatch, the square and the bar of the other colours, the buttons.
color-open = Palette
color-shade = Saturation et luminosité
color-hue = Teinte
color-other = Autre couleur…
color-none = Aucune
# The name, for the accessibility, of the empty entry of a list, which removes the value.
choice-none = Aucune valeur
value-true = vrai
value-false = faux
operator-among = parmi…
# The value of the list of a reference not resolved: the identifier it keeps.
form-unresolved-link = { $identifier } (introuvable)
# The names, for the accessibility, of the triangle of a node of a tree.
tree-expand = Déplier
tree-collapse = Replier
# The button of a tree that unfolds and selects the objects it receives, and its tooltip.
tree-follow-selection = Suivre la sélection
# The buttons of a tree that unfold and fold everything, and their tooltips.
tree-expand-all = Tout déplier
tree-collapse-all = Tout replier

## Table of the problems

# The headers of its columns.
problems-severity = Sévérité
problems-message = Message
problems-object = Objet
problems-feature = Propriété
problems-location = Emplacement
# The texts of the severities, each with its mark.
problems-error = ✖ Erreur
problems-warning = ⚠ Avertissement
problems-info = ℹ Information

## Status bar

# The warnings of the configuration.
status-warnings = { $count ->
    [one] ⚠ { $count } avertissement de configuration
   *[other] ⚠ { $count } avertissements de configuration
}
# The numbers of validation problems of each severity: in the status bar, and in the banner of
# a form, joined by " · ".
validation-count-errors = { $count ->
    [one] ✖ { $count } erreur
   *[other] ✖ { $count } erreurs
}
validation-count-warnings = { $count ->
    [one] ⚠ { $count } avertissement
   *[other] ⚠ { $count } avertissements
}
validation-count-infos = { $count ->
    [one] ℹ { $count } information
   *[other] ℹ { $count } informations
}
# The dialog of the validation problems: its title, and the line of a problem (the mark of its
# severity, the label of the object, the label of the property, the message of the problem).
dialog-validation = Problèmes de validation
validation-line = { $severity ->
    [error] ✖
    [warning] ⚠
   *[info] ℹ
} { $object } — { $feature } : { $message }
# The line of a problem on the object as a whole.
validation-line-object = { $severity ->
    [error] ✖
    [warning] ⚠
   *[info] ℹ
} { $object } : { $message }
# The line of a problem in the banner of a form: the label of the property and the message (a
# problem on the object as a whole gives its message alone).
validation-banner-line = { $feature } : { $message }

## Menu bar

menu-file = Fichier
menu-view = Affichage
menu-language = Langue
# The menu of a quantity: those of Ortelia, then any other by its name.
quantity-name = { $name ->
    [angle] Angle
    [distance] Distance
    [temperature] Température
    [duration] Durée
    [area] Surface
    [speed] Vitesse
    [coordinate] Coordonnées
   *[other] { $name }
}
menu-unit-of-model = Celle du modèle
unit-default = Unité par défaut
unit-list = Unité

## Saving

button-save = Enregistrer
button-dont-save = Ne pas enregistrer
dialog-save-failed = Enregistrement impossible
dialog-unsaved-changes = Modifications non enregistrées
dialog-unsaved-changes-text = Les modifications n'ont pas été enregistrées.

## Sources

action-new-source = Nouveau
action-open-source = Ouvrir…
action-reload-source = Recharger
action-save-source-as = Enregistrer sous…
action-export = Exporter en { $format }…

## Mode design

action-toggle-design = Mode design
# The title of the window of design: that of the application, then « — Design ».
design-title = { $title } — Design
dialog-save-source-first = Enregistrer les modifications ?
dialog-save-source-first-text = La source « { $source } » a des modifications non enregistrées.
dialog-source-open-failed = Ouverture du fichier impossible
# The files of an extension, in capitals: « Fichiers JSON ».
filter-files = Fichiers { $extension }
filter-svg-files = Images SVG
warning-source-file-missing = Le fichier { $file } retenu pour la source { $source } n'existe plus.

## Disposition de la fenêtre, en mode design

arrange-view = Vue : { $id }
arrange-split = Split : { $id }
arrange-tabs = Onglets : { $id }
arrange-window = Fenêtre
arrange-other-window = Fenêtre : { $title }
arrange-windows = Fenêtres
arrange-add-window = Ajouter une fenêtre
arrange-move-to = Déplacer vers
arrange-main-window = Fenêtre principale
arrange-new-window = Nouvelle fenêtre
arrange-add = Ajouter une vue
arrange-right = à droite
arrange-left = à gauche
arrange-above = au-dessus
arrange-below = au-dessous
arrange-in-tab = dans un onglet
arrange-configure = Configurer…
arrange-side-by-side = Mettre côte à côte
arrange-stacked = Mettre l'un sous l'autre
arrange-in-tabs = Mettre en onglets
arrange-tab-left = Déplacer l'onglet courant à gauche
arrange-tab-right = Déplacer l'onglet courant à droite
arrange-reverse = Inverser l'ordre
arrange-equalize = Égaliser les tailles
arrange-keep-size = Garder cette taille
arrange-busy = Terminez d'abord la saisie ou la boîte ouverte
new-view-prefix = vue
new-split-prefix = split
new-tabs-prefix = onglets
new-window-prefix = fenetre
remove-view = Supprimer la vue « { $view } » de la fenêtre ?

## Aperçu

# The status bar of both windows, and the title of the dialog of the reasons.
preview-stale = Aperçu non à jour
preview-model-errors = { $count ->
    [one] Le modèle a { $count } erreur.
   *[other] Le modèle a { $count } erreurs.
}
preview-source-modified = La source « { $source } » a des modifications non enregistrées. Enregistrez d'abord les données.
preview-lost = { $count ->
    [one] { $count } valeur absente de l'aperçu
   *[other] { $count } valeurs absentes de l'aperçu
}
warning-preview-left-behind = L'application ne suit pas les fichiers enregistrés : le modèle ou app.json a des erreurs.
dialog-save-model = Enregistrer le modèle
dialog-save-model-text = Les fichiers de données ne correspondraient plus au modèle.
button-save-model-and-data = Enregistrer le modèle et les données
button-save-model-only = Le modèle seul
dialog-save-data = Enregistrer les données
dialog-save-data-text = Les données suivent un modèle qui n'est pas enregistré.
dialog-save-data-model-to-fix = Les données ne suivent pas le modèle enregistré, et l'aperçu n'est pas à jour. Corrigez d'abord le modèle.
dialog-save-data-form-first = Le modèle a changé pendant la saisie en cours dans un formulaire. Appliquez ou annulez d'abord cette saisie.
dialog-invalid-configuration = Configuration en erreur
dialog-invalid-configuration-text = L'application ne s'ouvrira plus avec cette configuration.
button-save-anyway = Enregistrer quand même
button-repair = Ouvrir en mode design

## Actions

# The dialog that confirms a deletion: its title, its button, and its text.
dialog-delete = Supprimer
button-delete = Supprimer
delete-one = Supprimer « { $label } » ?
delete-one-with-content = Supprimer « { $label } » et tout son contenu ?
delete-many = Supprimer les { $count } objets sélectionnés ?
delete-many-with-content = Supprimer les { $count } objets sélectionnés et tout leur contenu ?
# The labels of the elements of the model deleted, deleted with them.
delete-labels =
    { $count ->
        [one] { $count } libellé sera aussi supprimé.
       *[other] { $count } libellés seront aussi supprimés.
    }
# The default presentations of the classes deleted, deleted with them.
delete-presentations =
    { $count ->
        [one] { $count } présentation sera aussi supprimée.
       *[other] { $count } présentations seront aussi supprimées.
    }
# When references designate the deleted objects: the announce, one line per reference (the
# label of the object that holds it, the label of the reference), and the two answers that delete.
delete-referrers = Références qui désignent les objets supprimés :
delete-referrer = « { $label } » ({ $feature })
delete-referrer-read-only = « { $label } » ({ $feature }), en lecture seule
button-delete-clear = Supprimer et vider les références
button-delete-keep = Supprimer et garder les identifiants
# The names of the modifiers and of the named keys of a shortcut.
key-ctrl = Ctrl
key-shift = Maj
key-alt = Alt
key-delete = Suppr
key-insert = Inser

## Frames of the warnings and errors; `detail` is written by the lower layers.

missing-label = libellé manquant : `{ $key }` ({ $lang })
source-line = source `{ $source }` : { $detail }
source-more-errors = { $count ->
    [one] source `{ $source }` : { $count } autre erreur
   *[other] source `{ $source }` : { $count } autres erreurs
}

## Configuration d'une vue à sa place, en mode design

# The button of the band of a view, by the side it shows.
view-config-show = Configurer la vue
view-config-hide = Montrer la vue
view-config-kind = Genre
view-config-table = Table
view-config-tree = Arbre
view-config-form = Formulaire
view-config-chart = Courbe
view-config-empty = Vide
view-config-data = Données
view-config-file = Fichier
# A list of the object selected in another view, of the class $class.
view-config-data-of-selected = { $class } de la sélection : { $data }

# The source that fills the data of the view.
view-config-source = Source « { $source } »
view-config-new-file = Nouveau fichier
view-config-existing-file = Fichier existant
view-config-no-file = Aucun
view-config-no-file-chosen = aucun fichier choisi
view-config-selection = Sélection
view-config-apart = À part
view-config-unchanged = Réglage actuel
view-config-shared = Partagée avec { $views }
view-config-id = Identifiant

# The identifiers proposed for a tree and for a form.
view-config-tree-prefix = arbre
view-config-form-prefix = formulaire
view-config-all = Tout configurer…

# The actions of a view: the columns of their boxes, then the name of a box.
view-config-actions = Actions
view-config-toolbar = Bandeau
view-config-menu = Menu
view-config-action-box = { $action } : { $place }

# The label of an action proposed, also given to the one that is created; the second tells apart
# two creations of the same class, by the class that holds the list and by the list.
view-config-add = Ajouter : { $name }
view-config-add-in = Ajouter : { $name } ({ $owner }, { $list })
view-config-delete = Supprimer

# The beginning of the identifier of an action created.
view-config-add-prefix = ajouter
view-config-delete-prefix = supprimer
view-config-export-prefix = exporter

# The buttons of a tree or of a table, and why the following of the selection cannot be chosen.
view-config-buttons = Bandeau
view-config-follow-refused = Il faut d'abord partager la sélection de cette vue avec une vue qui envoie la sienne
view-config-existing-action = Action existante : { $action }
view-config-new-action = Appliquer créera cette action
view-config-same-shortcut = Deux actions de cette vue auraient le même raccourci, { $shortcut }

# Why a setting is refused.
view-config-no-root = Choisissez d'abord la classe racine dans la fenêtre de design
view-config-no-list = Aucune liste n'est accessible depuis la classe racine
view-config-no-chart = Aucune liste n'a à la fois une date et un nombre à montrer
view-config-data-gone = Ces données n'existent plus
view-config-data-not-received = Ces données sont celles de la sélection : partagez celle de cette vue avec une vue qui envoie la sienne
view-config-file-name-empty = Donnez un nom au fichier
view-config-file-name-invalid = Ce nom de fichier n'est pas valide
view-config-file-exists = Le fichier { $file } existe déjà
view-config-file-cited = L'application utilise déjà le fichier { $file }
view-config-file-missing = Choisissez un fichier
view-config-selection-gone = Cette sélection ne peut plus être partagée
view-config-id-empty = Donnez un identifiant à la vue
view-config-id-taken = L'identifiant { $id } est déjà pris

# What applying takes away from the view: some of the names below, then the labels of actions.
view-config-lost = Appliquer supprimera de cette vue : { $items }
view-config-lost-toolbar = bandeau d'actions
view-config-lost-menu = menu contextuel
view-config-lost-presentations = jeu de présentations
view-config-lost-problems = table des problèmes
view-config-lost-levels = niveaux dépliés
view-config-lost-follow = suivi de la sélection
view-config-lost-buttons = boutons et filtre du bandeau
view-config-lost-class = classe du formulaire
view-config-lost-banner = bandeau masqué
view-config-lost-series = séries et lacunes de la courbe
view-config-lost-thresholds = seuils de la courbe
view-config-lost-actions = Appliquer retirera ces actions, qui ne conviennent plus : { $actions }
view-config-lost-objects = Appliquer effacera les objets déjà saisis dans ces données, qui ne sont dans aucun fichier

# The dialog that creates a model from a file, data or a JSON Schema: its names to choose, what was
# found in the file, and what the configuration will receive.
action-import-model = Nouveau package depuis un fichier JSON ou JSON Schema…
import-model-title = Créer le modèle
import-model-data-file = D'après le fichier de données { $file }
import-model-schema-file = D'après le JSON Schema { $file }
import-model-package = Package
import-model-root-class = Classe racine
import-model-create = Créer
import-model-name-empty = Donnez un nom
import-model-name-invalid = Un nom n'a que des lettres sans accent, des chiffres et `_`, et ne commence pas par un chiffre
import-model-package-taken = Un package a déjà ce nom
import-model-class-taken = Une classe, un énuméré ou un type de donnée a déjà ce nom
import-model-classes =
    { $count ->
        [one] { $count } classe
       *[other] { $count } classes
    }
import-model-enums =
    { $count ->
        [one] { $count } énuméré
       *[other] { $count } énumérés
    }
import-model-data-types =
    { $count ->
        [one] { $count } type de donnée
       *[other] { $count } types de donnée
    }
import-model-dropped = Contenu non repris
import-model-lost-rules = Règles du schéma non reprises
import-model-unsure = À vérifier dans le modèle
import-model-class =
    { $count ->
        [one] { $name } : { $count } propriété
       *[other] { $name } : { $count } propriétés
    }
import-model-subclass =
    { $count ->
        [one] { $name }, sous-classe de { $parent } : { $count } propriété
       *[other] { $name }, sous-classe de { $parent } : { $count } propriétés
    }
import-model-enum = { $name } : { $literals }
import-model-data-type = { $name } : { $base }
import-model-dropped-nested-lists = { $key } : liste de listes
import-model-dropped-null-element = { $key } : liste dont un élément est `null`
import-model-dropped-mixed-kinds = { $key } : valeurs de natures différentes
import-model-dropped-key-name = { $key } : cette clé ne peut pas être un nom dans un modèle
import-model-dropped-type-name = { $key } : `_type_` qui ne peut pas être un nom de classe
import-model-dropped-repeated = { $key } : clé répétée dans le même objet
import-model-dropped-inheritance-cycle = { $key } : ses classes hériteraient l'une de l'autre
import-model-dropped-untyped = { $key } : valeur sans type
import-model-dropped-free-keys = { $key } : clés libres, que le schéma ne nomme pas
import-model-dropped-place-types = { $key } : liste dont chaque place a son type
import-model-dropped-reference = { $key } : référence vers un autre fichier, ou introuvable
import-model-lost-rule = { $key } : { $rule }
import-model-unsure-list = { $key } : liste toujours vide
import-model-unsure-value = { $key } : valeur toujours absente
import-model-unsure-alternatives = { $key } : plusieurs formes réunies en une classe
import-model-unsure-type = { $key } : `_type_`, qui donne la classe, est facultatif
import-model-link-declared = La configuration recevra la classe racine et une source pour { $file }.
import-model-link-root = La configuration recevra la classe racine. Un schéma ne contient pas de données : leur source reste à ajouter, sous « Application ».
import-model-link-abstract-root = La classe racine est abstraite : la configuration ne la recevra pas, ni source.
import-model-link-no-model = La configuration ne déclare pas de modèle : elle ne recevra ni classe racine ni source.
import-model-link-kept = La configuration a déjà une classe racine ou une source : elle ne change pas.
import-model-link-incomplete = Le modèle ne reprend pas tout le fichier : la configuration ne recevra ni classe racine ni source.
import-model-failure = { $file } : { $detail }
import-model-link-own-file = Ce fichier fait partie de l'application : la configuration ne recevra ni classe racine ni source.
import-model-link-same-class = Le modèle a déjà une classe { $name }, que `_type_` désigne aussi dans les données : la configuration ne recevra ni classe racine ni source.
