## ADDED Requirements

### Requirement: Filtre d'une colonne
Une vue table dont les options déclarent `columnFilter` SHALL laisser filtrer chacune de ses colonnes montrées. Une ligne SHALL être gardée si le filtre de chaque colonne la garde, et si elle convient au filtre de texte. Une ligne dont la classe n'a pas la propriété de la colonne SHALL être traitée comme une ligne sans valeur. Le filtre d'une colonne SHALL la suivre quand elle change de place, et SHALL être effacé quand on la masque. Changer un filtre SHALL agir aussitôt. On SHALL pouvoir effacer le filtre d'une colonne, ou tous les filtres de la table, celui de texte compris. Un filtre ne dépend pas de la langue : la changer SHALL garder les mêmes lignes.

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

### Requirement: Colonne filtrée par ses valeurs
Le filtre d'une colonne de textes, d'énumérés, de booléens ou de références SHALL proposer les valeurs que cette colonne a dans les lignes gardées par les autres filtres : chacune une fois, avec son texte affiché et son nombre de lignes, dans l'ordre du tri de la colonne ; puis `Aucune valeur` (`No value` en anglais) s'il y a des lignes sans valeur, un texte vide en étant une. Un booléen SHALL y être montré par `vrai` ou `faux`. Il en est de même d'une colonne que plusieurs classes partagent avec des types différents.

Chaque valeur SHALL avoir une case. Décocher une valeur SHALL écarter ses lignes et elles seules : une valeur nouvelle est gardée. Une case `(tout)` (`(all)`) SHALL cocher ou décocher d'un coup toutes les valeurs : une fois toutes décochées, seules celles que l'on coche ensuite sont gardées, et une valeur nouvelle ne l'est pas. Une valeur que la liste ne montre pas, parce qu'un autre filtre la cache, SHALL garder son état. Quand toutes les valeurs de la colonne sont cochées, la colonne SHALL NOT être filtrée. Au-delà de huit valeurs, un texte SHALL permettre de les chercher, de la même règle que le filtre de texte ; `(tout)` agit alors sur les valeurs trouvées.

#### Scenario: Valeurs proposées
- **WHEN** l'on ouvre le filtre de `situation` dans la table des personnes
- **THEN** il propose chaque situation présente, par son libellé et dans l'ordre du modèle, avec son nombre de personnes, toutes cochées

#### Scenario: Valeur décochée
- **WHEN** on décoche `MARIE`, puis qu'une transaction donne à une personne une situation que personne n'avait
- **THEN** aucune personne mariée n'est montrée, et cette personne l'est

#### Scenario: Une seule valeur
- **WHEN** on décoche `(tout)`, puis coche `MARIE`
- **THEN** seules les personnes mariées sont montrées, et une personne à qui une transaction donne une situation nouvelle ne l'est pas

#### Scenario: Valeurs laissées par les autres filtres
- **WHEN** la table ne garde que `MARIE` pour `situation`, et que l'on ouvre le filtre de `nom`
- **THEN** il ne propose que les noms des personnes mariées ; celui de `situation`, lui, propose toujours toutes les situations

#### Scenario: Valeur cochée de nouveau
- **WHEN** on décoche `MARIE`, puis la coche
- **THEN** la colonne n'est plus filtrée

#### Scenario: Valeur écartée que la liste ne montre pas
- **WHEN** on décoche `Dupont` pour `nom`, saisit `martin` dans le filtre de texte, décoche puis coche `Martin`, et vide le filtre de texte
- **THEN** `Dupont` n'est toujours pas montré

#### Scenario: Valeurs cherchées
- **WHEN** on décoche `(tout)` dans le filtre de `nom`, cherche `du`, puis coche `(tout)`
- **THEN** seules les personnes dont le nom contient `du` sont montrées

#### Scenario: Lignes sans valeur
- **WHEN** une personne n'a pas de `situation`, et que l'on décoche `Aucune valeur`
- **THEN** elle n'est plus montrée, et les autres le sont

#### Scenario: Booléens
- **WHEN** l'on ouvre le filtre de `contact_autorise` et décoche `faux`
- **THEN** seules les personnes à la case cochée sont montrées

#### Scenario: Colonne partagée
- **WHEN** l'on ouvre le filtre de `valeur` dans la table des mesures, colonne que `Lacune` n'a pas
- **THEN** les lacunes comptent parmi les lignes sans valeur

