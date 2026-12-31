## ADDED Requirements

### Requirement: Capture du nœud des unités
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration d'une copie de l'annuaire qui déclare une grandeur et des unités affichées, le nœud `Unités` sélectionné. L'image fait voir la grandeur sélectionnée, ses unités, et l'onglet des unités affichées.

#### Scenario: Nœud des unités conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_units`
