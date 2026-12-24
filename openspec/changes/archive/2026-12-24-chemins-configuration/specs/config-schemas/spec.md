## MODIFIED Requirements

### Requirement: Jeux de présentations et sélecteurs dans le schéma
Le schéma de `app.json` SHALL décrire :
- la clé facultative `presentationSets`, liste de jeux (`name`, `extends` facultatif, `presentations`) ;
- la clé facultative `choosers`, liste de sélecteurs (`id`, `presentations` et `source` facultatifs, `origins`, liste facultative d'objets de clés `class` et `path`, cette dernière facultative, `selectable`, `result` parmi `Path`, `DataPath` et `Objects`) ;
- la clé facultative `chooser` d'un descripteur de propriété ;
- la clé facultative `presentations` des widgets `Tree`, `Table` et `Form`.

#### Scenario: Sélecteur dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un sélecteur a les clés obligatoires `id`, `selectable` et `result`, cette dernière limitée à `Path`, `DataPath` et `Objects`, et les clés facultatives `source` et `origins`
