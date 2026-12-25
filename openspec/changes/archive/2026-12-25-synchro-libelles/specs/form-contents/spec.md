# Spec Delta

## ADDED Requirements

### Requirement: Bandeau d'un contenu en table
Les entrées `toolbar` d'un widget `ContentTable` SHALL être montrées après les boutons de la table, comme dans le bandeau d'une table, et une entrée dont l'action ne s'applique pas SHALL être désactivée.

#### Scenario: Action choisie
- **WHEN** dans un test sans écran, on clique sur l'entrée d'une action `SaveAll` citée par ce bandeau, avec une modification à enregistrer
- **THEN** l'intention de cette action est émise

#### Scenario: Sans bandeau
- **WHEN** le widget ne déclare pas `toolbar`
- **THEN** la table n'a que ses propres boutons
