# Spec Delta

## ADDED Requirements

### Requirement: Fenêtres secondaires déclarées
`windows` SHALL être une liste facultative de fenêtres, chacune avec un identifiant (`id`) et, en option, un titre (`title`), une largeur et une hauteur (`width`, `height`), un contenu (`content`) et `openAtStart`, faux par défaut. Titre, taille et contenu SHALL suivre les règles de ceux de `window`. Deux fenêtres MUST NOT avoir le même identifiant. Une autre clé, dont `menu`, MUST être refusée, avec une erreur qui la cite.

#### Scenario: Fenêtre déclarée
- **WHEN** `windows` vaut `[{ "id": "fiches", "title": "fiches-titre", "width": 600, "height": 500, "openAtStart": true, "content": { "_type_": "View", "id": "proprietes", "widget": { "_type_": "Form" } } }]`
- **THEN** la vérification réussit, et l'application a une fenêtre secondaire `fiches`, ouverte au démarrage

#### Scenario: Sans fenêtre secondaire
- **WHEN** `app.json` ne déclare pas `windows`
- **THEN** la vérification réussit, et l'application n'a que sa fenêtre principale

#### Scenario: Identifiant en double
- **WHEN** deux fenêtres de `windows` ont l'identifiant `fiches`
- **THEN** la vérification échoue avec une erreur qui cite `fiches`

#### Scenario: Taille hors limites
- **WHEN** la fenêtre `fiches` déclare la largeur 50
- **THEN** la vérification échoue avec une erreur située dans `windows[0]`, qui cite `width` et 50

#### Scenario: Barre de menus
- **WHEN** la fenêtre `fiches` déclare `menu`
- **THEN** la lecture échoue avec une erreur qui cite `menu`

#### Scenario: Erreur dans une vue
- **WHEN** une table de la fenêtre `fiches` a pour données un chemin que le modèle n'a pas
- **THEN** la vérification échoue avec la même erreur que dans la fenêtre principale, située dans `windows[0].content`

### Requirement: Action d'ouverture d'une fenêtre
Une action `OpenWindow` SHALL avoir une clé obligatoire `window`, l'identifiant d'une fenêtre de `windows`, et les clés facultatives `label` et `shortcut`. Une fenêtre inconnue MUST faire échouer la vérification, avec une erreur qui cite l'action et la fenêtre. Toute entrée de menu, de bandeau ou de menu contextuel peut citer cette action.

#### Scenario: Action dans la barre de menus
- **WHEN** un menu de `window.menu` cite l'action `{ "_type_": "OpenWindow", "id": "ouvrir-fiches", "window": "fiches" }`
- **THEN** la vérification réussit

#### Scenario: Fenêtre inconnue
- **WHEN** cette action déclare `"window": "fiche"`, que `windows` n'a pas
- **THEN** la vérification échoue avec une erreur qui cite `ouvrir-fiches` et `fiche`

#### Scenario: Fenêtre absente
- **WHEN** cette action ne déclare pas `window`
- **THEN** la lecture échoue avec une erreur qui cite `window`

### Requirement: Fenêtre que rien n'ouvre signalée
Une fenêtre secondaire qu'aucune entrée située hors d'elle n'ouvre SHALL produire un avertissement qui la cite, même si elle est ouverte au démarrage : une fois fermée, elle ne pourrait plus être rouverte. Cet avertissement MUST NOT empêcher l'ouverture de l'application.

#### Scenario: Action absente
- **WHEN** `windows` a la fenêtre `fiches`, ouverte au démarrage, et qu'aucune action ne la nomme
- **THEN** l'application s'ouvre, avec un avertissement qui cite `fiches`

#### Scenario: Action citée nulle part
- **WHEN** une action `OpenWindow` nomme `fiches`, et qu'aucune entrée ne cite cette action
- **THEN** l'application s'ouvre, avec le même avertissement

#### Scenario: Action citée par la fenêtre elle-même
- **WHEN** la seule entrée qui cite cette action est dans le bandeau d'une table de `fiches`
- **THEN** l'application s'ouvre, avec le même avertissement

#### Scenario: Action citée par un menu
- **WHEN** un menu de la fenêtre principale cite cette action
- **THEN** l'application s'ouvre sans cet avertissement

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `styles` (les styles, voir `styles`), `units` (optionnel : les unités, voir « Unités déclarées »), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (les actions, une liste facultative `items`), `presentations` (les présentations, une liste facultative `items`), `window` (la fenêtre principale), `windows` (optionnel : les fenêtres secondaires, voir « Fenêtres secondaires déclarées »). Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne`, et aucun style ;
  - le fichier du modèle racine `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` de genre `File`, au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action-ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action-supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire-titre`, dont le contenu est le split horizontal `general`, qui contient :
    - la vue `arbre`, de poids 20, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids 80, qui contient la vue `personnes`, de poids 65, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, de poids 35, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** dans une copie de `test-data`, le système lit le `app.json` d'un dossier voisin de `annuaire`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `annuaire/annuaire.model.json` de la copie

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

