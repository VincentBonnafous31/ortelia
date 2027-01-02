# layout-editor Specification Delta

## ADDED Requirements

### Requirement: Fenêtres du menu
Après le niveau de la fenêtre, le menu de la disposition SHALL avoir un sous-menu « Fenêtres » : une entrée par fenêtre secondaire, à son titre, dans l'ordre de `windows`, puis « Ajouter une fenêtre ». L'entrée d'une fenêtre SHALL l'ouvrir, ou la demander au premier plan si elle est ouverte, sans changer la configuration. Quand la disposition n'est pas modifiable, ces entrées SHALL rester, sans « Ajouter une fenêtre » : la saisie à terminer peut être dans une fenêtre fermée.

#### Scenario: Fenêtre rouverte
- **WHEN** la fenêtre `fiches`, de titre `Fiches`, est fermée, qu'aucune action ne l'ouvre, et qu'on choisit `Fiches` dans le sous-menu `Fenêtres` de la vue `arbre`
- **THEN** la fenêtre est ouverte, et la configuration n'est pas modifiée

#### Scenario: Application à une fenêtre
- **WHEN** l'annuaire, sans fenêtre secondaire, est en mode design, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le sous-menu `Fenêtres` n'a que l'entrée `Ajouter une fenêtre`

### Requirement: Ajouter une fenêtre
« Ajouter une fenêtre » SHALL ajouter à la fin de `windows` une fenêtre sans contenu, sans titre ni taille, et l'ouvrir. Son identifiant SHALL être `fenetre-` en français, `window-` en anglais, suivi du plus petit nombre à partir de 1 qu'aucune fenêtre n'a. Aucune action ni entrée de menu MUST NOT être ajoutée.

#### Scenario: Première fenêtre
- **WHEN** l'annuaire est en mode design, en français, et qu'on choisit `Ajouter une fenêtre`
- **THEN** la configuration a la fenêtre `fenetre-1`, ouverte et vide, avec le bouton `Ajouter une vue`, et l'avertissement d'une fenêtre qu'aucune entrée n'ouvre

#### Scenario: Première vue de la fenêtre
- **WHEN** on choisit ensuite `Ajouter une vue` dans cette fenêtre
- **THEN** son contenu est la vue vide `vue-1`, qui montre sa configuration, et la fenêtre principale n'a pas changé

### Requirement: Déplacer vers une autre fenêtre
Une vue, un split et une pile d'onglets SHALL proposer « Déplacer vers » : la fenêtre principale et chaque fenêtre secondaire, à son titre, sauf celle qui contient ce niveau, puis « Nouvelle fenêtre ». Le contenu SHALL se mettre à droite de tout ce que montre la fenêtre choisie, comme déposé contre son bord droit, ou la remplir si elle est vide. Une nouvelle fenêtre SHALL être ajoutée comme par « Ajouter une fenêtre ». « Nouvelle fenêtre » SHALL être grisée pour le seul contenu d'une fenêtre.

#### Scenario: Vers une fenêtre qui a un contenu
- **WHEN** la fenêtre secondaire `fiches` a la vue `proprietes`, la table `personnes` de la fenêtre principale est filtrée par `dup`, et qu'on choisit `Déplacer vers`, puis `Fiches`, sur `personnes`
- **THEN** le contenu de `fiches` est un split horizontal de `proprietes` et `personnes`, à parts égales, celui de la fenêtre principale est `arbre`, et la table est toujours filtrée par `dup`

#### Scenario: Vers une nouvelle fenêtre
- **WHEN** l'annuaire, sans fenêtre secondaire, est en mode design, et qu'on déplace `proprietes` vers une nouvelle fenêtre
- **THEN** la fenêtre `fenetre-1`, ouverte, a pour contenu `proprietes`, en une seule transaction

### Requirement: Fenêtres après un déplacement
Un contenu déplacé d'une fenêtre à une autre, par le menu ou à la souris, SHALL garder son identifiant, son titre, son widget, son état et ses réglages en cours. La fenêtre qu'il quitte SHALL suivre les règles d'un déplacement dans une même fenêtre, et rester, vide, s'il en était le seul contenu. Une fenêtre secondaire où il arrive SHALL être ouverte, et demandée au premier plan si elle l'était déjà.

