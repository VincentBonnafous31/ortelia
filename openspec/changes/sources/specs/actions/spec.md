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
- **WHEN** dans un test sans écran de l'éditeur de modèles, on tape Ctrl+O
- **THEN** l'interface émet l'intention de l'action `ouvrir-modele`

## ADDED Requirements

### Requirement: Actions de source de la fenêtre
Une action de source qui nomme sa source (clé `source`) SHALL être une action de la fenêtre : elle agit sur cette source, s'applique selon son état (voir `data-sources`), ne dépend d'aucune sélection, et se comporte de même citée dans la barre de menus, un bandeau ou un menu contextuel.

#### Scenario: Recharger depuis la barre
- **WHEN** l'éditeur de modèles est ouvert, et qu'on choisit « Fichier > Recharger le modèle »
- **THEN** le modèle est relu depuis son fichier, quelle que soit la sélection de l'arbre

### Requirement: Actions de source citées par un widget
Une action de source sans clé `source`, citée par le bandeau ou le menu contextuel d'un widget, SHALL agir sur la source déduite de la sélection de ce widget (voir `data-sources`), et son raccourci SHALL agir quand ce widget a le focus, comme celui d'une action `Create` ou `Delete`.

#### Scenario: Recharger depuis le menu de la table
- **WHEN** une copie de l'annuaire cite dans le menu contextuel de sa table une action `ReloadSource` sans `source`, que le prénom de `Dupont` est modifié et appliqué, qu'on fait un clic droit sur `Dupont`, choisit cette entrée, puis Ne pas enregistrer
- **THEN** `Dupont` a de nouveau son prénom du fichier
