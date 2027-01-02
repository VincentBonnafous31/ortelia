# config-schemas Specification

## Purpose

Fournir un JSON Schema pour chaque type de fichier de configuration écrit à la main (`app.json`, `*.model.json`), pour la validation et l'autocomplétion dans l'éditeur de texte, toujours conforme à ce que le système accepte réellement.

## Requirements

### Requirement: Schémas générés depuis le code
La commande `cargo xtask gen-schemas` SHALL écrire `schemas/app.schema.json` et `schemas/model.schema.json`, générés depuis les définitions que le système utilise pour lire ces fichiers. Les schémas MUST refléter les règles de lecture : clés autorisées, clés obligatoires, types des valeurs, et refus des clés inconnues.

#### Scenario: Génération des deux schémas
- **WHEN** on lance `cargo xtask gen-schemas`
- **THEN** les fichiers `schemas/app.schema.json` et `schemas/model.schema.json` sont écrits, chacun est un JSON Schema valide, et chacun interdit les clés inconnues à la racine, `$schema` comprise

#### Scenario: Clés du schéma de `app.json`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** il décrit les clés `formatVersion`, `id`, `name`, `labels`, `icons`, `model`, `sources`, `channels`, `actions`, `presentations` et `window`, dont seules `formatVersion`, `id`, `name`, `labels`, `icons`, `actions`, `presentations` et `window` sont obligatoires, une source y est décrite comme un objet dont `_type_` vaut `File`, avec les clés obligatoires `id`, `format` et `target` et les clés facultatives `file` et `label`, un canal la clé obligatoire `id`, `icons` la clé facultative `items`, une liste d'icônes, et une icône les clés obligatoires `id` et `file`, des textes

#### Scenario: Langues et libellés
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** `labels` y est décrit comme un objet de clé obligatoire `languages`, une liste de langues, et de clé facultative `items`, une liste de libellés ; une langue y est décrite comme un objet de clé obligatoire `code`, un texte ; un libellé comme un objet dont `_type_` vaut `ElementLabel`, avec la clé obligatoire `element` et la clé facultative `class`, ou `TextLabel`, avec la clé obligatoire `key`, des textes ; l'un et l'autre avec la clé facultative `texts`, une liste d'objets aux clés obligatoires `lang` et `text`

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
  - le widget `Form`, avec quatre clés facultatives, `class`, `send`, un texte, `receive`, et `banner`, un booléen ;
  - le widget `Empty`, sans autre clé que `_type_` ;
  - le widget `Tree`, avec la clé obligatoire `data`, un texte, et quatre clés facultatives, `expandLevels`, un entier, `send`, un texte, `receive` et `contextMenu`, des listes de textes.

#### Scenario: Direction d'un split
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la direction d'un split n'y admet que les valeurs `horizontal` et `vertical`, et un split a la clé facultative `weight`, un nombre, sans clé `weights`

#### Scenario: Éléments polymorphes d'un formulaire
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la présentation d'une classe y a une clé `form`, dont les éléments sont décrits comme des objets dont `_type_` vaut `Field`, `Group`, `Separator`, `Text` ou `Tabs`, les éléments d'un groupe comme des éléments de ce même type, et le widget d'un champ comme un objet dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField` ou `DateTimeField`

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

### Requirement: Schémas à jour
La commande `cargo xtask gen-schemas --check` SHALL comparer les schémas générés à ceux du dépôt sans rien écrire. Elle MUST se terminer avec le code 1 si l'un d'eux diffère ou manque, en citant le fichier et la commande qui le régénère, et avec le code 0 sinon.

#### Scenario: Schéma périmé
- **WHEN** une clé est ajoutée aux définitions de `app.json` sans que `schemas/app.schema.json` soit régénéré
- **THEN** `cargo xtask gen-schemas --check` se termine avec le code 1 et cite `schemas/app.schema.json`

#### Scenario: Schémas à jour
- **WHEN** les schémas du dépôt viennent d'être générés
- **THEN** `cargo xtask gen-schemas --check` se termine avec le code 0

### Requirement: Fichiers associés à leur schéma par leur nom
Les fichiers `app.json` et `*.model.json` SHALL ne pas désigner leur schéma. Dans le dépôt, le réglage de l'éditeur de texte (`.vscode/settings.json`) MUST associer tout fichier nommé `app.json` à `schemas/app.schema.json`, et tout fichier `*.model.json` à `schemas/model.schema.json`.

