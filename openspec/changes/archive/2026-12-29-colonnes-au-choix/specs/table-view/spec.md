## ADDED Requirements

### Requirement: Colonnes masquées
Une colonne que la section table déclare `hidden` SHALL être masquée au départ : la table SHALL NOT en montrer l'en-tête ni les cellules, et garder sa place parmi les autres. Une colonne que plusieurs classes partagent est masquée au départ si toutes la déclarent ainsi. Le tri initial SHALL pouvoir porter sur une colonne masquée. Dans les intentions de l'interface, le rang d'une colonne est celui qu'elle a parmi les colonnes montrées.

#### Scenario: Colonne masquée au départ
- **WHEN** la section table de `Personne` a les colonnes `nom`, `taille` masquée et `prenom`
- **THEN** la table montre `nom` puis `prenom`, et un clic sur le deuxième en-tête trie par `prenom`

#### Scenario: Tri par une colonne masquée
- **WHEN** cette section trie par `taille` décroissante
- **THEN** la première ligne est la personne la plus grande, et aucun en-tête n'a d'indicateur de tri

#### Scenario: Colonne partagée masquée par une seule classe
- **WHEN** `Releve` et `Lacune` ont chacune la colonne `instant`, et que seule celle de `Lacune` est masquée
- **THEN** la table des mesures montre la colonne `instant`

### Requirement: Colonnes au choix
Une vue table dont les options déclarent `columnChoice` SHALL laisser montrer et masquer chacune de ses colonnes. Elle SHALL proposer celles de sa section table, puis les autres propriétés des classes concrètes de sa liste : leurs attributs, hérités compris, puis leurs références sans contenance, masquées au départ, avec la largeur, l'alignement et le format par défaut de leur type. Deux classes partagent une colonne de même nom. Une colonne masquée puis montrée SHALL retrouver sa place et sa largeur. Masquer une colonne SHALL retirer du tri son critère, si la table se trie. La dernière colonne montrée SHALL NOT pouvoir être masquée. Sans `columnChoice`, la table SHALL NOT proposer de choix.

#### Scenario: Propriété sans colonne montrée
- **WHEN** la section table de `Personne` déclare `columnChoice` et les colonnes `nom` et `prenom`, et que l'on montre `taille`
- **THEN** la table a les colonnes `nom`, `prenom` et `taille`, avec les tailles de chacun

#### Scenario: Propriétés proposées
- **WHEN** l'on demande les colonnes au choix de cette table
- **THEN** ce sont `nom` et `prenom`, montrées, puis les sept autres attributs de `Personne`, masqués

#### Scenario: Référence sans contenance proposée
- **WHEN** une classe a une référence sans contenance que sa section table ne déclare pas
- **THEN** elle est proposée après les attributs, et ses cellules montrent les identifiants des objets désignés

#### Scenario: Place retrouvée
- **WHEN** l'on élargit `nom` à 200 points, le masque, puis le montre
- **THEN** `nom` est de nouveau la première colonne, large de 200 points

#### Scenario: Tri d'une colonne masquée
- **WHEN** la table est triée par `nom` puis `prenom`, et que l'on masque `nom`
- **THEN** elle est triée par `prenom` seul

#### Scenario: Dernière colonne montrée
- **WHEN** l'on masque `prenom`, puis `nom`
- **THEN** `nom` reste montré

#### Scenario: Colonnes sans choix
- **WHEN** la section table de `Personne` ne déclare pas `columnChoice`, et qu'une intention masque `nom`
- **THEN** la table ne propose aucune colonne, et `nom` reste montré

### Requirement: Colonnes rétablies
Une vue table dont les colonnes sont au choix SHALL pouvoir les rétablir : celles que montre sa présentation, dans leur ordre et avec leur largeur. Le filtre SHALL être gardé, et le tri aussi, sauf un critère sur une colonne alors masquée.

#### Scenario: Colonnes rétablies
- **WHEN** l'on montre `taille`, la met en première position, élargit `nom`, trie par `taille` puis `nom`, puis rétablit les colonnes
- **THEN** la table a les colonnes `nom` et `prenom`, avec leurs largeurs de départ, et est triée par `nom`

### Requirement: Menu des colonnes
Dans une vue table dont les colonnes sont au choix, un clic droit sur un en-tête SHALL ouvrir un menu avec une case par colonne au choix, dans l'ordre de la table, nommée par son en-tête, puis « Rétablir les colonnes » (« Reset columns » en anglais). Cocher ou décocher une case SHALL laisser le menu ouvert. La case de la dernière colonne montrée SHALL être inactive. Quand la fenêtre est trop basse pour toutes les cases, elles SHALL défiler, et « Rétablir les colonnes » rester visible. Sans choix, un clic droit sur un en-tête SHALL NOT ouvrir de menu.

#### Scenario: Case décochée
- **WHEN** dans un test sans écran, on fait un clic droit sur l'en-tête `Nom`, puis on décoche `Nom` dans le menu
- **THEN** l'interface émet l'intention de masquer cette colonne, l'en-tête `Nom` n'est plus là, et le menu est toujours ouvert

