## MODIFIED Requirements

### Requirement: Création applicable dans une table
Une action `Create` proposée par une table SHALL viser l'objet qui tient la liste de la table : elle s'applique quand cet objet existe et que la référence n'est pas pleine, quelle que soit la sélection. Sans cet objet (un objet du chemin de la table manque, ou une table qui déclare `from` est vide faute d'objet de départ), elle SHALL NOT s'appliquer.

#### Scenario: Table de l'annuaire
- **WHEN** l'annuaire est ouvert, avec ou sans personne sélectionnée
- **THEN** l'action `ajouter-personne` s'applique dans la table `personnes`

#### Scenario: Mesure ajoutée au capteur reçu
- **WHEN** la table `mesures`, qui part de `Capteur`, propose l'action `ajouter-releve`, et qu'on sélectionne le capteur `T1` dans l'arbre, puis une station
- **THEN** l'action s'applique et ajoute un relevé à `T1`, puis elle ne s'applique plus

#### Scenario: Annuaire absent
- **WHEN** l'annuaire a été supprimé du document
- **THEN** l'action `ajouter-personne` ne s'applique pas dans la table `personnes`, et son bouton est grisé
