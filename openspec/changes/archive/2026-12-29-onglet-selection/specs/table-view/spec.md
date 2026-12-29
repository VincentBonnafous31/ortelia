## MODIFIED Requirements

### Requirement: Réception d'une sélection
Une table qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qui sont dans sa liste, objets cachés par le filtre compris, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. La table MUST NOT défiler, sauf si sa pile d'onglets la montre pour cet événement (voir `tab-stacks`).

#### Scenario: Table synchronisée
- **WHEN** deux tables des personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, et qu'on sélectionne `Dupont`, puis `Martin` par Ctrl+clic, dans `a`
- **THEN** `b` a pour sélection `Dupont` et `Martin`, et ses lignes sont surlignées

#### Scenario: Objet hors de la liste
- **WHEN** la table `b`, qui reçoit le canal `c`, reçoit un événement `Select` qui porte l'objet `Annuaire` et la personne `Dupont`
- **THEN** `b` a pour seule sélection `Dupont`

#### Scenario: Pas de défilement
- **WHEN** dans un test sans écran, deux tables de 50 personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, ne montrent que leurs premières lignes, et que `a` envoie la sélection de la cinquantième personne
- **THEN** `b` a pour sélection la cinquantième personne, et la cellule de sa première ligne est toujours visible
