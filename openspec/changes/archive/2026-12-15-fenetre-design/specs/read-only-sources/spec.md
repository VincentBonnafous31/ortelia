## MODIFIED Requirements

### Requirement: Source en lecture seule
Une source déclarée avec `"readOnly": true` dans `app.json` SHALL être lue comme les autres sources, et ses objets désignés par les références non contenantes comme les autres objets. Elle SHALL NOT être écrite, ni comptée parmi les sources modifiées. Sans clé `readOnly`, une source n'est pas en lecture seule.

#### Scenario: Types de base de l'éditeur
- **WHEN** on ouvre l'éditeur de modèles
- **THEN** la source `types-de-base` est chargée, en lecture seule, avec six objets `BaseType`, et la source `modele` ne l'est pas

#### Scenario: Jamais écrite
- **WHEN** sur une copie de `examples`, on modifie le modèle dans l'éditeur, puis enregistre
- **THEN** seul le fichier de modèle est écrit, et `base-types.json` est inchangé (sa date de modification n'a pas changé)
