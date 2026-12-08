# Spec Delta

## MODIFIED Requirements

### Requirement: Bandeau de la table
Une table dont le widget déclare `toolbar` SHALL montrer, sur la ligne de son filtre et avant lui, ses entrées dans l'ordre de `toolbar` (voir `menus`) : un bouton par entrée `Item`, avec le libellé de son action dans la langue courante, un trait vertical par `Separator`, un bouton déroulant par `Menu`. Un bouton SHALL être grisé quand son action ne s'applique pas. Une table sans `toolbar` SHALL NOT avoir de bouton.

#### Scenario: Bandeau de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans sélection
- **THEN** la table `personnes` montre les boutons `Ajouter une personne`, actif, puis `Supprimer`, grisé

#### Scenario: Bouton actif après une sélection
- **WHEN** on clique sur la ligne de `Dupont` dans la table `personnes`
- **THEN** le bouton `Supprimer` est actif

### Requirement: Menu contextuel
Un clic droit dans une table ou un arbre dont le widget déclare `contextMenu` SHALL ouvrir un menu qui montre, dans l'ordre de `contextMenu`, les seules entrées dont l'action s'applique à la sélection, avec leur libellé dans la langue courante, ses sous-menus et ses séparateurs élagués (voir `menus`). Si aucune ne s'applique, ou si le widget ne déclare pas `contextMenu`, aucun menu ne s'ouvre.

#### Scenario: Menu de l'annuaire dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Annuaire` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Ajouter une personne`

#### Scenario: Menu d'une personne dans l'arbre
- **WHEN** on fait un clic droit sur la ligne `Dupont` de l'arbre
- **THEN** un menu s'ouvre avec la seule entrée `Supprimer`

#### Scenario: Pas de menu sur la racine
- **WHEN** on fait un clic droit sur la ligne `Racine` de l'arbre
- **THEN** aucun menu ne s'ouvre

### Requirement: Raccourci d'une action
Le raccourci d'une action `Create` ou `Delete` SHALL la déclencher quand une table ou un arbre qui la propose, dans une entrée de son bandeau ou de son menu contextuel, sous-menus compris, a le focus, et que l'action s'applique. Dans tout autre cas, et en particulier quand le focus est dans un champ de saisie, ce raccourci SHALL NOT déclencher d'action.

#### Scenario: Suppr dans la table
- **WHEN** on clique sur la ligne de `Dupont` dans la table, puis qu'on presse Suppr
- **THEN** la boîte de confirmation de la suppression de `Dupont` est ouverte

#### Scenario: Suppr dans un champ du formulaire
- **WHEN** le formulaire montre `Dupont`, que le champ `Nom` a le focus, et qu'on presse Suppr
- **THEN** aucune boîte de confirmation n'est ouverte

#### Scenario: Action qui ne s'applique pas
- **WHEN** on clique sur la ligne `Racine` de l'arbre, puis qu'on presse Ctrl+N
- **THEN** le document n'a pas changé

#### Scenario: Action d'un sous-menu
- **WHEN** dans l'éditeur de modèles, dont l'action `nouvel-attribut` déclare le raccourci `Ctrl+Shift+A` et est rangée dans le sous-menu `Nouveau` du menu contextuel de l'arbre, on clique sur la ligne de la classe `Personne`, puis qu'on presse Ctrl+Maj+A
- **THEN** la classe `Personne` a un attribut de plus

### Requirement: Raccourci montré
Le raccourci d'une action SHALL être montré, dans la langue courante (voir `ui-texts`), à droite de son entrée dans la barre de menus et dans le menu contextuel, et dans l'infobulle de son bouton dans le bandeau.

#### Scenario: Menu de la table en français
- **WHEN** on fait un clic droit sur la ligne de `Dupont` dans la table
- **THEN** le menu a les entrées `Ajouter une personne`, de raccourci `Ctrl+N`, et `Supprimer`, de raccourci `Suppr`

