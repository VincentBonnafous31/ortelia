## ADDED Requirements

### Requirement: Capture du formulaire des libellés
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire, le nœud « Libellés » sélectionné. L'image fait voir la table des langues, puis celle des libellés avec ses boutons, son filtre, une colonne par langue et une ligne sélectionnée.

#### Scenario: Formulaire des libellés conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_labels`
