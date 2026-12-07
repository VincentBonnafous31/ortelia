# Spec Delta

## MODIFIED Requirements

### Requirement: Application de l'éditeur de modèles
`examples/model-editor/app.json` SHALL décrire une application dont le modèle est le métamodèle avec les classes de l'éditeur (`metamodel.model.json` et `editor.model.json`), de racine `Workspace`, avec deux sources au format `json` : `modele`, qui lit `../annuaire/annuaire.model.json` dans la branche `/model`, et `types-de-base`, en lecture seule, qui lit `base-types.json` dans la branche `/baseTypes/types`. Ouverte sans état de session, elle SHALL s'ouvrir sans erreur, sans avertissement ni problème de validation, dans chacune de ses langues, `fr` et `en`.

#### Scenario: Ouverture en français
- **WHEN** on ouvre `examples/model-editor`, sans état de session
- **THEN** l'application s'ouvre sans erreur, sans avertissement ni problème de validation, la langue courante est `fr`, et la fenêtre a pour titre `Éditeur de modèles`

#### Scenario: Ouverture en anglais
- **WHEN** on ouvre `examples/model-editor`, puis que la langue courante passe à `en`
- **THEN** il n'y a toujours aucun avertissement, et la fenêtre a pour titre `Model editor`

## ADDED Requirements

### Requirement: Validation dans l'éditeur
Dans l'éditeur de modèles, un nom qui ne respecte pas le motif `Identifier` et une référence obligatoire vidée par une suppression SHALL être signalés sur l'objet fautif : dans le bandeau, sur le champ, et dans l'arbre jusqu'à la racine.

#### Scenario: Nom invalide
- **WHEN** dans l'éditeur, on renomme l'attribut `prenom` de `Personne` en `pré nom` et applique
- **THEN** l'attribut a un problème de motif sur `name`, son champ `name` le donne, son bandeau donne 1 problème, et les lignes de l'attribut, de la classe `Personne`, du package, du modèle et de l'espace de travail ont la marque d'erreur

#### Scenario: Référence obligatoire vidée par une suppression
- **WHEN** dans l'éditeur, on supprime la classe `Personne` en vidant les références, puis on sélectionne la référence `personnes` d'`Annuaire`
- **THEN** le champ `type` de la référence donne un problème de valeur obligatoire, et la barre d'état indique au moins une erreur de validation

#### Scenario: Classe créée sans nom
- **WHEN** dans l'éditeur, on crée une classe dans le package `annuaire`
- **THEN** la classe créée a un problème de valeur obligatoire sur `name`
