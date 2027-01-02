# session-state Specification

## Purpose

Enregistrer à la fermeture la disposition choisie par l'utilisateur (taille de la fenêtre, disposition des tables) et la restaurer à l'ouverture suivante, dans un fichier propre à l'utilisateur et à l'application, sans jamais modifier `app.json`.

## Requirements

### Requirement: Contenu de l'état de session
L'état de session d'une application SHALL contenir la taille de la fenêtre, en points ; pour chaque vue table, désignée par son identifiant : l'ordre des colonnes, désignées par leur chemin, la largeur de chacune, si elle est masquée quand l'utilisateur l'a montrée ou masquée autrement que sa présentation, son filtre si elle en a un, le tri (chemin et sens de chaque critère, dans l'ordre), le texte du filtre et, si elle a des filtres préparés, le nom de celui qui est choisi, vide pour « Toutes les lignes » ; et pour chaque split, désigné par son identifiant, les parts de ses enfants, dans l'ordre. Il SHALL être calculé par la couche de présentation, sans interface.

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

#### Scenario: Filtre préparé
- **WHEN** la table des personnes a un filtre préparé `maries`, et que l'utilisateur le choisit, puis choisit « Toutes les lignes »
- **THEN** l'état de session donne `maries`, puis un nom vide ; il ne dit rien d'un filtre préparé pour une table qui n'en a pas

### Requirement: Taille de la fenêtre suivie
L'interface SHALL signaler à la présentation, par une intention, chaque nouvelle taille de la fenêtre, en points, à partir de la première action de l'utilisateur dans la fenêtre (pointeur, molette, clavier), tant que la fenêtre n'est ni maximisée, ni en plein écran, ni réduite, et que sa surface n'est pas nulle ; jamais une taille inchangée. La présentation SHALL ignorer une taille non finie, et SHALL ramener la taille enregistrée dans les bornes de `window` (200 à 10 000 points).

#### Scenario: Fenêtre redimensionnée
- **WHEN** la fenêtre de l'annuaire passe à 1200 × 800 points
- **THEN** l'interface émet une seule intention de taille 1200 × 800, et l'état de session donne une fenêtre de 1200 × 800 points

#### Scenario: Fenêtre maximisée
- **WHEN** la fenêtre de l'annuaire est maximisée sur un écran de 1920 × 1080 points
- **THEN** l'interface n'émet aucune intention de taille, et l'état de session garde la dernière taille normale

#### Scenario: Taille provisoire avant toute action
- **WHEN** la fenêtre de l'annuaire mesure d'abord 640 × 480 points, avant que le système applique la taille demandée, puis se ferme sans que l'utilisateur ait agi dans la fenêtre
- **THEN** l'interface n'émet aucune intention de taille, et l'état de session donne la taille initiale, 1000 × 700 points

#### Scenario: Taille hors bornes
- **WHEN** la présentation reçoit une taille de 100 × 20 000 points
- **THEN** l'état de session donne une fenêtre de 200 × 10 000 points, et une nouvelle intention de 100 × 20 000 points n'est pas émise à l'image suivante

### Requirement: Fichier de l'état de session
L'état de session d'une application SHALL être enregistré à côté de son fichier d'application, sous le même nom dont l'extension `.json` devient `.session.json` : `app.session.json` pour `app.json`. Le fichier SHALL être un objet JSON dont la clé `formatVersion` vaut `"1"`, fait de listes d'objets, sans dictionnaires, comme les fichiers de configuration.

#### Scenario: Fichier de l'annuaire
- **WHEN** l'annuaire, copié dans un dossier temporaire `D`, est ouvert avec état de session, puis que son état est enregistré
- **THEN** le fichier `D/app.session.json` existe, et sa clé `formatVersion` vaut `"1"`

#### Scenario: Fichier d'application d'un autre nom
- **WHEN** l'application du fichier `D/annuaire.json` est ouverte avec état de session, puis que son état est enregistré
- **THEN** le fichier d'état est `D/annuaire.session.json`

### Requirement: Enregistrement à la fermeture
À la fermeture de la fenêtre principale, l'état de session de l'application ouverte SHALL être écrit dans son fichier d'état. Rien n'est écrit pour une application qui n'a pas pu être ouverte, ni pour une application ouverte sans état de session (tests, captures d'images). `app.json` SHALL NOT être modifié.

