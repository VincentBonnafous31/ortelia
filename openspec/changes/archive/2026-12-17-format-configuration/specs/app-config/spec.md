# Spec Delta

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel, voir `labels`), `icons` (optionnel, voir `icons`), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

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
La valeur de `formatVersion` MUST être `0.27`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.26"`
- **THEN** la lecture échoue avec une erreur qui cite `0.26` et `0.27`

### Requirement: Racine vérifiée contre le modèle
La classe désignée par `model.root`, si elle est déclarée, MUST exister dans le modèle et MUST être concrète. Sinon, la vérification échoue avec une erreur qui cite la classe.

#### Scenario: Racine introuvable
- **WHEN** `model.root` vaut `Racinne`, absente du modèle
- **THEN** la vérification échoue avec une erreur qui cite `Racinne`

#### Scenario: Racine abstraite
- **WHEN** `model.root` désigne une classe abstraite
- **THEN** la vérification échoue avec une erreur qui cite cette classe

### Requirement: Langues déclarées
`languages` MUST être une liste non vide d'objets de clé obligatoire `code`, un code de langue, sans doublon. Sinon, la lecture échoue avec une erreur qui cite `languages`.

#### Scenario: Liste vide
- **WHEN** `app.json` déclare `"languages": []`
- **THEN** la lecture échoue avec une erreur qui cite `languages`

#### Scenario: Langue en double
- **WHEN** `app.json` déclare `"languages": [{ "code": "fr" }, { "code": "fr" }]`
- **THEN** la lecture échoue avec une erreur qui cite `fr`

#### Scenario: Ancienne forme
- **WHEN** `app.json` déclare `"languages": ["fr", "en"]`
- **THEN** la lecture échoue avec une erreur qui donne la ligne de cette clé

### Requirement: Fenêtre
`window` SHALL donner le titre de la fenêtre (`title`, optionnel), sa largeur et sa hauteur initiales en points (`width`, `height`, optionnelles), et son contenu (`content`, optionnel : sans lui, la fenêtre est vide, voir `window-layout`). `title` SHALL être la clé d'un texte, qui donne dans la langue courante le titre de la fenêtre (voir `labels`). Sans `title`, le titre SHALL être le `name` de l'application, tel quel. Une largeur ou une hauteur MUST être comprise entre 200 et 10 000 points.

#### Scenario: Fenêtre de l'annuaire
- **WHEN** `window` déclare le titre `annuaire-titre`, la largeur 1000 et la hauteur 700, et que `annuaire-titre` a pour texte `Annuaire` en français
- **THEN** l'application ouverte en français a pour titre `Annuaire`, et pour taille initiale 1000 × 700 points

#### Scenario: Titre par défaut
- **WHEN** `window` ne déclare pas de titre
- **THEN** le titre de la fenêtre est le `name` de l'application, dans toutes les langues, sans avertissement

#### Scenario: Taille hors limites
- **WHEN** `window` déclare la largeur 50
- **THEN** la lecture échoue avec une erreur qui cite `width` et 50

