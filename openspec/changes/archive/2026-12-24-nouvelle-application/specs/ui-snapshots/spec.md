## ADDED Requirements

### Requirement: Capture de la boîte d'erreur d'une application réparable
La boîte d'erreur d'une application réparable SHALL avoir un test de capture, rendu par l'application egui complète, avec ses deux boutons.

#### Scenario: Boîte avec réparation conforme
- **WHEN** on rend la fenêtre d'une copie de l'annuaire dont la classe racine a été renommée dans le modèle, sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `open_error_repair`
