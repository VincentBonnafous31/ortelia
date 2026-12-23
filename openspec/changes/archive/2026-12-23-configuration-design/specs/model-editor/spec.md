## MODIFIED Requirements

### Requirement: Application de l'éditeur de modèles
L'éditeur de modèles SHALL être l'application de design incluse dans Ortelia (`ortelia:design/app.json`, voir `design-mode`), de racine `Workspace`. Dans les spécifications, l'ouvrir veut dire l'ouvrir sur `examples/annuaire/annuaire.model.json`, sans configuration, sauf quand un autre modèle est nommé. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, en `fr` et en `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre l'éditeur de modèles, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et son titre est `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre l'éditeur de modèles, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et son titre est `Model editor`

#### Scenario: Métamodèle intégré cité
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** `model.file` vaut `editor.model.json`, ce fichier a pour imports `ortelia:metamodel` et `ortelia:app`, et les sources `modele` et `application` n'ont pas de fichier

### Requirement: Barre de menus de l'éditeur
L'éditeur de modèles SHALL déclarer sa barre de menus : « Fichier » (Recharger le modèle, Recharger la configuration, un séparateur, Enregistrer, Ctrl+S, un séparateur, Quitter), puis « Affichage » (« Mode design », Ctrl+Maj+D, et le sous-menu « Langue »). Ses textes SHALL être des libellés de son `app.json`, sauf ceux de `SaveAll`, `Quit` et `ToggleDesign`, textes d'Ortelia. Il ne propose ni Nouveau modèle, ni Ouvrir un modèle…, ni Enregistrer sous….

#### Scenario: Barre en anglais
- **WHEN** l'éditeur de modèles est ouvert, puis passe à `en`
- **THEN** la présentation fournit les menus `File` puis `View` ; `File` a les entrées `Reload the model`, `Reload the configuration`, un séparateur, `Save`, un séparateur, puis `Quit` ; `View` a l'entrée `Design mode` puis le sous-menu `Language`

#### Scenario: Entrées actives à l'ouverture
- **WHEN** l'éditeur de modèles est ouvert en français, sans modification
- **THEN** dans le menu `Fichier`, `Enregistrer` et `Recharger la configuration` sont grisées, et `Recharger le modèle` et `Quitter` sont actives

### Requirement: Modèles importés dans l'éditeur
`editor.model.json` SHALL déclarer la classe `ImportedModels`, de liste de contenance `models` de `Model`, et la référence de contenance obligatoire `imported` de `Workspace`, de type `ImportedModels`. L'arbre de l'éditeur SHALL montrer le nœud `Modèles importés` (`Imported models` en anglais), avec son icône, après les types de base, déplié à l'ouverture comme eux, et sous lui un modèle par fichier importé, déplié à l'ouverture comme le modèle édité, ses packages repliés. Ouvert sur `editor.model.json`, l'éditeur SHALL n'avoir aucune référence non résolue, aucune erreur de compilation, et proposer les classes du métamodèle dans les listes de types.

#### Scenario: Éditeur ouvert sur son propre modèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** il n'y a aucune référence non résolue, aucune erreur de compilation, et l'arbre montre, sous `Modèles importés`, la ligne `Modèle (ortelia:metamodel)`, dépliée, la ligne repliée `Package : ortelia`, puis `Modèle (ortelia:app)` et son package

#### Scenario: Nœud vide
- **WHEN** on ouvre l'éditeur de modèles, dont le modèle édité n'a pas d'import
- **THEN** l'arbre montre le nœud `Modèles importés`, sans enfant, après `Types de base`

## ADDED Requirements

### Requirement: Modèle et sources de l'éditeur
Le modèle racine de l'éditeur SHALL être `ortelia:design/editor.model.json`, qui importe `ortelia:metamodel` et `ortelia:app`. L'éditeur a quatre sources : `modele` (`/model`) et `application` (`/application`), sans fichier, dont l'emplacement est donné à l'ouverture ; `types-de-base`, en lecture seule, qui lit `base-types.json` dans `/baseTypes/types` ; `modeles-importes`, source `ModelImports` qui suit `modele` et remplit `/imported/models`.

#### Scenario: Modèle seul
- **WHEN** on ouvre l'éditeur de modèles, sans configuration
- **THEN** `Workspace.application` est vide, la source `application` n'a pas d'emplacement, et les trois autres sources sont lues
