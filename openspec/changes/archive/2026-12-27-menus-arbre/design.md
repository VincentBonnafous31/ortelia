# Conception : bandeaux, menus contextuels et barre de la fenêtre édités en arbre

## Context

Un contenu en arbre (`ContentTree`, D350 à D365) sait déjà montrer, ajouter, ranger et glisser des objets polymorphes à toute profondeur. Une entrée de menu en est un cas : `Menu.entries` est une contenance ordonnée. Il reste à le déclarer dans l'application de design, et à donner un point de départ pour la barre.

## Goals / Non-Goals

**Goals:** les trois sortes de menus en arbre, sans code propre aux menus ; la barre par défaut écrite telle qu'Ortelia la montre.

**Non-Goals:** voir « Hors périmètre » de la proposition.

## Decisions

### D432. Widget d'une vue par un formulaire complet
`View.widget` prend le widget `ContentForm` : dans une ligne, un `ContentTree` se montre en lignes. La liste des classes, qui dit le genre de la vue, reste au-dessus. Une table a trois onglets et un arbre deux, pour que chaque menu ait la hauteur du formulaire. *Écarté* : les menus sous des nœuds de l'arbre de design ; ils ne sont qu'une partie de leur vue.

### D433. Barre par défaut par `prefill`
Le bouton est déclaré par l'application de design, par la clé `prefill` d'un `ContentTree`, comme les sections d'une présentation (D371), de valeur réservée `ortelia:menu-bar`. *Écarté* : une action de plus (`DefaultMenuBar`), que toute application pourrait citer sans qu'elle y fasse rien.

### D434. Écriture immédiate, en une transaction
La barre cite des actions et des textes, qui sont hors du contenu de la fenêtre : un brouillon ne peut pas les créer. Le bouton écrit donc le document tout de suite, comme la synchronisation des libellés (D297). Il attend que le formulaire n'ait pas de modification, car le brouillon serait abandonné. *Écarté* : créer actions et textes, et les menus dans le brouillon ; Annuler laisserait des actions sans usage.

### D435. Copie fidèle
La barre écrite est lue dans la même description que la barre par défaut (`menu::default_bar`), pour qu'elles ne divergent pas. Une action déjà déclarée est citée ; sans raccourci, elle reçoit celui de la barre par défaut, qui sinon se perdrait, et un autre raccourci est un choix de l'utilisateur, gardé. Une action créée n'a pas de libellé : celui d'Ortelia vaut dans chaque langue, comme avant. Les menus n'ont pas ce repli : leurs textes sont créés dans chaque langue (`label_sync::create_text`). Identifiants et clés viennent du texte français ou anglais de la fenêtre de design (`Mode design` donne `mode-design`).

### D436. Classes proposées sans filtre
« Ajouter » propose les quatre genres d'entrée partout. La vérification signale déjà une entrée au premier niveau de la barre, ou une action de vue dans la barre, sur le nœud fautif.

## Risks / Trade-offs

- [Une barre écrite ne suivra plus celle d'Ortelia si elle change] → c'est le but d'une copie ; vider la barre ramène la barre par défaut.
- [Un menu ajouté est en erreur tant qu'il n'a ni texte ni entrée] → rien n'est vérifié avant Appliquer.
