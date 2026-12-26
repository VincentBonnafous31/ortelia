# Spec Delta

## MODIFIED Requirements

### Requirement: Vues reprises
Une vue qui garde son identifiant et son genre de widget SHALL garder sa sélection, ses nœuds dépliés, l'objet qu'elle montre et ses onglets courants, tant qu'elle peut encore les montrer. Toute autre vue SHALL être comme à l'ouverture.

#### Scenario: Sélection gardée
- **WHEN** `Dupont` est sélectionné et montré dans le formulaire, puis que l'ordre des colonnes change
- **THEN** `Dupont` est toujours sélectionné dans la table et montré dans le formulaire

#### Scenario: Onglet gardé
- **WHEN** le second onglet du formulaire d'une personne est montré, puis qu'un champ est ajouté au premier en mode design
- **THEN** le second onglet est toujours montré

#### Scenario: Objet que la vue ne montre plus
- **WHEN** une personne est sélectionnée dans l'arbre, puis que les enfants de l'annuaire sont retirés de sa présentation d'arbre, et l'action qui les crée du menu de l'arbre
- **THEN** l'arbre ne montre plus les personnes, et sa sélection est vide
