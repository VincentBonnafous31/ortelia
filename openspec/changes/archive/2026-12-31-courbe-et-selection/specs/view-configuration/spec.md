## ADDED Requirements

### Requirement: Sélection d'une courbe partagée
Une courbe SHALL partager sa sélection comme une table : elle reçoit le canal du groupe choisi et y envoie sa sélection (voir « Canal d'une sélection partagée »). À part, elle n'a aucun canal et perd son suivi de la sélection.

#### Scenario: Courbe partagée
- **WHEN** on applique à une vue vide une courbe dont la sélection est partagée avec l'arbre
- **THEN** la courbe envoie et reçoit le canal de l'arbre

### Requirement: Suivi d'une courbe dans sa configuration
Pour une courbe, la configuration SHALL proposer dans le groupe `Bandeau` la case `Suivre la sélection`, avec les règles de celle d'un arbre. Changer le genre d'une courbe qui la déclare SHALL annoncer qu'elle est supprimée.

#### Scenario: Suivi coché
- **WHEN** on coche `Suivre la sélection` dans la configuration d'une courbe qui reçoit un canal, et qu'on applique
- **THEN** son widget a `followSelection` à `true`, et la courbe a le bouton, actif