### Requirement: Contenu de la fenêtre
Le contenu de la fenêtre SHALL être un objet polymorphe dont `_type_` vaut `View` ou `Split`. Une vue a un identifiant (`id`), un poids optionnel (`weight`) et un widget (`widget`, objet polymorphe dont `_type_` vaut `Table`, `Empty`, `Form` ou `Tree`), qui porte ses données et ses canaux. Un split a un identifiant (`id`), une direction (`direction`), un poids optionnel (`weight`) et des enfants (`children`), chacun une vue ou un split. Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Vue table
- **WHEN** `window.content` vaut `{ "_type_": "View", "id": "personnes", "widget": { "_type_": "Table", "data": "/annuaire/personnes" } }`
- **THEN** la lecture réussit, et le contenu est la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`

#### Scenario: Split de deux vues
- **WHEN** `window.content` est un split `principal` de direction `horizontal`, dont les enfants sont une vue table `personnes`, de poids 65, et une vue `proprietes`, de poids 35, de widget `{ "_type_": "Empty" }`
- **THEN** la lecture réussit, et le contenu est le split `principal`, avec ses deux vues dans cet ordre

#### Scenario: Contenu absent
- **WHEN** `window` ne déclare pas de clé `content`
- **THEN** la lecture réussit, et la fenêtre n'a pas de contenu

#### Scenario: Vue formulaire
- **WHEN** une vue `proprietes` a pour widget `{ "_type_": "Form", "class": "Personne" }`
- **THEN** la lecture réussit, et la vue `proprietes` est une vue formulaire de la classe `Personne`

#### Scenario: Vue arbre
- **WHEN** une vue `arbre` a pour widget `{ "_type_": "Tree", "data": "/", "expandLevels": 2 }`
- **THEN** la lecture réussit, et la vue `arbre` est une vue arbre de données `/`, à deux niveaux dépliés

#### Scenario: Conteneur inconnu
- **WHEN** `window.content` a pour `_type_` `Tabs`
- **THEN** la lecture échoue avec une erreur qui cite `Tabs`

#### Scenario: Widget inconnu
- **WHEN** le widget d'une vue a pour `_type_` `Chart`
- **THEN** la lecture échoue avec une erreur qui cite `Chart`

### Requirement: Éléments d'un formulaire
Les éléments d'un formulaire ou d'un groupe (`elements`) SHALL être des objets polymorphes dont `_type_` vaut `Field` (un champ), `Group` (un groupe), `Separator` (un séparateur) ou `Text` (un texte fixe). Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Formulaire de l'annuaire
- **WHEN** le système lit la présentation de `Personne` de `examples/annuaire/app.json`
- **THEN** son formulaire a pour éléments un groupe de clé `personne-identite` avec trois champs, cinq champs, un séparateur et un champ `notes`

#### Scenario: Élément inconnu
- **WHEN** un élément de formulaire a pour `_type_` `Button`
- **THEN** la lecture échoue avec une erreur qui cite `Button`

### Requirement: Libellé d'une présentation vérifié
Le libellé (`label`) d'une présentation SHALL avoir soit un attribut (`path`), soit un gabarit (`text`), la clé d'un texte (voir `labels`), et MUST NOT avoir les deux, ni aucun. Un `path` MUST désigner un attribut de la classe de la présentation, hérité compris, et MUST NOT désigner un attribut booléen. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin, ou la classe et les clés `path` et `text`.

#### Scenario: Attribut inconnu
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "nmo" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nmo`

#### Scenario: Attribut booléen
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "contact_autorise" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `contact_autorise`

#### Scenario: Libellé sans attribut
- **WHEN** la présentation de `Personne` déclare `"label": {}`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `path` et `text`

#### Scenario: Attribut et gabarit à la fois
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "nom", "text": "libelle-personne" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `path` et `text`

#### Scenario: Attribut hérité
- **WHEN** `Employe` hérite de `Personne`, et que la présentation de `Employe` déclare `"label": { "path": "nom" }`
- **THEN** la vérification réussit

### Requirement: Gabarit de libellé vérifié
Dans chaque langue où la clé d'un gabarit a un texte, chaque attribut cité entre accolades (`{nom}`) MUST désigner un attribut non booléen de la classe de la présentation, hérité compris. `{{` et `}}` écrivent une accolade ; une accolade seule, ou un nom vide entre accolades, MUST être refusé. Une erreur cite la classe, la clé, la langue, et l'attribut ou le texte fautif.

#### Scenario: Gabarit valide
- **WHEN** la présentation de `Personne` déclare `"label": { "text": "libelle-personne" }`, de texte `{prenom} {nom}` en français et en anglais
- **THEN** la vérification réussit

