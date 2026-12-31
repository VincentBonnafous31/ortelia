## MODIFIED Requirements

### Requirement: Liste de l'objet reçu
Une table qui déclare `from` SHALL montrer la liste, ou les listes rassemblées, que son chemin atteint depuis un objet de départ, donné par les objets reçus : chacun, s'il est de la classe `from` ou d'une sous-classe, sinon celui d'où le chemin l'atteint. Elle SHALL y sélectionner les objets reçus. Elle SHALL être vide avant le premier événement, quand cet objet n'est pas le même pour tous, et quand il n'est plus dans le document. Changer de liste SHALL garder colonnes, tri, filtre et largeurs, sans rien envoyer.

#### Scenario: Capteur sélectionné
- **WHEN** l'arbre envoie sur un canal que reçoit la table `mesures`, qui part de `Capteur`, et qu'on y sélectionne le capteur `T1`, puis `T2`
- **THEN** la table montre les mesures de `T1`, puis celles de `T2`, sans sélection

#### Scenario: Autre objet sélectionné
- **WHEN** on sélectionne ensuite une station dans l'arbre
- **THEN** la table est vide

#### Scenario: Mesure reçue
- **WHEN** la table reçoit une mesure de `T1`, envoyée par une autre vue
- **THEN** elle montre les mesures de `T1`, et cette mesure est sélectionnée

#### Scenario: Capteurs différents
- **WHEN** l'événement porte `T1` et `T2`, ou une mesure de chacun
- **THEN** la table est vide

#### Scenario: Mesure sélectionnée dans la table
- **WHEN** la table montre les mesures de `T1`, envoie et reçoit le même canal, et qu'on y clique sur une mesure
- **THEN** elle montre toujours les mesures de `T1`, et le formulaire montre la mesure

#### Scenario: Tri gardé
- **WHEN** la table est triée par instant décroissant et filtrée par `2026`, et qu'on sélectionne un autre capteur
- **THEN** les mesures de ce capteur sont triées et filtrées de même

#### Scenario: Capteur supprimé
- **WHEN** la table montre les mesures de `T1`, et qu'on supprime `T1`
- **THEN** la table est vide, puis montre la liste de l'objet que l'arbre sélectionne, s'il est un capteur

#### Scenario: Listes rassemblées de l'objet reçu
- **WHEN** une table déclare `from` `Reseau` et les données `/stations/interventions`, et reçoit une intervention
- **THEN** elle montre les interventions de toutes les stations de son réseau, et cette intervention est sélectionnée

## ADDED Requirements

### Requirement: Liste gardée quand la sélection se vide
Une table qui déclare `from` et reçoit un événement sans objet SHALL vider sa sélection. Elle SHALL garder sa liste si la vue qui l'envoie montre la liste du même objet de départ, ou celle d'un objet contenu dans celui-ci ; sinon elle SHALL être vide.

#### Scenario: Sélection vidée
- **WHEN** deux tables montrent les mesures de `T1`, qu'une mesure est sélectionnée dans la première, et qu'on l'en retire par Ctrl+clic
- **THEN** la seconde montre toujours les mesures de `T1`, sans sélection, et aucun onglet ne change

#### Scenario: Sélection vidée ailleurs
- **WHEN** une table montre les mesures de `T1`, sélectionné dans l'arbre, et qu'on l'en retire par Ctrl+clic
- **THEN** la table est vide

#### Scenario: Sélection vidée dans une liste rassemblée
- **WHEN** une table montre les mesures de tous les capteurs d'une station, une autre celles de `T1`, un de ces capteurs, et qu'on retire de la sélection la seule mesure sélectionnée dans la seconde
- **THEN** la première montre toujours les mesures de la station, sans sélection