#### Scenario: Exemples sans `$schema`
- **WHEN** on lit les fichiers `app.json` et `*.model.json` de `examples/` et de `test-data/`
- **THEN** aucun ne contient la clé `$schema`

#### Scenario: Association dans le réglage de l'éditeur
- **WHEN** on lit `.vscode/settings.json`
- **THEN** sa clé `json.schemas` associe le motif `app.json` à `schemas/app.schema.json` et le motif `*.model.json` à `schemas/model.schema.json`, deux fichiers qui existent

### Requirement: Métamodèle conforme au schéma des fichiers de modèle
Le métamodèle (`crates/ortelia-model/builtin/metamodel.model.json`) et le schéma des fichiers de modèle (`schemas/model.schema.json`) SHALL décrire les mêmes clés. Pour chaque sorte d'objet d'un fichier de modèle, la classe du métamodèle, attributs et références hérités compris, MUST avoir exactement les clés du schéma ; une clé obligatoire dans le schéma correspond à une borne inférieure de 1, une liste à une borne supérieure de -1. Une référence, contenante ou non, est obligatoire selon sa borne inférieure, comme un attribut : une liste de borne inférieure 0 peut être absente, comme une liste vide, mais pas la condition d'une contrainte. La clé `_type_` d'une condition désigne sa classe, et n'est pas comparée. Les classes propres à l'éditeur (`editor.model.json`) ne décrivent aucune clé du format et ne sont pas comparées. Un test le vérifie.

#### Scenario: Métamodèle et schéma en accord
- **WHEN** le test compare le métamodèle et `schemas/model.schema.json` du dépôt
- **THEN** il réussit

#### Scenario: Clé ajoutée au format sans le métamodèle
- **WHEN** le schéma des fichiers de modèle décrit, pour une classe, une clé `description` que la classe `Class` du métamodèle n'a pas
- **THEN** la comparaison échoue en citant `description` et `Class`

#### Scenario: Clé obligatoire facultative dans le métamodèle
- **WHEN** le schéma déclare obligatoire la clé `name` d'un package, et que l'attribut `name` de `Package` a une borne inférieure de 0
- **THEN** la comparaison échoue en citant `name` et `Package`

#### Scenario: Référence non contenante obligatoire
- **WHEN** le schéma déclare obligatoire la clé `type` d'un attribut, et que la référence non contenante `type` de `Attribute` a une borne inférieure de 0
- **THEN** la comparaison échoue en citant `type` et `Attribute`

#### Scenario: Conditions décrites par le métamodèle
- **WHEN** le test compare le métamodèle et le schéma pour les conditions d'une contrainte
- **THEN** chaque genre de condition du schéma (valeur de `_type_`) a la classe de même nom dans le métamodèle, sous-classe de `Condition`, avec exactement ses clés, l'objet d'une liste `among` a la classe `Among`, et l'objet d'une liste `values` la classe `InValue`

### Requirement: Lecture seule et contenance dans les schémas
Le schéma de `app.json` SHALL décrire la clé facultative `readOnly` d'une source, un booléen. Le schéma des fichiers de modèle SHALL décrire la clé facultative `containment` d'une référence, un booléen, et MUST NOT décrire de clé `refersTo` pour un attribut.

#### Scenario: Clé `readOnly`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** une source y a la clé facultative `readOnly`, un booléen, en plus des clés obligatoires `_type_`, `id`, `format` et `target`

#### Scenario: Clé `containment`
- **WHEN** on lit `schemas/model.schema.json`
- **THEN** une référence y a la clé facultative `containment`, un booléen, et un attribut n'y a pas de clé `refersTo`

### Requirement: Visibilité des éléments d'un formulaire dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `visible` d'un champ, d'un groupe, d'un séparateur et d'un texte fixe, une condition décrite comme celles des règles d'icône.

#### Scenario: Clé `visible` des quatre éléments
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** les éléments `Field`, `Group`, `Separator` et `Text` d'un formulaire y ont chacun une clé facultative `visible`, une condition dont `_type_` vaut `Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` ou `Not`

### Requirement: Ordre d'une référence dans le schéma
Le schéma des fichiers de modèle SHALL décrire la clé facultative `ordered` d'une référence, un booléen, avec sa valeur par défaut `true`.

