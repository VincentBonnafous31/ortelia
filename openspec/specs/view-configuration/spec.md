# view-configuration Specification

## Purpose

Configurer une vue de l'application à sa place, en mode design : passer de la vue réelle à ses réglages essentiels, les changer ensemble, et revenir à la vue, en gardant une configuration sans erreur.

## Requirements

### Requirement: Bandeau d'une vue
En mode design, chaque vue d'une fenêtre de l'application SHALL avoir en haut un bandeau qui montre son identifiant et un bouton qui passe de la vue réelle à sa configuration, et retour. Hors du mode design, une vue MUST NOT avoir de bandeau.

#### Scenario: Entrée et sortie du mode design
- **WHEN** l'annuaire entre en mode design, puis en sort
- **THEN** les vues `arbre`, `personnes` et `proprietes` ont un bandeau à leur nom, montrent leur contenu, puis n'ont plus de bandeau

#### Scenario: Vue retournée
- **WHEN** on clique sur le bouton du bandeau de `personnes`
- **THEN** la configuration de `personnes` est dessinée à la place de la table, et les deux autres vues ne changent pas

### Requirement: Réglages gardés d'un côté à l'autre
Changer un réglage MUST NOT changer la configuration éditée avant Appliquer. Revenir à la vue réelle par le bouton SHALL garder les réglages en cours, et le bandeau SHALL les signaler par `*` après l'identifiant. Plusieurs vues SHALL pouvoir montrer leur configuration en même temps, chacune avec ses réglages.

#### Scenario: Aller et retour
- **WHEN** on choisit le genre arbre dans la configuration de `personnes`, puis qu'on clique deux fois sur le bouton de son bandeau
- **THEN** entre les deux clics la table est montrée et le bandeau porte `personnes *`, puis la configuration a toujours le genre arbre

#### Scenario: Deux vues
- **WHEN** les vues `arbre` et `personnes` montrent leur configuration, et qu'on applique celle de `personnes`
- **THEN** `arbre` montre toujours sa configuration, avec ses réglages

### Requirement: Vue configurée inactive
Tant qu'une vue montre sa configuration, ses actions et ses raccourcis SHALL être sans effet. Elle SHALL continuer de suivre la sélection qu'elle reçoit.

#### Scenario: Sélection suivie
- **WHEN** `personnes` montre sa configuration, qu'on clique sur `Dupont` dans l'arbre, puis qu'on revient à la vue réelle
- **THEN** `Dupont` est sélectionné dans la table

### Requirement: Vue ajoutée à configurer
Une vue ajoutée dans la fenêtre (voir `layout-editor`) SHALL paraître aussitôt, vide, et montrer sa configuration. La configuration d'une vue vide SHALL être remplie de propositions : le genre table s'il est possible, sinon vide, puis ce qui en découle. Une proposition que l'utilisateur n'a pas changée SHALL NOT être signalée dans le bandeau.

#### Scenario: Vue ajoutée
- **WHEN** l'annuaire est en mode design, en français, et qu'on ajoute une vue à droite de `proprietes`
- **THEN** la vue vide `vue-1` est dans la configuration éditée, et montre ses réglages : genre table, données `/annuaire/personnes`

#### Scenario: Première vue
- **WHEN** on clique sur `Ajouter une vue` dans une fenêtre sans contenu
- **THEN** la vue ajoutée prend toute la fenêtre et montre sa configuration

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

### Requirement: Données proposées
Pour une table, la configuration SHALL proposer les chemins de données qui finissent par une liste ; pour un arbre, la racine `/`, puis les chemins de références simples. Ce sont ceux que la vérification accepte (voir `app-config`), dans l'ordre du modèle, chacun suivi du nom de sa classe ; un chemin ne passe pas deux fois par la même référence. Pour une table, chaque liste qu'aucun de ces chemins n'atteint, mais qu'on atteint à travers d'autres listes, SHALL suivre, une fois, par son chemin le plus court ; elle SHALL NOT être choisie au départ s'il existe un autre chemin depuis la racine.

#### Scenario: Données de l'annuaire
- **WHEN** une vue de l'annuaire montre sa configuration
- **THEN** le genre table propose `/annuaire/personnes (Personne)` seul, et le genre arbre `/ (Racine)` et `/annuaire (Annuaire)`

#### Scenario: Classe qui se contient
- **WHEN** la classe racine `Dossier` a une liste contenante `enfants` et une référence simple contenante `parent`, toutes deux de type `Dossier`
- **THEN** une table propose `/enfants` et `/parent/enfants`, et rien d'autre

