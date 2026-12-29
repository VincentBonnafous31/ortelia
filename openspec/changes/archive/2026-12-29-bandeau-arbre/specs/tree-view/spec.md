## ADDED Requirements

### Requirement: Tout déplier
Un arbre dont le widget déclare `expandAll` à `true` SHALL avoir un bouton qui déplie tous ses nœuds dépliables, nœuds intermédiaires compris. La sélection et la ligne courante MUST NOT changer, et aucun événement n'est envoyé.

#### Scenario: Réseau déplié
- **WHEN** un arbre montre un réseau avec ses nœuds intermédiaires repliés, et qu'on demande de tout déplier
- **THEN** l'arbre montre toutes les stations et toutes les zones sous leur nœud, et n'a envoyé aucun événement

### Requirement: Tout replier
Un arbre dont le widget déclare `collapseAll` à `true` SHALL avoir un bouton qui remet ses nœuds dépliés comme à l'ouverture : ceux des niveaux de `expandLevels`, et eux seuls. La sélection MUST NOT changer, et aucun événement n'est envoyé. Si la ligne courante n'est plus montrée, son plus proche ancêtre montré SHALL devenir la ligne courante.

#### Scenario: Retour à l'ouverture
- **WHEN** l'arbre du réseau déclare `"expandLevels": 1`, qu'on déplie tout, puis qu'on demande de tout replier
- **THEN** l'arbre montre le réseau et ses deux nœuds intermédiaires, repliés

#### Scenario: Nœud de départ replié à la main
- **WHEN** on replie le réseau, puis qu'on demande de tout replier
- **THEN** le réseau est de nouveau déplié

#### Scenario: Objet sélectionné caché
- **WHEN** une station est sélectionnée, qu'on demande de tout replier, puis qu'on appuie sur la flèche bas
- **THEN** la station reste sélectionnée après le repli, sans événement envoyé, et la flèche mène à la ligne qui suit `Stations`

### Requirement: Mesure de « Tout déplier »
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, tout déplier SHALL prendre moins de 200 ms. Le programme de mesure de la table SHALL donner cette mesure.

#### Scenario: Mesure du dépliage complet
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** son rapport donne le temps pour tout déplier, qui est de moins de 200 ms

### Requirement: Bandeau d'un arbre
L'interface SHALL dessiner les boutons déclarés d'un arbre au-dessus de ses lignes : tout déplier et tout replier à gauche, le suivi de la sélection à droite. Chacun a une icône d'Ortelia, et son texte (voir `ui-texts`) pour nom d'accessibilité et pour infobulle. Un clic SHALL émettre la demande correspondante, et donner le focus aux lignes de l'arbre. Un arbre sans bouton déclaré MUST NOT avoir de bandeau.

#### Scenario: Boutons de dépliage
- **WHEN** dans un test sans écran, l'arbre de l'annuaire déclare `expandAll` et `collapseAll`, et qu'on clique sur `Tout replier`, puis sur `Tout déplier`
- **THEN** l'interface émet les deux demandes pour l'arbre `arbre`, dans cet ordre, et la flèche bas passe à la ligne suivante de l'arbre

#### Scenario: Aucun bouton déclaré
- **WHEN** l'arbre de l'annuaire ne déclare aucun bouton
- **THEN** ni `Tout déplier`, ni `Tout replier`, ni `Suivre la sélection` n'est montré
