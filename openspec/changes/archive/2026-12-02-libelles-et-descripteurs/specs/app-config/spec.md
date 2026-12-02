## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.12, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes` ;
  - le canal `personne` ;
  - l'action `ajouter-personne`, de genre `Create`, de libellé `action.ajouter-personne`, qui crée une `Personne` dans la référence `personnes` de `Annuaire`, de raccourci `Ctrl+N`, puis l'action `supprimer-personne`, de genre `Delete`, de libellé `action.supprimer-personne`, pour la classe `Personne`, de raccourci `Delete` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes`, et une présentation de la classe `Personne`, avec le libellé `nom`, une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `general`, de poids `[20, 80]`, qui contient :
    - la vue `arbre`, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit, et dont le menu contextuel propose `ajouter-personne` puis `supprimer-personne` ;
    - puis le split horizontal `principal`, de poids `[65, 35]`, qui contient la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, et dont le bandeau et le menu contextuel proposent `ajouter-personne` puis `supprimer-personne`, puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, qui reçoit ce canal.

#### Scenario: Source hors du dossier de l'application
- **WHEN** le système lit `examples/model-editor/app.json`, dont la source `modele` a pour fichier `../annuaire/annuaire.model.json`
- **THEN** la source lit le fichier `examples/annuaire/annuaire.model.json`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.12`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.11"`
- **THEN** la lecture échoue avec une erreur qui cite `0.11` et `0.12`

### Requirement: Présentations vérifiées contre le modèle
Chaque présentation SHALL désigner par `class` une classe du modèle, et une classe MUST NOT avoir deux présentations. Son libellé (`label`), optionnel, désigne un attribut ou un gabarit. Sa `table`, optionnelle, a une liste de colonnes (`columns`) et un tri (`sort`, optionnel). Son formulaire (`form`), optionnel, a une grille (`columns`, optionnelle) et des éléments (`elements`). Son arbre (`tree`), optionnel, a des enfants (`children`). Une erreur cite la présentation et la classe.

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

### Requirement: Libellé d'une présentation vérifié
Le libellé (`label`) d'une présentation SHALL avoir soit un attribut (`path`), soit un gabarit (`text`), une clé de `labels`, et MUST NOT avoir les deux, ni aucun. Un `path` MUST désigner un attribut de la classe de la présentation, hérité compris, et MUST NOT désigner un attribut booléen. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin, ou la classe et les clés `path` et `text`.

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
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "nom", "text": "libelle.personne" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `path` et `text`

#### Scenario: Attribut hérité
- **WHEN** `Employe` hérite de `Personne`, et que la présentation de `Employe` déclare `"label": { "path": "nom" }`
- **THEN** la vérification réussit

### Requirement: Actions d'un arbre vérifiées
Une action `Create` citée par un arbre MUST créer dans une référence que l'arbre montre comme enfants de la classe `owner` : une référence déclarée par l'arbre (`tree`) de la classe la plus proche de `owner`, elle-même puis ses classes mères, qui déclare un arbre (voir `class-presentations`), ou, sans déclaration, une référence de contenance de `owner`. Sinon, l'objet créé serait invisible dans l'arbre, et la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Référence que l'arbre ne montre pas
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`, et que le menu contextuel de l'arbre `arbre` propose `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `ajouter-personne`

#### Scenario: Référence montrée
- **WHEN** le système lit `examples/annuaire/app.json`, dont la présentation de `Annuaire` montre la référence `personnes` dans l'arbre
- **THEN** la vérification réussit

#### Scenario: Arbre déclaré par la classe mère
- **WHEN** dans un modèle où `Annuaire` hérite de `Conteneur`, la présentation de `Annuaire` ne déclare qu'une table, celle de `Conteneur` déclare l'arbre `"tree": { "children": [] }`, et le menu contextuel de l'arbre `arbre` propose `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `ajouter-personne`

## ADDED Requirements

