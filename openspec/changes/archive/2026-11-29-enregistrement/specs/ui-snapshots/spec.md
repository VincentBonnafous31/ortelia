# ui-snapshots

## ADDED Requirements

### Requirement: Capture de la boîte des modifications non enregistrées
La boîte des modifications non enregistrées SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, dans l'état de la capture du formulaire, après le prénom de `Dupont` changé en `Anne` et appliqué, puis une demande de fermeture : l'image fait voir le titre de la boîte, son texte et ses trois boutons.

#### Scenario: Boîte des modifications non enregistrées conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `unsaved_changes`
