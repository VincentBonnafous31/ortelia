## ADDED Requirements

### Requirement: Capture de la table des actions
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, le nœud `Actions` et la ligne de `ajouter-personne` étant sélectionnés.

#### Scenario: Table des actions inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près
