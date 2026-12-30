# actions

## MODIFIED Requirements

### Requirement: Suppression applicable
Une action `Delete` SHALL s'appliquer quand la sélection du widget n'est pas vide, ne contient pas la racine, et, si l'action déclare `class`, ne contient que des objets de cette classe ou de ses sous-classes. Elle SHALL NOT s'appliquer à un objet d'une liste dont le descripteur déclare `removable: false` dans le jeu de présentations du widget (voir `app-config`) ; l'objet qui tient la liste se supprime toujours, avec elle.

#### Scenario: Personnes sélectionnées
- **WHEN** `Dupont` et `Martin` sont sélectionnés dans la table
- **THEN** l'action `supprimer-personne` s'applique

#### Scenario: Classe différente
- **WHEN** `Annuaire` et `Dupont` sont sélectionnés dans l'arbre
- **THEN** l'action `supprimer-personne` ne s'applique pas

#### Scenario: Racine sélectionnée
- **WHEN** un arbre propose une action `Delete` sans `class`, et que `Racine` est sélectionnée
- **THEN** l'action ne s'applique pas

#### Scenario: Liste dont les objets ne se suppriment pas
- **WHEN** dans une application d'essai, la présentation de `Station` déclare `{ "path": "capteurs", "removable": false }`, et qu'un capteur est sélectionné, seul ou avec un autre objet
- **THEN** l'action `Delete` ne s'applique pas ; elle s'applique à la station seule

#### Scenario: Sélection vide
- **WHEN** rien n'est sélectionné dans la table
- **THEN** l'action `supprimer-personne` ne s'applique pas
