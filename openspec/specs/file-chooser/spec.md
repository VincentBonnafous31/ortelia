# file-chooser Specification

## Purpose

Demander à l'utilisateur un fichier à ouvrir ou à enregistrer par la boîte de choix du système, la demande venant de la présentation et la réponse revenant par une intention, pour que la logique se teste sans boîte.

## Requirements

### Requirement: Demande de fichier
La présentation SHALL émettre une demande de fichier, à ouvrir ou à enregistrer, avec un filtre facultatif (un nom dans la langue courante et des extensions), un dossier de départ et, pour enregistrer, un nom de départ. Une seule demande SHALL être en attente à la fois.

#### Scenario: Demande d'Ouvrir un modèle
- **WHEN** l'éditeur d'essai est ouvert en français, et qu'on choisit Ouvrir un modèle…
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier `test-data/annuaire`

#### Scenario: Demande d'Enregistrer sous
- **WHEN** dans l'éditeur d'essai, on choisit Enregistrer sous…
- **THEN** la présentation demande un fichier où enregistrer, de filtre `Fichiers JSON`, qui part du dossier `test-data/annuaire` et du nom `annuaire.model.json`

### Requirement: Demande en attente comme une boîte
Tant qu'une demande de fichier attend sa réponse, aucune action, aucun raccourci et aucune autre boîte SHALL NOT agir, comme pendant une boîte.

#### Scenario: Raccourci pendant la demande
- **WHEN** une demande de l'éditeur attend sa réponse, et qu'on tape Ctrl+N
- **THEN** rien ne se passe

### Requirement: Réponse à une demande de fichier
La réponse SHALL être le chemin choisi, ou l'annulation. Elle met fin à la demande. Une réponse sans demande en attente SHALL être ignorée.

#### Scenario: Réponse sans demande
- **WHEN** l'éditeur reçoit un chemin choisi sans demande en attente
- **THEN** rien ne change

### Requirement: Boîte de choix du système
L'interface SHALL ouvrir, pour chaque demande, la boîte de choix de fichier du système, attachée à la fenêtre, sans bloquer le dessin de la fenêtre, puis rendre sa réponse. Sous Linux, sans portail du bureau ni `zenity`, aucune boîte ne s'ouvre et la réponse est l'annulation.

#### Scenario: Demande ouverte une fois
- **WHEN** dans un test sans écran, la présentation a une demande en attente pendant plusieurs images
- **THEN** l'interface ne demande la boîte qu'une fois

#### Scenario: Réponse traduite en intention
- **WHEN** dans un test sans écran, la boîte (remplacée par le test) rend un chemin
- **THEN** l'interface émet l'intention du chemin choisi

#### Scenario: Annulation traduite en intention
- **WHEN** dans un test sans écran, la boîte (remplacée par le test) est annulée
- **THEN** l'interface émet l'intention de l'annulation

### Requirement: Fermeture pendant une demande
Une demande de fermeture de la fenêtre pendant une demande de fichier SHALL abandonner la demande, puis être traitée comme sans elle (voir `unsaved-changes`). La réponse qui arrive ensuite SHALL être ignorée.

#### Scenario: Fermeture pendant Enregistrer sous
- **WHEN** dans l'éditeur modifié, une demande d'Enregistrer sous attend sa réponse, et la fenêtre reçoit une demande de fermeture
- **THEN** la boîte des modifications non enregistrées s'ouvre, et un chemin rendu ensuite n'écrit rien

### Requirement: Demande d'un fichier d'image
« Importer un fichier… » de la boîte d'images (voir `image-chooser`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension `svg`. Le dossier de départ SHALL être celui de la dernière image importée dans la même fenêtre depuis son ouverture, sinon celui du fichier de la source qui tient la liste du sélecteur : pour la configuration, le dossier de l'application.

#### Scenario: Première image
- **WHEN** l'annuaire est en mode design, et que l'on clique sur « Importer un fichier… »
- **THEN** la présentation demande un fichier à ouvrir, d'extension `svg`, qui part du dossier de l'annuaire

#### Scenario: Image suivante
- **WHEN** l'on a importé un fichier du dossier `Images`, et que l'on clique de nouveau sur « Importer un fichier… »
- **THEN** la demande part du dossier `Images`

### Requirement: Demande d'un fichier de données existant
« Choisir… » de la configuration d'une vue (voir `view-configuration`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension `json`, qui part du dossier de l'application. La réponse SHALL aller aux réglages de cette vue, sans lire le fichier ; une annulation les laisse inchangés, et une réponse pour une vue supprimée entre-temps SHALL être ignorée.

