## MODIFIED Requirements

### Requirement: Contenu de l'état de session
L'état de session d'une application SHALL contenir la taille de la fenêtre, en points ; pour chaque vue table, désignée par son identifiant : l'ordre des colonnes, désignées par leur chemin, la largeur de chacune, si elle est masquée quand l'utilisateur l'a montrée ou masquée autrement que sa présentation, son filtre si elle en a un, le tri (chemin et sens de chaque critère, dans l'ordre) et le texte du filtre ; et pour chaque split, désigné par son identifiant, les parts de ses enfants, dans l'ordre. Il SHALL être calculé par la couche de présentation, sans interface.

#### Scenario: Disposition modifiée
- **WHEN** l'annuaire est ouvert, qu'on déplace la colonne `date_naissance` en première position, élargit `nom` à 200 points, trie par `situation` croissant puis `nom` décroissant, filtre sur `dup`, que la fenêtre mesure 1200 × 800 points et que la présentation reçoit pour le split `principal` les parts 0,7 et 0,3
- **THEN** l'état de session donne une fenêtre de 1200 × 800 points ; pour la vue `personnes` : les colonnes `date_naissance`, `nom`, `prenom`, `nombre_enfants`, `taille`, `contact_autorise`, `situation`, `inscription`, `nom` à 200 points et les autres à leur largeur courante, le tri `situation` croissant puis `nom` décroissant, et le filtre `dup` ; et pour le split `principal`, les parts 0,7 et 0,3

#### Scenario: Disposition inchangée
- **WHEN** l'annuaire est ouvert sans état de session, puis que son état est calculé sans aucune interaction
- **THEN** l'état donne une fenêtre de 1000 × 700 points, les colonnes, largeurs et tri de la présentation de `Personne`, avec un filtre vide, et pour le split `principal` les parts 0,65 et 0,35

#### Scenario: Vue vide
- **WHEN** l'état de session de l'annuaire est calculé
- **THEN** il ne contient rien pour la vue vide `proprietes`

#### Scenario: Colonnes choisies
- **WHEN** la section table de `Personne` déclare `columnChoice`, et que l'on montre `notes` et masque `prenom`
- **THEN** l'état donne `notes` montrée et `prenom` masquée, chacune à sa place et avec sa largeur

#### Scenario: Colonnes sans choix
- **WHEN** la section table de `Personne` déclare une colonne masquée, sans `columnChoice`
- **THEN** l'état ne dit d'aucune colonne si elle est masquée

#### Scenario: Filtres des colonnes
- **WHEN** la table des personnes écarte `MARIE` de `situation`, et garde les tailles à partir de `1,8`
- **THEN** l'état de session dit que `situation` garde tout sauf `MARIE`, le nom du littéral, et que `taille` a la borne basse `1.8`, écrite comme dans les fichiers de données ; il ne dit rien des autres colonnes

### Requirement: Restauration à l'ouverture
À l'ouverture d'une application avec état de session, si son fichier d'état existe, la présentation SHALL restaurer la taille de la fenêtre ; pour chaque vue table de l'application dont l'identifiant y figure, l'ordre des colonnes, leurs largeurs, celles qui sont masquées, leurs filtres, le tri et le filtre enregistrés ; et pour chaque split dont l'identifiant y figure, les parts enregistrées. Sans fichier, elle s'ouvre avec la disposition de `app.json`, sans avertissement. L'exécutable `ortelia` ouvre toujours avec état de session.

#### Scenario: Disposition retrouvée
- **WHEN** l'état de session de l'annuaire enregistre les colonnes `prenom` puis `nom` en tête, `nom` à 180 points, le tri `nom` décroissant, le filtre `dup`, une fenêtre de 1200 × 800 points et les parts 0,7 et 0,3 pour le split `principal`, et que l'annuaire est ouvert avec état de session
- **THEN** les deux premières colonnes sont `prenom` et `nom`, `nom` a 180 points de large, la table ne montre que Dupont, son compteur vaut `1 / 10`, le filtre vaut `dup`, la fenêtre mesure 1200 × 800 points et les parts du split `principal` valent 0,7 et 0,3