#### Scenario: Clé `ordered`
- **WHEN** on lit `schemas/model.schema.json`
- **THEN** une référence y a la clé facultative `ordered`, un booléen de valeur par défaut `true`, en plus de `containment`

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

### Requirement: Enfant d'arbre dans le schéma
Le schéma de `app.json` SHALL décrire un enfant d'arbre par la clé obligatoire `path` et les clés facultatives `group`, un booléen, `icon`, un nom d'icône, `inline`, un booléen, `class`, un nom de classe, et `when`, une condition, et MUST NOT décrire de clé `reference` pour lui.

#### Scenario: Enfant d'arbre dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un enfant d'arbre a la clé obligatoire `path` et les clés facultatives `group`, `icon`, `inline`, `class` et `when`, et n'a pas de clé `reference`

### Requirement: Document d'une table et suivi de la sélection dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `document` du widget `Table`, un texte, et quatre clés facultatives du widget `Tree`, des booléens : `followSelection`, `expandAll`, `collapseAll` et `filter`. Il MUST NOT décrire ces clés pour les autres widgets d'une vue.

#### Scenario: Clés dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition du widget `Table` a la clé facultative `document`, celle du widget `Tree` les clés facultatives `followSelection`, `expandAll`, `collapseAll` et `filter`, et celle du widget `Form` n'a aucune des cinq

### Requirement: Modèle de la configuration conforme au schéma
Le modèle `ortelia:app` et `schemas/app.schema.json` SHALL décrire les mêmes objets. Chaque genre d'objet du schéma MUST avoir sa classe, avec exactement ses clés, hérité compris ; une clé obligatoire correspond à une borne inférieure de 1, une liste à une borne supérieure de -1. Chaque énumération du schéma MUST avoir un énuméré de mêmes valeurs. Un test le vérifie.

#### Scenario: Modèle et schéma en accord
- **WHEN** le test compare `ortelia:app` et `schemas/app.schema.json` du dépôt
- **THEN** il réussit

#### Scenario: Clé ajoutée au format sans le modèle
- **WHEN** le schéma décrit pour une colonne une clé `pinned` que sa classe n'a pas
- **THEN** la comparaison échoue en citant `pinned` et la classe d'une colonne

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

### Requirement: Contenu en table dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTable`, avec les clés facultatives `rowPer`, un texte, et `toolbar` (voir « Synchronisation dans le schéma »), et celui dont `_type_` vaut `ContentColumns`, avec les clés obligatoires `by` et `value`, des textes. Le modèle `ortelia:app` SHALL avoir une classe de chacun de ces noms, sous-classe de `FieldWidget` : `ContentTable` par `ContentViewer`, une classe abstraite.

#### Scenario: Widget `ContentTable`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTable" }`, et refuse une autre clé, `columns` et `filter` compris

#### Scenario: Widget `ContentColumns`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentColumns", "by": "lang", "value": "text" }`, et refuse le même objet sans `by`

### Requirement: Créateurs dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `creators`, liste de créateurs (`id`, `label`, `target` et `class` obligatoires, `presentations` facultative), et la clé facultative `creator` d'un descripteur de propriété.

#### Scenario: Créateur dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un créateur a les clés obligatoires `id`, `label`, `target` et `class`, et la clé facultative `presentations`

### Requirement: Synchronisation dans le schéma
Le schéma de `app.json` SHALL décrire l'action `SyncLabels` et la clé `toolbar` du widget `ContentTable`, et le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Application de design conforme
- **WHEN** on valide `ortelia:design/app.json`, dont la table des libellés déclare un bandeau, contre le schéma
- **THEN** elle est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour `SyncLabels` et `ContentTable`

### Requirement: Image d'une icône dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `image`, un texte, de la section `icon` d'une présentation.

#### Scenario: Clé dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'une section `icon` a la clé `image`, qui n'est pas obligatoire

### Requirement: Icône d'une colonne dans le schéma
Le schéma de `app.json` SHALL décrire les clés facultatives `icon` et `hideValue` d'une colonne de table. `icon` y est un objet dont `_type_` vaut `ObjectIcon`, sans autre clé, ou `ConditionalIcon`, avec les clés facultatives d'une section `icon`. `hideValue` y est un booléen. Le modèle `ortelia:app` SHALL avoir une classe de chacun de ces noms, sous-classe de `ColumnIcon`, le type de la référence `Column.icon`.

