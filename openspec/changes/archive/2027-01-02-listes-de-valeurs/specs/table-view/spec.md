# Spec Delta

## ADDED Requirements

### Requirement: Colonne d'une liste de valeurs
Une colonne SHALL pouvoir montrer un attribut à plusieurs valeurs (voir `value-formats`). Son tri SHALL comparer les premières valeurs, puis les deuxièmes, et ainsi de suite, dans l'ordre de leur type ; une liste qui commence une autre plus longue SHALL la précéder, et une ligne sans valeur venir en dernier. Le filtre de texte SHALL chercher dans toutes les valeurs, même celles que la cellule ne montre pas.

#### Scenario: Tri
- **WHEN** quatre stations ont pour `seuils` `2`, puis `1, 3`, puis `1`, puis rien, et que l'on trie par `seuils` croissant
- **THEN** l'ordre est `1`, `1, 3`, `2`, puis la station sans valeur

#### Scenario: Filtre de texte
- **WHEN** une station a 150 `tags`, dont le dernier est `phare`, et que l'on saisit `phare` dans le filtre
- **THEN** sa ligne reste

### Requirement: Filtre d'une colonne de listes
Le filtre d'une colonne de listes SHALL avoir la forme de celui d'une colonne du même type (voir « Colonne filtrée par ses valeurs » et « Colonne filtrée par des bornes »), appliqué à chaque valeur. Il SHALL proposer chaque valeur des listes une fois, avec le nombre de lignes qui l'ont, et garder une ligne dont au moins une valeur est gardée. Avec des bornes, il SHALL garder une ligne dont au moins une valeur est entre elles.

#### Scenario: Valeurs proposées
- **WHEN** trois stations ont pour `tags` `cote, vent`, puis `vent`, puis rien, et que l'on ouvre le filtre de `tags`
- **THEN** il propose `cote` avec une ligne, `vent` avec deux, et `Aucune valeur` avec une

#### Scenario: Une seule valeur gardée
- **WHEN** on décoche `(tout)`, puis coche `cote`
- **THEN** seule la première station est montrée

#### Scenario: Valeur décochée
- **WHEN** toutes les valeurs sont cochées, et que l'on décoche `vent`
- **THEN** la première station reste montrée, pour `cote`, et la deuxième ne l'est plus

#### Scenario: Bornes
- **WHEN** deux stations ont pour `seuils` `1, 10` et `1, 3`, et que l'on saisit les bornes 5 et 20
- **THEN** seule la première est montrée

#### Scenario: Valeur entre les bornes
- **WHEN** une station a pour `seuils` `1, 10`, et que l'on saisit les bornes 4 et 6
- **THEN** elle n'est pas montrée : aucune de ses valeurs n'est entre ces bornes

## MODIFIED Requirements

### Requirement: Colonnes déduites du modèle
Si ni une classe concrète de la liste ni aucune de ses classes mères ne déclare de table, ou si celle de la plus proche ne déclare pas de colonne, ses colonnes SHALL être ses attributs, ceux à plusieurs valeurs et hérités compris, dans l'ordre du modèle (attributs des classes mères d'abord), avec la largeur, l'alignement et le format par défaut de leur type.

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

#### Scenario: Attribut à plusieurs valeurs
- **WHEN** `app.json` ne déclare aucune table pour `Station`, dont `tags` est une liste de textes
- **THEN** la table a une colonne `tags`, à la place de cet attribut dans le modèle
