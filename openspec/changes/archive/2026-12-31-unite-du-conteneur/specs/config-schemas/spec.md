## ADDED Requirements

### Requirement: Unité du conteneur dans les schémas
Le schéma d'un modèle SHALL décrire `unitFrom`, dont `of` et `path` sont obligatoires. Le schéma de `app.json` SHALL décrire `UnitField` parmi les widgets d'un champ, sans autre clé que `_type_`. Le métamodèle et `ortelia:app` SHALL avoir les mêmes propriétés.

#### Scenario: Attribut dans le schéma
- **WHEN** on valide un attribut qui déclare `"unitFrom": { "of": "Capteur" }`
- **THEN** le schéma le refuse

#### Scenario: Widget dans le schéma
- **WHEN** on génère le schéma de `app.json`
- **THEN** le widget d'un champ y accepte `{ "_type_": "UnitField" }`
