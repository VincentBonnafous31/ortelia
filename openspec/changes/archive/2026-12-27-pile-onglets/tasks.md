# Tâches : des vues empilées en onglets

## 1. Format

- [x] 1.1 `TabStackDef`, clé `title` et vérification dans `ortelia-config`, format 0.41, messages dans les deux langues (D398, D399) ; `app.model.json`, schémas régénérés, fichiers du dépôt au format 0.41. Tests de « Pile d'onglets » et de « Titre d'un onglet ».
- [x] 1.2 Application de design : libellés, icône, actions, formulaire d'une vue, créateur du titre (D409). Tests de « Pile d'onglets dans la fenêtre de design ».

## 2. Présentation

- [x] 2.1 `TabStackNode` : titres, onglet courant, intention `ShowTab`, changement de langue, marque des modifications non appliquées (D399, D400, D403, D404). Tests de `tab-stacks`.
- [x] 2.2 État de session et changement de configuration (D400, D401). Tests de `session-state` et de `configuration-preview`.
- [x] 2.3 Gestes du menu de la disposition (D405 à D408). Tests de `layout-editor`.

## 3. Interface

- [x] 3.1 Conteneur `Tabs` d'egui_tiles, titres et intention (D402). Tests sans écran.
- [x] 3.2 Capture `tab_stack`, regardée avant d'être versionnée.

## 4. Vérification

- [x] 4.1 Documents : `CLAUDE.md`, `docs/architecture-couches.md` (D398 à D409), `docs/feuille-de-route-annuaire-design.md`.
- [x] 4.2 `/code-review`, `/simplify`, `/verifier`, `table-bench` sur 100 000 personnes (seuils inchangés), puis compilation de la version Windows.
- [x] 4.3 Test manuel par l'utilisateur.
