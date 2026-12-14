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
- **WHEN** le système lit `examples/model-editor/app.json`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `examples/annuaire/annuaire.model.json`

#### Scenario: Source sans fichier
- **WHEN** une source `File` n'a pas de clé `file`
- **THEN** la vérification réussit, et la source n'a pas de fichier

#### Scenario: Liste de fichiers de modèle refusée
- **WHEN** `app.json` déclare `"model": { "files": ["annuaire.model.json"], "root": "Racine" }`
- **THEN** la lecture échoue avec une erreur qui cite la clé `files`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.24`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.23"`
- **THEN** la lecture échoue avec une erreur qui cite `0.23` et `0.24`

### Requirement: Modèle intégré cité par son nom réservé
Un `model.file` qui commence par `ortelia:` SHALL désigner un modèle intégré à Ortelia, et non un fichier : `ortelia:metamodel` désigne le métamodèle intégré (voir `metamodel`, « Métamodèle intégré à Ortelia »). Un nom réservé inconnu MUST faire échouer l'ouverture avec une erreur qui le cite. Un fichier de modèle importe un modèle intégré de la même façon (voir `model-imports`).

#### Scenario: Métamodèle cité par son nom réservé
- **WHEN** une application déclare `"file": "editor.model.json"`, qui importe `ortelia:metamodel`, et son dossier ne contient pas de fichier `ortelia:metamodel`
- **THEN** l'application s'ouvre, et son modèle contient les classes du métamodèle et celles de `editor.model.json`

#### Scenario: Métamodèle comme modèle racine
- **WHEN** une application déclare `"file": "ortelia:metamodel"` et la racine `Model`
- **THEN** l'application s'ouvre, et son modèle est le métamodèle intégré

#### Scenario: Nom réservé inconnu
- **WHEN** une application déclare `"file": "ortelia:inconnu"`
- **THEN** l'ouverture échoue avec une erreur qui cite `ortelia:inconnu`

#### Scenario: Métamodèle cité deux fois
- **WHEN** le modèle racine d'une application importe `ortelia:metamodel`, et le fichier qu'il importe aussi
- **THEN** l'application s'ouvre, et le métamodèle n'est compilé qu'une fois

## ADDED Requirements

### Requirement: Modèle racine introuvable
Un `model.file` qui désigne un fichier absent ou illisible MUST faire échouer l'ouverture avec une erreur qui cite ce fichier.

#### Scenario: Fichier du modèle racine absent
- **WHEN** une application déclare `"file": "absent.model.json"`, qui n'existe pas
- **THEN** l'ouverture échoue avec une erreur qui cite `absent.model.json`
