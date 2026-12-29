## ADDED Requirements

### Requirement: Boutons de dépliage d'un arbre
Le widget `Tree` SHALL accepter deux clés facultatives, `expandAll` et `collapseAll`, des booléens à `false` par défaut : à `true`, l'arbre a le bouton qui déplie tout, ou celui qui replie tout (voir `tree-view`). Les autres widgets MUST NOT avoir ces clés.

#### Scenario: Deux boutons déclarés
- **WHEN** le widget arbre de la vue `arbre` déclare `"expandAll": true` et `"collapseAll": true`
- **THEN** la vérification réussit, et l'arbre a les deux boutons

#### Scenario: Dépliage sur une table
- **WHEN** le widget table de la vue `personnes` déclare `"expandAll": true`
- **THEN** la lecture échoue avec une erreur qui cite `expandAll`

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.48`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.47"`
- **THEN** la lecture échoue avec une erreur qui cite `0.47` et `0.48`
