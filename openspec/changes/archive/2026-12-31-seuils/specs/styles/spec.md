## ADDED Requirements

### Requirement: Style cité par une courbe
Un seuil et une série d'une courbe SHALL pouvoir citer un style de l'application (voir `chart-view`). Un style cité par une courbe seule SHALL NOT donner l'avertissement d'un style inutilisé. Un style inconnu MUST être refusé, avec une erreur qui cite la vue et le style.

#### Scenario: Style d'un seuil seul
- **WHEN** le style `gel` n'est cité que par un seuil d'une courbe
- **THEN** l'application s'ouvre sans avertissement

#### Scenario: Style d'un seuil inconnu
- **WHEN** un seuil de la vue `courbe` cite le style `gele`, absent de `styles`
- **THEN** la vérification échoue avec une erreur qui cite `courbe` et `gele`, située à la clé `style` du seuil
