## ADDED Requirements

### Requirement: Coordonnée dans l'éditeur de modèle
Le formulaire d'un type de donnée SHALL proposer sa coordonnée, « Latitude » ou « Longitude », parmi ses propriétés de nombre.

#### Scenario: Type déclaré latitude
- **WHEN** on choisit « Latitude » pour le type `Latitude`, de base `Float` et d'unité `deg`, et que l'on applique
- **THEN** le modèle enregistré donne à ce type `"coordinate": "latitude"`, sans erreur
