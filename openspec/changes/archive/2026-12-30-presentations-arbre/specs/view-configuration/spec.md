## MODIFIED Requirements

### Requirement: Canal d'une sélection partagée
La vue SHALL recevoir le canal du groupe choisi et, si c'est une table ou un arbre, y envoyer sa sélection ; une table des problèmes ne fait qu'envoyer, et un formulaire que recevoir, sauf s'il déclare déjà un canal d'envoi : il envoie alors sur le canal choisi. Avec une vue sans canal, un canal SHALL être déclaré, `selection`, avec un numéro si ce nom est pris, et les deux vues SHALL le partager de la même façon. À part, la vue n'a aucun canal, et un arbre perd son suivi de la sélection. Un canal que plus aucune vue n'utilise à cause de ce geste SHALL être retiré. Les autres canaux et vues MUST NOT changer.

#### Scenario: Canal créé
- **WHEN** la fenêtre a un arbre `arbre` et une vue vide, sans canal, et qu'on applique à celle-ci une table dont la sélection est partagée avec lui
- **THEN** la configuration déclare le canal `selection`, que l'arbre et la table envoient et reçoivent

#### Scenario: Formulaire partagé
- **WHEN** la fenêtre a une table et un formulaire sans canal, et que l'on partage la sélection de la table avec ce formulaire
- **THEN** la table envoie et reçoit le canal `selection`, et le formulaire le reçoit sans rien envoyer

#### Scenario: Formulaire qui envoie
- **WHEN** un formulaire envoie et reçoit le canal `personne`, et que l'on applique un nouvel identifiant, puis la sélection d'une vue du canal `autre`
- **THEN** il envoie et reçoit `personne` après le premier geste, `autre` après le second

#### Scenario: Canal retiré
- **WHEN** seules deux tables partagent le canal `selection`, et qu'on met l'une à part, puis l'autre
- **THEN** le canal est gardé après la première, et retiré après la seconde

#### Scenario: Arbre à part
- **WHEN** un arbre déclare `followSelection`, et qu'on met sa sélection à part
- **THEN** il n'a plus de `followSelection`, et la configuration est sans erreur
