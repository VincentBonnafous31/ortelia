# app-config Specification

## Purpose

Lire la définition d'une application, `app.json`, et la vérifier contre son modèle avant toute lecture de données : fichiers du modèle, classe de la racine, et sources de données avec la branche que chacune alimente, avec des erreurs claires quand le fichier est fautif.

## Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format courant (voir « Version du format »), qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `labels` (les langues et les libellés, voir `labels`), `icons` (les icônes, voir `icons`), `styles` (les styles, voir `styles`), `units` (optionnel : les unités, voir « Unités déclarées »), `model` (optionnel : fichier du modèle racine, `file`, et classe de la racine, `root`, optionnelle), `sources` (optionnel), `channels` (optionnel), `actions` (les actions, une liste facultative `items`), `presentations` (les présentations, une liste facultative `items`), `window` (la fenêtre principale), `windows` (optionnel : les fenêtres secondaires, voir « Fenêtres secondaires déclarées »). Une source est polymorphe par `_type_` (voir « Genre d'une source ») ; une source `File` a un identifiant (`id`), un format (`json`), un fichier facultatif (`file`), une cible (`target`), une clé de libellé facultative (`label`) et, en option, la lecture seule (`readOnly`, voir « Source en lecture seule déclarée »). Les chemins de fichiers sont relatifs au dossier de `app.json` ; les autres fichiers de modèle sont atteints par les imports du modèle racine (voir `model-imports`).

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

### Requirement: Fichier `app.json` mal formé refusé
Un `app.json` qui n'est pas du JSON valide, qui contient une clé inconnue, auquel il manque une clé obligatoire, ou dont une valeur n'a pas le type attendu MUST être refusé, avec une erreur qui cite la clé quand il y en a une, la ligne et la colonne. Un format de source autre que `json` MUST être refusé. La clé `$schema` est une clé inconnue comme une autre.

#### Scenario: Clé inconnue
- **WHEN** `app.json` contient la clé `sourcse` au lieu de `sources`
- **THEN** la lecture échoue avec une erreur qui cite `sourcse`, la ligne et la colonne

#### Scenario: Clé obligatoire absente
- **WHEN** une source de `app.json` n'a pas de clé `target`
- **THEN** la lecture échoue avec une erreur qui cite `target`

#### Scenario: Format de source inconnu
- **WHEN** une source déclare le format `xml`
- **THEN** la lecture échoue avec une erreur qui cite `xml`

#### Scenario: Clé `$schema` refusée
- **WHEN** `app.json` commence par `"$schema": "../../schemas/app.schema.json"`
- **THEN** la lecture échoue avec une erreur qui cite la clé `$schema`

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.73`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.72"`
- **THEN** la lecture échoue avec une erreur qui cite `0.72` et `0.73`

### Requirement: Racine vérifiée contre le modèle
La classe désignée par `model.root`, si elle est déclarée, MUST exister dans le modèle et MUST être concrète. Sinon, la vérification échoue avec une erreur qui cite la classe.

#### Scenario: Racine introuvable
- **WHEN** `model.root` vaut `Racinne`, absente du modèle
- **THEN** la vérification échoue avec une erreur qui cite `Racinne`

#### Scenario: Racine abstraite
- **WHEN** `model.root` désigne une classe abstraite
- **THEN** la vérification échoue avec une erreur qui cite cette classe

### Requirement: Cible d'une source vérifiée contre le modèle
Une cible SHALL être `/`, la racine elle-même, ou un chemin `/r1/r2/…/rn` de noms de références de contenance. Depuis la classe de la racine, chaque nom MUST être une référence de contenance de la classe atteinte. Les références intermédiaires MUST être simples, de type concret ; la dernière peut être simple ou multiple. Une erreur cite la source, le segment et la classe.

#### Scenario: Cible de l'annuaire
- **WHEN** la cible `/annuaire/personnes` est vérifiée contre le modèle de l'annuaire
- **THEN** la vérification réussit : la branche est la référence multiple `personnes` d'un `Annuaire`, qui est lui-même dans la référence simple `annuaire` de la racine

#### Scenario: Segment inconnu
- **WHEN** une source a pour cible `/annuaire/persones`
- **THEN** la vérification échoue avec une erreur qui cite la source, `persones` et la classe `Annuaire`

#### Scenario: Segment intermédiaire multiple
- **WHEN** une source a pour cible `/stations/equipements` dans le modèle du réseau, où `stations` est une liste
- **THEN** la vérification échoue avec une erreur qui indique que `stations` est une liste et ne peut pas être traversée

#### Scenario: Segment intermédiaire de type abstrait
- **WHEN** une source a pour cible un chemin qui traverse une référence simple dont le type est une classe abstraite
- **THEN** la vérification échoue avec une erreur qui cite la référence et sa classe abstraite

#### Scenario: Cible à la racine
- **WHEN** une source a pour cible `/`
- **THEN** la vérification réussit : la source alimente toute l'application, à partir de la racine

### Requirement: Un fichier, une branche
Chaque source SHALL alimenter sa propre branche. Deux sources MUST NOT avoir le même identifiant, MUST NOT viser la même branche, et la cible de l'une MUST NOT être à l'intérieur de celle d'une autre ; la cible `/` exclut donc toute autre source. Une erreur cite les deux sources.

#### Scenario: Même branche
- **WHEN** deux sources ont pour cible `/stations`
- **THEN** la vérification échoue avec une erreur qui cite les deux sources

#### Scenario: Branches imbriquées
- **WHEN** une source a pour cible `/annuaire` et une autre `/annuaire/personnes`
- **THEN** la vérification échoue avec une erreur qui cite les deux sources

#### Scenario: Deux branches distinctes
- **WHEN** une source a pour cible `/stations` et une autre `/zones`
- **THEN** la vérification réussit

#### Scenario: Identifiant en double
- **WHEN** deux sources ont l'identifiant `personnes`
- **THEN** la vérification échoue avec une erreur qui cite `personnes`

### Requirement: Erreurs de vérification rassemblées
La vérification d'`app.json` contre le modèle SHALL signaler toutes les erreurs qu'elle trouve, et non seulement la première.

#### Scenario: Deux cibles fautives
- **WHEN** deux sources ont chacune une cible dont un segment est inconnu
- **THEN** la vérification échoue avec deux erreurs, une par source

### Requirement: Langues déclarées
La clé obligatoire `languages` de `labels` MUST être une liste non vide d'objets de clé obligatoire `code`, un code de langue, sans doublon. Sinon, la lecture échoue avec une erreur qui cite `languages`.

#### Scenario: Liste vide
- **WHEN** `app.json` déclare `"labels": { "languages": [] }`
- **THEN** la lecture échoue avec une erreur qui cite `languages`

#### Scenario: Langue en double
- **WHEN** `app.json` déclare `"labels": { "languages": [{ "code": "fr" }, { "code": "fr" }] }`
- **THEN** la lecture échoue avec une erreur qui cite `fr`