#### Scenario: Interventions de toutes les stations
- **WHEN** on ajoute une vue table au réseau de stations météo
- **THEN** ses données proposent `/stations (Station)` et `/zones (ZoneAlerte)`, puis `/stations/equipements (Equipement)` et `/stations/interventions (Intervention)` ; choisir cette dernière puis appliquer montre les interventions de toutes les stations

### Requirement: Données choisies au départ
Les données de la vue SHALL être choisies au départ. Pour un autre genre que le sien, ce SHALL être le premier chemin qu'aucune vue de ce genre ne montre, sinon le premier. Une table des problèmes SHALL montrer que ses données sont les problèmes de validation, sans choix de données ni de fichier.

#### Scenario: Liste pas encore montrée
- **WHEN** la classe `Annuaire` a une seconde liste, `services`, et qu'on ajoute une vue
- **THEN** sa configuration propose les deux listes, et `/annuaire/services` est choisie

#### Scenario: Table des problèmes
- **WHEN** une table des problèmes montre sa configuration
- **THEN** ses données ne se changent pas, et son genre, sa sélection et son identifiant se changent

### Requirement: Fichier des données
Quand aucune source ne remplit les données choisies, même en partie, et qu'une source peut les remplir, la configuration SHALL demander leur fichier : nouveau, existant ou aucun. Pour une vue qui montre déjà ces données, aucun SHALL être choisi au départ ; sinon, nouveau pour une table et aucun pour un arbre. Quand une source les remplit déjà, elle SHALL être nommée à la place.

#### Scenario: Données déjà remplies
- **WHEN** `personnes` montre sa configuration dans l'annuaire
- **THEN** aucun fichier n'est demandé, et la source `personnes` est nommée

#### Scenario: Données remplies en partie
- **WHEN** on y choisit le genre arbre et les données `/`
- **THEN** aucun fichier n'est demandé

#### Scenario: Données sans source
- **WHEN** la configuration de l'annuaire n'a pas de source, et qu'on ajoute une vue
- **THEN** un fichier est demandé, nouveau, de nom `personnes.json`

### Requirement: Fichier nouveau
Le nom d'un fichier nouveau SHALL être proposé d'après le dernier segment des données (ou la classe racine pour `/`), avec un numéro si ce nom est pris. L'extension `.json` SHALL être ajoutée si elle manque. Un nom vide, qui n'est pas un simple nom de fichier, ou celui d'un fichier qui existe ou qu'une source cite déjà, SHALL être refusé avec sa raison. Le fichier est créé quand la configuration est enregistrée (voir `configuration-preview`).

#### Scenario: Nom déjà pris
- **WHEN** le dossier contient `personnes.json`, qu'aucune source ne cite, et qu'on ajoute une vue
- **THEN** le nom proposé est `personnes-2.json`

#### Scenario: Fichier qui existe
- **WHEN** on tape `personnes` à la place
- **THEN** Appliquer est grisé, et la raison dit que ce fichier existe déjà

#### Scenario: Rien d'écrit avant Enregistrer
- **WHEN** on applique une table avec le fichier nouveau `gens.json`
- **THEN** la table est vide et sans erreur, et `gens.json` n'existe pas avant que la fenêtre de design enregistre

### Requirement: Fichier existant
Pour un fichier existant, un bouton « Choisir… » SHALL demander le fichier par la boîte du système (voir `file-chooser`), puis montrer son nom. Appliquer SHALL être grisé tant qu'aucun n'est choisi, et pour un fichier qu'une source cite déjà. Le chemin écrit SHALL être relatif au dossier de l'application si le fichier est dans ce dossier, avec des `/`, et absolu sinon.

#### Scenario: Données montrées aussitôt
- **WHEN** la configuration de l'annuaire n'a pas de source, et qu'on applique une table de `/annuaire/personnes` avec le fichier existant `personnes.json`
- **THEN** la table montre les dix personnes, et la source ajoutée a pour fichier `personnes.json`

#### Scenario: Fichier d'un sous-dossier
- **WHEN** le fichier choisi est `donnees/gens.json`, sous le dossier de l'application
- **THEN** la source ajoutée a pour fichier `donnees/gens.json`

### Requirement: Sélection partagée
Pour une table, un arbre ou un formulaire, la configuration SHALL proposer une sélection à part, puis un groupe par canal que d'autres vues utilisent, nommé par ces vues, puis chaque autre vue sans canal avec qui la partager, dans toutes les fenêtres de l'application. Une table des problèmes sans canal SHALL NOT être proposée, ni, pour un formulaire, un autre formulaire sans canal.

