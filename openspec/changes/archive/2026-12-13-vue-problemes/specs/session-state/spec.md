# Spec Delta

## ADDED Requirements

### Requirement: Suivi de la sélection enregistré
L'état de session SHALL contenir, pour chaque arbre dont le widget déclare `followSelection`, désigné par l'identifiant de sa vue, l'état de son bouton de suivi. À l'ouverture, cet état SHALL remplacer la valeur de la clé. Un état enregistré pour une vue qui n'existe plus, qui n'est pas un arbre ou dont l'arbre ne déclare plus `followSelection` SHALL être ignoré, sans erreur ni avertissement. Un arbre sans la clé n'a rien dans l'état de session.

#### Scenario: Suivi désactivé puis rouvert
- **WHEN** dans une copie de l'éditeur, on rend inactif le bouton de suivi de l'arbre, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le bouton de suivi de l'arbre est inactif

#### Scenario: Clé retirée de app.json
- **WHEN** l'état enregistré donne un suivi inactif à la vue `arbre`, et que le widget de cette vue ne déclare plus `followSelection`
- **THEN** l'application s'ouvre sans erreur ni avertissement, et l'arbre n'a pas de bouton de suivi

#### Scenario: Annuaire sans suivi
- **WHEN** l'état de session de l'annuaire, dont l'arbre ne déclare pas `followSelection`, est calculé
- **THEN** il ne contient rien pour la vue `arbre`
