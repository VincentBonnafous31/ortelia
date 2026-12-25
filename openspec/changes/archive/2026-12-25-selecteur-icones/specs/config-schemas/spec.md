# Spec Delta

## ADDED Requirements

### Requirement: Image d'une icône dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `image`, un texte, de la section `icon` d'une présentation.

#### Scenario: Clé dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'une section `icon` a la clé `image`, qui n'est pas obligatoire

## MODIFIED Requirements

### Requirement: Jeux de présentations et sélecteurs dans le schéma
Le schéma de `app.json` SHALL décrire :
- la clé facultative `presentationSets`, liste de jeux (`name`, `extends` facultatif, `presentations`) ;
- la clé facultative `choosers`, liste de sélecteurs polymorphes par `_type_` : `TreeChooser` (`id`, `presentations` et `source` facultatifs, `origins`, liste facultative d'objets de clés `class` et `path`, cette dernière facultative, `selectable`, `result` parmi `Path`, `DataPath` et `Objects`) et `ImageChooser` (`id`, `target`, `class`, `file` et `folder`, toutes obligatoires) ;
- la clé facultative `chooser` d'un descripteur de propriété ;
- la clé facultative `presentations` des widgets `Tree`, `Table` et `Form`.

#### Scenario: Sélecteur dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un `TreeChooser` a les clés obligatoires `_type_`, `id`, `selectable` et `result`, cette dernière limitée à `Path`, `DataPath` et `Objects`, et les clés facultatives `source` et `origins`

#### Scenario: Sélecteur d'images dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un `ImageChooser` a les clés obligatoires `_type_`, `id`, `target`, `class`, `file` et `folder`, et aucune autre