#### Scenario: Groupe de l'annuaire
- **WHEN** `personnes` montre sa configuration dans l'annuaire
- **THEN** la sélection propose `À part` et `Partagée avec arbre, proprietes`, qui est choisie

#### Scenario: Deux formulaires
- **WHEN** la fenêtre n'a que deux formulaires sans canal
- **THEN** la sélection de chacun ne propose que `À part`

#### Scenario: Vue d'une autre fenêtre
- **WHEN** la fenêtre principale a la table `personnes`, sans canal, qu'une fenêtre secondaire a une vue vide, et qu'on applique à celle-ci un formulaire dont la sélection est partagée avec `personnes`
- **THEN** la configuration déclare le canal `selection`, que la table envoie et reçoit, et que le formulaire reçoit

### Requirement: Sélection choisie au départ
La sélection de la vue SHALL être choisie au départ. Des canaux qui ne sont ni un partage ni une absence (un sens unique, plusieurs canaux) SHALL être montrés par un choix `Réglage actuel`, qui les garde. Pour une vue vide, SHALL être choisi le premier groupe ou la première vue du split le plus proche qui en propose un, sinon à part.

#### Scenario: Sens unique gardé
- **WHEN** l'arbre de l'annuaire envoie sur `personne` sans le recevoir, qu'on change son identifiant et qu'on applique
- **THEN** sa sélection était sur `Réglage actuel`, et ses canaux n'ont pas changé

#### Scenario: Vue ajoutée à un groupe
- **WHEN** on ajoute une vue à droite de `proprietes` dans l'annuaire
- **THEN** la sélection choisie est `Partagée avec arbre, personnes, proprietes`

### Requirement: Canal d'une sélection partagée
La vue SHALL recevoir le canal du groupe choisi et, si c'est une table ou un arbre, y envoyer sa sélection ; une table des problèmes ne fait qu'envoyer, et un formulaire que recevoir, sauf s'il déclare déjà un canal d'envoi : il envoie alors sur le canal choisi. Avec une vue sans canal, un canal SHALL être déclaré, `selection`, avec un numéro si ce nom est pris, et les deux vues SHALL le partager de la même façon. À part, la vue n'a aucun canal, et un arbre perd son suivi de la sélection. Un canal que plus aucune vue n'utilise à cause de ce geste SHALL être retiré. Les autres canaux et vues MUST NOT changer.

#### Scenario: Canal créé
- **WHEN** la fenêtre a un arbre `arbre` et une vue vide, sans canal, et qu'on applique à celle-ci une table dont la sélection est partagée avec lui
- **THEN** la configuration déclare le canal `selection`, que l'arbre et la table envoient et reçoivent

#### Scenario: Formulaire partagé
- **WHEN** la fenêtre a une table et un formulaire sans canal, et que l'on partage la sélection de la table avec ce formulaire
- **THEN** la table envoie et reçoit le canal `selection`, et le formulaire le reçoit sans rien envoyer

#### Scenario: Formulaire qui envoie
- **WHEN** un formulaire envoie et reçoit le canal `personne`, et que l'on applique un nouvel identifiant, puis la sélection d'une vue du canal `autre`
- **THEN** il envoie et reçoit `personne` après le premier geste, `autre` après le second

#### Scenario: Canal retiré
- **WHEN** seules deux tables partagent le canal `selection`, et qu'on met l'une à part, puis l'autre
- **THEN** le canal est gardé après la première, et retiré après la seconde

#### Scenario: Arbre à part
- **WHEN** un arbre déclare `followSelection`, et qu'on met sa sélection à part
- **THEN** il n'a plus de `followSelection`, et la configuration est sans erreur

### Requirement: Identifiant d'une vue
L'identifiant SHALL être modifiable. Tant que celui d'une vue vide est un nom donné par Ortelia (`vue-1`) et que l'utilisateur n'en a pas tapé, il SHALL être proposé d'après les réglages : le dernier segment des données d'une table, `arbre` ou `formulaire` en français, `tree` ou `form` en anglais, avec un numéro à partir de 2 si ce nom est pris. Un identifiant vide, ou celui d'une autre vue ou d'un split, SHALL être refusé avec sa raison.

#### Scenario: Identifiant qui suit le genre
- **WHEN** on ajoute une vue dans l'annuaire, puis qu'on y choisit formulaire
- **THEN** l'identifiant proposé est `personnes-2`, puis `formulaire`

#### Scenario: Identifiant tapé
- **WHEN** on tape `detail`, puis qu'on change de genre
- **THEN** l'identifiant reste `detail`

