# Spec Delta

## ADDED Requirements

### Requirement: Créateurs dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `creators`, liste de créateurs (`id`, `label`, `target` et `class` obligatoires, `presentations` facultative), et la clé facultative `creator` d'un descripteur de propriété.

#### Scenario: Créateur dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition d'un créateur a les clés obligatoires `id`, `label`, `target` et `class`, et la clé facultative `presentations`
