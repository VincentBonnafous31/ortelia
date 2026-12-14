## ADDED Requirements

### Requirement: Capture des modèles importés
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de `examples` dont la source `modele` lit `editor.model.json`. On déplie le nœud `Modèles importés`, puis on sélectionne la référence `model` de `Workspace`. L'image fait voir le nœud et la ligne `Modèle (ortelia:metamodel)`, et le formulaire de la référence, dont la liste du champ `Type` montre `Classe : Model`.

#### Scenario: Modèles importés conformes
- **WHEN** on rend cette fenêtre sur la plateforme de rendu retenue
- **THEN** l'image concorde avec sa référence `model_editor_imports`