#### Scenario: Identifiant déjà pris
- **WHEN** on tape `principal`, identifiant d'un split de l'annuaire
- **THEN** Appliquer est grisé, et la raison dit que ce nom est déjà pris

### Requirement: Appliquer les réglages
Appliquer SHALL écrire les réglages en une seule transaction de la configuration éditée, puis montrer la vue réelle, à la même place et du même poids. Seul ce qui change SHALL être écrit : à genre égal, les autres clés du widget sont gardées. Une source ajoutée SHALL être au format JSON, de cible les données choisies, d'identifiant leur dernier segment, numéroté s'il est pris. La configuration SHALL NOT avoir d'erreur de plus.

#### Scenario: Vue ajoutée puis appliquée
- **WHEN** dans l'annuaire, on ajoute une vue à droite de `proprietes`, puis qu'on applique ses propositions
- **THEN** la table `personnes-2` montre les dix personnes, sans source de plus, et un clic sur une de ses lignes la sélectionne aussi dans `arbre` et dans `personnes`

#### Scenario: Réglage changé seul
- **WHEN** on change l'identifiant de `personnes` en `gens`, et qu'on applique
- **THEN** la vue `gens` garde son bandeau d'actions, son menu, ses données et ses canaux

#### Scenario: Données non enregistrées gardées
- **WHEN** le prénom de `Dupont` est changé et appliqué sans être enregistré, puis qu'on applique une vue ajoutée
- **THEN** le prénom changé est gardé, et la source `personnes` est toujours modifiée

#### Scenario: Fenêtre de l'annuaire refaite
- **WHEN** sur une application sans contenu, au modèle et à la racine de l'annuaire, on ajoute et applique un arbre de `/`, à sa droite une table de `/annuaire/personnes` avec un fichier nouveau, puis à droite de celle-ci un formulaire, les trois partageant leur sélection, qu'on enregistre et qu'on rouvre
- **THEN** les trois vues sont à leur place, l'application s'ouvre sans erreur, et une personne ajoutée au fichier puis cliquée dans l'arbre est sélectionnée dans la table et montrée dans le formulaire

### Requirement: Contenu remplacé annoncé
Changer le genre d'une vue SHALL remplacer son widget : seuls ses canaux, repris par le réglage de la sélection, sont gardés. Changer les données d'une table SHALL retirer de son bandeau d'actions et de son menu les entrées dont l'action ne convient plus. Donner un fichier à des données sans source SHALL effacer les objets qui y sont déjà. Avant Appliquer, la configuration SHALL annoncer ce qui sera perdu, sans boîte de confirmation ; elle n'annonce rien quand rien n'est perdu.

#### Scenario: Table changée en arbre
- **WHEN** on choisit le genre arbre pour `personnes`
- **THEN** un avertissement dit que son bandeau d'actions et son menu contextuel seront perdus, et après Appliquer la vue est un arbre sans menu déclaré

#### Scenario: Action qui ne convient plus
- **WHEN** la classe `Annuaire` a une seconde liste, `services`, et qu'on la choisit pour `personnes`
- **THEN** l'avertissement nomme `Ajouter une personne`, et Appliquer retire cette entrée du bandeau et du menu, sans erreur de configuration

#### Scenario: Objets sans fichier
- **WHEN** la configuration de l'annuaire n'a pas de source, qu'on ajoute une personne dans la table, puis qu'on y choisit un fichier nouveau
- **THEN** un avertissement dit que les objets déjà saisis, qui ne sont dans aucun fichier, seront effacés

#### Scenario: Vue vide
- **WHEN** on choisit le genre arbre pour une vue vide
- **THEN** aucun avertissement n'est montré

### Requirement: Appliquer impossible
Appliquer SHALL être grisé, avec sa raison, quand un réglage est refusé, que l'aperçu n'est pas à jour, qu'une boîte de l'application ou de la fenêtre de design attend une réponse, ou qu'une saisie de l'application n'est pas appliquée. Il SHALL être grisé sans raison quand rien ne change.

#### Scenario: Aperçu figé
- **WHEN** le modèle édité a une erreur, et que `personnes` montre sa configuration
- **THEN** Appliquer est grisé, la raison dit que l'aperçu n'est pas à jour, et les réglages en cours sont gardés

#### Scenario: Rien de changé
- **WHEN** on ouvre la configuration de `personnes` sans rien changer
- **THEN** Appliquer est grisé

### Requirement: Abandon des réglages
Annuler SHALL abandonner les réglages en cours et montrer la vue réelle, sans changer la configuration : une vue ajoutée reste, vide. Sortir du mode design, supprimer la vue ou recharger la configuration SHALL abandonner aussi ses réglages, sans question.

