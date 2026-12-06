## ADDED Requirements

### Requirement: Capture de la boîte de suppression d'un objet désigné
La boîte de confirmation de la suppression d'un objet désigné SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après la sélection de `Classe : Personne` dans l'arbre puis le choix de l'action de suppression dans son menu contextuel : l'image fait voir le titre de la boîte, la question, l'annonce, la ligne de la référence `personnes` et les trois boutons.

#### Scenario: Boîte de suppression d'un objet désigné conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_delete_designated`
