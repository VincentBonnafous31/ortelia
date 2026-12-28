# data-sources Specification

## Purpose

Donner à chaque source d'une application un état d'exécution (emplacement, chargée ou en échec, modifiée) et des opérations déclarées comme des actions : créer, ouvrir, recharger, enregistrer et enregistrer sous, sur la source nommée ou déduite de la sélection.

## Requirements

### Requirement: État d'une source
Chaque source SHALL avoir un emplacement courant, absent ou un fichier, et être chargée ou en échec. À l'ouverture, l'emplacement est le fichier `file` de la source (ou celui retenu par l'état de session, voir `session-state`), résolu depuis le dossier de `app.json`. Une source sans `file` SHALL n'avoir aucun emplacement et démarrer vide, chargée et non modifiée.

#### Scenario: Source de l'annuaire
- **WHEN** l'annuaire est ouvert
- **THEN** la source `personnes` est chargée, d'emplacement `test-data/annuaire/personnes.json`, et non modifiée

#### Scenario: Source sans fichier
- **WHEN** une copie de l'annuaire dont la source `personnes` n'a pas de `file` est ouverte
- **THEN** la source `personnes` est chargée, sans emplacement, la table est vide et l'annuaire n'a pas de modification non enregistrée

### Requirement: Branche vide d'une source
Une branche vidée (source sans `file`, ou Nouveau) SHALL ne contenir aucun objet si sa cible est une liste. Si sa cible est la racine ou une référence simple, elle SHALL contenir un objet de tête neuf, de la classe de la cible, qui reçoit les valeurs par défaut de ses attributs (voir `default-values`).

#### Scenario: Modèle vide de l'éditeur
- **WHEN** une copie de l'éditeur de modèles dont la source `modele` n'a pas de `file` est ouverte
- **THEN** la branche `/model` contient un objet `Model` de `formatVersion` `0.7`, sans package

### Requirement: Source modifiée
Une source chargée SHALL être modifiée dès qu'une transaction touche sa branche après sa lecture, son dernier enregistrement ou sa dernière remise à vide, et jusqu'à son prochain enregistrement, sa relecture ou sa remise à vide. Une source en échec ou en lecture seule SHALL NOT être modifiée.

#### Scenario: Une source modifiée sur deux
- **WHEN** une application a deux sources chargées, et qu'un objet de la branche de la première est modifié
- **THEN** la première source est modifiée, et la seconde ne l'est pas

### Requirement: Actions de source
Une action `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource` ou `SaveSourceAs` SHALL agir sur une seule source : celle que nomme sa clé `source`, ou, sans cette clé, celle déduite de la sélection du widget qui la cite.

#### Scenario: Source nommée
- **WHEN** l'action `ouvrir-modele`, de genre `OpenSource` et de source `modele`, est choisie dans la barre de menus de l'éditeur d'essai
- **THEN** elle agit sur la source `modele`, sans tenir compte d'aucune sélection

### Requirement: Source déduite de la sélection
Sans clé `source`, la source d'une action SHALL être celle dont la branche contient chacun des objets sélectionnés ; sinon, pour un seul objet sélectionné, la source dont il porte la référence cible. Si aucune source, ou plusieurs, ne conviennent, l'action SHALL NOT s'appliquer.

#### Scenario: Personne sélectionnée
- **WHEN** l'annuaire cite dans le menu contextuel de sa table une action `ReloadSource` sans `source`, et que `Dupont` est sélectionné
- **THEN** l'action s'applique à la source `personnes`

#### Scenario: Objet qui tient la liste
- **WHEN** la même action est citée dans le menu contextuel de l'arbre, et que l'objet `Annuaire` est sélectionné
- **THEN** l'action s'applique à la source `personnes`

#### Scenario: Objet hors de toute source
- **WHEN** la même action est citée dans le menu contextuel de l'arbre, et que la racine est sélectionnée
- **THEN** l'action ne s'applique pas, et le menu contextuel ne la montre pas

### Requirement: Applicabilité des actions de source
`NewSource` et `SaveSourceAs` SHALL NOT s'appliquer à une source en lecture seule. `SaveSourceAs` SHALL NOT non plus s'appliquer à une source en échec. `ReloadSource` SHALL NOT s'appliquer à une source sans emplacement. `SaveSource` SHALL NOT s'appliquer à une source non modifiée. `OpenSource` SHALL toujours s'appliquer. Une action qui ne s'applique pas est grisée dans la barre de menus et le bandeau, et élaguée d'un menu contextuel (voir `menus`).

#### Scenario: Types de base en lecture seule
- **WHEN** l'éditeur d'essai cite pour la source `types-de-base` des actions `NewSource`, `SaveSourceAs`, `ReloadSource` et `OpenSource` dans un menu de sa barre
- **THEN** `NewSource` et `SaveSourceAs` sont grisées, `ReloadSource` et `OpenSource` sont actives

#### Scenario: Enregistrer sans modification
- **WHEN** l'éditeur d'essai est ouvert sans modification, avec une action `SaveSource` de la source `modele`
- **THEN** cette action est grisée, et devient active quand le nom d'une classe est modifié et appliqué

#### Scenario: Recharger sans emplacement
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle
- **THEN** l'action `recharger-modele` est grisée

### Requirement: Nouvelle source
`NewSource` SHALL remplacer, en une transaction, le contenu de la branche de la source par une branche vide (voir « Branche vide d'une source »). La source SHALL ensuite n'avoir aucun emplacement, être chargée, et ne pas être modifiée.

#### Scenario: Nouveau modèle
- **WHEN** dans l'éditeur d'essai, on choisit Nouveau modèle
- **THEN** l'arbre montre sous l'espace de travail un modèle vide, de `formatVersion` `0.7`, la source `modele` n'a pas d'emplacement, et l'éditeur d'essai n'a pas de modification non enregistrée

### Requirement: Ouvrir une source
`OpenSource` SHALL demander un fichier à ouvrir (voir `file-chooser`), filtré par l'extension du format de la source, en partant du dossier de son emplacement. Le fichier choisi SHALL être lu à part. Si la lecture réussit, il SHALL remplacer le contenu de la branche en une transaction, devenir l'emplacement de la source, qui est chargée et non modifiée. L'annulation de la boîte ne change rien.

#### Scenario: Modèle ouvert
- **WHEN** dans l'éditeur d'essai, on choisit Ouvrir un modèle…, et que la boîte rend le fichier `crates/ortelia-model/builtin/metamodel.model.json`
- **THEN** l'arbre montre le métamodèle, la source `modele` a ce fichier pour emplacement, et l'éditeur d'essai n'a pas de modification non enregistrée

#### Scenario: Boîte annulée
- **WHEN** dans l'éditeur d'essai, on choisit Ouvrir un modèle…, et que la boîte est annulée
- **THEN** le modèle de l'annuaire est toujours montré, et la source garde son emplacement

### Requirement: Échec de l'ouverture d'une source
Si le fichier choisi par Ouvrir, ou relu par Recharger, ne peut pas être lu, la branche, l'emplacement et l'état de la source SHALL rester inchangés, et la boîte « Ouverture du fichier impossible » SHALL montrer les erreurs, comme celles d'une source en échec à l'ouverture.

#### Scenario: Fichier invalide
- **WHEN** dans l'éditeur d'essai, on choisit Ouvrir un modèle…, et que la boîte rend un fichier JSON mal formé
- **THEN** la boîte « Ouverture du fichier impossible » montre l'erreur, et le modèle de l'annuaire est toujours montré, avec son emplacement

### Requirement: Recharger une source
`ReloadSource` SHALL relire l'emplacement courant de la source, comme Ouvrir le fait du fichier choisi, sans boîte de choix. Une source en échec qui a un emplacement SHALL pouvoir être rechargée : si la lecture réussit, elle devient chargée.

#### Scenario: Modifications abandonnées
- **WHEN** dans l'éditeur d'essai, le nom d'une classe est modifié et appliqué, puis qu'on choisit Recharger le modèle et répond Ne pas enregistrer
- **THEN** la classe a de nouveau son nom du fichier, et l'éditeur d'essai n'a pas de modification non enregistrée

### Requirement: Enregistrer une source
`SaveSource` SHALL écrire la branche de la source à son emplacement, comme Enregistrer (voir `data-saving`), et seulement cette source. Sans emplacement, elle SHALL faire comme `SaveSourceAs`.

#### Scenario: Une source écrite
- **WHEN** une copie d'une application à deux sources modifiées reçoit `SaveSource` pour la première
- **THEN** seul le fichier de la première est écrit ; la seconde reste modifiée

### Requirement: Enregistrer une source sous un autre nom
`SaveSourceAs` SHALL demander un fichier où enregistrer (voir `file-chooser`), en partant du dossier et du nom de l'emplacement courant, sinon de ceux du `file` de la source, sinon du dossier de `app.json` et de l'identifiant de la source suivi de l'extension du format. Le fichier choisi SHALL être écrit, puis devenir l'emplacement de la source, non modifiée. L'annulation ne change rien.

#### Scenario: Enregistrer sous
- **WHEN** dans l'éditeur d'essai, on choisit Enregistrer sous…, et que la boîte rend `nouveau.model.json` dans un dossier temporaire
- **THEN** ce fichier contient le modèle, le fichier d'origine est inchangé, et la source `modele` a pour emplacement `nouveau.model.json`

#### Scenario: Échec de l'écriture
- **WHEN** la boîte rend un fichier d'un dossier où l'on ne peut pas écrire
- **THEN** la boîte « Enregistrement impossible » montre l'erreur, et la source garde son emplacement et reste dans son état

### Requirement: Demande d'enregistrement d'une source
Nouveau, Ouvrir et Recharger sur une source modifiée SHALL d'abord ouvrir la boîte « Enregistrer les modifications ? », qui nomme la source par son libellé (`label`), sinon par son identifiant. Enregistrer SHALL enregistrer la source comme `SaveSource`, puis faire l'opération si l'écriture a réussi ; Ne pas enregistrer SHALL faire l'opération sans écrire ; Annuler, Échap ou un clic hors de la boîte SHALL ne rien faire.

#### Scenario: Ne pas enregistrer
- **WHEN** dans l'éditeur d'essai, le nom d'une classe est modifié et appliqué, qu'on choisit Nouveau modèle puis Ne pas enregistrer
- **THEN** le modèle est vide, et le fichier du modèle est inchangé

#### Scenario: Annuler
- **WHEN** même situation, et qu'on choisit Annuler
- **THEN** le modèle modifié est toujours montré, et l'éditeur d'essai a toujours des modifications non enregistrées

#### Scenario: Enregistrer d'abord
- **WHEN** dans l'éditeur d'essai, même situation, et qu'on choisit Enregistrer
- **THEN** le fichier du modèle contient le nouveau nom, puis le modèle est vide

#### Scenario: Source non modifiée
- **WHEN** dans l'éditeur d'essai sans modification, on choisit Nouveau modèle
- **THEN** aucune boîte ne s'ouvre, et le modèle est vide

### Requirement: Branche remplacée
Quand Nouveau, Ouvrir ou Recharger remplace une branche, les références non contenantes des autres branches vers ses anciens objets SHALL devenir non résolues, puis être résolues de nouveau à la fin de la transaction vers les nouveaux objets de même identifiant. Elles ne rendent pas modifiées les sources qui les portent. Les anciens objets SHALL quitter la sélection des widgets, et la copie de travail d'un formulaire qui montrait l'un d'eux SHALL être abandonnée.

#### Scenario: Types de base relus
- **WHEN** dans l'éditeur d'essai, une action `ReloadSource` de la source `types-de-base` est choisie
- **THEN** les attributs du modèle désignent de nouveau les types de base relus, sans problème de validation, et la source `modele` n'est pas modifiée

#### Scenario: Sélection abandonnée
- **WHEN** dans l'éditeur d'essai, une classe est sélectionnée, puis on choisit Nouveau modèle
- **THEN** l'arbre n'a plus de sélection, et le formulaire ne montre aucun objet

### Requirement: Journal des opérations sur une source
Nouveau, Ouvrir, Recharger et Enregistrer sous SHALL écrire dans le journal l'identifiant de la source, l'opération, l'emplacement et le nombre d'objets lus ou écrits, ou l'erreur, sans jamais une valeur des données.

#### Scenario: Ouverture journalisée
- **WHEN** dans l'éditeur d'essai, un fichier de modèle est ouvert par Ouvrir un modèle…
- **THEN** le journal a une ligne qui cite `modele`, le fichier et le nombre d'objets