#### Scenario: Fermeture puis réouverture
- **WHEN** l'annuaire, copié dans un dossier temporaire, est ouvert dans l'interface avec état de session, qu'on élargit `nom` à 200 points et trie par `prenom`, que la fenêtre se ferme, puis que l'annuaire est rouvert avec état de session
- **THEN** la colonne `nom` a 200 points de large et la table est triée par `prenom` croissant

#### Scenario: Séparation retrouvée
- **WHEN** l'annuaire, copié dans un dossier temporaire, est ouvert dans l'interface avec état de session, dans une fenêtre de 1000 points de large, qu'on glisse la séparation entre la table et le formulaire de 80 points vers la gauche, que la fenêtre se ferme, puis que l'annuaire est rouvert avec état de session dans l'interface
- **THEN** la première part du split `principal` vaut environ 0,55, et la table occupe environ 440 points de large

#### Scenario: Application qui ne s'ouvre pas
- **WHEN** la fenêtre d'une application dont l'ouverture a échoué se ferme
- **THEN** aucun fichier n'est écrit dans le dossier de l'application

#### Scenario: `app.json` intact
- **WHEN** l'annuaire, copié dans un dossier temporaire, est ouvert avec état de session, que sa disposition est modifiée puis son état enregistré
- **THEN** le contenu de son `app.json` est inchangé, octet pour octet

### Requirement: Écriture sûre
L'écriture du fichier d'état SHALL passer par un fichier temporaire du même dossier, renommé ensuite, pour qu'un fichier existant ne soit jamais laissé tronqué. Un échec de l'écriture, par exemple dans un dossier en lecture seule, SHALL être journalisé en `WARN`, avec le chemin du fichier, et SHALL NOT empêcher la fermeture.

#### Scenario: Remplacement d'un état existant
- **WHEN** l'état de session de l'annuaire, copié dans un dossier temporaire, est enregistré deux fois de suite, avec deux tris différents
- **THEN** le fichier d'état contient le second tri, et le dossier ne contient aucun fichier de plus que `app.json`, le modèle, les données et `app.session.json`

#### Scenario: Écriture impossible
- **WHEN** le fichier d'état désigne un chemin situé sous un fichier ordinaire
- **THEN** l'enregistrement journalise un avertissement qui cite le chemin, et ne panique pas

### Requirement: Restauration à l'ouverture
À l'ouverture d'une application avec état de session, si son fichier d'état existe, la présentation SHALL restaurer la taille de la fenêtre ; pour chaque vue table de l'application dont l'identifiant y figure, l'ordre des colonnes, leurs largeurs, celles qui sont masquées, leurs filtres, le tri, le filtre et le choix d'un filtre préparé enregistrés ; et pour chaque split dont l'identifiant y figure, les parts enregistrées. Sans fichier, elle s'ouvre avec la disposition de `app.json`, sans avertissement. L'exécutable `ortelia` ouvre toujours avec état de session.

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

#### Scenario: Filtre préparé restauré
- **WHEN** la table des personnes a les filtres préparés `joignables` et `maries`, ce dernier actif à l'ouverture, que l'utilisateur choisit `joignables`, ferme l'application et la rouvre
- **THEN** `joignables` est choisi ; et si l'utilisateur avait choisi « Toutes les lignes », la table montre les dix personnes

### Requirement: Éléments disparus ignorés
`app.json` a pu changer depuis l'enregistrement : une vue, un split, une colonne ou un critère de tri enregistrés qui ne désignent aucune vue table de l'application, aucun split, ou aucune colonne de sa table, SHALL être ignorés, de même qu'une vue, un split, une colonne ou un critère en double (le premier compte). Il en est de même du filtre enregistré pour une table qui n'a plus de filtre, de celui d'une colonne masquée, ou que son type actuel ne permet pas, de ceux des colonnes d'une table qui ne se filtre plus par colonne, d'un filtre préparé que sa table n'a plus, et du tri, de l'ordre, des largeurs et du masquage des colonnes enregistrés pour une table qui ne permet plus de les changer (voir `table-view`). Si toutes les colonnes restantes sont masquées, celles que la présentation montre SHALL l'être. Le reste de l'état SHALL être restauré, sans erreur ni avertissement à l'écran.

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

