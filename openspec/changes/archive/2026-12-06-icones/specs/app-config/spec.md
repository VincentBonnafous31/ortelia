## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.13, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `icons` (optionnel, voir `icons`), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - les icônes `annuaire` et `personne` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes` ;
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
La valeur de `formatVersion` MUST être `0.13`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.12"`
- **THEN** la lecture échoue avec une erreur qui cite `0.12` et `0.13`

### Requirement: Présentations vérifiées contre le modèle
Chaque présentation SHALL désigner par `class` une classe du modèle, et une classe MUST NOT avoir deux présentations. Son libellé (`label`), optionnel, désigne un attribut ou un gabarit. Sa `table`, optionnelle, a une liste de colonnes (`columns`) et un tri (`sort`, optionnel). Son formulaire (`form`), optionnel, a une grille (`columns`, optionnelle) et des éléments (`elements`). Son arbre (`tree`), optionnel, a des enfants (`children`). Son icône (`icon`), optionnelle, a une icône par défaut (`default`, optionnelle), des règles (`rules`, optionnelles) et des décorations (`decorations`, optionnelles). Une erreur cite la présentation et la classe.

#### Scenario: Classe inconnue
- **WHEN** une présentation désigne la classe `Persone`
- **THEN** la vérification échoue avec une erreur qui cite `Persone`

#### Scenario: Deux présentations pour une classe
- **WHEN** deux présentations désignent `Personne`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

#### Scenario: Présentation avec formulaire seul
- **WHEN** la présentation de `Personne` déclare un formulaire, sans table
- **THEN** la vérification réussit

#### Scenario: Présentation avec arbre seul
- **WHEN** la présentation de `Racine` ne déclare que `"tree": { "children": [ { "reference": "annuaire" } ] }`
- **THEN** la vérification réussit

#### Scenario: Présentation avec descripteurs seuls
- **WHEN** la présentation de `Personne` ne déclare que `"features": [ { "path": "nom", "editable": false } ]`
- **THEN** la vérification réussit

#### Scenario: Présentation avec icône seule
- **WHEN** la présentation de `Annuaire` ne déclare que `"icon": { "default": "annuaire" }`, et que `icons` déclare l'icône `annuaire`
- **THEN** la vérification réussit

## ADDED Requirements

### Requirement: Section `icon` vérifiée
Dans la section `icon` d'une présentation, l'icône par défaut, l'icône de chaque règle et l'icône de chaque décoration MUST désigner une icône de `icons`. Chaque règle a une condition (`when`) et une icône (`icon`) ; chaque décoration a une condition (`when`), une icône (`icon`) et un coin (`corner`, optionnel), dont les seules valeurs sont `topLeft`, `topRight`, `bottomLeft` et `bottomRight`. Les conditions sont vérifiées contre la classe de la présentation (voir `conditions`). Une section `icon` vide (ni défaut, ni règle, ni décoration) MUST être refusée. Une erreur cite la classe.

#### Scenario: Section de l'éditeur
- **WHEN** la présentation de `Class` déclare `"icon": { "default": "classe", "rules": [ { "when": { "_type_": "Compare", "path": "abstract", "op": "EQ", "value": "true" }, "icon": "classe-abstraite" } ] }`, et que `icons` déclare ces deux icônes
- **THEN** la vérification réussit

#### Scenario: Coin inconnu
- **WHEN** une décoration déclare `"corner": "middle"`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `middle`

#### Scenario: Section vide
- **WHEN** la présentation de `Personne` déclare `"icon": {}`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

### Requirement: Bandeau d'un formulaire déclaré
Le widget `Form` SHALL accepter une clé facultative `banner`, un booléen : `true` par défaut, `false` retire le bandeau du formulaire (voir `form-view`).

#### Scenario: Bandeau retiré
- **WHEN** le widget de la vue `proprietes` déclare `"banner": false`
- **THEN** la vérification réussit, et la vue n'a pas de bandeau

#### Scenario: Bandeau par défaut
- **WHEN** le widget de la vue `proprietes` ne déclare pas `banner`
- **THEN** la vue a un bandeau
