## ADDED Requirements

### Requirement: Capture du formulaire d'une table
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire. On sélectionne la table de la présentation de `Personne`. L'image fait voir dans l'arbre les enfants de cette présentation, et dans le formulaire les colonnes en table, sous leurs en-têtes.

#### Scenario: Formulaire de table conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_table_form`
