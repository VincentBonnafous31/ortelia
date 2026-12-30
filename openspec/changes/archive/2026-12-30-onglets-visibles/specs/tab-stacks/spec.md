## ADDED Requirements

### Requirement: Contour des titres d'une pile
Les titres d'une pile SHALL être dessinés comme ceux d'un formulaire (voir « Contour des titres » de `form-tabs`) : leur ligne va d'un bord à l'autre de la pile, et s'interrompt sous le titre courant.

#### Scenario: Pile de deux vues
- **WHEN** dans un test sans écran, une pile montre la seconde de ses deux vues
- **THEN** la ligne va du bord gauche de la pile au bord gauche du second titre, puis de son bord droit au bord droit de la pile

#### Scenario: Autre onglet choisi
- **WHEN** dans un test sans écran, on clique sur le titre de la première vue
- **THEN** la ligne s'interrompt sous ce titre, et passe sous le second
