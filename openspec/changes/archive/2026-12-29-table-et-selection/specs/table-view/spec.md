## ADDED Requirements

### Requirement: Suivi de la sélection reçue
Une table dont le widget déclare `followSelection` SHALL avoir, à droite de son bandeau, un bouton `Suivre la sélection`, le même que celui d'un arbre, qui se clique pour changer d'état. Tant qu'il est actif, la table qui reçoit un événement `Select` SHALL défiler juste assez pour montrer sa ligne courante, une fois. Un objet caché par le filtre reste caché, et la table ne défile pas : son filtre MUST NOT changer. Rendre le bouton actif ne fait rien défiler avant l'événement suivant.

#### Scenario: Ligne reçue montrée
- **WHEN** dans un test sans écran, deux tables de 50 personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit et le suit, ne montrent que leurs premières lignes, et que `a` envoie la sélection de la cinquantième personne
- **THEN** la cellule de cette personne est visible dans `b`

#### Scenario: Suivi inactif
- **WHEN** on rend inactif le bouton de `b`, et que `a` envoie la sélection de la cinquantième personne
- **THEN** `b` la sélectionne et ne défile pas

#### Scenario: Personne cachée par le filtre
- **WHEN** `b` est filtrée par `dup`, et que `a` envoie la sélection de `Martin`
- **THEN** `b` garde son filtre et ses lignes, et a `Martin` pour sélection

### Requirement: Liste de l'objet reçu
Une table qui déclare `from` SHALL montrer la liste que son chemin atteint depuis un objet de départ, donné par chaque événement `Select` qu'elle reçoit. Un objet reçu de la classe `from`, ou d'une sous-classe, est son propre objet de départ ; un objet reçu qui est dans une liste atteinte par ce chemin a pour objet de départ celui de cette liste. Quand les objets reçus ont tous le même objet de départ, la table SHALL montrer sa liste, et sélectionner ceux des objets reçus qui y sont. Sinon, quand aucun objet n'est reçu, avant le premier événement, et quand l'objet de départ n'est plus dans le document, elle SHALL être vide. Les colonnes, le tri, le filtre et les largeurs restent quand la liste change. Changer de liste MUST NOT envoyer d'événement.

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

### Requirement: Lignes de la table dans la hauteur de la vue
Les lignes d'une table SHALL défiler dans la hauteur de sa vue, si basse soit-elle : toute ligne peut être montrée entière, dès que la vue a la place d'une ligne sous ses en-têtes.

#### Scenario: Table basse
- **WHEN** dans un test sans écran, une fenêtre de 170 points de haut montre une table de 50 personnes qui suit la sélection, et qu'elle reçoit la cinquantième personne
- **THEN** la cellule de cette personne est dans la zone visible de la table

## MODIFIED Requirements

### Requirement: Lignes de la table
Une vue table SHALL afficher une ligne par objet de la liste désignée par son chemin de données, depuis la racine ou depuis l'objet reçu (voir « Liste de l'objet reçu »), dans l'ordre de la liste tant qu'aucun tri ni filtre ne s'applique.

#### Scenario: Personnes de l'annuaire
- **WHEN** la table de `test-data/annuaire` est calculée, sans tri ni filtre
- **THEN** elle a dix lignes, dans l'ordre de `personnes.json`, la première étant Marie Dupont

### Requirement: Réception d'une sélection
Une table qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qui sont dans sa liste, objets cachés par le filtre compris, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. La table MUST NOT défiler, sauf si elle suit la sélection (voir « Suivi de la sélection reçue »), ou si sa pile d'onglets la montre pour cet événement (voir `tab-stacks`).

#### Scenario: Table synchronisée
- **WHEN** deux tables des personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, et qu'on sélectionne `Dupont`, puis `Martin` par Ctrl+clic, dans `a`
- **THEN** `b` a pour sélection `Dupont` et `Martin`, et ses lignes sont surlignées

#### Scenario: Objet hors de la liste
- **WHEN** la table `b`, qui reçoit le canal `c`, reçoit un événement `Select` qui porte l'objet `Annuaire` et la personne `Dupont`
- **THEN** `b` a pour seule sélection `Dupont`

#### Scenario: Pas de défilement
- **WHEN** dans un test sans écran, deux tables de 50 personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, ne montrent que leurs premières lignes, et que `a` envoie la sélection de la cinquantième personne
- **THEN** `b` a pour sélection la cinquantième personne, et la cellule de sa première ligne est toujours visible
