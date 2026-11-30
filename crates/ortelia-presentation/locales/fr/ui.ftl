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

## Form

button-apply = Appliquer
button-cancel = Annuler
button-discard = Abandonner
dialog-unapplied-changes = Modifications non appliquées
dialog-unapplied-changes-text = Les modifications du formulaire n'ont pas été appliquées.
# The names of the buttons of the calendar, for the accessibility.
calendar-open = Calendrier
calendar-previous-month = Mois précédent
calendar-next-month = Mois suivant
calendar-month = Mois
calendar-year = Année
# The name, for the accessibility, of the empty entry of a list, which removes the value.
choice-none = Aucune valeur
# The names, for the accessibility, of the triangle of a node of a tree.
tree-expand = Déplier
tree-collapse = Replier

## Status bar

status-warnings = { $count ->
    [one] ⚠ { $count } avertissement
   *[other] ⚠ { $count } avertissements
}

## Menu bar

menu-file = Fichier
menu-view = Affichage
menu-language = Langue

## Saving

button-save = Enregistrer
button-dont-save = Ne pas enregistrer
dialog-save-failed = Enregistrement impossible
dialog-unsaved-changes = Modifications non enregistrées
dialog-unsaved-changes-text = Les modifications n'ont pas été enregistrées.

## Frames of the warnings and errors; `detail` is written by the lower layers.

missing-label = libellé manquant : `{ $key }` ({ $lang })
source-line = source `{ $source }` : { $detail }
source-more-errors = { $count ->
    [one] source `{ $source }` : { $count } autre erreur
   *[other] source `{ $source }` : { $count } autres erreurs
}
source-more-diagnostics = { $count ->
    [one] source `{ $source }` : { $count } autre diagnostic
   *[other] source `{ $source }` : { $count } autres diagnostics
}
