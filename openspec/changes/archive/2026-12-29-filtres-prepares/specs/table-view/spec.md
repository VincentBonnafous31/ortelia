## ADDED Requirements

### Requirement: Filtres préparés
Une vue table dont la section déclare des filtres préparés SHALL en proposer la liste, dans leur ordre et sous leur libellé, après « Toutes les lignes » (`All rows` en anglais). L'utilisateur SHALL en choisir un seul, ou « Toutes les lignes ». À l'ouverture, celui que la section déclare `active` SHALL être choisi, et sinon « Toutes les lignes ». La table SHALL ne garder que les lignes dont l'objet respecte la condition du filtre choisi ; un objet qui n'est pas de la classe de la section ne la respecte pas. Ce filtre SHALL s'ajouter au filtre de texte et à ceux des colonnes, dont les valeurs proposées SHALL être celles des lignes qu'il garde. Le choix SHALL suivre l'objet : une modification qui rend la condition vraie ou fausse montre ou cache sa ligne.

#### Scenario: Filtre choisi
- **WHEN** la section table de `Personne` déclare le filtre `maries`, sur `situation` égale à `MARIE`, et que l'utilisateur le choisit
- **THEN** la table ne montre que Dupont, Durand et Moreau ; elle montre de nouveau les dix personnes quand il choisit « Toutes les lignes »

#### Scenario: Actif à l'ouverture
- **WHEN** ce filtre est déclaré `active`, et que l'annuaire s'ouvre
- **THEN** la table ne montre que Dupont, Durand et Moreau, et ce filtre est choisi dans la liste

#### Scenario: Avec les autres filtres
- **WHEN** le filtre `maries` est choisi, que la colonne `taille` est bornée à partir de `1,7`, et que le filtre de texte est `mor`
- **THEN** la table ne montre que Moreau

#### Scenario: Valeurs d'une colonne
- **WHEN** le filtre `maries` est choisi, et que l'on ouvre le filtre de la colonne `situation`
- **THEN** il ne propose que `Marié(e)`, avec trois lignes

#### Scenario: Objet modifié
- **WHEN** le filtre `maries` est choisi, et que la situation de Durand devient `VEUF`
- **THEN** la table ne montre plus que Dupont et Moreau

#### Scenario: Liste de plusieurs classes
- **WHEN** `Mesure` n'a pas de section table, que celle de `Releve`, sa première sous-classe, déclare un filtre préparé sur sa qualité, et que l'utilisateur le choisit
- **THEN** la table des mesures ne montre que les relevés de cette qualité, et aucune lacune

#### Scenario: Langue changée
- **WHEN** le filtre `maries` est choisi, et que l'on passe l'application en anglais
- **THEN** la liste montre les libellés anglais, et la table les mêmes lignes

#### Scenario: Condition gardée
- **WHEN** le filtre `maries` est choisi, puis que l'on tape trois lettres dans le filtre de texte
- **THEN** la condition n'est pas évaluée de nouveau

#### Scenario: Tous les filtres effacés
- **WHEN** le filtre `maries` est choisi, que la colonne `taille` est filtrée, et que l'on efface tous les filtres
- **THEN** la table montre les dix personnes, et « Toutes les lignes » est choisi

### Requirement: Liste des filtres préparés
L'interface SHALL montrer dans le bandeau, avant le filtre de texte, une liste déroulante du libellé choisi, nommée « Filtre préparé » (`Prepared filter` en anglais) dans l'arbre d'accessibilité. Un choix SHALL agir aussitôt et fermer la liste. Un libellé trop long SHALL être coupé par « … », et montré entier au survol. La liste, le filtre et le nombre d'éléments SHALL NOT se recouvrir : ce qui ne tient pas sur la ligne passe à la suivante. Une table sans filtre préparé SHALL NOT avoir cette liste.

#### Scenario: Choix dans la liste
- **WHEN** dans un test sans écran, on ouvre la liste de la table des personnes et clique sur `Mariés`
- **THEN** la liste se ferme et montre `Mariés`, et la table n'a plus que trois lignes

#### Scenario: Bandeau étroit
- **WHEN** dans un test sans écran, une table a une liste, un filtre et un nombre d'éléments, dans une vue de 700, de 420, puis de 180 points de large
- **THEN** les trois sont dans la vue, sans se recouvrir ; à 180 points, le filtre est sous la liste

#### Scenario: Table sans filtre préparé
- **WHEN** dans un test sans écran, la section table ne déclare aucun filtre préparé
- **THEN** le bandeau n'a pas de liste

## MODIFIED Requirements

### Requirement: Options d'une table
Une vue table SHALL avoir les options d'une seule section `table` : celle de la classe affichée, déclarée par elle ou par sa plus proche classe mère, sinon celle de la première classe concrète de la liste qui en a une, dans l'ordre du modèle ; dans le jeu de présentations de la vue. Sans aucune section, elle SHALL avoir les options par défaut : ni filtre, ni nombre d'éléments, ni icône de l'objet, ni filtre par colonne, ni filtre préparé, ni colonnes au choix ; un en-tête, un tri, des colonnes que l'on élargit et déplace, et des réglages gardés. La table du document des problèmes SHALL avoir un filtre, le nombre d'éléments et un en-tête.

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

