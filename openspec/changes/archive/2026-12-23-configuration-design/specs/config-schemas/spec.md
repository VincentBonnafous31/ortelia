## ADDED Requirements

### Requirement: Contenu en table dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTable`, sans autre clé, et le modèle `ortelia:app` SHALL avoir la classe `ContentTable`, sous-classe de `FieldWidget`.

#### Scenario: Widget `ContentTable`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTable" }` et refuse une clé de plus
