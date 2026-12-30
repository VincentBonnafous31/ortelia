# Conception

## Context

Les options d'une table (`TableOptions`, `ortelia-config`) valent déjà pour une vue table et pour un contenu en table. Les deux sont dessinées par `egui_extras::TableBuilder` 0.37, avec des lignes de même hauteur : il ne dessine que les lignes visibles, et calcule leur place par une multiplication. egui teinte une ligne sur deux avec `Visuals::faint_bg_color`, qui ajoute 5 niveaux sur 255 au gris de la fenêtre.

## Goals / Non-Goals

**Goals :** une seule règle pour les deux tables ; aucun coût de plus sur 100 000 lignes ; rien ne change dans une application qui ne déclare rien, sauf la teinte.

**Non-Goals :** des lignes de hauteurs différentes ; un thème de couleurs déclaré par l'application.

## Decisions

1. **Quatre hauteurs nommées** (`RowHeight` : `compact`, `normal`, `medium`, `large`), et non un nombre de points : les tables d'une application restent cohérentes, et la valeur en points reste l'affaire de l'interface (`ortelia-ui-egui`, à côté des autres dimensions des lignes). La plus basse est celle d'une icône : au-dessous, elle serait rognée.
2. **Même hauteur pour toutes les lignes.** Une hauteur ajustée au texte obligerait à mettre en page toutes les cellules avant de dessiner la première ligne.
3. **Le nombre de lignes de texte vient de la place** : une cellule montre autant de lignes entières que sa hauteur en contient. Deux tiennent dans une grande ligne, une seule dans les autres. Aucun nombre à garder d'accord avec la hauteur, et une police plus haute n'est pas rognée.
4. **Dessin** : au-delà d'une ligne, `draw_cell` met le texte en page avec `TextWrapping::max_rows` et le donne à `Label` déjà mis en page. egui garde le résultat d'une image à l'autre et montre le texte entier en infobulle s'il est coupé, comme sur une ligne.
5. **Dans une table modifiable d'un formulaire, la hauteur est un minimum** : la ligne d'un champ de saisie, ou d'une zone de texte, est déjà plus haute que 20 points et reste entière.
6. **La teinte se règle une fois par contexte egui**, pour chaque thème (`Context::style_mut_of`), avec la police grasse (module `look`). Toutes les tables et tous les arbres la prennent, sans rien passer à chacun. Le fond d'un style et celui de la sélection se peignent par-dessus, comme avant. En thème clair, le fond d'une case à cocher ou d'un bouton radio au repos passe du gris 230 au gris 210 : egui la dessine sans bord, et elle se perdait sur la teinte.

## Risks / Trade-offs

- [Presque toutes les captures d'image changent] → la teinte est faite et regardée à part de la hauteur, pour ne pas cacher une régression.
- [Un nombre trop long pour sa colonne passe sur deux lignes au lieu de finir par `…`] → aucun chiffre n'est perdu, et seulement dans les grandes lignes.
