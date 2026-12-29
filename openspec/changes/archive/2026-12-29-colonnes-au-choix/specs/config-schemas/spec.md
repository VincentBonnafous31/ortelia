## MODIFIED Requirements

### Requirement: Options d'une table dans le schéma
Le schéma de `app.json` SHALL décrire la section `table` d'une présentation avec les clés facultatives `filter`, `counter`, `objectIcon`, `header`, `sortable`, `resizable`, `movable`, `columnChoice` et `keepSettings`, des booléens, `columns` et `sort`, des listes, et refuser une autre clé. Une colonne SHALL y accepter `hidden`, un booléen. Les classes `TableSection` et `Column` du modèle `ortelia:app` SHALL avoir les mêmes propriétés, avec leur valeur par défaut.

#### Scenario: Section table
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "filter": true, "header": false }`, sans `columns`, et refuse `{ "filtre": true }`

#### Scenario: Gestes et colonne masquée
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la section `table` accepte `{ "sortable": false, "columnChoice": true, "columns": [ { "path": "nom", "hidden": true } ] }`, et refuse `{ "sortable": "non" }`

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
