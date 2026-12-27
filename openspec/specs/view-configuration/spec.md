# view-configuration Specification

## Purpose

Configurer une vue de la fenêtre principale à sa place, en mode design : passer de la vue réelle à ses réglages essentiels, les changer ensemble, et revenir à la vue, en gardant une configuration sans erreur.

## Requirements

### Requirement: Bandeau d'une vue
En mode design, chaque vue de la fenêtre principale SHALL avoir en haut un bandeau qui montre son identifiant et un bouton qui passe de la vue réelle à sa configuration, et retour. Hors du mode design, une vue MUST NOT avoir de bandeau.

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
La configuration SHALL proposer quatre genres : table, arbre, formulaire et vide. Table et arbre SHALL être grisés, avec la raison, sans classe racine ; table SHALL l'être aussi quand aucune liste n'est accessible depuis la racine.

#### Scenario: Annuaire
- **WHEN** la vue `personnes` de l'annuaire montre sa configuration
- **THEN** les quatre genres sont actifs, et table est choisi

#### Scenario: Sans classe racine
- **WHEN** on ajoute une vue dans une application neuve, dont le modèle est vide
- **THEN** table et arbre sont grisés, la raison demande de choisir la classe racine dans la fenêtre de design, et vide est choisi

### Requirement: Données proposées
Pour une table, la configuration SHALL proposer les chemins de données qui finissent par une liste ; pour un arbre, la racine `/`, puis les chemins de références simples. Ce sont ceux que la vérification accepte (voir `app-config`), dans l'ordre du modèle, chacun suivi du nom de sa classe ; un chemin ne passe pas deux fois par la même référence.

#### Scenario: Données de l'annuaire
- **WHEN** une vue de l'annuaire montre sa configuration
- **THEN** le genre table propose `/annuaire/personnes (Personne)` seul, et le genre arbre `/ (Racine)` et `/annuaire (Annuaire)`

#### Scenario: Classe qui se contient
- **WHEN** la classe racine `Dossier` a une liste contenante `enfants` et une référence simple contenante `parent`, toutes deux de type `Dossier`
- **THEN** une table propose `/enfants` et `/parent/enfants`, et rien d'autre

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
Pour une table, un arbre ou un formulaire, la configuration SHALL proposer une sélection à part, puis un groupe par canal que d'autres vues utilisent, nommé par ces vues, puis chaque autre vue sans canal avec qui la partager. Une table des problèmes sans canal SHALL NOT être proposée, ni, pour un formulaire, un autre formulaire sans canal.

#### Scenario: Groupe de l'annuaire
- **WHEN** `personnes` montre sa configuration dans l'annuaire
- **THEN** la sélection propose `À part` et `Partagée avec arbre, proprietes`, qui est choisie

#### Scenario: Deux formulaires
- **WHEN** la fenêtre n'a que deux formulaires sans canal
- **THEN** la sélection de chacun ne propose que `À part`

### Requirement: Sélection choisie au départ
La sélection de la vue SHALL être choisie au départ. Des canaux qui ne sont ni un partage ni une absence (un sens unique, plusieurs canaux) SHALL être montrés par un choix `Réglage actuel`, qui les garde. Pour une vue vide, SHALL être choisi le premier groupe ou la première vue du split le plus proche qui en propose un, sinon à part.

#### Scenario: Sens unique gardé
- **WHEN** l'arbre de l'annuaire envoie sur `personne` sans le recevoir, qu'on change son identifiant et qu'on applique
- **THEN** sa sélection était sur `Réglage actuel`, et ses canaux n'ont pas changé

#### Scenario: Vue ajoutée à un groupe
- **WHEN** on ajoute une vue à droite de `proprietes` dans l'annuaire
- **THEN** la sélection choisie est `Partagée avec arbre, personnes, proprietes`

### Requirement: Canal d'une sélection partagée
La vue SHALL recevoir le canal du groupe choisi et, si c'est une table ou un arbre, y envoyer sa sélection ; une table des problèmes ne fait qu'envoyer. Avec une vue sans canal, un canal SHALL être déclaré, `selection`, avec un numéro si ce nom est pris, et les deux vues SHALL le partager de la même façon. À part, la vue n'a aucun canal, et un arbre perd son suivi de la sélection. Un canal que plus aucune vue n'utilise à cause de ce geste SHALL être retiré. Les autres canaux et vues MUST NOT changer.

#### Scenario: Canal créé
- **WHEN** la fenêtre a un arbre `arbre` et une vue vide, sans canal, et qu'on applique à celle-ci une table dont la sélection est partagée avec lui
- **THEN** la configuration déclare le canal `selection`, que l'arbre et la table envoient et reçoivent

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
Appliquer SHALL être grisé, avec sa raison, quand un réglage est refusé, que l'aperçu n'est pas à jour, qu'une boîte de l'une des deux fenêtres attend une réponse, ou qu'une saisie de la fenêtre principale n'est pas appliquée. Il SHALL être grisé sans raison quand rien ne change.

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
L'interface SHALL dessiner le bandeau et la configuration tels que les donne la présentation, dans la langue courante de la fenêtre principale, et émettre une intention par interaction. La configuration SHALL défiler quand la vue est trop petite. Le menu de la disposition SHALL s'ouvrir aussi par un clic droit sur le bandeau ou sur la configuration.

#### Scenario: Genre choisi
- **WHEN** dans un test sans écran, on clique sur le genre `Arbre`
- **THEN** l'interface émet la seule intention de choisir ce genre pour cette vue

#### Scenario: Configuration en anglais
- **WHEN** l'annuaire est en anglais, et que `personnes` montre sa configuration
- **THEN** ses genres sont `Table`, `Tree`, `Form` et `Empty`, et ses boutons `Apply`, `Cancel` et `Configure all…`
