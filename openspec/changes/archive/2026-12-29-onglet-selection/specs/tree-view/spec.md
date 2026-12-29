## MODIFIED Requirements

### Requirement: Réception d'une sélection par l'arbre
Un arbre sans bouton de suivi, ou dont le suivi est inactif, qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qu'il peut montrer, c'est-à-dire le nœud de départ et les objets qu'on atteint depuis lui par des enfants, dépliés ou non, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. L'arbre MUST NOT déplier de nœud, MUST NOT défiler, sauf si sa pile d'onglets le montre pour cet événement (voir `tab-stacks`), et MUST NOT renvoyer d'événement.

#### Scenario: Personne choisie dans la table
- **WHEN** dans l'annuaire, on clique sur la ligne de `Martin` dans la table `personnes`
- **THEN** l'arbre a pour sélection `Martin`, et la ligne de `Martin` y est surlignée

#### Scenario: Personne cachée sous l'annuaire replié
- **WHEN** l'annuaire est replié dans l'arbre, et qu'on clique sur la ligne de `Martin` dans la table `personnes`
- **THEN** l'arbre a pour sélection `Martin`, l'annuaire reste replié, et aucune ligne de l'arbre n'est surlignée

#### Scenario: Objet que l'arbre ne montre pas
- **WHEN** une vue arbre qui part de `/annuaire`, et qui reçoit le canal `c`, reçoit un événement `Select` qui porte la racine et `Dupont`
- **THEN** l'arbre a pour seule sélection `Dupont`

#### Scenario: Suivi inactif
- **WHEN** dans l'éditeur, on rend inactif le bouton de suivi de l'arbre, la classe `Personne` repliée, puis l'arbre reçoit l'attribut `nom` de `Personne`
- **THEN** l'arbre a pour sélection l'attribut `nom`, la classe `Personne` reste repliée, et aucune ligne de l'arbre n'est surlignée