#### Scenario: Filtre préparé disparu
- **WHEN** l'état enregistré choisit le filtre préparé `veufs`, que la section table de `Personne` ne déclare plus, et que `maries` y est actif à l'ouverture
- **THEN** `maries` est choisi

### Requirement: Colonnes nouvelles ajoutées
Une colonne de la table absente de l'état enregistré de sa vue SHALL être ajoutée après les colonnes restaurées, dans l'ordre de la présentation, avec la largeur de la présentation, montrée ou masquée comme elle la déclare.

#### Scenario: Colonne nouvelle
- **WHEN** l'état enregistré de la vue `personnes` ne cite que les colonnes `prenom` et `nom`
- **THEN** la table a d'abord `prenom` et `nom`, puis `date_naissance`, `nombre_enfants`, `taille`, `contact_autorise`, `situation` et `inscription`, avec les largeurs de la présentation

#### Scenario: Choix permis depuis l'enregistrement
- **WHEN** l'état enregistré ne dit d'aucune colonne si elle est masquée, et que la section table déclare maintenant `columnChoice` et la colonne `taille` masquée
- **THEN** la table montre les colonnes de sa section, sans `taille`

#### Scenario: Colonne montrée par une nouvelle présentation
- **WHEN** la section table de `Personne` déclare `columnChoice` et la colonne `nom`, que l'application est fermée sans que l'utilisateur ait choisi de colonne, puis que la section déclare aussi la colonne `taille`
- **THEN** la table montre `nom` et `taille`

### Requirement: Valeurs ramenées dans leurs bornes
Une largeur enregistrée SHALL être ramenée dans les bornes d'une colonne (20 à 2 000 points), et une taille de fenêtre dans celles de la fenêtre (200 à 10 000 points). Une valeur qui n'est pas un nombre fini, ou qui manque, est ignorée : la valeur de `app.json` s'applique.

#### Scenario: Largeur hors bornes
- **WHEN** l'état enregistré donne 5 points à la colonne `nom` et 9 000 à `prenom`
- **THEN** la colonne `nom` a 20 points de large et `prenom` 2 000

### Requirement: Fichier d'état illisible ignoré
Un fichier d'état qui n'est pas du JSON valide, dont `formatVersion` n'est pas `"1"`, ou dont une valeur n'a pas le type attendu SHALL être ignoré en entier : l'application s'ouvre avec la disposition de `app.json`, et un avertissement est journalisé en `WARN`, avec le chemin du fichier et, pour une erreur de syntaxe ou de type, sa ligne et sa colonne. Le fichier ignoré SHALL être remplacé à la fermeture suivante.

#### Scenario: JSON invalide
- **WHEN** le fichier d'état de l'annuaire contient `{ "formatVersion": "1", `
- **THEN** l'annuaire s'ouvre avec la disposition de `app.json`, et le journal contient un avertissement qui cite le chemin du fichier, la ligne et la colonne

#### Scenario: Autre version de format
- **WHEN** le fichier d'état de l'annuaire a pour `formatVersion` `"2"`
- **THEN** l'annuaire s'ouvre avec la disposition de `app.json`, et le journal contient un avertissement qui cite le chemin du fichier et la version `2`

#### Scenario: Fichier ignoré puis remplacé
- **WHEN** le fichier d'état de l'annuaire n'est pas du JSON valide, que l'annuaire est ouvert puis fermé
- **THEN** le fichier contient un état valide, de `formatVersion` `"1"`

### Requirement: Clés inconnues ignorées
Les clés inconnues du fichier d'état SHALL être ignorées, à tous les niveaux, pour qu'un fichier écrit par une version plus récente d'Ortelia, qui enregistre davantage, garde ce que la version courante comprend.

#### Scenario: Clé inconnue
- **WHEN** le fichier d'état de l'annuaire contient, en plus d'un état valide, une clé `theme` à la racine et une clé `split` dans la vue `personnes`
- **THEN** l'état valide est restauré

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

### Requirement: Parts enregistrées vérifiées
Les parts enregistrées d'un split SHALL être ignorées, sans avertissement à l'écran, si leur nombre n'est plus celui des enfants du split ou si l'une n'est pas un nombre fini strictement positif : les parts de `app.json` s'appliquent. Des parts retenues SHALL être ramenées à une somme de 1.

