# app-launch Specification

## Purpose

Définir le lancement de l'exécutable `ortelia` : les options de la ligne de commande, et l'ouverture de la fenêtre principale dont le contenu est calculé par la couche de présentation puis dessiné par l'interface.

## Requirements

### Requirement: Affichage de la version
Avec l'option `--version`, l'exécutable SHALL écrire `ortelia <version>` sur la sortie standard, suivi d'un saut de ligne, puis se terminer avec le code 0 sans ouvrir de fenêtre. `<version>` est la version du workspace.

#### Scenario: Version demandée
- **WHEN** on lance `ortelia --version`
- **THEN** la sortie standard contient exactement `ortelia 0.1.0` suivi d'un saut de ligne, et le code de sortie est 0

### Requirement: Aide de la ligne de commande
Avec l'option `--help`, l'exécutable SHALL écrire sur la sortie standard un court texte d'usage qui liste les options reconnues et l'argument de chemin de l'application, puis se terminer avec le code 0 sans ouvrir de fenêtre.

#### Scenario: Aide demandée
- **WHEN** on lance `ortelia --help`
- **THEN** la sortie standard mentionne `--version`, `--help`, `--design` et le chemin de l'application, et le code de sortie est 0

### Requirement: Argument non reconnu
Un argument qui commence par `-` et n'est pas une option reconnue, ou un second chemin de l'application, ou un argument après `--version` ou `--help`, MUST provoquer un message d'erreur sur la sortie d'erreur, qui cite l'argument et rappelle `--help`, et la fin du programme avec le code 2, sans ouvrir de fenêtre.

#### Scenario: Option inconnue
- **WHEN** on lance `ortelia --frobnicate`
- **THEN** la sortie d'erreur contient `--frobnicate` et `--help`, et le code de sortie est 2

#### Scenario: Deux chemins
- **WHEN** on lance `ortelia examples/annuaire autre`
- **THEN** la sortie d'erreur contient `autre` et `--help`, et le code de sortie est 2

#### Scenario: Deux chemins avec le mode design
- **WHEN** on lance `ortelia --design examples/annuaire autre`
- **THEN** la sortie d'erreur contient `autre` et `--help`, et le code de sortie est 2

### Requirement: Contenu de la fenêtre principale fourni par la présentation
La couche de présentation SHALL fournir le titre de la fenêtre principale, sa taille initiale et son contenu, calculés depuis l'application ouverte : titre de `window` dans la langue courante (voir `app-config`), taille de l'état de session s'il en donne une (voir `session-state`), sinon taille de `window`, et arbre de disposition de son contenu (voir `window-layout`). L'interface ne calcule pas ces éléments.

#### Scenario: Textes de la fenêtre principale
- **WHEN** la présentation est créée, sans interface et sans état de session, pour l'application `test-data/annuaire` ouverte
- **THEN** le titre de la fenêtre vaut `Annuaire`, sa taille initiale 1000 × 700 points, et son contenu est le split `principal`, qui contient la table des personnes et la vue formulaire `proprietes`

#### Scenario: Taille de l'état de session
- **WHEN** la présentation est créée pour `test-data/annuaire`, avec un état de session qui donne une fenêtre de 1200 × 800 points
- **THEN** le titre de la fenêtre vaut `Annuaire` et sa taille initiale 1200 × 800 points

#### Scenario: Application qui ne s'ouvre pas
- **WHEN** la présentation est créée pour une application dont l'ouverture a échoué
- **THEN** le titre de la fenêtre vaut `Ortelia`, et la fenêtre ne contient que la boîte d'erreur d'ouverture

#### Scenario: Titre en anglais
- **WHEN** la présentation de `test-data/annuaire` reçoit l'intention de passer à `en`
- **THEN** le titre de la fenêtre vaut `Directory`

### Requirement: Affichage de la fenêtre principale
L'exécutable SHALL ouvrir l'application désignée par la ligne de commande, puis une fenêtre native dont le titre, la taille initiale et le contenu sont ceux fournis par la présentation.

#### Scenario: Titre de la fenêtre native
- **WHEN** l'interface prépare les options de la fenêtre native à partir de la présentation de `test-data/annuaire`
- **THEN** le titre demandé au système est `Annuaire`, et la taille intérieure 1000 × 700

#### Scenario: Texte central affiché
- **WHEN** l'application egui complète de `test-data/annuaire` dessine une image, dans un test sans écran
- **THEN** l'en-tête `Nom` et la cellule `Dupont` sont présents

#### Scenario: Démarrage réel
- **WHEN** on lance `ortelia examples/annuaire`, avec un affichage réel ou virtuel
- **THEN** dans les 20 secondes, le journal indique que la fenêtre principale est affichée, le processus tourne encore, et le journal ne contient aucune ligne `ERROR` émise par Ortelia (les lignes relayées des bibliothèques tierces ne comptent pas)

