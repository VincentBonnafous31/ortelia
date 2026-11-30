# Tâches : metamodele

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Format 0.2 des fichiers de modèle (`ortelia-model`)

- [x] 1.1 Passer les types de lecture au format 0.2 (design.md, D1) :
  - `EnumDef { name, literals: Vec<LiteralDef> }` avec `LiteralDef { name }`, sans `base_type`, `literals` facultatif ; le compilateur reprend les noms des littéraux ;
  - `ConstraintDef.severity: Option<Severity>` (`ERROR`, `WARNING`, `INFO`) ;
  - `ModelFile` sans `$schema` ;
  - `MODEL_FORMAT_VERSION` à `0.2` ;
  - `PartialEq` sur `ModelFile` et les types `*Def` (pour la tâche 3.2) ;
  - au nouveau format : `examples/annuaire/annuaire.model.json`, `examples/reseau-meteo/reseau.model.json`, et tous les modèles écrits dans les tests du workspace (`ortelia-model`, `ortelia-config`, `ortelia-service`, `ortelia-presentation`, `ortelia-ui-egui`, `xtask`).

  Le métamodèle n'est pas encore réécrit : son test actuel (`metamodel_model_needs_multi_valued_attributes`) se contente, en attendant la tâche 2.1, de vérifier qu'il ne se lit pas au format 0.2.

  Vérifier :
  - un test par scénario des exigences « Lecture des fichiers de modèle », « Énumérés et types dérivés », « Version du format des fichiers de modèle », « Littéraux uniques dans un énuméré » et « Sévérité d'une contrainte » du delta de `metamodel` ;
  - `cargo test --workspace` passe, captures comprises.

## 2. Métamodèle décrit avec lui-même

- [x] 2.1 Réécrire `examples/model-editor/metamodel.model.json` selon design.md, D3 (`Type`, `DataType`, `Enum`, `EnumLiteral`, sans `$schema`), et remplacer `metamodel_model_needs_multi_valued_attributes`. Vérifier : un test par scénario de l'exigence « Métamodèle décrit avec lui-même » du delta de `metamodel`.

## 3. `app.json` 0.10, schémas, garde et aller-retour

- [x] 3.1 `app.json` au format 0.10 (design.md, D2) : `AppFile` sans `$schema`, `APP_FORMAT_VERSION` à `0.10`, `examples/annuaire/app.json` sans `$schema` et en 0.10, et tous les `app.json` écrits dans les tests. Vérifier : un test par scénario des exigences « Version du format » et « Fichier `app.json` mal formé refusé » du delta d'`app-config` (dont « Clé `$schema` refusée ») ; l'annuaire s'ouvre sans erreur ni avertissement ; `cargo xtask gen-data --model annuaire --count 10 --out <dossier temporaire>` écrit une application qui s'ouvre.
- [x] 3.2 Régénérer les schémas (`cargo xtask gen-schemas`), adapter leurs tests (`xtask/src/schemas.rs`), et ajouter `.vscode/settings.json` (design.md, D6). Vérifier : un test par scénario des exigences « Schémas générés depuis le code » et « Fichiers associés à leur schéma par leur nom » du delta de `config-schemas` ; `cargo xtask gen-schemas --check` se termine avec le code 0.
- [x] 3.3 Écrire le test de garde (design.md, D4). Vérifier : un test par scénario de l'exigence « Métamodèle conforme au schéma des fichiers de modèle » du delta de `config-schemas` (les cas d'échec sur un schéma modifié en mémoire).
- [x] 3.4 Écrire les tests d'aller-retour dans `ortelia-service` (design.md, D5). Vérifier : un test par scénario de l'exigence « Fichiers de modèle lus comme des données » du delta de `metamodel`.

## 4. Documents et vérifications

- [x] 4.1 Mettre à jour les documents (design.md, D7) : `docs/architecture-couches.md` (section 15, D43 et D44), `CLAUDE.md` (schémas JSON, exemples, état du projet), `docs/feuille-de-route.md` (incrément 7 fait). Vérifier : aucun document versionné ne mentionne encore la clé `$schema` des exemples ni les formats 0.1 et 0.9 comme formats courants (`grep`).
- [x] 4.2 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et pour la cible Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` entièrement vert.

## Workflow follow-up

- Commit et pull request sur demande de l'utilisateur.
- Archiver le changement (`/openspec-archive-change`) sur la même branche, avant la fusion de la pull request.