#### Scenario: Colonne dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'une colonne a pour seule clé obligatoire `path`, et son `icon` accepte `{ "_type_": "ObjectIcon" }` et `{ "_type_": "ConditionalIcon", "default": "personne" }`, et refuse `{ "default": "personne" }`

### Requirement: Onglets dans le schéma
Le schéma de `app.json` SHALL décrire un élément `Tabs`, de clé obligatoire `tabs` et de clés facultatives `cell` et `visible`, et un onglet, de clé obligatoire `label`, un texte, et de clés facultatives `columns` et `elements`, comme un groupe. Le modèle `ortelia:app` SHALL avoir les classes `Tabs`, sous-classe de `Element`, et `Tab`.

#### Scenario: Élément `Tabs`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** un élément de formulaire accepte `{ "_type_": "Tabs", "tabs": [ { "label": "onglet-adresse" } ] }`, et refuse le même objet sans `tabs`, ou dont l'onglet n'a pas de `label`

### Requirement: Formulaire d'un contenu dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentForm`, avec la clé facultative `prefill`, un texte. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `FieldWidget`.

#### Scenario: Widget `ContentForm`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentForm" }` et `{ "_type_": "ContentForm", "prefill": "ortelia:presentation" }`, et refuse une autre clé

### Requirement: Contenu en arbre dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentTree`, avec sa clé facultative `prefill`, un texte, et sa clé facultative `fill` et les quatre clés obligatoires de celle-ci. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `ContentViewer`, où `fill` est contenu, et où ses `label`, `class` et `chooser` sont des références non contenantes.

#### Scenario: Widget `ContentTree`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentTree" }` et `{ "_type_": "ContentTree", "prefill": "ortelia:menu-bar" }`, et refuse un `fill` sans `chooser`

### Requirement: Présentations dans le schéma
Le schéma de `app.json` SHALL décrire `presentations` comme un objet de clé facultative `items`, une liste de présentations. Le modèle `ortelia:app` SHALL avoir une classe `Presentations`, de référence `items`.

#### Scenario: Clé `presentations`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** `presentations` accepte `{}` et `{ "items": [ { "class": "Personne" } ] }`, et refuse une liste

### Requirement: Actions dans le schéma
Le schéma de `app.json` SHALL décrire `actions` comme un objet de clé facultative `items`, une liste d'actions. Le modèle `ortelia:app` SHALL avoir une classe `Actions`, de référence `items`, sans ordre.

#### Scenario: Clé `actions`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** `actions` accepte `{}` et `{ "items": [ { "_type_": "Quit", "id": "quitter" } ] }`, et refuse une liste

### Requirement: Création d'un modèle depuis un fichier dans le schéma
Le schéma de `app.json` SHALL décrire l'action `ImportModel`, et le modèle `ortelia:app` SHALL la décrire de même.

#### Scenario: Application de design conforme
- **WHEN** on valide `ortelia:design/app.json`, dont le menu contextuel de l'arbre cite une action `ImportModel`, contre le schéma
- **THEN** elle est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour `ImportModel`

### Requirement: Contenu et fiche dans le schéma
Le schéma de `app.json` SHALL décrire parmi les widgets d'un champ celui dont `_type_` vaut `ContentWithForm`, avec la clé obligatoire `viewer`, un widget `ContentTable` ou `ContentTree`, et les clés facultatives `side`, `below` ou `right`, et `editInTable`, un booléen. Le modèle `ortelia:app` SHALL avoir une classe de ce nom, sous-classe de `FieldWidget`, dont `viewer` contient un `ContentViewer`, et dont l'attribut `editInTable` vaut `false` par défaut.

#### Scenario: Widget `ContentWithForm`
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ accepte `{ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTree" }, "side": "right" }`, et refuse le même objet sans `viewer`, ou avec un `viewer` de `_type_` `TextField`

#### Scenario: Clé `editInTable`
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux décrivent `editInTable` pour `ContentWithForm`, un booléen facultatif, et non pour `ContentTable`

### Requirement: Options d'une table dans le schéma
Le schéma de `app.json` SHALL décrire la section `table` d'une présentation avec les clés facultatives `filter`, `columnFilter`, `counter`, `objectIcon`, `header`, `sortable`, `resizable`, `movable`, `columnChoice`, `keepSettings` et `striped`, des booléens, `rowHeight`, qui vaut `compact`, `normal`, `medium` ou `large`, `preparedFilters`, `columns` et `sort`, des listes, et refuser une autre clé. Une colonne SHALL y accepter `hidden`, un booléen. Un filtre préparé SHALL y demander `name`, `label` et `when`, et accepter `active`. Les classes `TableSection`, `PreparedFilter` et `Column` du modèle `ortelia:app` SHALL avoir les mêmes propriétés, avec leur valeur par défaut.

