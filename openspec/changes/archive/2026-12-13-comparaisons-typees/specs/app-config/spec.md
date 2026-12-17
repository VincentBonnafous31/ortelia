# Spec Delta

## MODIFIED Requirements

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.22`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.21"`
- **THEN** la lecture échoue avec une erreur qui cite `0.21` et `0.22`
