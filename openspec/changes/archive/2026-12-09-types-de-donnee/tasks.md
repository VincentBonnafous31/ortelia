# Tâches : types de donnée dérivés d'un type de base seulement

## 1. Format 0.5 des fichiers de modèle

- [x] 1.1 `MODEL_FORMAT_VERSION` à `"0.5"` (`ortelia-model`, `metamodel/mod.rs`) ; `formatVersion` à `0.5` dans `annuaire.model.json`, `reseau.model.json`, `metamodel.model.json` (clé du fichier et `defaultValue` de `Model.formatVersion`) et `editor.model.json` (D109) ; dans le même pas (sinon les tests échouent sur la version), la tâche 1.2.
- [x] 1.2 Fichiers de modèle écrits par les tests : `"formatVersion": "0.4"` à `0.5`, un par un, sans toucher aux versions de `app.json` citées par d'autres tests ; test « Version inconnue » (`0.4` lu, `0.5` attendu) ; tests « Modèle vide de l'éditeur », « Nouveau modèle », « Modèle neuf enregistré » et « Valeur par défaut égale à la version lue » à `0.5`. `cargo test` au vert.

## 2. Type de base d'un type de donnée

- [x] 2.1 `ModelError::DataTypeBase { name, base_type }` à la place de `DataTypeCycle` : bras de `user_message()`, exemple de `message::samples()`, message `model-data-type-base` dans `locales/fr/model.ftl` et `locales/en/model.ftl` (paramètres `name` et `base_type`), `model-data-type-cycle` retiré ; `Display` anglais sans valeur des données.
- [x] 2.2 Compilation (`compile.rs`, D106) : passe sur tous les types de donnée déclarés, erreur située dans le fichier du type ; types de base et facettes des types de donnée précalculés par index ; `resolve_type` sans boucle ; cache, `merge_facets` et `strictest` retirés. `Facets` réduite à un motif facultatif (D107).
- [x] 2.3 Tests de `compile.rs` : « Type dérivé d'un type de données », « Type dérivé d'un énuméré », « Type de base inconnu d'un type inutilisé », « Facettes d'un type de donnée », « Facettes d'un type dérivé d'un type dérivé » (refus) ; tests qui chaînaient des types (`Code` → `Identifier`, `NoteHaute`, cycle `X` ↔ `Y`) repris ou retirés. Doc (`///`) de `DataTypeDef::base_type` ; `cargo xtask gen-schemas` et `schemas/model.schema.json` versionné.

## 3. `BaseType` dans le métamodèle

- [x] 3.1 `metamodel.model.json` : classe concrète `BaseType` (package `ortelia`, super-classe `Type`) ; `DataType.baseType` de type `BaseType`. `editor.model.json` : `BaseType` retirée. Commentaire d'en-tête de `tests/metamodel_schema.rs` corrigé ; le garde reste au vert (D108).
- [x] 3.2 Tests de `ortelia-model` : « Compilation du métamodèle » (`BaseType` concrète, hérite de `Type`), « Références par nom » (`DataType.baseType` vers `BaseType`), « Classes de l'éditeur » (`BaseTypes.types` vers la classe du métamodèle, pas de `BaseType` dans `editor.model.json`) ; aller-retour des trois exemples au vert.
- [x] 3.3 Tests de l'éditeur (`ortelia-presentation`, `model_editor_tests.rs`) : « Type de base d'un type de donnée » (six types de base seulement), « Type de base d'un type de donnée écrit à la main » (copie de `examples`, référence `baseType` non résolue signalée) ; « Types de base dans l'arbre » et « Type d'un attribut » au vert ; captures de l'éditeur au vert, ou mises à jour après examen si l'écart est attendu.

## 4. Documents

- [x] 4.1 `docs/architecture-couches.md` : section « Types de donnée » et décisions D106 à D109.
- [x] 4.2 `CLAUDE.md` (état : changement `types-de-donnee` ; fichiers de modèle au format 0.5 dans la table des documents et les descriptions des exemples ; `BaseType` dans le métamodèle) et `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 13).

## 5. Vérifications

- [x] 5.1 Essai manuel avec `/lancer` sur une copie de `examples` : dans l'éditeur de modèles, ouvrir la liste `Type de base` de `TexteLong` (six types de base), changer le type de base, enregistrer, relire le fichier ; l'annuaire de la copie s'ouvre toujours ; journal sans erreur.
- [x] 5.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) au vert.

## Workflow follow-up

- Commit sur la branche `cardinalites`, à la demande du porteur du projet.
- Archivage du changement (`/openspec-archive-change`), puis vérification des spécifications fusionnées.
