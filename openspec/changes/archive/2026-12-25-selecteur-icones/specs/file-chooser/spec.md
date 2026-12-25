# Spec Delta

## ADDED Requirements

### Requirement: Demande d'un fichier d'image
« Importer un fichier… » de la boîte d'images (voir `image-chooser`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension `svg`. Le dossier de départ SHALL être celui de la dernière image importée dans la même fenêtre depuis son ouverture, sinon celui du fichier de la source qui tient la liste du sélecteur : pour la configuration, le dossier de l'application.

#### Scenario: Première image
- **WHEN** l'annuaire est en mode design, et que l'on clique sur « Importer un fichier… »
- **THEN** la présentation demande un fichier à ouvrir, d'extension `svg`, qui part du dossier de l'annuaire

#### Scenario: Image suivante
- **WHEN** l'on a importé un fichier du dossier `Images`, et que l'on clique de nouveau sur « Importer un fichier… »
- **THEN** la demande part du dossier `Images`
