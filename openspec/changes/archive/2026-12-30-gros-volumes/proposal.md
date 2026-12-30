# Gros volumes : ne calculer que ce qui se voit

## Why

Avec 100 000 lignes, l'interface reste fluide : 1 à 2 ms par image, 8 ms pour un tri. Mais deux mesures montrent un travail inutile. Une table triée et filtrée, cachée par un onglet, est recalculée à chaque modification du document, même ailleurs : 52 ms au lieu de 3, pour chaque table cachée. Et dans la table d'un formulaire, une icône ou un style qui compare une ligne à ses voisines (`Unique`) recompte toute la liste à chaque image : 11 ms au lieu de 2, avec des pointes à 23 ms pendant le défilement. C'est le sujet « Gros volumes » du thème « Table » de la feuille de route.

## What Changes

- **Table cachée par un onglet** : ses lignes (tri, filtres, icônes et styles qui comparent les voisins) ne sont calculées que lorsqu'elle est montrée. Sa sélection suit toujours le document et les canaux.
- **`Unique` dans la table ou l'arbre d'un formulaire** : le résultat est gardé d'une image à l'autre, jusqu'à la prochaine modification du document ou de la copie de travail.
- **Programme de mesure** (`table-bench`) : ces deux cas en plus, pour voir une régression.

Fini quand : sur 100 000 lignes, une modification coûte le même temps avec ou sans table cachée, et une image d'un formulaire au repos coûte le même temps avec ou sans `Unique`.

Hors périmètre :

- les arbres cachés par un onglet, dont le calcul est bien plus court ;
- la première frappe d'un filtre (45 ms dans une vue, 95 ms dans un formulaire), loin du seuil d'une seconde ;
- les fichiers de plus de 100 000 lignes, qui sont un sujet de l'application de journaux.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `tab-stacks` : lignes d'une table cachée calculées quand on la montre.
- `form-contents` : voisins comptés une fois par modification dans un contenu.
- `styles` : la même règle, à la place d'un compte par dessin.

## Impact

`ortelia-model` (évaluation des conditions), `ortelia-presentation` (tables, disposition, formulaires, programme de mesure). Ni le format de `app.json`, ni l'affichage, ni `ortelia-ui-egui` ne changent. `docs/developpement.md`, `docs/architecture.md`, historique et feuille de route. Aucune bibliothèque de plus.
