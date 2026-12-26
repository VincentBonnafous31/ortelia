# Tâches : ranger un contenu en arbre à la souris

## 1. Présentation

- [x] 1.1 `TreePointer`, `DropMark` et `ContentTree::drop_place` (D359, D361) : quarts, moitiés, premier enfant, niveaux, refus, liste sans ordre, lecture seule. Tests des scénarios de « Place désignée par le pointeur ».
- [x] 1.2 `TreeAction::Drop` (D360, D365) : destination recalculée, saisie lue, nœud sélectionné et montré. Tests des scénarios de « Déplacer un nœud à la souris », dont le contenu gardé, Annuler et une intention périmée.

## 2. Interface

- [x] 2.1 Lignes sensibles au glissement pour cet arbre seulement, nœud tenu, intention au dépôt, Échap (D362). Tests sans écran, dont le clic simple et les deux autres arbres.
- [x] 2.2 Trait, cadre, ligne atténuée, curseur (D363) et défilement au bord (D364). Test d'un long arbre ; capture `design_form_drag`, regardée.

## 3. Fenêtre de design

- [x] 3.1 Test du critère « Fini quand » : champs de `Personne` rangés par les intentions de dépôt, appliqués une fois, enregistrés et rouverts.

## 4. Vérification

- [x] 4.1 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D359 à D365), `docs/feuille-de-route-annuaire-design.md`.
- [x] 4.2 `/code-review`, `/simplify`, `/verifier`, puis compilation de la version Windows.
- [x] 4.3 Test manuel par l'utilisateur, sur une copie de l'annuaire : critères « Fini quand » de la proposition, et un geste dans un arbre qui défile.
