# Spec Delta

## MODIFIED Requirements

### Requirement: Contraintes et conditions dans l'éditeur
Dans l'arbre de l'éditeur, une contrainte SHALL n'avoir aucun enfant. La présentation de `Constraint` SHALL déclarer son formulaire : `Nom`, `Sévérité` et `Message`, puis `Condition`, qui montre la condition en lignes (voir `form-contents`), où elle se crée, se modifie et se retire. Chaque classe de condition SHALL garder son libellé de classe, nom de la classe dans les lignes, et le libellé par genre de ses objets, que montrent les boîtes.

#### Scenario: Contrainte du métamodèle
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et qu'on déplie la classe `Class`
- **THEN** la ligne `Contrainte : cycleHeritage` n'a pas de triangle, et l'arbre ne montre aucune condition

#### Scenario: Formulaire d'une contrainte
- **WHEN** dans cette copie, on sélectionne la contrainte `bornes` de `Feature`
- **THEN** le formulaire montre, dans l'ordre, `Nom` de valeur `bornes`, `Sévérité` sans valeur, `Message` de valeur `contrainte-bornes`, puis `Condition`, dont la première ligne est `Ou`, et aucun champ `Propriété`

#### Scenario: Libellés d'une comparaison
- **WHEN** dans cette copie, on prépare le libellé des conditions de `bornes` et de `cycleHeritage` (voir `object-labels`)
- **THEN** la condition de `bornes` a le libellé `Ou`, ses deuxième et troisième conditions `Comparer : upperBound = -1` et `Comparer : lowerBound ≤ upperBound`, et celle de `cycleHeritage` `Non`, qui contient `Cycle : superClass`

#### Scenario: Libellés en anglais
- **WHEN** la langue courante passe à `en`
- **THEN** les mêmes conditions ont les libellés `Or`, `Compare: upperBound = -1`, `Not` et `Cycle: superClass`

#### Scenario: Sévérité modifiée
- **WHEN** on sélectionne la contrainte `cycleHeritage`, change sa sévérité en `WARNING` et applique
- **THEN** la contrainte a la sévérité `WARNING` dans le document
