## ADDED Requirements

### Requirement: Visibilité des éléments d'un formulaire dans le schéma
Le schéma de `app.json` SHALL décrire la clé facultative `visible` d'un champ, d'un groupe, d'un séparateur et d'un texte fixe, une condition décrite comme celles des règles d'icône.

#### Scenario: Clé `visible` des quatre éléments
- **WHEN** on lit `schemas/app.schema.json`
- **THEN** les éléments `Field`, `Group`, `Separator` et `Text` d'un formulaire y ont chacun une clé facultative `visible`, une condition dont `_type_` vaut `Compare`, `IsSet`, `CompareAttributes`, `InstanceOf`, `Unique`, `Cycle`, `And`, `Or` ou `Not`
