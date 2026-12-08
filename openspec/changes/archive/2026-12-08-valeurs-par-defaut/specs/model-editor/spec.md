# Spec Delta

## ADDED Requirements

### Requirement: Valeurs par défaut de l'éditeur de modèles
Dans l'éditeur de modèles, un objet créé par une action SHALL recevoir les valeurs par défaut que le métamodèle déclare : `abstract` à faux pour une classe, `lowerBound` 0 et `upperBound` 1 pour un attribut ou une référence, `identifier` à faux pour un attribut, `containment` à vrai pour une référence, la sévérité `ERROR` pour une contrainte.

#### Scenario: Attribut créé dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvel-attribut` sur la classe `Personne`
- **THEN** le nouvel attribut a `lowerBound` 0, `upperBound` 1 et `identifier` à faux, sans nom ni type

#### Scenario: Contrainte créée dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-contrainte` sur la classe `Personne`
- **THEN** la nouvelle contrainte a la sévérité `ERROR`, et le formulaire la montre avec la sévérité `ERROR` choisie

#### Scenario: Valeurs écrites dans le fichier du modèle
- **WHEN** dans une copie de l'éditeur de modèles, une référence est créée dans `Personne`, puis le modèle est enregistré
- **THEN** le fichier du modèle contient, pour la nouvelle référence, `"lowerBound": 0`, `"upperBound": 1` et `"containment": true`