### Requirement: Première image journalisée
Quand la fenêtre principale a dessiné sa première image, l'application SHALL journaliser au niveau `INFO`, une seule fois, que la fenêtre principale est affichée.

#### Scenario: Événement unique
- **WHEN** l'application egui complète dessine plusieurs images, dans un test sans écran
- **THEN** l'événement « fenêtre principale affichée » est journalisé exactement une fois

### Requirement: Échec de l'ouverture de la fenêtre
Si la fenêtre ne peut pas être ouverte (par exemple, aucun affichage disponible), l'exécutable MUST écrire un message d'erreur compréhensible sur la sortie d'erreur et dans le journal, puis se terminer avec le code 1, sans paniquer.

#### Scenario: Aucun affichage disponible sous Linux
- **WHEN** on lance `ortelia` sous Linux sans `DISPLAY`, `WAYLAND_DISPLAY` ni `WAYLAND_SOCKET`
- **THEN** la sortie d'erreur contient un message d'échec de l'ouverture de la fenêtre, et le code de sortie est 1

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

### Requirement: Source en échec
Si l'application s'ouvre mais qu'une source n'a pas pu être chargée, la fenêtre SHALL afficher l'application, et par-dessus une boîte modale « Certaines données n'ont pas pu être chargées » qui liste les erreurs de chaque source en échec, avec un bouton « Continuer » qui ferme la boîte.

#### Scenario: Fichier de données fautif
- **WHEN** l'annuaire est ouvert avec un `personnes.json` qui n'est pas du JSON valide
- **THEN** la table est vide, et la boîte cite la source `personnes` et son erreur

#### Scenario: Bouton Continuer
- **WHEN** dans un test sans écran, on clique sur « Continuer »
- **THEN** l'interface émet l'intention de fermer la boîte, qui n'est plus affichée à l'image suivante

### Requirement: Barre d'état des avertissements
S'il y a des avertissements (configuration, libellés) ou des erreurs de validation, la fenêtre SHALL afficher en bas une barre d'état qui donne le nombre d'avertissements, s'il y en a, puis le nombre d'erreurs de validation, s'il y en a, à jour à chaque révision du document. Un clic sur le nombre d'avertissements SHALL ouvrir une boîte modale qui les liste, avec un bouton « Fermer ». Sans avertissement ni erreur de validation, la barre d'état n'est pas affichée.

#### Scenario: Libellés manquants
- **WHEN** l'annuaire est ouvert avec deux libellés manquants et aucun autre avertissement
- **THEN** la barre d'état indique 2 avertissements, et un clic ouvre la liste des deux clés

#### Scenario: Aucun avertissement
- **WHEN** l'application `test-data/annuaire` est affichée
- **THEN** il n'y a pas de barre d'état

#### Scenario: Erreur apparue en session
- **WHEN** dans l'application `test-data/annuaire` affichée, on exécute l'action `ajouter-personne`
- **THEN** la barre d'état indique 1 erreur de validation, et aucun avertissement

#### Scenario: Erreur corrigée
- **WHEN** ensuite on saisit un nom pour la personne créée et applique
- **THEN** la barre d'état n'est plus affichée

### Requirement: Titre de la fenêtre native mis à jour
Quand le titre fourni par la présentation change, par exemple après un changement de langue, l'interface SHALL demander au système le nouveau titre de la fenêtre native, une seule fois par changement.

#### Scenario: Changement de langue
- **WHEN** dans un test sans écran de l'application egui complète de `test-data/annuaire`, la langue passe à `en`
- **THEN** l'interface demande au système le titre `Directory`, une seule fois, et ne le redemande pas aux images suivantes

### Requirement: Boîte des erreurs de validation
Un clic sur le nombre d'erreurs de validation SHALL ouvrir une boîte modale « Erreurs de validation » qui liste les problèmes du document, dans leur ordre, une ligne par problème : le libellé de l'objet (celui de sa classe s'il est vide), le libellé de la propriété et le message, dans la langue courante. Au plus 100 lignes, puis le nombre des autres. La boîte a un bouton « Fermer ».

#### Scenario: Personne sans nom
- **WHEN** l'annuaire est ouvert depuis une copie dont une personne n'a pas de `nom`, en français, et que l'on clique sur le nombre d'erreurs de validation
- **THEN** la boîte « Erreurs de validation » contient une ligne qui commence par `Personne`, libellé de la classe, et cite la propriété `Nom`

#### Scenario: Problèmes nombreux
- **WHEN** l'annuaire est ouvert depuis une copie dont 105 personnes n'ont pas de `nom`, et que l'on ouvre la boîte
- **THEN** elle liste 100 problèmes, puis indique qu'il y en a 5 autres

#### Scenario: Boîte affichée
- **WHEN** dans un test sans écran de l'application egui complète, l'annuaire a une erreur de validation et l'on clique sur son nombre dans la barre d'état
- **THEN** l'interface émet l'intention d'ouvrir la boîte, qui est affichée à l'image suivante, et « Fermer » la ferme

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
