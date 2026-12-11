## ADDED Requirements

### Requirement: Capture de la boîte de choix d'un chemin
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de `examples/model-editor` dont la source `modele` lit `metamodel.model.json`, après la sélection de la contrainte `facetteMotif` et l'ouverture de la boîte du champ `Chemin` de la ligne `Comparaison` : l'image fait voir la boîte modale, son titre, l'arbre de `DataType` avec la ligne `baseType` dépliée et la ligne `name` sélectionnée, et ses boutons.

#### Scenario: Boîte de choix rendue
- **WHEN** le test de capture de la boîte de choix s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_chooser`
