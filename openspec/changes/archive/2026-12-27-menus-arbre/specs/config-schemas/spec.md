## MODIFIED Requirements

### Requirement: Contenu en arbre dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTree`, avec sa clé facultative `prefill`, un texte, et sa clé facultative `fill` et les quatre clés obligatoires de celle-ci. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `FieldWidget`, où `fill` est contenu, et où ses `label`, `class` et `chooser` sont des références non contenantes.

#### Scenario: Widget `ContentTree`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTree" }` et `{ "_type_": "ContentTree", "prefill": "ortelia:menu-bar" }`, et refuse un `fill` sans `chooser`