#### Scenario: Split qui a gagné un enfant
- **WHEN** l'état enregistré donne deux parts au split `principal`, qui a maintenant trois enfants dans `app.json`
- **THEN** le split `principal` a les parts de `app.json`

#### Scenario: Part négative
- **WHEN** l'état enregistré donne au split `principal` les parts -0,2 et 1,2
- **THEN** les parts du split `principal` valent 0,65 et 0,35

#### Scenario: Parts dont la somme n'est pas 1
- **WHEN** l'état enregistré, modifié à la main, donne au split `principal` les parts 3 et 1
- **THEN** les parts du split `principal` valent 0,75 et 0,25

### Requirement: Sélection non enregistrée
L'état de session MUST NOT contenir la sélection des tables : les identifiants internes des objets ne durent que le temps d'une session. À l'ouverture, aucune ligne n'est sélectionnée et aucun formulaire ne montre d'objet, même avec un état de session.

#### Scenario: Sélection à la fermeture
- **WHEN** dans une copie de l'annuaire, `Dupont` est sélectionné dans la table `personnes`, puis l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le fichier d'état ne contient aucune trace de la sélection, et, après la réouverture, rien n'est sélectionné et la vue `proprietes` ne montre aucun objet

### Requirement: Langue choisie enregistrée
L'état de session SHALL contenir la langue courante, par son code, si l'utilisateur l'a choisie : par le menu de la langue pendant la session, ou par l'état restauré à l'ouverture. Une langue venue du système ou de la première de `languages` SHALL NOT être enregistrée, pour que l'application suive le système tant que l'utilisateur n'a rien choisi.

#### Scenario: Langue choisie
- **WHEN** l'annuaire est ouvert en français, puis que la présentation reçoit l'intention de passer à `en`
- **THEN** l'état de session donne la langue `en`

#### Scenario: Retour à la langue de départ
- **WHEN** l'annuaire est ouvert en français, sans langue enregistrée, puis que la présentation reçoit l'intention de passer à `en`, puis à `fr`
- **THEN** l'état de session donne la langue `fr`, que l'utilisateur a choisie

#### Scenario: Langue jamais choisie
- **WHEN** une copie de l'annuaire est ouverte avec état de session, sans fichier d'état, avec la langue du système `en-US`, puis fermée
- **THEN** le fichier d'état ne contient pas de clé `language`

#### Scenario: Langue choisie gardée d'une session à l'autre
- **WHEN** l'état de session d'une copie de l'annuaire enregistre `en`, et que l'annuaire est ouvert avec état de session, puis fermé sans changer de langue
- **THEN** le fichier d'état donne toujours la langue `en`

### Requirement: Langue restaurée à l'ouverture
À l'ouverture d'une application avec état de session, la langue enregistrée SHALL devenir la langue courante si `languages` la contient, avant que les vues soient construites : aucun libellé n'est cherché dans une autre langue. Une langue que `languages` ne contient plus SHALL être ignorée, sans avertissement à l'écran, et SHALL NOT être gardée dans l'état de session.

#### Scenario: Langue retrouvée
- **WHEN** une copie de l'annuaire est ouverte avec état de session, passe à `en`, est fermée, puis rouverte avec état de session
- **THEN** la langue courante est `en`, et l'en-tête de la colonne `nom` est `Last name` dès l'ouverture

#### Scenario: Libellés manquants de la langue retrouvée seulement
- **WHEN** l'état de session d'une copie de l'annuaire enregistre `en`, que la clé `Personne.prenom` manque en français, et que l'annuaire est ouvert avec état de session
- **THEN** il n'y a aucun avertissement de libellé manquant, et le journal n'en contient aucun pour `fr`

#### Scenario: Langue qui n'est plus proposée
- **WHEN** l'état enregistré de l'annuaire donne la langue `de`, et qu'il est ouvert avec état de session et la langue du système `en-US`
- **THEN** la langue courante est `en`, le reste de l'état est restauré, et l'état de session calculé ensuite ne donne aucune langue

### Requirement: Arbre non enregistré
L'état de session MUST NOT contenir les nœuds dépliés ni la sélection d'un arbre : les identifiants internes des objets ne durent que le temps d'une session. À l'ouverture, un arbre SHALL avoir les niveaux dépliés que déclare `app.json`, et aucune sélection, même avec un état de session.

