## ADDED Requirements

### Requirement: Capture de l'éditeur de modèles
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur `examples/model-editor`, après un clic sur le triangle du nœud `Classe : Annuaire`, qui le déplie, puis un clic sur le nœud `Référence personnes : Personne` : l'image fait voir les libellés de l'arbre et le formulaire de la référence, avec sa borne supérieure montrée `*`.

#### Scenario: Éditeur conforme
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor`
