# Spec Delta

## MODIFIED Requirements

### Requirement: Modèle qui lit les fichiers conformes
Le modèle SHALL se compiler, quel que soit le schéma. Quand le contenu non repris est vide et que rien n'est à vérifier, tout fichier conforme au schéma, dont les clés sont toutes décrites par lui et par l'alternative que suit chaque objet, MUST se lire avec ce modèle sans erreur ni problème de validation, dans les limites des types de base d'Ortelia : un entier s'écrit sans point décimal et tient sur 64 bits, et une date et heure n'est pas plus fine que la microseconde. Une règle que le modèle ne sait pas exprimer exactement SHALL être citée (voir « Règles non reprises »), et MUST NOT être remplacée par une règle plus stricte.

#### Scenario: Schéma des modèles
- **WHEN** on tire un modèle de `schemas/model.schema.json`, puis on lit `test-data/annuaire/annuaire.model.json` comme des données de ce modèle
- **THEN** rien n'est écarté, et la lecture ne donne ni erreur ni problème de validation

#### Scenario: Schéma de la configuration
- **WHEN** on tire un modèle de `schemas/app.schema.json`
- **THEN** le modèle se compile, le contenu non repris est vide, et `receive` est une liste de `String`

### Requirement: Présence et nombre
Une propriété de `required` SHALL donner un attribut ou une contenance simple obligatoire, sauf si `null` est permis. Ortelia n'écrit ni une valeur absente, ni une liste vide, ni un `_type_` que la place de l'objet donne déjà : quand le schéma rend obligatoire une telle clé, `required` SHALL être cité parmi les règles non reprises. Une liste d'objets SHALL être une contenance multiple, et une liste de valeurs simples un attribut à plusieurs valeurs, du type de ses éléments ; les deux SHALL avoir pour bornes la borne supérieure `maxItems` si elle vaut au moins 2, et la borne inférieure `minItems` si la liste est obligatoire. `uniqueItems` SHALL donner `unique` à une liste de valeurs simples, sauf de dates et heures, dont deux textes différents peuvent donner le même instant : la règle est alors citée. La valeur `default` d'un attribut SHALL devenir sa valeur par défaut, si elle est du type de l'attribut ; celle d'une liste, si elle n'est pas vide, SHALL être citée parmi les règles non reprises.

#### Scenario: Propriété obligatoire
- **WHEN** `nom` est dans `required`, et `altitude` non
- **THEN** l'attribut `nom` est obligatoire, et `altitude` facultatif

#### Scenario: Obligatoire, mais permise vide
- **WHEN** la liste `stations` est obligatoire, sans `minItems`
- **THEN** sa borne inférieure est 0, et les règles non reprises citent `stations` et `required`

#### Scenario: Nombre d'éléments
- **WHEN** la liste obligatoire `sommets` a un `minItems` de 3
- **THEN** la contenance `sommets` a pour bornes 3 et illimitée

#### Scenario: Liste facultative avec un minimum
- **WHEN** la liste `photos`, qui n'est pas obligatoire, a un `minItems` de 1
- **THEN** sa borne inférieure est 0, et `minItems` est cité parmi les règles non reprises

#### Scenario: Liste de textes
- **WHEN** `tags`, obligatoire, est une liste de `string`, avec `minItems` 1, `maxItems` 5 et `uniqueItems`
- **THEN** `tags` est un attribut `String` de bornes 1 et 5, aux valeurs distinctes, et aucune de ces règles n'est citée

#### Scenario: Règles des éléments
- **WHEN** les éléments de la liste `seuils` sont des `number` de `minimum` 0
- **THEN** `seuils` est une liste d'un type de donnée de type de base `Float`, de minimum 0

### Requirement: Contenu du schéma non repris
Une propriété que le modèle ne sait pas représenter SHALL être écartée et citée avec son chemin et sa raison : liste de listes ; liste de valeurs simples qui permet `null` ; valeurs de natures différentes ; clés libres (`additionalProperties` ou `patternProperties` qui décrit ses valeurs, ou objet sans propriété) ; liste dont chaque place a son type ; valeur sans type, ou clé obligatoire que rien ne décrit ; clé qui n'est pas un identifiant, ou `_type_` dont la valeur n'est pas fixe ; référence vers un autre fichier ou introuvable. Le reste du schéma SHALL être repris. Un objet sans propriété que `additionalProperties: false` tient toujours vide SHALL donner une classe vide.

#### Scenario: Liste de textes
- **WHEN** `tags` est une liste de `string`
- **THEN** le contenu non repris ne cite pas `tags`

#### Scenario: Liste de listes
- **WHEN** `contour` est une liste dont les éléments sont des listes de `number`
- **THEN** le contenu non repris cite `contour`, une liste de listes

#### Scenario: Élément nul permis
- **WHEN** les éléments de la liste `seuils` ont pour `type` `["number", "null"]`
- **THEN** le contenu non repris cite `seuils`, une liste qui permet `null`

#### Scenario: Clés libres
- **WHEN** `mesures` est un objet dont `additionalProperties` est `{ "type": "number" }`
- **THEN** le contenu non repris cite `mesures`, pour ses clés libres

### Requirement: Règles non reprises
Une règle que le modèle ne sait pas exprimer, mais qui n'empêche pas de lire les fichiers, SHALL être citée à part, avec le chemin de la propriété et le nom de la règle : `uniqueItems` d'une liste d'objets, `multipleOf`, `minItems` ou `maxItems` qu'aucune borne n'exprime, borne exclusive d'un `number`, motif qu'Ortelia ne sait pas lire, valeurs permises d'un nombre, `not`, `if`, nombre de propriétés, dépendances entre propriétés, alternatives qui ne changent que les clés obligatoires. Les règles d'une propriété écartée SHALL NOT être citées. Un motif SHALL garder le sens qu'il a dans un schéma : `\d` n'y désigne que les chiffres de `0` à `9`.

#### Scenario: Multiple
- **WHEN** `pas` est un `number` de `multipleOf` 0.5
- **THEN** l'attribut est un `Float`, et les règles non reprises citent `pas` et `multipleOf`

#### Scenario: Motif illisible
- **WHEN** le motif de `code` est `(?=.*[0-9]).+`, qu'Ortelia ne sait pas lire
- **THEN** l'attribut est un `String`, et les règles non reprises citent `code` et `pattern`
