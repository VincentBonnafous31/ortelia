## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Demande de fichier
La présentation SHALL émettre une demande de fichier, à ouvrir ou à enregistrer, avec un filtre facultatif (un nom dans la langue courante et des extensions), un dossier de départ et, pour enregistrer, un nom de départ. Une seule demande SHALL être en attente à la fois.

#### Scenario: Demande d'Ouvrir un modèle
- **WHEN** l'éditeur d'essai est ouvert en français, et qu'on choisit Ouvrir un modèle…
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier `test-data/annuaire`

#### Scenario: Demande d'Enregistrer sous
- **WHEN** dans l'éditeur d'essai, on choisit Enregistrer sous…
- **THEN** la présentation demande un fichier où enregistrer, de filtre `Fichiers JSON`, qui part du dossier `test-data/annuaire` et du nom `annuaire.model.json`