#### Scenario: Arbre modifié à la fermeture
- **WHEN** dans une copie de l'annuaire, on replie l'annuaire dans l'arbre, puis on y sélectionne `Racine`, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le fichier d'état ne contient aucune trace de la vue `arbre`, et, après la réouverture, l'annuaire est déplié et rien n'est sélectionné dans l'arbre

### Requirement: Emplacement des sources enregistré
L'état de session SHALL contenir, pour chaque source désignée par son identifiant, son emplacement courant en chemin absolu, quand il existe et diffère du fichier `file` de la source résolu depuis le dossier de `app.json`. Une source sans emplacement, ou à l'emplacement de `app.json`, n'y figure pas.

#### Scenario: Modèle enregistré ailleurs
- **WHEN** dans l'éditeur, le modèle est enregistré sous `autre.model.json`, puis l'état de session est calculé
- **THEN** il donne pour la source `modele` le chemin absolu de `autre.model.json`, et rien pour la source `types-de-base`

#### Scenario: Emplacement de `app.json`
- **WHEN** l'état de session de l'éditeur est calculé sans opération sur ses sources
- **THEN** il ne contient aucune source

### Requirement: Emplacement des sources restauré
À l'ouverture avec état de session, chaque source qui y figure, désignée par son identifiant, SHALL être lue depuis l'emplacement enregistré, au lieu de son `file`. Une source enregistrée qui n'existe plus dans `app.json` SHALL être ignorée.

#### Scenario: Modèle retrouvé
- **WHEN** l'état de session d'une copie de l'éditeur donne pour la source `modele` le chemin de `autre.model.json`, qui existe, et que l'éditeur est ouvert avec état de session
- **THEN** la source `modele` est lue depuis `autre.model.json`, qui est son emplacement

### Requirement: Fichier enregistré disparu
Si le fichier enregistré pour une source n'existe plus, la source SHALL être lue depuis son `file`, ou démarrer vide sans `file`, et un avertissement SHALL citer la source et le fichier disparu dans la barre des avertissements. Un fichier qui existe mais ne se lit pas SHALL rendre la source en échec, comme à l'ouverture.

#### Scenario: Fichier supprimé
- **WHEN** l'état de session d'une copie de l'éditeur donne pour la source `modele` un fichier qui n'existe plus, et que l'éditeur est ouvert avec état de session
- **THEN** la source `modele` est lue depuis `../annuaire/annuaire.model.json`, et un avertissement cite `modele` et le fichier disparu

### Requirement: Suivi de la sélection enregistré
L'état de session SHALL contenir, pour chaque arbre, chaque table et chaque courbe dont le widget déclare `followSelection`, désigné par l'identifiant de sa vue, l'état de son bouton de suivi. À l'ouverture, cet état SHALL remplacer la valeur de la clé. Un état enregistré pour une vue qui n'existe plus, qui n'a plus de tel widget, ou dont le widget ne déclare plus `followSelection` SHALL être ignoré, sans erreur ni avertissement. Un widget sans la clé n'a pas de suivi dans l'état de session. L'objet de départ d'une vue qui déclare `from` n'y est pas non plus : les identifiants internes ne durent que le temps d'une session.

#### Scenario: Suivi désactivé puis rouvert
- **WHEN** dans une copie de l'éditeur, on rend inactif le bouton de suivi de l'arbre, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le bouton de suivi de l'arbre est inactif

#### Scenario: Suivi d'une table rouvert
- **WHEN** on rend inactif le bouton de suivi d'une table, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le bouton de suivi de la table est inactif

#### Scenario: Clé retirée de app.json
- **WHEN** l'état enregistré donne un suivi inactif à la vue `arbre`, et que le widget de cette vue ne déclare plus `followSelection`
- **THEN** l'application s'ouvre sans erreur ni avertissement, et l'arbre n'a pas de bouton de suivi

#### Scenario: Annuaire sans suivi
- **WHEN** l'état de session de l'annuaire, dont l'arbre ne déclare pas `followSelection`, est calculé
- **THEN** il ne contient rien pour la vue `arbre`

#### Scenario: Suivi d'une courbe rouvert
- **WHEN** on rend inactif le bouton de suivi d'une courbe, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** le bouton de suivi de la courbe est inactif