### Requirement: Filtre et tri combinés
Les filtres SHALL s'appliquer à l'ordre trié : les lignes gardées restent dans l'ordre du tri. Une table dont les options déclarent `counter` SHALL fournir le nombre de lignes affichées et le nombre total d'objets de la liste ; sans `filter`, ni `columnFilter`, ni filtre préparé, le seul nombre d'objets.

#### Scenario: Compteur
- **WHEN** le filtre ne garde que trois des dix personnes
- **THEN** la table annonce `3 / 10`

#### Scenario: Compteur sans filtre
- **WHEN** les options de la table déclarent `counter` sans `filter` ni `columnFilter`
- **THEN** la table annonce `10`

#### Scenario: Compteur d'une colonne filtrée
- **WHEN** les options de la table déclarent `counter` et `columnFilter` sans `filter`, et que le filtre d'une colonne garde trois des dix personnes
- **THEN** la table annonce `3 / 10`

#### Scenario: Compteur d'un filtre préparé
- **WHEN** la section table de `Personne` déclare `counter` et un filtre préparé sur `situation` égale à `MARIE`, sans `filter` ni `columnFilter`
- **THEN** la table annonce `10 / 10`, puis `3 / 10` quand on choisit ce filtre

### Requirement: Filtre d'une colonne
Une vue table dont les options déclarent `columnFilter` SHALL laisser filtrer chacune de ses colonnes montrées. Une ligne SHALL être gardée si le filtre de chaque colonne la garde, et si elle convient au filtre de texte. Une ligne dont la classe n'a pas la propriété de la colonne SHALL être traitée comme une ligne sans valeur. Le filtre d'une colonne SHALL la suivre quand elle change de place, et SHALL être effacé quand on la masque. Changer un filtre SHALL agir aussitôt. On SHALL pouvoir effacer le filtre d'une colonne, ou tous les filtres de la table, celui de texte et le filtre préparé compris. Un filtre ne dépend pas de la langue : la changer SHALL garder les mêmes lignes.

#### Scenario: Deux colonnes filtrées
- **WHEN** la table des personnes ne garde que `MARIE` pour `situation`, puis les tailles à partir de `1,7`
- **THEN** elle ne montre que les personnes mariées d'au moins 1,70 m

#### Scenario: Filtre de colonne et filtre de texte
- **WHEN** la table ne garde que `MARIE` pour `situation`, et que l'on saisit `dup` dans le filtre de texte
- **THEN** elle ne montre que les lignes qui conviennent aux deux

#### Scenario: Colonne filtrée déplacée
- **WHEN** `situation` est filtrée, et qu'on la met en première position
- **THEN** la première colonne est filtrée, et les lignes n'ont pas changé

#### Scenario: Colonne filtrée masquée
- **WHEN** `situation` est filtrée, et qu'on la masque
- **THEN** la table montre toutes ses lignes, et de même quand on montre de nouveau `situation`

#### Scenario: Langue changée
- **WHEN** la table ne garde que `MARIE`, et que l'on passe l'application en anglais
- **THEN** elle montre les mêmes lignes

#### Scenario: Tous les filtres effacés
- **WHEN** `situation` et `taille` sont filtrées, que le filtre de texte est `dup`, et que l'on efface tous les filtres
- **THEN** la table montre toutes ses lignes, et le filtre de texte est vide

#### Scenario: Colonnes sans filtre
- **WHEN** la section table de `Personne` ne déclare pas `columnFilter`, et qu'une intention ouvre le filtre de `nom`
- **THEN** aucun filtre n'est ouvert

### Requirement: Performances du tri et du filtre
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, le tri sur une colonne de texte SHALL prendre moins de 200 ms. La préparation du texte de toutes les lignes pour le filtre SHALL prendre moins d'une seconde, et chaque application d'un filtre ensuite moins de 200 ms. L'ouverture du filtre d'une colonne de textes, avec la liste de ses valeurs, SHALL prendre moins de 200 ms, chaque changement d'un filtre de colonne et le choix d'un filtre préparé aussi.

#### Scenario: Mesure sur 100 000 personnes
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** le tri par `nom` prend moins de 200 ms, la préparation du filtre moins d'une seconde, le filtre `dup` moins de 200 ms, et l'ouverture du filtre de `nom` puis une valeur décochée et le choix d'un filtre préparé moins de 200 ms chacun

### Requirement: Dessin du bandeau d'une table
L'interface SHALL dessiner sur une ligne, au-dessus des en-têtes, les boutons d'une table, la liste de ses filtres préparés, son filtre de texte, son nombre d'éléments et son bouton de suivi, pour ceux qu'elle a. Une table qui n'en a aucun SHALL NOT avoir de bandeau : ses lignes en prennent la place.

#### Scenario: Table sans bandeau
- **WHEN** dans un test sans écran, une table n'a ni bouton, ni filtre préparé, ni filtre, ni nombre d'éléments, ni suivi
- **THEN** son en-tête est en haut de la vue

#### Scenario: Nombre d'éléments seul
- **WHEN** dans un test sans écran, la section table de `Personne` ne déclare que l'option `counter`
- **THEN** le texte `10` est présent, et aucun champ de filtre
