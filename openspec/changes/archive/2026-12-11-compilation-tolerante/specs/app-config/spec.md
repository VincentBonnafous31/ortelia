# Spec Delta

## ADDED Requirements

### Requirement: Modèle intégré cité par son nom réservé
Une entrée de `model.files` qui commence par `ortelia:` SHALL désigner un modèle intégré à Ortelia, et non un fichier : `ortelia:metamodel` désigne le métamodèle intégré (voir `metamodel`, « Métamodèle intégré à Ortelia »). Un nom réservé inconnu MUST faire échouer l'ouverture avec une erreur qui le cite. Le format de `app.json` ne change pas.

#### Scenario: Métamodèle cité par son nom réservé
- **WHEN** une application déclare `"files": ["ortelia:metamodel", "editor.model.json"]`, et son dossier ne contient pas de fichier `ortelia:metamodel`
- **THEN** l'application s'ouvre, et son modèle contient les classes du métamodèle et celles de `editor.model.json`

#### Scenario: Nom réservé inconnu
- **WHEN** une application déclare `"files": ["ortelia:inconnu"]`
- **THEN** l'ouverture échoue avec une erreur qui cite `ortelia:inconnu`

#### Scenario: Métamodèle cité deux fois
- **WHEN** une application déclare `"files": ["ortelia:metamodel", "ortelia:metamodel"]`
- **THEN** l'ouverture échoue avec une erreur qui cite `ortelia:metamodel`