### Requirement: Fenêtre de design enregistrée
L'état de session SHALL garder, sous la clé `design`, la taille de la fenêtre de design, en points, et sa position quand le système la donne, telles qu'elles étaient à sa dernière fermeture ou à la fermeture de l'application. À l'entrée suivante en mode design, la fenêtre de design SHALL s'ouvrir à cette taille et, si elle est connue, à cette position. Le mode design lui-même SHALL NOT être enregistré : l'application se rouvre hors du mode design, sauf avec `--design`. Une taille qui n'est pas un nombre positif MUST être ignorée, comme celle de la fenêtre principale.

#### Scenario: Taille de la fenêtre de design gardée
- **WHEN** l'annuaire entre en mode design, que la fenêtre de design mesure 700 × 500 points, puis que l'application est fermée
- **THEN** l'état de session donne, sous `design`, la taille 700 × 500 points, et ne dit pas que le mode design était actif

#### Scenario: Taille restaurée
- **WHEN** l'annuaire est rouvert avec cet état de session, puis entre en mode design
- **THEN** la fenêtre de design est demandée à 700 × 500 points

### Requirement: État de session d'une application nouvelle ou réparée
L'état de session d'une application nouvelle SHALL être écrit à la fermeture seulement si son `app.json` a été créé. Celui d'une application en cours de réparation SHALL être restauré quand elle apparaît, et MUST NOT être écrit si elle n'est jamais apparue : le fichier d'état existant reste intact.

#### Scenario: Application nouvelle non enregistrée
- **WHEN** un dossier vide est ouvert avec état de session, puis que la fenêtre se ferme sans que rien soit enregistré
- **THEN** le dossier est toujours vide

#### Scenario: Réparation abandonnée
- **WHEN** une copie de l'annuaire qui a un état de session, et dont la classe racine a été renommée dans le modèle, est ouverte en mode design, puis fermée sans correction
- **THEN** `app.session.json` est inchangé, octet pour octet

#### Scenario: Réglages retrouvés après la réparation
- **WHEN** le même annuaire, dont l'état de session donne 200 points à la colonne `nom`, est réparé en mode design
- **THEN** la colonne `nom` de la table qui apparaît a 200 points de large

### Requirement: Onglet courant enregistré
L'état de session SHALL contenir, pour chaque pile d'onglets, désignée par son identifiant, l'identifiant de l'onglet courant. À l'ouverture, un onglet enregistré que la pile a encore SHALL être montré ; sinon, le premier l'est, sans avertissement à l'écran.

#### Scenario: Onglet rendu
- **WHEN** l'onglet `proprietes` de la pile `fiches` est montré, que l'application est fermée puis rouverte avec état de session
- **THEN** l'onglet courant de `fiches` est `proprietes`

#### Scenario: Onglet disparu
- **WHEN** l'état enregistré donne l'onglet `carte` à la pile `fiches`, qui n'a pas cet enfant
- **THEN** l'onglet courant est le premier

#### Scenario: Split devenu pile
- **WHEN** l'état enregistré donne des parts à `principal`, qui est maintenant une pile
- **THEN** ces parts sont ignorées, et l'onglet courant est le premier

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

### Requirement: Taille des listes enregistrée
L'état de session SHALL contenir, pour chaque vue formulaire désignée par son identifiant, la taille de chaque liste que l'utilisateur a changée : la classe qui déclare sa référence, le nom de cette référence, et la hauteur ou la largeur, en points. Une liste à sa taille de départ n'y est pas. La clé `design` SHALL contenir de même les tailles des listes de la fenêtre de design. Elles SHALL être restaurées à l'ouverture de l'application, et à chaque entrée en mode design. Une taille enregistrée pour une vue, une classe ou une référence qui n'existe plus, ou qui n'est pas un nombre fini strictement positif, SHALL être ignorée, sans erreur ni avertissement.

#### Scenario: Taille retrouvée
- **WHEN** dans une application d'essai dont la vue formulaire `fiche` montre la liste `interventions` avec sa fiche, on donne à cette liste la hauteur 200, que l'état de session est enregistré, et l'application rouverte avec lui
- **THEN** la liste `interventions` a la hauteur 200

#### Scenario: Aucune taille changée
- **WHEN** l'état de session de la même application est calculé sans aucune interaction
- **THEN** il ne contient rien pour la vue `fiche`