#### Scenario: Vers une fenêtre fermée
- **WHEN** `fiches` est fermée, et qu'on y déplace `personnes`
- **THEN** `fiches` est ouverte

#### Scenario: Dernière vue d'une fenêtre
- **WHEN** on déplace `proprietes`, seul contenu de `fiches`, vers la fenêtre principale
- **THEN** `fiches` reste ouverte, sans contenu, et `proprietes` est à droite du contenu de la fenêtre principale

### Requirement: Glisser d'une fenêtre à l'autre
Un contenu tenu à la souris SHALL pouvoir être déposé dans une autre fenêtre ouverte de l'application, aux mêmes places et avec la même marque que dans la sienne ; une fenêtre vide est une seule place, teintée en entier. Relâcher hors de toute place MUST NOT rien changer.

#### Scenario: Place dans une autre fenêtre
- **WHEN** on tient la vue `personnes` de la fenêtre principale près du bord gauche de `proprietes`, dans la fenêtre `fiches`
- **THEN** la marque est la moitié gauche de `proprietes`, et relâcher fait de `fiches` un split horizontal de `personnes` et `proprietes`

#### Scenario: Fenêtre vide
- **WHEN** on tient `personnes` au-dessus d'une fenêtre secondaire sans contenu
- **THEN** la marque est toute la fenêtre, et relâcher l'y met

#### Scenario: Seule vue de sa fenêtre
- **WHEN** `fiches` n'a que la vue `proprietes`, et que la fenêtre principale est ouverte
- **THEN** `proprietes` peut être prise, et aucune place n'est donnée dans `fiches`

#### Scenario: Geste entre deux fenêtres
- **WHEN** dans un test sans écran, on glisse le bandeau de `personnes` jusqu'au milieu de la fenêtre `fiches`, puis qu'on relâche
- **THEN** l'interface émet la seule intention que la présentation donne pour cette place

#### Scenario: Relâché hors des fenêtres
- **WHEN** on relâche `personnes` hors de toute fenêtre de l'application
- **THEN** aucune intention n'est émise

### Requirement: Fenêtre visée par le glissement
Quand des fenêtres se recouvrent sous la souris, la place SHALL être dans celle du contenu tenu, sinon dans celle qui a eu le focus en dernier. La barre de titre et les bords d'une fenêtre, comme toute la fenêtre de design, SHALL cacher ce qu'ils recouvrent, sans donner de place. Là où le système ne dit pas où sont les fenêtres (Wayland), seule la fenêtre du contenu tenu SHALL donner des places.

#### Scenario: Fenêtres qui se recouvrent
- **WHEN** la souris, hors de la fenêtre du contenu tenu, est au-dessus de deux autres fenêtres de l'application
- **THEN** la place est dans celle des deux qui a eu le focus en dernier

#### Scenario: Fenêtre de design devant
- **WHEN** la fenêtre de design, qui a eu le focus après `fiches`, la recouvre sous la souris
- **THEN** aucune place n'est donnée

#### Scenario: Barre de titre
- **WHEN** la fenêtre `fiches` est au-dessus de la fenêtre principale, et qu'on relâche sur sa propre barre de titre la vue `proprietes`, prise dans `fiches`
- **THEN** aucune intention n'est émise

#### Scenario: Places inconnues
- **WHEN** le système ne donne pas la place des fenêtres, et que la souris quitte celle du contenu tenu
- **THEN** aucune place n'est donnée

## MODIFIED Requirements