#### Scenario: Attribut inconnu dans une langue
- **WHEN** la clé `libelle-personne` a pour texte `{prenom} {nom}` en français et `{first} {nom}` en anglais
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `en` et `first`

#### Scenario: Attribut booléen cité
- **WHEN** la clé `libelle-personne` a pour texte `{nom} {contact_autorise}` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `contact_autorise`

#### Scenario: Accolade seule
- **WHEN** la clé `libelle-personne` a pour texte `{nom` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `{nom`

#### Scenario: Accolades doublées
- **WHEN** la clé `libelle-personne` a pour texte `{{{nom}}}` en français
- **THEN** la vérification réussit

### Requirement: Référence non contenante montrée par une présentation
Là où la configuration désigne un attribut à montrer, elle SHALL accepter aussi une référence non contenante de la classe, héritée comprise, simple ou multiple : le `path` d'un libellé, un attribut cité par un gabarit de libellé, le `path` d'une colonne et celui d'un champ, et le `path` d'une condition `IsSet`. Le champ d'une référence non contenante simple MUST avoir le widget `ComboBox` (une liste des cibles, par défaut) ou `TextField` (un texte non modifiable) ; celui d'une référence multiple MUST avoir le widget `TextField`, déclaré ou par défaut. Un autre widget fait échouer la vérification, avec une erreur qui cite le chemin et le widget. Un descripteur de propriété (`features`) MUST NOT désigner une référence.

#### Scenario: Gabarit de l'éditeur
- **WHEN** `ortelia:design/app.json` est vérifié, dont le gabarit `libelle-attribut` cite `{type}`, une référence non contenante de `Attribute`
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

