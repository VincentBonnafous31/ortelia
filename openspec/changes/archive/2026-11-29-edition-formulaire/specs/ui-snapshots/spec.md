# ui-snapshots

## ADDED Requirements

### Requirement: Capture de la boîte des modifications non appliquées
La boîte des modifications non appliquées SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, dans l'état de la capture du formulaire, après la saisie de `Anne` dans le champ `Prénom` et un clic sur la ligne de `Martin`.

#### Scenario: Boîte des modifications non appliquées conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `unapplied_changes`

### Requirement: Capture du calendrier
Le calendrier SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/annuaire`, dans l'état de la capture du formulaire, après un clic sur le bouton du calendrier du champ `date_naissance` : l'image fait voir mars 1985, les en-têtes des jours, le 12 marqué, les boutons et les listes du mois et de l'année.

#### Scenario: Calendrier conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `date_picker`
