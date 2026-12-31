## ADDED Requirements

### Requirement: Réponse en identifiant
Pour un sélecteur de réponse `Identifier`, « Choisir » SHALL donner l'identifiant de l'objet de la ligne choisie, seul. Une ligne dont l'objet n'a pas d'identifiant SHALL NOT être choisissable, ni la racine. À l'ouverture, la première ligne choisissable qui a pour identifiant la valeur du champ SHALL être dépliée et sélectionnée, quel que soit son niveau.

#### Scenario: Unité choisie
- **WHEN** la boîte montre des grandeurs et leurs unités, et que l'on choisit `degC` sous `temperature`
- **THEN** le champ reçoit `degC`

#### Scenario: Unité actuelle montrée
- **WHEN** le champ vaut `km` à l'ouverture
- **THEN** la ligne `distance` est dépliée, et `km` est sélectionnée

#### Scenario: Valeur inconnue
- **WHEN** le champ vaut `hPa`, qu'aucune ligne ne porte
- **THEN** aucune ligne n'est sélectionnée

### Requirement: Identifiant qui suit un renommage
Quand Appliquer change l'identifiant d'un objet, chaque valeur qui le désigne par un sélecteur de réponse `Identifier` SHALL recevoir le nouvel identifiant, dans la même transaction, sauf si un autre objet choisissable porte l'ancien ou le nouveau.

#### Scenario: Unité de l'application renommée
- **WHEN** l'application déclare l'unité `noeud`, que l'attribut `vitesse` utilise, et qu'on la renomme `kn`
- **THEN** l'unité de `vitesse` devient `kn`