#### Scenario: Annuler
- **WHEN** on choisit le genre arbre pour `personnes`, puis Annuler
- **THEN** la table est montrée, la configuration n'a pas changé, et rouvrir la configuration montre le genre table

#### Scenario: Sortie du mode design
- **WHEN** une vue a des réglages en cours, qu'on sort du mode design puis qu'on y entre à nouveau
- **THEN** la vue réelle est montrée, et ses réglages sont ceux de la configuration

### Requirement: Configuration changée ailleurs
La fenêtre de design SHALL rester active pendant qu'une vue montre sa configuration. Quand la configuration éditée ou le modèle change, les choix proposés et les réglages que l'utilisateur n'a pas changés SHALL suivre. Un réglage en cours qui n'est plus possible SHALL être gardé et refusé, avec sa raison.

#### Scenario: Vue renommée dans la fenêtre de design
- **WHEN** `personnes` a le genre arbre en cours, et qu'on la renomme `gens` dans la fenêtre de design
- **THEN** la vue `gens` montre toujours sa configuration, d'identifiant `gens` et de genre arbre en cours

#### Scenario: Données qui n'existent plus
- **WHEN** les données `/annuaire/services` sont en cours de choix, et que la référence `services` est supprimée du modèle
- **THEN** Appliquer est grisé, et la raison dit que ces données n'existent plus

### Requirement: Tout configurer
Un bouton « Tout configurer… » SHALL montrer la vue dans la fenêtre de design, comme l'entrée « Configurer… » du menu de la disposition (voir `layout-editor`), et garder les réglages en cours.

#### Scenario: Vue montrée dans la fenêtre de design
- **WHEN** on clique sur « Tout configurer… » dans la configuration de `personnes`
- **THEN** la vue `personnes` est sélectionnée dans la fenêtre de design, qui passe devant

### Requirement: Affichage de la configuration d'une vue
L'interface SHALL dessiner le bandeau et la configuration tels que les donne la présentation, dans la langue courante de la fenêtre principale, et émettre une intention par interaction. L'identifiant SHALL venir en premier, avant le genre, les données, le fichier, la sélection et les actions. La configuration SHALL défiler quand la vue est trop petite. Le menu de la disposition SHALL s'ouvrir aussi par un clic droit sur le bandeau ou sur la configuration.

#### Scenario: Genre choisi
- **WHEN** dans un test sans écran, on clique sur le genre `Arbre`
- **THEN** l'interface émet la seule intention de choisir ce genre pour cette vue

#### Scenario: Configuration en anglais
- **WHEN** l'annuaire est en anglais, et que `personnes` montre sa configuration
- **THEN** ses genres sont `Table`, `Tree`, `Form` et `Empty`, et ses boutons `Apply`, `Cancel` et `Configure all…`

#### Scenario: Identifiant en premier
- **WHEN** dans un test sans écran, une table montre sa configuration
- **THEN** le champ de l'identifiant est au-dessus des genres

### Requirement: Actions proposées
La configuration d'une table ou d'un arbre SHALL proposer des actions d'après ses données : pour une table, une création par classe concrète que sa liste accepte, puis une suppression, puis un export dans chaque format ; pour un arbre, une création par classe concrète de chaque liste qu'il montre, puis une suppression. Un arbre sans liste SHALL NOT avoir d'action proposée, ni une liste qu'une source en lecture seule remplit, sauf les exports d'une table. Une table des problèmes, un formulaire et une vue vide n'ont pas d'actions. Deux créations de la même classe SHALL être distinguées par la classe du contenant et la liste.

#### Scenario: Actions de l'annuaire
- **WHEN** les vues `personnes` et `arbre` montrent leur configuration
- **THEN** chacune propose `Ajouter : Personne` puis `Supprimer`, cochées dans le menu, et cochées aussi dans le bandeau pour la table ; la table propose ensuite `Exporter en CSV…`, `Exporter en JSON…` et `Exporter en XML…`, décochées ; l'arbre n'a ni case de bandeau, ni export

#### Scenario: Plusieurs classes et plusieurs listes
- **WHEN** la classe `Annuaire` a une seconde liste, `services`, dont le type a une sous-classe concrète
- **THEN** la table de `services` propose une création par classe, et l'arbre une par classe des deux listes

#### Scenario: Même classe dans deux listes
- **WHEN** l'arbre montre deux listes d'`Annuaire` de type `Personne`, `personnes` et `anciens`
- **THEN** ses créations sont `Ajouter : Personne (Annuaire, personnes)` et `Ajouter : Personne (Annuaire, anciens)`

