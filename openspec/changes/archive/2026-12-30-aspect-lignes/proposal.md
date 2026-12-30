# Aspect des lignes d'une table

## Why

Une ligne sur deux d'une table est déjà teintée, mais si peu qu'on ne le voit pas : sur une table large, l'œil perd la ligne. Et chaque ligne a 20 points de haut : un commentaire long est coupé, sans moyen de le lire en entier dans la table. C'est le premier sujet du thème « Table » de la feuille de route.

## What Changes

- **Hauteur des lignes** (`rowHeight`), dans la section table d'une classe : serrée (16 points), normale (20, comme aujourd'hui), moyenne (28) ou grande (36). Toutes les lignes d'une table ont la même.
- **Texte long sur deux lignes** dans une table aux lignes grandes, au lieu d'être coupé.
- **Fond alterné** (`striped`), dans la même section, vrai par défaut : à `false`, toutes les lignes ont le fond de la fenêtre.
- **Teinte plus visible** d'une ligne sur deux, en thème clair comme en sombre, dans les tables et dans les arbres.
- **Mode design** : une liste et une case de plus dans le formulaire de la section table.
- **BREAKING** `app.json` au format 0.63, sans migration ; rien à changer dans une application, sauf le numéro.

Fini quand : en mode design, on donne de grandes lignes à une table et on y lit une description de deux lignes ; on suit une ligne d'un bord à l'autre d'une table large, et une case retire cette teinte.

Hors périmètre :

- une hauteur en points, ou propre à chaque ligne ;
- une couleur de fond alterné déclarée par l'application ;
- un réglage des lignes d'un arbre ;
- une hauteur choisie par l'utilisateur en mode run.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `app-config` : clés `rowHeight` et `striped` de la section table, version du format.
- `config-schemas` : les mêmes clés dans le schéma et dans le modèle de la configuration.
- `table-view` : hauteur des lignes, texte sur plusieurs lignes, fond alterné.
- `form-contents` : hauteur et fond alterné d'un contenu en table.
- `tree-view` : teinte d'une ligne sur deux.
- `presentation-editor` : les deux options dans le formulaire de la section table.

## Impact

`ortelia-config` (section table, version, schéma), `ortelia-model` (modèle `ortelia:app`), `ortelia-service` (application de design), `ortelia-presentation` (options lues par l'interface), `ortelia-ui-egui` (hauteur, texte, teinte). Fichiers `app.json` des exemples et des essais au format 0.63. Captures d'image des tables et des arbres à mettre à jour. Guide, architecture, conventions egui, historique et feuille de route. Aucune bibliothèque de plus.
