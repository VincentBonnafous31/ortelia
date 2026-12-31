## ADDED Requirements

### Requirement: Colonnes d'un conteneur enregistrées
L'état de session SHALL désigner une colonne lue sur un conteneur, et un critère de tri sur elle, par sa classe (`of`) et son chemin, celui-ci vide pour le libellé du conteneur. Une colonne enregistrée SHALL NOT être restaurée sur une autre de même chemin et d'une autre classe, ou sans classe.

#### Scenario: Colonnes de même chemin
- **WHEN** la table a les colonnes `{ "of": "Station", "path": "code" }` et `code`, qu'on élargit la première à 200 points, trie par elle, ferme l'application et la rouvre
- **THEN** la première a 200 points et trie la table, et la seconde a gardé sa largeur
