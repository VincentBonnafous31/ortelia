# Spec Delta

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.33`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.32"`
- **THEN** la lecture échoue avec une erreur qui cite `0.32` et `0.33`

## ADDED Requirements

### Requirement: Action de synchronisation des libellés
Une action `SyncLabels` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `ToggleDesign` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle est une action de la fenêtre : elle ne dépend d'aucune sélection.

#### Scenario: Action déclarée
- **WHEN** `app.json` déclare `{ "_type_": "SyncLabels", "id": "synchroniser" }`
- **THEN** la vérification réussit, et l'action `synchroniser` est de genre `SyncLabels`

#### Scenario: Clé en trop
- **WHEN** cette action déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Bandeau d'un contenu en table déclaré
Un widget `ContentTable` SHALL accepter une liste facultative `toolbar` d'entrées de menu, vérifiées comme celles du bandeau d'une table, mais qui MUST ne citer que des actions de la fenêtre. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite l'action.

#### Scenario: Action de la fenêtre
- **WHEN** un champ `ContentTable` déclare `"toolbar": [{ "_type_": "Item", "action": "synchroniser" }]`, une action `SyncLabels`
- **THEN** la vérification réussit

#### Scenario: Action qui dépend d'une sélection
- **WHEN** ce bandeau cite une action `Create`
- **THEN** la vérification échoue avec une erreur qui cite cette action
