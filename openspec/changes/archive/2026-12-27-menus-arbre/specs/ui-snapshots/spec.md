## ADDED Requirements

### Requirement: Capture de la barre de menus éditée
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire, la fenêtre étant sélectionnée, la barre par défaut écrite et son premier menu sélectionné.

#### Scenario: Barre éditée inchangée
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près
