# Spec Delta

## MODIFIED Requirements

### Requirement: Classes proposées par une ligne
Une ligne SHALL commencer par la liste des classes concrètes que la référence accepte, son type et ses sous-classes, dans l'ordre du modèle, chacune nommée par le libellé de la classe dans la langue courante, à défaut par son nom. La classe de l'objet de la ligne y est choisie.

#### Scenario: Classes d'une condition
- **WHEN** la contrainte `bornes` est sélectionnée dans cette copie
- **THEN** la liste de la ligne `Ou` propose `Comparaison`, `Valeur parmi`, `Valeur renseignée`, `Comparaison d'attributs`, `Instance d'une classe`, `Unicité`, `Cycle`, `Et`, `Ou` et `Non`, et `Ou` y est choisie

#### Scenario: Classes en anglais
- **WHEN** la langue courante passe ensuite à `en`
- **THEN** la même liste propose `Comparison`, `Value among`, `Value set`, `Comparison of attributes`, `Instance of a class`, `Uniqueness`, `Cycle`, `And`, `Or` et `Not`
