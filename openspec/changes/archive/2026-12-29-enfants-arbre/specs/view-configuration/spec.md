## ADDED Requirements

### Requirement: Création sans contenant à sélectionner
La configuration d'un arbre MUST NOT proposer une création dans la liste d'un objet remplacé par ses enfants, sauf si cette liste a un nœud intermédiaire. La suppression des objets de la liste reste proposée.

#### Scenario: Liste d'un objet remplacé
- **WHEN** les groupes de la racine sont déclarés avec `inline`, et leur liste `membres` sans `group`
- **THEN** l'arbre propose la suppression d'une personne, et aucune création

#### Scenario: Liste sous un nœud intermédiaire
- **WHEN** la liste `membres` est déclarée avec `group`
- **THEN** l'arbre propose aussi la création d'une personne