#### Scenario: Données en lecture seule
- **WHEN** la source `personnes` est en lecture seule, et qu'on ajoute une table de ses données
- **THEN** sa configuration ne propose que les trois exports, et celle de l'arbre de l'annuaire, sans autre liste, ne propose aucune action

### Requirement: Cases d'une action
Une case SHALL être cochée quand la vue cite l'action à cet endroit, sous-menus compris. Pour une vue vide ou un autre genre que le sien, toutes SHALL être décochées. Une action que la vue cite sans qu'elle soit proposée SHALL avoir sa ligne, à son libellé, après les autres. Changer le genre ou les données SHALL oublier les cases changées ; une case changée dont la ligne disparaît SHALL être oubliée aussi.

#### Scenario: Vue ajoutée
- **WHEN** on ajoute une vue dans l'annuaire
- **THEN** `Ajouter : Personne` et `Supprimer` sont proposées, décochées

#### Scenario: Autre action citée
- **WHEN** le menu de `personnes` cite aussi une action `SaveAll` sans libellé
- **THEN** une dernière ligne, `Enregistrer`, est cochée dans le menu seul

#### Scenario: Case remise
- **WHEN** on décoche puis recoche une case
- **THEN** le bandeau ne signale aucun réglage en cours, et Appliquer est grisé

#### Scenario: Données changées
- **WHEN** on coche une case, puis qu'on choisit d'autres données
- **THEN** la case changée est oubliée ; choisir de nouveau les mêmes la garde

### Requirement: Action réutilisée
Cocher une case SHALL utiliser l'action de l'application qui fait déjà ce que la ligne propose, celle que la vue cite d'abord. Une création convient si elle crée la même classe dans la même liste, pour ce contenant ; une suppression, si elle accepte tous les objets que la ligne supprime ; un export, s'il écrit le même format, quelles que soient ses options. Une ligne SHALL dire, en infobulle, l'action qui existe, ou qu'elle sera créée.

#### Scenario: Seconde table
- **WHEN** on ajoute une table de `/annuaire/personnes` dans l'annuaire, qu'on coche les quatre cases de la création et de la suppression, et qu'on applique
- **THEN** son bandeau et son menu citent `ajouter-personne` et `supprimer-personne`, et la configuration n'a pas d'action de plus

#### Scenario: Case décochée
- **WHEN** on décoche `Supprimer` du bandeau de `personnes`, et qu'on applique
- **THEN** le bandeau n'a plus que `ajouter-personne`, le menu n'a pas changé, et l'action existe toujours

#### Scenario: Sous-menu vidé
- **WHEN** on décoche du menu la seule action d'un sous-menu, et qu'on applique
- **THEN** le sous-menu est retiré

### Requirement: Action créée
Quand aucune action ne convient, Appliquer SHALL la créer, une fois pour les deux cases, avec un identifiant libre fait du verbe et de la classe, dans la langue des textes d'Ortelia, et un texte neuf, de clé `action-` suivie de l'identifiant, rempli dans chaque langue de l'application. Une suppression SHALL être limitée à la classe de la liste d'une table, ou à celle des listes d'un arbre s'il n'y en a qu'une ; sinon elle accepte tout objet. Un export SHALL être créé sans libellé, donc avec le texte d'Ortelia, et sans option, avec un identifiant fait du verbe et du format. Un texte de cette clé que rien ne cite SHALL être repris tel quel. Une case cochée puis décochée avant Appliquer ne crée rien.

#### Scenario: Actions de l'annuaire refaites
- **WHEN** l'annuaire n'a pas d'action, qu'on coche les quatre cases de la création et de la suppression de `personnes`, puis qu'on applique
- **THEN** en une transaction, la configuration a les actions `ajouter-personne` (contenant `Annuaire`, référence `personnes`, Ctrl+N) et `supprimer-personne` (classe `Personne`, Suppr), de textes `Ajouter : Personne` et `Supprimer` en français, `Add: Person` et `Delete` en anglais, et elle est sans erreur

#### Scenario: Personne ajoutée et supprimée
- **WHEN** on clique ensuite sur `Ajouter : Personne`, puis qu'on supprime la personne créée
- **THEN** la table a onze lignes, puis dix

#### Scenario: Sous-classe
- **WHEN** la liste accepte `Service` et sa sous-classe `Agence`, et qu'on coche la création de chacune
- **THEN** l'action de `Agence` déclare sa classe, et celle de `Service` n'en déclare pas

#### Scenario: Export créé
- **WHEN** on coche `Exporter en CSV…` dans le bandeau de `personnes`, et qu'on applique
- **THEN** la configuration a l'action `exporter-csv`, de genre `ExportCsv`, sans autre clé, citée par le bandeau, et elle est sans erreur

