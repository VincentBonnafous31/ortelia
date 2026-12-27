# Spec Delta

## MODIFIED Requirements

### Requirement: Vue vide
Une vue dont le widget est `Empty` SHALL occuper sa place dans la disposition sans rien dessiner : ni texte, ni widget. En mode design, son bandeau SHALL montrer son identifiant, comme celui de toute vue (voir `view-configuration`), pour qu'on la reconnaisse.

#### Scenario: Vue de droite de l'annuaire
- **WHEN** dans un test sans écran, une copie de l'annuaire dont la vue de droite `proprietes` est une vue vide, et non une vue formulaire, dessine une image
- **THEN** aucun texte ni widget n'est présent dans la partie droite de la fenêtre, au-delà de la séparation du split `principal`

#### Scenario: Vue vide en mode design
- **WHEN** dans un test sans écran, cette copie de l'annuaire est en mode design
- **THEN** le texte `proprietes` est dans le bandeau de la partie droite de la fenêtre, rien n'est dessiné dessous, et le bandeau disparaît à la sortie du mode design
