## ADDED Requirements

### Requirement: Action de bascule du mode design
Une action `ToggleDesign` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `SaveAll` et `Quit` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle est une action de la fenêtre : elle ne dépend d'aucune sélection, et la barre de menus déclarée peut la citer (voir `design-mode`).

#### Scenario: Bascule déclarée
- **WHEN** `app.json` déclare `{ "_type_": "ToggleDesign", "id": "design", "shortcut": "Ctrl+Shift+D" }` et la cite dans `window.menu`
- **THEN** la vérification réussit, et l'action `design` est de genre `ToggleDesign`

#### Scenario: Clé en trop
- **WHEN** l'action `design` déclare `"source": "modele"`
- **THEN** la lecture échoue avec une erreur qui cite `source`

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.24, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `icons` (optionnel, voir `icons`), `model` (fichier du modèle racine, `file`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier du modèle racine `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` de genre `File`, au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action.ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action.supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `general`, de poids `[20, 80]`, qui contient :
    - la vue `arbre`, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids `[65, 35]`, qui contient la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** dans une copie de `examples`, le système lit le `app.json` d'un dossier voisin de `annuaire`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `annuaire/annuaire.model.json` de la copie

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

#### Scenario: Liste de fichiers de modèle refusée
- **WHEN** `app.json` déclare `"model": { "files": ["annuaire.model.json"], "root": "Racine" }`
- **THEN** la lecture échoue avec une erreur qui cite la clé `files`

### Requirement: Actions déclarées
`app.json` SHALL pouvoir déclarer dans `actions` une liste d'actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit` ou `ToggleDesign`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient deux actions, `ajouter-personne` puis `supprimer-personne`

#### Scenario: Identifiant en double
- **WHEN** `actions` contient deux actions d'identifiant `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne`

#### Scenario: Genre inconnu
- **WHEN** une action déclare `"_type_": "Move"`
- **THEN** la lecture échoue avec une erreur qui cite `Move`

#### Scenario: Actions de la fenêtre de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `recharger-modele` de genre `ReloadSource`, de source `modele`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `quitter` de genre `Quit`, puis l'action `mode-design` de genre `ToggleDesign`, de raccourci `Ctrl+Shift+D`

#### Scenario: Actions de la fenêtre de l'éditeur d'essai
- **WHEN** le système lit le `app.json` de l'éditeur d'essai
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `nouveau-modele` de genre `NewSource`, de source `modele`, de raccourci `Ctrl+N`, l'action `ouvrir-modele` de genre `OpenSource`, de raccourci `Ctrl+O`, l'action `recharger-modele` de genre `ReloadSource`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `enregistrer-sous` de genre `SaveSourceAs`, de raccourci `Ctrl+Shift+S`, ces trois-là de source `modele`, l'action `quitter` de genre `Quit`, puis l'action `mode-design` de genre `ToggleDesign`

### Requirement: Source en lecture seule déclarée
Le système SHALL accepter dans une source la clé facultative `readOnly`, un booléen, `false` par défaut (voir `read-only-sources`).

#### Scenario: Sources de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la source `modele` n'est pas en lecture seule, et la source `types-de-base` l'est

#### Scenario: Valeur qui n'est pas un booléen
- **WHEN** une source déclare `"readOnly": "oui"`
- **THEN** la lecture de `app.json` échoue avec une erreur qui indique qu'un booléen était attendu, avec la ligne et la colonne

### Requirement: Référence non contenante montrée par une présentation
Là où la configuration désigne un attribut à montrer, elle SHALL accepter aussi une référence non contenante de la classe, héritée comprise, simple ou multiple : le `path` d'un libellé, un attribut cité par un gabarit de libellé, le `path` d'une colonne et celui d'un champ, et le `path` d'une condition `IsSet`. Le champ d'une référence non contenante simple MUST avoir le widget `ComboBox` (une liste des cibles, par défaut) ou `TextField` (un texte non modifiable) ; celui d'une référence multiple MUST avoir le widget `TextField`, déclaré ou par défaut. Un autre widget fait échouer la vérification, avec une erreur qui cite le chemin et le widget. Un descripteur de propriété (`features`) MUST NOT désigner une référence.

#### Scenario: Gabarit de l'éditeur
- **WHEN** `ortelia:design/app.json` est vérifié, dont le gabarit `libelle.attribut` cite `{type}`, une référence non contenante de `Attribute`
- **THEN** la vérification réussit

#### Scenario: Case pour une référence
- **WHEN** un champ du formulaire de `Class` a pour chemin `superClass` et pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et `CheckBox`

#### Scenario: Liste ou texte pour une référence simple
- **WHEN** un formulaire de `Class` a un champ de chemin `superClass` de widget `ComboBox`, et un autre de même chemin de widget `TextField`
- **THEN** la vérification réussit

#### Scenario: Liste pour une référence multiple
- **WHEN** dans une application d'essai, un champ du formulaire d'un article a pour chemin la référence multiple `uses` et pour widget `ComboBox`
- **THEN** la vérification échoue avec une erreur qui cite `uses` et `ComboBox`

#### Scenario: Descripteur d'une référence
- **WHEN** la présentation de `Class` décrit la propriété `superClass` avec `editable: false`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu`. Elle MUST NOT citer, à aucun niveau, une action qui demande la sélection d'un widget : `Create`, `Delete`, ou une action de source sans clé `source`. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la vérification réussit, avec les menus `menu.fichier` puis `menu.affichage`

#### Scenario: Entrée hors d'un menu
- **WHEN** `window.menu` contient directement une entrée `Item` de l'action `quitter`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus

#### Scenario: Suppression dans la barre
- **WHEN** un menu de `window.menu` cite l'action `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `supprimer-personne`

#### Scenario: Action de source sans source dans la barre
- **WHEN** un menu de `window.menu` cite l'action `recharger`, de genre `ReloadSource`, sans clé `source`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `recharger`

### Requirement: Raccourci d'une action de la fenêtre unique
Le raccourci d'une action de la fenêtre (`SaveAll`, `Quit`, `ToggleDesign`, ou une action de source qui nomme sa source) MUST NOT être aussi celui d'une autre action, quelle qu'elle soit. Sans `window.menu`, la barre par défaut compte comme une action `SaveAll` de raccourci `Ctrl+S` et une action `ToggleDesign` de raccourci `Ctrl+Shift+D`. Sinon, la vérification échoue avec une erreur qui cite le raccourci et les actions qui le partagent.

#### Scenario: Ctrl+S pris deux fois
- **WHEN** l'action `enregistrer`, de genre `SaveAll`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+S"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S`, `enregistrer` et `ajouter-personne`

#### Scenario: Ctrl+S avec la barre par défaut
- **WHEN** l'annuaire, sans `window.menu`, déclare `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S` et `ajouter-personne`

#### Scenario: Ctrl+N de Nouveau modèle
- **WHEN** l'éditeur d'essai déclare aussi `"shortcut": "Ctrl+N"` pour l'action `nouvelle-classe`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+N`, `nouveau-modele` et `nouvelle-classe`

### Requirement: Libellé d'une source
La clé `label` d'une source, si elle est déclarée, SHALL être une clé de libellé, rendue dans la langue courante comme le libellé d'une action (voir `labels`). Sans `label`, la source est nommée par son identifiant.

#### Scenario: Libellé de la source de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la source `modele` a pour libellé `source.modele`

### Requirement: Source d'une action vérifiée
La clé `source` d'une action de source MUST désigner une source `File` de `sources`. Sinon, la vérification échoue avec une erreur qui cite l'action et la source.

#### Scenario: Source inconnue
- **WHEN** l'action `ouvrir-modele` de l'éditeur d'essai déclare `"source": "modeles"`
- **THEN** la vérification échoue avec une erreur qui cite `ouvrir-modele` et `modeles`

#### Scenario: Source des modèles importés
- **WHEN** l'action `recharger-modele` de l'éditeur d'essai déclare `"source": "modeles-importes"`, une source `ModelImports`
- **THEN** la vérification échoue avec une erreur qui cite `recharger-modele` et `modeles-importes`

### Requirement: Source des modèles importés vérifiée
La clé `of` d'une source `ModelImports` MUST désigner une source `File` dont la cible est de la classe `Model` du métamodèle intégré, ou d'une de ses sous-classes, ce qui demande que le modèle de l'application importe `ortelia:metamodel`. Sa cible MUST être une référence de contenance multiple dont le type est cette classe `Model`, ou une de ses classes parentes. Sinon, la vérification échoue avec une erreur qui cite la source et la clé en cause. Une source `ModelImports` suit les règles d'une branche de « Un fichier, une branche ».

#### Scenario: Source suivie inconnue
- **WHEN** la source `modeles-importes` déclare `"of": "modeles"`, qu'aucune source ne déclare
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `of`

#### Scenario: Source suivie qui ne lit pas un modèle
- **WHEN** la source `modeles-importes` déclare `"of": "types-de-base"`, de cible `/baseTypes/types`
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `of`

#### Scenario: Cible simple
- **WHEN** la source `modeles-importes` a pour cible `/model`, une référence simple
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `target`

#### Scenario: Source de l'éditeur
- **WHEN** le système vérifie `ortelia:design/app.json`
- **THEN** la source `modeles-importes` suit `modele` et a pour cible `/imported/models`, sans erreur

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.26`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.25"`
- **THEN** la lecture échoue avec une erreur qui cite `0.25` et `0.26`
