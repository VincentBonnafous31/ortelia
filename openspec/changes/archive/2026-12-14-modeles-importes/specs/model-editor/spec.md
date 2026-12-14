## MODIFIED Requirements

### Requirement: Application de l'éditeur de modèles
`examples/model-editor/app.json` SHALL décrire une application dont le modèle racine est `editor.model.json`, qui déclare les classes de l'éditeur et importe le métamodèle intégré (`ortelia:metamodel`), de racine `Workspace`, avec trois sources : `modele`, au format `json`, qui lit `../annuaire/annuaire.model.json` dans la branche `/model` ; `types-de-base`, au format `json`, en lecture seule, qui lit `base-types.json` dans la branche `/baseTypes/types` ; et `modeles-importes`, source `ModelImports` qui suit `modele` et remplit la branche `/imported/models`. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, dans chacune de ses langues, `fr` et `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et la fenêtre a pour titre `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre `examples/model-editor`, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et la fenêtre a pour titre `Model editor`

#### Scenario: Métamodèle intégré cité
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** `model.file` vaut `editor.model.json`, et ce fichier a pour seul import `ortelia:metamodel`

### Requirement: Classes choisies dans l'arbre des packages
Dans l'éditeur, la classe d'un `InstanceOf`, le type d'une référence et la super-classe d'une classe SHALL se choisir aussi dans une boîte de source `/`, du jeu `choix-classe`, qui montre le modèle édité puis les modèles importés, et où seules les classes visibles depuis l'objet du champ sont choisissables. La liste de ces champs reste.

#### Scenario: Super-classe choisie dans l'arbre
- **WHEN** l'éditeur montre la classe `Personne` de l'annuaire, que l'on ouvre la boîte du champ `Super-classe`, choisit la classe `Annuaire` dans le package `annuaire`, puis applique
- **THEN** la super-classe de `Personne` est `Annuaire`, et la liste du champ montre `Classe : Annuaire`

#### Scenario: Package non choisissable
- **WHEN** dans cette boîte, on sélectionne la ligne du package `annuaire`
- **THEN** « Choisir » est grisé

#### Scenario: Classe importée choisie dans l'arbre
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`, montre la référence `model` de `Workspace`, et que l'on ouvre la boîte du champ `Type`
- **THEN** la boîte montre le modèle édité puis `Modèle (ortelia:metamodel)`, et la classe `Model` du package `ortelia` y est choisissable

## ADDED Requirements

### Requirement: Modèles importés dans l'éditeur
`editor.model.json` SHALL déclarer la classe `ImportedModels`, de liste de contenance `models` de `Model`, et la référence de contenance obligatoire `imported` de `Workspace`, de type `ImportedModels`. L'arbre de l'éditeur SHALL montrer le nœud `Modèles importés` (`Imported models` en anglais), avec son icône, après les types de base, déplié à l'ouverture comme eux, et sous lui un modèle par fichier importé, déplié à l'ouverture comme le modèle édité, ses packages repliés. Ouvert sur `editor.model.json`, l'éditeur SHALL n'avoir aucune référence non résolue, aucune erreur de compilation, et proposer les classes du métamodèle dans les listes de types.

#### Scenario: Éditeur ouvert sur son propre modèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `editor.model.json`
- **THEN** il n'y a aucune référence non résolue, aucune erreur de compilation, et l'arbre montre, sous `Modèles importés`, la ligne `Modèle (ortelia:metamodel)`, dépliée, puis la ligne repliée `Package : ortelia`

#### Scenario: Nœud vide
- **WHEN** on ouvre `examples/model-editor`, dont le modèle édité n'a pas d'import
- **THEN** l'arbre montre le nœud `Modèles importés`, sans enfant, après `Types de base`
