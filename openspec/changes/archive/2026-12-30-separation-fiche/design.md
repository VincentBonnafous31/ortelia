# Conception

## Context

`ContentWithForm` montre une liste (table ou arbre) et la fiche de sa ligne sélectionnée. La hauteur de la liste vient aujourd'hui de `Filling` (`ortelia-ui-egui`) : la moitié de la partie visible, ou ce que le reste du formulaire laisse libre, mesuré à l'image précédente. Ce calcul évitait un vide sous un arbre dont la fiche est courte. Il fait aussi bouger la liste à chaque sélection.

Les fiches s'imbriquent. En mode design : la table des présentations, la fiche d'une présentation, la table de ses colonnes, la fiche d'une colonne, les règles de son style.

## Goals / Non-Goals

**Goals :** rien ne bouge à la sélection ; l'utilisateur choisit la taille, et la retrouve ; pas de vide sous la fiche de la liste principale ; moins de code qu'aujourd'hui pour le calcul des hauteurs.

**Non-Goals :** une taille déclarée dans `app.json` ; des séparations imbriquées ; les listes sans fiche.

## Decisions

1. **Deux présentations, selon la place de la liste.** À la fin du formulaire d'une vue, une séparation et deux zones qui défilent, comme un `SashForm` de SWT. Ailleurs, une poignée au bord de la liste, et la fiche dans le défilement de ce qui la contient. Une séparation à chaque niveau couperait la hauteur en deux, puis en quatre, avec autant de barres de défilement.
2. **La place se lit dans la configuration, non à l'écran** (`ortelia-presentation`) : le dernier élément du formulaire tel qu'il est déclaré, et non le dernier visible. Un champ masqué par une condition ne fait donc pas passer d'une présentation à l'autre.
3. **Une taille en points, et non une part.** Agrandir la fenêtre agrandit la fiche, où l'on travaille. C'est aussi l'unité des largeurs de colonne. La taille de départ, elle, est une part de la hauteur visible : elle convient à toute fenêtre et ne dépend pas de la sélection.
4. **Une taille par référence** (`RefId`), et non par objet : passer d'une classe à l'autre dans les présentations ne change rien. Une même référence montrée à deux profondeurs a la même taille. La hauteur et la largeur sont gardées à part, car `side` peut changer.
5. **La vérité est dans la présentation.** Nouveau module `form/sizes.rs` : `ListSizes`, une courte liste parcourue du début à la fin, et `FormIntent::ResizeList { reference, side, size }`, où `size` vaut `None` après un double-clic. `FormRef::list_size` la donne à l'interface. Les bornes dépendent de la police et de la vue : l'interface les applique au dessin, sans changer la taille gardée.
6. **Le geste** (`ortelia-ui-egui`, nouveau module `form/split.rs`) : une seule fonction dessine la séparation et la poignée. Elle s'appuie sur `Ui::interact` avec `Sense::CLICK | Sense::DRAG`, sans focus pour que Tab passe de la liste à la fiche, le curseur `ResizeVertical` ou `ResizeHorizontal`, et le rôle d'accessibilité `Splitter`, par lequel les tests la trouvent. La taille se calcule d'après la position du pointeur, et non par cumul des déplacements : après une butée, la séparation ne se décale pas du pointeur.
7. **`Filling` disparaît**, avec sa mesure à l'image précédente, son image de plus et le maintien de la ligne sélectionnée quand la liste rétrécissait. La liste ne rétrécit plus que par un geste de l'utilisateur.
8. **`Page` est celle de la zone** : dans la fiche qui défile seule, la hauteur visible est la sienne. Une liste imbriquée se mesure donc à la place qu'elle a vraiment. Une zone qui défile garde pour elle ce que son contenu demande à montrer (`scroll_to_rect`), même dans le sens où elle ne défile pas, et egui ne laisse pas lire cette demande : `Drawer::to_show` la transmet à ce qui contient la zone. Elle porte la place du champ que le clavier vient d'atteindre, ou celle du curseur pendant la frappe : un long texte se suit à son curseur, non à son début.
9. **État de session** (`ortelia-presentation`, `session.rs`) : `form: { lists: [...] }` dans une vue, à côté de `table`, et `views` dans `design`. Ces clés sont nouvelles et facultatives : la version du fichier ne change pas. `merge` garde les tailles de l'utilisateur, puisque `app.json` n'en déclare aucune. Une classe et une référence s'écrivent par leur nom, comme dans `app.json`, car un `RefId` ne vaut que pour un modèle compilé.
10. **Fenêtre de design** : son `AppState` n'a pas de fichier d'état. La fenêtre principale lui donne ses tailles à l'entrée, et les reprend à la sortie et à l'enregistrement, comme elle le fait pour la taille de la fenêtre.

**Alternatives écartées**

- `egui::Panel` avec `resizable(true)` (egui 0.37) : il garde la taille dans la mémoire d'egui, hors de la présentation et de l'état de session, et ne convient pas dans un formulaire qui défile.
- `egui_tiles` 0.18, qui dessine les séparations de la fenêtre : il lui faudrait un arbre de tuiles par liste.
- Ajuster la liste à ses lignes quand elles sont peu nombreuses : la taille changerait d'un objet à l'autre.

Bibliothèques : egui 0.37.0, dont l'API a été vérifiée dans Context7 et dans les sources. Aucune nouvelle.

## Risks / Trade-offs

- [Un vide sous une liste courte] → c'est le prix d'une taille fixe. L'utilisateur réduit la liste une fois, et la taille est gardée.
- [Une liste courte au départ, comme les libellés, dont la fiche n'a qu'un champ] → même réponse. Si l'essai montre que le départ ne convient pas, la part de deux cinquièmes se change en un endroit.
- [La molette au-dessus d'une liste imbriquée fait défiler la liste, puis la fiche] → c'est déjà le cas aujourd'hui.
- [Une fenêtre très basse] → les minimums l'emportent, et le formulaire défile.
- [Une classe renommée en mode design perd la taille de ses listes] → elles reprennent la taille de départ, sans erreur.
- [Beaucoup de captures d'image changent] → les regarder une par une avant de les versionner.
