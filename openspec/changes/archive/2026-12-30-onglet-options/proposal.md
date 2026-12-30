# Onglet « Options » d'une table

## Why

Dans le formulaire de la section table d'une classe, douze options occupent quatre lignes au-dessus des onglets `Colonnes`, `Filtres préparés` et `Tri`. On les règle une fois, alors que l'on revient souvent aux colonnes, qui ont d'autant moins de place. Et rien ne dit lesquelles vont ensemble.

Ce changement réalise le premier sujet du thème « Table » de la feuille de route.

**Fini quand** l'onglet `Table` d'une présentation s'ouvre directement sur ses colonnes, et que toutes ses options se trouvent dans un onglet, rangées par sujet.

## What Changes

- **Un quatrième onglet, `Options`**, après `Colonnes`, `Filtres préparés` et `Tri`. Rien ne reste au-dessus des onglets.
- **Trois groupes** dans cet onglet : `Affichage`, `Bandeau et filtres`, `Ce que l'utilisateur peut faire`.

Le format de `app.json` et l'effet de chaque option ne changent pas.

Hors périmètre :

- une option de plus, ou un autre nom pour une option ;
- le même rangement pour les autres formulaires du mode design.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `presentation-editor` : les options d'une table dans leur onglet, par groupes.

## Impact

`ortelia-service` : le formulaire de `TableSection` et quatre textes dans l'application de design. Tests de `ortelia-presentation`, capture d'image du formulaire d'une table, guide, historique et feuille de route. Aucune bibliothèque de plus.
