## ADDED Requirements

### Requirement: Unité d'une borne citée
Le message d'un problème de facette `min` ou `max` SHALL écrire l'unité après la borne, séparée par une espace, si la valeur en a une : celle dans laquelle la borne est citée. Un champ qui montre une autre unité SHALL NOT changer le message.

#### Scenario: Maximum d'une altitude
- **WHEN** le type de l'altitude, en `m`, a le maximum 9000, que l'altitude est de 9500, et que son champ déclare `"unit": "km"`
- **THEN** le message cite `9000 m`

#### Scenario: Sans unité
- **WHEN** un attribut sans unité a le maximum 20 et la valeur 21
- **THEN** le message cite `20`, sans rien après
