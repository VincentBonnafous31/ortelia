# json-schema-model Specification

## Purpose

Tirer d'un JSON Schema un modèle qui lit les fichiers conformes à ce schéma : classes, héritage, énumérés, types de donnée, bornes et titres, avec la liste de ce qui ne peut pas être repris.

## Requirements

### Requirement: Schéma reconnu
Un fichier JSON SHALL être lu comme un schéma si son objet racine a une clé `$schema` qui contient `json-schema.org`, ou si, sans clé `$schema`, il a `"type": "object"` et une clé `properties` qui contient un objet. Tout autre fichier, et tout fichier de plus de 16 Mio, SHALL être lu comme un fichier de données (voir `json-model-deduction`). Les versions de JSON Schema de draft-04 à 2020-12 SHALL être acceptées.

#### Scenario: Schéma déclaré
- **WHEN** on importe `schemas/model.schema.json`, dont `$schema` vaut `http://json-schema.org/draft-07/schema#`
- **THEN** il est lu comme un schéma

#### Scenario: Schéma sans `$schema`
- **WHEN** le fichier contient `{ "type": "object", "properties": { "nom": { "type": "string" } } }`
- **THEN** il est lu comme un schéma, et la classe racine a un attribut `nom`

#### Scenario: Données qui citent leur schéma
- **WHEN** un fichier de données commence par `"$schema": "./reseau.schema.json"`
- **THEN** il est lu comme un fichier de données

### Requirement: Modèle qui lit les fichiers conformes
Le modèle SHALL se compiler, quel que soit le schéma. Quand le contenu non repris est vide et que rien n'est à vérifier, tout fichier conforme au schéma, dont les clés sont toutes décrites par lui et par l'alternative que suit chaque objet, MUST se lire avec ce modèle sans erreur ni problème de validation, dans les limites des types de base d'Ortelia : un entier s'écrit sans point décimal et tient sur 64 bits, et une date et heure n'est pas plus fine que la microseconde. Une règle que le modèle ne sait pas exprimer exactement SHALL être citée (voir « Règles non reprises »), et MUST NOT être remplacée par une règle plus stricte.

#### Scenario: Schéma des modèles
- **WHEN** on tire un modèle de `schemas/model.schema.json`, puis on lit `test-data/annuaire/annuaire.model.json` comme des données de ce modèle
- **THEN** rien n'est écarté, et la lecture ne donne ni erreur ni problème de validation

#### Scenario: Schéma de la configuration
- **WHEN** on tire un modèle de `schemas/app.schema.json`
- **THEN** le modèle se compile, le contenu non repris est vide, et `receive` est une liste de `String`

### Requirement: Classe d'une définition
Un objet décrit par ses propriétés SHALL donner une classe. Une définition (`definitions` ou `$defs`) SHALL donner une seule classe, quel que soit le nombre de ses usages, de nom celui de la définition, mis en forme comme une clé : majuscule après chaque caractère qu'un nom n'accepte pas, et caractère retiré. Une définition que rien n'atteint depuis la racine SHALL NOT être reprise.

#### Scenario: Définition partagée
- **WHEN** `position` d'une station et `centre` d'une zone désignent `#/definitions/point`
- **THEN** le modèle a une seule classe `Point`, type des deux contenances

#### Scenario: Nom d'une définition
- **WHEN** une définition s'appelle `niveau-alerte`
- **THEN** sa classe s'appelle `NiveauAlerte`

#### Scenario: Définition inutilisée
- **WHEN** la définition `ancien` n'est désignée nulle part
- **THEN** le modèle n'a pas de classe `Ancien`

### Requirement: Classe d'un objet décrit sur place
Un objet décrit sur place SHALL donner une classe, de nom sa clé, comme pour un fichier de données. Si une autre classe de contenu différent a déjà ce nom, celui de la classe qui le porte SHALL y être ajouté.

#### Scenario: Même clé, contenus différents
- **WHEN** `details` décrit sur place un objet de clé `cout` dans `Panne`, et un objet de clé `duree` dans `Visite`
- **THEN** le modèle a les classes `Details` et `DetailsVisite`

