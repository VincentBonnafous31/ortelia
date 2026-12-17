# Spec Delta

## MODIFIED Requirements

### Requirement: Réception d'une sélection par l'arbre
Un arbre sans bouton de suivi, ou dont le suivi est inactif, qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qu'il peut montrer, c'est-à-dire le nœud de départ et les objets qu'on atteint depuis lui par des enfants, dépliés ou non, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. L'arbre MUST NOT déplier de nœud, MUST NOT défiler, et MUST NOT renvoyer d'événement.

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

### Requirement: Défilement de l'arbre jusqu'à la ligne courante
Quand une flèche change la ligne courante, ou qu'une sélection reçue avec le suivi actif la change, l'interface SHALL faire défiler l'arbre juste assez pour montrer cette ligne.

#### Scenario: Flèche bas sous la dernière ligne visible
- **WHEN** dans un test sans écran, l'arbre d'un annuaire de 50 personnes ne montre que ses premières lignes, qu'on clique sur la dernière ligne visible, puis qu'on presse trois fois la flèche bas
- **THEN** la ligne sélectionnée est dans la zone visible de l'arbre

#### Scenario: Personne révélée hors de la zone visible
- **WHEN** dans un test sans écran, l'arbre d'une application d'essai sur un annuaire de 50 personnes, qui suit la sélection, ne montre que ses premières lignes, et reçoit la cinquantième personne
- **THEN** la ligne de la cinquantième personne est sélectionnée et dans la zone visible de l'arbre

## ADDED Requirements

### Requirement: Bouton de suivi de la sélection
Un arbre dont le widget déclare `followSelection` SHALL avoir un bouton de suivi de la sélection, actif ou inactif, dont l'état initial est la valeur de la clé. Un clic le fait passer d'un état à l'autre. Changer l'état MUST NOT changer la sélection, ni déplier de nœud, ni envoyer d'événement : il vaut pour les sélections reçues ensuite.

#### Scenario: État initial
- **WHEN** on ouvre l'éditeur, dont l'arbre déclare `"followSelection": true`, sans état de session
- **THEN** le bouton de suivi de l'arbre est actif

#### Scenario: Bouton basculé
- **WHEN** dans l'éditeur, on clique sur le bouton de suivi de l'arbre
- **THEN** le bouton est inactif, la sélection de l'arbre n'a pas changé, et l'arbre n'a envoyé aucun événement

#### Scenario: Arbre sans bouton
- **WHEN** on ouvre l'annuaire, dont l'arbre ne déclare pas `followSelection`
- **THEN** l'arbre n'a pas de bouton de suivi

### Requirement: Réception d'une sélection suivie
Un arbre dont le suivi est actif qui reçoit un événement `Select` SHALL remplacer chaque objet reçu qu'il ne peut pas montrer par son plus proche ancêtre qu'il peut montrer. Il ignore un objet qui n'en a aucun et garde une seule fois un ancêtre obtenu plusieurs fois. Il sélectionne ces objets et déplie les nœuds au-dessus de chacun. Le premier devient la ligne d'ancrage et la ligne courante. L'arbre MUST NOT renvoyer d'événement.

#### Scenario: Attribut d'une classe repliée
- **WHEN** dans l'éditeur, la classe `Personne` est repliée dans l'arbre, et l'arbre, qui suit la sélection, reçoit l'attribut `nom` de `Personne`
- **THEN** la classe `Personne` est dépliée, l'attribut `nom` est sélectionné, sa ligne est surlignée et c'est la ligne courante, et l'arbre n'a envoyé aucun événement

#### Scenario: Condition d'une contrainte
- **WHEN** l'éditeur est ouvert sur une copie de `examples` dont la source `modele` lit `metamodel.model.json`, et que l'arbre, qui suit la sélection, reçoit une `Comparaison` de la condition de la contrainte `bornes`
- **THEN** l'arbre a pour seule sélection la contrainte `bornes`, dont la ligne est montrée et surlignée

#### Scenario: Deux conditions d'une même contrainte
- **WHEN** dans cette copie, l'arbre, qui suit la sélection, reçoit deux conditions de la contrainte `bornes`
- **THEN** l'arbre a pour seule sélection la contrainte `bornes`

#### Scenario: Objet hors de l'arbre
- **WHEN** une vue arbre qui part de `/annuaire` et qui suit la sélection reçoit un événement `Select` qui porte la racine et `Dupont`
- **THEN** l'arbre a pour seule sélection `Dupont`

### Requirement: Affichage du bouton de suivi
L'interface SHALL dessiner le bouton de suivi en haut de l'arbre, au-dessus de ses lignes, par une icône d'Ortelia. Elle montre s'il est actif et lui donne pour nom d'accessibilité et pour infobulle le texte du suivi de la sélection (voir `ui-texts`). Un clic sur le bouton SHALL émettre la demande de basculer le suivi de cet arbre.

#### Scenario: Bouton de l'éditeur
- **WHEN** dans un test sans écran, l'éditeur est ouvert, puis qu'on clique sur le bouton nommé `Suivre la sélection` de l'arbre
- **THEN** le bouton est montré actif avant le clic, l'interface émet la demande de basculer le suivi de l'arbre `arbre`, et le bouton est montré inactif après