### Requirement: Entrées de menu
Une entrée de menu SHALL être polymorphe par `_type_` : `Menu` (clé de libellé `label` et entrées `entries`, obligatoires), `Item` (identifiant d'action `action`, obligatoire), `MenuSeparator` ou `Languages`, sans autre clé. Un autre genre, une clé manquante ou une clé en trop MUST être refusé par la lecture, avec une erreur qui le cite.

#### Scenario: Genre inconnu
- **WHEN** une entrée déclare `"_type_": "Toggle"`
- **THEN** la lecture échoue avec une erreur qui cite `Toggle`

#### Scenario: Ancien séparateur
- **WHEN** une entrée de menu déclare `"_type_": "Separator"`
- **THEN** la lecture échoue avec une erreur qui cite `Separator`

#### Scenario: Menu sans libellé
- **WHEN** une entrée `Menu` n'a pas de clé `label`
- **THEN** la lecture échoue avec une erreur qui cite `label`

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu`. Elle MUST NOT citer, à aucun niveau, une action qui demande la sélection d'un widget : `Create`, `Delete`, ou une action de source sans clé `source`. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la vérification réussit, avec les menus `menu-fichier` puis `menu-affichage`

#### Scenario: Entrée hors d'un menu
- **WHEN** `window.menu` contient directement une entrée `Item` de l'action `quitter`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus

#### Scenario: Suppression dans la barre
- **WHEN** un menu de `window.menu` cite l'action `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `supprimer-personne`

#### Scenario: Action de source sans source dans la barre
- **WHEN** un menu de `window.menu` cite l'action `recharger`, de genre `ReloadSource`, sans clé `source`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `recharger`

### Requirement: Libellé d'une source
La clé `label` d'une source, si elle est déclarée, SHALL être la clé d'un texte, rendu dans la langue courante comme le libellé d'une action (voir `labels`). Sans `label`, la source est nommée par son identifiant.

#### Scenario: Libellé de la source de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la source `modele` a pour libellé `source-modele`

## REMOVED Requirements

### Requirement: Split vérifié
**Reason**: le poids passe du split à chacun de ses enfants ; il n'y a plus de liste `weights`, donc plus de nombre de poids à vérifier.
**Migration**: voir « Enfants et direction d'un split » et « Poids d'une vue ou d'un split ». Chaque nombre de `weights` devient le `weight` de l'enfant de même rang.

## ADDED Requirements

### Requirement: Enfants et direction d'un split
Un split MUST avoir au moins deux enfants, et sa direction MUST être `horizontal` (enfants côte à côte, de gauche à droite) ou `vertical` (enfants l'un au-dessus de l'autre, de haut en bas). Sinon, la lecture échoue avec une erreur qui cite le split.

#### Scenario: Split d'un seul enfant
- **WHEN** le split `principal` n'a qu'un enfant
- **THEN** la lecture échoue avec une erreur qui cite `principal` et `children`

#### Scenario: Direction inconnue
- **WHEN** un split déclare la direction `diagonal`
- **THEN** la lecture échoue avec une erreur qui cite `diagonal`

### Requirement: Poids d'une vue ou d'un split
Le poids (`weight`) d'une vue ou d'un split, facultatif, MUST être un nombre fini strictement positif ; sinon, la lecture échoue avec une erreur qui cite cette vue ou ce split. Le poids du contenu de la fenêtre, qui n'est l'enfant d'aucun split, SHALL être sans effet.

#### Scenario: Poids nul
- **WHEN** la vue `proprietes`, enfant du split `principal`, déclare le poids 0
- **THEN** la lecture échoue avec une erreur qui cite `proprietes` et `weight`

#### Scenario: Poids absents
- **WHEN** aucun des deux enfants d'un split ne déclare de poids, ou un seul en déclare un
- **THEN** la lecture réussit

#### Scenario: Ancienne liste de poids
- **WHEN** le split `principal` déclare la clé `weights`
- **THEN** la lecture échoue avec une erreur qui cite `weights`

#### Scenario: Poids du contenu de la fenêtre
- **WHEN** `window.content` est une vue de poids 20
- **THEN** la lecture réussit, et la vue occupe toute la place du contenu

### Requirement: Déclaration qui demande un modèle
Sans `model`, une source, une présentation, un sélecteur, une action `Create` ou `Delete` qui cite une classe, et une vue dont le widget a des données (`data`) ou une classe (`class`) MUST faire échouer la vérification, avec une erreur par déclaration, qui la cite et dit que l'application ne déclare pas de modèle (`model`). La vérification SHALL s'arrêter à ces erreurs, sans leur ajouter celles des classes introuvables.

#### Scenario: Source et présentation sans modèle
- **WHEN** un `app.json` sans `model` déclare une source `personnes` et une présentation de la classe `Personne`
- **THEN** la vérification échoue avec exactement deux erreurs, l'une qui cite `personnes` et `model`, l'autre `Personne` et `model`

#### Scenario: Application vide
- **WHEN** un `app.json` ne déclare que `formatVersion`, `id`, `name`, `languages` et `"window": {}`
- **THEN** la vérification réussit, sans avertissement

#### Scenario: Fenêtre sans données
- **WHEN** un `app.json` sans `model` a pour contenu une vue de widget `Empty`, et déclare un titre et une barre de menus
- **THEN** la vérification réussit

### Requirement: Déclaration qui demande une racine
Avec un modèle mais sans `model.root`, une source, un sélecteur dont la source part de la racine (`/` ou `/a/b`) et une vue dont le widget a des données (`data`) MUST faire échouer la vérification, avec une erreur par déclaration, qui la cite et dit que l'application ne déclare pas de classe racine (`model.root`).

#### Scenario: Table sans racine
- **WHEN** un `app.json` déclare le modèle de l'annuaire sans `model.root`, aucune source, et pour contenu la vue table `personnes` de données `/annuaire/personnes`
- **THEN** la vérification échoue avec une seule erreur, qui cite `personnes` et `model.root`

#### Scenario: Présentations sans racine
- **WHEN** un `app.json` déclare le modèle de l'annuaire sans `model.root`, la présentation de `Personne`, et ni source, ni contenu de fenêtre
- **THEN** la vérification réussit