### Requirement: Gabarit de libellé vérifié
Dans chaque langue où la clé d'un gabarit a un texte, chaque attribut cité entre accolades (`{nom}`) MUST désigner un attribut non booléen de la classe de la présentation, hérité compris. `{{` et `}}` écrivent une accolade ; une accolade seule, ou un nom vide entre accolades, MUST être refusé. Une erreur cite la classe, la clé, la langue, et l'attribut ou le texte fautif.

#### Scenario: Gabarit valide
- **WHEN** la présentation de `Personne` déclare `"label": { "text": "libelle.personne" }`, de texte `{prenom} {nom}` en français et en anglais
- **THEN** la vérification réussit

#### Scenario: Attribut inconnu dans une langue
- **WHEN** la clé `libelle.personne` a pour texte `{prenom} {nom}` en français et `{first} {nom}` en anglais
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle.personne`, `en` et `first`

#### Scenario: Attribut booléen cité
- **WHEN** la clé `libelle.personne` a pour texte `{nom} {contact_autorise}` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle.personne`, `fr` et `contact_autorise`

#### Scenario: Accolade seule
- **WHEN** la clé `libelle.personne` a pour texte `{nom` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle.personne`, `fr` et `{nom`

#### Scenario: Accolades doublées
- **WHEN** la clé `libelle.personne` a pour texte `{{{nom}}}` en français
- **THEN** la vérification réussit

### Requirement: Descripteurs de propriété vérifiés
Chaque entrée de `features` SHALL avoir un attribut (`path`) et, optionnels, une modifiabilité (`editable`, vrai par défaut) et des valeurs (`values`), chacune une valeur (`value`) et une clé de texte (`label`). Le `path` MUST désigner un attribut de la classe, hérité compris, décrit une seule fois par la présentation. Des `values` MUST être celles d'un entier, d'un décimal, d'une date ou d'une date-heure. Une erreur cite la classe et le chemin.

#### Scenario: Descripteurs valides
- **WHEN** la présentation de `Personne` déclare `"features": [ { "path": "nombre_enfants", "values": [ { "value": "0", "label": "enfants.aucun" } ] } ]`
- **THEN** la vérification réussit

#### Scenario: Attribut inconnu
- **WHEN** une entrée des descripteurs de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Attribut décrit deux fois
- **WHEN** les descripteurs de `Personne` ont deux entrées de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Valeurs d'un texte
- **WHEN** l'entrée `nom` des descripteurs de `Personne` déclare des `values`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Entrée sans attribut
- **WHEN** une entrée des descripteurs n'a pas de clé `path`
- **THEN** la lecture échoue avec une erreur qui cite `path`

### Requirement: Valeurs décrites vérifiées
Chaque `value` d'un descripteur MUST se lire, dans sa forme canonique, comme une valeur du type de l'attribut : un entier ou un décimal écrit avec un point (`-1`, `1.5`), une date `yyyy-MM-dd`, une date-heure RFC 3339 avec son décalage. Une même valeur MUST NOT être citée deux fois par une entrée. Une erreur cite la classe, le chemin et la valeur.

#### Scenario: Valeur illisible
- **WHEN** l'entrée `nombre_enfants` des descripteurs de `Personne` cite la valeur `zéro`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `nombre_enfants` et `zéro`

#### Scenario: Valeur citée deux fois
- **WHEN** l'entrée `nombre_enfants` cite deux fois la valeur `0`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `nombre_enfants` et `0`

#### Scenario: Date décrite
- **WHEN** l'entrée `date_naissance` des descripteurs de `Personne` cite la valeur `1900-01-01`
- **THEN** la vérification réussit

### Requirement: Textes des valeurs décrites distincts
Dans chaque langue, deux valeurs d'une même entrée MUST NOT avoir le même texte, espaces de début et de fin ignorés et sans distinction de majuscules : la saisie de ce texte serait ambiguë. Une erreur cite la classe, le chemin et la langue.

#### Scenario: Même texte pour deux valeurs
- **WHEN** l'entrée `nombre_enfants` cite les valeurs `0` et `-1`, dont les clés ont toutes deux pour texte `Aucun` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `nombre_enfants` et `fr`
