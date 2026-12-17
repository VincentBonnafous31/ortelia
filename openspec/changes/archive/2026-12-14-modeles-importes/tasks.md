# Tasks

## 1. Parcours des imports séparé de la compilation (`ortelia-model`)

- [x] 1.1 `metamodel::load` : `ImportGraph::walk(départ, imports, lecteur)` (fichiers lus une fois par clé, `ImportOutcome` par import : fichier, erreur de chargement ou import sans modèle ; cycle fermé par la clé du départ), et `Model::load_from` réécrit par lui sans changer ses erreurs ; tests de `ImportGraph` (proche en proche, fichier importé deux fois, départ importé par un de ses imports, introuvable, version, nom réservé inconnu, import sans modèle) et tests existants de `load` au vert (D189)
- [x] 1.2 `Edit::append(parent, reference, fragment)` : ajoute un fragment d'un objet à la fin d'une liste, dans la transaction en cours ; tests dans `document/tests.rs` (objets ajoutés, journal, références résolues à la fin de la transaction)

## 2. Configuration (`ortelia-config`)

- [x] 2.1 `SourceDef::ModelImports` (`id`, `of`, `target`, `label`, clés en trop refusées), `app.json` au format 0.25 partout (exemples, tests, `table-bench`, générateur `gen-data`), `CheckedApp.model_imports` à côté de `sources` ; « un fichier, une branche » sur la réunion des deux listes ; tests des scénarios de « Version du format » et « Genre d'une source » (`app-config`)
- [x] 2.2 Vérification de `of` (source `File` qui lit un `Model` du métamodèle intégré) et de la cible (liste de `Model`) ; action de source qui cite une source `ModelImports` refusée ; erreurs `ConfigError` avec leurs messages fr et en et leurs exemples ; tests des scénarios de « Source des modèles importés vérifiée » et « Source d'une action vérifiée » ; `cargo xtask gen-schemas` (D190)

## 3. Chargement et recalcul (`ortelia-service`)

- [x] 3.1 `AppContext.model_imports` (`ModelImportsState` : entrées, correspondance `ImportLinks`, signature) ; `refresh_model_imports` : signature des imports de la source suivie et de son emplacement, parcours par `ImportGraph`, fichiers qui entrent lus par `read_json` (un objet `Model`) et ajoutés par `Edit::append`, fichiers qui sortent supprimés, dans une transaction ; appelé à l'ouverture ; journal sans valeur des données (D191)
- [x] 3.2 Correspondance `ImportLinks` (imports du modèle suivi et de chaque modèle chargé, reliés par leur ordre ; modèles lus depuis un nom réservé) ; objets des branches `ModelImports` en lecture seule pour les champs et les actions ; tests dans `app/tests/` des scénarios de `imported-models` (métamodèle importé, proche en proche, fichier importé deux fois, modèle suivi importé par un de ses imports, modèle sans import, introuvable, cycle, import ajouté puis retiré, autre transaction sans lecture, modèle neuf, Enregistrer sans écrire un modèle importé, journal)

## 4. Analyse (`ortelia-model`)

- [x] 4.1 `analysis::ImportLinks` et `analyze_with(store, liens)` : périmètre de chaque modèle du document (lui-même, modèles désignés par ses imports, modèles intégrés importés hors du document), modèle lu depuis un nom réservé compilé avec `builtin: true` et non ajouté par `BuiltinImports`, `ProblemKind::Import(ModelLoadErrorKind)` sur `Import.model` (message, exemple, « la validation l'emporte ») ; `analyze` sans liens inchangé ; tests des scénarios de « Imports d'un modèle édité », « Import en erreur » et « Modèle intégré chargé comme donnée » (`model-analysis`) (D192, D193)
- [x] 4.2 `Analysis::visible(store, depuis, cible)` : modèle de chaque objet par ses contenants, ensemble des modèles visibles de chaque modèle du document, tout visible sans liens ; tests unitaires (D194)

## 5. Présentation (`ortelia-presentation`)

- [x] 5.1 `AppState` : `refresh_model_imports` après chaque intention qui fait avancer la révision et après Nouveau, Ouvrir, Recharger et Enregistrer sous ; liens de la première source `ModelImports` passés à `ValidationState` ; tests du recalcul déclenché par l'éditeur (import ajouté, retiré)
- [x] 5.2 Cibles visibles : `FormRef::link_candidates` et lignes choisissables de la boîte (`chooser`) filtrées par `Analysis::visible` ; tests des scénarios de « Cibles proposées » (`form-editing`) et « Lignes choisissables » (`object-chooser`)
- [x] 5.3 Nom du fichier d'une entrée après le libellé dans l'arbre et dans la boîte de choix (`AppContext::imported_entry_name`, `NodeView`) ; test du scénario de « Fichier d'une entrée d'une source à plusieurs fichiers » (`tree-view`) (D195)

## 6. Éditeur de modèles (`examples/model-editor`, `ortelia-ui-egui`)

- [x] 6.1 `editor.model.json` : `ImportedModels` et `Workspace.imported` ; `app.json` : source `modeles-importes`, libellés `source.modeles-importes`, `ImportedModels` (fr, en), présentation de `ImportedModels` (libellé, icône), enfant `imported` de `Workspace` dans l'arbre, jeu `choix-classe` et sélecteur `classe` depuis `/` ; tests de `model_editor_tests` des scénarios de « Application de l'éditeur de modèles », « Classes choisies dans l'arbre des packages » et « Modèles importés dans l'éditeur » (`model-editor`) ; captures existantes de l'éditeur mises à jour si l'arbre change (regarder chaque nouvelle image) (D196)
- [x] 6.2 Capture `model_editor_imports` (scénario de « Capture des modèles importés », `ui-snapshots`), image regardée avant de la versionner

## 7. Documentation

- [x] 7.1 `docs/architecture-couches.md` : section « Modèles importés » et décisions D189–D196 ; `docs/feuille-de-route-annuaire-design.md` : changement `modeles-importes` dans la réalisation de l'incrément 16, incrément 16 terminé ; `docs/feuille-de-route.md` : piste des sources dynamiques (premier cas fait) ; `CLAUDE.md` : format 0.25, source `ModelImports`, l'éditeur et l'état de l'incrément 16

## 8. Vérifications

- [x] 8.1 `/lancer` sur `examples/annuaire` et `examples/model-editor`, puis l'éditeur sur une copie de `examples` dont la source `modele` lit `editor.model.json` : sans erreur dans le journal
- [x] 8.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy Linux et Windows, tests, règle des couches, schémas, test de fumée)
