## ADDED Requirements

### Requirement: Borne d'une coordonnée citée
Le message d'une borne non respectée par une coordonnée affichée en `dms` SHALL citer cette borne dans la même écriture, et dans l'unité de la vue si c'est un formulaire qui le montre.

#### Scenario: Latitude trop grande
- **WHEN** les coordonnées s'affichent en `dms`, et qu'une latitude vaut 95 pour un maximum de 90
- **THEN** le message cite `90°00'00" N`