#### Scenario: Fichier demandé
- **WHEN** l'annuaire sans source est en mode design, qu'on ajoute une vue, et qu'on choisit un fichier existant, puis « Choisir… »
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier de l'application

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** la vue montre toujours sa configuration, sans fichier choisi

### Requirement: Demande du fichier d'un modèle à créer
L'action `ImportModel` (voir `model-from-file`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension `json`, qui part du dossier de l'application éditée. La réponse SHALL lancer la lecture du fichier ; une annulation SHALL ne rien changer.

#### Scenario: Fichier demandé
- **WHEN** l'annuaire est en mode design, et que l'on choisit « Nouveau package depuis un fichier JSON ou JSON Schema… » sur le nœud `Modèle`
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier de l'annuaire

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** aucune boîte ne s'ouvre, et le modèle est inchangé

### Requirement: Demande du fichier d'un champ
Le bouton de choix d'un champ qui cite un sélecteur `FileChooser` (voir `form-view`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension du sélecteur s'il en a une. Elle SHALL partir du dossier du fichier que le champ désigne déjà, si ce dossier existe, sinon du dossier du fichier de la source qui tient l'objet.

#### Scenario: Fichier demandé
- **WHEN** l'annuaire est en mode design, et que l'on clique sur le bouton de choix du champ `Fichier` d'une source créée
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier de l'annuaire

#### Scenario: Fichier déjà désigné
- **WHEN** le champ vaut `donnees/gens.json`, et que le dossier `donnees` existe dans celui de l'application
- **THEN** la demande part du dossier `donnees`

#### Scenario: Sélecteur sans extension
- **WHEN** le sélecteur du champ n'a pas d'extension
- **THEN** la demande n'a pas de filtre

### Requirement: Réponse pour un champ
Le fichier choisi SHALL être écrit dans le champ comme une saisie de l'utilisateur, à appliquer avec le reste du formulaire : par son chemin relatif au dossier du fichier de la source qui tient l'objet, avec des `/`, s'il est dans ce dossier, et par son chemin absolu sinon. Le fichier SHALL NOT être lu. Une annulation laisse le champ inchangé, et une réponse pour un champ dont l'objet n'est plus montré SHALL être ignorée. Tant que la demande attend, les vues de la fenêtre du champ SHALL NOT recevoir d'autre geste, comme pour les autres boîtes de choix.

#### Scenario: Fichier du dossier
- **WHEN** l'on choisit `gens.json`, dans le dossier de l'application
- **THEN** le champ vaut `gens.json`, le formulaire est modifié, et la configuration ne change qu'après Appliquer

#### Scenario: Fichier d'un sous-dossier
- **WHEN** l'on choisit `donnees/gens.json`, sous le dossier de l'application
- **THEN** le champ vaut `donnees/gens.json`

#### Scenario: Fichier d'un autre dossier
- **WHEN** l'on choisit un fichier hors du dossier de l'application
- **THEN** le champ vaut son chemin absolu

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** le champ garde sa valeur, et le formulaire n'est pas modifié

#### Scenario: Geste pendant la demande
- **WHEN** l'on clique sur Appliquer dans le formulaire alors que la boîte de fichier est ouverte
- **THEN** rien n'est appliqué, et le fichier choisi ensuite va dans le champ qui l'a demandé

#### Scenario: Objet qui n'est plus montré
- **WHEN** la réponse arrive alors que le formulaire montre un autre objet
- **THEN** rien ne change

### Requirement: Demande du fichier d'un export
Une action d'export (voir `table-export`) SHALL émettre une demande de fichier à écrire, de filtre l'extension de son format (`csv`, `json` ou `xml`), dont le nom proposé est l'identifiant de la vue. Elle SHALL partir du dossier du dernier export de la session, sinon de celui de l'application. Une annulation SHALL ne rien écrire.

#### Scenario: Fichier demandé
- **WHEN** on exporte en CSV la vue `personnes` de l'annuaire
- **THEN** la présentation demande un fichier à écrire, nommé `personnes.csv`, de filtre `Fichiers CSV` (`csv`), dans le dossier de l'annuaire

#### Scenario: Dossier du dernier export
- **WHEN** on a exporté dans un autre dossier, puis qu'on exporte de nouveau
- **THEN** la demande part de cet autre dossier

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** aucun fichier n'est écrit, et aucune boîte ne s'ouvre
