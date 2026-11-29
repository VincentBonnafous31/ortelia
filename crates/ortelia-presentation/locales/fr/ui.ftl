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

## Status bar

status-warnings = { $count ->
    [one] ⚠ { $count } avertissement
   *[other] ⚠ { $count } avertissements
}

## Menu bar

menu-view = Affichage
menu-language = Langue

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
