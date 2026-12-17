# Spec Delta

## MODIFIED Requirements

### Requirement: Bandeau de la table
Une table dont le widget déclare `toolbar` SHALL montrer, sur la ligne de son filtre et avant lui, ses entrées dans l'ordre de `toolbar` (voir `menus`) : un bouton par entrée `Item`, avec le libellé de son action dans la langue courante, un trait vertical par `MenuSeparator`, un bouton déroulant par `Menu`. Un bouton SHALL être grisé quand son action ne s'applique pas. Une table sans `toolbar` SHALL NOT avoir de bouton.

#### Scenario: Bandeau de l'annuaire
- **WHEN** l'annuaire est ouvert en français, sans sélection
- **THEN** la table `personnes` montre les boutons `Ajouter une personne`, actif, puis `Supprimer`, grisé

#### Scenario: Bouton actif après une sélection
- **WHEN** on clique sur la ligne de `Dupont` dans la table `personnes`
- **THEN** le bouton `Supprimer` est actif
