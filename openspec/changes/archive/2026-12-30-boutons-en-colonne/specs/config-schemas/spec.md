## ADDED Requirements

### Requirement: Place des boutons dans le schéma
Le schéma de `app.json` SHALL décrire pour `ContentTable` et `ContentTree` la clé facultative `buttons`, `above` ou `left`. Le modèle `ortelia:app` SHALL la décrire par un attribut de `ContentViewer`, leur super-classe, qui vaut `above` par défaut.

#### Scenario: Clé `buttons`
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux décrivent `buttons` pour `ContentTable` et pour `ContentTree`, avec les valeurs `above` et `left`, et non pour `ContentWithForm`
