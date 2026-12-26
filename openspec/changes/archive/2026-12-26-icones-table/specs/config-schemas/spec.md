## ADDED Requirements

### Requirement: Icône d'une colonne dans le schéma
Le schéma de `app.json` SHALL décrire les clés facultatives `icon` et `hideValue` d'une colonne de table. `icon` y est un objet dont `_type_` vaut `ObjectIcon`, sans autre clé, ou `ConditionalIcon`, avec les clés facultatives d'une section `icon`. `hideValue` y est un booléen. Le modèle `ortelia:app` SHALL avoir une classe de chacun de ces noms, sous-classe de `ColumnIcon`, le type de la référence `Column.icon`.

#### Scenario: Colonne dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'une colonne a pour seule clé obligatoire `path`, et son `icon` accepte `{ "_type_": "ObjectIcon" }` et `{ "_type_": "ConditionalIcon", "default": "personne" }`, et refuse `{ "default": "personne" }`