#### Scenario: Fenêtre de design
- **WHEN** en mode design, on donne à la table des colonnes d'une présentation la hauteur 150, que l'application est fermée puis rouverte avec son état de session, et que l'on entre en mode design
- **THEN** la table des colonnes a la hauteur 150

#### Scenario: Mode design quitté puis repris
- **WHEN** l'on donne à la table des colonnes d'une présentation la hauteur 150, que l'on quitte le mode design, puis que l'on y revient
- **THEN** la table des colonnes a la hauteur 150

#### Scenario: Configuration appliquée
- **WHEN** la liste `interventions` a la hauteur 200 dans la fenêtre principale, et que l'on applique en mode design un autre titre pour la fenêtre
- **THEN** elle a encore la hauteur 200

#### Scenario: Tailles sans objet
- **WHEN** l'état enregistré donne une hauteur à une liste d'une classe `Disparue`, la hauteur -5 à la liste `interventions`, et une hauteur à une vue `ancienne`, que l'application n'a pas
- **THEN** l'application s'ouvre sans erreur ni avertissement, et la liste `interventions` a sa taille de départ

### Requirement: Colonnes d'un conteneur enregistrées
L'état de session SHALL désigner une colonne lue sur un conteneur, et un critère de tri sur elle, par sa classe (`of`) et son chemin, celui-ci vide pour le libellé du conteneur. Une colonne enregistrée SHALL NOT être restaurée sur une autre de même chemin et d'une autre classe, ou sans classe.

#### Scenario: Colonnes de même chemin
- **WHEN** la table a les colonnes `{ "of": "Station", "path": "code" }` et `code`, qu'on élargit la première à 200 points, trie par elle, ferme l'application et la rouvre
- **THEN** la première a 200 points et trie la table, et la seconde a gardé sa largeur

### Requirement: Unités choisies enregistrées
L'état de session SHALL contenir, pour chaque grandeur dont l'utilisateur a choisi l'unité affichée, son nom et celui de l'unité, ou l'absence d'unité pour celle du modèle. Une grandeur jamais choisie SHALL NOT être enregistrée. À l'ouverture, ces unités SHALL être rétablies ; une grandeur ou une unité qui n'existe plus SHALL être ignorée.

#### Scenario: Unité gardée d'une session à l'autre
- **WHEN** l'utilisateur choisit `km` pour les distances, ferme l'application et la rouvre
- **THEN** les distances s'affichent en kilomètres

#### Scenario: Aucun choix
- **WHEN** l'utilisateur n'a choisi aucune unité
- **THEN** le fichier d'état ne contient pas de clé `units`

#### Scenario: Unité disparue
- **WHEN** l'état de session donne pour les distances l'unité `ft`, que l'application ne déclare plus
- **THEN** l'ouverture réussit, et les distances s'affichent comme sans choix

### Requirement: Unité des bornes enregistrée
Les bornes du filtre d'une colonne dont l'unité est lue sur un conteneur SHALL être enregistrées avec le nom de leur unité. À l'ouverture, elles SHALL garder les mêmes lignes, quelle que soit l'unité affichée ; si le catalogue ne connaît plus cette unité, elles SHALL s'appliquer aux seules valeurs qui la portent.

#### Scenario: Bornes gardées d'une session à l'autre
- **WHEN** la table des mesures garde les températures d'au moins 10 °C, et que l'on ferme puis rouvre l'application
- **THEN** la table garde les mêmes lignes, sans aucune vitesse

### Requirement: Unité d'un champ enregistrée
L'état de session SHALL contenir, pour chaque vue formulaire désignée par son identifiant, les unités choisies dans les listes de ses champs : la classe qui déclare l'attribut, le nom de l'attribut et celui de l'unité. Un champ à son unité par défaut n'y est pas. Elles SHALL être rétablies à l'ouverture ; une classe, un attribut ou une unité qui n'existe plus SHALL être ignoré, sans erreur ni avertissement.

#### Scenario: Unité retrouvée
- **WHEN** on choisit `km` dans la liste de l'altitude, que l'on ferme l'application et qu'on la rouvre
- **THEN** l'altitude est en kilomètres dans cette vue

#### Scenario: Aucun choix
- **WHEN** l'utilisateur n'a rien choisi dans les listes d'un formulaire
- **THEN** l'état de session ne contient pas d'unité pour cette vue

