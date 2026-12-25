# Spec Delta

## ADDED Requirements

### Requirement: Capture de la boîte de synchronisation
La fenêtre de design SHALL avoir un test de capture de la boîte de synchronisation, ouverte sur l'annuaire avec un élément sans libellé, un libellé sans élément et un texte inutilisé.

#### Scenario: Boîte de synchronisation conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_sync_labels`
