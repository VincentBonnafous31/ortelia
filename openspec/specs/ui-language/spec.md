# ui-language Specification

## Purpose

Donner à l'application une langue courante, choisie au démarrage d'après le choix enregistré de l'utilisateur et les langues du système, puis modifiable à tout moment par un menu, sans perdre l'état de l'affichage.

## Requirements

### Requirement: Une seule langue courante
L'application ouverte SHALL avoir une seule langue courante, l'une des langues de `languages`. Elle SHALL s'appliquer aux libellés de `app.json` (voir `labels`), aux textes propres à Ortelia (voir `ui-texts`) et aux conventions des valeurs (voir `value-formats`).

#### Scenario: Annuaire en anglais
- **WHEN** l'annuaire est ouvert avec l'anglais pour langue courante
- **THEN** l'en-tête de la colonne `nom` est `Last name`, la taille de Marie Dupont s'affiche `1.68`, sa situation `Married`, et le champ du filtre a pour indication `Filter`

### Requirement: Langue au démarrage
À l'ouverture, la langue courante SHALL être, dans l'ordre : la langue choisie par l'utilisateur et enregistrée dans l'état de session, si `languages` la contient ; sinon la première des langues préférées du système qui se rapproche d'une langue de `languages` ; sinon la première de `languages`.

#### Scenario: Choix enregistré
- **WHEN** l'état de session de l'annuaire enregistre la langue `en`, et que la langue préférée du système est `fr-FR`
- **THEN** la langue courante est `en`

#### Scenario: Langue du système
- **WHEN** l'annuaire est ouvert sans langue enregistrée, et que les langues préférées du système sont `de-DE` puis `en-US`
- **THEN** la langue courante est `en`

#### Scenario: Aucune langue du système proposée
- **WHEN** l'annuaire est ouvert sans langue enregistrée, et que la seule langue du système est `C`
- **THEN** la langue courante est `fr`, la première de `languages`

### Requirement: Rapprochement des codes de langue
Une langue du système SHALL se rapprocher d'une langue de `languages` d'abord par le code entier, puis par la seule langue, la partie qui précède le premier `-` ou `_`. La casse et le séparateur `-` ou `_` SHALL NOT compter. Le code exact SHALL l'emporter sur la langue seule, et la première langue de `languages` qui convient SHALL être retenue.

#### Scenario: Langue seule
- **WHEN** l'application déclare les langues `fr` puis `en`, et que la langue du système est `fr-CA`
- **THEN** la langue courante est `fr`

#### Scenario: Code exact préféré
- **WHEN** l'application déclare les langues `fr-FR` puis `fr-CA`, et que la langue du système est `fr_CA`
- **THEN** la langue courante est `fr-CA`

#### Scenario: Langue régionale de l'application
- **WHEN** l'application déclare les langues `en-GB` puis `fr`, et que la langue du système est `en-US`
- **THEN** la langue courante est `en-GB`

### Requirement: Langues du système fournies par l'exécutable
L'exécutable `ortelia` SHALL lire les langues préférées du système, dans leur ordre, et les transmettre à la présentation, qui SHALL NOT les lire elle-même. Il SHALL journaliser au niveau `INFO` ces langues et la langue courante retenue. Une application ouverte sans état de session (tests, captures d'images, mesures) SHALL ne recevoir aucune langue du système.

#### Scenario: Ouverture sans état de session
- **WHEN** l'annuaire est ouvert sans état de session
- **THEN** la langue courante est `fr`, quelles que soient les langues du système qui lance le test

#### Scenario: Langues journalisées
- **WHEN** l'exécutable ouvre l'annuaire, avec `LANG=en_US.UTF-8` pour seule variable de langue sous Linux
- **THEN** le journal contient une ligne `INFO` qui cite `en-US` et la langue courante `en`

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

### Requirement: Menu de la langue traduit en intention
Un clic sur une entrée du sous-menu « Langue » SHALL émettre une intention de changement de langue, avec le code de cette langue, et SHALL fermer le menu.

#### Scenario: Choix de l'anglais
- **WHEN** dans un test sans écran de l'annuaire en français, on ouvre `Affichage`, puis `Langue`, et qu'on clique sur `English`
- **THEN** l'interface émet l'intention de passer à la langue `en`, le menu se ferme, et à l'image suivante l'en-tête `Last name` est affiché

