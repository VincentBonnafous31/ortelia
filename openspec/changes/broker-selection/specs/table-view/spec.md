# Spec Delta

## ADDED Requirements

### Requirement: Sélection par clic
Un clic sur une ligne SHALL la sélectionner seule, à la place de toute la sélection précédente, objets cachés par le filtre compris. Elle SHALL devenir la ligne d'ancrage et la ligne courante.

#### Scenario: Deux clics
- **WHEN** dans l'annuaire, on clique sur la ligne de `Dupont`, puis sur celle de `Martin`
- **THEN** seul `Martin` est sélectionné

### Requirement: Sélection par Ctrl+clic
Un Ctrl+clic sur une ligne SHALL l'ajouter à la sélection si elle n'y est pas, et l'en retirer sinon, sans changer le reste de la sélection. Elle SHALL devenir la ligne d'ancrage et la ligne courante.

#### Scenario: Ajout d'une ligne
- **WHEN** on clique sur la ligne de `Dupont`, puis on fait Ctrl+clic sur celle de `Martin`
- **THEN** `Dupont` et `Martin` sont sélectionnés

#### Scenario: Retrait d'une ligne
- **WHEN** `Dupont` et `Martin` sont sélectionnés, et qu'on fait Ctrl+clic sur la ligne de `Dupont`
- **THEN** seul `Martin` est sélectionné

### Requirement: Sélection d'une plage par Maj+clic
Un Maj+clic sur une ligne SHALL sélectionner, à la place de la sélection précédente, les lignes affichées de la ligne d'ancrage jusqu'à elle, incluses. La ligne d'ancrage SHALL rester la même, et la ligne cliquée SHALL devenir la ligne courante. Sans ligne d'ancrage affichée, un Maj+clic SHALL agir comme un clic. Avec Ctrl et Maj à la fois, Maj l'emporte.

#### Scenario: Plage vers le bas
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on fait Maj+clic sur celle de `Lefebvre`
- **THEN** `Dupont`, `Durand`, `Garcia` et `Lefebvre` sont sélectionnés, et eux seuls

#### Scenario: Plage vers le haut
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Lefebvre`, puis qu'on fait Maj+clic sur celle de `Dupont`
- **THEN** `Dupont`, `Durand`, `Garcia` et `Lefebvre` sont sélectionnés, et eux seuls

#### Scenario: Plage réduite depuis la même ancre
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, qu'on fait Maj+clic sur celle de `Lefebvre`, puis Maj+clic sur celle de `Durand`
- **THEN** `Dupont` et `Durand` sont sélectionnés, et eux seuls

#### Scenario: Ancrage caché par le filtre
- **WHEN** on clique sur la ligne de `Dupont`, qu'on filtre sur `martin`, puis qu'on fait Maj+clic sur la ligne de `Martin`
- **THEN** seul `Martin` est sélectionné

### Requirement: Sélection au clavier
Quand la table a le focus du clavier, la flèche bas SHALL sélectionner seule la ligne affichée qui suit la ligne courante, et la flèche haut celle qui la précède. La ligne atteinte SHALL devenir la ligne d'ancrage et la ligne courante. Sans ligne courante affichée, l'une ou l'autre flèche SHALL sélectionner seule la première ligne. Au bout de la table, la flèche SHALL ne rien changer.

#### Scenario: Flèche bas
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on presse la flèche bas
- **THEN** seul `Durand` est sélectionné

#### Scenario: Flèche haut sur la première ligne
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Bernard`, la première, puis qu'on presse la flèche haut
- **THEN** seul `Bernard` est sélectionné, et la table n'envoie aucun événement pour la flèche

#### Scenario: Sans ligne courante
- **WHEN** l'annuaire est trié par `nom`, que la table n'a pas de ligne courante, et que la présentation reçoit la demande de ligne suivante
- **THEN** seul `Bernard` est sélectionné

### Requirement: Focus de la table
La table SHALL prendre le focus du clavier au clic sur l'une de ses lignes. Tant qu'elle l'a, les flèches haut et bas SHALL servir à la sélection, et non à passer le focus à un autre widget.

#### Scenario: Focus après un clic
- **WHEN** dans un test sans écran, on clique sur la cellule `Dupont`, puis qu'on presse deux fois la flèche bas
- **THEN** l'interface émet une demande de sélection de la ligne de `Dupont`, puis deux demandes de ligne suivante

### Requirement: Défilement jusqu'à la ligne courante
Quand une flèche change la ligne courante, l'interface SHALL faire défiler la table juste assez pour montrer cette ligne.

#### Scenario: Flèche bas sous la dernière ligne visible
- **WHEN** dans un test sans écran, une table de 50 personnes ne montre que ses premières lignes, qu'on clique sur la dernière ligne visible, puis qu'on presse trois fois la flèche bas
- **THEN** la cellule de la ligne sélectionnée est dans la zone visible de la table

### Requirement: Sélection gardée par objet
La sélection SHALL être un ensemble d'objets, et non de positions : elle SHALL rester la même quand le tri, le filtre, l'ordre ou la largeur des colonnes changent.

#### Scenario: Nouveau tri
- **WHEN** `Dupont` est sélectionné dans l'annuaire trié par `nom`, et que l'on trie par `prenom`
- **THEN** `Dupont` est toujours seul sélectionné, et la ligne surlignée est la sienne, à sa nouvelle place

