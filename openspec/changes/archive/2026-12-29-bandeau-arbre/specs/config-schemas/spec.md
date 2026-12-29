## MODIFIED Requirements

### Requirement: Document d'une table et suivi de la sélection dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `document` du widget `Table`, un texte, et trois clés facultatives du widget `Tree`, des booléens : `followSelection`, `expandAll` et `collapseAll`. Il MUST NOT décrire ces clés pour les autres widgets.

#### Scenario: Clés dans le schéma
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** la définition du widget `Table` a la clé facultative `document`, celle du widget `Tree` les clés facultatives `followSelection`, `expandAll` et `collapseAll`, et celle du widget `Form` n'a aucune des quatre
