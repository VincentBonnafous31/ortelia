## MODIFIED Requirements

### Requirement: Raccourci d'une action de la fenêtre
Le raccourci d'une action de la fenêtre (`SaveAll`, `Quit`, ou une action de source qui nomme sa source) citée par au moins une entrée SHALL la déclencher, quel que soit le widget qui a le focus, champ de saisie compris, quand elle s'applique et qu'aucune boîte ni aucune demande de fichier n'est ouverte.

#### Scenario: Ctrl+S dans un champ
- **WHEN** dans un test sans écran de l'annuaire, le prénom de `Dupont` est modifié et appliqué, que le champ `Nom` a le focus, et qu'on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer

#### Scenario: Raccourci de Quitter
- **WHEN** une application déclare l'action `Quit` avec le raccourci `Ctrl+Q`, citée dans son menu `Fichier`, et qu'on tape Ctrl+Q
- **THEN** la demande de fermeture est émise

#### Scenario: Action citée nulle part
- **WHEN** une application déclare l'action `Quit` avec le raccourci `Ctrl+Q`, sans aucune entrée qui la cite, et qu'on tape Ctrl+Q
- **THEN** rien ne se passe

#### Scenario: Ctrl+O dans l'éditeur
- **WHEN** dans un test sans écran de l'éditeur d'essai, on tape Ctrl+O
- **THEN** l'interface émet l'intention de l'action `ouvrir-modele`

### Requirement: Actions de source de la fenêtre
Une action de source qui nomme sa source (clé `source`) SHALL être une action de la fenêtre : elle agit sur cette source, s'applique selon son état (voir `data-sources`), ne dépend d'aucune sélection, et se comporte de même citée dans la barre de menus, un bandeau ou un menu contextuel.

#### Scenario: Recharger depuis la barre
- **WHEN** l'éditeur d'essai est ouvert, et qu'on choisit « Fichier > Recharger le modèle »
- **THEN** le modèle est relu depuis son fichier, quelle que soit la sélection de l'arbre
