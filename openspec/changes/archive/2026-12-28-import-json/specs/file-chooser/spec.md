# Spec Delta

## ADDED Requirements

### Requirement: Demande du fichier d'un modèle à créer
L'action `ImportModel` (voir `model-from-file`) SHALL émettre une demande de fichier à ouvrir, de filtre l'extension `json`, qui part du dossier de l'application éditée. La réponse SHALL lancer la déduction ; une annulation SHALL ne rien changer.

#### Scenario: Fichier demandé
- **WHEN** l'annuaire est en mode design, et que l'on choisit « Créer le modèle depuis un fichier JSON… »
- **THEN** la présentation demande un fichier à ouvrir, de filtre `Fichiers JSON` (`json`), qui part du dossier de l'annuaire

#### Scenario: Demande annulée
- **WHEN** la demande est annulée
- **THEN** aucune boîte ne s'ouvre, et le modèle est inchangé
