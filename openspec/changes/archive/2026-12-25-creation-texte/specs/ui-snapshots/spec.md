# Spec Delta

## ADDED Requirements

### Requirement: Capture de la boîte de création
La fenêtre de design SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur la configuration et le modèle de l'annuaire, l'action `ajouter-personne` sélectionnée et la boîte « Nouveau texte » ouverte. L'image fait voir la clé, un champ par langue, et derrière la boîte le bouton de création du champ `Libellé`.

#### Scenario: Boîte de création conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `design_new_text`
