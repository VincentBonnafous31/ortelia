## ADDED Requirements

### Requirement: Coordonnées dans un export CSV
Une coordonnée affichée en `dms` SHALL être exportée en CSV en degrés décimaux, avec toutes ses décimales.

#### Scenario: Colonne en DMS
- **WHEN** on exporte en CSV, avec le point pour les décimales, une table dont la latitude 48,4442 s'affiche `48°26'39,12" N`
- **THEN** le fichier contient `48.4442`
