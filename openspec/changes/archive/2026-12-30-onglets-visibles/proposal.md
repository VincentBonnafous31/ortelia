# Onglets plus visibles

## Why

Un titre d'onglet n'a pas de contour : l'onglet courant est un texte sur fond bleu, comme une ligne sélectionnée, et les autres sont de simples textes. Rien ne montre ce que l'onglet contient, surtout quand un onglet en contient d'autres, comme dans la présentation d'une classe.

Ce changement réalise le sujet « Onglets plus visibles » du thème **Ergonomie** de la feuille de route.

**Fini quand** on reconnaît des onglets au premier coup d'œil, et que l'on voit lequel est ouvert et ce qu'il montre, dans la fenêtre comme dans un formulaire.

## What Changes

- **Un contour pour chaque titre**, aux deux angles du haut arrondis.
- **Une ligne sous les titres**, d'un bord à l'autre de ce que les onglets montrent. Elle s'interrompt sous le titre courant, dont le contour s'ouvre ainsi sur son contenu. Le contour du titre courant et cette ligne ont la couleur de la sélection ; ceux des autres titres sont gris.
- **Le même dessin partout** : les onglets d'un formulaire, ceux d'une pile de la fenêtre et ceux de la boîte d'images.
- La ligne remplace le trait qu'un formulaire a aujourd'hui sous ses titres : les onglets ne prennent pas plus de hauteur.

Rien ne change dans `app.json`, ni dans ce que font les onglets.

## Hors périmètre

- Un cadre autour du contenu : il prendrait de la largeur à chaque niveau d'onglets.
- Des titres sur le côté, une croix pour fermer, une icône par onglet.
- Un style d'onglet choisi dans `app.json`.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `form-tabs` : le dessin des titres, commun à tous les onglets.
- `tab-stacks` : les titres d'une pile dessinés de la même façon.

## Impact

- `ortelia-ui-egui` : module `tabs`, et ses trois appelants (`form`, `image_chooser`, `layout`).
- Captures d'image des onglets et de la fenêtre de design.
- Conventions egui, historique et feuille de route.
