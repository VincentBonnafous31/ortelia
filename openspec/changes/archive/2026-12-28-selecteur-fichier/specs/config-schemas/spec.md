## MODIFIED Requirements

### Requirement: Jeux de présentations et sélecteurs dans le schéma
Le schéma de `app.json` SHALL décrire :
- la clé facultative `presentationSets`, liste de jeux (`name`, `extends` facultatif, `presentations`) ;
- la clé facultative `choosers`, liste de sélecteurs polymorphes par `_type_` : `TreeChooser` (`id`, `presentations` et `source` facultatifs, `origins`, liste facultative d'objets de clés `class` et `path`, cette dernière facultative, `selectable`, `result` parmi `Path`, `DataPath` et `Objects`), `ImageChooser` (`id`, `target`, `class`, `file` et `folder` obligatoires, `library` facultative) et `FileChooser` (`id` obligatoire, `extension` facultative) ;
- la clé facultative `chooser` d'un descripteur de propriété ;
- la clé facultative `presentations` des widgets `Tree`, `Table` et `Form`.

#### Scenario: Sélecteur dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un `TreeChooser` a les clés obligatoires `_type_`, `id`, `selectable` et `result`, cette dernière limitée à `Path`, `DataPath` et `Objects`, et les clés facultatives `source` et `origins`

#### Scenario: Sélecteur d'images dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un `ImageChooser` a les clés obligatoires `_type_`, `id`, `target`, `class`, `file` et `folder`, et la seule clé facultative `library`

#### Scenario: Sélecteur de fichier dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un `FileChooser` a les clés obligatoires `_type_` et `id`, et la seule clé facultative `extension`
