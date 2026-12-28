# design-mode Specification

## Purpose

Décrire le mode design : l'application de design (l'éditeur de modèles) incluse dans l'exécutable et ouverte, dans une seconde fenêtre, sur le modèle de l'application, l'entrée dans ce mode et sa sortie, le clavier, la langue et la fermeture des deux fenêtres.

## Requirements

### Requirement: Application de design incluse
Ortelia SHALL inclure dans l'exécutable l'application de design : son `app.json`, `editor.model.json`, `base-types.json` et ses icônes, lus en mémoire sous les noms réservés `ortelia:design/app.json`, `ortelia:design/editor.model.json`, `ortelia:design/base-types.json` et `ortelia:design/icons/<nom>.svg`, sans fichier sur le disque. Les noms d'un fichier de l'application de design (modèle, source, icône) SHALL être résolus à partir de `ortelia:design/`, comme un chemin relatif l'est à partir du dossier de `app.json`. Un nom `ortelia:design/…` qui ne désigne aucun fichier inclus MUST donner l'erreur d'un fichier introuvable, qui cite le nom. L'application de design incluse MUST s'ouvrir sans erreur ; un test le vérifie.

#### Scenario: Application de design ouverte sur l'annuaire
- **WHEN** le système ouvre l'application de design sur le modèle de `test-data/annuaire/app.json`, sans état de session
- **THEN** elle s'ouvre sans erreur, sans avertissement ni problème de validation ; sa source `modele` tient le modèle de `annuaire.model.json`, et sa source `types-de-base` les six types de base

#### Scenario: Icônes incluses
- **WHEN** l'application de design est ouverte
- **THEN** ses icônes sont lues depuis `ortelia:design/icons/`, et l'arbre montre l'icône `modele` devant le modèle de l'annuaire

#### Scenario: Fichier inclus introuvable
- **WHEN** le système lit `ortelia:design/inconnu.json`
- **THEN** la lecture échoue avec l'erreur d'un fichier introuvable, qui cite `ortelia:design/inconnu.json`

### Requirement: Modèle de l'application édité
En mode design, l'application de design SHALL éditer le modèle racine de l'application ouverte : sa source `modele` lit le fichier de `model.file`, résolu à partir du dossier de `app.json` de l'application, et sa source `modeles-importes` charge les modèles qu'il importe (voir `imported-models`). Enregistrer, dans la fenêtre de design, SHALL écrire ce fichier ; un modèle importé n'est jamais écrit. Si ce fichier n'existe plus à l'entrée en mode design, la fenêtre de design SHALL montrer l'erreur d'ouverture qui le cite, au lieu d'un modèle vide.

#### Scenario: Classe ajoutée puis enregistrée
- **WHEN** dans une copie de l'annuaire, en mode design, on crée dans le package `annuaire` une classe `Adresse`, puis on enregistre dans la fenêtre de design
- **THEN** le fichier `annuaire.model.json` de la copie déclare la classe `Adresse`, et les données de l'annuaire ne sont pas écrites

#### Scenario: Métamodèle importé
- **WHEN** l'annuaire est ouvert en mode design, et que son modèle importe `ortelia:metamodel`
- **THEN** le nœud « Modèles importés » de la fenêtre de design montre `Modèle (ortelia:metamodel)`

#### Scenario: Fichier de modèle disparu
- **WHEN** l'annuaire est ouvert depuis une copie, que `annuaire.model.json` est supprimé, puis que l'action `ToggleDesign` est déclenchée
- **THEN** la fenêtre de design montre l'erreur d'ouverture, qui cite le fichier, et son bouton fait sortir du mode design

### Requirement: Entrée en mode design et sortie
Une application SHALL pouvoir entrer en mode design par l'action de la fenêtre `ToggleDesign` (voir `app-config`), dès son ouverture par l'option `--design` (voir `app-launch`), ou depuis la boîte d'erreur d'une application réparable (voir `application-repair`). En mode design, la présentation SHALL tenir, à côté de l'application, l'application de design ouverte sur son modèle ; hors du mode design, elle n'en tient aucune. L'action `ToggleDesign` SHALL indiquer si le mode design est actif (une case cochée dans un menu), et faire sortir du mode design quand il l'est. L'action `ToggleDesign` MUST être grisée quand le modèle racine de l'application est un nom réservé (`ortelia:…`). Une application qui ne déclare pas `model` SHALL être éditée avec un modèle à créer, `<nom du dossier>.model.json`, lu s'il existe ; sa configuration MUST NOT être changée pour le citer.

