# Tâches : imports

## 1. Format des fichiers de modèle 0.8 (`ortelia-model`, exemples)

- [x] 1.1 `ModelFile.imports` (`ImportDef { model }`, `deny_unknown_fields`, avant `packages`), `MODEL_FORMAT_VERSION` à `0.8` ; classe `Import` et `Model.imports` dans le métamodèle (avant `packages`), `Model.formatVersion` par défaut à `0.8` ; tous les `*.model.json` du dépôt (`examples/`, `crates/ortelia-model/builtin/problems.model.json`) et les textes de modèle des tests à `0.8` ; `cargo xtask gen-schemas` ; `metamodel_schema` apparie `ImportDef` et `Import` ; tests des scénarios « Fichier sans imports », « Clé inconnue dans un import » (`model-imports`), « Version inconnue », « Compilation du métamodèle », « Imports d'un modèle » (`metamodel`), « Valeur par défaut égale à la version lue » (`default-values`) ; workspace au vert

## 2. Chargement par les imports (`ortelia-model`)

- [x] 2.1 `Model::load_from(root, read)` (module `metamodel::load`) : `ReadFile`, `ReadError`, noms réservés traités par le modèle, parcours en profondeur postfixe avec états, clé d'identité, erreurs `ImportNotFound`, `ImportUnreadable`, `ImportCycle` (messages dans `model.ftl` fr et en, exemples dans `message::samples()`), suppression de `BuiltinTwice`, package `ortelia` refusé pour tout fichier non intégré atteint ; `Model::load` rendu privé et `problems_model` adapté ; tests avec une `HashMap` de textes des scénarios de « Chargement à partir d'un modèle racine », « Fichier chargé une seule fois », « Import introuvable », « Cycle d'imports refusé », « Erreurs de lecture des fichiers importés » (`model-imports`), et des scénarios réécrits de `metamodel` (« Modèle réparti sur deux fichiers », « Erreurs situées dans leur fichier », « Erreurs de lecture de tous les fichiers », « Package `ortelia` réservé »)

## 3. Périmètre des noms (`ortelia-model`)

- [x] 3.1 `compile(files, builtin, scopes)` : index des classes et des types par périmètre (partagés entre fichiers de même périmètre), super-classe, types des propriétés et type de base d'un type de donnée résolus dans le périmètre du fichier de la déclaration ; `ModelError::NotImported { name, file }` (message fr et en, exemple) ; périmètres calculés par `load_from` (le fichier et ses imports directs), aucun pour `Model::compile` ; tests des scénarios « Homonyme d'un modèle non importé », « Homonymes tous deux importés », « Import d'un import non transitif », « Même classe dans deux modèles indépendants » (`model-imports`)
- [x] 3.2 `check_condition` reçoit `ClassNames` (`Model` pour `ortelia-config`, `Scope` pour les contraintes) ; `ConditionErrorKind::NotImported { class, file }` (message fr et en, exemple) ; test du scénario « Classe d'une condition hors du périmètre » (`model-imports`) ; tests de `ortelia-config` inchangés au vert

## 4. `app.json` 0.24 et ouverture (`ortelia-config`, `ortelia-service`)

- [x] 4.1 `ModelSection { file, root }`, `APP_FORMAT_VERSION` à `0.24`, et `AppContext::open_with` par `Model::load_from` et un lecteur relatif à l'importeur (clé canonique, nom joint, `NotFound` ou `Unreadable`), dans une même tâche pour que le workspace compile ; les deux `app.json` des exemples (l'éditeur cite `editor.model.json`), `editor.model.json` importe `ortelia:metamodel`, `app.json` des tests et de `table-bench` ; `cargo xtask gen-schemas` ; tests des scénarios « Application de l'annuaire », « Liste de fichiers de modèle refusée », « Ancienne version » (`app-config`)
- [x] 4.2 Tests de `ortelia-service` dans un dossier temporaire des scénarios « Import dans un autre dossier », « Même fichier par deux chemins » (`model-imports`), « Métamodèle cité par son nom réservé », « Métamodèle comme modèle racine », « Nom réservé inconnu », « Métamodèle cité deux fois », « Modèle racine introuvable » (`app-config`), « Classes de l'éditeur avec le métamodèle intégré » (`metamodel`), « Classe d'un modèle importé indirectement » (`qualified-names`), et du rendu des nouvelles erreurs dans la boîte d'ouverture (`error_message_tests`)

## 5. Analyse (`ortelia-model`)

- [x] 5.1 `Reader` convertit les `Import` (import sans `model` écarté) ; `analyze` compile d'abord, une fois, les modèles intégrés importés (marqués intégrés), périmètres du document, `ModelError::UnknownBuiltin` posé par l'analyse sur l'objet `Import` (message de `model-unknown-builtin`, exemple), classes intégrées sautées dans `Analysis::classes` ; tests des scénarios de « Imports d'un modèle édité » et « Import sans modèle écarté » (`model-analysis`), et des scénarios existants de `model-analysis` au vert

## 6. Éditeur de modèles (`examples/model-editor`, `ortelia-presentation`, `ortelia-ui-egui`)

- [x] 6.1 Icône `import` (SVG dessiné pour Ortelia), présentation de `Import` (gabarit `Import : {model}`, icône), enfants de l'arbre de `Model` (`imports` puis `packages`), libellés `Import`, `Import.model`, `action.nouvel-import` (fr, en), action `nouvel-import` dans le sous-menu « Nouveau » avant `nouveau-package-du-modele` ; tests de `model_editor_tests` des scénarios « Métamodèle intégré cité », « Ouverture en français », « Ouverture en anglais », « Menu du modèle », « Modèle neuf enregistré » et « Import créé et enregistré » (`model-editor`), et « Modèle de l'éditeur analysé avec le métamodèle importé » (`model-analysis`) ; captures d'images de l'éditeur à jour si le menu ou l'arbre changent (regarder chaque nouvelle image)

## 7. Documentation

- [x] 7.1 `docs/architecture-couches.md` : section « Imports » et décisions D181–D188 ; `docs/feuille-de-route-annuaire-design.md` : changement `imports` décrit dans la réalisation de l'incrément 16 ; `CLAUDE.md` : formats 0.8 et 0.24, `model.file`, imports, et l'état de l'incrément 16

## 8. Vérifications

- [x] 8.1 `/lancer` sur `examples/annuaire` et `examples/model-editor` : les deux s'ouvrent sans erreur dans le journal
- [x] 8.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, schémas, test de fumée)

## Workflow follow-up

- Test manuel par le porteur du projet, puis `/openspec-archive-change`.
- Troisième changement de l'incrément 16 : les modèles importés chargés dans l'espace de travail de l'éditeur, en lecture seule.
