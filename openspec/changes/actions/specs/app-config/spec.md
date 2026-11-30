## MODIFIED Requirements

### Requirement: Contenu de `app.json`
Le système SHALL lire un fichier `app.json` au format 0.11, qui contient : `formatVersion`, `id` (identifiant de l'application), `name` (son nom), `languages`, `labels` (optionnel), `model` (liste des fichiers de modèle, `files`, et classe de la racine, `root`), `sources`, `channels` (optionnel), `actions` (optionnel), `presentations` (optionnel), `window`. Une source a un identifiant (`id`), un format (`json`), un fichier (`file`) et une cible (`target`). Les chemins de fichiers sont relatifs au dossier de `app.json`.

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

### Requirement: Version du format
La valeur de `formatVersion` MUST être `0.11`. Une autre version MUST être refusée, avec une erreur qui cite la version lue et la version attendue. Il n'y a pas de migration des versions antérieures.

#### Scenario: Ancienne version
- **WHEN** `app.json` déclare `"formatVersion": "0.10"`
- **THEN** la lecture échoue avec une erreur qui cite `0.10` et `0.11`

## ADDED Requirements

### Requirement: Actions déclarées
`app.json` SHALL pouvoir déclarer dans `actions` une liste d'actions, chacune polymorphe par `_type_` (`Create` ou `Delete`), avec un identifiant (`id`), une clé de libellé (`label`) et un raccourci facultatif (`shortcut`). Deux actions MUST NOT avoir le même identifiant : sinon, la vérification échoue avec une erreur qui cite l'identifiant.

#### Scenario: Actions de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** il obtient deux actions, `ajouter-personne` puis `supprimer-personne`

#### Scenario: Identifiant en double
- **WHEN** `actions` contient deux actions d'identifiant `supprimer-personne`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne`

#### Scenario: Genre inconnu
- **WHEN** une action déclare `"_type_": "Move"`
- **THEN** la lecture échoue avec une erreur qui cite `Move`

### Requirement: Clés d'une action
Une action `Create` SHALL avoir les clés obligatoires `owner` (une classe) et `reference` (une référence de cette classe), et la clé facultative `class`. Une action `Delete` SHALL avoir la seule clé facultative `class`. Toute autre clé MUST être refusée par la lecture, avec une erreur qui la cite.

#### Scenario: Création sans référence
- **WHEN** l'action `ajouter-personne` n'a pas de clé `reference`
- **THEN** la lecture échoue avec une erreur qui cite `reference`

#### Scenario: Référence sur une suppression
- **WHEN** l'action `supprimer-personne` déclare `"reference": "personnes"`
- **THEN** la lecture échoue avec une erreur qui cite `reference`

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
- **WHEN** avec le modèle `examples/reseau-meteo/reseau.model.json`, une action `Create` d'identifiant `a` déclare `"owner": "Station"` et `"reference": "equipements"`, dont la cible `Equipement` est abstraite, sans déclarer `class`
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
Le widget `Table` SHALL accepter `toolbar` et `contextMenu`, et le widget `Tree` `contextMenu`, des listes d'identifiants d'actions. Les widgets `Form` et `Empty`, et la vue, MUST NOT avoir ces clés : sinon, la lecture échoue avec une erreur qui cite la clé. Chaque identifiant MUST désigner une action de `actions` et MUST NOT figurer deux fois dans une même liste : sinon, la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Action inconnue
- **WHEN** le widget table de la vue `personnes` déclare `"toolbar": ["ajouter-personnes"]`, et que `actions` ne contient pas cette action
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `ajouter-personnes`

#### Scenario: Action citée deux fois
- **WHEN** le widget arbre de la vue `arbre` déclare `"contextMenu": ["supprimer-personne", "supprimer-personne"]`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `supprimer-personne`

#### Scenario: Bandeau d'un arbre
- **WHEN** le widget arbre de la vue `arbre` déclare `"toolbar": ["ajouter-personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `toolbar`

#### Scenario: Menu d'un formulaire
- **WHEN** le widget formulaire de la vue `proprietes` déclare `"contextMenu": ["supprimer-personne"]`
- **THEN** la lecture échoue avec une erreur qui cite `contextMenu`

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
Une action `Create` citée par un arbre MUST créer dans une référence que l'arbre montre comme enfants de la classe `owner` : une référence déclarée par l'arbre (`tree`) de la présentation de `owner` ou de sa classe mère la plus proche qui en a une, ou, sans déclaration, une référence de contenance de `owner`. Sinon, l'objet créé serait invisible dans l'arbre, et la vérification échoue avec une erreur qui cite la vue et l'action.

#### Scenario: Référence que l'arbre ne montre pas
- **WHEN** la présentation de `Annuaire` déclare `"tree": { "children": [] }`, et que le menu contextuel de l'arbre `arbre` propose `ajouter-personne`
- **THEN** la vérification échoue avec une erreur qui cite `arbre` et `ajouter-personne`

#### Scenario: Référence montrée
- **WHEN** le système lit `examples/annuaire/app.json`, dont la présentation de `Annuaire` montre la référence `personnes` dans l'arbre
- **THEN** la vérification réussit

### Requirement: Raccourcis vérifiés
Le raccourci d'une action SHALL s'écrire avec, dans cet ordre et facultatifs, les modificateurs `Ctrl`, `Shift` et `Alt`, puis une touche : une lettre de `A` à `Z`, un chiffre, `F1` à `F12`, `Delete` ou `Insert`, le tout séparé par `+`. Un autre texte, ou `Ctrl+S`, pris par Ortelia, fait échouer la vérification avec une erreur qui cite l'action et le texte.

#### Scenario: Raccourcis de l'annuaire
- **WHEN** le système lit `examples/annuaire/app.json`
- **THEN** la vérification réussit, avec `Ctrl+N` pour `ajouter-personne` et `Delete` pour `supprimer-personne`

#### Scenario: Touche inconnue
- **WHEN** l'action `supprimer-personne` déclare `"shortcut": "Suppr"`
- **THEN** la vérification échoue avec une erreur qui cite `supprimer-personne` et `Suppr`

#### Scenario: Modificateurs dans le désordre
- **WHEN** l'action `ajouter-personne` déclare `"shortcut": "Shift+Ctrl+N"`
- **THEN** la vérification échoue avec une erreur qui cite `ajouter-personne` et `Shift+Ctrl+N`

#### Scenario: Raccourci d'Ortelia
- **WHEN** l'action `ajouter-personne` déclare `"shortcut": "Ctrl+S"`
- **THEN** la vérification échoue avec une erreur qui cite `ajouter-personne` et `Ctrl+S`

### Requirement: Raccourci unique dans un widget
Deux actions proposées par un même widget, dans son bandeau ou son menu contextuel, MUST NOT avoir le même raccourci. Sinon, la vérification échoue avec une erreur qui cite la vue et le raccourci.

#### Scenario: Même raccourci
- **WHEN** les actions `ajouter-personne` et `supprimer-personne` déclarent toutes deux `"shortcut": "Delete"`, et que la table `personnes` les propose
- **THEN** la vérification échoue avec une erreur qui cite `personnes` et `Delete`
