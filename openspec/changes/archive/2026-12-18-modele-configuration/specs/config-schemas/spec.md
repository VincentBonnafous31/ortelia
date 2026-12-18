# Spec Delta

## ADDED Requirements

### Requirement: Modèle de la configuration conforme au schéma
Le modèle `ortelia:app` et `schemas/app.schema.json` SHALL décrire les mêmes objets. Chaque genre d'objet du schéma MUST avoir sa classe, avec exactement ses clés, hérité compris ; une clé obligatoire correspond à une borne inférieure de 1, une liste à une borne supérieure de -1. Chaque énumération du schéma MUST avoir un énuméré de mêmes valeurs. Un test le vérifie.

#### Scenario: Modèle et schéma en accord
- **WHEN** le test compare `ortelia:app` et `schemas/app.schema.json` du dépôt
- **THEN** il réussit

#### Scenario: Clé ajoutée au format sans le modèle
- **WHEN** le schéma décrit pour une colonne une clé `hidden` que sa classe n'a pas
- **THEN** la comparaison échoue en citant `hidden` et la classe d'une colonne

#### Scenario: Genre ajouté au format sans le modèle
- **WHEN** le schéma décrit un widget dont `_type_` vaut `Map`, sans classe de ce nom
- **THEN** la comparaison échoue en citant `Map`

#### Scenario: Genre d'une autre famille
- **WHEN** le schéma décrit le genre `Form` parmi les widgets, et que la classe `Form` du modèle n'hérite pas de la classe des widgets
- **THEN** la comparaison échoue en citant `Form`

#### Scenario: Valeur ajoutée à une énumération
- **WHEN** le schéma admet `justify` pour l'alignement d'une colonne, et pas l'énuméré du modèle
- **THEN** la comparaison échoue en citant `justify`

#### Scenario: Type d'une valeur
- **WHEN** le schéma décrit `width` comme un entier, et que le modèle la déclare comme un texte
- **THEN** la comparaison échoue en citant `width`

### Requirement: Noms qualifiés dans le schéma
Le schéma des fichiers de modèle SHALL décrire la clé facultative `qualified` d'une classe, un booléen, avec sa valeur par défaut `false`.

#### Scenario: Clé `qualified`
- **WHEN** on lit `schemas/model.schema.json`
- **THEN** une classe y a la clé facultative `qualified`, un booléen de valeur par défaut `false`

## MODIFIED Requirements

### Requirement: Schémas générés depuis le code
La commande `cargo xtask gen-schemas` SHALL écrire `schemas/app.schema.json` et `schemas/model.schema.json`, générés depuis les définitions que le système utilise pour lire ces fichiers. Les schémas MUST refléter les règles de lecture : clés autorisées, clés obligatoires, types des valeurs, et refus des clés inconnues.

#### Scenario: Génération des deux schémas
- **WHEN** on lance `cargo xtask gen-schemas`
- **THEN** les fichiers `schemas/app.schema.json` et `schemas/model.schema.json` sont écrits, chacun est un JSON Schema valide, et chacun interdit les clés inconnues à la racine, `$schema` comprise

#### Scenario: Clés du schéma de `app.json`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** il décrit les clés `formatVersion`, `id`, `name`, `languages`, `labels`, `icons`, `model`, `sources`, `channels`, `actions`, `presentations` et `window`, dont seules `formatVersion`, `id`, `name`, `languages` et `window` sont obligatoires, une source y est décrite comme un objet dont `_type_` vaut `File`, avec les clés obligatoires `id`, `format` et `target` et les clés facultatives `file` et `label`, un canal la clé obligatoire `id`, et une icône les clés obligatoires `id` et `file`, des textes

#### Scenario: Langues et libellés
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** une langue y est décrite comme un objet de clé obligatoire `code`, un texte ; un libellé comme un objet dont `_type_` vaut `ElementLabel`, avec la clé obligatoire `element` et la clé facultative `class`, ou `TextLabel`, avec la clé obligatoire `key`, des textes ; l'un et l'autre avec la clé facultative `texts`, une liste d'objets aux clés obligatoires `lang` et `text`

#### Scenario: Modèle et fenêtre facultatifs
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** `model` y a la clé obligatoire `file` et la clé facultative `root`, et `window` n'a aucune clé obligatoire

#### Scenario: Entrées de menu
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** une entrée de menu y est décrite comme un objet dont `_type_` vaut `Menu`, `Item`, `MenuSeparator` ou `Languages`

#### Scenario: Un nom par genre
- **WHEN** on parcourt les genres (`_type_`) décrits par `schemas/app.schema.json`
- **THEN** aucun nom n'y désigne deux objets différents