#### Scenario: Export réutilisé
- **WHEN** l'application a déjà une action `ExportCsv` de séparateur `tab`, et qu'on coche `Exporter en CSV…` pour une autre table
- **THEN** cette table cite l'action existante

### Requirement: Raccourci d'une action créée
Une création SHALL recevoir le premier de Ctrl+N et Ctrl+Maj+N qu'aucune action de l'application n'utilise ; une suppression SHALL recevoir Suppr, si aucune action de la vue ni de la fenêtre ne l'utilise ; sinon aucun raccourci, comme un export. Si les cases cochées donnaient le même raccourci à deux actions de la vue, Appliquer SHALL être grisé, avec sa raison.

#### Scenario: Raccourcis pris
- **WHEN** une table propose trois créations, et qu'on les coche toutes dans une application sans action
- **THEN** la première a Ctrl+N, la deuxième Ctrl+Maj+N, la troisième aucun raccourci

#### Scenario: Suppression dans une autre table
- **WHEN** `supprimer-personne` a déjà le raccourci Suppr, et qu'on coche `Supprimer` pour la table des services
- **THEN** l'action créée, `supprimer-service`, a aussi Suppr, et la configuration est sans erreur

#### Scenario: Même raccourci dans une vue
- **WHEN** deux créations de l'application ont Ctrl+N, et qu'on les coche dans le même arbre
- **THEN** Appliquer est grisé, et la raison cite Ctrl+N

### Requirement: Affichage des actions d'une vue
L'interface SHALL dessiner les actions en une grille, une ligne par action et une colonne par endroit, chaque case nommée par son action et son endroit, et émettre une intention par case cliquée.

#### Scenario: Case cliquée
- **WHEN** dans un test sans écran, on clique sur la case `Menu` de `Supprimer`
- **THEN** l'interface émet la seule intention de changer cette case pour cette vue

#### Scenario: Actions en anglais
- **WHEN** l'annuaire est en anglais, et que `personnes` montre sa configuration
- **THEN** les lignes sont `Add: Person` et `Delete`, et les colonnes `Toolbar` et `Menu`

### Requirement: Boutons d'un arbre
Pour un arbre, la configuration SHALL proposer une case par bouton de son bandeau : `Tout déplier`, `Tout replier` et `Suivre la sélection`, cochées d'après son widget. Appliquer SHALL écrire les cases changées, et elles seules : cocher met la clé à `true`, décocher la retire. `Suivre la sélection` SHALL être grisée et décochée, avec sa raison, quand la sélection choisie ne fait rien recevoir à l'arbre ; si elle le fait de nouveau, la case SHALL retrouver son état.

#### Scenario: Boutons cochés
- **WHEN** on coche les trois cases dans la configuration de l'arbre de l'annuaire, et qu'on applique
- **THEN** son widget a `expandAll`, `collapseAll` et `followSelection` à `true`, et l'arbre a les trois boutons

#### Scenario: Bouton décoché
- **WHEN** l'arbre déclare `"followSelection": false`, qu'on décoche `Suivre la sélection` et qu'on applique
- **THEN** le widget n'a plus la clé `followSelection`

#### Scenario: Case remise
- **WHEN** on coche `Tout déplier`, puis qu'on le décoche
- **THEN** la configuration n'a plus de réglage en cours, et Appliquer est grisé

#### Scenario: Sélection à part
- **WHEN** l'arbre suit la sélection, qu'on met sa sélection à part, puis qu'on la partage de nouveau
- **THEN** la case du suivi est grisée et décochée avec sa raison, puis active et cochée

#### Scenario: Autre genre
- **WHEN** la configuration d'un formulaire ou d'une vue vide est montrée
- **THEN** elle ne propose aucune de ces cases

#### Scenario: Case dessinée
- **WHEN** dans un test sans écran, on clique sur la case `Tout déplier` de la configuration de l'arbre
- **THEN** l'interface émet la demande de cocher ce bouton

### Requirement: Filtre d'un arbre dans sa configuration
Le groupe des boutons d'un arbre SHALL se nommer `Bandeau` (`Band` en anglais) et proposer aussi une case `Filtrer` (`Filter`), avec les règles des autres cases : elle écrit `filter` à `true`, ou retire la clé.

#### Scenario: Filtre coché
- **WHEN** on coche `Filtrer` dans la configuration de l'arbre de l'annuaire, et qu'on applique
- **THEN** son widget a `filter` à `true`, et l'arbre a un filtre

