# Conception

## Context

`ContentWithForm` montre une liste et la fiche de sa ligne sélectionnée. Les cellules de la table sont les champs du formulaire de la classe, dessinés sans cadre au repos (`form/table.rs` de `ortelia-ui-egui`). La fiche ne répète pas les colonnes de la table (`GridFor::Row`, `table_features` dans `ortelia-presentation`).

La vue table de la fenêtre a déjà ce qu'il faut pour des textes : `CellView` (icône, valeur, valeur masquée) et son dessin.

## Goals / Non-Goals

**Goals :** un clic ne fait que sélectionner ; un seul endroit où modifier ; la même lecture dans une vue table et dans un formulaire ; pas de second dessin des cellules en textes.

**Non-Goals :** les options d'une vue table qu'un formulaire ignore déjà (déplacer, filtrer ou choisir les colonnes) ; un changement des tables sans fiche.

## Decisions

1. **Des textes, plutôt que « premier clic sélectionne, second clic modifie ».** Avec deux clics, le même geste a deux effets selon l'état de la ligne, et la saisie directe des tables sans fiche en souffrirait. Ici, la règle se voit : une table avec fiche se lit, la fiche se modifie. C'est le couple maître-détail habituel d'Eclipse.
2. **L'option est sur `ContentWithForm`, et non sur `ContentTable`.** Une table sans fiche se modifie toujours sur place : sur `ContentTable`, la case serait décochée alors que la table se modifie. Le nom `editInTable` dit où l'on modifie, car la fiche, elle, se modifie dans tous les cas.
3. **`editInTable` est sans effet avec un arbre**, et non refusée. En mode design, passer de la table à l'arbre laisserait sinon une erreur sur une case que le formulaire ne montre plus. La case est masquée par une condition `InstanceOf` sur `viewer`.
4. **Le défaut est la table en textes**, sans migration : c'est le comportement voulu presque partout. Deux formulaires de la fenêtre de design déclarent `editInTable`. Pour les libellés, on tape une traduction après l'autre ; pour les présentations, on coche des cases sur plusieurs classes.
5. **La fiche est complète** à côté d'une table en textes (`ortelia-presentation`) : `GridFor::Row` dit si les colonnes en sont retirées. Sans cela, une valeur montrée en colonne ne se modifierait nulle part. La référence de `rowPer` reste retirée : elle nomme la ligne.
6. **Une propriété en colonne sans champ de formulaire se lit seulement.** La fiche est le formulaire que déclare la classe : y ajouter un champ serait implicite.
7. **Valeur d'une cellule** (`ortelia-presentation`) : `TableCell` rend une `CellView`, le type que lit déjà la vue table. Elle part de ce que montre le champ dans la copie de travail, texte en cours de frappe compris : la cellule suit la frappe. L'icône d'une colonne se calcule comme le style (`form/looks.rs`, `RowObjects`), pour les seules lignes dessinées. Une fonction en dehors de `form/content.rs`, déjà proche de 2 000 lignes.
8. **Dessin partagé** (`ortelia-ui-egui`) : `draw_cell` de `table.rs` sert aux deux tables. Il prend l'alignement, la place de l'icône et le nom de la colonne au lieu de la colonne d'une vue table. Une ligne a la hauteur d'une ligne de vue table, même pour une zone de texte, dont les sauts de ligne deviennent des espaces.
9. **Clavier** : une zone de focus pour toute la table, avec `rows::read_arrows`, comme la vue table et l'arbre d'un contenu. Les cellules ne sentent rien ; le clic est celui de la ligne. La flèche donne l'intention de sélection qui existe déjà.
10. **Ligne ajoutée** : le focus attendu va au premier champ de la fiche au lieu de la première cellule. La présentation dit déjà quelle ligne vient d'être ajoutée (`RevealedRow::added`).
11. **Une saisie en cours dans la fiche** se termine quand la table prend le focus, comme au départ de tout champ : changer de ligne ne perd rien.

**Alternatives écartées**

- Rendre les cellules désactivées : le texte serait grisé, et une liste de choix garderait sa flèche.
- Ouvrir la saisie par un double-clic : un geste caché, et deux endroits où modifier. À revoir si l'essai le demande.
- Mettre l'option dans la section table de la classe : la même classe peut avoir une table avec fiche ici, et sans fiche ailleurs.

Bibliothèques : egui 0.37.0 et egui_extras 0.37.0, déjà utilisées de la même façon par la vue table. Aucune nouvelle.

## Risks / Trade-offs

- [Un geste de plus pour changer une valeur vue dans la table] → `editInTable` pour les tables que l'on remplit en série.
- [La fiche répète les colonnes, et s'allonge] → elle défile seule. Dans la fenêtre de design, la section table des colonnes peut se réduire à l'essentiel si l'essai le montre utile.
- [Une application existante a une colonne sans champ de formulaire] → la valeur ne se modifie plus. Le guide le dit ; il suffit d'ajouter le champ, ou `editInTable`.
- [Les essais qui tapent dans une cellule d'une table avec fiche] → les réécrire dans la fiche, ou déclarer `editInTable` quand c'est ce mode qu'ils vérifient. Aucun n'est retiré.
- [Fiche de style à droite dans une fenêtre étroite] → la largeur minimale du formulaire en tient compte, et la séparation se glisse.
