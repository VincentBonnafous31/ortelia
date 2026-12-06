## ADDED Requirements

### Requirement: Capture de la liste des cibles d'une référence
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après la sélection de l'attribut `taille` de `Personne` et un clic sur la liste de son champ `Type` : l'image fait voir la liste ouverte, avec l'icône et le libellé de chaque candidat, et celui de la valeur courante, `Type de base : Float`, marqué choisi.

#### Scenario: Liste des cibles conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_reference_list`
