## ADDED Requirements

### Requirement: Écriture des coordonnées dans l'application de design
Dans la fenêtre de design, la fiche des unités SHALL proposer l'écriture par défaut des coordonnées, et la boîte de choix d'une unité SHALL proposer `dms`.

#### Scenario: Écriture choisie
- **WHEN** on choisit « Degrés, minutes, secondes » dans la fiche des unités, et que l'on applique
- **THEN** la configuration déclare `"coordinates": "dms"`, et l'aperçu montre les coordonnées dans cette écriture