#### Scenario: Actions polymorphes
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** une action y est décrite comme un objet dont `_type_` vaut `Create` ou `Delete`, avec les clés obligatoires `id` et `label` et la clé facultative `shortcut`, des textes ; une action `Create` y a en plus les clés obligatoires `owner` et `reference` et la clé facultative `class`, une action `Delete` la seule clé facultative `class`

#### Scenario: Contenu polymorphe de la fenêtre
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le contenu de la fenêtre y est décrit comme un objet dont `_type_` vaut `View` ou `Split`, les enfants d'un split comme des contenus de ce même type, et le widget d'une vue comme un objet dont `_type_` vaut `Table`, `Empty`, `Form` ou `Tree`

#### Scenario: Clés d'une vue et de ses widgets
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** il y décrit :
  - une vue, avec les seules clés `_type_`, `id`, `weight`, un nombre facultatif, et `widget` ;
  - le widget `Table`, avec la clé obligatoire `data`, un texte, et quatre clés facultatives, `send`, un texte, `receive`, `toolbar` et `contextMenu`, des listes de textes ;
  - le widget `Form`, avec trois clés facultatives, `class`, `receive` et `banner`, un booléen ;
  - le widget `Empty`, sans autre clé que `_type_` ;
  - le widget `Tree`, avec la clé obligatoire `data`, un texte, et quatre clés facultatives, `expandLevels`, un entier, `send`, un texte, `receive` et `contextMenu`, des listes de textes.

#### Scenario: Direction d'un split
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la direction d'un split n'y admet que les valeurs `horizontal` et `vertical`, et un split a la clé facultative `weight`, un nombre, sans clé `weights`

#### Scenario: Éléments polymorphes d'un formulaire
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la présentation d'une classe y a une clé `form`, dont les éléments sont décrits comme des objets dont `_type_` vaut `Field`, `Group`, `Separator` ou `Text`, les éléments d'un groupe comme des éléments de ce même type, et le widget d'un champ comme un objet dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField` ou `DateTimeField`

#### Scenario: Libellé et arbre d'une présentation
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la présentation d'une classe y a une clé `label`, un objet aux deux clés facultatives `path` et `text`, des textes, et une clé `tree`, un objet de clé facultative `children`, une liste d'objets de clé obligatoire `path`

#### Scenario: Descripteurs d'une présentation
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la présentation d'une classe y a une clé `features`, une liste d'objets de clé obligatoire `path`, un texte, et de clés facultatives `editable`, un booléen, et `values`, une liste d'objets aux clés obligatoires `value` et `label`, des textes

#### Scenario: Icône d'une présentation
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la présentation d'une classe y a une clé `icon`, un objet aux clés facultatives `default`, un texte, `rules`, une liste d'objets aux clés obligatoires `when`, une condition, et `icon`, un texte, et `decorations`, une liste d'objets aux clés obligatoires `when` et `icon` et à la clé facultative `corner`, qui n'admet que `topLeft`, `topRight`, `bottomLeft` et `bottomRight`

#### Scenario: Conditions polymorphes
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** une condition y est décrite comme un objet dont `_type_` vaut `Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` ou `Not` : `Compare` avec les clés obligatoires `path`, `op`, qui n'admet que `EQ`, `NE`, `LT`, `LE`, `GT` et `GE`, et `value`, un texte ; `IsSet` avec la clé obligatoire `path` ; `CompareAttributes` avec les clés obligatoires `path`, `op` et `other` ; `InstanceOf` avec la clé obligatoire `class` et la clé facultative `path` ; `Unique` avec la clé obligatoire `path` et la clé facultative `among`, une liste d'objets de clé obligatoire `reference`, un texte ; `Cycle` avec la clé obligatoire `path` ; `And` et `Or` avec la clé obligatoire `conditions`, une liste de conditions ; `Not` avec la clé obligatoire `condition`, une condition
#### Scenario: Contraintes d'une classe
- **WHEN** on lit `schemas/model.schema.json`
- **THEN** une contrainte d'une classe y a les clés obligatoires `name`, un texte, et `condition`, une condition décrite comme dans le schéma de `app.json`, et les clés facultatives `severity`, qui n'admet que `ERROR`, `WARNING` et `INFO`, et `message`, un texte ; elle n'a ni clé `expression` ni clé `feature`

#### Scenario: Génération reproductible
- **WHEN** on lance deux fois `cargo xtask gen-schemas` sans changer le code
- **THEN** les fichiers écrits sont identiques, octet pour octet