#### Scenario: Colonnes rétablies par le menu
- **WHEN** dans ce menu, on clique sur « Rétablir les colonnes »
- **THEN** l'interface émet l'intention de rétablir les colonnes, et le menu se ferme

#### Scenario: Clic droit sans choix
- **WHEN** dans un test sans écran, on fait un clic droit sur un en-tête d'une table sans `columnChoice`
- **THEN** aucun menu n'est ouvert, et la table n'est pas triée

#### Scenario: Menu plus haut que la fenêtre
- **WHEN** dans un test sans écran, la fenêtre a 180 points de haut, et que l'on fait un clic droit sur l'en-tête `Nom` d'une table à neuf colonnes au choix
- **THEN** « Rétablir les colonnes » est dans la fenêtre

## MODIFIED Requirements

### Requirement: Tri initial
Au démarrage, la table SHALL être triée selon le tri de l'état de session de sa vue, s'il est restauré (voir `session-state`), même vide ; sinon selon le `sort` de la table de la classe affichée, s'il y en a un ; sinon selon celui de la première classe concrète de la liste dont la table en a un ; sinon dans l'ordre de la liste. Un critère sur un attribut sans colonne SHALL être ignoré. Une table qui ne se trie pas (`sortable` faux, ou sans en-tête) MUST NOT reprendre le tri de l'état de session.

#### Scenario: Tri initial de l'annuaire
- **WHEN** la présentation de `Personne` déclare le tri `nom` croissant, sans état de session
- **THEN** la première ligne est Bernard et la dernière Robert

#### Scenario: Tri de l'état de session
- **WHEN** la présentation de `Personne` déclare le tri `nom` croissant, et que l'état de session restauré enregistre le tri `nom` décroissant
- **THEN** la première ligne est Robert et la dernière Bernard

#### Scenario: Tri retiré par l'utilisateur
- **WHEN** la présentation de `Personne` déclare le tri `nom` puis `prenom`, et que l'état de session restauré enregistre un tri vide
- **THEN** la table est dans l'ordre de la liste

#### Scenario: Tri d'une sous-classe
- **WHEN** `Mesure` ne déclare pas de table, et que celle de sa sous-classe `Releve` est triée par `instant` décroissant
- **THEN** la table des mesures est triée par `instant` décroissant, lacunes comprises

### Requirement: Tri sur une colonne
Si les options de la table ne déclarent pas `sortable` à `false`, un clic simple sur un en-tête SHALL trier sur cette seule colonne, en remplaçant le tri en cours. Les clics suivants sur la même colonne SHALL faire passer son sens de croissant à décroissant, puis à sans tri, puis de nouveau à croissant.

#### Scenario: Cycle du tri
- **WHEN** on clique trois fois sur l'en-tête `nom` d'une table sans tri
- **THEN** la table est triée par nom croissant, puis décroissant, puis revient à l'ordre de la liste

#### Scenario: Remplacement du tri
- **WHEN** la table est triée par `nom` puis `prenom`, et qu'on clique sur `date_naissance`
- **THEN** la table n'est plus triée que par `date_naissance` croissant

#### Scenario: Table qui ne se trie pas
- **WHEN** la section table de `Personne` déclare `"sortable": false` et le tri `nom`, et que l'on clique sur l'en-tête `prenom`
- **THEN** la table reste triée par `nom`, dont l'en-tête garde son indicateur de tri

### Requirement: Largeur des colonnes
Chaque colonne SHALL avoir une largeur : celle de l'état de session de sa vue, s'il est restauré et l'enregistre (voir `session-state`), sinon celle de sa présentation, sinon une largeur par défaut selon son type, augmentée de la place de l'icône si la colonne montre une icône et sa valeur. Si les options de la table ne déclarent pas `resizable` à `false`, l'utilisateur SHALL pouvoir élargir ou rétrécir une colonne. Son redimensionnement SHALL changer la largeur de cette colonne seulement, et cette largeur SHALL la suivre quand elle change de place.

#### Scenario: Largeur qui suit sa colonne
- **WHEN** on élargit la colonne `nom` à 200 points, puis qu'on la déplace en troisième position
- **THEN** la colonne `nom` a toujours 200 points de large, et les autres colonnes gardent leur largeur

#### Scenario: Largeur par défaut avec une icône
- **WHEN** la colonne `situation` déclare une icône et pas de largeur
- **THEN** elle est plus large que sans icône, de la place de l'icône

#### Scenario: Largeur de l'état de session
- **WHEN** la présentation donne 140 points à la colonne `nom`, et que l'état de session restauré lui en donne 180
- **THEN** la colonne `nom` a 180 points de large

#### Scenario: Largeurs fixes
- **WHEN** la section table de `Personne` déclare `"resizable": false`, et qu'une intention donne 200 points à `nom`
- **THEN** `nom` garde la largeur de sa présentation

