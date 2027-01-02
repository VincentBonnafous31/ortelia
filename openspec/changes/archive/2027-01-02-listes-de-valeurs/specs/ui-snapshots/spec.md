# Spec Delta

## MODIFIED Requirements

### Requirement: Capture de la boîte de création d'un modèle
La fenêtre de design SHALL avoir un test de capture de la boîte de création d'un modèle, ouverte sur un fichier du réseau auquel on a ajouté une liste de listes et une clé jamais renseignée.

#### Scenario: Boîte de création d'un modèle conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_import_model`
