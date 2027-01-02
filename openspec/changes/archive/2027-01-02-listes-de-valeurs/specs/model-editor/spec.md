# Spec Delta

## ADDED Requirements

### Requirement: Valeurs distinctes dans l'éditeur
Dans l'éditeur, le formulaire d'un attribut SHALL avoir une case `Valeurs distinctes` (`Distinct values` en anglais) pour `unique`, montrée seulement quand la borne supérieure est `*` ou au moins 2, ou quand elle est cochée.

#### Scenario: Case montrée
- **WHEN** dans l'éditeur, on sélectionne l'attribut `prenom`, puis saisit `*` dans le champ `Borne supérieure`
- **THEN** la case `Valeurs distinctes`, absente avant, est montrée, décochée

#### Scenario: Case gardée
- **WHEN** elle est cochée, et que la borne supérieure redevient 1
- **THEN** la case reste montrée, et l'attribut appliqué a un avertissement sur `unique`

## MODIFIED Requirements

### Requirement: Valeurs par défaut de l'éditeur de modèles
Dans l'éditeur de modèles, un objet créé par une action SHALL recevoir les valeurs par défaut que le métamodèle déclare : `abstract` à faux pour une classe, `lowerBound` 0 et `upperBound` 1 pour un attribut ou une référence, `identifier` et `unique` à faux pour un attribut, `containment` et `ordered` à vrai pour une référence, la sévérité `ERROR` pour une contrainte.

#### Scenario: Attribut créé dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvel-attribut` sur la classe `Personne`
- **THEN** le nouvel attribut a `lowerBound` 0, `upperBound` 1, `identifier` et `unique` à faux, sans nom ni type

#### Scenario: Contrainte créée dans l'éditeur
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-contrainte` sur la classe `Personne`
- **THEN** la nouvelle contrainte a la sévérité `ERROR`, et le formulaire la montre avec la sévérité `ERROR` choisie

#### Scenario: Valeurs écrites dans le fichier du modèle
- **WHEN** dans une copie de l'éditeur de modèles, une référence est créée dans `Personne`, puis le modèle est enregistré
- **THEN** le fichier du modèle contient, pour la nouvelle référence, `"lowerBound": 0`, `"upperBound": 1`, `"containment": true` et `"ordered": true`

#### Scenario: Référence créée ordonnée
- **WHEN** dans l'éditeur de modèles, on déclenche l'action `nouvelle-reference` sur la classe `Personne`
- **THEN** la nouvelle référence a `ordered` à vrai, et le formulaire la montre avec la case `Ordonnée` cochée
