# Tâches : valeurs par défaut

## 1. Modèle : valeurs par défaut compilées

- [x] 1.1 `OwnedValue` déplacée du module `document` au module `value` de `ortelia-model`, réexportée par `document` (D86) ; aucun changement chez ses utilisateurs, tests au vert.
- [x] 1.2 `validation::facet_problems` en `pub(crate)` (D88) ; passe `compile_defaults` après `compile_constraints` : lecture par `value::parse_storable`, contrôle des facettes, table `HashMap<AttrId, OwnedValue>` du `Model`, accesseurs `Model::default_value` et `Model::defaults_of` (D86). Tests « Valeurs de chaque type » et « Attribut sans valeur par défaut » (`default-values`).
- [x] 1.3 Erreur `ModelError::InvalidDefaultValue { class, attribute, value, type_name }`, située dans le fichier de la classe (D87) : `Display` anglais, bras dans `user_message()`, exemple dans `message::samples()`, message `model-invalid-default-value` dans `locales/fr/model.ftl` et `locales/en/model.ftl`. Tests « Nombre illisible », « Littéral inconnu », « Facette non respectée », un instant plus fin que la microseconde refusé, et « Erreur en anglais » (test de `ortelia-presentation` sur la boîte d'erreur d'ouverture).
- [x] 1.4 Commentaire de `metamodel/file.rs` (`defaultValue` lue mais pas encore utilisée) et doc de `AttributeDef::default_value` mis à jour, pour l'utilisateur (description du JSON Schema) ; `cargo xtask gen-schemas`, puis `--check` passe.

## 2. Création : valeurs posées dans la transaction

- [x] 2.1 `Edit::set_defaults(obj)` dans `ortelia-model` (D89) : un `Change::Set` par valeur par défaut, attribut qui a déjà une valeur laissé tel quel ; tests du document (journal, une seule transaction avec `create_child`, attribut hérité).
- [x] 2.2 L'action `Create` (`AppState::run_action`, `ortelia-presentation`) appelle `set_defaults` après `create_child`, sur le même `Edit` (D89). Tests sur un annuaire dont `contact_autorise` déclare `"defaultValue": "true"` : « Personne créée avec une valeur par défaut », « Valeurs par défaut dans la même transaction » (`actions`), « Attribut hérité » (classe `Employe` ajoutée au modèle de test), « Valeur par défaut enregistrée », « Attribut absent d'un fichier lu » (`Moreau`) ; les scénarios de création de l'annuaire inchangés.

## 3. Métamodèle et éditeur de modèles

- [x] 3.1 `examples/model-editor/metamodel.model.json` : `"defaultValue": "0.4"` sur `Model.formatVersion` (D90) ; test de `ortelia-model` « Valeur par défaut égale à la version lue » (`MODEL_FORMAT_VERSION`) ; `examples/reseau-meteo/reseau.model.json` se compile toujours.
- [x] 3.2 Éditeur de modèles : tests « Attribut créé dans l'éditeur », « Contrainte créée dans l'éditeur » et « Valeurs écrites dans le fichier du modèle » (`model-editor`) ; tests existants de l'éditeur repris s'ils supposaient un objet créé sans valeur ; captures de l'éditeur au vert, ou mises à jour après examen si l'écart est attendu.

## 4. Documents

- [x] 4.1 `docs/architecture-couches.md` : section « Valeurs par défaut » et décisions D86 à D89 (D91).
- [x] 4.2 `CLAUDE.md` (état : changement `valeurs-par-defaut` fait ; description du métamodèle) et `docs/feuille-de-route-editeur-modeles.md` (avancement de l'incrément 12).

## 5. Vérifications

- [x] 5.1 Essai manuel avec `/lancer` sur une copie de `examples` : dans l'éditeur de modèles, créer une classe, un attribut, une référence et une contrainte, vérifier les valeurs du formulaire, enregistrer et relire le fichier du modèle ; journal sans erreur.
- [x] 5.2 `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, clippy Linux et Windows, tests, règle des couches, schémas, test de fumée) au vert.

## Workflow follow-up

- Commit sur la branche `valeurs-par-defaut` et pull request, à la demande du porteur du projet.
- Archivage du changement (`/openspec-archive-change`), puis vérification des spécifications fusionnées.
