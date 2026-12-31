## ADDED Requirements

### Requirement: Bornes citées dans l'unité de l'objet
Quand l'attribut lit son unité sur un conteneur, le message d'un problème de facette `min` ou `max` SHALL citer la borne dans l'unité affichée pour l'objet du problème, dans le bandeau d'un formulaire comme dans la vue des problèmes.

#### Scenario: Maximum d'un relevé
- **WHEN** le type de `valeur` a le maximum 100, qu'un relevé d'un capteur en `m/s` vaut 120, et que les vitesses s'affichent en `km/h`
- **THEN** le message cite 360
