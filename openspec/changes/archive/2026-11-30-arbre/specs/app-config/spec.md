# Spec Delta

## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.9, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

#### Scenario: Application de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient :
  - l'identifiant `annuaire`, les langues `fr` et `en` ;
  - le fichier de modèle `annuaire.model.json` et la racine `Racine` ;
  - une source `personnes` au format `json`, de fichier `personnes.json` et de cible `/annuaire/personnes` ;
  - le canal `personne` ;
  - une présentation de la classe `Racine`, dont l'arbre a pour enfants la référence `annuaire`, une présentation de la classe `Annuaire`, dont l'arbre a pour enfants la référence `personnes`, et une présentation de la classe `Personne`, avec le libellé `nom`, une table et un formulaire ;
  - une fenêtre de titre `annuaire.titre`, dont le contenu est le split horizontal `general`, de poids `[20, 80]`, qui contient :
    - la vue `arbre`, dont le widget est un arbre de données `/`, à deux niveaux dépliés, qui envoie sur le canal `personne` et le reçoit ;
    - puis le split horizontal `principal`, de poids `[65, 35]`, qui contient la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`, qui envoie sur le canal `personne` et le reçoit, puis la vue `proprietes`, dont le widget est un formulaire de la classe `Personne`, qui reçoit ce canal.

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.9`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.8"`
- **THEN** la lecture échoue avec une erreur qui cite `0.8` et `0.9`

### Requirement: Contenu de la fenêtre
Le contenu de la fenêtre SHALL être un objet polymorphe dont `_type_` vaut `View` ou `Split`. Une vue a un identifiant (`id`) et un widget (`widget`, objet polymorphe dont `_type_` vaut `Table`, `Empty`, `Form` ou `Tree`), qui porte ses données et ses canaux. Un split a un identifiant (`id`), une direction (`direction`), des poids optionnels (`weights`) et des enfants (`children`), chacun une vue ou un split. Un `_type_` inconnu MUST être refusé, avec une erreur qui le cite.

#### Scenario: Vue table
- **WHEN** `window.content` vaut `{ "_type_": "View", "id": "personnes", "widget": { "_type_": "Table", "data": "/annuaire/personnes" } }`
- **THEN** la lecture réussit, et le contenu est la vue `personnes`, dont le widget est une table de données `/annuaire/personnes`

#### Scenario: Split de deux vues
- **WHEN** `window.content` est un split `principal` de direction `horizontal`, de poids `[65, 35]`, dont les enfants sont une vue table `personnes` et une vue `proprietes` de widget `{ "_type_": "Empty" }`
- **THEN** la lecture réussit, et le contenu est le split `principal`, avec ses deux vues dans cet ordre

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

### Requirement: Présentations vérifiées contre le modèle
Chaque présentation SHALL désigner par `class` une classe du modèle, et une classe MUST NOT avoir deux présentations. Son libellé (`label`), optionnel, désigne un attribut. Sa `table`, optionnelle, a une liste de colonnes (`columns`) et un tri (`sort`, optionnel). Son formulaire (`form`), optionnel, a une grille (`columns`, optionnelle) et des éléments (`elements`). Son arbre (`tree`), optionnel, a des enfants (`children`). Une erreur cite la présentation et la classe.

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

### Requirement: Données selon le widget
Les widgets `Table` et `Tree` MUST avoir un chemin de données (`data`), et les widgets `Empty` et `Form` MUST NOT en avoir. La vue MUST NOT avoir de clé `data` : ses données sont celles de son widget. Sinon, la lecture échoue avec une erreur qui cite `data`.

#### Scenario: Table sans données
- **WHEN** le widget table de la vue `personnes` n'a pas de clé `data`
- **THEN** la lecture échoue avec une erreur qui cite `data`

#### Scenario: Arbre sans données
- **WHEN** le widget arbre de la vue `arbre` n'a pas de clé `data`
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

### Requirement: Envoi et réception selon le widget
Les widgets `Table` et `Tree` SHALL accepter `send` et `receive`. Le widget `Form` SHALL accepter `receive`, et MUST NOT avoir de `send`. Le widget `Empty` MUST NOT avoir de `send` ni de `receive`. La vue MUST NOT avoir de clé `send` ni `receive` : ses canaux sont ceux de son widget. Sinon, la lecture échoue avec une erreur qui cite la clé.

#### Scenario: Formulaire qui envoie
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"send": "personne"`
- **THEN** la lecture échoue avec une erreur qui cite `send`

#### Scenario: Widget vide qui reçoit
- **WHEN** le widget `Empty` d'une vue déclare `"receive": ["personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `receive`

#### Scenario: Canal déclaré sur la vue
- **WHEN** la vue `personnes` déclare `"send": "personne"` à côté de son widget, et non dans son widget
- **THEN** la lecture échoue avec une erreur qui cite `send`

#### Scenario: Arbre qui envoie et reçoit
- **WHEN** le widget arbre de la vue `arbre` déclare `"send": "personne"` et `"receive": ["personne"]`
- **THEN** la lecture réussit, et le widget de `arbre` envoie sur `personne` et le reçoit

## ADDED Requirements

### Requirement: Libellé d'une présentation vérifié
Le libellé (`label`) d'une présentation SHALL avoir un attribut (`path`), qui MUST désigner un attribut de la classe de la présentation, hérité compris, et MUST NOT désigner un attribut booléen. Sinon, la vérification échoue avec une erreur qui cite la classe et le chemin.

#### Scenario: Attribut inconnu
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "nmo" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nmo`

#### Scenario: Attribut booléen
- **WHEN** la présentation de `Personne` déclare `"label": { "path": "contact_autorise" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `contact_autorise`

#### Scenario: Libellé sans attribut
- **WHEN** la présentation de `Personne` déclare `"label": {}`
- **THEN** la lecture échoue avec une erreur qui cite `path`

#### Scenario: Attribut hérité
- **WHEN** `Employe` hérite de `Personne`, et que la présentation de `Employe` déclare `"label": { "path": "nom" }`
- **THEN** la vérification réussit

### Requirement: Enfants d'un arbre vérifiés
L'arbre (`tree`) d'une présentation SHALL avoir une liste d'enfants (`children`), éventuellement vide, d'objets qui désignent chacun une référence (`reference`). Chaque référence MUST être une référence de contenance de la classe de la présentation, héritée comprise, et MUST NOT figurer deux fois. Sinon, la vérification échoue avec une erreur qui cite la classe et la référence.

#### Scenario: Référence inconnue
- **WHEN** la présentation de `Annuaire` déclare l'enfant `{ "reference": "personne" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personne`

#### Scenario: Attribut cité comme enfant
- **WHEN** la présentation de `Personne` déclare l'enfant `{ "reference": "nom" }`
- **THEN** la vérification échoue avec une erreur qui cite `Personne` et `nom`

#### Scenario: Référence en double
- **WHEN** la présentation de `Annuaire` déclare deux fois l'enfant `{ "reference": "personnes" }`
- **THEN** la vérification échoue avec une erreur qui cite `Annuaire` et `personnes`

#### Scenario: Aucun enfant
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`
- **THEN** la vérification réussit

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
