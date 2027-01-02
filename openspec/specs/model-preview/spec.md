# model-preview Specification

## Purpose

Montrer dans l'application, en mode design, l'effet de chaque modification de ses modèles, sans redémarrage et sans perdre les données en cours d'édition, et garder le modèle et les données d'accord à l'enregistrement.

## Requirements

### Requirement: Aperçu reconstruit à chaque modification
En mode design, chaque modification des modèles ou de la configuration validée dans la fenêtre de design (Appliquer, création, suppression, rechargement) SHALL reconstruire l'application avec le modèle racine et ses imports tels qu'ils sont dans l'éditeur, et avec la configuration éditée (voir `configuration-preview`), enregistrés ou non. Une saisie non appliquée dans la fenêtre de design SHALL NOT la reconstruire.

#### Scenario: Attribut ajouté
- **WHEN** une application dont le formulaire de `Personne` est déduit du modèle est en mode design, et qu'un attribut `surnom` de type `String` est ajouté à `Personne` et appliqué
- **THEN** le formulaire d'une personne a un champ `surnom`, vide, et les autres valeurs sont inchangées

#### Scenario: Saisie non appliquée du modèle
- **WHEN** le nom d'une classe est tapé dans la fenêtre de design, sans Appliquer
- **THEN** l'application n'est pas reconstruite

#### Scenario: Données non enregistrées gardées
- **WHEN** dans une copie de l'annuaire en mode design, le prénom de `Dupont` devient `Anne` et est appliqué, puis qu'un attribut est ajouté à `Personne`
- **THEN** le prénom de `Dupont` est toujours `Anne`, et l'annuaire a toujours des modifications non enregistrées

#### Scenario: Ajout sans effet sur les données
- **WHEN** l'annuaire, sans modification, est en mode design, et qu'un attribut est ajouté à `Personne`
- **THEN** l'annuaire n'a pas de modification non enregistrée

### Requirement: Reconstruction retardée
Tant que la fenêtre principale a une copie de formulaire modifiée et non appliquée, une boîte ouverte ou une demande de fichier en attente, l'application SHALL NOT être reconstruite. Elle SHALL l'être dès que cette attente finit, une seule fois, avec le dernier état des modèles.

#### Scenario: Saisie en cours dans l'application
- **WHEN** le prénom de `Dupont` est modifié sans Appliquer dans la fenêtre principale, que deux attributs sont ajoutés à `Personne` dans la fenêtre de design, puis qu'on applique le prénom
- **THEN** la saisie n'est pas perdue, et l'application est alors reconstruite une fois, avec les deux attributs et le nouveau prénom

### Requirement: Aperçu figé sur le dernier état valide
Quand un modèle de la fenêtre de design a un problème de sévérité erreur, ou quand la configuration éditée empêcherait l'ouverture de l'application (voir `configuration-editor`), l'application SHALL garder son dernier état valide et rester utilisable. Elle SHALL être reconstruite dès que la cause disparaît. L'aperçu SHALL NOT modifier `app.json`. Un avertissement de la configuration, ou une référence non résolue qui n'empêche pas l'ouverture, SHALL NOT le figer. Les problèmes de la configuration SHALL NOT compter parmi les erreurs des modèles.

#### Scenario: Modèle en erreur puis corrigé
- **WHEN** un attribut est créé dans `Personne` et reste sans nom, puis reçoit un nom
- **THEN** l'aperçu est figé tant que l'attribut n'a pas de nom, puis reconstruit

#### Scenario: Nom cité par `app.json`
- **WHEN** dans l'annuaire en mode design, l'attribut `prenom` est supprimé en gardant les identifiants
- **THEN** la table de l'annuaire montre toujours les prénoms, et l'aperçu est figé

#### Scenario: Renommage défait
- **WHEN** l'attribut `prenom` est renommé `prenoms`, puis de nouveau `prenom`
- **THEN** l'aperçu n'est figé après aucun des deux renommages, et les prénoms sont inchangés

#### Scenario: Configuration éditée en erreur
- **WHEN** dans l'annuaire en mode design, un jeu de présentations sans nom est créé dans la configuration, puis qu'un attribut est ajouté à `Personne`, nommé et typé
- **THEN** l'aperçu est figé, modèle compris, et les deux modifications se voient quand le jeu a reçu un nom

