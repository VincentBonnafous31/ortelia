# Spec Delta

## ADDED Requirements

### Requirement: Attribut à plusieurs valeurs
Un attribut dont la borne supérieure est -1 ou au moins 2 SHALL avoir pour valeur une liste de valeurs de son type, qui gardent leur ordre. Son type, les facettes, l'unité et la coordonnée SHALL s'appliquer à chaque valeur. Il MUST NOT être identifiant, ni être l'attribut que désigne un `unitFrom` ; sinon, la compilation échoue avec une erreur qui cite la classe et l'attribut. Un type de donnée SHALL NOT être une liste, ni une liste avoir pour valeurs des listes.

#### Scenario: Liste de textes
- **WHEN** un modèle déclare l'attribut `{ "name": "tags", "type": "String", "upperBound": -1 }` dans `Station`
- **THEN** la compilation réussit, et le modèle compilé indique que `tags` a plusieurs valeurs, sans limite

#### Scenario: Identifiant à plusieurs valeurs
- **WHEN** un attribut `codes` de borne supérieure -1 a `identifier` à `true`
- **THEN** la compilation échoue avec une erreur qui cite la classe et `codes`

#### Scenario: Unité lue dans une liste
- **WHEN** `unitFrom` cite l'attribut `unites` de `Capteur`, de type `String` et de borne supérieure -1
- **THEN** la compilation échoue avec une erreur qui cite `Capteur` et `unites`

#### Scenario: Erreur en anglais
- **WHEN** l'ouverture d'une application dont le modèle a un identifiant à plusieurs valeurs échoue en anglais
- **THEN** la boîte d'erreur d'ouverture a une ligne en anglais qui cite la classe et l'attribut

### Requirement: Valeurs distinctes
Un attribut SHALL pouvoir déclarer `unique`, faux par défaut : ses valeurs, dans un même objet, doivent alors être distinctes (voir `validation`). Cette clé ne change ni la lecture, ni l'écriture. Le métamodèle SHALL la décrire par l'attribut booléen `unique` d'`Attribute`. Sa contrainte `valeursDistinctesSansListe` (classe `Attribute`, sévérité `WARNING`) SHALL signaler `unique` à `true` sur un attribut dont la borne supérieure est 1 ou absente.

#### Scenario: Valeurs distinctes déclarées
- **WHEN** l'attribut `tags`, de borne supérieure -1, déclare `"unique": true`
- **THEN** la compilation réussit, et le modèle compilé indique que ses valeurs sont distinctes

#### Scenario: Par défaut
- **WHEN** l'attribut `tags` ne déclare pas `unique`
- **THEN** le modèle compilé indique que ses valeurs peuvent se répéter

#### Scenario: Attribut à une valeur
- **WHEN** l'attribut `nom`, sans borne supérieure, a `unique` à `true`
- **THEN** la contrainte `valeursDistinctesSansListe` donne un problème `WARNING` sur cet attribut et sa propriété `unique`, et le modèle se compile

## MODIFIED Requirements

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.14`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.13"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.13` et `0.14`

### Requirement: Bornes cohérentes
La borne supérieure (`upperBound`) d'un attribut ou d'une référence, 1 par défaut, MUST valoir -1 (sans limite) ou au moins 1. La borne inférieure (`lowerBound`), 0 par défaut, MUST être positive ou nulle, et MUST NOT dépasser une borne supérieure limitée. Un attribut de borne inférieure 1 ou plus est obligatoire. Sinon, la compilation échoue avec une erreur qui cite la classe, l'attribut ou la référence, et les bornes.

#### Scenario: Attribut obligatoire
- **WHEN** l'attribut `nom` de `Personne` est déclaré avec `lowerBound` à 1
- **THEN** le modèle compilé indique que `nom` est obligatoire, et que `prenom`, déclaré sans `lowerBound`, ne l'est pas

#### Scenario: Borne inférieure négative
- **WHEN** une référence est déclarée avec `lowerBound` à -1
- **THEN** la compilation échoue avec une erreur qui cite la référence et sa borne inférieure

#### Scenario: Bornes inversées
- **WHEN** une référence est déclarée avec `lowerBound` à 3 et `upperBound` à 2
- **THEN** la compilation échoue avec une erreur qui cite la référence et ses deux bornes

#### Scenario: Borne supérieure nulle
- **WHEN** une référence est déclarée avec `upperBound` à 0
- **THEN** la compilation échoue avec une erreur qui cite la référence et sa borne supérieure

#### Scenario: Attribut de borne inférieure 2
- **WHEN** un attribut est déclaré avec `lowerBound` à 2
- **THEN** la compilation échoue avec une erreur qui cite l'attribut et sa borne inférieure

#### Scenario: Bornes d'une liste de valeurs
- **WHEN** un attribut est déclaré avec `lowerBound` à 2 et `upperBound` à 5
- **THEN** la compilation réussit, et l'attribut est obligatoire

#### Scenario: Attribut de borne supérieure nulle
- **WHEN** un attribut est déclaré avec `upperBound` à 0
- **THEN** la compilation échoue avec une erreur qui cite l'attribut et sa borne supérieure

## REMOVED Requirements

### Requirement: Attributs multivalués refusés
**Reason**: un attribut peut avoir plusieurs valeurs (voir « Attribut à plusieurs valeurs »).
**Migration**: aucune, un modèle qui en déclarait un ne se compilait pas.
