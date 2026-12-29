## ADDED Requirements

### Requirement: Options d'une table
Une vue table SHALL avoir les options d'une seule section `table` : celle de la classe affichée, déclarée par elle ou par sa plus proche classe mère, sinon celle de la première classe concrète de la liste qui en a une, dans l'ordre du modèle ; dans le jeu de présentations de la vue. Sans aucune section, elle SHALL avoir les options par défaut : ni filtre, ni nombre d'éléments, ni icône de l'objet, un en-tête. La table du document des problèmes SHALL avoir un filtre, le nombre d'éléments et un en-tête.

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

### Requirement: Icône de l'objet d'une ligne
Une table dont les options déclarent `objectIcon` SHALL montrer, avant la première colonne, l'icône de l'objet de chaque ligne, celle de sa présentation (voir `icons`). Un objet sans icône laisse la place vide. Cette place MUST NOT être une colonne : elle ne se trie, ne se déplace ni ne s'élargit, et l'état de session n'en dit rien.

#### Scenario: Icône d'une station
- **WHEN** la section table de `Personne` déclare `objectIcon`, et que sa section icône donne `personne` par défaut
- **THEN** chaque ligne donne l'icône `personne`, et la table a les mêmes colonnes que sans l'option

#### Scenario: Icône qui compare des voisins
- **WHEN** une règle de l'icône compare un objet aux autres de sa liste
- **THEN** ce qu'elle choisit est calculé une fois par révision du document, et non à chaque image

### Requirement: En-tête masqué
Une table dont les options déclarent `header` à `false` SHALL NOT montrer d'en-têtes. Elle SHALL garder le tri et l'ordre des colonnes de sa présentation : aucun geste ne les rendrait à l'utilisateur.

#### Scenario: Table sans en-tête
- **WHEN** dans un test sans écran, la section table de `Personne` déclare `"header": false`
- **THEN** aucun en-tête n'est présent, les lignes sont triées par `nom`, et un clic sur une ligne la sélectionne

### Requirement: Dessin du bandeau d'une table
L'interface SHALL dessiner sur une ligne, au-dessus des en-têtes, les boutons d'une table, son filtre, son nombre d'éléments et son bouton de suivi, pour ceux qu'elle a. Une table qui n'en a aucun SHALL NOT avoir de bandeau : ses lignes en prennent la place.

#### Scenario: Table sans bandeau
- **WHEN** dans un test sans écran, une table n'a ni bouton, ni filtre, ni nombre d'éléments, ni suivi
- **THEN** son en-tête est en haut de la vue

#### Scenario: Nombre d'éléments seul
- **WHEN** dans un test sans écran, la section table de `Personne` ne déclare que l'option `counter`
- **THEN** le texte `10` est présent, et aucun champ de filtre

## MODIFIED Requirements

### Requirement: Colonnes déduites du modèle
Si ni une classe concrète de la liste ni aucune de ses classes mères ne déclare de table, ou si celle de la plus proche ne déclare pas de colonne, ses colonnes SHALL être ses attributs monovalués, hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), avec la largeur, l'alignement et le format par défaut de leur type.

#### Scenario: Annuaire sans présentation
- **WHEN** `app.json` ne déclare aucune présentation pour `Personne`
- **THEN** la table a neuf colonnes : `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`

#### Scenario: Présentation sans table
- **WHEN** la présentation de `Personne` ne déclare qu'un libellé, et que `Personne` n'a pas de classe mère
- **THEN** la table a les neuf colonnes déduites du modèle

#### Scenario: Attributs des sous-classes
- **WHEN** `app.json` ne déclare aucune table pour `Mesure`, abstraite, ni pour ses sous-classes `Releve` et `Lacune`
- **THEN** la table a l'attribut de `Mesure`, puis ceux que `Releve` ajoute, puis ceux que `Lacune` ajoute

#### Scenario: Table sans colonne déclarée
- **WHEN** la section table de `Personne` ne déclare que `filter`
- **THEN** la table a les neuf colonnes déduites du modèle

### Requirement: Tri initial
Au démarrage, la table SHALL être triée selon le tri de l'état de session de sa vue, s'il est restauré (voir `session-state`), même vide ; sinon selon le `sort` de la table de la classe affichée, s'il y en a un ; sinon selon celui de la première classe concrète de la liste dont la table en a un ; sinon dans l'ordre de la liste. Un critère sur un attribut sans colonne SHALL être ignoré. Une table sans en-tête MUST NOT reprendre le tri de l'état de session.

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

### Requirement: Filtre global
Une table dont les options déclarent `filter` SHALL avoir un filtre de texte. Le texte saisi est plié comme pour le tri, puis découpé en mots aux espaces ; une ligne SHALL être gardée si chaque mot apparaît dans le texte affiché, plié, d'au moins une de ses colonnes. Un filtre vide ou fait d'espaces garde toutes les lignes.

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

### Requirement: Filtre et tri combinés
Le filtre SHALL s'appliquer à l'ordre trié : les lignes gardées restent dans l'ordre du tri. Une table dont les options déclarent `counter` SHALL fournir le nombre de lignes affichées et le nombre total d'objets de la liste ; sans filtre, le seul nombre d'objets.

#### Scenario: Compteur
- **WHEN** le filtre ne garde que trois des dix personnes
- **THEN** la table annonce `3 / 10`

#### Scenario: Compteur sans filtre
- **WHEN** les options de la table déclarent `counter` sans `filter`
- **THEN** la table annonce `10`

### Requirement: Affichage du view-model de la table
L'interface SHALL afficher les en-têtes, leurs indicateurs de tri, le texte des cellules, les cases à cocher, l'icône des lignes et le compteur fournis par la présentation.

#### Scenario: Table de l'annuaire affichée
- **WHEN** dans un test sans écran, l'application de `test-data/annuaire` dessine une image
- **THEN** les en-têtes `Nom` et `Prénom`, la cellule `Dupont` et le compteur `10 / 10` sont présents
