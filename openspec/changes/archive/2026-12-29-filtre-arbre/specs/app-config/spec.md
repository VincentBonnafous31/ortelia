## ADDED Requirements

### Requirement: Filtre déclaré d'un arbre
Le widget `Tree` SHALL accepter la clé facultative `filter`, un booléen à `false` par défaut : à `true`, l'arbre a un filtre de texte (voir `tree-view`).

#### Scenario: Filtre déclaré
- **WHEN** le widget arbre de la vue `arbre` déclare `"filter": true`
- **THEN** la vérification réussit, et l'arbre a un filtre ; sans la clé, il n'en a pas

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.49`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.48"`
- **THEN** la lecture échoue avec une erreur qui cite `0.48` et `0.49`
