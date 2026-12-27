## ADDED Requirements

### Requirement: Colonnes choisies d'un contenu en table vérifiées
La clé facultative `columns` d'un widget `ContentTable` SHALL être une liste d'objets de clé `path`, le nom d'un attribut ou d'une référence non contenante d'au moins une des classes concrètes de la liste, que le formulaire d'une de ces classes montre. Un même nom MUST NOT y être deux fois, et `columns` MUST NOT accompagner `rowPer`, ni être déclaré pour une liste que le même formulaire montre dans un autre champ, onglets et groupes compris. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le champ et la raison. Une liste vide vaut une liste absente.

#### Scenario: Colonnes connues
- **WHEN** dans une application d'essai, le champ d'une liste de deux classes déclare `"columns": [ { "path": "nom" }, { "path": "rang" } ]`, dont la seconde propriété n'est que dans une des deux classes
- **THEN** la vérification réussit

#### Scenario: Nom inconnu
- **WHEN** ce champ cite `noms`, qu'aucune des classes n'a
- **THEN** la vérification échoue avec une erreur qui cite le champ et `noms`, à la position `….widget.columns[0]`, clé `path`

#### Scenario: Référence de contenance
- **WHEN** ce champ cite une référence de contenance
- **THEN** la vérification échoue avec une erreur qui cite cette référence

#### Scenario: Colonne en double
- **WHEN** ce champ cite deux fois `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Propriété sans champ
- **WHEN** ce champ cite un attribut que les formulaires déclarés de ces classes ne montrent pas
- **THEN** la vérification échoue avec une erreur qui cite cet attribut

#### Scenario: Avec une ligne par objet désigné
- **WHEN** un champ déclare `rowPer` et `columns`
- **THEN** la vérification échoue avec une erreur qui cite le champ

#### Scenario: Liste montrée deux fois
- **WHEN** un formulaire montre la même liste dans deux champs, dont l'un déclare `columns`
- **THEN** la vérification échoue avec une erreur qui cite ce champ, à la position `….widget`, clé `columns`

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (les actions, une liste facultative `items`), `presentations` (les présentations, une liste facultative `items`), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier du modèle racine `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` de genre `File`, au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action-ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action-supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire-titre`, dont le contenu est le split horizontal `general`, qui contient :
    - la vue `arbre`, de poids 20, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids 80, qui contient la vue `personnes`, de poids 65, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, de poids 35, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** dans une copie de `examples`, le système lit le `app.json` d'un dossier voisin de `annuaire`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `annuaire/annuaire.model.json` de la copie

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

#### Scenario: Liste de fichiers de modèle refusée
- **WHEN** `app.json` déclare `"model": { "files": ["annuaire.model.json"], "root": "Racine" }`
- **THEN** la lecture échoue avec une erreur qui cite la clé `files`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.42`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.41"`
- **THEN** la lecture échoue avec une erreur qui cite `0.41` et `0.42`

### Requirement: Actions déclarées
`app.json` SHALL avoir une clé obligatoire `actions`, un objet dont la liste facultative `items` déclare les actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit`, `ToggleDesign` ou `SyncLabels`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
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

### Requirement: Erreurs et avertissements situés dans la configuration
La vérification SHALL donner, avec chaque erreur et chaque avertissement, sa position dans `app.json` : la suite des clés et des indices qui mène à l'objet en cause, puis la clé en cause s'il y en a une. Pour deux déclarations en conflit (identifiant en double, raccourci déjà pris), la position est celle de la seconde. Une erreur due à l'absence de modèle ou de racine est située sur la déclaration qui les demande.

#### Scenario: Colonne d'une table
- **WHEN** la deuxième colonne de la table de la troisième présentation a un chemin inconnu
- **THEN** la position de l'erreur est `presentations.items[2].table.columns[1]`, clé `path`

#### Scenario: Présentation d'un jeu
- **WHEN** la première présentation du premier jeu désigne une classe inconnue
- **THEN** la position de l'erreur est `presentationSets[0].presentations[0]`, clé `class`

#### Scenario: Identifiant en double
- **WHEN** la première et la troisième action ont le même identifiant
- **THEN** la position de l'erreur est `actions.items[2]`, clé `id`

#### Scenario: Avertissement
- **WHEN** le quatrième libellé est un texte que rien ne cite
- **THEN** la position de l'avertissement est `labels.items[3]`, clé `key`
