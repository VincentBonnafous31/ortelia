## MODIFIED Requirements

### Requirement: Imports d'un fichier de modèle
Un fichier de modèle SHALL pouvoir déclarer, par la clé facultative `imports`, une liste d'objets `{ "model": … }`. La valeur de `model` est un chemin relatif au dossier du fichier qui importe, ou le nom réservé d'un modèle intégré à Ortelia (`ortelia:metamodel`). Une clé inconnue dans un import MUST être refusée comme toute clé inconnue d'un fichier de modèle.

#### Scenario: Import du métamodèle
- **WHEN** le système lit `ortelia:design/editor.model.json`
- **THEN** le fichier a un seul import, de modèle `ortelia:metamodel`

#### Scenario: Fichier sans imports
- **WHEN** le système lit `examples/annuaire/annuaire.model.json`
- **THEN** le fichier n'a aucun import

#### Scenario: Clé inconnue dans un import
- **WHEN** un fichier de modèle déclare l'import `{ "modele": "rh.model.json" }`
- **THEN** la lecture échoue avec une erreur qui cite le fichier et la clé `modele`