### Requirement: Menu de la disposition
En mode design, un clic droit n'importe où dans une vue d'une fenêtre de l'application SHALL ouvrir un menu qui montre un sous-menu par niveau : la vue, puis chaque split et chaque pile d'onglets qui la contient, du plus proche au plus lointain, puis sa fenêtre, puis « Fenêtres » (voir « Fenêtres du menu »). Seul l'en-tête d'une table dont les colonnes sont au choix SHALL garder son propre menu (voir `table-view`). Un niveau SHALL être nommé par son genre et son identifiant ; la fenêtre principale est `Fenêtre`, une autre `Fenêtre : ` suivi de son titre. Hors du mode design, et dans la fenêtre de design, ces entrées MUST NOT être présentes.

#### Scenario: Niveaux d'une vue de l'annuaire
- **WHEN** l'annuaire est en mode design, en français, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `Vue : proprietes`, `Split : principal`, `Split : general`, `Fenêtre`, puis `Fenêtres`

#### Scenario: Clic droit sur un champ
- **WHEN** dans un test sans écran, l'annuaire étant en mode design, on fait un clic droit sur le champ `Prénom` du formulaire
- **THEN** le même menu s'ouvre

#### Scenario: Après les actions de l'application
- **WHEN** l'annuaire est en mode design, et qu'on fait un clic droit sur la ligne `Dupont` de la table
- **THEN** la ligne est sélectionnée, et le menu montre `Ajouter une personne`, `Supprimer`, un séparateur, puis les niveaux de la vue `personnes`

#### Scenario: Hors du mode design
- **WHEN** l'annuaire n'est pas en mode design, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** aucun menu ne s'ouvre

#### Scenario: En-tête en mode design
- **WHEN** dans un test sans écran, l'annuaire est en mode design, sa table des personnes laisse choisir ses colonnes, et qu'on fait un clic droit sur l'en-tête `Nom`, puis sur la ligne `Dupont`
- **THEN** le premier clic ouvre le menu des colonnes, et le second celui de la disposition à sa place

#### Scenario: Vue d'une fenêtre secondaire
- **WHEN** l'annuaire, dont la fenêtre `fiches`, de titre `Fiches`, a pour contenu la vue `proprietes`, est en mode design, et qu'on fait un clic droit dans cette vue
- **THEN** le menu montre `Vue : proprietes`, `Fenêtre : Fiches`, puis `Fenêtres`

### Requirement: Disposition non modifiable
Quand l'application ne suit pas la configuration éditée, le menu SHALL montrer à la place des niveaux la seule entrée `Aperçu non à jour`, qui en donne les raisons. Quand un formulaire d'une de ses fenêtres a des modifications non appliquées, ou que la fenêtre de design attend la réponse à une boîte, il SHALL montrer à leur place une seule entrée grisée qui demande de terminer d'abord.

#### Scenario: Configuration en erreur
- **WHEN** l'annuaire est en mode design, que la configuration éditée a une erreur, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu ne montre que `Aperçu non à jour`, qui ouvre la boîte des raisons

