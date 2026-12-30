# Conception

## Context

Le module `tabs` de `ortelia-ui-egui` dessine déjà les titres de tous les onglets, chacun par un `selectable_label`. Un formulaire et la boîte d'images appellent `draw_titles`, qui passe à la ligne. Une pile de la fenêtre est dessinée par egui_tiles, qui appelle `tab_ui` pour chaque titre, dans une barre de 24 points.

## Goals / Non-Goals

**Goals :** des onglets que l'on reconnaît ; un lien visible entre le titre courant et son contenu ; un seul dessin.

**Non-Goals :** changer le comportement des onglets ; une option de style.

## Decisions

1. **Un contour ouvert, et une ligne interrompue.** Le titre courant et ce qu'il montre ne font qu'une surface, comme dans un classeur. C'est ce que fait Eclipse, et cela ne demande aucun cadre autour du contenu.
2. **La couleur de la sélection pour le titre courant et la ligne** (`visuals.selection`), grise pour les autres : le titre courant reste ce qui se voit d'abord, sans passer pour une ligne sélectionnée, dont tout le fond est bleu.
3. **Le fond du titre courant est celui de son contenu** (`panel_fill`). Dans la fenêtre, où la barre est plus sombre, le titre s'en détache.
4. **Le contour est un rectangle arrondi dont le bas est coupé** par le rectangle de découpe du peintre, plutôt qu'un chemin calculé point par point : egui sait déjà dessiner ces arrondis, à toutes les échelles.
5. **Le dessin se fait sous le texte**, en deux temps, avec `WidgetAtom`, sur lequel egui bâtit son propre bouton : `allocate` donne la place et l'état du titre, le contour est dessiné, puis `paint` dessine le texte. Le titre garde les marges et la hauteur d'un bouton, et la touche Entrée.
6. **Un titre survolé, ou qui a le focus, prend les couleurs qu'egui donne à un bouton dans cet état** : le cadre remplacé ne doit pas cacher où est le clavier. Le contour du focus est plus épais, car sa couleur est proche de celle du titre courant. La taille du titre ne dépend pas de son état : rien ne bouge sous le pointeur.
7. **Plusieurs lignes de titres** : chacune a sa ligne, et celle du titre courant s'interrompt sous lui. Déplacer en bas la ligne du titre courant, comme d'anciennes boîtes de Windows, ferait bouger les titres sous le pointeur.
8. **La ligne d'une pile** est dessinée par `Behavior::tab_bar_trailing_ui`, appelé après le dernier titre, et découpée à la pile entière, dont `Tiles::rect` donne la place. `paint_on_top_of_tile` ne dit pas quel genre de conteneur il couvre.

**Alternatives écartées**

- Un fond de couleur sous tout le contenu : illisible avec les styles d'une table.
- `tab_outline_stroke` et `tab_bg_color` d'egui_tiles : ils ne servent qu'au dessin par défaut d'un titre, sans arrondi ni marque de problème, et ne vaudraient pas pour un formulaire.

Bibliothèques : egui 0.37.0 et egui_tiles 0.18.0, déjà utilisées ; API vérifiées dans leurs sources.

## Risks / Trade-offs

- [Un contour par titre charge les écrans à deux niveaux d'onglets] → gris et fins pour les titres qui ne sont pas courants ; à juger à l'essai.
- [La marque de dépôt, en mode design, est dessinée sur la place d'un titre] → cette place ne change pas de sens ; les tests existants la vérifient.
