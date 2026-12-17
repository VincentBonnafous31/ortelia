# Spec Delta

## ADDED Requirements

### Requirement: Capture d'une valeur parmi des littéraux
L'éditeur de modèles SHALL avoir un test de capture, rendu par l'application egui complète ouverte sur une copie de `examples/model-editor` dont la classe `Personne` de `annuaire.model.json` a une contrainte de condition `In` de `situation` parmi `MARIE` et `PACSE`, après la sélection de cette contrainte : l'image fait voir la ligne `Valeur parmi`, son chemin, et une case par littéral de `SituationFamiliale`, `MARIE` et `PACSE` cochées.

#### Scenario: Cases des littéraux rendues
- **WHEN** le test de capture d'une valeur parmi des littéraux s'exécute sous Linux avec lavapipe
- **THEN** l'image concorde avec sa référence `model_editor_in_literals`