#### Scenario: Entrée par la bascule
- **WHEN** l'annuaire est ouvert, sans interface, puis que l'action `ToggleDesign` est déclenchée
- **THEN** la présentation tient l'application de design ouverte sur `annuaire.model.json`, et l'entrée « Mode design » de la barre est cochée

#### Scenario: Sortie par la bascule
- **WHEN** l'annuaire est en mode design, sans modification de ses modèles, puis que l'action `ToggleDesign` est déclenchée
- **THEN** la présentation ne tient plus d'application de design, et l'entrée « Mode design » n'est plus cochée

#### Scenario: Modèle racine réservé
- **WHEN** une application dont `model.file` vaut `ortelia:metamodel` est ouverte
- **THEN** l'entrée « Mode design » est grisée

#### Scenario: Application sans modèle
- **WHEN** une application du dossier `essai` qui ne déclare pas `model` est ouverte, puis entre en mode design
- **THEN** la fenêtre de design montre un modèle vide, la configuration ne cite pas de modèle, et aucune des deux n'est modifiée

#### Scenario: Application sans modèle enregistrée
- **WHEN** ensuite on enregistre sans rien changer
- **THEN** aucun fichier de modèle n'est créé

### Requirement: Fenêtre de design
En mode design, l'interface SHALL dessiner l'application de design dans une seconde fenêtre native, à côté de la fenêtre principale, au titre de l'application suivi de ` — Design` (` — Design` aussi en anglais). Elle SHALL y dessiner la barre de menus, les vues et les boîtes de l'application de design, comme celles de la fenêtre principale. Là où une seconde fenêtre native n'est pas possible (tests sans fenêtre), elle SHALL être dessinée intégrée à la fenêtre principale, avec le même contenu.

#### Scenario: Titre de la fenêtre de design
- **WHEN** l'annuaire est en mode design, en français
- **THEN** la fenêtre de design a pour titre `Annuaire — Design`

#### Scenario: Contenu dans les tests
- **WHEN** l'annuaire est en mode design dans un test sans fenêtre native
- **THEN** l'arbre de l'application de design et son formulaire sont dessinés dans une fenêtre intégrée nommée par ce titre, et un clic sur une de ses lignes la sélectionne

