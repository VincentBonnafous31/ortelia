## MODIFIED Requirements

### Requirement: Version du format des fichiers de modèle
La valeur de `formatVersion` d'un fichier de modèle MUST être `0.11`. Une autre version MUST être refusée, avec une erreur qui cite le fichier, la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Version inconnue
- **WHEN** un fichier de modèle déclare `"formatVersion": "0.10"`
- **THEN** la lecture échoue avec une erreur qui cite le fichier, `0.10` et `0.11`

## ADDED Requirements

### Requirement: Unité d'un type de donnée
Un type de donnée SHALL pouvoir déclarer une unité (`unit`). Un attribut de ce type SHALL avoir cette unité, sauf s'il déclare la sienne.

#### Scenario: Unité héritée du type
- **WHEN** le type `Temperature`, de type de base `Float`, déclare l'unité `degC`, et que l'attribut `mini` est de ce type, sans unité
- **THEN** l'unité de `mini` est `degC`

#### Scenario: Unité propre à l'attribut
- **WHEN** l'attribut `maxi`, de ce type, déclare l'unité `K`
- **THEN** son unité est `K`
