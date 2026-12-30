## ADDED Requirements

### Requirement: Lignes d'une table cachée
Le système SHALL ne calculer les lignes d'une vue table (tri, filtres, icônes et styles qui comparent un objet à ses voisins) que si aucun onglet ne la cache, à toute profondeur. Montrée de nouveau, elle SHALL avoir les lignes du document présent, avec son tri et ses filtres. Tant qu'elle est cachée, sa sélection SHALL suivre le document et les canaux comme celle d'une table montrée. Le programme de mesure de la table SHALL donner le temps d'une modification du document avec une table triée et filtrée cachée par un onglet.

#### Scenario: Modification pendant que la table est cachée
- **WHEN** la table de l'annuaire, filtrée par `dup`, est cachée par un onglet, et qu'une autre personne reçoit le nom `Dupuis`
- **THEN** les lignes de la table ne sont pas calculées, puis, quand on montre son onglet, elles le sont une fois et contiennent cette personne

#### Scenario: Onglet dans un onglet
- **WHEN** la table est l'onglet courant d'une pile, elle-même dans un onglet qui n'est pas courant, et que le document change
- **THEN** ses lignes ne sont pas calculées

#### Scenario: Retour sans modification
- **WHEN** on cache la table puis on la montre de nouveau, sans rien modifier
- **THEN** ses lignes ne sont pas calculées de nouveau

#### Scenario: Personne supprimée pendant que la table est cachée
- **WHEN** la personne sélectionnée dans la table cachée est supprimée du document
- **THEN** la table envoie sa nouvelle sélection, vide, sans attendre d'être montrée

#### Scenario: Suppression demandée pour une table cachée
- **WHEN** une action supprime la personne sélectionnée d'une table cachée dont le document a changé
- **THEN** la personne de la ligne suivante, dans l'ordre du tri de la table, est sélectionnée
