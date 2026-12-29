## MODIFIED Requirements

### Requirement: Contenu en table dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTable`, avec les clés facultatives `filter` et `objectIcon`, des booléens, `rowPer`, un texte, et `toolbar` (voir « Synchronisation dans le schéma »), et celui dont `_type_` vaut `ContentColumns`, avec les clés obligatoires `by` et `value`, des textes. Le modèle `ortelia:app` SHALL avoir une classe de chacun de ces noms, sous-classe de `FieldWidget` : `ContentTable` par `ContentViewer`, une classe abstraite.

#### Scenario: Widget `ContentTable`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTable" }` et `{ "_type_": "ContentTable", "filter": true, "objectIcon": true }`, et refuse une autre clé, `columns` comprise

#### Scenario: Widget `ContentColumns`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentColumns", "by": "lang", "value": "text" }`, et refuse le même objet sans `by`

### Requirement: Contenu en arbre dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTree`, avec sa clé facultative `prefill`, un texte, et sa clé facultative `fill` et les quatre clés obligatoires de celle-ci. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `ContentViewer`, où `fill` est contenu, et où ses `label`, `class` et `chooser` sont des références non contenantes.

#### Scenario: Widget `ContentTree`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTree" }` et `{ "_type_": "ContentTree", "prefill": "ortelia:menu-bar" }`, et refuse un `fill` sans `chooser`

## ADDED Requirements

### Requirement: Contenu et fiche dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentWithForm`, avec la clé obligatoire `viewer`, un widget `ContentTable` ou `ContentTree`, et la clé facultative `side`, `below` ou `right`. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `FieldWidget`, dont `viewer` contient un `ContentViewer`.

#### Scenario: Widget `ContentWithForm`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree" }, "side": "right" }`, et refuse le même objet sans `viewer`, ou avec un `viewer` de `_type_` `TextField`