#### Scenario: Libellé d'un élément supprimé
- **WHEN** l'attribut `notes`, retiré d'abord du formulaire de `Personne`, est supprimé en gardant les identifiants, ce qui laisse son libellé sans élément
- **THEN** l'aperçu n'est pas figé

### Requirement: Raisons de l'aperçu figé
Tant que l'aperçu est figé, la barre d'état des deux fenêtres SHALL montrer « Aperçu non à jour ». Choisir ce texte SHALL ouvrir, dans la même fenêtre, une boîte qui en donne les raisons dans la langue courante : le nombre d'erreurs des modèles, chaque erreur de la configuration, ou les sources à enregistrer d'abord (voir `configuration-preview`).

#### Scenario: Erreurs d'`app.json` montrées
- **WHEN** `prenom` est supprimé en gardant les identifiants dans l'annuaire en mode design, et que le texte « Aperçu non à jour » est choisi dans une des fenêtres
- **THEN** une boîte s'ouvre dans cette fenêtre, qui cite `prenom` et l'endroit d'`app.json` qui le nomme

### Requirement: Données converties par identité
La conversion des données SHALL faire correspondre les classes, attributs, références, énumérés et littéraux de l'ancien modèle et du nouveau par leur identité dans l'éditeur, puis, pour ceux qui restent, par leur nom : complet pour une classe ou un énuméré, parmi les propriétés de la classe correspondante, héritées comprises, pour un attribut ou une référence, parmi ceux de l'énuméré pour un littéral.

#### Scenario: Attribut renommé
- **WHEN** un attribut `surnom`, qu'`app.json` ne cite pas, a des valeurs, puis est renommé `pseudo`
- **THEN** l'aperçu montre ces valeurs dans `pseudo`

#### Scenario: Classe renommée
- **WHEN** une classe qu'`app.json` ne cite pas est renommée alors que le document en contient des objets
- **THEN** ces objets restent, de la classe renommée, avec leurs valeurs et leur contenu

#### Scenario: Attribut remonté dans une super-classe
- **WHEN** un attribut est supprimé d'une classe et recréé avec le même nom et le même type dans sa super-classe
- **THEN** ses valeurs sont dans l'aperçu

#### Scenario: Modèle rechargé
- **WHEN** un attribut qui a des valeurs est renommé sans enregistrer le modèle, puis que le modèle est rechargé dans la fenêtre de design
- **THEN** l'attribut a repris son nom, et ses valeurs sont inchangées

### Requirement: Valeurs d'un type changé
Quand le type d'un attribut change, une valeur SHALL être gardée si son texte, dans la forme des fichiers de données, se lit dans le nouveau type ; sinon, l'attribut SHALL être sans valeur dans l'aperçu, et la valeur compter parmi les absentes.

#### Scenario: Entier en texte
- **WHEN** un attribut de type `Int`, de valeur 2, passe à `String`
- **THEN** sa valeur est le texte `2`

#### Scenario: Texte en entier
- **WHEN** un attribut de type `String`, de valeurs `12` et `douze` pour deux objets, passe à `Int`
- **THEN** la première valeur est l'entier 12, la seconde est absente, et une valeur absente est comptée

#### Scenario: Littéral supprimé
- **WHEN** un littéral, valeur d'un objet, est supprimé de son énuméré
- **THEN** l'attribut de cet objet est sans valeur, et une valeur absente est comptée

### Requirement: Objets et liens convertis
La conversion SHALL garder l'ordre des objets et les liens des références non contenantes, résolus ou non. Un objet dont la classe a disparu ou est devenue abstraite, ou que sa référence n'accepte plus (type, contenance, nombre), SHALL être absent de l'aperçu avec son contenu ; un lien dont la cible est absente ou refusée SHALL l'être aussi. Objets et liens absents SHALL être comptés.

#### Scenario: Liste devenue simple
- **WHEN** une référence de contenance multiple, de trois objets sans valeur ni contenu, devient simple
- **THEN** l'aperçu garde le premier objet, et deux valeurs absentes sont comptées

#### Scenario: Identifiant d'une cible renommé
- **WHEN** un objet en désigne un autre, et que l'attribut identifiant de la classe cible est renommé
- **THEN** la référence désigne toujours le même objet

