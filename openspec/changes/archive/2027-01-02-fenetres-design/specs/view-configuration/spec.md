# view-configuration Specification Delta

## MODIFIED Requirements

### Requirement: Bandeau d'une vue
En mode design, chaque vue d'une fenêtre de l'application SHALL avoir en haut un bandeau qui montre son identifiant et un bouton qui passe de la vue réelle à sa configuration, et retour. Hors du mode design, une vue MUST NOT avoir de bandeau.

#### Scenario: Entrée et sortie du mode design
- **WHEN** l'annuaire entre en mode design, puis en sort
- **THEN** les vues `arbre`, `personnes` et `proprietes` ont un bandeau à leur nom, montrent leur contenu, puis n'ont plus de bandeau

#### Scenario: Vue retournée
- **WHEN** on clique sur le bouton du bandeau de `personnes`
- **THEN** la configuration de `personnes` est dessinée à la place de la table, et les deux autres vues ne changent pas

### Requirement: Sélection partagée
Pour une table, un arbre ou un formulaire, la configuration SHALL proposer une sélection à part, puis un groupe par canal que d'autres vues utilisent, nommé par ces vues, puis chaque autre vue sans canal avec qui la partager, dans toutes les fenêtres de l'application. Une table des problèmes sans canal SHALL NOT être proposée, ni, pour un formulaire, un autre formulaire sans canal.

#### Scenario: Groupe de l'annuaire
- **WHEN** `personnes` montre sa configuration dans l'annuaire
- **THEN** la sélection propose `À part` et `Partagée avec arbre, proprietes`, qui est choisie

#### Scenario: Deux formulaires
- **WHEN** la fenêtre n'a que deux formulaires sans canal
- **THEN** la sélection de chacun ne propose que `À part`

#### Scenario: Vue d'une autre fenêtre
- **WHEN** la fenêtre principale a la table `personnes`, sans canal, qu'une fenêtre secondaire a une vue vide, et qu'on applique à celle-ci un formulaire dont la sélection est partagée avec `personnes`
- **THEN** la configuration déclare le canal `selection`, que la table envoie et reçoit, et que le formulaire reçoit

### Requirement: Appliquer impossible
Appliquer SHALL être grisé, avec sa raison, quand un réglage est refusé, que l'aperçu n'est pas à jour, qu'une boîte de l'application ou de la fenêtre de design attend une réponse, ou qu'une saisie de l'application n'est pas appliquée. Il SHALL être grisé sans raison quand rien ne change.

#### Scenario: Aperçu figé
- **WHEN** le modèle édité a une erreur, et que `personnes` montre sa configuration
- **THEN** Appliquer est grisé, la raison dit que l'aperçu n'est pas à jour, et les réglages en cours sont gardés

#### Scenario: Rien de changé
- **WHEN** on ouvre la configuration de `personnes` sans rien changer
- **THEN** Appliquer est grisé