#### Scenario: Section table
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "filter": true, "header": false }`, sans `columns`, et refuse `{ "filtre": true }`

#### Scenario: Gestes et colonne masquée
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "sortable": false, "columnFilter": true, "columnChoice": true, "columns": [ { "path": "nom", "hidden": true } ] }`, et refuse `{ "sortable": "non" }`

#### Scenario: Filtre préparé
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "preparedFilters": [ { "name": "a", "label": "b", "active": true, "when": { "_type_": "IsSet", "path": "nom" } } ] }`, et refuse le même filtre sans `when`

#### Scenario: Aspect des lignes
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "rowHeight": "large", "striped": false }`, et refuse `{ "rowHeight": 36 }`

### Requirement: Styles dans le schéma
Le schéma de `app.json` SHALL décrire la clé obligatoire `styles`, un objet dont la liste `items` est facultative. Un style y a pour seule clé obligatoire `name` ; ses couleurs y ont le motif de six chiffres hexadécimaux après `#`. Le schéma SHALL décrire la clé facultative `style` d'une présentation et d'une colonne : un objet aux clés facultatives `default` et `rules`, chaque règle ayant pour clés obligatoires `when` et `style`. Le modèle `ortelia:app` SHALL avoir les classes `Styles`, `Style`, `StyleSection` et `StyleRule` ; un style cité y est une référence non contenante vers `Style`.

#### Scenario: Style dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** `styles` est une clé obligatoire de la racine, la définition d'un style accepte `{ "name": "alerte", "color": "#d64545", "bold": true }`, et refuse `{ "color": "#d64545" }` et `{ "name": "alerte", "color": "red" }`

### Requirement: Place des boutons dans le schéma
Le schéma de `app.json` SHALL décrire pour `ContentTable` et `ContentTree` la clé facultative `buttons`, `above` ou `left`. Le modèle `ortelia:app` SHALL la décrire par un attribut de `ContentViewer`, leur super-classe, qui vaut `above` par défaut.

#### Scenario: Clé `buttons`
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux décrivent `buttons` pour `ContentTable` et pour `ContentTree`, avec les valeurs `above` et `left`, et non pour `ContentWithForm`

### Requirement: Lignes qui s'ouvrent dans le schéma
Le schéma de `app.json` SHALL décrire pour `ContentTable` la clé facultative `openRows`, un booléen, et le modèle `ortelia:app` un attribut du même nom, faux par défaut.

#### Scenario: Clé `openRows`
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux décrivent `openRows` pour `ContentTable`, et non pour `ContentTree`

### Requirement: Synchronisation des présentations dans le schéma
Le schéma de `app.json` SHALL décrire l'action `SyncPresentations`, avec les mêmes clés que `SyncLabels`, et la clé facultative `removable` d'un descripteur de propriété, un booléen. Le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Action et clé décrites
- **WHEN** on lit `schemas/app.schema.json` et le modèle `ortelia:app`
- **THEN** les deux ont l'action `SyncPresentations`, de clés `id`, `label` et `shortcut`, et la clé `removable` d'un descripteur

### Requirement: Schéma d'un champ de couleur
Le schéma de `app.json` SHALL décrire `ColorField` parmi les widgets d'un champ, sans autre clé que `_type_`.

#### Scenario: Widget décrit
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** le widget d'un champ y accepte `{ "_type_": "ColorField" }`, et refuse `{ "_type_": "ColorField", "format": "x" }`

### Requirement: Colonne d'un conteneur dans le schéma
Le schéma de `app.json` SHALL décrire `of`, une chaîne facultative, dans une colonne et dans un critère de tri, dont `path` devient facultatif. Les classes `Column` et `SortCriterion` du modèle `ortelia:app` SHALL avoir `of`, une référence non contenante vers une classe.

