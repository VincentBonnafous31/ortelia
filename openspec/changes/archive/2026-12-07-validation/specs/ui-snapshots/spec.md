# Spec Delta

## ADDED Requirements

### Requirement: Capture de l'éditeur avec un problème de validation
L'éditeur de modèles avec un problème de validation SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après le renommage de la classe `Personne` en `2Personne`, appliqué : l'image fait voir la marque d'erreur sur les lignes de l'arbre, de la classe à l'espace de travail, le nombre de problèmes et la marque dans le bandeau, le champ `name` encadré de rouge, et le nombre d'erreurs dans la barre d'état.

#### Scenario: Éditeur avec un problème de validation conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_validation`
