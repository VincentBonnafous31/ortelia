## MODIFIED Requirements

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.13`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.12"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.12` et `0.13`

## ADDED Requirements

### Requirement: Coordonnée géographique
Un type de donnée SHALL pouvoir déclarer `coordinate`, qui vaut `latitude` ou `longitude`. Son type de base MUST être `Float`, et l'unité de chaque attribut de ce type, déclarée par le type ou par l'attribut, MUST être `deg` ou `rad`. Une erreur MUST citer le type, ou la classe et l'attribut.

#### Scenario: Latitude
- **WHEN** le type `Latitude`, de base `Float`, déclare `"unit": "deg"` et `"coordinate": "latitude"`, et que l'attribut `latitude` de `Station` est de ce type
- **THEN** le modèle compilé donne pour cet attribut une latitude en `deg`

#### Scenario: Type de base refusé
- **WHEN** un type de base `String` déclare `"coordinate": "latitude"`
- **THEN** la compilation échoue avec une erreur qui cite ce type

#### Scenario: Unité refusée
- **WHEN** un type `Latitude` déclare l'unité `m`
- **THEN** la compilation échoue avec une erreur qui cite `Latitude`

#### Scenario: Attribut sans unité
- **WHEN** ni le type `Latitude` ni l'attribut `latitude` de `Station` ne déclarent d'unité
- **THEN** la compilation échoue avec une erreur qui cite `Station` et `latitude`
