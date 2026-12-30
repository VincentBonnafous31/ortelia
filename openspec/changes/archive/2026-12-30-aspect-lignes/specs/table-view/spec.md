## ADDED Requirements

### Requirement: Hauteur des lignes
Toutes les lignes d'une vue table SHALL avoir la même hauteur, que donnent ses options : 16 points pour `compact`, 20 pour `normal`, 28 pour `medium` et 36 pour `large`. Le défilement jusqu'à une ligne, et les deux lignes qu'une vue garde quand on la réduit, SHALL en tenir compte.

#### Scenario: Quatre hauteurs
- **WHEN** dans un test sans écran, la section table de `Personne` déclare tour à tour `compact`, `normal`, `medium` et `large`
- **THEN** ses lignes ont 16, 20, 28 et 36 points de haut

#### Scenario: Contenu d'une ligne serrée
- **WHEN** dans un test sans écran, une table aux lignes `compact` montre l'icône de l'objet, un texte et une case à cocher
- **THEN** chacun est au milieu de la hauteur de sa ligne, et le texte n'est pas rogné

#### Scenario: Dernière ligne d'une table aux grandes lignes
- **WHEN** dans un test sans écran, une vue basse montre une table de 50 personnes aux grandes lignes, qui suit la sélection, et qu'elle reçoit la cinquantième personne
- **THEN** la cellule de cette personne est entière dans la zone visible de la table

### Requirement: Texte d'une cellule sur plusieurs lignes
Une cellule SHALL montrer son texte sur autant de lignes entières que la hauteur de la ligne en contient : deux pour `large`, une sinon. Le texte SHALL passer à la ligne entre deux mots ; un saut de ligne de la valeur y reste une espace (voir `value-formats`). S'il ne tient pas, il SHALL finir par `…`, et l'infobulle de la cellule le donner en entier. Il SHALL garder l'alignement et le style de la cellule, et être centré en hauteur.

#### Scenario: Commentaire dans une grande ligne
- **WHEN** dans un test sans écran, une cellule aux grandes lignes a un texte une fois et demie plus large que sa colonne
- **THEN** il est écrit en entier, sur deux lignes, dans la hauteur de sa ligne

#### Scenario: Texte plus long que deux lignes
- **WHEN** dans un test sans écran, ce texte est cinq fois plus large que sa colonne
- **THEN** il est écrit sur deux lignes, et finit par `…`

#### Scenario: Texte aligné à droite
- **WHEN** dans un test sans écran, la colonne de ce texte est alignée à droite
- **THEN** ses deux lignes finissent au bord droit de la cellule

#### Scenario: Ligne normale
- **WHEN** dans un test sans écran, une cellule d'une ligne normale a un texte plus large que sa colonne
- **THEN** il est écrit sur une ligne, et finit par `…`

### Requirement: Fond alterné
Une table dont les options déclarent `striped` SHALL avoir une teinte de fond une ligne sur deux, selon la place des lignes et non leur objet. Cette teinte SHALL s'écarter d'au moins 8 niveaux sur 255 du fond de la fenêtre, en thème clair comme en thème sombre, et une case à cocher vide SHALL rester visible dessus. Le fond d'un style et celui de la sélection SHALL la couvrir. Sans `striped`, toutes les lignes SHALL avoir le fond de la fenêtre.

#### Scenario: Une ligne sur deux
- **WHEN** dans un test sans écran, on montre la table des personnes, en thème clair puis en thème sombre
- **THEN** une ligne sur deux a la teinte, d'un bord à l'autre de la table

#### Scenario: Table sans fond alterné
- **WHEN** dans un test sans écran, la section table de `Personne` déclare `"striped": false`
- **THEN** aucune ligne n'a la teinte

## MODIFIED Requirements

### Requirement: Options d'une table
Une vue table SHALL avoir les options d'une seule section `table` : celle de la classe affichée, déclarée par elle ou par sa plus proche classe mère, sinon celle de la première classe concrète de la liste qui en a une, dans l'ordre du modèle ; dans le jeu de présentations de la vue. Sans aucune section, elle SHALL avoir les options par défaut : ni filtre, ni nombre d'éléments, ni icône de l'objet, ni filtre par colonne, ni filtre préparé, ni colonnes au choix ; un en-tête, un tri, des colonnes que l'on élargit et déplace, des réglages gardés, des lignes de hauteur normale et un fond alterné. La table du document des problèmes SHALL avoir un filtre, le nombre d'éléments et un en-tête.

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
