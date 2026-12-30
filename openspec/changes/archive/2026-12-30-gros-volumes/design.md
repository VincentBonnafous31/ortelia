# Conception

## Context

`AppState::prepare`, au début de chaque image, met à jour toutes les vues, montrées ou non. Pour une table (`TableView::prepare`), une nouvelle révision du document refait tout : la liste, les textes, les icônes et styles à voisins, le tri, le filtre.

Dans un formulaire, les icônes, les styles et les textes des lignes sont lus à travers un `Evaluator` créé pour un dessin. Il compte les voisins d'un `Unique` une fois, puis disparaît avec le dessin.

## Goals / Non-Goals

**Goals :** ne rien changer à ce que l'on voit ni aux événements envoyés ; garder un seul chemin de calcul.

**Non-Goals :** calculer en arrière-plan ; mettre à jour un tri ou un filtre ligne par ligne.

## Decisions

1. **`TableView::prepare` en deux temps** (`ortelia-presentation`) : `follow` met à jour la liste et retire de la sélection les objets supprimés, à chaque révision ; `arrange` calcule les icônes, les styles, le tri et les filtres. Une table cachée ne fait que le premier. Il est court (une copie d'identifiants), et l'ordre des objets d'un événement en dépend.
2. **Les lignes d'une révision passée sont vidées** par `follow` : ce sont des positions dans la liste, qui ne valent plus rien quand elle change. Une table cachée n'a donc pas de lignes périmées, elle n'en a pas.
3. **La disposition sait ce qui est montré** (`WindowLayout::prepare`) : en parcourant l'arbre, une pile d'onglets marque comme cachés les enfants qui ne sont pas courants, à toute profondeur. La vue n'a pas à connaître sa pile.
4. **Une suppression demandée pour une table cachée** (un menu ou un raccourci peut la viser) a besoin de ses lignes : l'objet qui prend la place des objets supprimés est celui de la ligne suivante. `TableView::replacement` les calcule donc d'abord.
5. **`UniqueAnswers`** (`ortelia-model`) garde, pour un terme `Unique` et une liste, les objets dont la valeur n'est pas unique. Il remplace les valeurs comptées que gardait l'`Evaluator` : elles empruntent leurs textes au Store (`&str`, comme un `string_view` en C++) et ne peuvent pas être rangées dans la vue. Des identifiants d'objets n'empruntent rien, et sont peu nombreux dans une liste ordinaire. La validation, les tables et les formulaires lisent donc `Unique` par le même chemin.
6. **Une réponse ne vaut que pour la valeur du Store.** Si l'objet est lu avec une copie de travail qui change cette valeur, l'évaluateur parcourt les voisins, comme pour une évaluation isolée.
7. **Un jeu de réponses par Store**, dans `FormView` : un pour le document, un par contenu modifié, car les identifiants d'une copie de travail ne sont pas ceux du document. Ils sont dans un `RefCell` (un membre `mutable` en C++) : l'interface lit le formulaire par une référence partagée, et c'est la première ligne dessinée qui compte.
8. **Chaque jeu est remplacé par ce qui le rend faux.** Celui du document, à une nouvelle révision. Ceux des copies, quand les contenus sont recalculés, ce qui suit toute intention qui a pu les changer. La frappe dans un champ est la seule intention qui ne recalcule pas les contenus : elle passe par `edit_content`, qui remplace le jeu de la copie changée. Taper dans un champ de l'objet montré, choisir une ligne, filtrer ou trier la table gardent donc les réponses du document.

## Risks / Trade-offs

- [Montrer un onglet calcule sa table à ce moment : environ 50 ms pour 100 000 lignes triées et filtrées] → une fois, et seulement si le document a changé depuis qu'elle a été cachée.
- [Une réponse gardée trop longtemps montrerait un style faux] → chaque jeu suit son Store, et des tests changent une valeur dans le document, dans la copie, puis annulent.
- [Les réponses sont rangées par l'adresse de la condition, qu'une reconstruction du formulaire peut réutiliser] → `build_forms` les remplace aussi.
