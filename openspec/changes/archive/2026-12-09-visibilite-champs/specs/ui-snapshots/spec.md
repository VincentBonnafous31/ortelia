## ADDED Requirements

### Requirement: Capture du formulaire d'un type de donnée
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après la sélection du type de donnée `TexteLong` de l'annuaire : l'image fait voir le formulaire déclaré du type de donnée, avec le champ `Nom`, la liste `Type de base` qui montre `String`, et le seul groupe `Chaîne` dans son cadre, sans place laissée au groupe `Nombre` masqué.

#### Scenario: Formulaire d'un type de donnée rendu
- **WHEN** le test de capture du formulaire d'un type de donnée s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_data_type`
