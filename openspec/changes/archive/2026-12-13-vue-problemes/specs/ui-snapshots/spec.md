# Spec Delta

## ADDED Requirements

### Requirement: Capture de la vue des problèmes
L'éditeur de modèles SHALL avoir un test de capture de la vue des problèmes, par l'application egui complète ouverte sur `examples/model-editor`. On renomme l'attribut `prenom` de `Personne` en `pré nom`, on applique, on replie la classe `Personne`, puis on clique sur la ligne du problème. L'image fait voir le bouton de suivi actif en haut de l'arbre, l'attribut révélé et sélectionné, la table des problèmes et sa ligne sélectionnée, et le formulaire de l'attribut, son champ `name` encadré.

#### Scenario: Vue des problèmes conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_problems`