#### Scenario: Saisie en cours
- **WHEN** le `prenom` de `Dupont` est changé sans être appliqué dans la fenêtre principale, puis qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu ne montre qu'une entrée grisée, `Terminez d'abord la saisie ou la boîte ouverte`

#### Scenario: Saisie dans une fenêtre fermée
- **WHEN** la fenêtre `fiches`, de titre `Fiches`, est fermée avec une saisie non appliquée, puis qu'on fait un clic droit dans la vue `arbre`
- **THEN** les entrées de la disposition sont la même entrée grisée, puis `Fenêtres`, dont la seule entrée, `Fiches`, ouvre la fenêtre

### Requirement: Geste appliqué à la configuration
Chaque geste SHALL changer la configuration éditée en une transaction, tout de suite, et l'application SHALL le montrer. Les vues SHALL garder leur contenu : sélection, tri, filtre et nœuds dépliés. La fenêtre de design SHALL garder son objet montré, sa saisie en cours et ses nœuds dépliés.

#### Scenario: Vue gardée
- **WHEN** la table de l'annuaire est filtrée par `dup` et `Dupont` y est sélectionné, puis qu'on ajoute une vue à droite de `personnes`
- **THEN** la table est toujours filtrée par `dup`, et `Dupont` toujours sélectionné

#### Scenario: Saisie de la fenêtre de design gardée
- **WHEN** la fenêtre de design montre la vue `personnes`, dont le poids est changé sans être appliqué, puis qu'on ajoute une vue à gauche de `arbre`
- **THEN** la fenêtre de design montre toujours la vue `personnes`, avec sa saisie

#### Scenario: Geste non enregistré
- **WHEN** l'on ajoute une vue
- **THEN** le titre de la fenêtre de design commence par `*`, et `app.json` n'est pas écrit

### Requirement: Supprimer une vue
« Supprimer », sur une vue, SHALL demander confirmation dans une boîte de sa fenêtre qui la nomme. À la confirmation, la vue est supprimée et ses voisines gardent leurs proportions. Un split ou une pile à qui il ne resterait qu'un enfant SHALL disparaître : cet enfant prend sa place, son poids et son titre d'onglet. Dans une pile qui reste, l'onglet suivant, ou à défaut le dernier, SHALL devenir courant. Les sources, les canaux, les actions et les données MUST NOT changer.

#### Scenario: Split qui disparaît
- **WHEN** l'annuaire est en mode design, qu'on supprime la vue `proprietes` et qu'on confirme
- **THEN** le split `general` a pour enfants `arbre`, de part 0,2, et `personnes`, de part 0,8, et le split `principal` n'existe plus

#### Scenario: Trois enfants
- **WHEN** un split a trois vues de poids 50, 30 et 20, qu'on supprime la dernière et qu'on confirme
- **THEN** il garde les deux autres, de parts 0,625 et 0,375

#### Scenario: Dernière vue
- **WHEN** le contenu de la fenêtre est une seule vue, qu'on la supprime et qu'on confirme
- **THEN** la fenêtre n'a plus de contenu, et montre le bouton « Ajouter une vue »

#### Scenario: Suppression abandonnée
- **WHEN** l'on répond Annuler dans la boîte
- **THEN** la configuration n'est pas changée

#### Scenario: Onglet supprimé
- **WHEN** une pile a trois onglets, qu'on supprime la vue du deuxième, courant, et qu'on confirme
- **THEN** la pile garde les deux autres, et l'ancien troisième est courant

#### Scenario: Dernière vue d'une fenêtre secondaire
- **WHEN** la fenêtre `fiches` n'a que la vue `proprietes`, qu'on la supprime et qu'on confirme
- **THEN** `fiches` reste déclarée et ouverte, sans contenu, et la fenêtre principale n'a pas changé

### Requirement: Garder la taille de la fenêtre
En mode design, la taille d'une fenêtre de l'application SHALL NOT être écrite dans la configuration sans demande. « Garder cette taille », au niveau de la fenêtre, SHALL y écrire sa largeur et sa hauteur actuelles, en points entiers, dans les bornes d'une taille de fenêtre. L'entrée SHALL être grisée quand la configuration les a déjà.

#### Scenario: Taille gardée
- **WHEN** l'annuaire est en mode design, que sa fenêtre passe à 1200 × 800 points, puis qu'on choisit `Garder cette taille`
- **THEN** `window` a la largeur 1200 et la hauteur 800 dans la configuration, et l'entrée est ensuite grisée

#### Scenario: Taille changée sans demande
- **WHEN** la fenêtre passe à 1200 × 800 points, sans autre geste
- **THEN** la configuration n'est pas changée

#### Scenario: Taille d'une fenêtre secondaire
- **WHEN** la fenêtre `fiches` passe à 640 × 480 points, puis qu'on choisit `Garder cette taille` au niveau `Fenêtre : Fiches`
- **THEN** cette fenêtre a la largeur 640 et la hauteur 480 dans la configuration, et `window` n'a pas changé

### Requirement: Configurer un niveau
« Configurer… », sur une vue, un split ou la fenêtre, SHALL sélectionner l'objet dans la fenêtre de design, comme un clic sur son nœud, et mettre cette fenêtre au premier plan. Une saisie en cours dans la fenêtre de design SHALL passer par sa boîte « Modifications non appliquées ».

#### Scenario: Vue configurée
- **WHEN** l'annuaire est en mode design, et qu'on choisit `Configurer…` sur la vue `personnes`
- **THEN** la fenêtre de design montre le formulaire de `personnes`, son nœud est sélectionné, et elle est mise au premier plan

#### Scenario: Titre de la fenêtre
- **WHEN** on choisit `Configurer…` au niveau `Fenêtre`
- **THEN** la fenêtre de design montre le formulaire de la fenêtre, où son titre se choisit

#### Scenario: Fenêtre secondaire configurée
- **WHEN** on choisit `Configurer…` au niveau `Fenêtre : Fiches`
- **THEN** la fenêtre de design montre le formulaire de cette fenêtre

### Requirement: Fenêtre sans contenu en mode design
En mode design, une fenêtre de l'application sans contenu SHALL montrer en son centre un bouton « Ajouter une vue », qui met une vue vide dans toute la fenêtre. Un clic droit dans cette fenêtre SHALL ouvrir le menu du niveau de la fenêtre et de « Fenêtres ». Le bouton SHALL être grisé quand la disposition n'est pas modifiable.

#### Scenario: Première vue
- **WHEN** un dossier vide est ouvert, en français, en mode design, et qu'on choisit le bouton `Ajouter une vue`
- **THEN** le contenu de la fenêtre est la vue vide `vue-1`, et la configuration n'a pas d'erreur

#### Scenario: Disposition de l'annuaire refaite
- **WHEN** ensuite on ajoute une vue à droite de `vue-1`, puis une à droite de `vue-2`, qu'on règle les séparations à 20/80 et 65/35, qu'on enregistre et qu'on rouvre l'application
- **THEN** sa disposition est un split horizontal de `vue-1`, de part 0,2, et d'un split horizontal de `vue-2` et `vue-3`, de parts 0,65 et 0,35

### Requirement: Textes de la disposition
Les textes du menu, de sa boîte et du bouton SHALL être dans la langue courante de l'application, en français et en anglais.

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est en mode design, en anglais, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `View: proprietes`, `Split: principal`, `Split: general`, `Window`, puis `Windows`

### Requirement: Contenu pris à la souris
En mode design, l'utilisateur SHALL pouvoir prendre une vue par son bandeau, ou l'enfant d'une pile par le titre de son onglet, et le déposer à une autre place de sa fenêtre, ou d'une autre (voir « Glisser d'une fenêtre à l'autre »). Le dépôt SHALL être une transaction sur la configuration éditée, que l'application montre aussitôt. Le contenu déplacé SHALL garder son identifiant, son titre, son widget, son état et ses réglages en cours. Rien ne SHALL pouvoir être pris quand la disposition n'est pas modifiable, ni hors du mode design ; la seule vue d'une fenêtre SHALL pouvoir l'être quand une autre fenêtre de l'application est ouverte.

#### Scenario: Vue gardée
- **WHEN** la table est filtrée par `dup`, un réglage de sa configuration est en cours, et qu'on la dépose au-dessous de `proprietes`
- **THEN** la table est toujours filtrée par `dup`, et son bandeau montre toujours `personnes *`

#### Scenario: Une seule transaction
- **WHEN** on dépose une vue ailleurs
- **THEN** la révision de la configuration éditée augmente d'une seule, et `app.json` n'est pas écrit

#### Scenario: Disposition non modifiable
- **WHEN** un formulaire d'une fenêtre de l'application a des modifications non appliquées
- **THEN** aucune vue ne peut être prise, et une intention de déplacement ne change rien

#### Scenario: Geste de l'interface
- **WHEN** dans un test sans écran, on glisse le bandeau de `proprietes` jusqu'à la moitié gauche de l'arbre, près de son bord, puis qu'on relâche
- **THEN** l'interface émet la seule intention que la présentation donne pour cette place

#### Scenario: Geste abandonné
- **WHEN** on tient une vue au-dessus d'une autre, et qu'on appuie sur Échap avant de relâcher
- **THEN** aucune intention n'est émise