#### Scenario: Ancienne forme
- **WHEN** `app.json` déclare `languages` à côté de `labels`
- **THEN** la lecture échoue avec une erreur qui cite la clé `languages` et donne sa ligne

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
Le contenu de la fenêtre SHALL être un objet polymorphe dont `_type_` vaut `View`, `Split` ou `TabStack` (voir « Pile d'onglets »). Une vue a un identifiant (`id`), un poids optionnel (`weight`) et un widget (`widget`, objet polymorphe dont `_type_` vaut `Table`, `Empty`, `Form` ou `Tree`), qui porte ses données et ses canaux. Un split a un identifiant (`id`), une direction (`direction`), un poids optionnel (`weight`) et des enfants (`children`), chacun une vue, un split ou une pile d'onglets. Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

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

### Requirement: Données d'une vue vérifiées contre le modèle
Le chemin `data` du widget `Table` d'une vue SHALL suivre la forme d'une cible de source : `/r1/…/rn`, depuis la classe de la racine, ou depuis celle que déclare `from` (voir « Données d'une table depuis l'objet reçu »). Les références intermédiaires MUST être des contenances, simples ou multiples (voir « Listes rassemblées » de `table-view`), et la dernière MUST être une contenance multiple ; la classe affichée est son type. Une erreur cite la vue et le segment. Chaque vue table de la fenêtre, à toute profondeur dans les splits, SHALL être vérifiée.

#### Scenario: Données de l'annuaire
- **WHEN** le widget d'une vue table a pour données `/annuaire/personnes`
- **THEN** la vérification réussit, et la classe affichée est `Personne`

#### Scenario: Données qui ne sont pas une liste
- **WHEN** le widget d'une vue table a pour données `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite la vue et indique que `annuaire` n'est pas une liste

#### Scenario: Vue table dans un split imbriqué
- **WHEN** le widget d'une vue table `b`, enfant d'un split lui-même enfant du split de la fenêtre, a pour données `/annuaire/persones`
- **THEN** la vérification échoue avec une erreur qui cite la vue `b` et `persones`

#### Scenario: Liste à travers une autre
- **WHEN** le widget d'une vue table du réseau de stations météo a pour données `/stations/interventions`
- **THEN** la vérification réussit, et la classe affichée est `Intervention`

#### Scenario: Référence d'une sous-classe
- **WHEN** le même widget a pour données `/stations/equipements/mesures`, où `mesures` est une référence de `Capteur`, sous-classe d'`Equipement`
- **THEN** la vérification échoue avec une erreur qui cite la vue, `mesures` et `Equipement`

### Requirement: Présentations vérifiées contre le modèle
Chaque présentation SHALL désigner par `class` une classe du modèle, et une classe MUST NOT avoir deux présentations dans un même jeu (le jeu par défaut ou un jeu nommé). Son libellé (`label`), optionnel, désigne un attribut ou un gabarit. Sa `table`, optionnelle, a une liste de colonnes (`columns`) et un tri (`sort`, optionnel). Son formulaire (`form`), optionnel, a une grille (`columns`, optionnelle) et des éléments (`elements`). Son arbre (`tree`), optionnel, a des enfants (`children`). Son icône (`icon`), optionnelle, a une icône par défaut (`default`, optionnelle), des règles (`rules`, optionnelles) et des décorations (`decorations`, optionnelles). Une erreur cite la présentation et la classe.

#### Scenario: Classe inconnue
- **WHEN** une présentation désigne la classe `Persone`
- **THEN** la vérification échoue avec une erreur qui cite `Persone`

#### Scenario: Deux présentations pour une classe
- **WHEN** deux présentations désignent `Personne`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`

#### Scenario: Même classe dans deux jeux
- **WHEN** le jeu par défaut et le jeu nommé `compact` ont chacun une présentation de `Personne`
- **THEN** la vérification réussit

#### Scenario: Présentation avec formulaire seul
- **WHEN** la présentation de `Personne` déclare un formulaire, sans table
- **THEN** la vérification réussit

#### Scenario: Présentation avec arbre seul
- **WHEN** la présentation de `Racine` ne déclare que `"tree": { "children": [ { "path": "annuaire" } ] }`
- **THEN** la vérification réussit

#### Scenario: Présentation avec descripteurs seuls
- **WHEN** la présentation de `Personne` ne déclare que `"features": [ { "path": "nom", "editable": false } ]`
- **THEN** la vérification réussit

#### Scenario: Présentation avec icône seule
- **WHEN** la présentation de `Annuaire` ne déclare que `"icon": { "default": "annuaire" }`, et que `icons` déclare l'icône `annuaire`
- **THEN** la vérification réussit

### Requirement: Colonnes vérifiées contre le modèle
Une colonne SHALL désigner par `path` un attribut de la classe de la présentation, hérité compris, ou, si elle déclare `of`, une propriété d'un conteneur (voir « Colonne d'un conteneur vérifiée »), et peut donner une largeur en points (`width`, entre 20 et 2 000), un alignement (`align` : `left`, `center` ou `right`), un format (`format`), une unité et un nombre de décimales (`unit`, `decimals`, voir « Réglages d'un nombre vérifiés »), une icône (`icon`), le masquage de sa valeur (`hideValue`, voir « Icône d'une colonne vérifiée »), un style (`style`, voir `styles`) et son masquage au départ (`hidden`, faux par défaut). Une liste de colonnes MUST NOT être toute masquée. Une liste de colonnes MUST NOT désigner deux fois le même attribut, ni deux fois le même `path` du même `of`. Absente ou vide, les colonnes sont celles d'une classe sans section `table` (voir `table-view` et `form-contents`). Une erreur cite la classe et la colonne.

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

### Requirement: Tri initial vérifié
Chaque critère du `sort` d'une table SHALL désigner par `path`, et par `of` pour une colonne d'un conteneur, une colonne de cette table, ou, si elle ne déclare pas de colonne, un attribut de la classe, avec un sens (`order` : `asc`, par défaut, ou `desc`). Une colonne MUST NOT figurer deux fois dans le tri. Une erreur cite la classe et le chemin.

#### Scenario: Tri sur une colonne absente
- **WHEN** la table de `Personne` a les colonnes `nom` et `prenom`, et trie sur `date_naissance`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `date_naissance`

#### Scenario: Sens par défaut
- **WHEN** un critère de tri ne déclare pas de sens
- **THEN** il trie par ordre croissant

#### Scenario: Tri sans colonne déclarée
- **WHEN** la section table de `Personne` ne déclare qu'un tri sur `date_naissance`
- **THEN** la vérification réussit ; un tri sur `prenon` échouerait avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Tri sur un conteneur
- **WHEN** la table de `Intervention` a les colonnes `{ "of": "Station" }` et `date`, et trie par `{ "of": "Station" }` puis par `date`
- **THEN** la vérification réussit ; un tri par `{ "of": "Station", "path": "nom" }` échouerait avec une erreur qui cite `Intervention` et `Station.nom`

### Requirement: Données selon le widget
Les widgets `Table`, `Tree` et `Chart` MUST avoir un chemin de données (`data`), et les widgets `Empty` et `Form` MUST NOT en avoir. La vue MUST NOT avoir de clé `data` : ses données sont celles de son widget. Sinon, la lecture échoue avec une erreur qui cite `data`.

#### Scenario: Table sans données
- **WHEN** le widget table de la vue `personnes` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Arbre sans données
- **WHEN** le widget arbre de la vue `arbre` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Courbe sans données
- **WHEN** le widget courbe de la vue `courbe` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Vue vide avec des données
- **WHEN** le widget `Empty` de la vue `proprietes` a pour données `/annuaire/personnes`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Vue formulaire avec des données
- **WHEN** le widget formulaire de la vue `proprietes` a pour données `/annuaire/personnes`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Données sur la vue
- **WHEN** la vue `personnes` déclare `"data": "/annuaire/personnes"` à côté de son widget, comme au format 0.6
- **THEN** la lecture échoue avec une erreur qui cite `data`

### Requirement: Identifiants uniques dans la fenêtre
Les identifiants des vues, des splits et des piles d'onglets, à toute profondeur, SHALL former un seul espace de noms pour toutes les fenêtres de l'application : deux d'entre eux MUST NOT être égaux, même s'ils sont de genres différents. Sinon, la lecture échoue avec une erreur qui cite l'identifiant.

#### Scenario: Deux vues de même identifiant
- **WHEN** deux vues de la fenêtre ont l'identifiant `personnes`
- **THEN** la lecture échoue avec une erreur qui cite `personnes`

#### Scenario: Une vue et un split de même identifiant
- **WHEN** le split de la fenêtre et l'une de ses vues ont l'identifiant `principal`
- **THEN** la lecture échoue avec une erreur qui cite `principal`

#### Scenario: Deux fenêtres
- **WHEN** la fenêtre principale a une vue `personnes`, et une fenêtre secondaire une vue de même identifiant
- **THEN** la vérification échoue avec une erreur qui cite `personnes`

### Requirement: Classe d'une vue formulaire vérifiée
La classe (`class`) d'un widget `Form` SHALL être facultative : sans elle, la vue montre le formulaire de la classe de l'objet reçu. Quand elle est déclarée, elle MUST être une classe du modèle, abstraite ou non ; une classe inconnue fait échouer la vérification, avec une erreur qui cite la vue et la classe.

#### Scenario: Formulaire sans classe
- **WHEN** le widget d'une vue `proprietes` est `{ "_type_": "Form" }`
- **THEN** la lecture réussit, et la vue `proprietes` est une vue formulaire sans classe déclarée

#### Scenario: Classe inconnue
- **WHEN** le widget formulaire de la vue `proprietes` déclare la classe `Persone`
- **THEN** la vérification échoue avec une erreur qui cite `proprietes` et `Persone`

### Requirement: Éléments d'un formulaire
Les éléments d'un formulaire, d'un groupe ou d'un onglet (`elements`) SHALL être des objets polymorphes dont `_type_` vaut `Field` (un champ), `Group` (un groupe), `Separator` (un séparateur), `Text` (un texte fixe) ou `Tabs` (des onglets). Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Formulaire de l'annuaire
- **WHEN** le système lit la présentation de `Personne` de `test-data/annuaire/app.json`
- **THEN** son formulaire a pour éléments un groupe de clé `personne-identite` avec trois champs, cinq champs, un séparateur et un champ `notes`

#### Scenario: Élément inconnu
- **WHEN** un élément de formulaire a pour `_type_` `Button`
- **THEN** la lecture échoue avec une erreur qui cite `Button`

### Requirement: Clés d'un champ
Un champ SHALL avoir un attribut (`path`) et, optionnels, un widget (`widget`), une clé de libellé (`label`), la cellule de son libellé (`labelCell`) et celle de son widget (`cell`).

#### Scenario: Champ sans attribut
- **WHEN** un élément `Field` n'a pas de clé `path`
- **THEN** la lecture échoue avec une erreur qui cite `path`

#### Scenario: Champ minimal
- **WHEN** un élément vaut `{ "_type_": "Field", "path": "nom" }`
- **THEN** la lecture réussit, et le champ n'a ni widget, ni clé de libellé, ni cellule déclarés

### Requirement: Clés d'un groupe, d'un séparateur et d'un texte
Un groupe SHALL avoir, optionnels, une clé de titre (`label`), une grille (`columns`), des éléments (`elements`, aucun par défaut) et une cellule (`cell`). Un séparateur SHALL avoir une cellule optionnelle (`cell`). Un texte fixe SHALL avoir une clé de libellé (`label`) et une cellule optionnelle (`cell`).

#### Scenario: Groupe imbriqué
- **WHEN** un groupe a pour éléments un champ et un autre groupe, qui contient lui-même un champ
- **THEN** la lecture réussit, avec les deux groupes et leurs champs

#### Scenario: Texte sans clé
- **WHEN** un élément `Text` n'a pas de clé `label`
- **THEN** la lecture échoue avec une erreur qui cite `label`

### Requirement: Grille d'un formulaire
La grille d'un formulaire, d'un groupe ou d'un onglet (`columns`) SHALL être une liste de colonnes, chacune avec un poids optionnel (`grow`), un nombre fini positif ou nul. Sans `columns`, ou avec une liste vide, la grille SHALL avoir deux colonnes : la première sans poids, la seconde de poids 1. Une cellule (`labelCell`, `cell`) a une étendue optionnelle (`span`) et une demande de nouvelle ligne optionnelle (`newRow`, faux par défaut).

#### Scenario: Grille par défaut
- **WHEN** un formulaire ne déclare pas de `columns`
- **THEN** sa grille a deux colonnes, de poids 0 et 1

#### Scenario: Grille vide
- **WHEN** un formulaire déclare `"columns": []`
- **THEN** la vérification réussit, et sa grille est la grille par défaut, de poids 0 et 1

#### Scenario: Poids négatif
- **WHEN** une colonne de la grille d'un groupe déclare `"grow": -1`
- **THEN** la vérification échoue avec une erreur qui cite `grow`

### Requirement: Étendue d'une cellule vérifiée
L'étendue d'une cellule MUST être au moins 1 et au plus le nombre de colonnes de la grille qui la contient. Sinon, la vérification échoue avec une erreur qui cite l'étendue et le nombre de colonnes.

#### Scenario: Étendue trop grande
- **WHEN** dans un formulaire de deux colonnes, la cellule du widget d'un champ déclare `"span": 3`
- **THEN** la vérification échoue avec une erreur qui cite 3 et 2

#### Scenario: Étendue nulle
- **WHEN** la cellule d'un séparateur déclare `"span": 0`
- **THEN** la vérification échoue avec une erreur qui cite `span`

### Requirement: Champs vérifiés contre le modèle
Le `path` d'un champ SHALL désigner, dans la classe de la présentation, héritées comprises, un attribut, une référence non contenante (voir `object-references`) ou une référence de contenance, dont le champ montre le contenu (voir `form-contents`). Un même attribut ou une même référence MAY figurer dans plusieurs champs d'un formulaire. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Attribut inconnu
- **WHEN** un champ du formulaire de `Personne` a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `prenon`

#### Scenario: Attribut montré deux fois
- **WHEN** le formulaire de `Personne` a deux champs de chemin `nom`, l'un hors de tout groupe, l'autre dans un groupe
- **THEN** la vérification réussit

#### Scenario: Champ d'une référence de contenance
- **WHEN** la présentation de `Annuaire` déclare un formulaire dont le seul élément est `{ "_type_": "Field", "path": "personnes" }`
- **THEN** la vérification réussit, et le champ montre le contenu de la référence de contenance `personnes`

### Requirement: Widgets d'un champ
Le widget d'un champ SHALL être un objet polymorphe dont `_type_` vaut `TextField`, `TextArea`, `NumberField`, `CheckBox`, `ComboBox`, `RadioGroup`, `DateField`, `DateTimeField`, `ColorField`, `UnitField`, ou, pour un contenu, `ContentTable` ou `ContentColumns`. `TextArea` accepte un nombre de lignes (`rows`, de 1 à 50, 4 par défaut), `DateField` et `DateTimeField` un motif de date (`format`), vérifié comme celui d'une colonne de même type (voir `value-formats`). `NumberField` accepte une unité (`unit`), un nombre de décimales (`decimals`) et la place de l'unité (`unitPlace` : `label`, par défaut, `after` ou `list`) (voir « Réglages d'un nombre vérifiés »). Un `_type_` inconnu MUST être refusé.

#### Scenario: Zone de texte
- **WHEN** le champ `notes` a pour widget `{ "_type_": "TextArea", "rows": 6 }`
- **THEN** la lecture réussit, et la zone de texte a six lignes

#### Scenario: Nombre de lignes hors limites
- **WHEN** un widget `TextArea` déclare `"rows": 0`
- **THEN** la vérification échoue avec une erreur qui cite `rows` et 0

#### Scenario: Motif de date invalide
- **WHEN** le widget `DateField` du champ `date_naissance` déclare le format `dd/QQ/yyyy`
- **THEN** la vérification échoue avec une erreur qui cite `date_naissance` et `dd/QQ/yyyy`

#### Scenario: Heure dans un champ de date
- **WHEN** le widget `DateField` du champ `date_naissance` déclare le format `dd/MM/yyyy HH:mm`
- **THEN** la vérification échoue avec une erreur qui cite `date_naissance`

#### Scenario: Champ de couleur
- **WHEN** le champ `teinte`, de type `String`, a pour widget `{ "_type_": "ColorField" }`
- **THEN** la lecture réussit, et le champ est un champ de couleur

#### Scenario: Champ d'unité
- **WHEN** le champ `unite`, de type `String`, a pour widget `{ "_type_": "UnitField" }`
- **THEN** la lecture réussit

### Requirement: Widget compatible avec son attribut
Le widget d'un champ MUST convenir au type de son attribut : `TextField`, `TextArea`, `ColorField` et `UnitField` pour un texte, `NumberField` pour un entier ou un décimal, `CheckBox` pour un booléen, `ComboBox` et `RadioGroup` pour un énuméré, `DateField` pour une date, `DateTimeField` pour une date-heure. Pour un attribut à plusieurs valeurs, seul `TextField` convient, quel que soit le type. Sinon, la vérification échoue avec une erreur qui cite le chemin, le widget et le type.

#### Scenario: Case pour un texte
- **WHEN** le champ `nom`, de type `String`, a pour widget `CheckBox`
- **THEN** la vérification échoue avec une erreur qui cite `nom`, `CheckBox` et `String`

#### Scenario: Boutons radio pour un énuméré
- **WHEN** le champ `situation`, de type `SituationFamiliale`, a pour widget `RadioGroup`
- **THEN** la vérification réussit

#### Scenario: Couleur pour un entier
- **WHEN** le champ `nombre_enfants`, de type `Int`, a pour widget `ColorField`
- **THEN** la vérification échoue avec une erreur qui cite `nombre_enfants`, `ColorField` et `Int`

#### Scenario: Liste de nombres
- **WHEN** le champ `seuils`, une liste de `Float`, a pour widget `TextField`, puis `NumberField`
- **THEN** la première vérification réussit, la seconde échoue avec une erreur qui cite `seuils` et `NumberField`

### Requirement: Erreurs d'un formulaire situées
Une erreur d'un formulaire SHALL citer la classe de la présentation et la position de l'élément fautif dans le formulaire, par les indices de ses éléments à partir de 0 (`form.elements[0].elements[2]`). Toutes les erreurs d'un formulaire SHALL être signalées, et non seulement la première.

#### Scenario: Erreur dans un groupe
- **WHEN** le troisième champ du premier élément du formulaire de `Personne`, un groupe, a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `form.elements[0].elements[2]` et `prenon`

#### Scenario: Deux erreurs
- **WHEN** le formulaire de `Personne` a un champ de chemin inconnu et un séparateur d'étendue 5 dans une grille de deux colonnes
- **THEN** la vérification échoue avec deux erreurs

### Requirement: Canaux déclarés
`app.json` SHALL pouvoir déclarer les canaux de l'application dans `channels`, une liste optionnelle d'objets qui ont chacun un identifiant (`id`). Deux canaux MUST NOT avoir le même identifiant : sinon, la lecture échoue avec une erreur qui cite l'identifiant. Les identifiants des canaux ne se confondent pas avec ceux des vues et des splits.

#### Scenario: Canal de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
- **THEN** il obtient un seul canal, `personne`

#### Scenario: Canal en double
- **WHEN** `channels` contient deux fois le canal `personne`
- **THEN** la lecture échoue avec une erreur qui cite `personne`

#### Scenario: Canal du nom d'une vue
- **WHEN** `channels` contient le canal `personnes`, du même nom que la vue table de l'annuaire
- **THEN** la lecture réussit

### Requirement: Canaux d'un widget
Le widget d'une vue SHALL pouvoir déclarer un canal d'envoi (`send`), le nom d'un canal, et des canaux de réception (`receive`), une liste de noms de canaux. Chaque nom MUST désigner un canal de `channels`, et un canal MUST NOT figurer deux fois dans `receive`. Sinon, la lecture échoue avec une erreur qui cite la vue et le canal. Un widget SHALL pouvoir recevoir le canal sur lequel il envoie.

#### Scenario: Canal inconnu
- **WHEN** le widget table de la vue `personnes` déclare `"send": "persone"`, et que `channels` ne contient que `personne`
- **THEN** la lecture échoue avec une erreur qui cite `personnes` et `persone`

#### Scenario: Canal reçu deux fois
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"receive": ["personne", "personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `proprietes` et `personne`

#### Scenario: Canaux lus
- **WHEN** `channels` contient `c1` et `c2`, et que le widget table d'une vue `t` déclare `"send": "c1"` et `"receive": ["c1", "c2"]`
- **THEN** la lecture réussit, et le widget de `t` envoie sur `c1` et reçoit `c1` puis `c2`

#### Scenario: Widget sans canal
- **WHEN** le widget table d'une vue ne déclare ni `send` ni `receive`
- **THEN** la lecture réussit, et le widget n'a ni canal d'envoi ni canal de réception

### Requirement: Envoi et réception selon le widget
Les widgets `Table`, `Tree` et `Form` SHALL accepter `send` et `receive`. Une table et un arbre envoient leur sélection à chaque changement ; un formulaire envoie l'objet d'une ligne que l'on ouvre dans une table qui déclare `openRows` (voir « Objet d'une ligne ouvert » de `form-contents`). Le widget `Empty` MUST NOT avoir de `send` ni de `receive`. La vue MUST NOT avoir de clé `send` ni `receive` : ses canaux sont ceux de son widget. Sinon, la lecture échoue avec une erreur qui cite la clé.

#### Scenario: Formulaire qui envoie
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"send": "personne"`
- **THEN** la lecture réussit, et le widget de `proprietes` envoie sur `personne`

#### Scenario: Widget vide qui reçoit
- **WHEN** le widget `Empty` d'une vue déclare `"receive": ["personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `receive`

#### Scenario: Canal déclaré sur la vue
- **WHEN** la vue `personnes` déclare `"send": "personne"` à côté de son widget, et non dans son widget
- **THEN** la lecture échoue avec une erreur qui cite `send`

#### Scenario: Arbre qui envoie et reçoit
- **WHEN** le widget arbre de la vue `arbre` déclare `"send": "personne"` et `"receive": ["personne"]`
- **THEN** la lecture réussit, et le widget de `arbre` envoie sur `personne` et le reçoit

### Requirement: Canaux inutilisés signalés
Au lancement, un canal reçu par au moins un widget, mais sur lequel aucun widget n'envoie, SHALL produire un avertissement qui cite le canal. Un canal déclaré qu'aucun widget n'envoie ni ne reçoit SHALL produire lui aussi un avertissement qui le cite. Ces avertissements MUST NOT empêcher l'ouverture.

#### Scenario: Canal sans émetteur
- **WHEN** le widget de la vue `proprietes` reçoit le canal `personne`, et qu'aucun widget n'envoie sur ce canal
- **THEN** l'application s'ouvre, avec un avertissement qui cite `personne`

#### Scenario: Canal inutilisé
- **WHEN** `channels` contient le canal `station`, qu'aucun widget n'envoie ni ne reçoit
- **THEN** l'application s'ouvre, avec un avertissement qui cite `station`

#### Scenario: Canal sans récepteur
- **WHEN** le widget de la vue `personnes` envoie sur le canal `personne`, et qu'aucun widget ne le reçoit
- **THEN** l'application s'ouvre, sans avertissement sur ce canal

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

### Requirement: Enfants d'un arbre vérifiés
L'arbre (`tree`) d'une présentation SHALL avoir une liste d'enfants (`children`), facultative, vide par défaut, d'objets qui désignent chacun un chemin (`path`) : des noms de références de la classe, héritées comprises, séparés par des points, chacun vérifié contre la classe cible du précédent, tous simples sauf le dernier. Un même chemin MUST NOT figurer deux fois. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Référence inconnue
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "path": "personne" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personne`

#### Scenario: Attribut cité comme enfant
- **WHEN** la présentation de `Personne` déclare l'enfant `{ "path": "nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Référence en double
- **WHEN** la présentation de `Annuaire` déclare deux fois l'enfant `{ "path": "personnes" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personnes`

#### Scenario: Aucun enfant
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`
- **THEN** la vérification réussit

#### Scenario: Liste avant le dernier maillon
- **WHEN** la présentation de `Racine` déclare l'enfant `{ "path": "annuaire.personnes.nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Racine` et le chemin

#### Scenario: Ancienne clé
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "reference": "personnes" }`, comme au format 0.20
- **THEN** la lecture échoue avec une erreur qui cite `reference`

### Requirement: Données d'un arbre vérifiées contre le modèle
Le chemin `data` du widget `Tree` d'une vue SHALL être `/`, la racine, ou un chemin `/r1/…/rn` de noms de références de contenance depuis la classe de la racine, toutes simples : l'objet de départ est celui de la dernière. Un segment inconnu, ou une référence multiple, fait échouer la vérification, avec une erreur qui cite la vue et le segment. Chaque vue arbre de la fenêtre, à toute profondeur dans les splits, SHALL être vérifiée.

#### Scenario: Départ à la racine
- **WHEN** le widget d'une vue arbre a pour données `/`
- **THEN** la vérification réussit, et l'objet de départ est la racine

#### Scenario: Départ sur l'annuaire
- **WHEN** le widget d'une vue arbre a pour données `/annuaire`
- **THEN** la vérification réussit, et l'objet de départ est l'annuaire

#### Scenario: Départ sur une liste
- **WHEN** le widget de la vue arbre `arbre` a pour données `/annuaire/personnes`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et indique que `personnes` est une liste

#### Scenario: Segment inconnu
- **WHEN** le widget de la vue arbre `arbre` a pour données `/anuaire`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `anuaire`

### Requirement: Niveaux dépliés d'un arbre vérifiés
Le nombre de niveaux dépliés à l'ouverture (`expandLevels`) du widget `Tree` SHALL être facultatif, 1 par défaut, et MUST être un entier de 0 à 10. Sinon, la vérification échoue avec une erreur qui cite la vue, `expandLevels` et la valeur.

#### Scenario: Trop de niveaux
- **WHEN** le widget de la vue arbre `arbre` déclare `"expandLevels": 11`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`, `expandLevels` et 11

#### Scenario: Valeur par défaut
- **WHEN** le widget de la vue arbre `arbre` ne déclare pas `expandLevels`
- **THEN** la lecture réussit, et l'arbre a un niveau déplié à l'ouverture

### Requirement: Actions déclarées
`app.json` SHALL avoir une clé obligatoire `actions`, un objet dont la liste facultative `items` déclare les actions, chacune polymorphe par `_type_` (`Create`, `Delete`, `NewSource`, `OpenSource`, `ReloadSource`, `SaveSource`, `SaveSourceAs`, `SaveAll`, `Quit`, `ToggleDesign`, `SyncLabels`, `SyncPresentations`, `ImportModel`, `ExportCsv`, `ExportJson`, `ExportXml` ou `OpenWindow`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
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

### Requirement: Clés d'une action
Une action `Create` SHALL avoir les clés obligatoires `label`, `owner` (une classe) et `reference` (une référence de cette classe), et la clé facultative `class`. Une action `Delete` SHALL avoir la clé obligatoire `label` et la clé facultative `class`. Une action `SaveAll` ou `Quit` SHALL avoir pour seules clés facultatives `label` et `shortcut`. Toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite.

#### Scenario: Création sans référence
- **WHEN** l'action `ajouter-personne` n'a pas de clé `reference`
- **THEN** la lecture échoue avec une erreur qui cite `reference`

#### Scenario: Référence sur une suppression
- **WHEN** l'action `supprimer-personne` déclare `"reference": "personnes"`
- **THEN** la lecture échoue avec une erreur qui cite `reference`

#### Scenario: Enregistrer sans libellé
- **WHEN** une action déclare `{ "_type_": "SaveAll", "id": "enregistrer" }`
- **THEN** la vérification réussit, et le libellé de l'action est le texte d'Ortelia `Enregistrer` (voir `ui-texts`)

#### Scenario: Classe sur Quitter
- **WHEN** une action `Quit` déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Création vérifiée contre le modèle
Pour une action `Create`, `owner` MUST désigner une classe du modèle, et `reference` une référence de contenance de cette classe, héritée comprise. `class`, si elle est donnée, MUST désigner une classe concrète, cible de la référence ou sous-classe de cette cible ; sans `class`, la cible MUST être concrète, et c'est la classe créée. Sinon, la vérification échoue avec une erreur qui cite l'action et le nom fautif.

#### Scenario: Classe propriétaire inconnue
- **WHEN** l'action `ajouter-personne` déclare `"owner": "Anuaire"`
- **THEN** la vérification échoue avec une erreur qui cite `ajouter-personne` et `Anuaire`

#### Scenario: Attribut cité comme référence
- **WHEN** une action `Create` d'identifiant `a` déclare `"owner": "Personne"` et `"reference": "nom"`
- **THEN** la vérification échoue avec une erreur qui cite `a` et `nom`

#### Scenario: Classe incompatible
- **WHEN** l'action `ajouter-personne` déclare `"class": "Annuaire"`
- **THEN** la vérification échoue avec une erreur qui cite `ajouter-personne` et `Annuaire`

#### Scenario: Classe créée déduite
- **WHEN** l'action `ajouter-personne` ne déclare pas `class`
- **THEN** la vérification réussit, et l'action crée une `Personne`

#### Scenario: Cible abstraite sans classe
- **WHEN** avec le modèle `test-data/reseau-meteo/reseau.model.json`, une action `Create` d'identifiant `a` déclare `"owner": "Station"` et `"reference": "equipements"`, dont la cible `Equipement` est abstraite, sans déclarer `class`
- **THEN** la vérification échoue avec une erreur qui cite `a` et `Equipement`

#### Scenario: Classe abstraite
- **WHEN** avec le même modèle, la même action déclare `"class": "Capteur"`, classe abstraite
- **THEN** la vérification échoue avec une erreur qui cite `a` et `Capteur`

### Requirement: Suppression vérifiée contre le modèle
Pour une action `Delete`, `class`, si elle est donnée, MUST désigner une classe du modèle. Sinon, la vérification échoue avec une erreur qui cite l'action et la classe.

#### Scenario: Classe inconnue
- **WHEN** l'action `supprimer-personne` déclare `"class": "Personnne"`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne` et `Personnne`

### Requirement: Actions d'un widget
Le widget `Table` SHALL accepter `toolbar` et `contextMenu`, et le widget `Tree` `contextMenu`, des listes d'entrées de menu (voir « Entrées de menu »). Les widgets `Form` et `Empty`, et la vue, MUST NOT avoir ces clés : sinon, la lecture échoue avec une erreur qui cite la clé. Chaque entrée `Item` MUST désigner une action de `actions`, et une action MUST NOT être citée deux fois dans une même liste d'entrées : sinon, la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Action inconnue
- **WHEN** le widget table de la vue `personnes` déclare `"toolbar": [{ "_type_": "Item", "action": "ajouter-personnes" }]`, et que `actions` ne contient pas cette action
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `ajouter-personnes`

#### Scenario: Action citée deux fois
- **WHEN** le menu contextuel du widget arbre de la vue `arbre` cite deux fois l'action `supprimer-personne` au même niveau
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `supprimer-personne`

#### Scenario: Même action dans deux sous-menus
- **WHEN** le menu contextuel de l'arbre cite l'action `supprimer-personne` au premier niveau et dans un sous-menu
- **THEN** la vérification réussit

#### Scenario: Bandeau d'un arbre
- **WHEN** le widget arbre de la vue `arbre` déclare `toolbar`
- **THEN** la lecture échoue avec une erreur qui cite `toolbar`

#### Scenario: Menu d'un formulaire
- **WHEN** le widget formulaire de la vue `proprietes` déclare `contextMenu`
- **THEN** la lecture échoue avec une erreur qui cite `contextMenu`

#### Scenario: Ancienne forme
- **WHEN** le widget table de la vue `personnes` déclare `"toolbar": ["ajouter-personne"]`
- **THEN** la lecture échoue

#### Scenario: Même action dans le bandeau et le menu
- **WHEN** le widget table de la vue `personnes` cite `ajouter-personne` dans `toolbar` et dans `contextMenu`
- **THEN** la vérification réussit

### Requirement: Actions d'une table vérifiées
Une action citée par une table MUST pouvoir s'appliquer à sa liste : pour un `Create`, la dernière référence du chemin `data` de la table MUST être sa `reference`, et l'objet qui tient la liste de la classe `owner` ou d'une de ses sous-classes ; pour un `Delete` qui déclare `class`, cette classe et celle de la liste MUST être l'une la sous-classe de l'autre. Sinon, la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Création dans une autre référence
- **WHEN** une action `Create` d'identifiant `a`, de `owner` `Racine` et de `reference` `annuaire`, est citée par le bandeau de la table `personnes`
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `a`

#### Scenario: Suppression d'une autre classe
- **WHEN** une action `Delete` d'identifiant `d`, de `class` `Annuaire`, est citée par le menu contextuel de la table `personnes`
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `d`

### Requirement: Actions d'un arbre vérifiées
Une action `Create` citée par un arbre MUST créer dans une référence que l'arbre montre comme enfants de la classe `owner` : une référence déclarée par l'arbre (`tree`) de la classe la plus proche de `owner`, elle-même puis ses classes mères, qui déclare un arbre (voir `class-presentations`), ou, sans déclaration, une référence de contenance de `owner`. Sinon, l'objet créé serait invisible dans l'arbre, et la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Référence que l'arbre ne montre pas
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`, et que le menu contextuel de l'arbre `arbre` propose `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `ajouter-personne`

#### Scenario: Référence montrée
- **WHEN** le système lit `test-data/annuaire/app.json`, dont la présentation de `Annuaire` montre la référence `personnes` dans l'arbre
- **THEN** la vérification réussit

#### Scenario: Arbre déclaré par la classe mère
- **WHEN** dans un modèle où `Annuaire` hérite de `Conteneur`, la présentation de `Annuaire` ne déclare qu'une table, celle de `Conteneur` déclare l'arbre `"tree": { "children": [] }`, et le menu contextuel de l'arbre `arbre` propose `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `ajouter-personne`

### Requirement: Raccourcis vérifiés
Le raccourci d'une action SHALL s'écrire avec, dans cet ordre et facultatifs, les modificateurs `Ctrl`, `Shift` et `Alt`, puis une touche : une lettre de `A` à `Z`, un chiffre, `F1` à `F12`, `Delete` ou `Insert`, le tout séparé par `+`. Un autre texte fait échouer la vérification avec une erreur qui cite l'action et le texte. Aucun raccourci n'est réservé par Ortelia.

#### Scenario: Raccourcis de l'annuaire
- **WHEN** le système lit `test-data/annuaire/app.json`
- **THEN** la vérification réussit, avec `Ctrl+N` pour `ajouter-personne` et `Delete` pour `supprimer-personne`

#### Scenario: Touche inconnue
- **WHEN** l'action `supprimer-personne` déclare `"shortcut": "Suppr"`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne` et `Suppr`

#### Scenario: Modificateurs dans le désordre
- **WHEN** l'action `ajouter-personne` déclare `"shortcut": "Shift+Ctrl+N"`
- **THEN** la vérification échoue avec une erreur qui cite `ajouter-personne` et `Shift+Ctrl+N`

#### Scenario: Raccourci d'Ortelia
- **WHEN** une application déclare `window.menu`, sans action `SaveAll`, et `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification réussit

### Requirement: Raccourci unique dans un widget
Deux actions proposées par un même widget, dans les entrées de son bandeau ou de son menu contextuel, sous-menus compris, MUST NOT avoir le même raccourci. Sinon, la vérification échoue avec une erreur qui cite la vue et le raccourci.

#### Scenario: Même raccourci
- **WHEN** les actions `ajouter-personne` et `supprimer-personne` déclarent toutes deux `"shortcut": "Delete"`, et que la table `personnes` les propose
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `Delete`

#### Scenario: Même raccourci dans un sous-menu
- **WHEN** les mêmes actions ont le même raccourci, et que la table `personnes` propose `supprimer-personne` dans un sous-menu de son menu contextuel
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `Delete`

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

### Requirement: Descripteurs de propriété vérifiés
Chaque entrée de `features` SHALL avoir une propriété (`path`) et, optionnels, une modifiabilité (`editable`, vrai par défaut), une suppression permise (`removable`, voir « Liste dont les objets ne se suppriment pas »), des valeurs (`values`), chacune une valeur (`value`) et une clé de texte (`label`), un sélecteur (`chooser`) et un créateur (`creator`). Le `path` MUST désigner un attribut de la classe, hérité compris, ou une référence citée avec `chooser`, `creator` ou `removable`, une seule fois. Des `values` MUST être celles d'un entier, d'un décimal, d'une date ou d'une date-heure. Une erreur cite la classe et le chemin.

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

#### Scenario: Référence avec un sélecteur
- **WHEN** dans l'éditeur, la présentation de `Class` déclare `{ "path": "superClass", "chooser": "classe" }`
- **THEN** la vérification réussit

#### Scenario: Référence avec un créateur
- **WHEN** dans l'application de design, la présentation de `Create` décrit `{ "path": "label", "creator": "nouveau-texte" }`
- **THEN** la vérification réussit

#### Scenario: Référence non modifiable
- **WHEN** la présentation de `Class` déclare `{ "path": "superClass", "editable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Class` et `superClass`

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

### Requirement: Section `icon` vérifiée
Dans la section `icon` d'une présentation, l'icône par défaut, l'icône de chaque règle et l'icône de chaque décoration MUST désigner une icône de `icons`. Chaque règle a une condition (`when`) et une icône (`icon`) ; chaque décoration a une condition (`when`), une icône (`icon`) et un coin (`corner`, optionnel), dont les seules valeurs sont `topLeft`, `topRight`, `bottomLeft` et `bottomRight`. Les conditions sont vérifiées contre la classe de la présentation (voir `conditions`). Une section `icon` vide (ni image, ni défaut, ni règle, ni décoration) MUST être refusée. Une erreur cite la classe.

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

### Requirement: Source en lecture seule déclarée
Le système SHALL accepter dans une source la clé facultative `readOnly`, un booléen, `false` par défaut (voir `read-only-sources`).

#### Scenario: Sources de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la source `modele` n'est pas en lecture seule, et la source `types-de-base` l'est

#### Scenario: Valeur qui n'est pas un booléen
- **WHEN** une source déclare `"readOnly": "oui"`
- **THEN** la lecture de `app.json` échoue avec une erreur qui indique qu'un booléen était attendu, avec la ligne et la colonne

### Requirement: Référence non contenante montrée par une présentation
Là où la configuration désigne un attribut à montrer, elle SHALL accepter aussi une référence non contenante de la classe, héritée comprise, simple ou multiple : le `path` d'un libellé, un attribut cité par un gabarit de libellé, le `path` d'une colonne et celui d'un champ, et le `path` d'une condition `IsSet`. Le champ d'une référence non contenante simple MUST avoir le widget `ComboBox` (une liste des cibles, par défaut) ou `TextField` (un texte non modifiable) ; celui d'une référence multiple MUST avoir le widget `TextField`, déclaré ou par défaut. Un autre widget fait échouer la vérification, avec une erreur qui cite le chemin et le widget. Un descripteur de propriété (`features`) MUST NOT déclarer `editable` ni `values` pour une référence.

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

### Requirement: Contenance exigée
Là où la configuration désigne une branche de l'arbre des objets, une référence non contenante MUST être refusée, avec une erreur qui cite la référence et indique qu'elle ne contient pas ses objets : un segment de la cible d'une source, des données d'une vue ou de la source d'un sélecteur, un enfant de l'arbre d'une vue de la fenêtre, et la référence d'une action `Create`. Le `path` d'une condition `Compare` MUST désigner un attribut, non une référence.

#### Scenario: Cible qui traverse une référence non contenante
- **WHEN** dans une application du métamodèle de racine `Class`, une source a pour cible `/superClass`
- **THEN** la vérification échoue avec une erreur qui cite `superClass` et indique qu'elle ne contient pas ses objets

#### Scenario: Enfant d'arbre non contenant
- **WHEN** la présentation de `Attribute` du jeu par défaut, qu'utilise une vue arbre de la fenêtre, déclare l'enfant d'arbre `{ "path": "type" }`
- **THEN** la vérification échoue avec une erreur qui cite `Attribute` et `type`

#### Scenario: Enfant non contenant dans un jeu de choix
- **WHEN** seule la présentation de `Attribute` du jeu `choix-propriete`, qu'aucune vue arbre n'utilise, déclare l'enfant d'arbre `{ "path": "type" }`
- **THEN** la vérification réussit

#### Scenario: Comparaison d'une référence
- **WHEN** une condition de la présentation de `Class` compare `superClass` par `EQ` à `Feature`
- **THEN** la vérification échoue avec une erreur qui cite `superClass`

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

### Requirement: Barre de menus déclarée
`window.menu`, facultatif, SHALL être une liste d'entrées dont chacune est un `Menu` ; vide, elle vaut une clé absente (voir `menus`, « Barre de menus par défaut »). Elle MUST NOT citer, à aucun niveau, une action qui demande la sélection d'un widget : `Create`, `Delete`, `ImportModel`, ou une action de source sans clé `source`. Une action qu'elle cite MUST être déclarée. Sinon, la vérification échoue avec une erreur qui cite la barre de menus et l'entrée ou l'action fautive.

#### Scenario: Barre de l'éditeur de modèles
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la vérification réussit, avec les menus `menu-fichier` puis `menu-affichage`

#### Scenario: Barre vide
- **WHEN** l'annuaire déclare `"menu": []` et le raccourci `Ctrl+S` pour l'action `ajouter-personne`
- **THEN** la vérification échoue comme sans `window.menu`, avec une erreur qui cite `Ctrl+S`

#### Scenario: Entrée hors d'un menu
- **WHEN** `window.menu` contient directement une entrée `Item` de l'action `quitter`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus

#### Scenario: Suppression dans la barre
- **WHEN** un menu de `window.menu` cite l'action `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `supprimer-personne`

#### Scenario: Action de source sans source dans la barre
- **WHEN** un menu de `window.menu` cite l'action `recharger`, de genre `ReloadSource`, sans clé `source`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `recharger`

#### Scenario: Création d'un modèle dans la barre
- **WHEN** un menu de `window.menu` cite l'action `importer-modele`, de genre `ImportModel`
- **THEN** la vérification échoue avec une erreur qui cite la barre de menus et `importer-modele`

### Requirement: Raccourci d'une action de la fenêtre unique
Le raccourci d'une action de la fenêtre (`SaveAll`, `Quit`, `ToggleDesign`, `OpenWindow`, ou une action de source qui nomme sa source) MUST NOT être aussi celui d'une autre action, quelle qu'elle soit. Sans `window.menu`, la barre par défaut compte comme une action `SaveAll` de raccourci `Ctrl+S` et une action `ToggleDesign` de raccourci `Ctrl+Shift+D`. Sinon, la vérification échoue avec une erreur qui cite le raccourci et les actions qui le partagent.

#### Scenario: Ctrl+S pris deux fois
- **WHEN** l'action `enregistrer`, de genre `SaveAll`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+S"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S`, `enregistrer` et `ajouter-personne`

#### Scenario: Ctrl+S avec la barre par défaut
- **WHEN** l'annuaire, sans `window.menu`, déclare `"shortcut": "Ctrl+S"` pour l'action `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+S` et `ajouter-personne`

#### Scenario: Ctrl+N de Nouveau modèle
- **WHEN** l'éditeur d'essai déclare aussi `"shortcut": "Ctrl+N"` pour l'action `nouvelle-classe`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+N`, `nouveau-modele` et `nouvelle-classe`

#### Scenario: Raccourci d'une ouverture
- **WHEN** l'action `ouvrir-fiches`, de genre `OpenWindow`, et l'action `ajouter-personne` déclarent toutes deux `"shortcut": "Ctrl+N"`
- **THEN** la vérification échoue avec une erreur qui cite `Ctrl+N`, `ouvrir-fiches` et `ajouter-personne`

### Requirement: Genre d'une source
Une source SHALL déclarer son genre par `_type_` : `File` ou `ModelImports`. Une source `File` SHALL avoir les clés obligatoires `id`, `format` et `target`, et les clés facultatives `file`, `label` et `readOnly`. Une source `ModelImports` SHALL avoir les clés obligatoires `id`, `of` et `target`, et la clé facultative `label` ; elle n'a ni `file`, ni `format`, ni `readOnly` (elle est toujours en lecture seule). Un autre genre, une clé manquante ou une clé en trop MUST être refusé par la lecture, avec une erreur qui le cite.

#### Scenario: Source sans genre
- **WHEN** une source n'a pas de clé `_type_`
- **THEN** la lecture échoue avec une erreur qui cite `_type_`

#### Scenario: Genre inconnu
- **WHEN** une source déclare `"_type_": "Rest"`
- **THEN** la lecture échoue avec une erreur qui cite `Rest`

#### Scenario: Fichier d'une source des modèles importés
- **WHEN** une source `ModelImports` déclare `"file": "a.model.json"`
- **THEN** la lecture échoue avec une erreur qui cite `file`

### Requirement: Libellé d'une source
La clé `label` d'une source, si elle est déclarée, SHALL être la clé d'un texte, rendu dans la langue courante comme le libellé d'une action (voir `labels`). Sans `label`, la source est nommée par son identifiant.

#### Scenario: Libellé de la source de l'éditeur
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** la source `modele` a pour libellé `source-modele`

### Requirement: Source d'une action vérifiée
La clé `source` d'une action de source MUST désigner une source `File` de `sources`. Sinon, la vérification échoue avec une erreur qui cite l'action et la source.

#### Scenario: Source inconnue
- **WHEN** l'action `ouvrir-modele` de l'éditeur d'essai déclare `"source": "modeles"`
- **THEN** la vérification échoue avec une erreur qui cite `ouvrir-modele` et `modeles`

#### Scenario: Source des modèles importés
- **WHEN** l'action `recharger-modele` de l'éditeur d'essai déclare `"source": "modeles-importes"`, une source `ModelImports`
- **THEN** la vérification échoue avec une erreur qui cite `recharger-modele` et `modeles-importes`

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

### Requirement: Condition de visibilité d'un élément de formulaire
Un champ, un groupe, un séparateur, un texte fixe et un élément `Tabs` SHALL accepter une clé facultative `visible`, une condition (voir `conditions`). Sans elle, l'élément est toujours visible.

#### Scenario: Groupe visible selon le type de base
- **WHEN** un groupe du formulaire de `DataType` déclare `"visible": { "_type_": "Compare", "path": "baseType.name", "op": "EQ", "value": "String" }`
- **THEN** la vérification réussit, et le groupe a cette condition

#### Scenario: Élément sans condition
- **WHEN** un élément `Separator` ne déclare pas de clé `visible`
- **THEN** la lecture réussit, et le séparateur n'a pas de condition de visibilité

#### Scenario: Condition mal formée
- **WHEN** un champ déclare `"visible": { "_type_": "Compare", "path": "nom" }`
- **THEN** la lecture de `app.json` échoue avec une erreur qui cite `op`

### Requirement: Condition de visibilité vérifiée contre la classe
La condition `visible` d'un élément SHALL être vérifiée contre la classe de la présentation qui déclare le formulaire, comme la condition d'une règle d'icône (voir `conditions`). Une erreur SHALL citer la classe et situer la condition dans le formulaire, par la position de l'élément suivie de `visible` (`form.elements[2].visible`). Toutes les erreurs d'un formulaire SHALL être signalées.

#### Scenario: Chemin inconnu
- **WHEN** le deuxième élément du formulaire de `Personne` déclare `"visible": { "_type_": "IsSet", "path": "prenon" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `form.elements[1].visible` et `prenon`

#### Scenario: Condition dans un groupe
- **WHEN** le premier élément du formulaire de `Personne` est un groupe, et que son troisième élément déclare une condition `Compare` sur `nombre_enfants` dont la valeur est `beaucoup`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `form.elements[0].elements[2].visible`

#### Scenario: Erreur de condition et erreur d'étendue
- **WHEN** le formulaire de `Personne` a un champ dont la condition cite un chemin inconnu, et un séparateur d'étendue 5 dans une grille de deux colonnes
- **THEN** la vérification échoue avec deux erreurs

### Requirement: Widget d'un contenu
Un champ qui désigne une référence de contenance SHALL accepter pour widget `ContentTable`, qui montre son contenu en table, `ContentColumns`, qui le montre en colonnes d'une table, `ContentForm`, qui montre le formulaire complet de l'objet d'une référence simple (voir `form-contents`), `ContentTree`, qui le montre en arbre (voir `content-tree`), ou `ContentWithForm`, qui le montre en table ou en arbre avec la fiche de l'objet sélectionné ; sans widget, son contenu se montre en lignes. Un autre widget sur une référence de contenance, ou l'un de ces cinq widgets sur un attribut ou une référence non contenante, MUST faire échouer la vérification, avec une erreur située dans le formulaire, qui cite le chemin du champ.

#### Scenario: Widget d'un contenu
- **WHEN** le formulaire de `Annuaire` a le champ `{ "_type_": "Field", "path": "personnes", "widget": { "_type_": "TextField" } }` en premier élément
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Contenu en table
- **WHEN** le même champ a pour widget `{ "_type_": "ContentTable" }`
- **THEN** la vérification réussit

#### Scenario: Contenu en table avec un filtre
- **WHEN** la section table de `Personne` déclare `"filter": true`, puis que cette clé est écrite dans le widget `ContentTable` au lieu de la section
- **THEN** la vérification réussit d'abord, puis l'application n'est pas lue, avec une erreur qui cite `filter`

#### Scenario: Table pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentTable`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentTable`

#### Scenario: Formulaire pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentForm`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentForm`

#### Scenario: Arbre pour un attribut
- **WHEN** le champ `nom` de `Personne` a pour widget `ContentTree`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `ContentTree`

### Requirement: Jeux de présentations déclarés
`app.json` SHALL pouvoir déclarer dans `presentationSets` des jeux de présentations, chacun avec un nom (`name`), un parent facultatif (`extends`) et des présentations (`presentations`), vérifiées comme celles du jeu par défaut. Deux jeux MUST NOT avoir le même nom, `extends` MUST nommer un jeu déclaré, et les parents MUST NOT former un cycle. Une erreur cite le jeu, et une erreur dans une présentation d'un jeu nommé le cite aussi.

#### Scenario: Erreur dans une présentation d'un jeu
- **WHEN** la présentation de `Annuaire` du jeu `compact` déclare l'enfant d'arbre `{ "path": "persones" }`
- **THEN** la vérification échoue avec une erreur qui cite `compact`, `Annuaire` et `persones`

#### Scenario: Parent inconnu
- **WHEN** le jeu `compact` déclare `"extends": "court"`, et qu'aucun jeu ne s'appelle `court`
- **THEN** la vérification échoue avec une erreur qui cite `compact` et `court`

#### Scenario: Cycle de parents
- **WHEN** le jeu `a` étend `b`, et que `b` étend `a`
- **THEN** la vérification échoue avec une erreur qui cite `a` et `b`

#### Scenario: Nom en double
- **WHEN** deux jeux s'appellent `compact`
- **THEN** la vérification échoue avec une erreur qui cite `compact`

### Requirement: Jeu de présentations d'un widget
Les widgets `Tree`, `Table` et `Form` SHALL accepter une clé facultative `presentations`, qui MUST nommer un jeu déclaré. Les sections des colonnes, du formulaire, des enfants, des libellés et des icônes qu'ils utilisent sont vérifiées dans ce jeu. Sinon, la vérification échoue avec une erreur qui cite la vue et le nom.

#### Scenario: Jeu inconnu
- **WHEN** le widget de la vue `proprietes` déclare `"presentations": "compact"`, et qu'aucun jeu ne s'appelle `compact`
- **THEN** la vérification échoue avec une erreur qui cite `proprietes` et `compact`

### Requirement: Options d'un enfant d'arbre vérifiées
Un enfant d'arbre SHALL accepter cinq clés facultatives : `group`, un booléen (faux par défaut), qui ajoute un nœud intermédiaire (voir `tree-view`), et `icon`, l'icône de ce nœud, qui MUST être déclarée ; `inline`, un booléen (faux par défaut) ; `class`, qui MUST nommer la classe cible du dernier maillon du chemin ou une de ses sous-classes ; et `when`, une condition qui MUST être vérifiée contre la classe de la présentation, comme la condition `visible` d'un élément de formulaire. Une erreur est située dans l'enfant.

#### Scenario: Héritage déroulé
- **WHEN** la présentation de `Class` d'un jeu déclare l'enfant `{ "path": "superClass", "inline": true }`
- **THEN** la vérification réussit

#### Scenario: Condition sur une propriété absente
- **WHEN** la présentation de `Reference` d'un jeu déclare l'enfant `{ "path": "type", "when": { "_type_": "IsSet", "path": "unit" } }`, et que `Reference` n'a pas de propriété `unit`
- **THEN** la vérification échoue avec une erreur qui cite `Reference` et `unit`, située dans l'enfant

#### Scenario: Classe d'un enfant
- **WHEN** la présentation de `Labels` d'un jeu déclare l'enfant `{ "path": "items", "class": "TextLabel" }`, et que `items` contient des `Label`, classe mère de `TextLabel`
- **THEN** la vérification réussit

#### Scenario: Classe étrangère à l'enfant
- **WHEN** cet enfant déclare `"class": "Icon"`
- **THEN** la vérification échoue avec une erreur qui cite `Labels`, `items` et `Icon`, située dans l'enfant

#### Scenario: Icône d'un nœud intermédiaire inconnue
- **WHEN** l'enfant `stations` de `Reseau` déclare `"group": true, "icon": "gare"`, et qu'aucune icône ne s'appelle `gare`
- **THEN** la vérification échoue avec une erreur qui cite `Reseau` et `gare`, située dans l'enfant

### Requirement: Enfants d'un arbre de la fenêtre
Pour une vue arbre de la fenêtre, chaque enfant d'arbre de son jeu et de ses parents SHALL être un seul maillon, une référence de contenance, sans `class` ni `when` ; `inline` et `group` sont permis (voir `tree-view`). Les autres enfants ne sont permis que dans l'arbre d'une boîte de choix. Sinon, la vérification échoue avec une erreur qui cite la vue, la classe et le chemin.

#### Scenario: Contenance déroulée
- **WHEN** l'arbre d'une vue utilise le jeu par défaut, et que la présentation de `Reseau` y déclare `{ "path": "stations", "inline": true }`, une référence de contenance
- **THEN** la vérification réussit

#### Scenario: Héritage déroulé dans l'arbre de la fenêtre
- **WHEN** l'arbre de la vue `arbre` de l'éditeur utilise le jeu par défaut, et que la présentation de `Class` du jeu par défaut déclare `{ "path": "superClass", "inline": true }`
- **THEN** la vérification échoue avec une erreur qui cite `arbre`, `Class` et `superClass`

#### Scenario: Héritage déroulé dans un jeu de choix
- **WHEN** seul le jeu `choix-propriete`, qu'aucune vue arbre n'utilise, déclare cet enfant
- **THEN** la vérification réussit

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

### Requirement: Source d'un sélecteur vérifiée
La source d'un sélecteur SHALL être `.`, `..`, `/`, ou un chemin `/r1/…/rn` de références simples de contenance depuis la classe de la racine, vérifié comme les données d'un arbre. Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la source.

#### Scenario: Source vers une liste
- **WHEN** un sélecteur de l'annuaire a pour source `/annuaire/personnes`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et indique que `personnes` est une liste

#### Scenario: Source relative inconnue
- **WHEN** un sélecteur a pour source `../..`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `../..`

### Requirement: Classes choisissables vérifiées
Chaque entrée de `selectable` SHALL avoir une classe (`class`), qui MUST être une classe du modèle, et une condition facultative (`when`), vérifiée contre cette classe. Sinon, la vérification échoue avec une erreur qui cite le sélecteur et la classe.

#### Scenario: Classe inconnue
- **WHEN** un sélecteur accepte la classe `Atribute`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `Atribute`

#### Scenario: Condition sur une propriété absente
- **WHEN** un sélecteur accepte `Attribute` avec une condition sur `containment`, que `Attribute` n'a pas
- **THEN** la vérification échoue avec une erreur située dans la condition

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

### Requirement: Document d'une table
Le widget `Table` SHALL accepter une clé facultative `document`, qui MUST valoir `ortelia:problems`, le document des problèmes (voir `problems-view`). Sans cette clé, la table montre le document de l'application. Son chemin `data` est alors vérifié contre le modèle du document des problèmes, et MUST être `/problems`. Les widgets `Tree`, `Form` et `Empty`, et la vue, MUST NOT avoir de clé `document`.

#### Scenario: Table des problèmes
- **WHEN** le widget d'une vue table `problemes` déclare `"document": "ortelia:problems"` et `"data": "/problems"`
- **THEN** la vérification réussit, et la classe affichée est `Problem`

#### Scenario: Document inconnu
- **WHEN** le widget de la vue table `problemes` déclare `"document": "ortelia:sources"`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `ortelia:sources`

#### Scenario: Chemin hors du document des problèmes
- **WHEN** le widget de la vue table `problemes` déclare `"document": "ortelia:problems"` et `"data": "/annuaire/personnes"`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `annuaire`

#### Scenario: Arbre d'un autre document
- **WHEN** le widget arbre de la vue `arbre` déclare `"document": "ortelia:problems"`
- **THEN** la lecture échoue avec une erreur qui cite `document`

### Requirement: Restrictions d'une table du document des problèmes
Une table du document des problèmes MUST NOT avoir de clé `from`, `receive`, `followSelection`, `toolbar`, `contextMenu` ni `presentations` : elle ne reçoit aucune sélection, aucune action ne s'y applique, et ses colonnes sont celles d'Ortelia. Sinon, la vérification échoue avec une erreur qui cite la vue et la clé. Elle SHALL accepter `send`.

#### Scenario: Table des problèmes qui reçoit
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare `"receive": ["selection"]`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `receive`

#### Scenario: Bandeau d'une table des problèmes
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare un `toolbar`
- **THEN** la vérification échoue avec une erreur qui cite `problemes` et `toolbar`

#### Scenario: Table des problèmes qui envoie
- **WHEN** le widget de la vue table `problemes`, du document des problèmes, déclare `"send": "selection"`
- **THEN** la vérification réussit, et le widget de `problemes` envoie sur `selection`

### Requirement: Suivi de la sélection d'un arbre
Le widget `Tree` SHALL accepter une clé facultative `followSelection`, un booléen : sa présence donne à l'arbre le bouton de suivi de la sélection, et sa valeur l'état initial de ce bouton (voir `tree-view`). Un arbre qui déclare `followSelection` MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`. Une table l'accepte aussi (voir « Suivi de la sélection d'une table »). Un formulaire, une vue vide et la vue elle-même MUST NOT avoir cette clé.

#### Scenario: Arbre qui suit la sélection
- **WHEN** le widget arbre de la vue `arbre` déclare `"receive": ["selection"]` et `"followSelection": true`
- **THEN** la vérification réussit, et l'arbre a le bouton de suivi, actif à l'ouverture

#### Scenario: Suivi sans canal reçu
- **WHEN** le widget arbre de la vue `arbre` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `followSelection`

#### Scenario: Suivi sur une table
- **WHEN** le widget table de la vue `personnes` déclare un canal reçu et `"followSelection": true`
- **THEN** la vérification réussit, et la table a le bouton de suivi

#### Scenario: Suivi sur un formulaire
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"followSelection": true`
- **THEN** la lecture échoue avec une erreur qui cite `followSelection`

#### Scenario: Arbre sans la clé
- **WHEN** le widget arbre de la vue `arbre` de l'annuaire ne déclare pas `followSelection`
- **THEN** la lecture réussit, et l'arbre n'a pas de bouton de suivi

### Requirement: Modèle racine introuvable
Un `model.file` qui désigne un fichier absent ou illisible MUST faire échouer l'ouverture avec une erreur qui cite ce fichier.

#### Scenario: Fichier du modèle racine absent
- **WHEN** une application déclare `"file": "absent.model.json"`, qui n'existe pas
- **THEN** l'ouverture échoue avec une erreur qui cite `absent.model.json`

### Requirement: Source des modèles importés vérifiée
La clé `of` d'une source `ModelImports` MUST désigner une source `File` dont la cible est de la classe `Model` du métamodèle intégré, ou d'une de ses sous-classes, ce qui demande que le modèle de l'application importe `ortelia:metamodel`. Sa cible MUST être une référence de contenance multiple dont le type est cette classe `Model`, ou une de ses classes parentes. Sinon, la vérification échoue avec une erreur qui cite la source et la clé en cause. Une source `ModelImports` suit les règles d'une branche de « Un fichier, une branche ».

#### Scenario: Source suivie inconnue
- **WHEN** la source `modeles-importes` déclare `"of": "modeles"`, qu'aucune source ne déclare
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `of`

#### Scenario: Source suivie qui ne lit pas un modèle
- **WHEN** la source `modeles-importes` déclare `"of": "types-de-base"`, de cible `/baseTypes/types`
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `of`

#### Scenario: Cible simple
- **WHEN** la source `modeles-importes` a pour cible `/model`, une référence simple
- **THEN** la vérification échoue avec une erreur qui cite `modeles-importes` et `target`

#### Scenario: Source de l'éditeur
- **WHEN** le système vérifie `ortelia:design/app.json`
- **THEN** la source `modeles-importes` suit `modele` et a pour cible `/imported/models`, sans erreur

### Requirement: Action de bascule du mode design
Une action `ToggleDesign` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `SaveAll` et `Quit` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle est une action de la fenêtre : elle ne dépend d'aucune sélection, et la barre de menus déclarée peut la citer (voir `design-mode`).

#### Scenario: Bascule déclarée
- **WHEN** `app.json` déclare `{ "_type_": "ToggleDesign", "id": "design", "shortcut": "Ctrl+Shift+D" }` et la cite dans `window.menu`
- **THEN** la vérification réussit, et l'action `design` est de genre `ToggleDesign`

#### Scenario: Clé en trop
- **WHEN** l'action `design` déclare `"source": "modele"`
- **THEN** la lecture échoue avec une erreur qui cite `source`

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
- **WHEN** un `app.json` ne déclare que `formatVersion`, `id`, `name`, une langue dans `labels` et `"window": {}`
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

### Requirement: Listes facultatives de la configuration
Une liste vide et une liste absente SHALL avoir le même sens dans `app.json`. Les clés `children` d'un arbre, `elements` d'un formulaire, `items` de `labels` et `texts` d'un libellé SHALL être facultatives, vides par défaut. Une liste dont la clé est obligatoire MUST être refusée quand elle est vide.

#### Scenario: Arbre sans clé `children`
- **WHEN** la présentation de `Annuaire` déclare `"tree": {}`
- **THEN** la vérification réussit, et les objets `Annuaire` sont des feuilles, comme avec une liste `children` vide

#### Scenario: Formulaire sans élément
- **WHEN** la présentation de `Personne` déclare `"form": {}`
- **THEN** la vérification réussit, et le formulaire d'une personne est vide, comme avec une liste `elements` vide

#### Scenario: Libellé sans texte
- **WHEN** un `TextLabel` cité ne déclare pas de clé `texts`
- **THEN** la vérification réussit, et son texte manque dans chaque langue, comme avec une liste `texts` vide

#### Scenario: Liste obligatoire vide
- **WHEN** une configuration déclare vide l'une des listes obligatoires : `languages` de `labels`, `columns` d'une table, `entries` d'un menu, `children` d'un split, `selectable` d'un sélecteur, `conditions` ou `values` d'une condition
- **THEN** la vérification échoue avec une erreur qui la situe

### Requirement: Modèle de la configuration cité par son nom réservé
Le nom réservé `ortelia:app` SHALL désigner le modèle intégré du format de `app.json` (voir `configuration-model`), là où `ortelia:metamodel` désigne le métamodèle : dans `model.file` et dans un import d'un fichier de modèle.

#### Scenario: Application qui importe le modèle de la configuration
- **WHEN** le modèle racine d'une application importe `ortelia:app` et `ortelia:metamodel`
- **THEN** l'application s'ouvre, et le métamodèle, que `ortelia:app` importe aussi, n'est compilé qu'une fois

### Requirement: Contenu qui se montre en table
Le widget `ContentTable` MUST désigner une liste dont une classe concrète au moins convient. Le formulaire de chacune de ces classes, celui de sa présentation ou celui déduit du modèle, SHALL pouvoir avoir des champs de contenu : ceux de widget `ContentColumns` donnent des colonnes, les autres n'en donnent pas (voir `form-contents`). Si l'un d'eux a un tel contenu, l'un au moins, ou les colonnes d'une section `table`, MUST donner une colonne : sans cellule, aucune ligne ne se sélectionnerait. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

#### Scenario: Plusieurs classes
- **WHEN** dans une application d'essai, un champ `ContentTable` désigne une liste dont le type a deux sous-classes concrètes, sans référence de contenance
- **THEN** la vérification réussit

#### Scenario: Contenu en lignes dans une table
- **WHEN** l'une de ces classes a une référence de contenance, que son formulaire montre sans widget
- **THEN** la vérification réussit

#### Scenario: Contenu en lignes sans colonne
- **WHEN** les formulaires de toutes ces classes ne montrent aucun champ, et l'un d'eux un contenu sans widget
- **THEN** la vérification échoue avec une erreur située au widget de la table, qui cite ce contenu

#### Scenario: Contenu en colonnes dans une table
- **WHEN** le formulaire de cette classe montre cette référence par le widget `ContentColumns`
- **THEN** la vérification réussit, que ce formulaire soit déclaré avant ou après celui de la table

#### Scenario: Référence simple
- **WHEN** un champ `ContentTable` du formulaire de `Racine` désigne la référence simple `annuaire`
- **THEN** la vérification échoue avec une erreur qui cite `annuaire`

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

### Requirement: Origines d'un sélecteur vérifiées
Chaque entrée de `origins` SHALL avoir une classe (`class`), qui MUST être une classe du modèle, citée une seule fois dans la liste, et un chemin facultatif (`path`) de références simples, contenantes ou non, séparées par des points, vérifié depuis cette classe. La liste MUST NOT être vide. Une erreur cite le sélecteur, et le nom inconnu ou la référence multiple.

#### Scenario: Origine valide
- **WHEN** un sélecteur de l'application de design déclare l'origine `{ "class": "Presentation", "path": "class" }`
- **THEN** la vérification réussit

#### Scenario: Chemin d'origine à travers une liste
- **WHEN** un sélecteur déclare l'origine `{ "class": "TableSection", "path": "columns" }`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `columns`

#### Scenario: Classe d'origine inconnue
- **WHEN** un sélecteur déclare une origine de classe `Presentatio`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `Presentatio`

### Requirement: Contenu montré en colonnes
Le widget `ContentColumns` SHALL avoir deux clés obligatoires, `by` et `value`. Il MUST désigner une liste dont une seule classe concrète convient ; `by` MUST être une référence simple non contenante de cette classe, `value` un de ses attributs, hérités compris. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et ce qui ne convient pas.

#### Scenario: Textes par langue
- **WHEN** dans une copie de l'application de design, le champ `texts` de `TextLabel` a pour widget `{ "_type_": "ContentColumns", "by": "lang", "value": "text" }`
- **THEN** la vérification réussit

#### Scenario: Attribut à la place de la référence
- **WHEN** le même widget déclare `"by": "text"`
- **THEN** la vérification échoue avec une erreur qui cite `texts` et `text`

#### Scenario: Attribut inconnu
- **WHEN** le même widget déclare `"value": "texte"`
- **THEN** la vérification échoue avec une erreur qui cite `texts` et `texte`

#### Scenario: Clé absente
- **WHEN** le même widget ne déclare pas `by`
- **THEN** la lecture échoue avec une erreur qui cite `by`

### Requirement: Créateurs déclarés
`app.json` SHALL pouvoir déclarer dans `creators` des créateurs, chacun avec :
- un identifiant (`id`), unique ;
- une clé de texte (`label`), titre de sa boîte et nom de son bouton ;
- un jeu de présentations facultatif (`presentations`), qui MUST nommer un jeu déclaré ;
- une liste (`target`), un chemin `/r1/…/rn` depuis la racine ;
- la classe des objets créés (`class`).

Une erreur cite le créateur.

#### Scenario: Créateur lu
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le créateur `nouveau-texte`, de liste `/application/labels/items` et de classe `TextLabel`

#### Scenario: Application sans créateur
- **WHEN** `app.json` n'a pas de clé `creators`
- **THEN** la vérification réussit, et aucun champ n'a de bouton de création

#### Scenario: Identifiant en double
- **WHEN** deux créateurs ont l'identifiant `nouveau-texte`
- **THEN** la vérification échoue avec une erreur qui cite `nouveau-texte`

#### Scenario: Jeu inconnu
- **WHEN** un créateur a pour jeu de présentations `creations`, qui n'est pas déclaré
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `creations`

### Requirement: Liste et classe d'un créateur vérifiées
La liste d'un créateur SHALL être vérifiée comme les données d'une table : des références simples de contenance depuis la classe de la racine, puis une liste de contenance. Sa classe MUST être une classe concrète du modèle, celle des objets de la liste ou une de ses sous-classes, et MUST avoir un identifiant. Son formulaire dans le jeu du créateur, déclaré ou déduit, MUST NOT montrer un contenu en lignes ou en table : la boîte de création n'aurait pas de champ pour lui. Sinon, la vérification échoue avec une erreur qui cite le créateur, et la liste ou la classe.

#### Scenario: Liste sur une référence simple
- **WHEN** un créateur de l'annuaire a pour liste `/annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `/annuaire`

#### Scenario: Classe hors de la liste
- **WHEN** un créateur de l'annuaire a pour liste `/annuaire/personnes` et pour classe `Annuaire`
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `Annuaire`

#### Scenario: Classe abstraite
- **WHEN** un créateur de l'application de design a pour liste `/application/labels/items` et pour classe `Label`, abstraite
- **THEN** la vérification échoue avec une erreur qui cite le créateur et `Label`

#### Scenario: Contenu en lignes dans la boîte
- **WHEN** le formulaire de la classe d'un créateur montre une référence de contenance sans le widget `ContentColumns`
- **THEN** la vérification échoue avec une erreur qui cite le créateur et ce contenu

#### Scenario: Classe sans identifiant
- **WHEN** un créateur a pour classe une classe concrète de sa liste, sans attribut identifiant
- **THEN** la vérification échoue avec une erreur qui cite le créateur et cette classe

### Requirement: Créateur d'un descripteur vérifié
Le `creator` d'un descripteur SHALL nommer un créateur déclaré. Il MUST décrire un attribut de type texte, ou une référence non contenante simple dont la classe cible est la classe du créateur ou une de ses classes mères. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et le créateur.

#### Scenario: Créateur inconnu
- **WHEN** la présentation de `Create` décrit `{ "path": "label", "creator": "texte" }`, et qu'aucun créateur ne s'appelle `texte`
- **THEN** la vérification échoue avec une erreur qui cite `Create`, `label` et `texte`

#### Scenario: Créateur d'une autre classe
- **WHEN** la présentation de `Class` décrit `{ "path": "superClass", "creator": "nouveau-texte" }`
- **THEN** la vérification échoue avec une erreur qui cite `Class`, `superClass` et `nouveau-texte`

#### Scenario: Attribut entier
- **WHEN** une présentation cite un créateur pour un attribut entier
- **THEN** la vérification échoue avec une erreur qui cite la classe, l'attribut et le créateur

### Requirement: Action de synchronisation des libellés
Une action `SyncLabels` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `ToggleDesign` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle est une action de la fenêtre : elle ne dépend d'aucune sélection.

#### Scenario: Action déclarée
- **WHEN** `app.json` déclare `{ "_type_": "SyncLabels", "id": "synchroniser" }`
- **THEN** la vérification réussit, et l'action `synchroniser` est de genre `SyncLabels`

#### Scenario: Clé en trop
- **WHEN** cette action déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Bandeau d'un contenu en table déclaré
Un widget `ContentTable` SHALL accepter une liste facultative `toolbar` d'entrées de menu, vérifiées comme celles du bandeau d'une table, mais qui MUST ne citer que des actions de la fenêtre. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite l'action.

#### Scenario: Action de la fenêtre
- **WHEN** un champ `ContentTable` déclare `"toolbar": [{ "_type_": "Item", "action": "synchroniser" }]`, une action `SyncLabels`
- **THEN** la vérification réussit

#### Scenario: Action qui dépend d'une sélection
- **WHEN** ce bandeau cite une action `Create`
- **THEN** la vérification échoue avec une erreur qui cite cette action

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

### Requirement: Image d'une section `icon` vérifiée
La clé facultative `image` d'une section `icon` SHALL être un chemin vers un attribut de type texte de la classe de la présentation, à travers des références simples. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Image seule
- **WHEN** la présentation de `Icon` déclare `"icon": { "image": "file" }`
- **THEN** la vérification réussit

#### Scenario: Attribut qui n'est pas un texte
- **WHEN** la présentation de `Personne` déclare `"icon": { "image": "date_naissance" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `date_naissance`

### Requirement: Icône d'une colonne vérifiée
Une colonne SHALL pouvoir déclarer une icône (`icon`), polymorphe par `_type_` : `ObjectIcon`, sans autre clé, l'icône de l'objet de la ligne ; ou `ConditionalIcon`, aux clés d'une section `icon` (`image`, `default`, `rules`, `decorations`), vérifiées comme elles contre la classe de la présentation (voir « Section `icon` vérifiée » et « Image d'une section `icon` vérifiée »). Un `ConditionalIcon` sans aucune de ces clés MUST être refusé, avec une erreur qui cite la classe et la colonne. Une colonne SHALL pouvoir masquer sa valeur (`hideValue`, `false` par défaut) ; `"hideValue": true` sans `icon` MUST être refusé, avec une erreur qui cite la classe et la colonne. Chaque erreur est située dans la colonne.

#### Scenario: Icônes selon des conditions
- **WHEN** la colonne `situation` de la présentation de `Personne` déclare `"icon": { "_type_": "ConditionalIcon", "rules": [ { "when": { "_type_": "Compare", "path": "situation", "op": "EQ", "value": "MARIE" }, "icon": "personne" } ] }`
- **THEN** la vérification réussit, et la colonne a une règle, sans icône par défaut

#### Scenario: Icône inconnue
- **WHEN** la deuxième colonne de la table de la troisième présentation a pour icône par défaut `persone`, absente de `icons`
- **THEN** la vérification échoue avec une erreur qui cite `persone` et `Personne`, à la position `presentations[2].table.columns[1].icon`, clé `default`

#### Scenario: Condition fausse de forme
- **WHEN** la condition de la première règle de cette colonne a pour chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `prenon`, à la position `presentations[2].table.columns[1].icon.rules[0].when`, clé `path`

#### Scenario: Aucune icône déclarée
- **WHEN** la colonne `nom` de `Personne` déclare `"icon": { "_type_": "ConditionalIcon" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Genre inconnu
- **WHEN** une colonne déclare `"icon": { "_type_": "Image" }`
- **THEN** la lecture échoue avec une erreur qui cite `Image`

#### Scenario: Colonne vide
- **WHEN** la colonne `nom` de `Personne` déclare `"hideValue": true` sans `icon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`, clé `hideValue`

### Requirement: Onglets d'un formulaire déclarés
Un élément `Tabs` SHALL avoir une liste `tabs` d'un onglet au moins et, optionnels, une cellule (`cell`) et une condition (`visible`). Un onglet SHALL avoir une clé de titre (`label`) et, optionnels, une grille (`columns`) et des éléments (`elements`, aucun par défaut). Ses éléments MUST être vérifiés comme ceux d'un groupe, et leurs erreurs situées dans leur onglet.

#### Scenario: Deux onglets
- **WHEN** le formulaire de `Personne` a un élément `Tabs` de deux onglets, chacun avec un titre et un champ
- **THEN** la vérification réussit

#### Scenario: Aucun onglet
- **WHEN** un élément `Tabs` a pour `tabs` une liste vide
- **THEN** la vérification échoue avec une erreur qui cite `tabs`

#### Scenario: Onglet sans titre
- **WHEN** un onglet n'a pas de clé `label`
- **THEN** la lecture échoue avec une erreur qui cite `label`

#### Scenario: Erreur dans un onglet
- **WHEN** le deuxième élément du formulaire de `Personne` est un élément `Tabs`, dont le premier onglet a pour troisième élément un champ de chemin `prenon`
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `form.elements[1].tabs[0].elements[2]` et `prenon`

#### Scenario: Attribut montré dans deux onglets
- **WHEN** deux onglets d'un même formulaire ont chacun un champ de chemin `nom`
- **THEN** la vérification réussit, comme pour deux champs `nom` dans deux groupes

### Requirement: Contenu qui se montre en formulaire
Le widget `ContentForm` MUST désigner une référence de contenance simple, qui accepte une classe concrète au moins. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison. Une classe dont le formulaire se montre ainsi lui-même, directement ou non, SHALL être acceptée.

#### Scenario: Référence simple
- **WHEN** le formulaire de `Racine` a le champ `annuaire` au widget `{ "_type_": "ContentForm" }`
- **THEN** la vérification réussit

#### Scenario: Liste
- **WHEN** le formulaire de `Annuaire` a le champ `personnes` au widget `ContentForm`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire`, `form.elements[0]` et `personnes`

#### Scenario: Classe qui se contient
- **WHEN** dans une application d'essai, une classe a une référence simple de contenance vers elle-même, que son formulaire montre par le widget `ContentForm`
- **THEN** l'application s'ouvre, et le formulaire d'un objet qui en contient un autre montre les deux

### Requirement: Contenu qui se montre en arbre
Le widget `ContentTree` MUST désigner une liste de contenance qui accepte une classe concrète au moins. Les enfants que la section `tree` des classes atteintes déclare MUST être des références de contenance d'un seul maillon, comme pour un arbre de la fenêtre. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison. Une classe qui se contient elle-même SHALL être acceptée.

#### Scenario: Liste de contenance
- **WHEN** le formulaire de `Annuaire` a le champ `personnes` au widget `{ "_type_": "ContentTree" }`
- **THEN** la vérification réussit

#### Scenario: Référence simple
- **WHEN** le formulaire de `Racine` a le champ `annuaire` au widget `ContentTree`
- **THEN** la vérification échoue avec une erreur qui cite `Racine`, `form.elements[0]` et `annuaire`

#### Scenario: Enfants à travers une référence
- **WHEN** la vue du formulaire a un jeu de présentations dont une classe atteinte a pour enfant d'arbre une référence non contenante
- **THEN** la vérification échoue avec une erreur qui cite cette classe et ce chemin

### Requirement: Objets manquants déclarés
La clé facultative `fill` d'un `ContentTree` SHALL avoir `label`, `class`, `attribute` et `chooser`, tous obligatoires. `label` MUST désigner un texte ; `class` une classe concrète que l'arbre peut montrer ; `attribute` un de ses attributs `String` ; `chooser` un sélecteur en arbre de réponse `Path`. Sinon, la vérification échoue avec une erreur située sur la clé fautive.

#### Scenario: Classe hors de l'arbre
- **WHEN** `fill.class` cite une classe que l'arbre ne peut pas montrer
- **THEN** la vérification échoue avec une erreur qui cite `fill.class` et cette classe

#### Scenario: Sélecteur d'objets
- **WHEN** `fill.chooser` cite un sélecteur de réponse `Objects`
- **THEN** la vérification échoue avec une erreur qui cite `fill.chooser` et ce sélecteur

#### Scenario: Attribut qui n'est pas un texte
- **WHEN** `fill.attribute` cite un attribut `Int` de la classe
- **THEN** la vérification échoue avec une erreur qui cite `fill.attribute`

### Requirement: Table à une ligne par objet désigné vérifiée
La clé facultative `rowPer` d'un widget `ContentTable` MUST nommer une référence non contenante simple de la classe des lignes, dans une liste sans ordre ni borne supérieure qui accepte une seule classe concrète. Sinon, la vérification échoue avec une erreur située dans le formulaire, qui cite le chemin du champ et la raison.

#### Scenario: Référence simple
- **WHEN** dans une application d'essai, le champ d'une liste sans ordre déclare `"rowPer": "cible"`, une référence non contenante simple de la classe de ses objets
- **THEN** la vérification réussit

#### Scenario: Nom inconnu
- **WHEN** ce champ déclare `"rowPer": "cibles"`, que la classe n'a pas
- **THEN** la vérification échoue avec une erreur qui cite le champ et `cibles`

#### Scenario: Liste ordonnée
- **WHEN** la liste de ce champ est ordonnée
- **THEN** la vérification échoue avec une erreur qui cite le champ

#### Scenario: Liste bornée
- **WHEN** la liste de ce champ a trois objets au plus
- **THEN** la vérification échoue avec une erreur qui cite le champ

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

### Requirement: Pile d'onglets
Un contenu de la fenêtre dont `_type_` vaut `TabStack` SHALL être une pile d'onglets : un identifiant (`id`), un poids optionnel (`weight`), un titre optionnel (`title`) et des enfants (`children`), au moins deux, chacun une vue, un split ou une pile. Elle MAY déclarer un booléen `followSelection`, `false` par défaut : elle montre alors l'onglet de l'objet sélectionné (voir `tab-stacks`). Avec moins de deux enfants, la lecture échoue avec une erreur qui cite la pile et leur nombre.

#### Scenario: Pile de deux vues
- **WHEN** `window.content` vaut une pile `fiches` de la vue table `personnes` et de la vue formulaire `proprietes`
- **THEN** la lecture réussit, et le contenu est la pile `fiches`, avec ses deux vues dans cet ordre

#### Scenario: Pile dans un split
- **WHEN** le second enfant d'un split est une pile dont un enfant est un split de deux vues
- **THEN** la lecture réussit, et les vues de la fenêtre sont toutes trouvées, dans l'ordre de `app.json`

#### Scenario: Un seul onglet
- **WHEN** la pile `fiches` n'a qu'un enfant
- **THEN** la lecture échoue avec une erreur qui cite `fiches` et `1`

#### Scenario: Clé d'un split
- **WHEN** la pile `fiches` déclare la clé `direction`
- **THEN** la lecture échoue avec une erreur qui cite `direction`

#### Scenario: Pile qui suit la sélection
- **WHEN** la pile `fiches` déclare `"followSelection": true`, puis ne le déclare pas
- **THEN** la lecture réussit, et la pile suit la sélection dans le premier cas seulement

### Requirement: Titre d'un onglet
Une vue, un split et une pile SHALL pouvoir déclarer un titre (`title`), une clé de libellé, montré quand ils sont l'enfant d'une pile, et sans effet ailleurs. Une clé citée par un titre SHALL compter comme utilisée. Une clé sans libellé SHALL être traitée comme celle du titre de la fenêtre : l'ouverture réussit, et la clé est signalée parmi les libellés manquants.

#### Scenario: Titre déclaré
- **WHEN** la vue `personnes` déclare le titre `onglet-personnes`, une clé qui a ses textes dans `labels`
- **THEN** la lecture réussit, sans avertissement de texte inutilisé

#### Scenario: Titre sans libellé
- **WHEN** l'enfant d'une pile déclare le titre `absent`, que `labels` n'a pas
- **THEN** l'application s'ouvre, l'onglet montre `#absent#`, et `absent` est parmi les libellés manquants

### Requirement: Action de création d'un modèle depuis un fichier
Une action `ImportModel` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `SyncLabels` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle agit sur la sélection du widget qui la propose, comme `Create` : une vue table ou arbre peut la citer, la barre de menus non.

#### Scenario: Action déclarée
- **WHEN** `app.json` déclare `{ "_type_": "ImportModel", "id": "importer-modele" }`
- **THEN** la vérification réussit, et l'action `importer-modele` est de genre `ImportModel`

#### Scenario: Clé en trop
- **WHEN** cette action déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Sélecteur de fichier vérifié
Un sélecteur `FileChooser` SHALL avoir, en plus de son identifiant, une extension facultative (`extension`) : des lettres et des chiffres, sans point ni `*`. Sinon, la vérification échoue avec une erreur qui cite le sélecteur et l'extension. Il ne cite ni liste ni classe : il SHALL pouvoir être déclaré dans une application sans classe racine.

#### Scenario: Sélecteur de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** il obtient le sélecteur de fichier `fichier-json`, d'extension `json`

#### Scenario: Extension avec un point
- **WHEN** un sélecteur de fichier déclare `"extension": ".json"`
- **THEN** la vérification échoue avec une erreur qui cite le sélecteur et `.json`

#### Scenario: Sans extension
- **WHEN** un sélecteur de fichier n'a pas de clé `extension`
- **THEN** la vérification réussit, et le sélecteur accepte tous les fichiers

### Requirement: Contenu et fiche vérifiés
Le widget `ContentWithForm` MUST avoir une clé `viewer`, un widget `ContentTable` ou `ContentTree`, vérifié comme s'il était celui du champ, et SHALL avoir une clé facultative `side`, `below` (par défaut) ou `right`, la place de la fiche, et une clé facultative `editInTable`, `false` par défaut, qui rend les cellules de la table modifiables sur place. Avec un arbre, `editInTable` SHALL être sans effet.

#### Scenario: Table et fiche
- **WHEN** le champ `personnes` d'`Annuaire` a pour widget `{ "_type_": "ContentWithForm", "viewer": { "_type_": "ContentTable" }, "side": "right" }`
- **THEN** la vérification réussit

#### Scenario: Autre widget dans `viewer`
- **WHEN** `viewer` a pour `_type_` `ContentForm`
- **THEN** la lecture échoue avec une erreur qui cite `ContentForm`

#### Scenario: Référence simple
- **WHEN** un tel champ, avec un arbre, désigne la référence simple `annuaire` de `Racine`
- **THEN** la vérification échoue avec une erreur qui cite `annuaire`

#### Scenario: Erreur dans `viewer`
- **WHEN** la table de `viewer` déclare un `rowPer` inconnu
- **THEN** l'erreur est située à `….widget.viewer`, clé `rowPer`

#### Scenario: Table modifiable sur place
- **WHEN** ce widget, avec une table, déclare `"editInTable": true`
- **THEN** la vérification réussit

#### Scenario: Arbre modifiable sur place
- **WHEN** ce widget, avec un arbre, déclare `"editInTable": true`
- **THEN** la vérification réussit, et le champ montre l'arbre comme sans cette clé

### Requirement: Boutons de dépliage d'un arbre
Le widget `Tree` SHALL accepter deux clés facultatives, `expandAll` et `collapseAll`, des booléens à `false` par défaut : à `true`, l'arbre a le bouton qui déplie tout, ou celui qui replie tout (voir `tree-view`). Les autres widgets MUST NOT avoir ces clés.

#### Scenario: Deux boutons déclarés
- **WHEN** le widget arbre de la vue `arbre` déclare `"expandAll": true` et `"collapseAll": true`
- **THEN** la vérification réussit, et l'arbre a les deux boutons

#### Scenario: Dépliage sur une table
- **WHEN** le widget table de la vue `personnes` déclare `"expandAll": true`
- **THEN** la lecture échoue avec une erreur qui cite `expandAll`

### Requirement: Filtre déclaré d'un arbre
Le widget `Tree` SHALL accepter la clé facultative `filter`, un booléen à `false` par défaut : à `true`, l'arbre a un filtre de texte (voir `tree-view`).

#### Scenario: Filtre déclaré
- **WHEN** le widget arbre de la vue `arbre` déclare `"filter": true`
- **THEN** la vérification réussit, et l'arbre a un filtre ; sans la clé, il n'en a pas

### Requirement: Création dans un enfant remplacé
Une vue arbre MUST NOT proposer une action qui crée un objet dans une référence déclarée avec `inline` : l'objet créé n'aurait pas de ligne. La vérification échoue alors avec l'erreur d'une création que l'arbre ne montre pas.

#### Scenario: Création d'une station remplacée
- **WHEN** les stations du réseau sont déclarées avec `inline`, et que le menu contextuel de l'arbre propose l'action qui crée une station
- **THEN** la vérification échoue avec une erreur qui cite la vue et l'action

### Requirement: Suivi de la sélection d'une table
Le widget `Table` SHALL accepter une clé facultative `followSelection`, un booléen, avec les règles de celle d'un arbre : sa présence donne à la table le bouton de suivi de la sélection, et sa valeur l'état initial de ce bouton (voir `table-view`). Une table qui la déclare MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`.

#### Scenario: Table qui suit la sélection
- **WHEN** le widget table de la vue `personnes` déclare `"receive": ["selection"]` et `"followSelection": true`
- **THEN** la vérification réussit, et la table a le bouton de suivi, actif à l'ouverture

#### Scenario: Table qui suit sans canal reçu
- **WHEN** le widget table de la vue `personnes` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `followSelection`

### Requirement: Données d'une table depuis l'objet reçu
Le widget `Table` SHALL accepter une clé facultative `from`, le nom d'une classe du modèle, abstraite ou non : le chemin `data` part alors de l'objet de cette classe que la table reçoit, et non de la racine (voir `table-view`). Il suit les mêmes règles, depuis cette classe. Une classe inconnue SHALL faire échouer la vérification, avec une erreur qui cite la vue et la classe. Une table qui déclare `from` MUST recevoir au moins un canal ; sinon, la vérification échoue avec une erreur qui cite la vue et `from`.

#### Scenario: Mesures du capteur reçu
- **WHEN** le widget d'une vue table déclare `"from": "Capteur"`, `"data": "/mesures"` et un canal reçu
- **THEN** la vérification réussit, et la classe affichée est `Mesure`

#### Scenario: Liste d'une autre classe
- **WHEN** le même widget a pour données `/stations`, une liste de la racine
- **THEN** la vérification échoue avec une erreur qui cite la vue, `stations` et `Capteur`

#### Scenario: Classe de départ inconnue
- **WHEN** le widget de la vue `mesures` déclare `"from": "Capteurs"`
- **THEN** la vérification échoue avec une erreur qui cite `mesures` et `Capteurs`

#### Scenario: Départ sans canal reçu
- **WHEN** le widget de la vue `mesures` déclare `"from": "Capteur"` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `mesures` et `from`

### Requirement: Balises d'un gabarit vérifiées
Dans chaque langue où la clé d'un gabarit a un texte, chaque `<i>` MUST être fermé par un `</i>`, sans autre `<i>` entre eux, et chaque `</i>` MUST en fermer un. Les attributs cités entre ces balises sont vérifiés comme les autres. Une erreur cite la classe, la clé, la langue et la balise fautive.

#### Scenario: Partie en italique
- **WHEN** la clé `libelle-personne` a pour texte `{nom} <i><- {prenom}</i>` en français
- **THEN** la vérification réussit

#### Scenario: Balise non fermée
- **WHEN** la clé `libelle-personne` a pour texte `{nom} <i>{prenom}` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `<i>`

#### Scenario: Balise fermée sans être ouverte
- **WHEN** la clé `libelle-personne` a pour texte `{nom}</i>` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `</i>`

#### Scenario: Balises imbriquées
- **WHEN** la clé `libelle-personne` a pour texte `<i>{nom} <i>{prenom}</i></i>` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `<i>`

#### Scenario: Attribut inconnu en italique
- **WHEN** la clé `libelle-personne` a pour texte `{nom} <i>{first}</i>` en français
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, `libelle-personne`, `fr` et `first`

### Requirement: Options d'une table déclarées
La section `table` d'une présentation SHALL accepter douze clés facultatives. Onze sont des booléens : `filter`, `columnFilter`, `counter`, `objectIcon` et `columnChoice`, faux par défaut ; `header`, `sortable`, `resizable`, `movable`, `keepSettings` et `striped`, vrais par défaut. `rowHeight` SHALL valoir `normal`, sa valeur par défaut, `compact`, `medium` ou `large` ; une autre valeur MUST être refusée. Une table sans en-tête MUST NOT se trier, ni laisser filtrer, déplacer ou choisir ses colonnes, quelles que soient ces clés. Elles valent pour les vues table et pour les contenus en table (voir `table-view` et `form-contents`). Le widget `ContentTable` MUST NOT avoir de clé `filter` ni `objectIcon`. Une classe sans icône MUST NOT être une erreur.

#### Scenario: Options déclarées
- **WHEN** la section table de `Personne` déclare `"filter": true` et `"header": false`
- **THEN** la vérification réussit, et ses tables ont un filtre, sans nombre d'éléments, sans icône de l'objet et sans en-tête

#### Scenario: Options du widget
- **WHEN** un champ `ContentTable` déclare `"filter": true`
- **THEN** la lecture échoue avec une erreur qui cite `filter`

#### Scenario: Table des icônes de l'application de design
- **WHEN** le système lit `ortelia:design/app.json`
- **THEN** les tables de `Icon` ont un filtre, le nombre d'éléments et l'icône de l'objet

#### Scenario: Gestes par défaut
- **WHEN** la section table de `Personne` ne déclare aucune option
- **THEN** ses tables se trient, leurs colonnes s'élargissent et se déplacent, leurs réglages sont gardés, et leurs colonnes ne sont ni filtrées ni au choix

#### Scenario: Gestes sans en-tête
- **WHEN** la section table de `Personne` déclare `"header": false`, `"columnFilter": true` et `"columnChoice": true`
- **THEN** la vérification réussit, et ses tables ne se trient pas et ne laissent ni filtrer, ni déplacer, ni choisir leurs colonnes

#### Scenario: Aspect des lignes déclaré
- **WHEN** la section table de `Personne` déclare `"rowHeight": "large"` et `"striped": false`
- **THEN** la vérification réussit, et ses tables ont de grandes lignes, sans fond alterné

#### Scenario: Aspect des lignes par défaut
- **WHEN** la section table de `Personne` ne déclare ni `rowHeight` ni `striped`
- **THEN** ses tables ont des lignes de hauteur normale, au fond alterné

#### Scenario: Hauteur inconnue
- **WHEN** la section table de `Personne` déclare `"rowHeight": "huge"`
- **THEN** la lecture échoue avec une erreur qui cite `huge`

### Requirement: Filtres préparés déclarés
La section `table` d'une présentation SHALL accepter une liste facultative `preparedFilters`, vide par défaut. Chaque filtre SHALL avoir un nom `name`, une clé de texte `label` et une condition `when` sur la classe de la présentation, obligatoires, et un booléen facultatif `active`, faux par défaut : le filtre est alors actif à l'ouverture. Le nom MUST NOT être vide, ni celui d'un autre filtre de la liste, et un seul filtre au plus MUST être actif. La condition SHALL être vérifiée comme celles des icônes. L'ordre de la liste est celui dans lequel l'utilisateur la voit.

#### Scenario: Filtres déclarés
- **WHEN** la section table de `Personne` déclare les filtres `joignables`, sur `contact_autorise` à vrai, et `maries`, sur `situation` égale à `MARIE` et `active`
- **THEN** la vérification réussit, et la table des personnes a ces deux filtres, dans cet ordre, le second actif à l'ouverture

#### Scenario: Nom en double
- **WHEN** deux filtres de la section table de `Personne` ont le nom `maries`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `maries`, située au nom du second

#### Scenario: Nom vide
- **WHEN** un filtre de la section table de `Personne` a un nom vide
- **THEN** la vérification échoue avec une erreur qui cite `Personne`, située à ce nom

#### Scenario: Deux filtres actifs
- **WHEN** les filtres `joignables` et `maries` de `Personne` sont tous deux `active`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `maries`, située à la clé `active` du second

#### Scenario: Condition fausse
- **WHEN** la condition du second filtre compare un attribut `surnom`, que `Personne` n'a pas
- **THEN** la vérification échoue avec l'erreur d'une condition, située dans `table.preparedFilters[1].when`

#### Scenario: Libellé cité
- **WHEN** `labels` déclare un texte que seul le libellé d'un filtre cite
- **THEN** la vérification réussit, sans signaler ce texte comme inutilisé

### Requirement: Place des boutons d'une liste vérifiée
Les widgets `ContentTable` et `ContentTree`, seuls ou dans la clé `viewer` d'un `ContentWithForm`, SHALL accepter une clé facultative `buttons`, `above` (par défaut) ou `left`, la place des boutons de la liste. Une autre valeur MUST être refusée.

#### Scenario: Boutons à gauche
- **WHEN** un champ de contenu a pour widget `{ "_type_": "ContentTable", "buttons": "left" }`, puis un `ContentWithForm` dont `viewer` est `{ "_type_": "ContentTree", "buttons": "left" }`
- **THEN** la vérification réussit dans les deux cas

#### Scenario: Place inconnue
- **WHEN** la clé `buttons` vaut `right`
- **THEN** la lecture échoue avec une erreur qui cite `right`

### Requirement: Lignes qui s'ouvrent
Le widget `ContentTable`, seul ou dans la clé `viewer` d'un `ContentWithForm`, SHALL accepter une clé facultative `openRows`, un booléen, faux par défaut : ses lignes s'ouvrent (voir « Objet d'une ligne ouvert » de `form-contents`). Elle SHALL être acceptée que les vues formulaires aient un canal d'envoi ou non : une présentation sert à plusieurs vues. Le widget `ContentTree` MUST NOT l'avoir.

#### Scenario: Table dont les lignes s'ouvrent
- **WHEN** un champ de contenu a pour widget `{ "_type_": "ContentTable", "openRows": true }`
- **THEN** la vérification réussit

#### Scenario: Arbre dont les lignes s'ouvrent
- **WHEN** un champ de contenu a pour widget `{ "_type_": "ContentTree", "openRows": true }`
- **THEN** la lecture échoue avec une erreur qui cite `openRows`

### Requirement: Action de synchronisation des présentations
Une action `SyncPresentations` SHALL avoir pour seules clés facultatives `label` et `shortcut`, comme `SyncLabels` ; toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite. Elle est une action de la fenêtre : elle ne dépend d'aucune sélection.

#### Scenario: Action de synchronisation déclarée
- **WHEN** `app.json` déclare `{ "_type_": "SyncPresentations", "id": "synchroniser-presentations" }`
- **THEN** la vérification réussit, et l'action est de genre `SyncPresentations`

#### Scenario: Clé en trop de la synchronisation
- **WHEN** cette action déclare `"class": "Personne"`
- **THEN** la lecture échoue avec une erreur qui cite `class`

### Requirement: Liste dont les objets ne se suppriment pas
Un descripteur de propriété SHALL accepter une clé facultative `removable`, un booléen, vrai par défaut. `false` interdit de supprimer un à un les objets d'une liste (voir `actions` et `form-contents`). La clé MUST n'être déclarée que pour une référence contenante multiple ; sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Liste contenante
- **WHEN** la présentation de `Annuaire` déclare `"features": [ { "path": "personnes", "removable": false } ]`
- **THEN** la vérification réussit

#### Scenario: Attribut
- **WHEN** la présentation de `Personne` déclare `{ "path": "nom", "removable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Référence contenante simple
- **WHEN** la présentation de `Racine` déclare `{ "path": "annuaire", "removable": false }`
- **THEN** la vérification échoue avec une erreur qui cite `Racine` et `annuaire`

### Requirement: Colonne d'un conteneur vérifiée
Une colonne et un critère de tri d'une section `table` SHALL accepter une clé facultative `of`, le nom d'une classe du modèle, abstraite ou non : la colonne montre alors l'objet de cette classe qui contient celui de la ligne (voir « Colonne lue sur un conteneur » de `table-view`). Son `path` désigne une propriété de cette classe, comme celui d'une autre colonne désigne une propriété de la classe de la présentation ; absent, la colonne montre le libellé du conteneur. Une classe inconnue, une classe dont aucun objet ne peut contenir, à une hauteur quelconque, un objet de la classe de la présentation, une propriété inconnue, et une colonne ou un critère sans `path` ni `of` SHALL faire échouer la vérification, avec une erreur qui cite la classe de la présentation et ce qui ne convient pas. Un format de date MUST NOT être déclaré sans `path`.

#### Scenario: Colonnes de la station
- **WHEN** la table de `Intervention` a les colonnes `{ "of": "Station" }`, `{ "of": "Station", "path": "nom" }` et `{ "path": "date" }`
- **THEN** la vérification réussit

#### Scenario: Conteneur d'un conteneur
- **WHEN** la table de `Intervention` a la colonne `{ "of": "Reseau", "path": "nom" }`
- **THEN** la vérification réussit

#### Scenario: Classe qui ne contient pas la ligne
- **WHEN** la table de `Intervention` a la colonne `{ "of": "ZoneAlerte", "path": "code" }`
- **THEN** la vérification échoue avec une erreur qui cite `Intervention` et `ZoneAlerte`

#### Scenario: Propriété inconnue du conteneur
- **WHEN** la table de `Intervention` a la colonne `{ "of": "Station", "path": "titre" }`
- **THEN** la vérification échoue avec une erreur qui cite `Intervention` et `Station.titre`

#### Scenario: Colonne vide
- **WHEN** une colonne de la table de `Intervention` ne déclare ni `path` ni `of`
- **THEN** la vérification échoue avec une erreur qui cite `Intervention`

### Requirement: Actions d'export vérifiées
Une action `ExportCsv`, `ExportJson` ou `ExportXml` SHALL avoir les clés facultatives `label` et `shortcut`. `ExportCsv` SHALL avoir de plus les clés facultatives `separator` (`semicolon`, `comma` ou `tab`) et `decimalSeparator` (`comma` ou `point`). Toute autre clé ou valeur MUST être refusée par la lecture, avec une erreur qui la cite. Une vue table peut citer ces actions, la barre de menus et le bandeau d'un contenu non ; une vue arbre qui en cite une MUST faire échouer la vérification, avec une erreur qui cite la vue et l'action.

#### Scenario: Export déclaré
- **WHEN** le bandeau d'une table cite `{ "_type_": "ExportCsv", "id": "exporter", "separator": "tab", "decimalSeparator": "point" }`
- **THEN** la vérification réussit, et l'action garde ces deux options

#### Scenario: Option du CSV sur un autre format
- **WHEN** une action `ExportJson` déclare `"separator": "comma"`
- **THEN** la lecture échoue avec une erreur qui cite `separator`

#### Scenario: Séparateur inconnu
- **WHEN** une action `ExportCsv` déclare `"separator": "pipe"`
- **THEN** la lecture échoue avec une erreur qui cite `pipe`

#### Scenario: Export dans un arbre
- **WHEN** le menu contextuel de la vue arbre `arbre` cite l'action `exporter`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `exporter`

#### Scenario: Export dans la barre de menus
- **WHEN** un menu de `window.menu` cite l'action `exporter`
- **THEN** la vérification échoue avec une erreur qui cite `exporter`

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

### Requirement: Réglages d'un nombre vérifiés
L'unité (`unit`) d'un champ ou d'une colonne MUST être une unité du catalogue, de la même grandeur que celle que le modèle donne à l'attribut. Elle MUST NOT être déclarée pour un attribut dont l'unité est lue sur un conteneur (`unitFrom`). Le nombre de décimales (`decimals`) MUST être compris entre 0 et 10. `unit` et `decimals` d'une colonne MUST NOT être déclarés pour autre chose qu'un attribut entier ou décimal. Sinon, la vérification échoue avec une erreur qui cite la classe, le chemin et la valeur refusée.

#### Scenario: Unité d'une autre grandeur
- **WHEN** le champ `altitude`, en `m`, déclare `"unit": "K"`
- **THEN** la vérification échoue avec une erreur qui cite `altitude` et `K`

#### Scenario: Attribut sans unité connue
- **WHEN** la colonne `pression`, en `hPa`, absente du catalogue, déclare `"unit": "m"`
- **THEN** la vérification échoue avec une erreur qui cite `pression` et `m`

#### Scenario: Unité lue sur un conteneur
- **WHEN** la colonne `valeur`, qui déclare `unitFrom` dans le modèle, déclare `"unit": "K"`
- **THEN** la vérification échoue avec une erreur qui cite `valeur` ; avec `"decimals": 1` seul, elle réussit

#### Scenario: Trop de décimales
- **WHEN** un widget `NumberField` déclare `"decimals": 11`
- **THEN** la vérification échoue avec une erreur qui cite 11

#### Scenario: Décimales d'un texte
- **WHEN** la colonne `nom`, de type `String`, déclare `"decimals": 2`
- **THEN** la vérification échoue avec une erreur qui cite `nom` et `decimals`

### Requirement: Écriture déclarée des coordonnées
`units` SHALL pouvoir déclarer `coordinates`, l'unité dans laquelle les coordonnées s'affichent tant que l'utilisateur n'en choisit pas une autre : `deg`, `rad` ou `dms`. Un champ ou une colonne d'une coordonnée SHALL pouvoir imposer l'une de ces trois unités. L'application MUST NOT déclarer une grandeur nommée `coordinate`.

#### Scenario: Écriture par défaut
- **WHEN** `app.json` déclare `"units": { "coordinates": "dms" }`
- **THEN** la latitude 48,4442 s'affiche `48°26'39,12" N`, et les autres angles restent dans l'unité du modèle

#### Scenario: Écriture imposée à une colonne
- **WHEN** la colonne `latitude` déclare `"unit": "dms"`, et que l'utilisateur choisit `rad` pour les coordonnées
- **THEN** la colonne reste en `dms`

#### Scenario: DMS pour un angle ordinaire
- **WHEN** la colonne `azimut`, dont le type n'est pas une coordonnée, déclare `"unit": "dms"`
- **THEN** la vérification échoue avec une erreur qui cite `azimut` et `dms`

#### Scenario: Grandeur réservée
- **WHEN** `units.quantities` déclare une grandeur `coordinate`
- **THEN** la vérification échoue avec une erreur qui cite `coordinate`

### Requirement: Données d'une courbe vérifiées
Les données du widget `Chart` SHALL suivre les règles de celles d'une table, `from` compris, mais leur chemin MUST NOT traverser de liste : les mesures de plusieurs objets ne font pas une courbe. Sinon, la vérification échoue avec une erreur qui cite la vue et la liste traversée.

#### Scenario: Mesures du capteur reçu
- **WHEN** une courbe déclare `"from": "Capteur"`, `"data": "/mesures"` et un canal reçu
- **THEN** la vérification réussit

#### Scenario: Liste traversée
- **WHEN** une courbe a pour données `/stations/interventions`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `stations`

#### Scenario: Départ sans canal reçu
- **WHEN** une courbe déclare `"from": "Capteur"` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `from`

### Requirement: Série d'une courbe vérifiée
Le widget `Chart` MUST déclarer dans `series` une série, et une seule. Une série MUST avoir `class`, la classe de la liste ou l'une de ses sous-classes, abstraite ou non, `x`, un attribut `Date` ou `DateTime` de cette classe, et `y`, un attribut `Int` ou `Float`. Sinon, la vérification échoue avec une erreur qui cite la vue et ce qui est refusé, située sur la clé en cause.

#### Scenario: Attribut hérité
- **WHEN** la série a la classe `Releve`, `x` valant `instant`, déclaré par `Mesure`, et `y` valant `valeur`
- **THEN** la vérification réussit

#### Scenario: Sans série
- **WHEN** une courbe déclare `"series": []`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `series`

#### Scenario: Deux séries
- **WHEN** une courbe déclare deux séries
- **THEN** la vérification échoue avec une erreur qui cite la vue et `series`

#### Scenario: Classe étrangère à la liste
- **WHEN** la série a la classe `Station`, dans une courbe de `/mesures`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `Station`

#### Scenario: Attribut inconnu
- **WHEN** la série de classe `Mesure` a `y` valant `valeur`, un attribut de `Releve`
- **THEN** la vérification échoue avec une erreur qui cite `Mesure` et `valeur`

#### Scenario: Valeur qui n'est pas un nombre
- **WHEN** la série a `y` valant `qualite`, une énumération
- **THEN** la vérification échoue avec une erreur qui cite la vue et `qualite`

### Requirement: Lacunes d'une courbe vérifiées
Le widget `Chart` SHALL accepter une liste facultative `gaps`. Chacune MUST avoir `class`, avec la règle de celle d'une série, et `start`, un attribut `Date` ou `DateTime` de cette classe ; `end`, du même genre, est facultatif. Sinon, la vérification échoue avec une erreur située sur la clé en cause.

#### Scenario: Lacune complète
- **WHEN** une courbe déclare une lacune de classe `Lacune`, de `instant` à `fin`
- **THEN** la vérification réussit

#### Scenario: Fin qui n'est pas un instant
- **WHEN** la lacune a `end` valant `cause`, un texte
- **THEN** la vérification échoue avec une erreur qui cite la vue et `cause`

### Requirement: Canaux d'une courbe
Le widget `Chart` SHALL accepter `send` et `receive`, avec les règles de ceux d'une table.

#### Scenario: Courbe qui envoie
- **WHEN** le widget courbe d'une vue déclare `"send": "selection"` et `"receive": ["selection"]`, canal déclaré par l'application
- **THEN** la vérification réussit, et la courbe compte parmi les émetteurs et les récepteurs du canal

#### Scenario: Canal inconnu
- **WHEN** le widget courbe de la vue `courbe` déclare `"send": "autre"`, que l'application ne déclare pas
- **THEN** la vérification échoue avec une erreur qui cite `courbe` et `autre`

### Requirement: Suivi de la sélection d'une courbe déclaré
Le widget `Chart` SHALL accepter une clé facultative `followSelection`, un booléen, avec les règles de celle d'une table : sa présence donne le bouton de suivi à la courbe, sa valeur en donne l'état initial. Une courbe qui la déclare MUST recevoir au moins un canal. Sinon, la vérification échoue avec une erreur qui cite la vue et `followSelection`.

#### Scenario: Courbe qui suit la sélection
- **WHEN** une courbe déclare un canal reçu et `"followSelection": true`
- **THEN** la vérification réussit, et la courbe a le bouton de suivi, actif à l'ouverture

#### Scenario: Courbe qui suit sans canal reçu
- **WHEN** la courbe de la vue `courbe` déclare `"followSelection": true` et aucun `receive`
- **THEN** la vérification échoue avec une erreur qui cite `courbe` et `followSelection`

### Requirement: Seuils d'une courbe déclarés
Le widget `Chart` SHALL accepter une liste facultative `thresholds`, dont chaque élément est, par `_type_`, un `FixedThreshold`, avec un texte (`label`), une valeur (`value`) et une unité facultative (`unit`), ou un `AttributeThreshold`, avec une classe (`of`) et l'un de ses attributs (`path`). Les deux acceptent un style (`style`). Le texte d'un seuil compte parmi les textes cités (voir `labels`).

#### Scenario: Deux sortes de seuils
- **WHEN** une courbe déclare un `FixedThreshold` de texte `seuil-gel`, de valeur 0 et d'unité `degC`, et un `AttributeThreshold` lu dans `plage_max` de `Thermometre`
- **THEN** la vérification réussit, sans signaler `seuil-gel` comme inutilisé

#### Scenario: Sorte inconnue
- **WHEN** un seuil a pour `_type_` `Threshold`
- **THEN** la lecture échoue avec une erreur qui cite `Threshold`

### Requirement: Attribut d'un seuil vérifié
La classe `of` d'un `AttributeThreshold` MUST pouvoir contenir, directement ou non, les objets de la liste, elle ou l'une de ses sous-classes, et `path` MUST désigner un attribut `Int` ou `Float` de cette classe, hérité compris. Sinon, la vérification échoue avec une erreur qui cite la vue et ce qui est refusé, située sur la clé en cause.

#### Scenario: Sous-classe de l'objet reçu
- **WHEN** une courbe de `/mesures` depuis `Capteur` a un seuil de classe `Thermometre`, d'attribut `plage_max`
- **THEN** la vérification réussit

#### Scenario: Classe qui ne contient pas les mesures
- **WHEN** ce seuil a la classe `ZoneAlerte`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `ZoneAlerte`

#### Scenario: Attribut qui n'est pas un nombre
- **WHEN** ce seuil a `path` valant `unite`, un texte de `Capteur`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `unite`

### Requirement: Unité d'un seuil vérifiée
L'unité d'un `FixedThreshold` MUST être connue d'Ortelia ou de l'application, et déclarée si celle des mesures est lue dans les données. Si l'unité des mesures est celle du modèle, celle d'un seuil, fixe ou lue dans un attribut, MUST être de la même grandeur ; un seuil MUST NOT avoir d'unité si les mesures n'en ont pas. Sinon, la vérification échoue avec une erreur qui cite la vue.

#### Scenario: Unité absente
- **WHEN** l'unité des mesures est lue dans le capteur, et qu'un seuil fixe n'en déclare pas
- **THEN** la vérification échoue avec une erreur qui cite la vue et `unit`

#### Scenario: Unité inconnue
- **WHEN** un seuil fixe déclare l'unité `celsius`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `celsius`

#### Scenario: Autre grandeur que le modèle
- **WHEN** l'attribut des mesures a l'unité `degC` dans le modèle, et qu'un seuil fixe déclare `m/s`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `m/s`

#### Scenario: Unité du modèle par défaut
- **WHEN** l'attribut des mesures a l'unité `degC` dans le modèle, et qu'un seuil fixe n'en déclare pas
- **THEN** la vérification réussit

### Requirement: Couleur des points déclarée
Une série SHALL accepter une section `style` facultative, aux clés de celle d'une présentation, dont les conditions sont vérifiées contre la classe de la série (voir « Section `style` vérifiée » de `styles`). Une erreur SHALL citer la vue.

#### Scenario: Règle sur la qualité
- **WHEN** la série `Releve` déclare une règle dont la condition compare `qualite` à `DOUTEUSE`, et dont le style est déclaré
- **THEN** la vérification réussit

#### Scenario: Style inconnu
- **WHEN** la règle cite le style `douteux`, absent de `styles`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `douteux`, située à la clé `style` de la règle

#### Scenario: Condition sur un attribut inconnu
- **WHEN** la condition a pour chemin `fiabilite`
- **THEN** la vérification échoue avec une erreur qui cite `fiabilite`, située à la clé `path` de la condition

#### Scenario: Section vide
- **WHEN** la série déclare `"style": {}`
- **THEN** la vérification échoue avec une erreur qui cite la vue

### Requirement: Fenêtres secondaires déclarées
`windows` SHALL être une liste facultative de fenêtres, chacune avec un identifiant (`id`) et, en option, un titre (`title`), une largeur et une hauteur (`width`, `height`), un contenu (`content`) et `openAtStart`, faux par défaut. Titre, taille et contenu SHALL suivre les règles de ceux de `window`. Deux fenêtres MUST NOT avoir le même identifiant. Une autre clé, dont `menu`, MUST être refusée, avec une erreur qui la cite.

#### Scenario: Fenêtre déclarée
- **WHEN** `windows` vaut `[{ "id": "fiches", "title": "fiches-titre", "width": 600, "height": 500, "openAtStart": true, "content": { "_type_": "View", "id": "proprietes", "widget": { "_type_": "Form" } } }]`
- **THEN** la vérification réussit, et l'application a une fenêtre secondaire `fiches`, ouverte au démarrage

#### Scenario: Sans fenêtre secondaire
- **WHEN** `app.json` ne déclare pas `windows`
- **THEN** la vérification réussit, et l'application n'a que sa fenêtre principale

#### Scenario: Identifiant en double
- **WHEN** deux fenêtres de `windows` ont l'identifiant `fiches`
- **THEN** la vérification échoue avec une erreur qui cite `fiches`

#### Scenario: Taille hors limites
- **WHEN** la fenêtre `fiches` déclare la largeur 50
- **THEN** la vérification échoue avec une erreur située dans `windows[0]`, qui cite `width` et 50

#### Scenario: Barre de menus
- **WHEN** la fenêtre `fiches` déclare `menu`
- **THEN** la lecture échoue avec une erreur qui cite `menu`

#### Scenario: Erreur dans une vue
- **WHEN** une table de la fenêtre `fiches` a pour données un chemin que le modèle n'a pas
- **THEN** la vérification échoue avec la même erreur que dans la fenêtre principale, située dans `windows[0].content`

### Requirement: Action d'ouverture d'une fenêtre
Une action `OpenWindow` SHALL avoir une clé obligatoire `window`, l'identifiant d'une fenêtre de `windows`, et les clés facultatives `label` et `shortcut`. Une fenêtre inconnue MUST faire échouer la vérification, avec une erreur qui cite l'action et la fenêtre. Toute entrée de menu, de bandeau ou de menu contextuel peut citer cette action.

#### Scenario: Action dans la barre de menus
- **WHEN** un menu de `window.menu` cite l'action `{ "_type_": "OpenWindow", "id": "ouvrir-fiches", "window": "fiches" }`
- **THEN** la vérification réussit

#### Scenario: Fenêtre inconnue
- **WHEN** cette action déclare `"window": "fiche"`, que `windows` n'a pas
- **THEN** la vérification échoue avec une erreur qui cite `ouvrir-fiches` et `fiche`

#### Scenario: Fenêtre absente
- **WHEN** cette action ne déclare pas `window`
- **THEN** la lecture échoue avec une erreur qui cite `window`

### Requirement: Fenêtre que rien n'ouvre signalée
Une fenêtre secondaire qu'aucune entrée située hors d'elle n'ouvre SHALL produire un avertissement qui la cite, même si elle est ouverte au démarrage : une fois fermée, elle ne pourrait plus être rouverte. Cet avertissement MUST NOT empêcher l'ouverture de l'application.

#### Scenario: Action absente
- **WHEN** `windows` a la fenêtre `fiches`, ouverte au démarrage, et qu'aucune action ne la nomme
- **THEN** l'application s'ouvre, avec un avertissement qui cite `fiches`

#### Scenario: Action citée nulle part
- **WHEN** une action `OpenWindow` nomme `fiches`, et qu'aucune entrée ne cite cette action
- **THEN** l'application s'ouvre, avec le même avertissement

#### Scenario: Action citée par la fenêtre elle-même
- **WHEN** la seule entrée qui cite cette action est dans le bandeau d'une table de `fiches`
- **THEN** l'application s'ouvre, avec le même avertissement

#### Scenario: Action citée par un menu
- **WHEN** un menu de la fenêtre principale cite cette action
- **THEN** l'application s'ouvre sans cet avertissement

### Requirement: Attribut à plusieurs valeurs cité
Un attribut à plusieurs valeurs SHALL pouvoir être cité par une colonne, un tri initial, un champ, un libellé, un gabarit et une condition. Partout ailleurs où `app.json` cite un attribut dont il lit la valeur (série, lacune ou seuil d'une courbe, attribut qui reçoit le résultat d'une boîte), il MUST faire échouer la vérification, avec une erreur qui cite l'attribut, dit qu'il a plusieurs valeurs, et est située sur la clé en cause.

#### Scenario: Colonne et libellé
- **WHEN** la présentation de `Station` a une colonne `tags` et un gabarit de libellé `{nom} ({tags})`
- **THEN** la vérification réussit, et une station `Brest` de `tags` `cote`, `vent` a pour libellé `Brest (cote, vent)`

#### Scenario: Série d'une courbe
- **WHEN** la série d'une courbe a `y` valant `seuils`, une liste de `Float`
- **THEN** la vérification échoue avec une erreur qui cite la vue et `seuils`, et dit qu'il a plusieurs valeurs

### Requirement: Descripteur d'un attribut à plusieurs valeurs
Un descripteur SHALL pouvoir donner des `values` à un attribut à plusieurs valeurs, pour chacune d'elles. Il MUST NOT lui donner `editable`, `chooser` ni `creator` ; sinon, la vérification échoue avec une erreur qui cite la classe et l'attribut.

#### Scenario: Sélecteur
- **WHEN** un descripteur de `Station` donne un `chooser` à `tags`
- **THEN** la vérification échoue avec une erreur qui cite `Station` et `tags`

#### Scenario: Valeurs décrites
- **WHEN** un descripteur décrit la valeur 0 de `seuils` par un texte
- **THEN** la vérification réussit, et ce texte remplace 0 dans la cellule d'une station de `seuils` 0 et 2
