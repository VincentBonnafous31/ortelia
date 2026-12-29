## ADDED Requirements

### Requirement: Enfant limité à une classe
Un enfant déclaré avec `class` SHALL ne donner que les objets de cette classe, ou de ses sous-classes, parmi ceux qu'il atteint.

#### Scenario: Textes sans les libellés d'éléments
- **WHEN** l'arbre de `Labels` du jeu déclare l'enfant `{ "path": "items", "class": "TextLabel" }`, et que la liste contient un `ElementLabel` entre deux `TextLabel`
- **THEN** les enfants de la ligne sont les deux `TextLabel`, dans l'ordre de la liste
