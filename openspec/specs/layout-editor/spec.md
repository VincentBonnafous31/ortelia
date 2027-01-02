# layout-editor Specification

## Purpose

Disposer les fenêtres de l'application là où on les voit : en mode design, un clic droit dans une fenêtre ajoute, supprime et arrange les vues et les splits de la configuration éditée, la souris les déplace d'une place ou d'une fenêtre à l'autre, et les séparations déplacées y écrivent leurs poids.

## Requirements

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

### Requirement: Niveau entouré
Tant que le sous-menu d'un niveau est ouvert, l'interface SHALL entourer la place de la vue ou du split qu'il désigne.

#### Scenario: Split entouré
- **WHEN** dans un test sans écran, on ouvre le sous-menu `Split : principal` du menu de la vue `personnes`
- **THEN** un cadre entoure la table et le formulaire, et pas l'arbre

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

### Requirement: Ajouter une vue
« Ajouter une vue », sur une vue, un split ou une pile d'onglets, SHALL proposer quatre côtés : à droite, à gauche, au-dessus et au-dessous. Un nouveau split SHALL prendre la place, le poids et le titre d'onglet de ce niveau, et contenir ce niveau et une vue vide, dans l'ordre du côté choisi, à parts égales. Rien d'autre MUST NOT changer.

#### Scenario: Vue ajoutée à droite
- **WHEN** l'annuaire est en mode design, et qu'on ajoute une vue à droite de `arbre`
- **THEN** le premier enfant du split `general` est un split horizontal de part 0,2, dont les enfants sont `arbre` puis la vue vide `vue-1`, de part 0,5 chacun ; le split `principal` est inchangé

#### Scenario: Vue ajoutée sous toute la fenêtre
- **WHEN** on ajoute une vue au-dessous du split `general`
- **THEN** le contenu de la fenêtre est un split vertical, dont les enfants sont `general`, avec ses parts, puis la vue vide ajoutée

#### Scenario: Vue ajoutée à côté d'un onglet
- **WHEN** l'onglet `personnes` d'une pile a un titre, et qu'on ajoute une vue à droite de `personnes`
- **THEN** l'onglet est un split de `personnes` et de la vue ajoutée, sous le même titre

### Requirement: Identifiants donnés
Une vue, un split et une pile d'onglets ajoutés SHALL recevoir un identifiant : `vue-`, `split-` ou `onglets-` en français, `view-`, `split-` ou `tabs-` en anglais, suivi du plus petit nombre à partir de 1 qu'aucun contenu d'aucune fenêtre de l'application n'a déjà.

#### Scenario: Premier nombre libre
- **WHEN** la configuration a déjà les vues `vue-1` et `vue-3`, et qu'on ajoute une vue en français
- **THEN** elle a pour identifiant `vue-2`

#### Scenario: Nombre pris dans une autre fenêtre
- **WHEN** la fenêtre principale a la vue `vue-1`, qu'une fenêtre secondaire a la vue `vue-2`, et qu'on ajoute une vue en français dans la fenêtre principale
- **THEN** elle a pour identifiant `vue-3`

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

### Requirement: Arranger un split
Un split SHALL proposer de changer de direction, d'inverser l'ordre de ses enfants et d'égaliser leurs tailles. Chaque enfant SHALL garder sa part quand la direction ou l'ordre change. Égaliser SHALL donner la même part à chacun, dans la fenêtre comme dans la configuration.

#### Scenario: Direction changée
- **WHEN** on choisit `Mettre l'un sous l'autre` sur le split `principal`
- **THEN** `personnes` est au-dessus de `proprietes`, aux parts 0,65 et 0,35, et le menu de ce split propose ensuite `Mettre côte à côte`

#### Scenario: Ordre inversé
- **WHEN** on choisit `Inverser l'ordre` sur le split `general`
- **THEN** ses enfants sont `principal`, de part 0,8, puis `arbre`, de part 0,2

#### Scenario: Tailles égales
- **WHEN** l'utilisateur a mis le split `principal` à 55/45 avant d'entrer en mode design, puis choisit `Égaliser les tailles`
- **THEN** ses deux parts valent 0,5, dans la fenêtre et dans la configuration

### Requirement: Séparation écrite en mode design
En mode design, quand l'utilisateur a fini de déplacer une séparation, le poids de chaque enfant du split SHALL être écrit dans la configuration éditée : des pourcentages entiers, d'au moins 1, de somme 100, que la fenêtre montre aussitôt. Rien n'est écrit pendant le geste. Si le split n'a pas les mêmes enfants dans la configuration éditée, le déplacement SHALL rester un réglage de l'utilisateur.

#### Scenario: Poids écrits à la fin du geste
- **WHEN** l'annuaire est en mode design, et qu'on glisse la séparation du split `principal` jusqu'aux parts 0,5472 et 0,4528, puis qu'on relâche
- **THEN** `personnes` a le poids 55 et `proprietes` le poids 45 dans la configuration, en une seule transaction, et les parts montrées sont 0,55 et 0,45

