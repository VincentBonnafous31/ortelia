## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `styles` (les styles, voir `styles`), `units` (optionnel : les unités, voir « Unités déclarées »), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (les actions, une liste facultative `items`), `presentations` (les présentations, une liste facultative `items`), `window`. Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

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
La valeur de `formatVersion` MUST être `0.66`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.65"`
- **THEN** la lecture échoue avec une erreur qui cite `0.65` et `0.66`

### Requirement: Entrées de menu
Une entrée de menu SHALL être polymorphe par `_type_` : `Menu` (clé de libellé `label` et entrées `entries`, obligatoires), `Item` (identifiant d'action `action`, obligatoire), `MenuSeparator`, `Languages` ou `UnitMenus`, sans autre clé. Un autre genre, une clé manquante ou une clé en trop MUST être refusé par la lecture, avec une erreur qui le cite.

#### Scenario: Genre inconnu
- **WHEN** une entrée déclare `"_type_": "Toggle"`
- **THEN** la lecture échoue avec une erreur qui cite `Toggle`

#### Scenario: Ancien séparateur
- **WHEN** une entrée de menu déclare `"_type_": "Separator"`
- **THEN** la lecture échoue avec une erreur qui cite `Separator`

#### Scenario: Menu sans libellé
- **WHEN** une entrée `Menu` n'a pas de clé `label`
- **THEN** la lecture échoue avec une erreur qui cite `label`

### Requirement: Structure des menus vérifiée
Un `Menu` MUST avoir au moins une entrée, et `Languages` et `UnitMenus` MUST être placées dans un `Menu`. Sinon, la vérification échoue avec une erreur qui cite l'endroit : la vue, ou la barre de menus.

#### Scenario: Menu vide
- **WHEN** le menu contextuel de la table `personnes` contient le menu `Plus`, sans entrée
- **THEN** la vérification échoue avec une erreur qui cite `personnes`

#### Scenario: Langues au premier niveau d'un menu contextuel
- **WHEN** le menu contextuel de l'arbre `arbre` contient directement une entrée `Languages`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`

#### Scenario: Unités au premier niveau de la barre
- **WHEN** `window.menu` contient directement une entrée `UnitMenus`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `UnitMenus`

### Requirement: Sélecteurs déclarés
`app.json` SHALL pouvoir déclarer dans `choosers` des sélecteurs, polymorphes par `_type_`, chacun avec un identifiant (`id`), unique. Un `ImageChooser` montre des images (voir « Sélecteur d'images vérifié »). Un `FileChooser` demande un fichier au système (voir « Sélecteur de fichier vérifié »). Un `TreeChooser` montre un arbre d'objets, et a :
- un jeu de présentations facultatif (`presentations`), qui MUST nommer un jeu déclaré ;
- une source (`source`) ou des origines (`origins`), l'une des deux seulement ;
- les classes choisissables (`selectable`), au moins une ;
- la forme de sa réponse (`result`), `Path`, `DataPath`, `Identifier` ou `Objects`.

Une erreur cite le sélecteur.

#### Scenario: Identifiant en double
- **WHEN** deux sélecteurs ont l'identifiant `classe`
- **THEN** la vérification échoue avec une erreur qui cite `classe`

#### Scenario: Genre absent
- **WHEN** un sélecteur n'a pas de `_type_`
- **THEN** la lecture échoue avec une erreur qui cite `_type_`

#### Scenario: Genre inconnu
- **WHEN** un sélecteur déclare `"_type_": "ListChooser"`
- **THEN** la lecture échoue avec une erreur qui cite `ListChooser`

#### Scenario: Forme de réponse inconnue
- **WHEN** un sélecteur `TreeChooser` déclare `"result": "Text"`
- **THEN** la lecture échoue avec une erreur qui cite `Text`

#### Scenario: Source et origines
- **WHEN** un sélecteur `TreeChooser` déclare à la fois `source` et `origins`, ou aucun des deux
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur

### Requirement: Sélecteur d'un descripteur vérifié
Le `chooser` d'un descripteur SHALL nommer un sélecteur déclaré. Un sélecteur `Path`, `DataPath` ou `Identifier` MUST décrire un attribut de type texte ; un sélecteur `Objects`, une référence non contenante simple, dont la classe cible MUST être chaque classe choisissable ou une de ses classes mères ; un sélecteur `ImageChooser`, un attribut de type texte, ou une référence non contenante simple dont la classe cible MUST être la classe du sélecteur ou une de ses classes mères ; un sélecteur `FileChooser`, un attribut de type texte qui n'est pas l'identifiant de sa classe. Une entrée qui décrit une référence MUST n'avoir que `chooser`, `creator` ou les deux. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le sélecteur.

#### Scenario: Sélecteur inconnu
- **WHEN** la présentation de `Compare` décrit `{ "path": "path", "chooser": "chemin" }`, et qu'aucun sélecteur ne s'appelle `chemin`
- **THEN** la vérification échoue avec une erreur qui cite `Compare`, `path` et `chemin`

#### Scenario: Chemin pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "chemin-attribut" }`, sélecteur de réponse `Path`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `chemin-attribut`

#### Scenario: Images pour une référence d'une autre classe
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "icone" }`, sélecteur d'images de classe `Icon`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `icone`

#### Scenario: Classe choisie hors de la cible
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "attribut" }`, sélecteur de réponse `Objects` qui accepte `Attribute`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `attribut`

#### Scenario: Fichier pour une référence
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "chooser": "fichier-json" }`, sélecteur de fichier
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `fichier-json`

#### Scenario: Fichier pour un identifiant
- **WHEN** la présentation de `Source` décrit `{ "path": "id", "chooser": "fichier-json" }`, et que `id` est l'identifiant de `Source`
- **THEN** la vérification échoue avec une erreur qui cite `Source`, `id` et `fichier-json`

## ADDED Requirements

### Requirement: Unités déclarées
La clé facultative `units` de `app.json` SHALL être un objet de listes facultatives :
- `quantities`, des grandeurs : un nom (`name`), une clé de libellé facultative (`label`), et des unités (`units`), chacune avec un nom (`name`), un symbole facultatif (`symbol`, par défaut le nom), un facteur (`factor`, 1 par défaut) et un décalage (`offset`, 0 par défaut) ;
- `shown`, les unités affichées par défaut : une unité (`unit`), du catalogue d'Ortelia ou de l'application.

Une grandeur qui a le nom d'une grandeur d'Ortelia SHALL lui ajouter ses unités ; sans `label`, elle garde son libellé. Une autre grandeur sans `label` SHALL avoir son nom pour libellé. La vérification MUST échouer, avec une erreur qui cite le nom fautif, si deux grandeurs déclarées ont le même nom, si une grandeur n'a pas d'unité, si une unité a le nom d'une autre du catalogue, si un facteur n'est pas strictement positif, si une unité affichée est inconnue, ou si une grandeur a deux unités affichées.

#### Scenario: Grandeur nouvelle
- **WHEN** l'application déclare la grandeur `vitesse`, avec les unités `m/s` et `km/h`, de facteur 0,2777777777777778
- **THEN** 10 `m/s` s'affichent `36` en `km/h`

#### Scenario: Unité ajoutée à une grandeur
- **WHEN** l'application déclare la grandeur `distance` avec l'unité `ft`, de facteur 0,3048
- **THEN** les distances peuvent s'afficher dans les unités d'Ortelia et en `ft`

#### Scenario: Unité déjà connue
- **WHEN** l'application déclare une grandeur `hauteur` avec l'unité `m`
- **THEN** la vérification échoue avec une erreur qui cite `m`

#### Scenario: Facteur nul
- **WHEN** une unité `ft` déclare le facteur 0
- **THEN** la vérification échoue avec une erreur qui cite `ft`

#### Scenario: Deux unités affichées
- **WHEN** `shown` contient `km` et `m`
- **THEN** la vérification échoue avec une erreur qui cite `distance`

#### Scenario: Unité affichée inconnue
- **WHEN** `shown` contient `parsec`
- **THEN** la vérification échoue avec une erreur qui cite `parsec`