#### Scenario: Pas de fichier
- **WHEN** l'annuaire, copié dans un dossier temporaire sans fichier d'état, est ouvert avec état de session
- **THEN** la table a les colonnes, les largeurs et le tri de la présentation de `Personne`, la fenêtre mesure 1000 × 700 points, les parts du split `principal` valent 0,65 et 0,35, et il n'y a aucun avertissement de plus

#### Scenario: Ouverture sans état de session
- **WHEN** l'annuaire, copié dans un dossier temporaire avec un fichier d'état qui trie par `prenom`, est ouvert sans état de session
- **THEN** il a la disposition de `app.json`, et l'enregistrement de son état n'écrit rien

#### Scenario: Colonnes choisies retrouvées
- **WHEN** la section table de `Personne` déclare `columnChoice`, que l'on montre `notes` et masque `prenom`, puis que l'application est fermée et rouverte avec état de session
- **THEN** la table montre `notes`, et pas `prenom`

#### Scenario: Filtres des colonnes restaurés
- **WHEN** la table ne garde que `MARIE` pour `situation` et les tailles à partir de `1,8`, puis que l'application est fermée et rouverte
- **THEN** elle montre les mêmes lignes, et les deux colonnes sont filtrées

### Requirement: Éléments disparus ignorés
`app.json` a pu changer depuis l'enregistrement : une vue, un split, une colonne ou un critère de tri enregistrés qui ne désignent aucune vue table de l'application, aucun split, ou aucune colonne de sa table, SHALL être ignorés, de même qu'une vue, un split, une colonne ou un critère en double (le premier compte). Il en est de même du filtre enregistré pour une table qui n'a plus de filtre, de celui d'une colonne masquée, ou que son type actuel ne permet pas, de ceux des colonnes d'une table qui ne se filtre plus par colonne, et du tri, de l'ordre, des largeurs et du masquage des colonnes enregistrés pour une table qui ne permet plus de les changer (voir `table-view`). Si toutes les colonnes restantes sont masquées, celles que la présentation montre SHALL l'être. Le reste de l'état SHALL être restauré, sans erreur ni avertissement à l'écran.

#### Scenario: Colonne disparue
- **WHEN** l'état enregistré de la vue `personnes` cite une colonne `surnom`, que la présentation n'a pas
- **THEN** la table s'ouvre sans colonne `surnom`, les autres colonnes enregistrées gardent leur ordre et leur largeur

#### Scenario: Tri sur une colonne disparue
- **WHEN** l'état enregistré trie par `surnom` croissant puis `nom` décroissant
- **THEN** la table est triée par `nom` décroissant seulement

#### Scenario: Vue inconnue
- **WHEN** l'état enregistré décrit une vue `contacts`, que l'application n'a pas, et la vue `personnes`
- **THEN** la vue `personnes` est restaurée, et la vue `contacts` est ignorée

#### Scenario: Colonne en double
- **WHEN** l'état enregistré cite la colonne `nom` deux fois, à 180 puis à 300 points
- **THEN** la table n'a qu'une colonne `nom`, de 180 points

#### Scenario: Split inconnu
- **WHEN** l'état enregistré donne des parts à un split `lateral`, que l'application n'a pas, et les parts 0,7 et 0,3 au split `principal`
- **THEN** les parts du split `principal` valent 0,7 et 0,3, et le split `lateral` est ignoré

#### Scenario: Split devenu une vue
- **WHEN** l'état enregistré donne des parts à `personnes`, qui est une vue et non un split
- **THEN** ces parts sont ignorées, et la vue `personnes` est restaurée par ailleurs

