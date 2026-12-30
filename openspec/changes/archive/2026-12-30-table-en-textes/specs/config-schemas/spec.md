## MODIFIED Requirements

### Requirement: Contenu et fiche dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentWithForm`, avec la clé obligatoire `viewer`, un widget `ContentTable` ou `ContentTree`, et les clés facultatives `side`, `below` ou `right`, et `editInTable`, un booléen. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `FieldWidget`, dont `viewer` contient un `ContentViewer`, et dont l'attribut `editInTable` vaut `false` par défaut.

#### Scenario: Widget `ContentWithForm`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree" }, "side": "right" }`, et refuse le même objet sans `viewer`, ou avec un `viewer` de `_type_` `TextField`

#### Scenario: Clé `editInTable`
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux décrivent `editInTable` pour `ContentWithForm`, un booléen facultatif, et non pour `ContentTable`