### Requirement: Création sans contenant à sélectionner
La configuration d'un arbre MUST NOT proposer une création dans la liste d'un objet remplacé par ses enfants, sauf si cette liste a un nœud intermédiaire. La suppression des objets de la liste reste proposée.

#### Scenario: Liste d'un objet remplacé
- **WHEN** les groupes de la racine sont déclarés avec `inline`, et leur liste `membres` sans `group`
- **THEN** l'arbre propose la suppression d'une personne, et aucune création

#### Scenario: Liste sous un nœud intermédiaire
- **WHEN** la liste `membres` est déclarée avec `group`
- **THEN** l'arbre propose aussi la création d'une personne

### Requirement: Suivi d'une table dans sa configuration
Pour une table, sauf celle des problèmes, la configuration SHALL proposer dans le groupe `Bandeau` la case `Suivre la sélection`, avec les règles de celle d'un arbre.

#### Scenario: Suivi coché
- **WHEN** on partage la sélection de la table de l'annuaire avec celle de l'arbre, qu'on coche `Suivre la sélection`, et qu'on applique
- **THEN** son widget a `followSelection` à `true`, et la table a le bouton, actif

### Requirement: Données de l'objet sélectionné
Pour une table, la configuration SHALL proposer aussi, après les chemins depuis la racine, chaque liste contenante du modèle qu'aucun de ces chemins n'atteint sans traverser de liste, depuis la classe qui la déclare ; son libellé dit que la liste est celle de l'objet sélectionné. Elle SHALL NOT être choisie au départ s'il existe un chemin depuis la racine. La choisir puis appliquer SHALL écrire `from` et `data` ; la table SHALL montrer aussitôt la liste de l'objet déjà sélectionné, sans attendre une autre sélection. Choisir ensuite un chemin depuis la racine SHALL retirer `from`. Ces données ne demandent pas de fichier. Tant que la sélection choisie ne fait rien recevoir à la table, Appliquer SHALL être grisé, avec sa raison.

#### Scenario: Mesures proposées
- **WHEN** on ajoute une vue table au réseau de stations météo
- **THEN** ses données proposent `/stations (Station)`, `/zones (ZoneAlerte)`, puis notamment `Station de la sélection : /interventions (Intervention)` et `Capteur de la sélection : /mesures (Mesure)`

#### Scenario: Mesures choisies
- **WHEN** on choisit ces données, en partageant la sélection de l'arbre, et qu'on applique
- **THEN** le widget a `"from": "Capteur"` et `"data": "/mesures"`, la configuration est sans erreur, et la vue montre les mesures du capteur sélectionné dans l'arbre

#### Scenario: Sélection à part
- **WHEN** on choisit ces données et qu'on met la sélection de la vue à part
- **THEN** Appliquer est grisé, et la raison demande de partager la sélection

#### Scenario: Retour à un chemin depuis la racine
- **WHEN** la vue `mesures` montre sa configuration, qu'on choisit `/stations` et qu'on applique
- **THEN** le widget a `"data": "/stations"`, et n'a plus la clé `from`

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

### Requirement: Sélection d'une courbe partagée
Une courbe SHALL partager sa sélection comme une table : elle reçoit le canal du groupe choisi et y envoie sa sélection (voir « Canal d'une sélection partagée »). À part, elle n'a aucun canal et perd son suivi de la sélection.

#### Scenario: Courbe partagée
- **WHEN** on applique à une vue vide une courbe dont la sélection est partagée avec l'arbre
- **THEN** la courbe envoie et reçoit le canal de l'arbre

### Requirement: Suivi d'une courbe dans sa configuration
Pour une courbe, la configuration SHALL proposer dans le groupe `Bandeau` la case `Suivre la sélection`, avec les règles de celle d'un arbre. Changer le genre d'une courbe qui la déclare SHALL annoncer qu'elle est supprimée.

#### Scenario: Suivi coché
- **WHEN** on coche `Suivre la sélection` dans la configuration d'une courbe qui reçoit un canal, et qu'on applique
- **THEN** son widget a `followSelection` à `true`, et la courbe a le bouton, actif

### Requirement: Seuils d'une courbe perdus
Appliquer d'autres données à une courbe SHALL retirer ses seuils, avec ses séries et ses lacunes : ils sont ceux de ses mesures. La configuration SHALL l'annoncer comme pour les séries, quand les données ou le genre d'une courbe qui a des seuils changent.

#### Scenario: Autres données
- **WHEN** l'on choisit d'autres données pour une courbe qui a deux seuils
- **THEN** un avertissement dit que ses séries et ses seuils seront perdus, et Appliquer laisse la courbe sans seuil
