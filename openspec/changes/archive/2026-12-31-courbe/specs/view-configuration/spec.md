## MODIFIED Requirements

### Requirement: Genre d'une vue
La configuration SHALL proposer cinq genres : table, arbre, formulaire, courbe et vide. Table, arbre et courbe SHALL être grisés, avec la raison, sans classe racine ; table SHALL l'être aussi quand aucune liste n'est accessible depuis la racine, et courbe quand aucune liste du modèle n'a de quoi faire une courbe.

#### Scenario: Annuaire
- **WHEN** la vue `personnes` de l'annuaire montre sa configuration
- **THEN** les cinq genres sont actifs, et table est choisi

#### Scenario: Modèle sans date
- **WHEN** aucune classe du modèle n'a d'attribut de temps, et qu'une vue montre sa configuration
- **THEN** courbe est grisé, et la raison dit qu'aucune liste n'a une date et un nombre

#### Scenario: Sans classe racine
- **WHEN** on ajoute une vue dans une application neuve, dont le modèle est vide
- **THEN** table, arbre et courbe sont grisés, la raison demande de choisir la classe racine dans la fenêtre de design, et vide est choisi

## ADDED Requirements

### Requirement: Données d'une courbe proposées
Pour une courbe, la configuration SHALL proposer, parmi les listes d'une table que son chemin atteint sans traverser de liste, celles des objets reçus comprises, celles dont une classe a de quoi faire une série : un attribut `DateTime` ou `Date`, et un attribut `Float` ou `Int`. Les listes qui ont un instant SHALL précéder celles qui n'ont qu'une date, puis celles qui ont un nombre décimal celles qui n'ont qu'un entier ; la première est choisie au départ.

#### Scenario: Réseau de stations météo
- **WHEN** on choisit le genre courbe pour une vue ajoutée au réseau de stations météo
- **THEN** les données choisies au départ sont `Capteur de la sélection : /mesures (Mesure)`, et `/zones` n'est pas proposé

### Requirement: Série d'une courbe remplie
Appliquer le genre courbe, ou d'autres données à une courbe, SHALL écrire sa série : la première classe, parmi celle de la liste puis ses sous-classes, qui a de quoi en faire une, avec son premier instant, sinon sa première date, et son premier nombre décimal, sinon son premier entier. La configuration SHALL annoncer que les séries déclarées seront perdues, quand les données ou le genre d'une courbe changent.

#### Scenario: Courbe des mesures
- **WHEN** on applique une courbe de `/mesures`, depuis le capteur de la sélection, en partageant la sélection de l'arbre
- **THEN** le widget a la série `Releve`, `instant`, `valeur`, la configuration est sans erreur, et la vue montre la courbe du capteur sélectionné dans l'arbre

#### Scenario: Courbe changée en table
- **WHEN** on choisit le genre table pour cette courbe
- **THEN** un avertissement dit que ses séries seront perdues

### Requirement: Lacune d'une courbe remplie
Avec la série, Appliquer SHALL écrire une lacune, si une autre de ces classes, sans nombre, a deux attributs de temps : le premier en est le début, le second la fin.

#### Scenario: Lacunes des mesures
- **WHEN** on applique cette courbe de `/mesures`
- **THEN** le widget a la lacune `Lacune`, de `instant` à `fin`
