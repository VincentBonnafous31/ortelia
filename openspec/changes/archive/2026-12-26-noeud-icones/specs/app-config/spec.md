## ADDED Requirements

### Requirement: Icône des lignes d'un contenu en table déclarée
Un widget `ContentTable` SHALL accepter une clé facultative `objectIcon`, un booléen, faux par défaut : à vrai, chaque ligne montre l'icône de son objet (voir `form-contents`). Une classe sans icône MUST NOT être une erreur.

#### Scenario: Table des icônes de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** le formulaire de la classe `Icons` montre `items` par un `ContentTable` à filtre, avec l'icône des objets

#### Scenario: Sans la clé
- **WHEN** un champ `ContentTable` ne déclare pas `objectIcon`
- **THEN** la vérification réussit, et ses lignes n'ont pas d'icône

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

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
La valeur de `formatVersion` MUST être `0.37`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.36"`
- **THEN** la lecture échoue avec une erreur qui cite `0.36` et `0.37`

### Requirement: Sélecteur d'images vérifié
Un sélecteur `ImageChooser` SHALL avoir :
- une liste (`target`), vérifiée comme celle d'un créateur (voir « Liste et classe d'un créateur vérifiées ») ;
- une classe (`class`), concrète, à identifiant, celle des objets de la liste ou une de ses sous-classes ;
- un attribut du fichier (`file`), un attribut de type texte de cette classe, autre que son identifiant ;
- un dossier (`folder`), un chemin relatif non vide, sans `..` ;
- facultativement, une bibliothèque (`library`), dont le seul nom connu est `ortelia:icons` (voir `icon-library`).

Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la valeur fautive.

#### Scenario: Sélecteur de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le sélecteur d'images `icone`, de liste `/application/icons/items`, de classe `Icon`, d'attribut `file`, de dossier `icons` et de bibliothèque `ortelia:icons`

#### Scenario: Attribut inconnu
- **WHEN** un sélecteur d'images de classe `Icon` déclare `"file": "fichier"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur, `fichier` et `Icon`

#### Scenario: Liste sur une référence simple
- **WHEN** un sélecteur d'images de l'annuaire a pour liste `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `/annuaire`

#### Scenario: Dossier hors de l'application
- **WHEN** un sélecteur d'images déclare `"folder": "../images"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `../images`

#### Scenario: Bibliothèque inconnue
- **WHEN** un sélecteur d'images déclare `"library": "ortelia:photos"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur, `ortelia:photos` et `ortelia:icons`

#### Scenario: Sans bibliothèque
- **WHEN** un sélecteur d'images n'a pas de clé `library`
- **THEN** la vérification réussit, et le sélecteur n'a pas de bibliothèque
