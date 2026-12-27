# Spec Delta

## ADDED Requirements

### Requirement: Demande d'un fichier de données existant
« Choisir… » de la configuration d'une vue (voir `view-configuration`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension `json`, qui part du dossier de l'application. La réponse SHALL aller aux réglages de cette vue, sans lire le fichier ; une annulation les laisse inchangés, et une réponse pour une vue supprimée entre-temps SHALL être ignorée.

#### Scenario: Fichier demandé
- **WHEN** l'annuaire sans source est en mode design, qu'on ajoute une vue, et qu'on choisit un fichier existant, puis « Choisir… »
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier de l'application

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** la vue montre toujours sa configuration, sans fichier choisi
