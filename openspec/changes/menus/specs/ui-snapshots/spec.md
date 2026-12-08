# Spec Delta

## ADDED Requirements

### Requirement: Capture d'un sous-menu contextuel
Le sous-menu « Nouveau » du menu contextuel de l'arbre de l'éditeur SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après un clic droit sur le nœud `Classe : Personne` puis l'ouverture du sous-menu `Nouveau` : l'image fait voir le menu, avec le sous-menu, son indicateur, le séparateur et `Supprimer`, et le sous-menu ouvert à côté, avec ses trois créations.

#### Scenario: Sous-menu conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_submenu`
