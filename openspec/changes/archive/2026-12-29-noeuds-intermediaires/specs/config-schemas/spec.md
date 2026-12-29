## MODIFIED Requirements

### Requirement: Enfant d'arbre dans le schéma
Le schéma de `app.json` SHALL décrire un enfant d'arbre par la clé obligatoire `path` et les clés facultatives `group`, un booléen, `icon`, un nom d'icône, `inline`, un booléen, `class`, un nom de classe, et `when`, une condition, et MUST NOT décrire de clé `reference` pour lui.

#### Scenario: Enfant d'arbre dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un enfant d'arbre a la clé obligatoire `path` et les clés facultatives `group`, `icon`, `inline`, `class` et `when`, et n'a pas de clé `reference`
