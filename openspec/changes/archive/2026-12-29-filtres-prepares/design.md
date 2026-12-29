# Conception

## Context

Une vue table (`ortelia-presentation`, `table.rs`) calcule ses lignes par étapes : la liste, l'ordre trié, puis les lignes que gardent le filtre de texte et ceux des colonnes. Les conditions existent déjà, compilées contre une classe (`ortelia-model`), et un `Evaluator` les évalue sur beaucoup d'objets. La section table d'une classe donne ses options (`ortelia-config`).

## Goals / Non-Goals

**Goals :** un choix d'un clic pour une question courante ; rien de nouveau à apprendre pour écrire la condition ; aucun coût par image, ni par lettre tapée dans le filtre de texte.

**Non-Goals :** combiner deux filtres préparés ; les tables de formulaire ; un langage de filtre.

## Decisions

1. **La liste se déclare dans la section table** (`preparedFilters`, `ortelia-config`), avec les autres options : elle vient donc de la même section qu'elles, une seule pour une liste de plusieurs classes.
2. **Un nom et un libellé** : l'état de session cite le nom, qui ne change ni avec la langue ni avec le texte. Le nom vide est refusé, et deux filtres d'une table ne partagent pas le leur.
3. **`active`, un booléen sur le filtre**, et non le nom du filtre actif sur la section : une case de sa ligne en mode design, sans référence à une liste voisine. En contrepartie, la vérification refuse deux filtres actifs.
4. **La condition porte sur la classe de la section.** Si cette section vient de la première classe concrète d'une liste mêlée, un objet d'une autre classe n'a pas les propriétés lues : le filtre ne le garde pas. Il garde pour cela la classe dont il vient (`CheckedPreparedFilter::class`).
5. **Le résultat d'une condition est gardé pour la révision**, une réponse par objet de la liste (`ortelia-presentation`, `table/prepared.rs`) : taper dans le filtre de texte ne l'évalue pas de nouveau. Une condition peut lire un autre objet, par une référence ou parmi ses voisins : toute révision du Document efface donc ces réponses. Un seul `Evaluator` sert à toute la liste, pour que `Unique` ne compte ses voisins qu'une fois.
6. **« Toutes les lignes » est un choix comme un autre** : l'état de session l'écrit par un nom vide. Sans cela, une table dont un filtre est actif à l'ouverture ne se souviendrait pas que l'utilisateur l'a enlevé. Comme pour le suivi de la sélection, le choix est écrit dès que la table a des filtres préparés, et un choix déclaré qui change l'emporte sur celui de l'utilisateur.
7. **Une création l'enlève**, comme les autres filtres : la ligne de l'objet créé, presque vide, conviendrait rarement à la condition, et ne serait pas montrée.
8. **La liste est une `ComboBox` d'egui 0.37**, avant le filtre de texte, coupée par « … » quand son libellé est trop long. Aucune bibliothèque.
9. **Trois onglets dans la section table du mode design** : colonnes, filtres préparés et tri, par l'élément `Tabs` des formulaires, déjà utilisable par toute application. À la suite, trois listes et leurs fiches demanderaient de faire défiler l'onglet.

## Risks / Trade-offs

- [Un filtre actif à l'ouverture cache des lignes sans que l'utilisateur l'ait demandé] → son libellé est écrit dans le bandeau, et le nombre d'éléments dit `3 / 10`.
- [Une condition longue sur 100 000 lignes] → mesurée, avec le même seuil de 200 ms que les autres filtres.
- [Le tri demande un clic de plus en mode design] → les colonnes, que l'on change le plus, sont dans le premier onglet.
