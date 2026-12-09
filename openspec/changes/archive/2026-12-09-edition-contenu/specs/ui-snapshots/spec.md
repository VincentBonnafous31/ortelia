## ADDED Requirements

### Requirement: Capture du formulaire d'une contrainte
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de `examples/model-editor` dont la source `modele` lit `metamodel.model.json`, après la sélection de la contrainte `bornes` : l'image fait voir le formulaire déclaré de la contrainte, puis le champ `Condition` et ses premières lignes en retrait (`Ou`, `Non`, `Valeur renseignée`, `Comparaison`), avec leurs listes des classes, leurs champs et leurs boutons.

#### Scenario: Formulaire d'une contrainte rendu
- **WHEN** le test de capture du formulaire d'une contrainte s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_constraint`
