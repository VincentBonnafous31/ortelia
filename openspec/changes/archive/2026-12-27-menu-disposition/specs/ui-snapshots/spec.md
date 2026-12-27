# Spec Delta

## ADDED Requirements

### Requirement: Capture du menu de la disposition
Le menu de la disposition SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de l'annuaire en mode design, le sous-menu « Ajouter une vue » de la vue `personnes` étant ouvert et cette vue entourée.

#### Scenario: Menu de la disposition inchangé
- **WHEN** on exécute les tests de capture sous Linux
- **THEN** l'image est identique à la référence, aux tolérances près