### Requirement: Colonne filtrée par des bornes
Le filtre d'une colonne de nombres, de dates ou de dates-heures SHALL avoir deux bornes facultatives, `De` et `À` (`From` et `To` en anglais), comprises toutes deux, saisies dans la forme des champs de formulaire (voir `form-editing`). Pour une date-heure, une date seule SHALL être acceptée, dans la forme de la colonne ou dans celle de la langue : du début de ce jour, ou jusqu'à sa fin. De même, la borne haute SHALL comprendre toutes les dates-heures que la colonne écrit comme elle, jusqu'à la fin de la minute si les secondes ne sont pas montrées. Une borne que l'on ne peut pas lire SHALL être sans effet et signalée. Chaque borne SHALL montrer, tant qu'elle est vide, la plus petite ou la plus grande valeur des lignes gardées par les autres filtres.

Une case `Aucune valeur`, avec le nombre de ces lignes, SHALL dire si les lignes sans valeur sont gardées. Tant que l'utilisateur ne la change pas, elle est cochée sans borne, et décochée dès qu'il y en a une.

#### Scenario: Borne basse
- **WHEN** on saisit `1,8` dans la borne `De` de `taille`
- **THEN** seules les personnes d'au moins 1,80 m sont montrées, et aucune personne sans taille

#### Scenario: Deux bornes d'une date
- **WHEN** on saisit `12/03/1985` dans les deux bornes de `date_naissance`
- **THEN** seules les personnes nées ce jour sont montrées

#### Scenario: Jour d'une date-heure
- **WHEN** on saisit la date d'inscription d'une personne, sans l'heure, dans les deux bornes de `inscription`
- **THEN** cette personne est montrée

#### Scenario: Borne haute d'une date-heure sans secondes
- **WHEN** `inscription` a le format `yyyy-MM-dd HH:mm`, une inscription est à `17:20:45`, et on saisit sa date et `17:20` dans la borne `À`
- **THEN** cette personne est montrée

#### Scenario: Jour dans le format de la colonne
- **WHEN** `inscription` a le format `yyyy-MM-dd HH:mm`, et on saisit `2024-03-11`, puis `11/03/2024`, dans la borne `À`
- **THEN** les deux sont lues, et gardent les personnes inscrites jusqu'à la fin de ce jour

#### Scenario: Borne illisible
- **WHEN** on saisit `12/03` dans la borne `De` de `date_naissance`
- **THEN** la borne est signalée, et toutes les lignes sont montrées

#### Scenario: Lignes sans valeur gardées
- **WHEN** on saisit `1,8` dans la borne `De` de `taille`, puis coche `Aucune valeur`
- **THEN** les personnes sans taille sont montrées aussi

#### Scenario: Valeurs extrêmes montrées
- **WHEN** l'on ouvre le filtre de `date_naissance`
- **THEN** les bornes, vides, montrent la date de la personne la plus âgée et celle de la plus jeune, écrites comme on les saisit

#### Scenario: Bornes effacées
- **WHEN** on saisit `1,8`, puis vide la borne
- **THEN** la colonne n'est plus filtrée

### Requirement: Fenêtre du filtre d'une colonne
Dans une vue table dont les colonnes se filtrent, chaque en-tête SHALL avoir un entonnoir à son bord droit, après l'indicateur de tri, plein quand la colonne est filtrée. Un clic dessus SHALL ouvrir sous l'en-tête le filtre de cette colonne, son premier champ ayant le focus, et SHALL NOT trier la table. Échap, Entrée dans un champ, un clic en dehors ou un nouveau clic sur l'entonnoir SHALL le fermer ; cocher une valeur SHALL le laisser ouvert. Il SHALL se terminer par « Effacer le filtre », inactif sans filtre, et, si la table a un autre filtre, par « Effacer tous les filtres » (« Clear the filter » et « Clear all filters » en anglais), qui le ferment aussi. Seules les valeurs visibles d'une longue liste SHALL être dessinées. Un libellé trop long pour la place que laissent l'indicateur et l'entonnoir SHALL être coupé par « … », et montré en entier au survol.

#### Scenario: Valeur décochée à l'écran
- **WHEN** dans un test sans écran, on clique sur l'entonnoir de `Situation`, puis sur la case d'une situation
- **THEN** l'interface émet l'intention d'écarter cette valeur, le filtre reste ouvert, la table n'est pas triée, et l'entonnoir de `Situation` est plein

