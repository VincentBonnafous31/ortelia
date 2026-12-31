## ADDED Requirements

### Requirement: Nombres d'une colonne réglée
L'export CSV SHALL écrire les nombres d'une colonne qui déclare `unit` dans cette unité, que montre l'en-tête, et SHALL NOT tenir compte de `decimals`.

#### Scenario: Colonne en kilomètres
- **WHEN** la colonne `altitude`, en `m` dans le modèle, déclare `"unit": "km"` et `"decimals": 1`, et que l'on exporte l'altitude 1234 avec la virgule comme séparateur décimal
- **THEN** le champ du fichier est `1,234`
