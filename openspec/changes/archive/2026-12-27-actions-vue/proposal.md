# Proposition : cocher les actions d'une vue à sa place

## Why

Une table ou un arbre ajouté en mode design se configure à sa place, mais il n'a aucun bouton : pour y ajouter ou supprimer un objet, il faut créer une action dans la fenêtre de design, lui donner un texte et un raccourci, puis une entrée dans le bandeau et une autre dans le menu. Les actions utiles se déduisent pourtant des données que la vue montre.

Ce changement est le deuxième des quatre de l'incrément 23 (« Actions, menus et jalon », `docs/feuille-de-route-annuaire-design.md`), après `table-actions`. Il avance vers son critère « Fini quand », le jalon de l'application 3.

## What Changes

- **Actions dans la configuration d'une vue** : pour une table ou un arbre, une ligne par action proposée d'après ses données (`Ajouter : Personne`, `Supprimer`), avec une case `Bandeau` (table seulement) et une case `Menu`.
- **Actions déjà citées** par la vue, d'un autre genre : elles ont aussi leur ligne, pour être retirées.
- **Appliquer** écrit les cases changées, dans la même transaction que les autres réglages : une action qui existe est réutilisée ; sinon elle est créée, avec son texte dans chaque langue et un raccourci libre.
- Une vue ajoutée, ou dont le genre change, a ses cases décochées.
- Tout est écrit dans `app.json`, dont le format ne change pas.

## Capabilities

### New Capabilities

Aucune.

### Modified Capabilities

- `view-configuration` : actions proposées, cases, action créée ou réutilisée, raccourci.
- `ui-snapshots` : la capture de la configuration d'une vue montre les actions.

## Impact

- `ortelia-config` : actions proposées pour des données, et action qui convient à une vue, par les règles de la vérification.
- `ortelia-presentation` : module `view_config::actions`, textes dans les deux catalogues.
- `ortelia-ui-egui` : la grille des cases ; la capture `view_configuration` change.
- Aucune dépendance nouvelle, aucun changement de format.

## Hors périmètre

- **Ordre des entrées, sous-menus, séparateurs, barre de la fenêtre** : changement `menus-arbre`. Une entrée cochée se met à la fin.
- **Texte et raccourci d'une action** : dans la table des actions de la fenêtre de design.
- **Actions de la fenêtre et de source** (Enregistrer, Ouvrir…) : proposées seulement si la vue les cite déjà.
- **Supprimer une action que plus rien ne cite** : dans la table des actions.
- **Création dans une référence simple** : seules les listes sont proposées.

## Fini quand

Dans une copie de l'annuaire sans action, en mode design : on coche `Ajouter : Personne` et `Supprimer` pour le bandeau et le menu de la table, on applique, et les deux boutons ajoutent et suppriment une personne, Ctrl+N et Suppr compris. On coche les mêmes dans le menu de l'arbre : aucune action de plus n'est créée. On enregistre et on rouvre, sans erreur.
