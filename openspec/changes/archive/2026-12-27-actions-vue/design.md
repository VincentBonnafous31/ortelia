# Conception : cocher les actions d'une vue à sa place

## Context

Voir `proposal.md` pour la motivation. Ce qui existe et sert ici :

- La configuration d'une vue (D387 à D397) : réglages changés seuls gardés, tout recalculé après chaque intention, une transaction à Appliquer, faite d'un `Plan` de ce qui change.
- La vérification sait quelles actions conviennent à une table (`table_accepts`) et à un arbre (`tree_children`), dans `ortelia-config`.
- `menu_entries::remove_entries` retire des entrées, puis les menus vidés et les séparateurs restés seuls (D422).

## Goals / Non-Goals

**Goals :** des boutons en deux clics ; une configuration qui reste sans erreur ; rien d'implicite, tout dans `app.json`.

**Non-Goals :** ranger les entrées, ou régler une action. La fenêtre de design le fait.

## Decisions

### D424. Les lignes viennent des données, par `ortelia-config`

`CheckedApp::proposed_actions` donne des `CheckedActionKind`, ce qu'une action vérifiée fait déjà : la comparer à une action déclarée est alors direct. Pour un arbre, il parcourt les classes atteintes par les enfants que l'arbre montre, sans entrer dans une branche en lecture seule. Le contenant d'une création est la plus haute classe dont l'arbre montre la liste, pour que ses sous-classes partagent une action. `CheckedApp::view_accepts` réunit les règles de la vérification pour une table et pour un arbre ; un test passe chaque proposition à la vérification.

### D425. Une seule suppression

Limitée à la classe de la liste, ou des listes si elles ont le même type : dans l'annuaire, le menu de l'arbre ne propose pas de supprimer le nœud `Annuaire`. Avec plusieurs types, une suppression sans classe plutôt qu'une par type : elles auraient toutes Suppr. Une suppression que la vue cite déjà prend cette ligne, quelle que soit sa classe, plutôt que d'en montrer deux.

### D426. Une case est désignée par ce que fait l'action

La clé d'une ligne (`ActionKey`) est faite de noms complets de classe et de référence, ou de l'identifiant de l'action pour celles qui ne sont pas proposées. Les identifiants du modèle changent à chaque reconstruction de l'aperçu, et une action à créer n'en a pas. Une ligne disparue emporte sa case changée : contrairement à un autre réglage (D390), une case qu'on ne voit plus ne pourrait pas être corrigée.

### D427. Réutiliser d'abord

Une action qui fait la même chose est citée, jamais copiée : son texte et son raccourci restent les mêmes partout. L'infobulle dit laquelle, ou que l'action sera créée. *Écarté* : demander à chaque fois.

### D428. Texte de l'action créée

`Ajouter : Personne`, et non « Ajouter une personne », dont l'article dépend du mot. Le texte est écrit dans chaque langue de l'application, avec le libellé de la classe dans cette langue et le verbe du catalogue d'Ortelia, selon sa règle (français, sinon anglais). Il passe par le module `label_sync`, qui connaît les objets des libellés.

### D429. Raccourcis

Une création cherche un raccourci libre dans toute l'application, car un arbre propose souvent les créations de plusieurs tables. Une suppression le cherche dans la vue seulement : chaque table a la sienne, avec Suppr, et une vue n'en propose qu'une. Une collision venue d'actions écrites autrement est refusée avec sa raison, plutôt que de changer une action que d'autres vues citent.

### D430. Écriture

Dans la transaction des réglages (D395), après le retrait des actions qui ne conviennent plus : l'action est trouvée ou créée, puis citée à la fin de la liste, ou retirée par `remove_entries`. Les classes d'une action sont des liens vers les objets `Class` du modèle édité, trouvés par leur nom complet dans l'analyse ; si l'un manque, rien n'est écrit.

### D431. Dessin

Une grille (`egui::Grid`) sous l'identifiant : le nom de l'action, puis une case sans texte par endroit, nommée pour l'accessibilité. En dernier, car sa hauteur dépend du modèle. egui 0.37 : seulement des widgets que le projet emploie déjà.

## Risks / Trade-offs

- [Un grand modèle donne beaucoup de lignes pour un arbre] → la configuration défile ; les classes sont visitées une fois.
- [Une action décochée partout reste déclarée] → voulu : une autre vue peut la reprendre ; la table des actions la supprime.
- [Une classe renommée pendant le réglage oublie sa case] → la case se voit décochée avant Appliquer.

## Migration Plan

Aucune : aucun format ne change.

## Open Questions

Aucune.
