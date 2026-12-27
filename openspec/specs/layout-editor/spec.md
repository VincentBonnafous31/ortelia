# layout-editor Specification

## Purpose

Disposer la fenêtre de l'application là où on la voit : en mode design, un clic droit dans la fenêtre principale ajoute, supprime et arrange les vues et les splits de la configuration éditée, et les séparations déplacées y écrivent leurs poids.

## Requirements

### Requirement: Menu de la disposition
En mode design, un clic droit n'importe où dans une vue de la fenêtre principale SHALL ouvrir un menu qui montre un sous-menu par niveau : la vue, puis chaque split qui la contient, du plus proche au plus lointain, puis la fenêtre. Un niveau SHALL être nommé par son genre et son identifiant. Hors du mode design, et dans la fenêtre de design, ces entrées MUST NOT être présentes.

#### Scenario: Niveaux d'une vue de l'annuaire
- **WHEN** l'annuaire est en mode design, en français, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `Vue : proprietes`, `Split : principal`, `Split : general`, puis `Fenêtre`

#### Scenario: Clic droit sur un champ
- **WHEN** dans un test sans écran, l'annuaire étant en mode design, on fait un clic droit sur le champ `Prénom` du formulaire
- **THEN** le même menu s'ouvre

#### Scenario: Après les actions de l'application
- **WHEN** l'annuaire est en mode design, et qu'on fait un clic droit sur la ligne `Dupont` de la table
- **THEN** la ligne est sélectionnée, et le menu montre `Ajouter une personne`, `Supprimer`, un séparateur, puis les niveaux de la vue `personnes`

#### Scenario: Hors du mode design
- **WHEN** l'annuaire n'est pas en mode design, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** aucun menu ne s'ouvre

### Requirement: Niveau entouré
Tant que le sous-menu d'un niveau est ouvert, l'interface SHALL entourer la place de la vue ou du split qu'il désigne.

#### Scenario: Split entouré
- **WHEN** dans un test sans écran, on ouvre le sous-menu `Split : principal` du menu de la vue `personnes`
- **THEN** un cadre entoure la table et le formulaire, et pas l'arbre

### Requirement: Disposition non modifiable
Quand la fenêtre principale ne suit pas la configuration éditée, le menu SHALL montrer à la place des niveaux la seule entrée `Aperçu non à jour`, qui en donne les raisons. Quand un formulaire de la fenêtre principale a des modifications non appliquées, ou que la fenêtre de design attend la réponse à une boîte, il SHALL montrer à leur place une seule entrée grisée qui demande de terminer d'abord.

#### Scenario: Configuration en erreur
- **WHEN** l'annuaire est en mode design, que la configuration éditée a une erreur, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu ne montre que `Aperçu non à jour`, qui ouvre la boîte des raisons

#### Scenario: Saisie en cours
- **WHEN** le `prenom` de `Dupont` est changé sans être appliqué dans la fenêtre principale, puis qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu ne montre qu'une entrée grisée, `Terminez d'abord la saisie ou la boîte ouverte`

### Requirement: Geste appliqué à la configuration
Chaque geste SHALL changer la configuration éditée en une transaction, tout de suite, et la fenêtre principale SHALL le montrer. Les vues SHALL garder leur contenu : sélection, tri, filtre et nœuds dépliés. La fenêtre de design SHALL garder son objet montré, sa saisie en cours et ses nœuds dépliés.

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
« Ajouter une vue », sur une vue ou un split, SHALL proposer quatre côtés : à droite, à gauche, au-dessus et au-dessous. Un nouveau split SHALL prendre la place et le poids de ce niveau, et contenir ce niveau et une vue vide, dans l'ordre du côté choisi, à parts égales. Rien d'autre MUST NOT changer.

#### Scenario: Vue ajoutée à droite
- **WHEN** l'annuaire est en mode design, et qu'on ajoute une vue à droite de `arbre`
- **THEN** le premier enfant du split `general` est un split horizontal de part 0,2, dont les enfants sont `arbre` puis la vue vide `vue-1`, de part 0,5 chacun ; le split `principal` est inchangé

#### Scenario: Vue ajoutée sous toute la fenêtre
- **WHEN** on ajoute une vue au-dessous du split `general`
- **THEN** le contenu de la fenêtre est un split vertical, dont les enfants sont `general`, avec ses parts, puis la vue vide ajoutée

### Requirement: Identifiants donnés
Une vue et un split ajoutés SHALL recevoir un identifiant : `vue-` ou `split-` en français, `view-` ou `split-` en anglais, suivi du plus petit nombre à partir de 1 qu'aucune vue ni aucun split n'a déjà.

#### Scenario: Premier nombre libre
- **WHEN** la configuration a déjà les vues `vue-1` et `vue-3`, et qu'on ajoute une vue en français
- **THEN** elle a pour identifiant `vue-2`

### Requirement: Supprimer une vue
« Supprimer », sur une vue, SHALL demander confirmation dans une boîte de la fenêtre principale qui la nomme. À la confirmation, la vue est supprimée et ses voisines gardent leurs proportions. Un split à qui il ne resterait qu'un enfant SHALL disparaître : cet enfant prend sa place et son poids. Les sources, les canaux, les actions et les données MUST NOT changer.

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
En mode design, la taille de la fenêtre principale SHALL NOT être écrite dans la configuration sans demande. « Garder cette taille », au niveau de la fenêtre, SHALL y écrire sa largeur et sa hauteur actuelles, en points entiers, dans les bornes de `window`. L'entrée SHALL être grisée quand la configuration les a déjà.

#### Scenario: Taille gardée
- **WHEN** l'annuaire est en mode design, que sa fenêtre passe à 1200 × 800 points, puis qu'on choisit `Garder cette taille`
- **THEN** `window` a la largeur 1200 et la hauteur 800 dans la configuration, et l'entrée est ensuite grisée

#### Scenario: Taille changée sans demande
- **WHEN** la fenêtre passe à 1200 × 800 points, sans autre geste
- **THEN** la configuration n'est pas changée

### Requirement: Configurer un niveau
« Configurer… », sur une vue, un split ou la fenêtre, SHALL sélectionner l'objet dans la fenêtre de design, comme un clic sur son nœud, et mettre cette fenêtre au premier plan. Une saisie en cours dans la fenêtre de design SHALL passer par sa boîte « Modifications non appliquées ».

#### Scenario: Vue configurée
- **WHEN** l'annuaire est en mode design, et qu'on choisit `Configurer…` sur la vue `personnes`
- **THEN** la fenêtre de design montre le formulaire de `personnes`, son nœud est sélectionné, et elle est mise au premier plan

#### Scenario: Titre de la fenêtre
- **WHEN** on choisit `Configurer…` au niveau `Fenêtre`
- **THEN** la fenêtre de design montre le formulaire de la fenêtre, où son titre se choisit

### Requirement: Fenêtre sans contenu en mode design
En mode design, une fenêtre principale sans contenu SHALL montrer en son centre un bouton « Ajouter une vue », qui met une vue vide dans toute la fenêtre. Un clic droit dans cette fenêtre SHALL ouvrir le menu du seul niveau `Fenêtre`. Le bouton SHALL être grisé quand la disposition n'est pas modifiable.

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
Les textes du menu, de sa boîte et du bouton SHALL être dans la langue courante de la fenêtre principale, en français et en anglais.

#### Scenario: Menu en anglais
- **WHEN** l'annuaire est en mode design, en anglais, et qu'on fait un clic droit dans la vue `proprietes`
- **THEN** le menu montre `View: proprietes`, `Split: principal`, `Split: general`, puis `Window`