#### Scenario: Barre de menus en français
- **WHEN** l'annuaire est ouvert en français
- **THEN** l'entrée `Enregistrer` du menu `Fichier` a pour raccourci `Ctrl+S`

### Requirement: Interactions des actions traduites en intentions
L'interface SHALL traduire un clic sur un bouton du bandeau, un choix dans le menu contextuel, dans un bouton déroulant ou dans un sous-menu, ou un raccourci, en demande de l'action pour sa vue, un choix dans la barre de menus en demande de l'action de la fenêtre, un clic droit sur une ligne en demande de clic droit sur cette ligne, et les boutons de la boîte de confirmation en réponses. Elle SHALL NOT créer ni supprimer d'objet elle-même.

#### Scenario: Bouton du bandeau
- **WHEN** dans un test sans écran, on clique sur le bouton `Ajouter une personne` du bandeau de la table
- **THEN** l'interface émet une demande de l'action `ajouter-personne` pour la vue `personnes`

#### Scenario: Clic droit dans l'arbre
- **WHEN** dans un test sans écran, on fait un clic droit sur la ligne `Annuaire` de l'arbre
- **THEN** l'interface émet une demande de clic droit sur la deuxième ligne de l'arbre

### Requirement: Objet d'une source simple non supprimable
Une action `Delete` SHALL NOT s'appliquer quand la sélection contient l'objet d'une source dont la cible est une référence simple : comme la racine, cet objet porte tout le fichier de la source, qui ne peut pas être vide.

#### Scenario: Modèle de l'éditeur
- **WHEN** l'arbre de l'éditeur propose une action `Delete` sans `class`, et que le nœud `Modèle`, objet de la source `modele` de cible `/model`, est sélectionné
- **THEN** l'action ne s'applique pas, et le menu contextuel de la ligne propose seulement le sous-menu `Nouveau`, avec la seule entrée `Nouveau package`

## ADDED Requirements

### Requirement: Actions de la fenêtre
Une action `SaveAll` SHALL enregistrer les sources modifiées, comme Enregistrer (voir `data-saving`), et s'appliquer quand l'application a des modifications non enregistrées. Une action `Quit` SHALL émettre la demande de fermeture (voir `unsaved-changes`) et toujours s'appliquer. Elles ne dépendent d'aucune sélection, et SHALL se comporter de même, citées dans la barre de menus, un bandeau ou un menu contextuel.

#### Scenario: Enregistrer depuis un menu contextuel
- **WHEN** une application cite l'action `SaveAll` dans le menu contextuel de la table `personnes`, que le prénom de `Dupont` est modifié et appliqué, puis qu'on choisit cette entrée
- **THEN** l'application n'a plus de modification non enregistrée

#### Scenario: Rien à enregistrer
- **WHEN** la même application est ouverte sans modification, et qu'on fait un clic droit sur la ligne de `Dupont`
- **THEN** le menu contextuel ne montre pas l'entrée de l'action `SaveAll`

### Requirement: Raccourci d'une action de la fenêtre
Le raccourci d'une action `SaveAll` ou `Quit` citée par au moins une entrée SHALL la déclencher, quel que soit le widget qui a le focus, champ de saisie compris, quand elle s'applique et qu'aucune boîte n'est ouverte.

#### Scenario: Ctrl+S dans un champ
- **WHEN** dans un test sans écran de l'annuaire, le prénom de `Dupont` est modifié et appliqué, que le champ `Nom` a le focus, et qu'on tape Ctrl+S
- **THEN** l'interface émet l'intention Enregistrer

#### Scenario: Raccourci de Quitter
- **WHEN** une application déclare l'action `Quit` avec le raccourci `Ctrl+Q`, citée dans son menu `Fichier`, et qu'on tape Ctrl+Q
- **THEN** la demande de fermeture est émise

#### Scenario: Action citée nulle part
- **WHEN** une application déclare l'action `Quit` avec le raccourci `Ctrl+Q`, sans aucune entrée qui la cite, et qu'on tape Ctrl+Q
- **THEN** rien ne se passe
