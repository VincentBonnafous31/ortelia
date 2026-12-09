# Tâches : visibilité des éléments d'un formulaire

## 1. Format de `app.json` (ortelia-config)

- [x] 1.1 `APP_FORMAT_VERSION` à `0.19`, et `formatVersion` à `0.19` dans `examples/annuaire/app.json`, `examples/model-editor/app.json` et tous les fichiers des tests qui citent `0.18` (scénario « Ancienne version » : `0.18` refusé en citant `0.18` et `0.19`) ; vérifier par `cargo test --workspace`.
- [x] 1.2 Clé facultative `visible: Option<ConditionDef>` de `FieldDef`, `GroupDef`, `SeparatorDef` et `TextDef`, avec une doc `///` écrite pour l'utilisateur ; tests de lecture (« Groupe visible selon le type de base », « Élément sans condition », « Condition mal formée ») ; régénérer `schemas/app.schema.json` par `cargo xtask gen-schemas` et vérifier par `cargo xtask gen-schemas --check` et un test du schéma (« Clé `visible` des quatre éléments »).
- [x] 1.3 Vérification de la condition par `check_condition` contre la classe de la présentation, à `<position>.visible`, erreurs en `ConfigError::Condition`, condition rangée dans `CheckedField` et dans les variantes de `CheckedElement` (D110) ; tests « Chemin inconnu », « Condition dans un groupe » et « Erreur de condition et erreur d'étendue ».

## 2. Visibilité dans la présentation (ortelia-presentation)

- [x] 2.1 Condition de chaque cellule gardée dans `FormGrid` (les deux cellules d'un champ portent la même), et placements des cellules visibles par grille dans `FormView`, calculés par `Grid::new` sur les seules cellules visibles, groupe masqué entièrement `None`, toutes les cellules à condition masquées sans objet (D111, D113) ; tests « Champ masqué entre deux champs », « Groupe masqué », « Formulaire vide avec une condition » et « Annuaire au lancement » (inchangé).
- [x] 2.2 `FormView::refresh_if_stale` appelé après chaque intention (`AppState::dispatch`), et au début d'une image si l'objet montré ou la révision du document a changé (`AppState::prepare`, D112) ; tests « Type de base choisi dans le formulaire », « Annuler rétablit la visibilité » et « Changement par une transaction ».
- [x] 2.3 Placements exposés par `FormRef` à l'interface ; tests « Facette masquée après un changement de type de base » (motif gardé dans le document) et « Problème d'un champ masqué » (compté dans le bandeau).

## 3. Dessin (ortelia-ui-egui)

- [x] 3.1 `draw_grid` et la mesure de la largeur minimale d'un groupe lisent les placements de la vue et sautent une cellule sans placement (D114) ; test egui_kittest sur une application d'essai dont un champ est masqué (ni son libellé ni son widget dans l'arbre d'accessibilité), et les tests et captures existants du formulaire restent verts.

## 4. Éditeur de modèles (examples/model-editor)

- [x] 4.1 Formulaire de `DataType` dans `app.json` (D115), titres `groupe.chaine` (« Chaîne », « Text ») et `groupe.nombre` (« Nombre », « Number ») ; tests de `model_editor_tests.rs` : « Type de donnée de base String », « Type de base changé avant Appliquer », « Type de base sans facette », « Facette sans objet gardée visible », « Titres en anglais », le test egui_kittest « Groupe masqué absent de l'affichage », et le scénario « Classe sélectionnée » de « Formulaire de l'objet sélectionné », inchangé.
- [x] 4.2 Cinq contraintes `WARNING` de `DataType` dans `metamodel.model.json` (`facetteMotif`, `facetteLongueurMin`, `facetteLongueurMax`, `facetteMin`, `facetteMax`, D116), messages `contrainte.facette-*` en français et en anglais dans `app.json` ; tests « Motif d'un texte », « Motif d'un entier », « Minimum d'une date », « Minimum d'un décimal », « Exemples sans problème » (les trois fichiers de modèle des exemples, sans problème) et « Motif d'un entier » de l'éditeur (avertissement sur le champ `Motif`, le bandeau et l'arbre).
- [x] 4.3 Capture `model_editor_data_type` (type de donnée `TexteLong` sélectionné), produite dans WSL2 par `UPDATE_SNAPSHOTS=1`, regardée avant d'être versionnée ; les captures existantes de l'éditeur restent identiques.

## 5. Documents et vérifications

- [x] 5.1 `docs/architecture-couches.md` (D110 à D117), `CLAUDE.md` (état, format 0.19 de `app.json`, formulaire du type de donnée de l'éditeur, conventions egui du formulaire : cellules sans placement) et `docs/feuille-de-route-editeur-modeles.md` (point 2 de l'incrément 13 fait, point « à trancher » tranché) ; relire que rien ne renvoie à `docs/cadrage-prive/`.
- [x] 5.2 `/code-review` sur le diff, `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) ; test manuel de l'éditeur par l'utilisateur (`tools/launch.sh -- examples/model-editor` : changer le type de base de `TexteLong`).

## Workflow follow-up

- Archiver le changement (`/openspec-archive-change visibilite-champs`) après la revue et le test manuel.
- Puis explorer `edition-contraintes`, dernier changement de l'incrément 13.