### Requirement: Fermeture de la fenêtre de design
La demande de fermeture de la fenêtre de design (sa croix) SHALL faire sortir du mode design, comme l'action `ToggleDesign`. Si les modèles de l'application de design ont des modifications non enregistrées, la sortie SHALL d'abord montrer la boîte « Modifications non enregistrées » de l'application de design : Enregistrer écrit les modèles puis sort du mode design, Ne pas enregistrer abandonne leurs modifications et sort, Annuler reste en mode design. Après Ne pas enregistrer, l'application SHALL revenir au modèle et à la configuration des fichiers, avec les modifications de ses données. Si l'application ne peut pas suivre ces fichiers (le modèle ou `app.json` n'est plus valide), elle SHALL garder son dernier état valide, et un avertissement de la barre d'état SHALL le dire.

#### Scenario: Croix de la fenêtre de design
- **WHEN** l'annuaire est en mode design, sans modification de ses modèles, et que la fermeture de la fenêtre de design est demandée
- **THEN** la présentation ne tient plus d'application de design, et l'application reste ouverte

#### Scenario: Modèle modifié puis annulé
- **WHEN** dans la fenêtre de design, une classe est renommée et appliquée, puis la bascule est déclenchée, et qu'on répond Annuler
- **THEN** l'annuaire reste en mode design, et la classe garde son nouveau nom, non enregistré

#### Scenario: Modèle modifié puis abandonné
- **WHEN** la même modification est faite, la bascule déclenchée, et qu'on répond Ne pas enregistrer
- **THEN** l'annuaire sort du mode design, et `annuaire.model.json` n'a pas changé

#### Scenario: Retour au modèle du fichier
- **WHEN** un attribut est ajouté sans enregistrer le modèle, que le prénom de `Dupont` devient `Anne` et est appliqué, puis qu'on sort du mode design en répondant Ne pas enregistrer
- **THEN** le modèle de l'application n'a plus cet attribut, le prénom est `Anne`, et l'annuaire a des modifications non enregistrées

#### Scenario: Modèle enregistré que `app.json` ne suit pas
- **WHEN** dans l'annuaire en mode design, `prenom` est supprimé en gardant les identifiants, les fichiers enregistrés quand même, puis qu'on sort du mode design
- **THEN** l'annuaire montre toujours les prénoms, et un avertissement dit que l'application ne suit pas les fichiers enregistrés

#### Scenario: Attribut supprimé puis abandonné
- **WHEN** un attribut qui a des valeurs, qu'`app.json` ne cite pas, est supprimé, puis qu'on sort du mode design en répondant Ne pas enregistrer
- **THEN** ses valeurs sont de nouveau dans l'application, qui n'a pas de modification non enregistrée

#### Scenario: Retour à la configuration du fichier
- **WHEN** dans l'annuaire en mode design, la largeur de la colonne `nom` passe de 140 à 220 et est appliquée, puis qu'on sort du mode design en répondant Ne pas enregistrer
- **THEN** la colonne `nom` a de nouveau 140 points de large, et `app.json` n'a pas changé

### Requirement: Données modifiables en mode design
En mode design, l'application SHALL rester utilisable comme hors du mode design : sélection, formulaire, actions, Enregistrer. Elle SHALL suivre les modifications des modèles et de la configuration sans être rouverte (voir `model-preview` et `configuration-preview`).

#### Scenario: Personne modifiée en mode design
- **WHEN** l'annuaire est en mode design, que le prénom de `Dupont` est modifié et appliqué dans la fenêtre principale, puis enregistré par Ctrl+S dans la fenêtre principale
- **THEN** `personnes.json` contient le nouveau prénom, et les modèles de la fenêtre de design ne sont pas écrits

### Requirement: Clavier de chaque fenêtre
Les raccourcis SHALL être lus dans la fenêtre qui a le focus clavier : ceux de l'application dans la fenêtre principale, ceux de l'application de design dans la fenêtre de design. Ctrl+S SHALL enregistrer les modèles dans la fenêtre de design et les données dans la fenêtre principale. Le raccourci de `ToggleDesign` SHALL agir dans les deux fenêtres.

#### Scenario: Ctrl+S dans la fenêtre de design
- **WHEN** dans une copie de l'annuaire en mode design, une classe est renommée dans la fenêtre de design et le prénom de `Dupont` dans la fenêtre principale, puis qu'on presse Ctrl+S dans la fenêtre de design
- **THEN** le modèle est écrit, et l'application garde son prénom modifié non enregistré

### Requirement: Fermeture de l'application en mode design
La fermeture de la fenêtre principale en mode design SHALL fermer aussi la fenêtre de design. Si les modèles ou les données ont des modifications non enregistrées, elle SHALL être interceptée (voir `unsaved-changes`) : la boîte des modifications non enregistrées porte d'abord sur les modèles, puis sur les données ; Annuler, à l'une ou l'autre, garde les deux fenêtres ouvertes.

#### Scenario: Modèles et données modifiés
- **WHEN** en mode design, un modèle et une personne sont modifiés sans être enregistrés, puis que la fermeture de la fenêtre principale est demandée, qu'on répond Ne pas enregistrer pour les modèles
- **THEN** la boîte des modifications non enregistrées s'affiche une seconde fois, pour les données de l'application

#### Scenario: Annuler aux données
- **WHEN** la même situation, et qu'on répond Annuler à la seconde boîte
- **THEN** les deux fenêtres restent ouvertes, et le modèle garde ses modifications non enregistrées

### Requirement: Langue de la fenêtre de design
La langue courante de l'application de design SHALL être la langue courante de l'application si l'application de design l'offre ; sinon, elle suit la règle de la langue au démarrage (voir `ui-language`). Un changement de langue de l'application SHALL changer celle de l'application de design quand elle l'offre.

#### Scenario: Annuaire en anglais
- **WHEN** l'annuaire est en mode design, puis que sa langue passe à `en`
- **THEN** l'application de design est en `en`, et la fenêtre de design a pour titre le titre anglais de l'annuaire suivi de ` — Design`

### Requirement: Application sans racine en mode design
Une application qui déclare un modèle sans `model.root` SHALL pouvoir entrer en mode design et éditer ce modèle. Elle SHALL suivre le modèle édité comme une autre application (voir `model-preview`), sans objet à convertir.

#### Scenario: Classe ajoutée sans racine
- **WHEN** une application qui déclare une copie du modèle de l'annuaire, sans `model.root` ni contenu de fenêtre, est en mode design, et qu'on y crée et nomme une classe `Adresse`
- **THEN** le modèle que suit l'application a la classe `Adresse`, la fenêtre principale reste vide, et la barre d'état ne montre pas « Aperçu non à jour »