#### Scenario: Trois enfants
- **WHEN** les parts d'un split de trois enfants sont 1/3 chacune à la fin du geste
- **THEN** leurs poids sont trois entiers de somme 100, qui diffèrent d'un au plus

#### Scenario: Hors du mode design
- **WHEN** l'annuaire n'est pas en mode design, et qu'on déplace la même séparation
- **THEN** aucune configuration n'est changée, et l'état de session porte les nouvelles parts

#### Scenario: Pendant une saisie
- **WHEN** un formulaire de la fenêtre principale a des modifications non appliquées, qu'on déplace deux fois la séparation du split `principal`, puis qu'on applique
- **THEN** la configuration et la fenêtre ont les parts du second déplacement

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

### Requirement: Interactions de la disposition traduites en intentions
L'interface SHALL dessiner les entrées, les textes et l'état que donne la présentation, et émettre pour chaque entrée choisie l'intention qu'elle porte ; elle MUST NOT calculer ni le split, ni la place, ni les poids.

#### Scenario: Entrée choisie
- **WHEN** dans un test sans écran, on choisit `à droite` dans `Ajouter une vue` du niveau `Vue : personnes`
- **THEN** l'interface émet la seule intention d'ajouter une vue à droite de `personnes`

### Requirement: Textes de la disposition
Les textes du menu, de sa boîte et du bouton SHALL être dans la langue courante de l'application, en français et en anglais.

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est en mode design, en anglais, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `View: proprietes`, `Split: principal`, `Split: general`, `Window`, puis `Windows`

### Requirement: Vue ajoutée dans un onglet
« Ajouter une vue » SHALL proposer aussi `dans un onglet`. Sur l'enfant d'une pile, la vue vide ajoutée SHALL venir juste après lui dans cette pile ; sur une pile, à la fin de celle-ci ; ailleurs, une pile nouvelle SHALL prendre la place et le poids du niveau, et contenir le niveau puis la vue. La vue ajoutée SHALL être l'onglet courant.

#### Scenario: Pile créée
- **WHEN** l'annuaire est en mode design, en français, et qu'on ajoute une vue dans un onglet sur `personnes`
- **THEN** le premier enfant du split `principal` est la pile `onglets-1`, de part 0,65, dont les onglets sont `personnes` puis `vue-1`, qui est courant

#### Scenario: Onglet ajouté à une pile
- **WHEN** ensuite on montre l'onglet `personnes` et on ajoute une vue dans un onglet sur `personnes`
- **THEN** la pile a pour onglets `personnes`, `vue-2` puis `vue-1`, sans pile nouvelle, et `vue-2` est courant

### Requirement: Split mis en onglets
Un split SHALL proposer `Mettre en onglets`, et une pile `Mettre côte à côte` et `Mettre l'un sous l'autre`. Le conteneur SHALL garder son identifiant, son poids, son titre, sa place et ses enfants, dans le même ordre, et les vues leur contenu.

#### Scenario: Aller et retour
- **WHEN** on choisit `Mettre en onglets` sur le split `principal`, puis `Mettre côte à côte` sur la pile obtenue
- **THEN** `principal` est d'abord une pile de `personnes` et `proprietes`, puis de nouveau un split horizontal, aux parts 0,65 et 0,35

#### Scenario: Contenu gardé
- **WHEN** la table est filtrée par `dup`, puis qu'on met le split `principal` en onglets
- **THEN** la table est toujours filtrée par `dup`

### Requirement: Onglet déplacé
Une pile SHALL proposer `Déplacer l'onglet courant à gauche` et `Déplacer l'onglet courant à droite`, qui échangent l'onglet courant avec son voisin et le gardent courant. L'entrée SHALL être grisée quand il n'y a pas de voisin de ce côté.

#### Scenario: Onglet déplacé à droite
- **WHEN** la pile a pour onglets `personnes`, courant, puis `proprietes`, et qu'on déplace l'onglet courant à droite
- **THEN** les onglets sont `proprietes` puis `personnes`, toujours courant, et le menu propose ensuite de le déplacer à gauche seulement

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

### Requirement: Déposer à côté
Déposé dans le quart d'une vue le plus proche d'un de ses bords, le contenu SHALL se mettre de ce côté d'elle, ou de la pile dont elle est un onglet. Si elle est déjà dans un split de cette direction, il SHALL s'y insérer ; sinon un nouveau split SHALL prendre sa place et contenir les deux, à parts égales, comme « Ajouter une vue ». Déposé à moins de 12 points d'un bord de la fenêtre, il SHALL se mettre le long de ce bord, à côté de tout le reste ; un titre d'onglet reste un titre, même contre ce bord. Un déplacement MUST NOT laisser un split dans un autre de même direction à la place d'un conteneur disparu : ses enfants passent alors dans l'autre, avec leur part.

#### Scenario: Sous une autre vue
- **WHEN** dans l'annuaire, on dépose `proprietes` au bas de `arbre`
- **THEN** la fenêtre est `general` : un split vertical de `arbre` et `proprietes`, de part 0,2, puis `personnes`, de part 0,8

#### Scenario: Ordre changé
- **WHEN** on dépose `proprietes` à gauche de `personnes`
- **THEN** le split `principal` a pour enfants `proprietes`, de part 0,35, puis `personnes`, de part 0,65