### Requirement: Conversion depuis l'état de référence
Chaque conversion SHALL partir de l'état de référence : les données à l'entrée en mode design, puis, après chaque modification ou enregistrement des données, les données de l'application à ce moment. Une valeur absente de l'aperçu SHALL donc réapparaître quand le modèle l'accepte de nouveau, tant que les données n'ont été ni modifiées ni enregistrées.

#### Scenario: Type changé puis remis
- **WHEN** un attribut de type `Float` qui a des valeurs passe à `Boolean`, puis revient à `Float`
- **THEN** ses valeurs sont celles d'avant

#### Scenario: Données modifiées entre les deux
- **WHEN** le même attribut passe à `Boolean`, qu'une autre valeur est modifiée et appliquée, puis qu'il revient à `Float`
- **THEN** ses valeurs sont absentes, et l'autre valeur est la nouvelle

### Requirement: Nombre de valeurs absentes
Tant que des valeurs, des objets ou des liens de l'état de référence sont absents de l'aperçu, la barre d'état de la fenêtre principale SHALL en montrer le nombre. Ni l'écran ni le journal SHALL NOT citer ces valeurs.

#### Scenario: Valeurs absentes comptées
- **WHEN** un attribut qui a une valeur dans trois objets passe de `Float` à `Boolean`
- **THEN** la barre d'état montre `3 valeurs absentes de l'aperçu`, et plus rien une fois le type remis

### Requirement: État des vues gardé
Une reconstruction par un changement de modèle SHALL garder la langue, la taille de la fenêtre, l'ordre et la largeur des colonnes, le tri, le filtre, les parts des splits, le suivi de la sélection, la sélection et les nœuds dépliés. Un objet absent de l'aperçu SHALL sortir de la sélection. Quand la configuration change aussi, `configuration-preview` dit ce qui est gardé.

#### Scenario: Sélection et tri gardés
- **WHEN** la table de l'annuaire est triée par date de naissance décroissante, que `Dupont` est sélectionné et l'annuaire déplié dans l'arbre, puis qu'un attribut est ajouté à `Personne`
- **THEN** le tri, la sélection, le formulaire de `Dupont` et l'arbre déplié sont inchangés

#### Scenario: Objet sélectionné absent
- **WHEN** un objet est sélectionné, puis que sa classe, qu'`app.json` ne cite pas, est supprimée
- **THEN** la sélection ne contient plus cet objet, et le formulaire qui le montrait est vide

### Requirement: Source modifiée par la conversion
Une source dont la conversion change ce qui serait écrit (élément renommé qui porte des données, valeur convertie ou absente) SHALL être modifiée, comme par une modification des données. Une source en lecture seule SHALL NOT l'être. Revenir au modèle du fichier sans avoir modifié les données SHALL la rendre non modifiée.

#### Scenario: Renommage puis retour
- **WHEN** un attribut qui a des valeurs, qu'`app.json` ne cite pas, est renommé, puis reprend son nom
- **THEN** sa source est modifiée après le premier renommage, et ne l'est plus après le second

### Requirement: Enregistrer le modèle avec les données
Quand Enregistrer, dans la fenêtre de design, écrirait un modèle auquel les fichiers de données ne correspondraient plus (source modifiée par la conversion), une boîte SHALL proposer **Enregistrer le modèle et les données**, **Le modèle seul** et **Annuler**. Sinon, le modèle SHALL être écrit sans question. Après « Le modèle seul », la source SHALL rester modifiée.

#### Scenario: Modèle et données écrits
- **WHEN** dans une copie, un attribut qui a des valeurs est renommé, puis qu'on enregistre le modèle et répond « Enregistrer le modèle et les données »
- **THEN** le fichier de modèle et le fichier de données portent le nouveau nom, et l'application rouverte montre les valeurs

#### Scenario: Modèle seul
- **WHEN** la même modification est faite, et qu'on répond « Le modèle seul »
- **THEN** seul le fichier de modèle est écrit, et l'application a des modifications non enregistrées

#### Scenario: Attribut ajouté puis enregistré
- **WHEN** un attribut sans valeur est ajouté, puis le modèle enregistré
- **THEN** le modèle est écrit sans question, et le fichier de données n'est pas écrit

### Requirement: Enregistrer les données avec le modèle
Quand Enregistrer, dans la fenêtre principale, écrirait des données qui suivent un modèle non enregistré, une boîte SHALL proposer **Enregistrer le modèle et les données** et **Annuler**. Si l'aperçu est figé de plus, elle SHALL demander de corriger d'abord le modèle et n'offrir que **Fermer**. Si une saisie non appliquée retarde la reconstruction, elle SHALL demander de l'appliquer ou de l'annuler d'abord, et n'offrir que **Fermer**. Le modèle SHALL être écrit avant les données ; s'il ne peut pas l'être, les données SHALL NOT être écrites.

#### Scenario: Donnée d'un nouvel attribut
- **WHEN** un attribut est ajouté sans enregistrer le modèle, une de ses valeurs saisie et appliquée, puis qu'on enregistre dans la fenêtre principale
- **THEN** la boîte s'ouvre, et rien n'est écrit avant la réponse

#### Scenario: Aperçu figé à l'enregistrement
- **WHEN** l'aperçu suit un modèle non enregistré, que le modèle reçoit ensuite une erreur, et qu'on enregistre les données modifiées
- **THEN** la boîte demande de corriger le modèle, et rien n'est écrit

#### Scenario: Saisie en cours à l'enregistrement
- **WHEN** un attribut qui a des valeurs est renommé, qu'un prénom est tapé sans Appliquer dans la fenêtre principale, qu'un attribut est ajouté dans la fenêtre de design, et qu'on enregistre dans la fenêtre principale
- **THEN** la boîte demande d'appliquer ou d'annuler la saisie, rien n'est écrit, et la saisie est gardée

#### Scenario: Modèle non modifié
- **WHEN** les modèles n'ont pas été modifiés, et qu'on enregistre les données en mode design
- **THEN** les données sont écrites sans question

### Requirement: Lecture d'une source pendant l'aperçu
Tant que l'aperçu suit un modèle non enregistré, les actions de source de l'application qui lisent un fichier (Ouvrir, Recharger) SHALL être grisées : le fichier suit le modèle enregistré, non celui de l'aperçu.

#### Scenario: Recharger grisé
- **WHEN** une application qui a une action Recharger est en mode design, et qu'un attribut est ajouté sans enregistrer le modèle
- **THEN** l'action est grisée, puis possible une fois le modèle enregistré

### Requirement: Durée de la reconstruction
Pour un annuaire généré de 100 000 personnes, la reconstruction de l'aperçu, conversion, validation et préparation des vues comprises, SHALL durer moins de 500 ms en compilation release. L'application d'un changement de la seule configuration SHALL durer moins de 200 ms. `table-bench` SHALL mesurer les deux, sans écrire dans les fichiers de l'application.

#### Scenario: Mesure
- **WHEN** `table-bench` est lancé sur `test-data/annuaire`
- **THEN** son tableau a une ligne pour la reconstruction de l'aperçu et une pour un changement de la configuration, et les fichiers de l'application sont inchangés

### Requirement: Nombre de valeurs d'un attribut changé
Quand un attribut à une valeur en prend plusieurs, sa valeur SHALL devenir la seule de la liste. Quand un attribut à plusieurs valeurs n'en a plus qu'une, la première SHALL être gardée, et les autres compter parmi les absentes. Une liste plus longue qu'une nouvelle borne supérieure d'au moins 2 SHALL être gardée entière (voir `validation`). Un type changé SHALL s'appliquer à chaque valeur d'une liste : celles qui ne se lisent pas dans le nouveau type en sont ôtées, et comptent parmi les absentes.

#### Scenario: Attribut devenu une liste
- **WHEN** dans l'annuaire en mode design, l'attribut `prenom` reçoit la borne supérieure `*` et est appliqué
- **THEN** la table montre les mêmes prénoms, et aucune valeur absente n'est comptée

#### Scenario: Liste devenue une valeur
- **WHEN** un attribut `tags` de valeurs `cote`, `vent`, `port` reçoit la borne supérieure 1
- **THEN** il a la valeur `cote`, et deux valeurs absentes sont comptées ; la borne `*` rendue, il a de nouveau ses trois valeurs

#### Scenario: Type d'une liste changé
- **WHEN** un attribut `codes`, liste de `String` de valeurs `12`, `douze`, `14`, passe à `Int`
- **THEN** il a les valeurs 12 et 14, et une valeur absente est comptée
