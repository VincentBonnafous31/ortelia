## ADDED Requirements

### Requirement: Nœud intermédiaire d'une liste
Dans une vue arbre, un enfant déclaré avec `group` à `true` SHALL donner, à sa place, un nœud intermédiaire, dont les enfants sont les objets de la référence. Ce nœud a pour libellé celui de la référence dans la classe de l'objet, et pour icône celle de l'enfant (`icon`), s'il en a une. Il SHALL être montré même sans objet, et est alors une feuille. Il compte pour un niveau de `expandLevels`, et se déplie comme les autres ; son état est gardé par objet et par référence. Dans l'arbre d'une boîte de choix ou d'un champ de contenu, `group` est sans effet.

#### Scenario: Listes du réseau
- **WHEN** la présentation de `Reseau` déclare les enfants `stations` et `zones`, chacun avec `group`
- **THEN** le nœud du réseau a deux enfants, `Stations` et `Zones d'alerte`, et les stations sont sous le premier

#### Scenario: Liste vide
- **WHEN** le réseau n'a pas de zone
- **THEN** le nœud `Zones d'alerte` est montré, sans triangle

#### Scenario: Langue changée
- **WHEN** l'on passe l'application en anglais
- **THEN** le nœud a le libellé anglais de la référence, et reste déplié

### Requirement: Sélection d'un nœud intermédiaire
Un nœud intermédiaire n'est pas un objet. Un clic, ou une flèche, SHALL en faire la ligne courante, surlignée, et vider la sélection de l'arbre, qui l'envoie si elle change. Un Ctrl+clic ou un Maj+clic sur lui vaut un clic. Une plage qui le traverse MUST NOT le contenir. La flèche gauche y mène depuis un de ses objets, et de lui à l'objet qui porte la liste.

#### Scenario: Clic sur un nœud intermédiaire
- **WHEN** une station est sélectionnée, et que l'on clique sur `Stations`
- **THEN** `Stations` est seule surlignée, et l'arbre envoie une sélection vide

#### Scenario: Flèches
- **WHEN** la première station est sélectionnée, et que l'on presse la flèche gauche deux fois, puis la flèche gauche
- **THEN** la ligne courante est `Stations`, puis `Stations` est repliée, puis le réseau est sélectionné

#### Scenario: Objet reçu sous un nœud intermédiaire replié
- **WHEN** l'arbre suit la sélection, `Stations` est replié, et l'arbre reçoit une station
- **THEN** `Stations` est déplié, et la station est surlignée

### Requirement: Actions d'un nœud intermédiaire
Quand un nœud intermédiaire est surligné, une action de création SHALL s'appliquer si elle ajoute à sa liste, et l'objet créé va dans l'objet qui la porte. Les autres actions sur la sélection, suppression comprise, MUST NOT s'appliquer. Un objet créé SHALL être montré : les nœuds au-dessus de lui se déplient.

#### Scenario: Menu d'un nœud intermédiaire
- **WHEN** on fait un clic droit sur `Stations`, et que le menu de l'arbre propose d'ajouter une station, d'ajouter une zone et de supprimer
- **THEN** le menu ne propose que d'ajouter une station, et cette action ajoute une station au réseau, sélectionnée

#### Scenario: Suppression du dernier objet
- **WHEN** on supprime la seule station du réseau
- **THEN** le réseau est sélectionné

### Requirement: Marque d'erreur d'un nœud intermédiaire
Un nœud intermédiaire SHALL avoir la marque la plus grave de ses objets, sans celle des autres listes du même objet.

#### Scenario: Zone en erreur
- **WHEN** une zone a une erreur, et aucune station
- **THEN** `Zones d'alerte` et le réseau ont la marque d'erreur, et `Stations` ne l'a pas