### Requirement: Héritage dans un schéma
Un `allOf` SHALL donner une classe qui hérite de la première définition d'objet qu'il désigne, et reçoit les propriétés des autres membres. Un `oneOf` ou un `anyOf` d'objets qui ont chacun une propriété `_type_` de valeur fixe SHALL donner une super-classe abstraite et une sous-classe par alternative, du nom de cette valeur ; une propriété que toutes ont, avec le même type et la même présence, SHALL être déclarée par la super-classe. Si `_type_` n'est pas obligatoire dans une alternative, la propriété SHALL être citée comme à vérifier, car lui seul donne la classe de l'objet.

#### Scenario: Propriété précisée
- **WHEN** `Personne` a une propriété `adresse`, et qu'`Employe`, qui l'étend, décrit de nouveau `adresse` avec une clé `etage` en plus
- **THEN** `Personne` garde `adresse`, dont la classe a aussi `etage`, facultatif, et les règles non reprises citent cette propriété d'`Employe`

#### Scenario: Extension par `allOf`
- **WHEN** `Employe` est un `allOf` de `#/definitions/Personne` et d'un objet de propriété `matricule`
- **THEN** `Employe` hérite de `Personne`, et ne déclare que `matricule`

#### Scenario: `_type_` facultatif
- **WHEN** l'alternative `Camera` ne cite pas `_type_` dans `required`
- **THEN** la boîte cite la propriété des équipements comme à vérifier

#### Scenario: Alternatives par `_type_`
- **WHEN** les équipements sont un `oneOf` de deux objets dont `_type_` vaut `Thermometre` et `Camera`, avec tous deux `numero_serie`
- **THEN** `Equipement` est abstraite et déclare `numero_serie`, et `Thermometre` et `Camera` en héritent

### Requirement: Alternatives sans `_type_`
Un `oneOf` ou un `anyOf` d'objets dont l'un au moins n'a pas de `_type_` de valeur fixe SHALL donner une seule classe, qui a les propriétés de toutes les alternatives ; une propriété n'y est obligatoire que si elle l'est dans toutes. Cette classe SHALL être citée comme à vérifier.

#### Scenario: Deux façons de joindre
- **WHEN** `contact` est un `oneOf` d'un objet de propriétés obligatoires `nom` et `email`, et d'un autre de propriétés obligatoires `nom` et `telephone`
- **THEN** `Contact` a les trois attributs, dont seul `nom` est obligatoire, et la boîte cite `contact` comme à vérifier

### Requirement: Propriétés décrites sous condition
Une propriété que seuls décrivent `then`, `else` ou `dependentSchemas` SHALL être reprise, facultative, avec un type qui accepte ce que permet chaque branche, ou écartée si ces types ne se rejoignent pas. Une propriété décrite aussi sans condition SHALL garder ce seul type ; si c'est un objet, sa classe SHALL recevoir, facultatives, les clés que les branches lui ajoutent. La condition SHALL être citée parmi les règles non reprises.

#### Scenario: Deux branches
- **WHEN** `v` est un `integer` de `maximum` 5 dans `then`, et un `number` dans `else`
- **THEN** `v` est un `Float` sans borne, et les règles non reprises citent `if`

#### Scenario: Branches sans type commun
- **WHEN** `v` est un `string` dans `then`, et un `integer` dans `else`
- **THEN** le contenu non repris cite `v`, pour ses valeurs de natures différentes

### Requirement: Type d'un attribut du schéma
`string`, `integer`, `number` et `boolean` SHALL donner `String`, `Int`, `Float` et `Boolean`, et un `string` de format `date` ou `date-time` un `Date` ou un `DateTime`. Un type qui accepte aussi `null` SHALL donner le même type, facultatif. `minLength`, `maxLength`, `pattern`, `minimum` et `maximum` SHALL donner un type de donnée, de nom celui de la définition ou, à défaut, de la clé ; une borne exclusive d'un entier SHALL devenir la borne incluse voisine.

#### Scenario: Texte avec un motif
- **WHEN** `code` est un `string` de motif `^[A-Z]{3}$`
- **THEN** le modèle a un type de donnée `Code`, de type de base `String` et de ce motif, type de l'attribut `code`

