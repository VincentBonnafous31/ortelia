## ADDED Requirements

### Requirement: Réglages d'unité dans l'application de design
Dans la fenêtre de design, la fiche d'un widget `NumberField` SHALL proposer l'unité, le nombre de décimales et la place de l'unité, et celle d'une colonne l'unité et le nombre de décimales. L'unité SHALL se choisir dans la même boîte que celle d'un attribut.

#### Scenario: Unité d'un champ choisie
- **WHEN** on choisit « Nombre » pour le widget du champ `altitude`, l'unité `km` dans sa boîte de choix, la place « Dans une liste », et que l'on applique
- **THEN** la configuration n'a pas d'erreur, et l'aperçu montre l'altitude en kilomètres, avec sa liste

#### Scenario: Colonne arrondie
- **WHEN** on donne une décimale à la colonne `valeur`, et que l'on applique
- **THEN** l'aperçu montre ses nombres avec une décimale
