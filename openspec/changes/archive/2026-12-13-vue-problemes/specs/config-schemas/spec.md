# Spec Delta

## ADDED Requirements

### Requirement: Document d'une table et suivi de la sélection dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `document` du widget `Table`, un texte, et la clé facultative `followSelection` du widget `Tree`, un booléen. Il MUST NOT décrire ces clés pour les autres widgets.

#### Scenario: Clés dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition du widget `Table` a la clé facultative `document`, celle du widget `Tree` la clé facultative `followSelection`, et celle du widget `Form` n'a aucune des deux
