## MODIFIED Requirements

### Requirement: Options d'une table dans le schéma
Le schéma de `app.json` SHALL décrire la section `table` d'une présentation avec les clés facultatives `filter`, `columnFilter`, `counter`, `objectIcon`, `header`, `sortable`, `resizable`, `movable`, `columnChoice`, `keepSettings` et `striped`, des booléens, `rowHeight`, qui vaut `compact`, `normal`, `medium` ou `large`, `preparedFilters`, `columns` et `sort`, des listes, et refuser une autre clé. Une colonne SHALL y accepter `hidden`, un booléen. Un filtre préparé SHALL y demander `name`, `label` et `when`, et accepter `active`. Les classes `TableSection`, `PreparedFilter` et `Column` du modèle `ortelia:app` SHALL avoir les mêmes propriétés, avec leur valeur par défaut.

#### Scenario: Section table
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "filter": true, "header": false }`, sans `columns`, et refuse `{ "filtre": true }`

#### Scenario: Gestes et colonne masquée
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "sortable": false, "columnFilter": true, "columnChoice": true, "columns": [ { "path": "nom", "hidden": true } ] }`, et refuse `{ "sortable": "non" }`

#### Scenario: Filtre préparé
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "preparedFilters": [ { "name": "a", "label": "b", "active": true, "when": { "_type_": "IsSet", "path": "nom" } } ] }`, et refuse le même filtre sans `when`

#### Scenario: Aspect des lignes
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "rowHeight": "large", "striped": false }`, et refuse `{ "rowHeight": 36 }`