#### Scenario: Direction changée
- **WHEN** on dépose `proprietes` au bas de `personnes`
- **THEN** le second enfant de `general` est un split vertical de `personnes` et `proprietes`, de part 0,8, et le split `principal` n'existe plus

#### Scenario: Le long de la fenêtre
- **WHEN** on dépose `arbre` contre le bord bas de la fenêtre
- **THEN** le contenu de la fenêtre est un split vertical de `principal` puis de `arbre`

#### Scenario: Pas de split imbriqué
- **WHEN** la fenêtre est `arbre` à côté d'un split vertical `split-1` de `personnes` et `proprietes`, et qu'on dépose `arbre` contre le bord bas de la fenêtre
- **THEN** le contenu de la fenêtre est `split-1`, d'enfants `personnes`, `proprietes` et `arbre`

#### Scenario: Onglet sorti de sa pile
- **WHEN** la pile `fiches` a les onglets `personnes`, courant, et `proprietes`, et qu'on dépose `personnes` près de son propre bord droit
- **THEN** la pile disparaît, et `proprietes` puis `personnes` sont côte à côte dans `general`

### Requirement: Parts après un déplacement
Un contenu inséré dans un split existant SHALL recevoir la part moyenne de ses enfants, et les autres SHALL garder leurs proportions entre eux ; les poids de ce split SHALL être écrits en pourcentages entiers de somme 100. Dans le split qu'il quitte, les enfants qui restent SHALL garder leurs proportions. Un contenu déplacé dans son propre split SHALL garder sa part.

#### Scenario: Tailles de l'utilisateur
- **WHEN** les trois enfants de `general` ont été mis à 0,5, 0,25 et 0,25 avant le mode design, et qu'on dépose `personnes`, le dernier, au bas de `arbre`, le premier
- **THEN** `general` donne 0,67 au nouveau split et 0,33 à `proprietes`

#### Scenario: Troisième enfant
- **WHEN** on dépose `proprietes` à droite de `arbre`
- **THEN** `general` a trois enfants, `arbre`, `proprietes` et `personnes`, de parts 0,14, 0,33 et 0,53

### Requirement: Déposer dans une pile
Déposé au milieu d'une vue, le contenu SHALL se mettre dans un onglet juste après elle, dans sa pile ou dans une nouvelle qui prend sa place, comme « Ajouter une vue », « dans un onglet ». Déposé sur le titre d'un onglet, il SHALL se mettre avant lui dans sa moitié gauche, après lui dans sa moitié droite. Son onglet SHALL devenir courant. Une pile MUST NOT être déposée dans une autre pile. Un déplacement MUST NOT laisser une pile dans une autre à la place d'un conteneur disparu : ses onglets passent alors dans l'autre, qui suit la sélection (`followSelection`) si l'une des deux la suivait.

#### Scenario: Pile créée
- **WHEN** on dépose `proprietes` au milieu de `personnes`
- **THEN** le second enfant de `general` est la pile `onglets-1`, de part 0,8, d'onglets `personnes` et `proprietes`, courant, et le split `principal` n'existe plus

#### Scenario: Onglets rangés
- **WHEN** la pile `fiches` a les onglets `personnes` et `proprietes`, et qu'on dépose le titre `personnes` sur la moitié droite du titre `proprietes`
- **THEN** les onglets sont `proprietes` puis `personnes`, courant

#### Scenario: Titre en haut de la fenêtre
- **WHEN** les titres de la pile sont contre le bord haut de la fenêtre, et qu'on dépose `personnes` à 4 points de ce bord, sur la moitié droite du titre `proprietes`
- **THEN** les onglets sont `proprietes` puis `personnes`

#### Scenario: Vue ajoutée entre deux onglets
- **WHEN** on dépose `arbre` sur la moitié gauche du titre `proprietes`
- **THEN** la pile a pour onglets `personnes`, `arbre`, courant, puis `proprietes`

#### Scenario: Pile fondue dans une autre
- **WHEN** la pile `pile` a pour onglets `arbre` et un split de la vue `b` et de la pile `fiches`, qui suit la sélection, et qu'on dépose `b` sur la moitié droite du titre `arbre`
- **THEN** les onglets de `pile` sont `arbre`, `b`, puis ceux de `fiches`, et `pile` suit la sélection

### Requirement: Marque de la place
Pendant le geste, l'interface SHALL teinter la place que donne la présentation : la moitié de la vue du côté choisi, la vue entière pour un onglet, une barre au bord d'un titre, une bande le long de la fenêtre. Une place où le dépôt ne changerait rien, ou serait impossible, MUST NOT être marquée, et y relâcher MUST NOT rien changer. La marque montre le côté, non la taille finale.

#### Scenario: Place sans effet
- **WHEN** on tient `proprietes` près du bord droit de `personnes`, ou au-dessus d'elle-même
- **THEN** aucune place n'est donnée

#### Scenario: Côté marqué
- **WHEN** on tient `proprietes` près du bord gauche de `personnes`
- **THEN** la marque est la moitié gauche de `personnes`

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
