## ADDED Requirements

### Requirement: Source en lecture seule déclarée
Le système SHALL accepter dans une source la clé facultative `readOnly`, un booléen, `false` par défaut (voir `read-only-sources`).

#### Scenario: Sources de l'éditeur
- **WHEN** le système lit `examples/model-editor/app.json`
- **THEN** la source `modele` n'est pas en lecture seule, et la source `types-de-base` l'est

#### Scenario: Valeur qui n'est pas un booléen
- **WHEN** une source déclare `"readOnly": "oui"`
- **THEN** la lecture de `app.json` échoue avec une erreur qui indique qu'un booléen était attendu, avec la ligne et la colonne

### Requirement: Référence non contenante montrée par une présentation
Là où la configuration désigne un attribut à montrer, elle SHALL accepter aussi une référence non contenante de la classe, héritée comprise, simple ou multiple : le `path` d'un libellé, un attribut cité par un gabarit de libellé, le `path` d'une colonne et celui d'un champ, et le `path` d'une condition `IsSet`. Le champ d'une référence non contenante MUST avoir le widget `TextField`, déclaré ou par défaut ; un autre widget fait échouer la vérification, avec une erreur qui cite le chemin et le widget. Un descripteur de propriété (`features`) MUST NOT désigner une référence.

#### Scenario: Gabarit de l'éditeur
- **WHEN** `examples/model-editor/app.json` est vérifié, dont le gabarit `libelle.attribut` cite `{type}`, une référence non contenante de `Attribute`
- **THEN** la vérification réussit

#### Scenario: Case pour une référence
- **WHEN** un champ du formulaire de `Class` a pour chemin `superClass` et pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et `CheckBox`

#### Scenario: Descripteur d'une référence
- **WHEN** la présentation de `Class` décrit la propriété `superClass` avec `editable: false`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`

### Requirement: Contenance exigée
Là où la configuration désigne une branche de l'arbre des objets, une référence non contenante MUST être refusée, avec une erreur qui cite la référence et indique qu'elle ne contient pas ses objets : un segment de la cible d'une source ou des données d'une vue, un enfant de l'arbre d'une présentation, et la référence d'une action `Create`. Le `path` d'une condition `Compare` MUST désigner un attribut, non une référence.

#### Scenario: Cible qui traverse une référence non contenante
- **WHEN** dans une application du métamodèle de racine `Class`, une source a pour cible `/superClass`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et indique qu'elle ne contient pas ses objets

#### Scenario: Enfant d'arbre non contenant
- **WHEN** la présentation de `Attribute` déclare l'enfant d'arbre `{ "reference": "type" }`
- **THEN** la vérification échoue avec une erreur qui cite `Attribute` et `type`

#### Scenario: Comparaison d'une référence
- **WHEN** une condition de la présentation de `Class` compare `superClass` par `EQ` à `Feature`
- **THEN** la vérification échoue avec une erreur qui cite `superClass`

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.14, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `icons` (optionnel, voir `icons`), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`), une cible (`target`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes`, qui n'est pas en lecture seule ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action.ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action.supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes` et dont l'icône par défaut est `annuaire`, et une présentation de la classe `Personne`, avec le libellé `nom`, l'icône par défaut `personne`, une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `general`, de poids `[20, 80]`, qui contient :
    - la vue `arbre`, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids `[65, 35]`, qui contient la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, avec son bandeau, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** le système lit `examples/model-editor/app.json`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `examples/annuaire/annuaire.model.json`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.14`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.13"`
- **THEN** la lecture échoue avec une erreur qui cite `0.13` et `0.14`