### Requirement: Objet sélectionné caché par le filtre
Un objet sélectionné que le filtre cache SHALL rester sélectionné, sans ligne surlignée, et sa ligne SHALL être de nouveau surlignée quand le filtre la montre. Un changement du filtre MUST NOT envoyer d'événement.

#### Scenario: Personne cachée puis montrée
- **WHEN** `Martin` est sélectionné dans l'annuaire, qu'on filtre sur `dup`, puis qu'on efface le filtre
- **THEN** pendant le filtre, `Martin` est toujours sélectionné, aucune ligne n'est surlignée, et la vue `proprietes` montre toujours `Martin` ; après, la ligne de `Martin` est surlignée

### Requirement: Objet retiré de la sélection
Un objet retiré du document SHALL sortir de la sélection, dès la préparation qui suit la transaction qui l'a retiré.

#### Scenario: Personne supprimée
- **WHEN** `Dupont` et `Martin` sont sélectionnés, puis qu'une transaction du document supprime `Dupont`
- **THEN** après la préparation suivante, seul `Martin` est sélectionné

#### Scenario: Liste remplacée
- **WHEN** `Dupont` est sélectionné, puis que la branche `/annuaire/personnes` est remplacée par une autre liste
- **THEN** après la préparation suivante, rien n'est sélectionné

### Requirement: Envoi de la sélection
Une table qui a un canal d'envoi SHALL y envoyer un événement `Select` à chaque changement de sa sélection, par l'utilisateur ou par le retrait d'objets du document. Les objets SHALL y être dans l'ordre de la liste du document. Elle MUST NOT envoyer d'événement quand sa sélection ne change pas.

#### Scenario: Plage dans l'ordre du document
- **WHEN** l'annuaire est trié par `nom`, qu'on clique sur la ligne de `Dupont`, puis qu'on fait Maj+clic sur celle de `Lefebvre`
- **THEN** le dernier événement envoyé porte `Dupont`, `Durand`, `Lefebvre` et `Garcia`, dans l'ordre du fichier `personnes.json`

#### Scenario: Clic sur la ligne déjà sélectionnée
- **WHEN** `Dupont` est seul sélectionné, et qu'on clique de nouveau sur sa ligne
- **THEN** la table n'envoie aucun événement

#### Scenario: Retrait envoyé
- **WHEN** `Dupont` et `Martin` sont sélectionnés, puis qu'une transaction du document supprime `Dupont`
- **THEN** à la préparation suivante, la table envoie un événement `Select` qui porte le seul objet `Martin`

### Requirement: Surlignage des lignes sélectionnées
La présentation SHALL indiquer, pour chaque ligne affichée, si son objet est sélectionné, et l'interface SHALL surligner les lignes sélectionnées.

#### Scenario: Deux lignes sélectionnées
- **WHEN** l'annuaire est trié par `nom`, et que `Dupont` et `Martin` sont sélectionnés
- **THEN** la deuxième et la sixième ligne sont sélectionnées, et les autres ne le sont pas

### Requirement: Réception d'une sélection
Une table qui reçoit un événement `Select` SHALL remplacer sa sélection par les objets reçus qui sont dans sa liste, objets cachés par le filtre compris, et ignorer les autres. Le premier d'entre eux SHALL devenir la ligne d'ancrage et la ligne courante. La table MUST NOT défiler.

#### Scenario: Table synchronisée
- **WHEN** deux tables des personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, et qu'on sélectionne `Dupont`, puis `Martin` par Ctrl+clic, dans `a`
- **THEN** `b` a pour sélection `Dupont` et `Martin`, et ses lignes sont surlignées

#### Scenario: Objet hors de la liste
- **WHEN** la table `b`, qui reçoit le canal `c`, reçoit un événement `Select` qui porte l'objet `Annuaire` et la personne `Dupont`
- **THEN** `b` a pour seule sélection `Dupont`

#### Scenario: Pas de défilement
- **WHEN** dans un test sans écran, deux tables de 50 personnes, `a` qui envoie sur le canal `c` et `b` qui le reçoit, ne montrent que leurs premières lignes, et que `a` envoie la sélection de la cinquantième personne
- **THEN** `b` a pour sélection la cinquantième personne, et la cellule de sa première ligne est toujours visible

### Requirement: Interactions de sélection traduites en intentions
L'interface SHALL traduire un clic sur une ligne en demande de sélection de cette ligne, avec l'indication de Ctrl et de Maj, et, quand la table a le focus, les flèches haut et bas en demandes de ligne précédente et suivante. Elle SHALL NOT calculer la sélection elle-même.

#### Scenario: Clic, Ctrl+clic et Maj+clic sur des lignes
- **WHEN** dans un test sans écran, l'annuaire étant trié par `nom`, on clique sur la cellule `Dupont`, on fait Ctrl+clic sur la cellule `Martin`, puis Maj+clic sur la cellule `Garcia`
- **THEN** l'interface émet, dans cet ordre, une demande de sélection de la deuxième ligne sans Ctrl ni Maj, de la sixième avec Ctrl, et de la quatrième avec Maj

#### Scenario: Flèches dans le filtre
- **WHEN** dans un test sans écran, on clique dans le champ de filtre, puis qu'on presse la flèche bas
- **THEN** l'interface n'émet aucune demande de ligne suivante
