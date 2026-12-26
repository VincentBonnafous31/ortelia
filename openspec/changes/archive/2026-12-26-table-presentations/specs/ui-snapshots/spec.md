## ADDED Requirements

### Requirement: Capture de la table des présentations
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, le nœud `Présentations` et la ligne de `Personne` étant sélectionnés.

#### Scenario: Table des présentations inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près
