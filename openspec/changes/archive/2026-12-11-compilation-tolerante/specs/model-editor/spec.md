# Spec Delta

## MODIFIED Requirements

### Requirement: Application de l'éditeur de modèles
`examples/model-editor/app.json` SHALL décrire une application dont le modèle est le métamodèle avec les classes de l'éditeur (le métamodèle intégré, cité par `ortelia:metamodel`, et `editor.model.json`), de racine `Workspace`, avec deux sources au format `json` : `modele`, qui lit `../annuaire/annuaire.model.json` dans la branche `/model`, et `types-de-base`, en lecture seule, qui lit `base-types.json` dans la branche `/baseTypes/types`. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, dans chacune de ses langues, `fr` et `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et la fenêtre a pour titre `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre `examples/model-editor`, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et la fenêtre a pour titre `Model editor`

#### Scenario: Métamodèle intégré cité
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** `model.files` vaut `["ortelia:metamodel", "editor.model.json"]`

## ADDED Requirements

### Requirement: Modèles des exemples sans erreur de compilation
Ouvert sur chacun des fichiers de modèle des exemples (`annuaire.model.json`, `reseau.model.json`, `metamodel.model.json`), l'éditeur SHALL n'en signaler aucune erreur de compilation : le modèle édité est compilé et ne donne aucun problème de compilation.

#### Scenario: Annuaire
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** le modèle édité est compilé, et la barre d'état n'indique aucune erreur

#### Scenario: Réseau météo et métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `../reseau-meteo/reseau.model.json`, puis sur une autre dont elle lit `metamodel.model.json`
- **THEN** dans chacune, l'analyse ne rend aucune erreur de compilation

### Requirement: Erreurs de compilation dans l'éditeur
Dans l'éditeur de modèles, une erreur de compilation du modèle édité SHALL être signalée sur l'objet et le champ fautifs après Appliquer (voir `model-analysis`), sauf si la validation y signale déjà une erreur sur la même propriété.

#### Scenario: Attribut qui redéclare un attribut hérité
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `../reseau-meteo/reseau.model.json`, et que l'on ajoute à la classe `Thermometre` un attribut `modele` de type `String`, puis applique
- **THEN** l'attribut ajouté a une erreur de compilation sur `name`, que son champ `Nom` donne, et la ligne de `Thermometre` a la marque d'erreur

#### Scenario: Motif invalide
- **WHEN** dans l'éditeur, on donne au type de donnée `TexteLong` le motif `[a-z` et applique
- **THEN** `TexteLong` a une erreur de compilation sur `pattern`, que son champ `Motif` donne

#### Scenario: Classe cible sans identifiant
- **WHEN** dans l'éditeur, on ajoute à la classe `Annuaire` une référence non contenante `responsable` de type `Personne`, qui n'a pas d'attribut identifiant, et applique
- **THEN** la référence `responsable` a une erreur de compilation sur `type`
