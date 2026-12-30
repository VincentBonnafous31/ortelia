## ADDED Requirements

### Requirement: Schéma d'un champ de couleur
Le schéma de `app.json` SHALL décrire `ColorField` parmi les widgets d'un champ, sans autre clé que `_type_`.

#### Scenario: Widget décrit
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ y accepte `{ "_type_": "ColorField" }`, et refuse `{ "_type_": "ColorField", "format": "x" }`
