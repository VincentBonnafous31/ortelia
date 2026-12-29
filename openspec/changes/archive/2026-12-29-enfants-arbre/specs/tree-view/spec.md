## ADDED Requirements

### Requirement: Enfants remplacés par les leurs
Les objets d'un enfant déclaré avec `inline` à `true` MUST NOT avoir de ligne : leurs propres enfants SHALL prendre leur place, dans l'ordre, et de même s'ils sont eux-mêmes remplacés. Avec `group`, ces enfants SHALL être sous le nœud intermédiaire de la référence. L'objet de départ a toujours une ligne.

#### Scenario: Capteurs sans leur station
- **WHEN** la présentation de `Reseau` déclare l'enfant `{ "path": "stations", "inline": true }`
- **THEN** les enfants du nœud du réseau sont les capteurs de la première station, puis ceux de la seconde, sans ligne pour les stations

#### Scenario: Capteurs sous un nœud intermédiaire
- **WHEN** cet enfant déclare aussi `"group": true`
- **THEN** le nœud `Stations` a pour enfants tous les capteurs

#### Scenario: Nœud intermédiaire d'un objet remplacé
- **WHEN** les stations sont remplacées, et que la présentation de `Station` déclare l'enfant `{ "path": "capteurs", "group": true }`
- **THEN** le réseau a un nœud `Capteurs` par station, et la flèche gauche, sur l'un d'eux replié, mène au réseau

### Requirement: Sélection et objets remplacés
Un objet remplacé reçu par l'arbre SHALL être ignoré ; si l'arbre suit la sélection, son plus proche ancêtre qui a une ligne SHALL être sélectionné. Après la suppression du dernier capteur d'une station remplacée, l'objet qui prend la place SHALL avoir une ligne.

#### Scenario: Station reçue
- **WHEN** les stations sont remplacées, que l'arbre suit la sélection, et qu'une table envoie une station
- **THEN** le réseau est sélectionné dans l'arbre

#### Scenario: Capteur reçu
- **WHEN** l'arbre suivi est replié, et qu'il reçoit un capteur
- **THEN** le réseau se déplie, et le capteur est surligné

#### Scenario: Dernier capteur supprimé
- **WHEN** on supprime dans l'arbre le seul capteur d'une station remplacée
- **THEN** le réseau est sélectionné
