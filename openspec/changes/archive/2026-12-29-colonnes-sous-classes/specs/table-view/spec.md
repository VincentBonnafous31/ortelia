## ADDED Requirements

### Requirement: Colonne partagée par plusieurs classes
Deux classes d'une même liste SHALL partager la colonne de leurs propriétés de même nom : chaque ligne y montre celle de sa classe, avec le format, l'icône et le masquage de valeur que déclare la table de sa classe. La largeur et l'alignement SHALL être ceux de la première classe qui les déclare. Une ligne dont la classe n'a pas la propriété, ou dont la table ne la montre pas, SHALL y avoir une cellule vide.

#### Scenario: Cellule vide
- **WHEN** la table des mesures a une colonne `cause`, que seule `Lacune` a
- **THEN** la ligne d'un relevé y est vide, et celle d'une lacune montre sa cause

#### Scenario: Même nom dans deux classes
- **WHEN** deux sous-classes déclarent chacune un attribut `valeur`
- **THEN** la table a une seule colonne `valeur`, où chaque ligne montre l'attribut de sa classe

#### Scenario: Icône d'une seule classe
- **WHEN** la colonne `instant` n'a une icône que dans la table de `Lacune`
- **THEN** seules les lignes des lacunes ont une icône, et toutes les valeurs de la colonne restent alignées

#### Scenario: Valeur masquée d'une seule classe
- **WHEN** seule la table de `Lacune` masque la valeur de la colonne `instant`
- **THEN** la ligne d'une lacune montre son icône seule, que sa valeur nomme pour un lecteur d'écran, et celle d'un relevé montre sa valeur

### Requirement: Tri d'une colonne partagée
Une ligne sans valeur dans la colonne triée, parce que sa classe n'a pas la propriété ou qu'elle n'est pas renseignée, SHALL être à la fin, dans les deux sens. Des valeurs de types différents SHALL être groupées par type.

#### Scenario: Tri sur l'attribut d'une sous-classe
- **WHEN** on trie la table des mesures par `valeur`, croissant puis décroissant
- **THEN** les relevés sont dans l'ordre demandé, et les lacunes restent à la fin

#### Scenario: Types différents
- **WHEN** une colonne partagée montre un entier pour une classe et une date pour l'autre, et qu'on la trie
- **THEN** les entiers sont ensemble, dans l'ordre, et les dates aussi

#### Scenario: Énumérés différents
- **WHEN** une colonne partagée montre un énuméré pour une classe et un autre pour la seconde, et qu'on la trie
- **THEN** les littéraux de chaque énuméré sont ensemble, dans l'ordre de leur déclaration

## MODIFIED Requirements

### Requirement: Colonnes de la présentation
Les colonnes SHALL être celles de chaque classe concrète que la liste accepte, la classe affichée et ses sous-classes, dans l'ordre du modèle. Pour chacune, elles SHALL être celles de la table de la classe la plus proche, elle-même puis ses classes mères, qui en déclare une (voir `class-presentations`), dans leur ordre ; celles que les classes précédentes ont déjà SHALL être partagées (voir « Colonne partagée par plusieurs classes »). Si aucune sous-classe n'est concrète, ce sont celles de la classe affichée. Quand l'état de session de la vue est restauré, l'ordre des colonnes SHALL être celui qu'il enregistre (voir `session-state`).

#### Scenario: Colonnes configurées
- **WHEN** la présentation de `Personne` déclare les colonnes `nom`, `prenom` et `date_naissance`
- **THEN** la table a ces trois colonnes, dans cet ordre

#### Scenario: Présentation héritée
- **WHEN** la classe affichée n'a pas de présentation et que sa classe mère en a une, qui déclare une table
- **THEN** la table a les colonnes de la présentation de la classe mère

#### Scenario: Table héritée malgré une présentation sans table
- **WHEN** la classe affichée a une présentation qui ne déclare qu'un formulaire, et que sa classe mère déclare une table
- **THEN** la table a les colonnes de la table de la classe mère

#### Scenario: Colonnes de deux sous-classes
- **WHEN** la liste accepte `Releve`, dont la table a les colonnes `instant` et `valeur`, et `Lacune`, dont la table a `instant` et `cause`
- **THEN** la table a les colonnes `instant`, `valeur` et `cause`

#### Scenario: Table de la classe mère seule
- **WHEN** seule leur classe mère `Mesure` déclare une table, de colonne `instant`
- **THEN** la table a la seule colonne `instant`

### Requirement: Colonnes déduites du modèle
Si ni une classe concrète de la liste ni aucune de ses classes mères ne déclare de table, ses colonnes SHALL être ses attributs monovalués, hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), avec la largeur, l'alignement et le format par défaut de leur type.

#### Scenario: Annuaire sans présentation
- **WHEN** `app.json` ne déclare aucune présentation pour `Personne`
- **THEN** la table a neuf colonnes : `nom`, `prenom`, `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription` et `notes`

#### Scenario: Présentation sans table
- **WHEN** la présentation de `Personne` ne déclare qu'un libellé, et que `Personne` n'a pas de classe mère
- **THEN** la table a les neuf colonnes déduites du modèle

#### Scenario: Attributs des sous-classes
- **WHEN** `app.json` ne déclare aucune table pour `Mesure`, abstraite, ni pour ses sous-classes `Releve` et `Lacune`
- **THEN** la table a l'attribut de `Mesure`, puis ceux que `Releve` ajoute, puis ceux que `Lacune` ajoute

### Requirement: Texte des en-têtes
L'en-tête d'une colonne SHALL être le libellé de son attribut, cherché pour la classe affichée si elle a cet attribut, sinon pour la première classe qui l'a. Si l'attribut déclare une unité, elle SHALL suivre le libellé entre parenthèses ; dans une colonne partagée, seulement si toutes les classes ont la même.

#### Scenario: En-tête avec unité
- **WHEN** la colonne `taille`, d'unité `m`, a pour libellé `Taille`
- **THEN** son en-tête est `Taille (m)`

#### Scenario: Unités différentes
- **WHEN** deux sous-classes ont chacune un attribut `valeur`, l'un en `mm`, l'autre en `degC`, qui partagent une colonne
- **THEN** son en-tête n'a pas d'unité

### Requirement: Tri initial
Au démarrage, la table SHALL être triée selon le tri de l'état de session de sa vue, s'il est restauré (voir `session-state`), même vide ; sinon selon le `sort` de la table de la classe affichée, s'il y en a un ; sinon selon celui de la première classe concrète de la liste dont la table en a un ; sinon dans l'ordre de la liste. Un critère sur un attribut sans colonne SHALL être ignoré.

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
