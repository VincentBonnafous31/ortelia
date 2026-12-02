# Tâches : libelles-et-descripteurs

Chaque tâche laisse le workspace compilable et les tests au vert. Les commandes se lancent dans WSL2, avec `CARGO_TARGET_DIR=~/target/ortelia`.

## 1. Valeur canonique et sections héritées une à une

- [x] 1.1 Rendre publique la lecture d'une valeur canonique (design.md, D5) : `parse_canonical` dans le module `value` de `ortelia-model`, appelée par `Builder::set_text`. Vérifier :
  - un test par type (texte, entier, décimal, booléen, date, date-heure avec décalage, littéral) et un test par texte illisible (`zéro`, date-heure sans décalage) ;
  - les tests existants du constructeur et du lecteur JSON passent.
- [x] 1.2 Chercher chaque section séparément (design.md, D1) : `nearest_section`, `label_of`, `table_of`, `form_of` et la nouvelle règle de `tree_children` dans `CheckedApp` (`ortelia-config`) ; suppression de `presentation_of` et de `nearest_presentation` ; la table, le formulaire, l'arbre et les libellés d'objets appellent la méthode de leur section. Documenter la règle dans `docs/architecture-couches.md` (nouvelle décision D47, première partie). Vérifier :
  - un test par scénario de l'exigence « Sections héritées une à une » de `class-presentations` ;
  - le scénario « Présentation de la sous-classe sans libellé » d'`object-labels`, retourné ;
  - les scénarios « Table héritée malgré une présentation sans table » et « Présentation sans table » de `table-view`, « Arbre hérité malgré une présentation sans arbre » et « Présentation sans arbre » de `tree-view`, « Formulaire hérité malgré une présentation sans formulaire » de `form-view` ;
  - le scénario « Arbre déclaré par la classe mère » d'`app-config` ;
  - tous les tests existants passent, captures comprises.

## 2. Gabarits de libellé (format 0.12)

- [x] 2.1 Passer au format 0.12 avec un libellé à deux clés (design.md, D2) : `LabelDef { path, text }`, exactement l'une des deux, `CheckedLabel` (`ortelia-config`) ; un gabarit est encore refusé par une erreur interne en attendant la tâche 2.2. `APP_FORMAT_VERSION` à `0.12`, avec tous les textes `app.json` des tests du workspace ; `examples/annuaire/app.json` au format 0.12 ; `CLAUDE.md` (ligne `examples/annuaire/`) mis à jour. Régénérer les schémas (`cargo xtask gen-schemas`) et adapter leurs tests (`xtask/src/schemas.rs`). Vérifier :
  - un test par scénario des exigences « Version du format » et « Libellé d'une présentation vérifié » du delta d'`app-config` ;
  - le scénario « Libellé et arbre d'une présentation » de `config-schemas`, et `cargo xtask gen-schemas --check` se termine avec le code 0 ;
  - tous les tests existants passent.
- [x] 2.2 Analyser et vérifier les gabarits (design.md, D3) : module `template` de `ortelia-config`, `CheckedTemplate` par langue, nouvelles variantes de `ConfigError` avec leur bras dans `user_message()`, leur exemple dans `message::samples()` et leur message dans `locales/fr/config.ftl` et `locales/en/config.ftl` ; clé d'un gabarit comptée comme citée (module `labels`). Vérifier :
  - un test par scénario de l'exigence « Gabarit de libellé vérifié » d'`app-config` ;
  - la partie gabarit du scénario « Clé d'un gabarit et clé du texte d'une valeur » de `labels` ;
  - les tests de couverture des catalogues (`texts`) passent avec les nouveaux messages.
