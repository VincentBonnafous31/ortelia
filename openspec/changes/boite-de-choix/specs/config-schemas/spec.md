## ADDED Requirements

### Requirement: Jeux de présentations et sélecteurs dans le schéma
Le schéma de `app.json` SHALL décrire :
- la clé facultative `presentationSets`, liste de jeux (`name`, `extends` facultatif, `presentations`) ;
- la clé facultative `choosers`, liste de sélecteurs (`id`, `presentations` facultatif, `source`, `selectable`, `result` parmi `Path` et `Objects`) ;
- la clé facultative `chooser` d'un descripteur de propriété ;
- la clé facultative `presentations` des widgets `Tree`, `Table` et `Form`.

#### Scenario: Sélecteur dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un sélecteur a les clés obligatoires `id`, `source`, `selectable` et `result`, cette dernière limitée à `Path` et `Objects`

### Requirement: Enfant d'arbre dans le schéma
Le schéma de `app.json` SHALL décrire un enfant d'arbre par la clé obligatoire `path` et les clés facultatives `inline`, un booléen, et `when`, une condition, et MUST NOT décrire de clé `reference` pour lui.

#### Scenario: Enfant d'arbre dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un enfant d'arbre a la clé obligatoire `path` et les clés facultatives `inline` et `when`, et n'a pas de clé `reference`
