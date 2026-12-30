## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `styles` (les styles, voir `styles`), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (les actions, une liste facultative `items`), `presentations` (les présentations, une liste facultative `items`), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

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
La valeur de `formatVersion` MUST être `0.57`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.56"`
- **THEN** la lecture échoue avec une erreur qui cite `0.56` et `0.57`

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut monovalué de la classe de la présentation, hérité compris, et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une icône (`icon`), le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »), un style (`style`, voir `styles`) et son masquage au départ (`hidden`, faux par défaut). Une liste de colonnes MUST NOT être toute masquée. Une liste de colonnes MUST NOT désigner deux fois le même attribut. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

#### Scenario: Attribut inconnu
- **WHEN** une colonne de la présentation de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Colonne en double
- **WHEN** la présentation de `Personne` a deux colonnes de chemin `nom`
- **THEN** la vérification échoue avec une erreur qui cite `nom`

#### Scenario: Alignement inconnu
- **WHEN** une colonne déclare `"align": "middle"`
- **THEN** la lecture échoue avec une erreur qui cite `middle`

#### Scenario: Section sans colonne
- **WHEN** la section table de `Personne` ne déclare que `"filter": true`
- **THEN** la vérification réussit

#### Scenario: Colonne masquée au départ
- **WHEN** la section table de `Personne` a les colonnes `nom` et `taille`, celle-ci avec `"hidden": true`, et trie par `taille`
- **THEN** la vérification réussit

#### Scenario: Colonnes toutes masquées
- **WHEN** la seule colonne de la section table de `Personne` déclare `"hidden": true`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

### Requirement: Contenu prérempli vérifié
La clé facultative `prefill` d'un widget `ContentForm` MUST valoir `ortelia:presentation`, et le champ MUST alors désigner le libellé, l'icône, le style, l'arbre, le formulaire ou la table d'une présentation du modèle `ortelia:app`. Celle d'un widget `ContentTree` MUST valoir `ortelia:menu-bar`, et le champ MUST alors désigner la barre de menus de la fenêtre de ce modèle. Sinon, la vérification échoue avec une erreur située dans le formulaire.

#### Scenario: Section d'une présentation
- **WHEN** l'application de design déclare `prefill` sur les six sections d'une présentation
- **THEN** la vérification réussit

#### Scenario: Barre de menus
- **WHEN** l'application de design déclare `"prefill": "ortelia:menu-bar"` sur la barre de la fenêtre
- **THEN** la vérification réussit

#### Scenario: Valeur inconnue
- **WHEN** un champ déclare `"prefill": "ortelia:autre"`
- **THEN** la vérification échoue avec une erreur qui cite `ortelia:autre`

#### Scenario: Valeur d'un autre widget
- **WHEN** un widget `ContentTree` déclare `"prefill": "ortelia:presentation"`
- **THEN** la vérification échoue avec une erreur qui cite cette valeur et `ortelia:menu-bar`

#### Scenario: Autre contenu
- **WHEN** un champ d'une application d'essai, qui montre un autre objet contenu, déclare `"prefill": "ortelia:presentation"`, ou une autre liste `"prefill": "ortelia:menu-bar"`
- **THEN** la vérification échoue avec une erreur qui cite ce champ
