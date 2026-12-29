## ADDED Requirements

### Requirement: Lignes de l'arbre dans la hauteur de la vue
Les lignes d'un arbre SHALL défiler dans la hauteur de sa vue, si basse soit-elle : toute ligne peut être montrée entière, dès que la vue a la place d'une ligne sous son bandeau.

#### Scenario: Arbre bas
- **WHEN** dans un test sans écran, une fenêtre de 170 points de haut montre l'arbre d'un annuaire de 50 personnes, qui suit la sélection, et qu'il reçoit la cinquantième personne
- **THEN** la ligne de la cinquantième personne est dans la zone visible de l'arbre
