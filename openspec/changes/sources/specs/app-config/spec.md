## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.18, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `icons` (optionnel, voir `icons`), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` de genre `File`, au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action.ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action.supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `general`, de poids `[20, 80]`, qui contient :
    - la vue `arbre`, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids `[65, 35]`, qui contient la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** le système lit `examples/model-editor/app.json`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `examples/annuaire/annuaire.model.json`

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.18`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.17"`
- **THEN** la lecture échoue avec une erreur qui cite `0.17` et `0.18`

### Requirement: Actions déclarées
`app.json` SHALL pouvoir déclarer dans `actions` une liste d'actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll` ou `Quit`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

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
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** il obtient, après les actions `Create` et `Delete`, l'action `nouveau-modele` de genre `NewSource`, de source `modele`, de raccourci `Ctrl+N`, l'action `ouvrir-modele` de genre `OpenSource`, de raccourci `Ctrl+O`, l'action `recharger-modele` de genre `ReloadSource`, l'action `enregistrer` de genre `SaveAll`, de raccourci `Ctrl+S`, l'action `enregistrer-sous` de genre `SaveSourceAs`, de raccourci `Ctrl+Shift+S`, ces trois-là de source `modele`, puis l'action `quitter` de genre `Quit`

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu`. Elle MUST NOT citer, à aucun niveau, une action qui demande la sélection d'un widget : `Create`, `Delete`, ou une action de source sans clé `source`. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `examples/model-editor/app.json`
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
Le raccourci d'une action de la fenêtre (`SaveAll`, `Quit`, ou une action de source qui nomme sa source) MUST NOT être aussi celui d'une autre action, quelle qu'elle soit. Sans `window.menu`, la barre par défaut compte comme une action `SaveAll` de raccourci `Ctrl+S`. Sinon, la vérification échoue avec une erreur qui cite le raccourci et les actions qui le partagent.

#### Scenario: Ctrl+S pris deux fois
- **WHEN** l'action `enregistrer`, de genre `SaveAll`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+S"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S`, `enregistrer` et `ajouter-personne`

#### Scenario: Ctrl+S avec la barre par défaut
- **WHEN** l'annuaire, sans `window.menu`, déclare `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S` et `ajouter-personne`

#### Scenario: Ctrl+N de Nouveau modèle
- **WHEN** l'éditeur de modèles déclare aussi `"shortcut": "Ctrl+N"` pour l'action `nouvelle-classe`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+N`, `nouveau-modele` et `nouvelle-classe`

## ADDED Requirements

### Requirement: Genre d'une source
Une source SHALL déclarer son genre par `_type_` ; `File` est le seul genre accepté. Une source `File` SHALL avoir les clés obligatoires `id`, `format` et `target`, et les clés facultatives `file`, `label` et `readOnly`. Un autre genre, une clé manquante ou une clé en trop MUST être refusé par la lecture, avec une erreur qui le cite.

#### Scenario: Source sans genre
- **WHEN** une source n'a pas de clé `_type_`
- **THEN** la lecture échoue avec une erreur qui cite `_type_`

#### Scenario: Genre inconnu
- **WHEN** une source déclare `"_type_": "Rest"`
- **THEN** la lecture échoue avec une erreur qui cite `Rest`

### Requirement: Libellé d'une source
La clé `label` d'une source, si elle est déclarée, SHALL être une clé de libellé, rendue dans la langue courante comme le libellé d'une action (voir `labels`). Sans `label`, la source est nommée par son identifiant.

#### Scenario: Libellé de la source de l'éditeur
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** la source `modele` a pour libellé `source.modele`

### Requirement: Source d'une action vérifiée
La clé `source` d'une action de source MUST désigner une source de `sources`. Sinon, la vérification échoue avec une erreur qui cite l'action et la source.

#### Scenario: Source inconnue
- **WHEN** l'action `ouvrir-modele` déclare `"source": "modeles"`
- **THEN** la vérification échoue avec une erreur qui cite `ouvrir-modele` et `modeles`

### Requirement: Clés d'une action de source
Une action `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource` ou `SaveSourceAs` SHALL avoir pour seules clés facultatives `label`, `shortcut` et `source` (l'identifiant d'une source). Sans `label`, son libellé est un texte d'Ortelia (voir `ui-texts`). Toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite ; `source` sur une action d'un autre genre aussi.

#### Scenario: Source sur Tout enregistrer
- **WHEN** une action `SaveAll` déclare `"source": "personnes"`
- **THEN** la lecture échoue avec une erreur qui cite `source`

#### Scenario: Ouvrir sans libellé
- **WHEN** une action déclare `{ "_type_": "OpenSource", "id": "ouvrir", "source": "personnes" }`
- **THEN** la vérification réussit, et le libellé de l'action est le texte d'Ortelia `Ouvrir…`

#### Scenario: Classe sur Recharger
- **WHEN** une action `ReloadSource` déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`