#### Scenario: Filtre retiré
- **WHEN** l'état de session enregistre le filtre `dup` pour la vue `personnes`, et que la section table de `Personne` ne déclare plus `filter`
- **THEN** la table montre les dix personnes

#### Scenario: En-tête retiré
- **WHEN** l'état de session enregistre le tri `nom` décroissant et `prenom` en première colonne, et que la section table de `Personne` déclare `"header": false`
- **THEN** la table a le tri et l'ordre des colonnes de la section, avec les largeurs enregistrées

#### Scenario: Gestes retirés
- **WHEN** l'état de session enregistre `prenom` en première colonne, `nom` à 200 points et le tri `nom` décroissant, et que la section table de `Personne` déclare `sortable`, `resizable` et `movable` à `false`
- **THEN** la table a l'ordre, les largeurs et le tri de la section

#### Scenario: Colonne montrée disparue
- **WHEN** l'état de session masque toutes les colonnes sauf `surnom`, que la présentation n'a plus
- **THEN** la table montre les colonnes de la section

#### Scenario: Filtre de colonne sans son option
- **WHEN** l'état enregistré ne garde que `MARIE` pour `situation`, et que la section table de `Personne` ne déclare plus `columnFilter`
- **THEN** la table montre toutes ses lignes

#### Scenario: Borne devenue illisible
- **WHEN** l'état enregistré donne à `taille` la borne basse `grand`
- **THEN** la colonne `taille` n'est pas filtrée, et le reste de l'état est restauré

### Requirement: Filtre absent du journal
Le texte du filtre est une donnée saisie par l'utilisateur, et les valeurs du filtre d'une colonne sont celles de ses données : ils SHALL être enregistrés dans le fichier d'état, mais SHALL NOT apparaître dans le journal, ni à l'enregistrement, ni à la restauration, ni dans le message d'un fichier ignoré.

#### Scenario: Filtre enregistré puis restauré
- **WHEN** l'annuaire est fermé avec le filtre `dup`, puis rouvert, au niveau de journalisation `trace`
- **THEN** le fichier d'état contient `dup`, et aucune ligne du journal ne contient `dup`

#### Scenario: Filtre d'un type faux
- **WHEN** le fichier d'état de l'annuaire donne au filtre la valeur `["dup"]` au lieu d'un texte
- **THEN** le fichier est ignoré, et l'avertissement du journal ne contient pas `dup`

#### Scenario: Valeurs d'un filtre de colonne
- **WHEN** l'annuaire est fermé en ne gardant que `Dupont` pour `nom`, puis rouvert, au niveau de journalisation `trace`
- **THEN** le journal ne contient pas `Dupont`

### Requirement: Réglages d'une table non gardés
Une vue table dont les options déclarent `keepSettings` à `false` SHALL s'ouvrir comme sa présentation la déclare : l'état de session SHALL NOT contenir ses colonnes, son tri, ses filtres ni l'état de son suivi de la sélection, et ceux qu'un fichier contiendrait SHALL être ignorés. Tant que l'application est ouverte, ces réglages SHALL être gardés quand la configuration change (voir `configuration-preview`).

#### Scenario: Réglages non écrits
- **WHEN** la section table de `Personne` déclare `"keepSettings": false`, que l'on filtre sur `dup` et trie par `prenom`, puis que l'application se ferme
- **THEN** le fichier d'état ne contient pas la vue `personnes`, ni le texte `dup`

#### Scenario: Réglages d'avant l'option
- **WHEN** un fichier d'état trie `personnes` par `prenom`, et que la section table de `Personne` déclare `"keepSettings": false`
- **THEN** la table s'ouvre triée comme sa présentation

#### Scenario: Réglages gardés en mode design
- **WHEN** la table ne garde pas ses réglages, que l'on filtre sur `dup`, puis qu'un libellé est changé en mode design et appliqué
- **THEN** la table est toujours filtrée sur `dup`
