## ADDED Requirements

### Requirement: Coordonnées dans les schémas
Le schéma d'un modèle SHALL énumérer les valeurs de `coordinate`, et celui de `app.json` les valeurs de `units.coordinates`. Le métamodèle et `ortelia:app` SHALL avoir les mêmes propriétés.

#### Scenario: Coordonnée inconnue
- **WHEN** on valide avec le schéma un modèle dont un type déclare `"coordinate": "altitude"`
- **THEN** la validation échoue

#### Scenario: Écriture inconnue
- **WHEN** on valide avec le schéma un `app.json` qui déclare `"units": { "coordinates": "utm" }`
- **THEN** la validation échoue
