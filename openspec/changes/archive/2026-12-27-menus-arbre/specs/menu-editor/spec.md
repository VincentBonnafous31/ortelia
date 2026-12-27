# menu-editor Specification

## Purpose

Éditer en arbre, dans la fenêtre de design, les menus d'une application : barre de la fenêtre, bandeau d'une table et menus contextuels, en partant au besoin d'une copie de la barre par défaut.

## ADDED Requirements

### Requirement: Barre de la fenêtre en arbre
Le formulaire de la fenêtre SHALL montrer sa barre de menus en contenu en arbre (voir `content-tree`) : un nœud par entrée, sous chaque menu ses entrées, à toute profondeur, chacune avec une icône et un libellé qui dit son genre et ce qu'elle désigne.

#### Scenario: Barre déclarée
- **WHEN** l'annuaire en mode design déclare une barre au menu de texte `menu-fichier`, qui contient l'entrée de l'action `quitter`, et que l'on sélectionne la fenêtre
- **THEN** l'arbre montre `Menu : menu-fichier`, et sous lui `Entrée : quitter`

#### Scenario: Entrée glissée dans un autre menu
- **WHEN** l'on dépose une entrée sur un autre menu de la barre, puis que l'on applique
- **THEN** elle est la dernière entrée de ce menu dans la configuration, avec la même action

### Requirement: Menus d'une vue en arbre
Le formulaire d'une vue SHALL montrer son widget par le formulaire complet de sa classe, sous la liste de son genre. Celui d'une table SHALL avoir les onglets « Données », « Bandeau » et « Menu contextuel », celui d'un arbre « Données » et « Menu contextuel » ; un bandeau et un menu contextuel SHALL s'y montrer en contenu en arbre.

#### Scenario: Bandeau de la table
- **WHEN** l'on sélectionne la vue `personnes` de l'annuaire en mode design, puis l'onglet « Bandeau »
- **THEN** l'arbre montre `Entrée : ajouter-personne` puis `Entrée : supprimer-personne`

#### Scenario: Sous-menu ajouté au bandeau
- **WHEN** l'on ajoute un menu à ce bandeau, avec un texte, que l'on y dépose l'entrée `supprimer-personne` et que l'on applique
- **THEN** le bandeau de la table, dans la fenêtre principale, a un bouton déroulant avec cette action

#### Scenario: Problème d'une entrée montré
- **WHEN** une entrée du menu contextuel n'a pas d'action, et que l'on clique sur son problème
- **THEN** le formulaire de la vue montre l'onglet « Menu contextuel », ce nœud sélectionné

### Requirement: Barre par défaut écrite
Au-dessus de l'arbre de la barre, un bouton « Barre par défaut » SHALL écrire dans la configuration, en une transaction, la barre qu'Ortelia montre sans `window.menu` (voir `menus`) : les mêmes menus et les mêmes entrées, dans le même ordre. L'effet SHALL être immédiat, sans Appliquer. Chaque menu SHALL recevoir un texte, dans chaque langue de l'application.

#### Scenario: Barre de l'annuaire
- **WHEN** l'on clique sur ce bouton dans l'annuaire en mode design, en français
- **THEN** la configuration a les actions `enregistrer` (Ctrl+S), `quitter` et `mode-design` (Ctrl+Maj+D), les textes `menu-fichier`, `menu-affichage` et `menu-langue` en français et en anglais, et une barre qui les cite, sans erreur ni avertissement

#### Scenario: Barre inchangée
- **WHEN** la barre par défaut vient d'être écrite
- **THEN** la fenêtre principale montre les mêmes menus, libellés, raccourcis et états qu'avant, en français comme en anglais

### Requirement: Actions de la barre par défaut
Une entrée de la barre écrite SHALL citer une action de la configuration du même genre, d'abord celle qui a le raccourci de l'entrée par défaut ; si l'action citée n'a pas de raccourci, elle SHALL recevoir celui-là, et si elle en a un autre, elle SHALL le garder. Sans action de ce genre, une SHALL être créée, sans libellé, avec le raccourci de l'entrée par défaut.

#### Scenario: Raccourci par défaut gardé
- **WHEN** la configuration a une action `SaveAll` sans raccourci, seule de son genre
- **THEN** l'entrée la cite, et elle reçoit Ctrl+S

#### Scenario: Autre raccourci déclaré
- **WHEN** la seule action `SaveAll` de la configuration a le raccourci F4
- **THEN** l'entrée la cite, avec F4

#### Scenario: Action déjà déclarée
- **WHEN** la configuration a déjà une action `Quit` d'identifiant `fermer`
- **THEN** l'entrée la cite, et aucune autre action `Quit` n'est créée

#### Scenario: Identifiant déjà pris
- **WHEN** une action `Delete` a l'identifiant `quitter`
- **THEN** l'action créée s'appelle `quitter-2`

### Requirement: Bouton de la barre par défaut
Le bouton SHALL être désactivé quand la barre a déjà une entrée, quand le formulaire a des modifications non appliquées et pour une source en lecture seule. Il SHALL dire en infobulle ce qu'il écrit.

#### Scenario: Barre déjà déclarée
- **WHEN** la barre a un menu
- **THEN** le bouton est désactivé

#### Scenario: Modifications non appliquées
- **WHEN** l'on a changé le titre de la fenêtre sans appliquer
- **THEN** le bouton est désactivé, et redevient actif après Appliquer ou Annuler

#### Scenario: Clic sur le bouton
- **WHEN** dans un test sans écran, on clique sur « Barre par défaut »
- **THEN** l'interface émet l'intention d'écrire la barre
