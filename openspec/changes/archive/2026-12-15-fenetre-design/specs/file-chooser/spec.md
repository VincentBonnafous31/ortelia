## MODIFIED Requirements

### Requirement: Demande de fichier
La présentation SHALL émettre une demande de fichier, à ouvrir ou à enregistrer, avec un filtre (un nom dans la langue courante et des extensions), un dossier de départ et, pour enregistrer, un nom de départ. Une seule demande SHALL être en attente à la fois.

#### Scenario: Demande d'Ouvrir un modèle
- **WHEN** l'éditeur d'essai est ouvert en français, et qu'on choisit Ouvrir un modèle…
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier `examples/annuaire`

#### Scenario: Demande d'Enregistrer sous
- **WHEN** dans l'éditeur d'essai, on choisit Enregistrer sous…
- **THEN** la présentation demande un fichier où enregistrer, de filtre `Fichiers JSON`, qui part du dossier `examples/annuaire` et du nom `annuaire.model.json`
