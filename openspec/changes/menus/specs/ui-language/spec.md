# Spec Delta

## MODIFIED Requirements

### Requirement: Menu de la langue
L'entrée `Languages` d'un menu (voir `menus`) SHALL proposer une entrée par langue de `languages`, dans leur ordre, chacune sous son nom (voir « Nom des langues »), la langue courante marquée, et grisée s'il n'y a qu'une langue. La barre par défaut la place dans le sous-menu « Langue » du menu « Affichage ». Une application qui ne s'ouvre pas n'a pas de barre de menus.

#### Scenario: Menu de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans interface
- **THEN** la présentation fournit le menu `Affichage`, le sous-menu `Langue`, et les entrées `Français`, marquée, puis `English`

#### Scenario: Une seule langue
- **WHEN** une application ne déclare que la langue `fr`
- **THEN** le sous-menu `Langue` est grisé, avec la seule entrée `Français`

#### Scenario: Application qui ne s'ouvre pas
- **WHEN** l'ouverture d'une application a échoué
- **THEN** la présentation ne fournit aucune barre de menus

#### Scenario: Langues placées par l'éditeur
- **WHEN** l'éditeur de modèles, dont la barre de menus déclare le menu `Affichage` et son sous-menu `Langue` fait de l'entrée `Languages`, est ouvert en français
- **THEN** la présentation fournit dans ce sous-menu les entrées `Français`, marquée, puis `English`

#### Scenario: Barre sans langues
- **WHEN** une application déclare `window.menu` sans entrée `Languages`
- **THEN** aucune entrée de la barre de menus ne change la langue
