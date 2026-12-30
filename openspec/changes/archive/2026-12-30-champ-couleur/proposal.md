# Champ de couleur

## Why

Les couleurs d'un style se tapent : il faut connaître le code `#b3261e`, et rien ne montre la couleur avant d'appliquer. Seule la boîte des icônes a des pastilles. C'est la suite des styles dans le thème « Table » de la feuille de route.

## What Changes

- **Widget de champ `ColorField`**, pour un attribut texte : une pastille de la couleur, puis son code, qui reste modifiable.
- **Palette** ouverte par la pastille : les onze couleurs des icônes, chacune avec une teinte claire et une foncée, puis blanc, argent, anthracite et noir. « Aucune » vide le champ.
- **« Autre couleur… »** déplie dans la palette un sélecteur libre : un carré et une barre de teinte.
- **Pastille dans les tables** : une cellule qui montre un attribut dont le formulaire de la classe utilise `ColorField` a une pastille avant le code, dans une vue comme dans un formulaire.
- **Fenêtre de design** : les deux couleurs d'un style utilisent ce widget, et le formulaire d'un champ le propose.
- **BREAKING** `app.json` au format 0.62, sans migration ; rien à changer dans une application, sauf le numéro.

Fini quand : en mode design, on donne une couleur de fond à un style en deux clics, sans taper de code, et une application qui a un attribut couleur le montre et le modifie de la même façon.

Hors périmètre :

- un type de donnée « couleur » dans le modèle ;
- une palette déclarée par l'application ;
- la transparence ;
- une couleur donnée à une ligne par la valeur d'un attribut : c'est le rôle des styles ;
- la hauteur des lignes et le fond alterné d'une table, objet du changement suivant.

## Capabilities

### New Capabilities

- `color-field` : pastille, code, palette et sélecteur libre d'un champ de couleur ; pastille d'une cellule.

### Modified Capabilities

- `app-config` : widget `ColorField`, sa compatibilité, version du format.
- `config-schemas` : widget `ColorField`.
- `configuration-editor` : couleurs de la table des styles, widget proposé pour un champ.

## Impact

`ortelia-config` (widget, version, schéma), `ortelia-model` (modèle `ortelia:app`), `ortelia-service` (application de design), `ortelia-presentation` (valeur d'un champ de couleur, palette et ses noms, cellule), `ortelia-ui-egui` (champ, palette, sélecteur, pastille des cellules). Fichiers `app.json` des exemples et des essais au format 0.62. Captures d'image à mettre à jour. Guide, architecture, conventions egui, historique et feuille de route. Aucune bibliothèque de plus.