#### Scenario: Borne exclusive
- **WHEN** `nombre` est un `integer` de `exclusiveMinimum` 0
- **THEN** son type de donnée a pour `min` 1

#### Scenario: Valeur nulle permise
- **WHEN** `remarque`, obligatoire, a pour type `["string", "null"]`
- **THEN** l'attribut est un `String` facultatif

### Requirement: Énuméré du schéma
Une liste de textes permis (`enum`, `const`, ou un `oneOf` de `const`) SHALL donner un énuméré, de nom celui de la définition ou, à défaut, de la clé, dont les littéraux sont ces textes dans l'ordre du schéma, sans ceux que refusent `minLength`, `maxLength` ou `pattern`. Un texte qui n'est pas un identifiant SHALL être gardé comme texte du littéral (voir `metamodel`), dont le nom est ce texte où chaque suite d'autres caractères devient `_`, numéroté s'il est pris.

#### Scenario: Valeurs avec un tiret
- **WHEN** `statut` a pour valeurs `ouvert` et `en-cours`
- **THEN** l'énuméré `Statut` a les littéraux `ouvert` et `en_cours`, celui-ci de texte `en-cours`, et un fichier où `statut` vaut `en-cours` se lit sans erreur

#### Scenario: Noms qui se rejoignent
- **WHEN** les valeurs sont `a-b` et `a_b`
- **THEN** les deux littéraux ont des noms différents, et chaque texte se lit comme le sien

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

### Requirement: Titres du schéma
Le `title` d'une définition d'objet, d'une propriété ou d'une valeur permise SHALL être gardé avec l'élément qu'il nomme, pour son libellé (voir `model-from-file`). Le titre d'une définition nomme sa classe : il SHALL NOT être donné aux propriétés qui la désignent. Une valeur sans titre dont le texte n'est pas un identifiant SHALL avoir ce texte pour titre. Une `description` SHALL être ignorée.

#### Scenario: Titre d'une propriété
- **WHEN** `altitude` de `Station` a pour titre `Altitude du capteur`
- **THEN** ce titre est gardé pour l'attribut `Station.altitude`

### Requirement: Références du schéma
Une référence (`$ref`) SHALL être suivie si elle désigne le schéma lui-même : `#`, un chemin qui commence par `#/`, ou l'un d'eux précédé du `$id` du schéma. Toute autre référence SHALL être citée sans être suivie : aucun autre fichier n'est lu, et aucune adresse n'est contactée. Une définition qui se désigne elle-même SHALL donner une classe qui se contient.

#### Scenario: Définition récursive
- **WHEN** la définition `Zone` a une liste `zones` d'éléments `#/definitions/Zone`
- **THEN** `Zone` a une contenance multiple `zones` vers `Zone`

#### Scenario: Référence externe
- **WHEN** `position` désigne `https://exemple.org/point.schema.json`
- **THEN** le contenu non repris cite `position`, une référence vers un autre fichier

### Requirement: Racine du schéma
La classe racine SHALL être celle de l'objet que décrit le schéma. Si le schéma décrit une liste d'objets, elle SHALL avoir une contenance multiple vers leur classe, du nom du fichier, comme pour un fichier de données. Un schéma qui ne décrit ni un objet ni une liste d'objets, ou qui a plus de 10 000 propriétés, MUST être refusé.

#### Scenario: Racine désignée
- **WHEN** le schéma ne contient que `$schema`, `definitions` et `"$ref": "#/definitions/Reseau"`
- **THEN** la classe racine est celle de `Reseau`

#### Scenario: Schéma sans objet
- **WHEN** le schéma déclare `"type": "string"`, ou ne contient que des définitions
- **THEN** la lecture échoue, avec un message qui dit que le schéma ne décrit ni un objet ni une liste d'objets

### Requirement: Confidentialité de la lecture d'un schéma
Le journal SHALL ne citer que des compteurs et le chemin du fichier, jamais une clé, un titre ni une valeur du schéma.

#### Scenario: Journal
- **WHEN** on importe un schéma qui a la propriété `secret`, de titre `Clé secrète`
- **THEN** le journal cite le nombre de classes, et ne contient ni `secret` ni `Clé secrète`