### Requirement: Ordre des colonnes
Si les options de la table ne déclarent pas `movable` à `false`, on SHALL pouvoir déplacer une colonne en glissant son en-tête sur une autre position. Les autres colonnes gardent leur ordre relatif ; le tri et le filtre restent inchangés.

#### Scenario: Déplacement d'une colonne
- **WHEN** on dépose l'en-tête de `date_naissance` (troisième) avant celui de `nom` (premier)
- **THEN** l'ordre des colonnes devient `date_naissance`, `nom`, `prenom`, et les lignes ne changent pas

#### Scenario: Colonne déplacée par-dessus une colonne masquée
- **WHEN** la table a `nom`, `taille` masquée et `prenom`, que l'on dépose `nom` sur `prenom`, puis que l'on montre `taille`
- **THEN** l'ordre des colonnes est `taille`, `prenom`, `nom`

#### Scenario: Colonnes fixes
- **WHEN** la section table de `Personne` déclare `"movable": false`, et que dans un test sans écran on glisse l'en-tête `Prénom` sur celui de `Nom`
- **THEN** l'ordre des colonnes n'a pas changé

### Requirement: Filtre global
Une table dont les options déclarent `filter` SHALL avoir un filtre de texte. Le texte saisi est plié comme pour le tri, puis découpé en mots aux espaces ; une ligne SHALL être gardée si chaque mot apparaît dans le texte affiché, plié, d'au moins une de ses colonnes montrées. Un filtre vide ou fait d'espaces garde toutes les lignes.

#### Scenario: Deux mots dans deux colonnes
- **WHEN** on saisit `marie dup` dans le filtre de l'annuaire
- **THEN** seule la ligne de Marie Dupont reste

#### Scenario: Recherche dans le texte affiché
- **WHEN** on saisit `1985` dans le filtre, et que la date de naissance s'affiche `12/03/1985`
- **THEN** la ligne de Marie Dupont reste

#### Scenario: Recherche dans le libellé d'un énuméré
- **WHEN** le littéral `PACSE` a pour libellé `Pacsé(e)` et qu'on saisit `pacsé`
- **THEN** seule la personne pacsée reste

#### Scenario: Cases à cocher ignorées
- **WHEN** on saisit `true` dans le filtre, et qu'aucun texte affiché ne contient `true`
- **THEN** aucune ligne ne reste, bien que des personnes aient `contact_autorise` à vrai

#### Scenario: Table sans filtre
- **WHEN** les options de la table ne déclarent pas `filter`
- **THEN** elle ne donne pas de filtre à l'interface

#### Scenario: Colonne masquée
- **WHEN** le filtre `1985` ne trouve qu'une date de naissance, et que l'on masque la colonne `date_naissance`
- **THEN** aucune ligne ne reste ; elle revient quand on montre de nouveau la colonne

### Requirement: En-tête masqué
Une table dont les options déclarent `header` à `false` SHALL NOT montrer d'en-têtes. Elle SHALL garder le tri, l'ordre et le choix des colonnes de sa présentation : aucun geste ne les rendrait à l'utilisateur.

#### Scenario: Table sans en-tête
- **WHEN** dans un test sans écran, la section table de `Personne` déclare `"header": false`
- **THEN** aucun en-tête n'est présent, les lignes sont triées par `nom`, et un clic sur une ligne la sélectionne

### Requirement: Options d'une table
Une vue table SHALL avoir les options d'une seule section `table` : celle de la classe affichée, déclarée par elle ou par sa plus proche classe mère, sinon celle de la première classe concrète de la liste qui en a une, dans l'ordre du modèle ; dans le jeu de présentations de la vue. Sans aucune section, elle SHALL avoir les options par défaut : ni filtre, ni nombre d'éléments, ni icône de l'objet, ni colonnes au choix ; un en-tête, un tri, des colonnes que l'on élargit et déplace, et des réglages gardés. La table du document des problèmes SHALL avoir un filtre, le nombre d'éléments et un en-tête.

#### Scenario: Options de la classe affichée
- **WHEN** `Mesure`, abstraite, a une section table sans colonne qui déclare `filter`, et que ses sous-classes `Releve` et `Lacune` ont chacune la leur, avec des colonnes et sans option
- **THEN** la table des mesures a un filtre, et les colonnes de `Releve` et de `Lacune`

#### Scenario: Options d'une sous-classe
- **WHEN** `Mesure` n'a pas de section table, et que celle de `Releve`, sa première sous-classe, déclare `counter`
- **THEN** la table des mesures a le nombre d'éléments

#### Scenario: Aucune section
- **WHEN** aucune de ces classes n'a de section table
- **THEN** la table n'a ni filtre ni nombre d'éléments, et ses en-têtes sont montrés

#### Scenario: Table des problèmes
- **WHEN** une vue table montre le document des problèmes
- **THEN** elle a un filtre et le nombre d'éléments
