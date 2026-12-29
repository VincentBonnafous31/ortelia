## ADDED Requirements

### Requirement: Options d'une table dans le schéma
Le schéma de `app.json` SHALL décrire la section `table` d'une présentation avec les clés facultatives `filter`, `counter`, `objectIcon` et `header`, des booléens, `columns` et `sort`, des listes, et refuser une autre clé. La classe `TableSection` du modèle `ortelia:app` SHALL avoir les mêmes propriétés, avec leur valeur par défaut.

#### Scenario: Section table
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "filter": true, "header": false }`, sans `columns`, et refuse `{ "filtre": true }`

## MODIFIED Requirements

### Requirement: Contenu en table dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTable`, avec les clés facultatives `rowPer`, un texte, et `toolbar` (voir « Synchronisation dans le schéma »), et celui dont `_type_` vaut `ContentColumns`, avec les clés obligatoires `by` et `value`, des textes. Le modèle `ortelia:app` SHALL avoir une classe de chacun de ces noms, sous-classe de `FieldWidget` : `ContentTable` par `ContentViewer`, une classe abstraite.

#### Scenario: Widget `ContentTable`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTable" }`, et refuse une autre clé, `columns` et `filter` compris

#### Scenario: Widget `ContentColumns`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentColumns", "by": "lang", "value": "text" }`, et refuse le même objet sans `by`