### Requirement: Nom des langues
Le nom d'une langue SHALL être son nom dans cette langue même, d'après une table d'Ortelia, qui connaît au moins `fr` (`Français`), `en` (`English`), `de` (`Deutsch`), `es` (`Español`) et `it` (`Italiano`), quelle que soit la langue courante. Un code qui précise une région SHALL être suivi de lui-même entre parenthèses. Une langue absente de la table SHALL avoir son code pour nom.

#### Scenario: Langue connue
- **WHEN** la langue courante est `en`
- **THEN** la langue `fr` a pour nom `Français`

#### Scenario: Langue régionale
- **WHEN** `languages` contient `en-GB`
- **THEN** son nom est `English (en-GB)`

#### Scenario: Langue inconnue de la table
- **WHEN** `languages` contient `eu`
- **THEN** son nom est `eu`

### Requirement: Changement de langue à chaud
À l'intention de changement de langue, si `languages` contient la langue demandée et qu'elle n'est pas déjà la langue courante, elle SHALL devenir la langue courante, et tout ce qui dépend de la langue SHALL être recalculé avant l'image suivante. Cela comprend les en-têtes, les littéraux, les textes des valeurs, les libellés et les titres des formulaires, le titre de la fenêtre et les textes d'Ortelia. Une langue que `languages` ne contient pas SHALL être ignorée.

#### Scenario: Passage à l'anglais
- **WHEN** l'annuaire est ouvert en français, puis que la présentation reçoit l'intention de passer à `en`
- **THEN** l'en-tête de la colonne `nom` est `Last name`, la taille de Marie Dupont s'affiche `1.68`, le titre de la fenêtre est `Directory`, et le sous-menu marque `English`

#### Scenario: Formulaire traduit
- **WHEN** Marie Dupont est montrée par le formulaire de l'annuaire en français, puis que la langue passe à `en`
- **THEN** le formulaire montre toujours Marie Dupont, le groupe a pour titre `Identity`, et la date de naissance s'affiche `12 March 1985`

#### Scenario: Langue non proposée
- **WHEN** l'annuaire est ouvert en français, puis que la présentation reçoit l'intention de passer à `de`
- **THEN** la langue courante reste `fr`, et rien n'est recalculé

### Requirement: État de l'affichage gardé au changement de langue
Un changement de langue SHALL NOT changer le tri, le texte du filtre, l'ordre et la largeur des colonnes, les parts des splits, la sélection des tables, ni l'objet montré par un formulaire. Le filtre SHALL être appliqué de nouveau aux textes affichés dans la nouvelle langue.

#### Scenario: Disposition gardée
- **WHEN** dans l'annuaire en français, la table est triée par `prenom` décroissant, la colonne `nom` élargie à 200 points, Marie Dupont sélectionnée et les parts du split `principal` à 0,4 et 0,6, puis que la langue passe à `en`
- **THEN** la table est toujours triée par `prenom` décroissant, la colonne `nom` a 200 points de large, Marie Dupont est sélectionnée et les parts valent 0,4 et 0,6

#### Scenario: Filtre refait dans la nouvelle langue
- **WHEN** dans l'annuaire en français, le filtre `pacsé` ne garde que la personne pacsée, puis que la langue passe à `en`
- **THEN** le texte du filtre est toujours `pacsé`, et aucune ligne n'est gardée, car le littéral s'affiche maintenant `Civil union`

### Requirement: Langue d'une application qui ne s'ouvre pas
Pour une application qui ne s'ouvre pas, les textes d'Ortelia SHALL être dans la langue enregistrée dans son état de session, si Ortelia a des textes dans cette langue, sinon dans la première des langues préférées du système qu'Ortelia connaît, sinon en anglais. Le fichier d'état SHALL être lu même si `app.json` est fautif, et SHALL NOT être écrit.

#### Scenario: Langue enregistrée
- **WHEN** l'application d'un dossier dont le `app.json` n'est pas du JSON valide, et dont le fichier d'état enregistre `en`, est ouverte avec état de session, et que la langue du système est `fr-FR`
- **THEN** la boîte d'erreur d'ouverture a pour titre `Cannot open the application`, et pour bouton `Quit`

#### Scenario: Langue du système
- **WHEN** une application sans fichier d'état ne s'ouvre pas, et que les langues du système sont `de-DE` puis `fr-FR`
- **THEN** la boîte d'erreur d'ouverture a pour titre `Impossible d'ouvrir l'application`

#### Scenario: Aucune langue connue
- **WHEN** une application sans fichier d'état ne s'ouvre pas, et que la seule langue du système est `de-DE`
- **THEN** la boîte d'erreur d'ouverture a pour titre `Cannot open the application`