#### Scenario: Liste de fichiers de modèle refusée
- **WHEN** `app.json` déclare `"model": { "files": ["annuaire.model.json"], "root": "Racine" }`
- **THEN** la lecture échoue avec une erreur qui cite la clé `files`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.73`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.72"`
- **THEN** la lecture échoue avec une erreur qui cite `0.72` et `0.73`

### Requirement: Identifiants uniques dans la fenêtre
Les identifiants des vues, des splits et des piles d'onglets, à toute profondeur, SHALL former un seul espace de noms pour toutes les fenêtres de l'application : deux d'entre eux MUST NOT être égaux, même s'ils sont de genres différents. Sinon, la lecture échoue avec une erreur qui cite l'identifiant.

#### Scenario: Deux vues de même identifiant
- **WHEN** deux vues de la fenêtre ont l'identifiant `personnes`
- **THEN** la lecture échoue avec une erreur qui cite `personnes`

#### Scenario: Une vue et un split de même identifiant
- **WHEN** le split de la fenêtre et l'une de ses vues ont l'identifiant `principal`
- **THEN** la lecture échoue avec une erreur qui cite `principal`

#### Scenario: Deux fenêtres
- **WHEN** la fenêtre principale a une vue `personnes`, et une fenêtre secondaire une vue de même identifiant
- **THEN** la vérification échoue avec une erreur qui cite `personnes`

### Requirement: Actions déclarées
`app.json` SHALL avoir une clé obligatoire `actions`, un objet dont la liste facultative `items` déclare les actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit`, `ToggleDesign`, `SyncLabels`, `SyncPresentations`, `ImportModel`, `ExportCsv`, `ExportJson`, `ExportXml` ou `OpenWindow`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
- **THEN** il obtient deux actions, `ajouter-personne` puis `supprimer-personne`

#### Scenario: Identifiant en double
- **WHEN** `actions.items` contient deux actions d'identifiant `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne`

#### Scenario: Application sans action
- **WHEN** `app.json` déclare `"actions": {}`
- **THEN** la vérification réussit, et l'application n'a pas d'action

#### Scenario: Clé absente ou liste
- **WHEN** `app.json` n'a pas de clé `actions`, ou lui donne une liste d'actions
- **THEN** la lecture échoue avec une erreur qui cite `actions`, ou qui dit qu'un objet est attendu

#### Scenario: Genre inconnu
- **WHEN** une action déclare `"_type_": "Move"`
- **THEN** la lecture échoue avec une erreur qui cite `Move`

#### Scenario: Actions de la fenêtre de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `recharger-modele` de genre `ReloadSource`, de source `modele`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `quitter` de genre `Quit`, puis l'action `mode-design` de genre `ToggleDesign`, de raccourci `Ctrl+Shift+D`

#### Scenario: Actions de la fenêtre de l'éditeur d'essai
- **WHEN** le système lit le `app.json` de l'éditeur d'essai
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `nouveau-modele` de genre `NewSource`, de source `modele`, de raccourci `Ctrl+N`, l'action `ouvrir-modele` de genre `OpenSource`, de raccourci `Ctrl+O`, l'action `recharger-modele` de genre `ReloadSource`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `enregistrer-sous` de genre `SaveSourceAs`, de raccourci `Ctrl+Shift+S`, ces trois-là de source `modele`, l'action `quitter` de genre `Quit`, puis l'action `mode-design` de genre `ToggleDesign`

### Requirement: Raccourci d'une action de la fenêtre unique
Le raccourci d'une action de la fenêtre (`SaveAll`, `Quit`, `ToggleDesign`, `OpenWindow`, ou une action de source qui nomme sa source) MUST NOT être aussi celui d'une autre action, quelle qu'elle soit. Sans `window.menu`, la barre par défaut compte comme une action `SaveAll` de raccourci `Ctrl+S` et une action `ToggleDesign` de raccourci `Ctrl+Shift+D`. Sinon, la vérification échoue avec une erreur qui cite le raccourci et les actions qui le partagent.

#### Scenario: Ctrl+S pris deux fois
- **WHEN** l'action `enregistrer`, de genre `SaveAll`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+S"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S`, `enregistrer` et `ajouter-personne`

#### Scenario: Ctrl+S avec la barre par défaut
- **WHEN** l'annuaire, sans `window.menu`, déclare `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S` et `ajouter-personne`

#### Scenario: Ctrl+N de Nouveau modèle
- **WHEN** l'éditeur d'essai déclare aussi `"shortcut": "Ctrl+N"` pour l'action `nouvelle-classe`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+N`, `nouveau-modele` et `nouvelle-classe`

#### Scenario: Raccourci d'une ouverture
- **WHEN** l'action `ouvrir-fiches`, de genre `OpenWindow`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+N"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+N`, `ouvrir-fiches` et `ajouter-personne`