#### Scenario: Filtre fermé
- **WHEN** ce filtre est ouvert, et que l'on clique dans la table, ou que l'on appuie sur Échap
- **THEN** l'interface émet l'intention de le fermer

#### Scenario: Borne saisie à l'écran
- **WHEN** dans un test sans écran, on clique sur l'entonnoir de `Taille`, tape `1,8`, puis appuie sur Entrée
- **THEN** la borne `De` vaut `1,8`, et le filtre est fermé

#### Scenario: Table sans filtre de colonne
- **WHEN** la section table ne déclare pas `columnFilter`
- **THEN** ses en-têtes n'ont pas d'entonnoir

## MODIFIED Requirements

### Requirement: Filtre et tri combinés
Les filtres SHALL s'appliquer à l'ordre trié : les lignes gardées restent dans l'ordre du tri. Une table dont les options déclarent `counter` SHALL fournir le nombre de lignes affichées et le nombre total d'objets de la liste ; sans `filter` ni `columnFilter`, le seul nombre d'objets.

#### Scenario: Compteur
- **WHEN** le filtre ne garde que trois des dix personnes
- **THEN** la table annonce `3 / 10`

#### Scenario: Compteur sans filtre
- **WHEN** les options de la table déclarent `counter` sans `filter` ni `columnFilter`
- **THEN** la table annonce `10`

#### Scenario: Compteur d'une colonne filtrée
- **WHEN** les options de la table déclarent `counter` et `columnFilter` sans `filter`, et que le filtre d'une colonne garde trois des dix personnes
- **THEN** la table annonce `3 / 10`

### Requirement: Performances du tri et du filtre
Sur une application de 100 000 personnes produite par le générateur de l'annuaire, en compilation optimisée, le tri sur une colonne de texte SHALL prendre moins de 200 ms. La préparation du texte de toutes les lignes pour le filtre SHALL prendre moins d'une seconde, et chaque application d'un filtre ensuite moins de 200 ms. L'ouverture du filtre d'une colonne de textes, avec la liste de ses valeurs, SHALL prendre moins de 200 ms, et chaque changement d'un filtre de colonne aussi.

#### Scenario: Mesure sur 100 000 personnes
- **WHEN** on lance le programme de mesure de la table sur 100 000 personnes générées
- **THEN** le tri par `nom` prend moins de 200 ms, la préparation du filtre moins d'une seconde, le filtre `dup` moins de 200 ms, et l'ouverture du filtre de `nom` puis une valeur décochée moins de 200 ms chacune

### Requirement: Options d'une table
Une vue table SHALL avoir les options d'une seule section `table` : celle de la classe affichée, déclarée par elle ou par sa plus proche classe mère, sinon celle de la première classe concrète de la liste qui en a une, dans l'ordre du modèle ; dans le jeu de présentations de la vue. Sans aucune section, elle SHALL avoir les options par défaut : ni filtre, ni nombre d'éléments, ni icône de l'objet, ni filtre par colonne, ni colonnes au choix ; un en-tête, un tri, des colonnes que l'on élargit et déplace, et des réglages gardés. La table du document des problèmes SHALL avoir un filtre, le nombre d'éléments et un en-tête.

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

### Requirement: Colonnes au choix
Une vue table dont les options déclarent `columnChoice` SHALL laisser montrer et masquer chacune de ses colonnes. Elle SHALL proposer celles de sa section table, puis les autres propriétés des classes concrètes de sa liste : leurs attributs, hérités compris, puis leurs références sans contenance, masquées au départ, avec la largeur, l'alignement et le format par défaut de leur type. Deux classes partagent une colonne de même nom. Une colonne masquée puis montrée SHALL retrouver sa place et sa largeur. Masquer une colonne SHALL retirer du tri son critère, si la table se trie, et effacer son filtre. La dernière colonne montrée SHALL NOT pouvoir être masquée. Sans `columnChoice`, la table SHALL NOT proposer de choix.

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
Une vue table dont les colonnes sont au choix SHALL pouvoir les rétablir : celles que montre sa présentation, dans leur ordre et avec leur largeur. Les filtres SHALL être gardés, et le tri aussi, sauf ceux d'une colonne alors masquée.

#### Scenario: Colonnes rétablies
- **WHEN** l'on montre `taille`, la met en première position, élargit `nom`, trie par `taille` puis `nom`, puis rétablit les colonnes
- **THEN** la table a les colonnes `nom` et `prenom`, avec leurs largeurs de départ, et est triée par `nom`
