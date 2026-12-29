## ADDED Requirements

### Requirement: Boutons d'un arbre
Pour un arbre, et lui seul, la configuration SHALL proposer une case par bouton de son bandeau : `Tout déplier`, `Tout replier` et `Suivre la sélection`, cochées d'après son widget. Appliquer SHALL écrire les cases changées, et elles seules : cocher met la clé à `true`, décocher la retire. `Suivre la sélection` SHALL être grisée et décochée, avec sa raison, quand la sélection choisie ne fait rien recevoir à l'arbre ; si elle le fait de nouveau, la case SHALL retrouver son état.

#### Scenario: Boutons cochés
- **WHEN** on coche les trois cases dans la configuration de l'arbre de l'annuaire, et qu'on applique
- **THEN** son widget a `expandAll`, `collapseAll` et `followSelection` à `true`, et l'arbre a les trois boutons

#### Scenario: Bouton décoché
- **WHEN** l'arbre déclare `"followSelection": false`, qu'on décoche `Suivre la sélection` et qu'on applique
- **THEN** le widget n'a plus la clé `followSelection`

#### Scenario: Case remise
- **WHEN** on coche `Tout déplier`, puis qu'on le décoche
- **THEN** la configuration n'a plus de réglage en cours, et Appliquer est grisé

#### Scenario: Sélection à part
- **WHEN** l'arbre suit la sélection, qu'on met sa sélection à part, puis qu'on la partage de nouveau
- **THEN** la case du suivi est grisée et décochée avec sa raison, puis active et cochée

#### Scenario: Autre genre
- **WHEN** la configuration d'une table ou d'un formulaire est montrée
- **THEN** elle ne propose aucune de ces cases

#### Scenario: Case dessinée
- **WHEN** dans un test sans écran, on clique sur la case `Tout déplier` de la configuration de l'arbre
- **THEN** l'interface émet la demande de cocher ce bouton
