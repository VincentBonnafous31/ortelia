## ADDED Requirements

### Requirement: Colonne d'un conteneur dans le schéma
Le schéma de `app.json` SHALL décrire `of`, une chaîne facultative, dans une colonne et dans un critère de tri, dont `path` devient facultatif. Les classes `Column` et `SortCriterion` du modèle `ortelia:app` SHALL avoir `of`, une référence non contenante vers une classe.

#### Scenario: Colonne et tri
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "columns": [ { "of": "Station" }, { "of": "Station", "path": "nom" } ], "sort": [ { "of": "Station" } ] }`, et refuse `{ "columns": [ { "of": 1 } ] }`
