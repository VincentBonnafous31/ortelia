## ADDED Requirements

### Requirement: Capture de l'éditeur avec un avertissement
L'éditeur de modèles SHALL avoir un test de capture, par l'application egui complète ouverte sur `examples/model-editor`, après avoir coché `Identifiant` pour l'attribut `prenom` de `Personne`, sélectionné, et appliqué : l'image fait voir la marque d'avertissement de l'attribut à l'espace de travail, le nombre d'avertissements et la marque du bandeau, le champ `Borne inférieure` encadré, et la barre d'état.

#### Scenario: Éditeur avec un avertissement conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_constraint_warning`