- [x] 2.3 Nommer un objet par son gabarit (design.md, D4) : `LabelRule::Template` dans `object_label.rs` (`ortelia-presentation`), morceaux de la langue courante, `#clé#` sans texte, repli sur le libellé de la classe, littéraux des attributs cités cherchés pour les libellés manquants. Compléter D47 dans `docs/architecture-couches.md` (gabarit vérifié à l'ouverture, rendu en mode run). Vérifier :
  - un test par scénario de l'exigence « Libellé par gabarit » d'`object-labels`, sauf « Gabarit traduit » (tâche 4.1) ;
  - les scénarios « Gabarit sans aucune valeur », « Gabarit sans attribut » et « Attribut d'un gabarit modifié » d'`object-labels` ;
  - les scénarios « Clé libre d'un gabarit », « Gabarit manquant » et « Littéral d'un attribut de gabarit » de `labels`.

## 3. Descripteurs de propriété

- [x] 3.1 Lire et vérifier les descripteurs (design.md, D6) : `FeatureDef`, `ValueTextDef`, `CheckedFeature`, `CheckedPresentation::features`, `CheckedApp::feature_of` (`ortelia-config`), valeurs lues par `parse_canonical`, nouvelles variantes de `ConfigError` (messages, exemples et catalogues comme en 2.2), clés des textes des valeurs comptées comme citées. Régénérer les schémas et adapter leurs tests. Ajouter les descripteurs à D47 dans `docs/architecture-couches.md`. Vérifier :
  - un test par scénario des exigences « Descripteurs de propriété vérifiés », « Valeurs décrites vérifiées » et « Textes des valeurs décrites distincts », et du scénario « Présentation avec descripteurs seuls », du delta d'`app-config` ;
  - un test par scénario de l'exigence « Descripteurs de propriété » de `class-presentations`, sur `feature_of` ;
  - le scénario « Descripteurs d'une présentation » de `config-schemas`, et `cargo xtask gen-schemas --check` se termine avec le code 0 ;
  - le scénario « Clé d'un gabarit et clé du texte d'une valeur » de `labels`, en entier.
- [x] 3.2 Montrer et lire les valeurs décrites par leur texte (design.md, D7) : `ValueFormat::texts` (`ortelia-presentation`), cherchés par `cell`, `text` et `read`, remplis pour les colonnes, les champs et les attributs des libellés, recalculés au changement de langue ; `ValueFormat` sans `Eq`. Vérifier :
  - un test par scénario des exigences « Valeur montrée par un texte » et « Texte d'une valeur saisi » de `class-presentations`, sur une copie de l'annuaire ;
  - le scénario « Valeur décrite » d'`object-labels` ;
  - les scénarios « Clé libre du texte d'une valeur », « Texte d'une valeur manquant » et « Texte d'une valeur d'un libellé » de `labels`.
- [x] 3.3 Rendre un champ non modifiable (design.md, D8) : `FieldCell::editable`, `FormRef::field_editable`, intentions ignorées par `FormState::apply` (`ortelia-presentation`) ; `add_enabled_ui(field_editable)` dans le module `form` de `ortelia-ui-egui`. Vérifier :
  - les scénarios « Nom non modifiable », « Intention ignorée » et « Formulaire déduit » de `form-editing`, par des tests de `ortelia-presentation` ;
  - le scénario « Champ désactivé dans l'interface », par un test egui_kittest ;
  - le scénario « Entrée redéclarée prise en entier » de `class-presentations`, côté modifiabilité ;
  - les captures existantes restent identiques.

## 4. Éditeur de modèles

- [x] 4.1 Écrire `examples/model-editor/app.json` (design.md, D10) : modèle, source `../annuaire/annuaire.model.json`, canal, split, gabarits, descripteurs de `Model` et de `Feature`, actions, libellés `fr` et `en`. Ajouter sa ligne dans le tableau des documents de `CLAUDE.md`, et, sous « Lancer Ortelia », que l'enregistrer depuis `examples/model-editor` réécrit `examples/annuaire/annuaire.model.json` : ouvrir une copie de `examples`. Vérifier, par des tests de `ortelia-presentation` (`AppState::open`) :
  - un test par scénario des exigences « Application de l'éditeur de modèles », « Disposition de l'éditeur », « Arbre du modèle édité », « Formulaire de l'objet sélectionné », « Version du format non modifiable » et « Créer et supprimer dans l'arbre » de `model-editor` ;
  - le scénario « Source hors du dossier de l'application » d'`app-config` et le scénario « Gabarit traduit » d'`object-labels`.
- [x] 4.2 Enregistrer depuis l'éditeur, sur une copie de `examples` dans un dossier temporaire. Vérifier : un test par scénario des exigences « Borne supérieure illimitée » et « Modèle enregistré utilisable » de `model-editor`, le fichier relu étant compilé par `ortelia-model`.
- [x] 4.3 Ajouter la capture `model_editor` (`src/snapshot_tests.rs` de `ortelia-ui-egui`), créée par `UPDATE_SNAPSHOTS=1 cargo test -p ortelia-ui-egui` dans WSL2 ; regarder l'image avant de la versionner. Vérifier : le scénario « Éditeur conforme » de `ui-snapshots` passe, et les autres captures sont inchangées.

## 5. Intégration

- [x] 5.1 Essai manuel, par l'utilisateur (`/lancer`, ou version Windows compilée en local), sur une copie de `examples` (`cp -r examples ~/examples-copie && tools/launch.sh -- ~/examples-copie/model-editor`) :
  - lire les libellés de l'arbre en français, puis en anglais (« Affichage > Langue ») ;
  - sélectionner la racine, une classe, un attribut et une référence, et regarder leur formulaire (version du format grisée, `*` pour une borne illimitée) ;
  - créer puis supprimer une classe et un attribut par le menu contextuel ;
  - saisir `*` dans une borne supérieure, appliquer, enregistrer, puis rouvrir l'annuaire de la copie.
- [x] 5.2 Lancer `/code-review` sur le diff, puis `/simplify`, puis `/verifier` (`tools/check.sh` : format, Clippy pour Linux et Windows, tests, règle des couches, schémas, test de fumée), et corriger ce qu'ils trouvent. Vérifier : `tools/check.sh` se termine sans erreur.

## Workflow follow-up

- Commit et pull request sur demande de l'utilisateur, puis archivage du changement (`/openspec-archive-change`) sur la même branche, avant la fusion de la pull request.
- Changement suivant de l'incrément 9 : `icones` (essai des icônes, section `icon`, conditions, bandeau du formulaire).