#### Scenario: Colonne et tri
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "columns": [ { "of": "Station" }, { "of": "Station", "path": "nom" } ], "sort": [ { "of": "Station" } ] }`, et refuse `{ "columns": [ { "of": 1 } ] }`

### Requirement: Exports dans le schéma
Le schéma de `app.json` SHALL décrire les actions `ExportCsv`, avec les valeurs permises de `separator` et de `decimalSeparator`, `ExportJson` et `ExportXml`, et le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Exemple conforme
- **WHEN** on valide `examples/reseau-meteo/app.json`, qui déclare les trois exports, contre le schéma
- **THEN** il est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour les trois actions, et les mêmes valeurs pour les deux options

### Requirement: Unités dans les schémas
Le schéma de `app.json` et le modèle `ortelia:app` SHALL décrire de même la clé facultative `units`, l'entrée de menu `UnitMenus` et la réponse `Identifier` d'un `TreeChooser`. Le schéma des fichiers de modèle et `ortelia:metamodel` SHALL décrire la clé facultative `unit` d'un type de donnée.

#### Scenario: Exemple conforme
- **WHEN** on valide `examples/reseau-meteo/app.json`, qui a une entrée `UnitMenus`, contre le schéma
- **THEN** il est conforme

#### Scenario: Schéma et modèle d'accord
- **WHEN** on compare le modèle `ortelia:app` au schéma
- **THEN** ils ont les mêmes clés pour `units`, ses grandeurs et ses unités

### Requirement: Unité du conteneur dans les schémas
Le schéma d'un modèle SHALL décrire `unitFrom`, dont `of` et `path` sont obligatoires. Le schéma de `app.json` SHALL décrire `UnitField` parmi les widgets d'un champ, sans autre clé que `_type_`. Le métamodèle et `ortelia:app` SHALL avoir les mêmes propriétés.

#### Scenario: Attribut dans le schéma
- **WHEN** on valide un attribut qui déclare `"unitFrom": { "of": "Capteur" }`
- **THEN** le schéma le refuse

#### Scenario: Widget dans le schéma
- **WHEN** on génère le schéma de `app.json`
- **THEN** le widget d'un champ y accepte `{ "_type_": "UnitField" }`

### Requirement: Réglages d'unité dans le schéma
Le schéma de `app.json` SHALL décrire `unit`, `decimals` et `unitPlace` pour le widget `NumberField`, `unit` et `decimals` pour une colonne, et énumérer les valeurs de `unitPlace`.

#### Scenario: Place inconnue
- **WHEN** on valide avec le schéma un `app.json` dont un widget `NumberField` déclare `"unitPlace": "before"`
- **THEN** la validation échoue

### Requirement: Coordonnées dans les schémas
Le schéma d'un modèle SHALL énumérer les valeurs de `coordinate`, et celui de `app.json` les valeurs de `units.coordinates`. Le métamodèle et `ortelia:app` SHALL avoir les mêmes propriétés.

#### Scenario: Coordonnée inconnue
- **WHEN** on valide avec le schéma un modèle dont un type déclare `"coordinate": "altitude"`
- **THEN** la validation échoue

#### Scenario: Écriture inconnue
- **WHEN** on valide avec le schéma un `app.json` qui déclare `"units": { "coordinates": "utm" }`
- **THEN** la validation échoue

### Requirement: Courbe dans le schéma
Le schéma de `app.json` SHALL décrire le widget `Chart`, ses séries et ses lacunes, avec les clés obligatoires de chacune, et le modèle de la configuration SHALL avoir les classes `Chart`, `Series` et `Gap`.

#### Scenario: Courbe du réseau de stations météo
- **WHEN** l'on valide `examples/reseau-meteo/app.json` contre le schéma
- **THEN** aucune erreur n'est signalée

#### Scenario: Série sans valeur
- **WHEN** une série n'a pas de clé `y`
- **THEN** le schéma la refuse

### Requirement: Fenêtres secondaires dans le schéma
Le schéma de `app.json` SHALL décrire la liste facultative `windows`, les clés d'une fenêtre secondaire et l'action `OpenWindow`, et le modèle `ortelia:app` SHALL les décrire de même.

#### Scenario: Exemple conforme
- **WHEN** on valide `examples/reseau-meteo/app.json`, qui déclare une fenêtre secondaire et l'action qui l'ouvre, contre le schéma
- **THEN** il est conforme

#### Scenario: Barre de menus d'une fenêtre secondaire
- **WHEN** on valide une configuration dont une fenêtre de `windows` a la clé `menu`
- **THEN** le schéma la refuse