#### Scenario: Unité disparue
- **WHEN** l'état de session donne à l'altitude l'unité `ft`, que l'application ne connaît pas
- **THEN** l'ouverture réussit, et l'altitude a son unité par défaut

### Requirement: Écriture des coordonnées d'une vue enregistrée
L'état de session SHALL contenir, pour chaque vue formulaire où l'utilisateur en a choisi une, l'unité de ses coordonnées. Elle SHALL être rétablie à l'ouverture ; un nom inconnu SHALL être ignoré, sans erreur ni avertissement.

#### Scenario: Écriture retrouvée
- **WHEN** on choisit `DMS` dans la liste d'une latitude, que l'on ferme l'application et qu'on la rouvre
- **THEN** les coordonnées de cette vue sont en `dms`

#### Scenario: Écriture inconnue
- **WHEN** l'état de session donne `utm` pour les coordonnées d'une vue
- **THEN** l'ouverture réussit, et ses coordonnées ont leur unité par défaut

### Requirement: Fenêtres secondaires enregistrées
L'état de session SHALL contenir, pour chaque fenêtre secondaire, désignée par son identifiant : si elle est ouverte, sa taille en points, et sa position quand le système la donne. Une fenêtre fermée SHALL garder la taille et la position qu'elle avait à sa fermeture. La taille SHALL être suivie comme celle de la fenêtre principale (voir « Taille de la fenêtre suivie »). L'état des vues, des splits et des piles SHALL être enregistré de même, quelle que soit leur fenêtre.

#### Scenario: Fenêtre ouverte et déplacée
- **WHEN** la fenêtre `fiches` mesure 700 × 400 points à la position (1950, 80), et que l'état de session est calculé
- **THEN** il donne pour `fiches` une fenêtre ouverte, de 700 × 400 points, à cette position

#### Scenario: Fenêtre fermée par l'utilisateur
- **WHEN** `fiches`, ouverte au démarrage, mesure 700 × 400 points, puis est fermée
- **THEN** l'état de session donne pour `fiches` une fenêtre fermée, de 700 × 400 points

#### Scenario: Application fermée avec ses fenêtres
- **WHEN** `fiches` est ouverte, et que la fenêtre principale est fermée
- **THEN** l'état de session enregistré donne `fiches` ouverte

#### Scenario: Table d'une fenêtre secondaire
- **WHEN** la table d'une fenêtre secondaire est triée par `nom` décroissant
- **THEN** l'état de session a ce tri pour cette vue

### Requirement: Fenêtres secondaires restaurées
À l'ouverture avec état de session, chaque fenêtre secondaire que l'application a encore SHALL être ouverte ou fermée comme elle l'était, à sa taille, ramenée dans les bornes de `windows`, et à sa position si une partie de sa barre de titre y est visible sur un écran ; sinon, le système la place. Une fenêtre absente de l'état SHALL suivre `app.json`, et une fenêtre que l'application n'a plus SHALL être ignorée, sans avertissement à l'écran.

#### Scenario: Fenêtre retrouvée
- **WHEN** l'état enregistré donne `fiches` ouverte, de 700 × 400 points, et que `fiches` ne déclare pas `openAtStart`
- **THEN** l'application s'ouvre avec la fenêtre `fiches`, de 700 × 400 points

#### Scenario: Fenêtre fermée retrouvée
- **WHEN** l'état enregistré donne `fiches` fermée, et que `fiches` déclare `openAtStart`
- **THEN** l'application s'ouvre sans la fenêtre `fiches`

#### Scenario: Fenêtre nouvelle
- **WHEN** l'état enregistré ne dit rien de `fiches`, ouverte au démarrage
- **THEN** l'application s'ouvre avec la fenêtre `fiches`, à sa taille déclarée

#### Scenario: Fenêtre disparue
- **WHEN** l'état enregistré décrit une fenêtre `carte`, que l'application n'a pas
- **THEN** elle est ignorée, et le reste de l'état est restauré

#### Scenario: Écran débranché
- **WHEN** la position enregistrée est hors de tous les écrans
- **THEN** la fenêtre est demandée sans position

#### Scenario: Taille illisible
- **WHEN** la taille enregistrée n'est pas un nombre positif
- **THEN** la fenêtre prend sa taille déclarée
