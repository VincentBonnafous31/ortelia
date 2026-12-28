# menus Specification

## Purpose

Donner aux menus d'une application (barre de menus, bandeau d'une table, menus contextuels) une structure déclarée dans `app.json` : entrées qui citent des actions, séparateurs, sous-menus à toute profondeur et liste des langues, grisées ou masquées selon l'applicabilité des actions.

## Requirements

### Requirement: Barre de menus déclarée
Quand `window.menu` est déclaré, la barre de menus SHALL montrer un menu par `Menu` de `window.menu`, dans leur ordre, chacun sous son libellé dans la langue courante, avec ses entrées dans l'ordre de `entries`. Les menus du premier niveau ne sont jamais grisés.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** l'éditeur de modèles est ouvert en français, sans interface
- **THEN** la présentation fournit les menus `Fichier` puis `Affichage`, et le menu `Fichier` a les entrées `Enregistrer`, un séparateur, puis `Quitter`

### Requirement: Barre de menus par défaut
Sans `window.menu`, ou avec un `window.menu` vide, la barre de menus SHALL être formée du menu « Fichier », avec l'entrée de l'action `SaveAll` (raccourci Ctrl+S) puis celle de l'action `Quit`, et du menu « Affichage », avec l'entrée de l'action `ToggleDesign` (case « Mode design », raccourci Ctrl+Maj+D) puis le sous-menu « Langue » qui contient la liste des langues. Leurs textes SHALL être ceux d'Ortelia (voir `ui-texts`).

#### Scenario: Barre de l'annuaire
- **WHEN** l'annuaire, qui ne déclare pas `window.menu`, est ouvert en français, sans interface
- **THEN** la présentation fournit les menus `Fichier` puis `Affichage` ; `Fichier` a les entrées `Enregistrer`, de raccourci `Ctrl+S`, et `Quitter` ; `Affichage` a l'entrée `Mode design`, de raccourci `Ctrl+Maj+D`, non cochée, puis le sous-menu `Langue`

#### Scenario: Barre déclarée vide
- **WHEN** une copie de l'annuaire qui déclare `"menu": []` est ouverte en français, sans interface
- **THEN** la présentation fournit les mêmes menus que sans `window.menu`

### Requirement: Entrée d'une action
Une entrée `Item` SHALL montrer le libellé de son action dans la langue courante et, si l'action en a un, le texte de son raccourci (voir `ui-texts`). La choisir SHALL demander l'action, pour le widget qui porte le menu s'il y en a un. Dans la barre de menus, une entrée dont l'action ne s'applique pas SHALL être grisée.

#### Scenario: Enregistrer grisé
- **WHEN** l'annuaire est ouvert sans modification
- **THEN** l'entrée `Enregistrer` du menu `Fichier` est grisée, et l'entrée `Quitter` est active

#### Scenario: Enregistrer actif
- **WHEN** le prénom de `Dupont` est modifié et appliqué
- **THEN** l'entrée `Enregistrer` du menu `Fichier` est active

### Requirement: Séparateur
Une entrée `MenuSeparator` SHALL être montrée comme un trait entre les entrées qui l'entourent : horizontal dans un menu, vertical dans le bandeau.

#### Scenario: Séparateur du menu Fichier de l'éditeur
- **WHEN** l'éditeur de modèles est ouvert
- **THEN** la deuxième entrée du menu `Fichier` est un séparateur

### Requirement: Sous-menus à toute profondeur
Une entrée `Menu` placée dans un menu SHALL être un sous-menu, sous son libellé, qui montre ses propres entrées ; un sous-menu SHALL pouvoir en contenir d'autres, sans limite de profondeur.

#### Scenario: Trois niveaux
- **WHEN** une application déclare dans `window.menu` le menu `A`, qui contient le menu `B`, qui contient le menu `C`, qui contient l'entrée de l'action `Quit`
- **THEN** la présentation fournit le menu `A`, le sous-menu `B`, le sous-menu `C`, et l'entrée `Quitter` dans `C`

### Requirement: Sous-menu grisé
Dans la barre de menus et dans le bandeau, un sous-menu dont aucune entrée ne peut être choisie, sous-menus compris, SHALL être grisé.

#### Scenario: Une seule langue
- **WHEN** une application sans `window.menu` ne déclare que la langue `fr`
- **THEN** le sous-menu `Langue` est grisé, et le menu `Affichage` ne l'est pas

### Requirement: Menu contextuel élagué
Un menu contextuel SHALL montrer seulement les entrées dont l'action s'applique à la sélection. Un sous-menu sans entrée montrée SHALL disparaître, et un séparateur en tête, en fin ou à la suite d'un autre SHALL être retiré. Un menu sans entrée montrée SHALL NOT s'ouvrir.

#### Scenario: Classe dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on fait un clic droit sur la ligne de la classe `Personne`
- **THEN** le menu a les entrées `Nouvel attribut`, `Nouvelle référence` et `Nouvelle contrainte`, puis un séparateur, puis `Supprimer`

#### Scenario: Littéral dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on fait un clic droit sur la ligne d'un littéral
- **THEN** le menu a la seule entrée `Supprimer`, sans sous-menu ni séparateur

#### Scenario: Type de base dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on fait un clic droit sur la ligne d'un type de base, d'une source en lecture seule
- **THEN** aucun menu ne s'ouvre

### Requirement: Bouton déroulant du bandeau
Dans le bandeau d'une table, une entrée `Menu` SHALL être un bouton, sous son libellé, qui ouvre ses entrées en menu.

#### Scenario: Bouton déroulant
- **WHEN** une application déclare dans le bandeau de la table `personnes` le menu `Plus`, qui contient l'entrée de l'action `ajouter-personne`, et qu'on clique sur le bouton `Plus`
- **THEN** un menu s'ouvre avec l'entrée `Ajouter une personne`

### Requirement: Interactions des menus traduites en intentions
L'interface SHALL traduire le choix d'une entrée de la barre de menus, d'un sous-menu ou d'un bouton déroulant en demande de son action, puis fermer le menu. Elle SHALL NOT exécuter l'action elle-même.

#### Scenario: Quitter dans la barre
- **WHEN** dans un test sans écran de l'annuaire, on ouvre `Fichier` et qu'on clique sur `Quitter`
- **THEN** l'interface émet la demande de fermeture, et le menu se ferme

#### Scenario: Entrée d'un sous-menu contextuel
- **WHEN** dans un test sans écran d'un éditeur de modèles d'essai, dont le menu contextuel range `nouvel-attribut` dans un sous-menu, on fait un clic droit sur la ligne de la classe `Personne`, qu'on ouvre ce sous-menu et qu'on clique sur `Nouvel attribut`
- **THEN** l'interface émet une demande de l'action `nouvel-attribut` pour la vue `arbre`, et le menu se ferme
