## MODIFIED Requirements

### Requirement: Chemin de l'application
L'exécutable SHALL accepter un argument facultatif, le chemin de l'application. Un dossier désigne le fichier `app.json` qu'il contient, un fichier se désigne lui-même, et sans argument, c'est le fichier `app.json` du dossier courant. Un dossier existant sans `app.json`, dossier courant compris, SHALL ouvrir une application nouvelle (voir `new-application`) ; un fichier désigné par son nom, ou un dossier, qui n'existe pas MUST rester une erreur d'ouverture.

#### Scenario: Dossier
- **WHEN** on lance `ortelia examples/annuaire`
- **THEN** l'application ouverte est celle de `examples/annuaire/app.json`

#### Scenario: Fichier
- **WHEN** on lance `ortelia examples/annuaire/app.json`
- **THEN** l'application ouverte est celle de ce fichier

#### Scenario: Sans argument
- **WHEN** on lance `ortelia` depuis le dossier `examples/annuaire`
- **THEN** l'application ouverte est celle de `examples/annuaire/app.json`

#### Scenario: Application nouvelle
- **WHEN** on lance `ortelia` sur un dossier existant qui ne contient pas de `app.json`
- **THEN** une application nouvelle est ouverte, sans erreur dans le journal

#### Scenario: Fichier nommé qui n'existe pas
- **WHEN** on lance `ortelia dossier/app.json`, où `dossier` existe et est vide
- **THEN** la boîte d'erreur d'ouverture cite `app.json`

### Requirement: Application qui ne s'ouvre pas
Si l'application ne peut pas s'ouvrir (fichier introuvable, `app.json` ou modèle fautif), la fenêtre SHALL afficher une boîte modale « Impossible d'ouvrir l'application » qui liste les erreurs, toutes celles du modèle comprises (erreurs de lecture de chaque fichier, ou toutes les erreurs de compilation), vingt au plus, suivies du nombre des autres, avec un bouton « Quitter » qui ferme la fenêtre et, si l'application est réparable (voir `application-repair`), un bouton « Ouvrir en mode design ». Les erreurs SHALL aussi être écrites sur la sortie d'erreur et journalisées au niveau `ERROR`, et le processus MUST se terminer avec le code 1, quelle que soit la façon dont la fenêtre est fermée, même après une réparation.

#### Scenario: Dossier sans `app.json`
- **WHEN** on lance `ortelia` sur un dossier existant qui ne contient pas de `app.json`
- **THEN** aucune boîte d'erreur n'est affichée

#### Scenario: Dossier inexistant
- **WHEN** on lance `ortelia` sur un dossier qui n'existe pas
- **THEN** la boîte d'erreur d'ouverture cite ce chemin, sans bouton « Ouvrir en mode design »

#### Scenario: Bouton Quitter
- **WHEN** dans un test sans écran, on clique sur « Quitter » dans la boîte d'erreur d'ouverture
- **THEN** l'interface émet l'intention de quitter, et demande la fermeture de la fenêtre

#### Scenario: Bouton du mode design
- **WHEN** dans un test sans écran, on clique sur « Ouvrir en mode design » dans la boîte d'erreur d'une application réparable
- **THEN** la boîte disparaît, et la fenêtre de design est dessinée

#### Scenario: Erreurs nombreuses
- **WHEN** l'ouverture échoue avec 25 erreurs
- **THEN** la boîte en liste 20, puis indique qu'il y en a 5 autres

#### Scenario: Code de sortie
- **WHEN** on lance `ortelia` sous Linux sans affichage, sur un dossier qui n'existe pas
- **THEN** la sortie d'erreur cite ce chemin, et le code de sortie est 1

#### Scenario: Modèle à plusieurs erreurs
- **WHEN** on ouvre une application dont le fichier de modèle déclare deux attributs de types inconnus, `Entier` et `Reel`, dans deux classes
- **THEN** la boîte d'erreur d'ouverture cite les deux erreurs, l'une avec `Entier`, l'autre avec `Reel`, et chacune cite le fichier de modèle

### Requirement: Ouverture en mode design
Avec l'option `--design`, avant ou après le chemin de l'application, l'exécutable SHALL ouvrir l'application en mode design (voir `design-mode`) : la fenêtre de design s'ouvre avec la fenêtre principale. Une application réparable SHALL y entrer directement, sans la boîte d'erreur ; ses erreurs sont quand même journalisées. Si l'application ne s'ouvre pas et n'est pas réparable, ou si son modèle racine est un nom réservé, l'option est sans effet, et un avertissement en anglais le dit dans le journal.

#### Scenario: Annuaire en mode design
- **WHEN** on lance `ortelia --design examples/annuaire`
- **THEN** l'annuaire s'ouvre, et la présentation tient l'application de design ouverte sur `annuaire.model.json`

#### Scenario: Option après le chemin
- **WHEN** on lance `ortelia examples/annuaire --design`
- **THEN** l'annuaire s'ouvre en mode design

#### Scenario: Application sans modèle
- **WHEN** on lance `ortelia --design` sur une application qui ne déclare pas `model`
- **THEN** l'application s'ouvre en mode design

#### Scenario: Dossier vide
- **WHEN** on lance `ortelia --design` sur un dossier vide
- **THEN** la fenêtre de design s'ouvre sur la configuration de départ, et le dossier reste vide

#### Scenario: Application réparable
- **WHEN** on lance `ortelia --design` sur un annuaire dont la classe racine a été renommée dans le modèle
- **THEN** la fenêtre de design s'ouvre, sans boîte d'erreur dans la fenêtre principale

#### Scenario: Application non réparable
- **WHEN** on lance `ortelia --design` sur une application dont `app.json` est mal formé
- **THEN** la boîte d'erreur s'affiche, et le journal a un avertissement
