# Boutons d'une liste en colonne d'icônes

## Why

Dans un formulaire, chaque table et chaque arbre a une ligne de boutons au-dessus de lui : Ajouter, Supprimer, Monter, Descendre, et deux de plus pour un arbre. En mode design, plusieurs listes se suivent, et ces lignes prennent de la hauteur, passent à la ligne dans un panneau étroit et se lisent avant le contenu. C'est un sujet du thème « Ergonomie » de la feuille de route.

## What Changes

- **Option `buttons`** des widgets `ContentTable` et `ContentTree` : `above`, par défaut, garde la ligne de boutons ; `left` les montre en icônes, dans une colonne à gauche de la liste.
- **Les mêmes boutons, dans le même ordre**, avec leur nom en infobulle : Ajouter, Supprimer, Monter, Descendre, et pour un arbre Entrer et Sortir. Quand plusieurs classes conviennent, l'icône d'ajout ouvre un menu.
- **Au-dessus de la liste** restent son libellé, les entrées de son bandeau, son filtre, son nombre d'éléments et les boutons au texte déclaré.
- **BREAKING** `app.json` au format 0.59, sans migration ; rien à changer dans une application, sauf le numéro.
- **Fenêtre de design** : les listes avec une fiche et celles qui occupent seules leur formulaire ou leur onglet passent à la colonne. Le formulaire du widget d'un champ propose l'option.

Fini quand : en mode design, les colonnes d'une table, les éléments d'un formulaire et les règles d'un style se construisent par les icônes à gauche de leur liste, et la ligne de boutons a disparu au-dessus d'elles.

Hors périmètre :

- les boutons d'une vue de la fenêtre, dont le bandeau a ses propres options ;
- les boutons d'un contenu montré en lignes ;
- des icônes choisies par l'application pour ces boutons ;
- d'autres places, à droite ou au-dessous.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `form-contents` : boutons d'un contenu en table, colonne de boutons.
- `content-tree` : boutons d'un contenu en arbre.
- `app-config` : clé `buttons`, version du format.
- `config-schemas` : clé `buttons`.
- `configuration-editor` : listes de la fenêtre de design.

## Impact

`ortelia-config` (clé, version, schéma, modèle de la configuration), `ortelia-service` (application de design), `ortelia-presentation` (place des boutons), `ortelia-ui-egui` (colonne, six icônes). Fichiers `app.json` des exemples et des essais au format 0.59. Captures d'image de la fenêtre de design à mettre à jour. Guide, architecture, conventions egui, historique et feuille de route. Aucune bibliothèque de plus.
