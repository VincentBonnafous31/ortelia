# unit-field Specification

## Purpose

Choisir une unité du catalogue dans une liste, pour un attribut dont la valeur est le nom d'une unité.

## Requirements

### Requirement: Liste des unités
Un `UnitField` SHALL proposer les unités du catalogue, celles de l'application comprises, groupées sous le libellé de leur grandeur dans la langue courante, chacune par son symbole. En choisir une SHALL donner son nom à l'attribut. L'entrée vide SHALL retirer la valeur.

#### Scenario: Unité choisie
- **WHEN** on choisit `°C` sous `Température` dans le `UnitField` de l'attribut `unite`, et que l'on applique
- **THEN** la valeur enregistrée est `degC`

#### Scenario: Unité de l'application
- **WHEN** l'application déclare la grandeur `pression` avec l'unité `hPa`
- **THEN** la liste se termine par le groupe `pression`, avec `hPa`

### Requirement: Unité hors de la liste
Une valeur que le catalogue ne connaît pas SHALL s'afficher telle qu'elle est écrite, sans être proposée, et SHALL rester tant que l'utilisateur ne choisit rien.

#### Scenario: Unité inconnue montrée
- **WHEN** l'attribut vaut `hPa`, que le catalogue n'a pas
- **THEN** le champ montre `hPa`, et appliquer un autre champ ne change pas cette valeur

### Requirement: Dessin de la liste des unités
L'interface SHALL dessiner le `UnitField` comme une liste déroulante, où un titre qui ne se choisit pas précède les unités de chaque grandeur.

#### Scenario: Liste ouverte
- **WHEN** on ouvre la liste
- **THEN** elle montre `Température`, puis `K`, `°C` et `°F`
