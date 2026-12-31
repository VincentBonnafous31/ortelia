## ADDED Requirements

### Requirement: Champ d'unité dans l'application de design
Dans la fenêtre de design, la liste des widgets d'un champ SHALL proposer `UnitField`, « Unité » en français, « Unit » en anglais.

#### Scenario: Widget choisi
- **WHEN** on choisit « Unité » pour le champ `unite`, de type `String`, et que l'on applique
- **THEN** la configuration n'a pas d'erreur, et le champ déclare le widget `UnitField`
